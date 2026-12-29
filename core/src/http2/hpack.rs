// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The compression of HTTP/2's header fields (HPACK, RFC 7541). The decoder
//! reads every form. The encoder keeps no table: it names what the
//! static table has and writes the rest out, so that no field that somebody else
//! chose shares a table with a secret one.

use alloc::collections::VecDeque;
use alloc::sync::Arc;
use alloc::vec::Vec;

use super::huffman;

/// A name or a value. One that many fields share is there once, so a block that
/// repeats a long one costs no memory for each.
#[derive(Clone)]
pub enum Text {
    Known(&'static [u8]),
    Shared(Arc<[u8]>),
}

impl core::ops::Deref for Text {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            Text::Known(b) => b,
            Text::Shared(b) => b,
        }
    }
}

impl From<&[u8]> for Text {
    fn from(b: &[u8]) -> Text {
        Text::Shared(b.into())
    }
}

impl PartialEq for Text {
    fn eq(&self, other: &Text) -> bool {
        **self == **other
    }
}

impl core::fmt::Debug for Text {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "\"{}\"", self.escape_ascii())
    }
}

/// A header field.
pub type Field = (Text, Text);

/// What a field counts beside its name and value (RFC 7541, section 4.1).
const OVERHEAD: usize = 32;

/// How large a field counts, in a table and in a list.
pub fn size(name: &[u8], value: &[u8]) -> usize {
    name.len().saturating_add(value.len()).saturating_add(OVERHEAD)
}

/// A block that is no HPACK. The connection cannot go on, because the tables of
/// both sides differ from here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoHpack;

/// The fields of one block.
#[derive(Debug, Default, PartialEq)]
pub struct Block {
    pub fields: Vec<Field>,
    /// They were more than allowed, and `fields` has only the first of them.
    pub over: bool,
}

/// Reads the blocks of one direction of a connection, in their order.
#[derive(Debug)]
pub struct Decoder {
    /// The newest first.
    table: VecDeque<Field>,
    size: usize,
    /// What the peer lets the table grow to, and what it may.
    max: usize,
    limit: usize,
}

/// What the table may grow to when nobody says anything.
const DEFAULT_TABLE: usize = 4096;

impl Decoder {
    /// `limit` is the SETTINGS_HEADER_TABLE_SIZE that this side tells the peer.
    pub fn new(limit: usize) -> Decoder {
        Decoder { table: VecDeque::new(), size: 0, max: DEFAULT_TABLE.min(limit), limit }
    }

    /// Reads a block, and keeps fields of `most` bytes in all, counted as in a
    /// table. A field over that is read, because the table needs it, and left out.
    pub fn block(&mut self, mut b: &[u8], most: usize) -> Result<Block, NoHpack> {
        let mut out = Block::default();
        let mut total = 0usize;
        // The table's size changes at the start only: down and up again.
        let mut changes = 2u8;
        while let Some(&first) = b.first() {
            if first & 0xe0 == 0x20 {
                let max = integer(&mut b, 5)?;
                changes = changes.checked_sub(1).ok_or(NoHpack)?;
                if max > self.limit {
                    return Err(NoHpack);
                }
                self.max = max;
                self.shrink(max);
                continue;
            }
            changes = 0;
            let field = if first & 0x80 != 0 {
                self.get(integer(&mut b, 7)?)?
            } else {
                let kept = first & 0xc0 == 0x40;
                let name = match integer(&mut b, if kept { 6 } else { 4 })? {
                    0 => string(&mut b)?,
                    at => self.get(at)?.0,
                };
                let field = (name, string(&mut b)?);
                if kept {
                    self.keep(field.clone());
                }
                field
            };
            total = total.saturating_add(size(&field.0, &field.1));
            if total > most {
                out.over = true;
            } else {
                out.fields.push(field);
            }
        }
        Ok(out)
    }

    fn get(&self, at: usize) -> Result<Field, NoHpack> {
        let at = at.checked_sub(1).ok_or(NoHpack)?;
        if let Some((name, value)) = STATIC.get(at) {
            return Ok((Text::Known(name.as_bytes()), Text::Known(value.as_bytes())));
        }
        at.checked_sub(STATIC.len()).and_then(|at| self.table.get(at)).cloned().ok_or(NoHpack)
    }

    fn keep(&mut self, field: Field) {
        let size = size(&field.0, &field.1);
        // A field larger than the table leaves it empty.
        self.shrink(self.max.saturating_sub(size));
        if size <= self.max {
            self.table.push_front(field);
            self.size = self.size.saturating_add(size);
        }
    }

    fn shrink(&mut self, to: usize) {
        while self.size > to {
            let Some((name, value)) = self.table.pop_back() else { break };
            self.size = self.size.saturating_sub(size(&name, &value));
        }
    }
}

/// Reads an integer behind a prefix of `bits` bits.
fn integer(b: &mut &[u8], bits: u32) -> Result<usize, NoHpack> {
    let max = 0xffu8.checked_shr(8u32.saturating_sub(bits)).unwrap_or(0);
    let (first, mut rest) = b.split_first().ok_or(NoHpack)?;
    let mut n = u32::from(first & max);
    if n == u32::from(max) {
        // Four more bytes hold more than any number that is allowed.
        for shift in [0u32, 7, 14, 21, 28] {
            let (next, more) = rest.split_first().ok_or(NoHpack)?;
            rest = more;
            let part = u32::from(next & 0x7f).checked_shl(shift).ok_or(NoHpack)?;
            n = n.checked_add(part).filter(|_| shift < 28).ok_or(NoHpack)?;
            if next & 0x80 == 0 {
                break;
            }
        }
    }
    *b = rest;
    usize::try_from(n).map_err(|_| NoHpack)
}

fn string(b: &mut &[u8]) -> Result<Text, NoHpack> {
    let coded = b.first().ok_or(NoHpack)? & 0x80 != 0;
    let len = integer(b, 7)?;
    let (text, rest) = b.split_at_checked(len).ok_or(NoHpack)?;
    *b = rest;
    Ok(Text::Shared(if coded { huffman::decode(text).ok_or(NoHpack)?.into() } else { text.into() }))
}

/// Writes the blocks of one direction of a connection.
#[derive(Debug, Default)]
pub struct Encoder {
    /// The peer knows that this side keeps no table.
    told: bool,
}

/// How a field goes out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plain,
    /// Nobody on the way may put it into a table either.
    Secret,
}

impl Encoder {
    /// Writes a block of these fields.
    pub fn block<'a>(&mut self, fields: impl Iterator<Item = (&'a [u8], &'a [u8], Kind)>) -> Vec<u8> {
        let mut out = Vec::new();
        if !self.told {
            // A table of 0 bytes, which fits whatever size the peer allows.
            put_integer(&mut out, 0x20, 5, 0);
            self.told = true;
        }
        for (name, value, kind) in fields {
            let mut of_name = STATIC.iter().zip(1usize..).filter(|((n, _), _)| n.as_bytes() == name).peekable();
            let named = of_name.peek().map_or(0, |(_, at)| *at);
            let whole = of_name.find(|((_, v), _)| v.as_bytes() == value && !value.is_empty());
            if let Some((_, at)) = whole {
                put_integer(&mut out, 0x80, 7, at);
                continue;
            }
            put_integer(&mut out, if kind == Kind::Secret { 0x10 } else { 0 }, 4, named);
            if named == 0 {
                put_string(&mut out, name);
            }
            put_string(&mut out, value);
        }
        out
    }
}

/// Writes `n` behind a prefix of `bits` bits, whose byte has `first` before it.
fn put_integer(out: &mut Vec<u8>, first: u8, bits: u32, n: usize) {
    let max = 0xffu8.checked_shr(8u32.saturating_sub(bits)).unwrap_or(0);
    let Some(mut rest) = n.checked_sub(usize::from(max)) else {
        out.push(first | n as u8);
        return;
    };
    out.push(first | max);
    while rest >= 0x80 {
        out.push(rest as u8 | 0x80);
        rest >>= 7;
    }
    out.push(rest as u8);
}

fn put_string(out: &mut Vec<u8>, text: &[u8]) {
    let coded = huffman::encoded_len(text);
    if coded < text.len() {
        put_integer(out, 0x80, 7, coded);
        huffman::encode(text, out);
    } else {
        put_integer(out, 0, 7, text.len());
        out.extend_from_slice(text);
    }
}

/// The static table (RFC 7541, appendix A), whose first entry has the number 1.
const STATIC: [(&str, &str); 61] = [
    (":authority", ""),
    (":method", "GET"),
    (":method", "POST"),
    (":path", "/"),
    (":path", "/index.html"),
    (":scheme", "http"),
    (":scheme", "https"),
    (":status", "200"),
    (":status", "204"),
    (":status", "206"),
    (":status", "304"),
    (":status", "400"),
    (":status", "404"),
    (":status", "500"),
    ("accept-charset", ""),
    ("accept-encoding", "gzip, deflate"),
    ("accept-language", ""),
    ("accept-ranges", ""),
    ("accept", ""),
    ("access-control-allow-origin", ""),
    ("age", ""),
    ("allow", ""),
    ("authorization", ""),
    ("cache-control", ""),
    ("content-disposition", ""),
    ("content-encoding", ""),
    ("content-language", ""),
    ("content-length", ""),
    ("content-location", ""),
    ("content-range", ""),
    ("content-type", ""),
    ("cookie", ""),
    ("date", ""),
    ("etag", ""),
    ("expect", ""),
    ("expires", ""),
    ("from", ""),
    ("host", ""),
    ("if-match", ""),
    ("if-modified-since", ""),
    ("if-none-match", ""),
    ("if-range", ""),
    ("if-unmodified-since", ""),
    ("last-modified", ""),
    ("link", ""),
    ("location", ""),
    ("max-forwards", ""),
    ("proxy-authenticate", ""),
    ("proxy-authorization", ""),
    ("range", ""),
    ("referer", ""),
    ("refresh", ""),
    ("retry-after", ""),
    ("server", ""),
    ("set-cookie", ""),
    ("strict-transport-security", ""),
    ("transfer-encoding", ""),
    ("user-agent", ""),
    ("vary", ""),
    ("via", ""),
    ("www-authenticate", ""),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn unhex(s: &str) -> Vec<u8> {
        let s: String = s.split_whitespace().collect();
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    fn list(fields: &[Field]) -> Vec<(String, String)> {
        let text = |t: &Text| String::from_utf8(t.to_vec()).unwrap();
        fields.iter().map(|(n, v)| (text(n), text(v))).collect()
    }

    fn check(decoder: &mut Decoder, block: &str, want: &[(&str, &str)], size: usize) {
        let got = decoder.block(&unhex(block), 1 << 16).unwrap();
        assert!(!got.over);
        let want: Vec<_> = want.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect();
        assert_eq!(list(&got.fields), want);
        assert_eq!(decoder.size, size);
    }

    const FIRST: [(&str, &str); 4] =
        [(":method", "GET"), (":scheme", "http"), (":path", "/"), (":authority", "www.example.com")];

    /// The requests of RFC 7541, appendices C.3 and C.4.
    #[test]
    fn the_requests_of_the_standard() {
        let second = [&FIRST[..], &[("cache-control", "no-cache")]].concat();
        let third = [
            (":method", "GET"),
            (":scheme", "https"),
            (":path", "/index.html"),
            (":authority", "www.example.com"),
            ("custom-key", "custom-value"),
        ];
        let mut plain = Decoder::new(4096);
        check(&mut plain, "828684410f7777772e6578616d706c652e636f6d", &FIRST, 57);
        check(&mut plain, "828684be58086e6f2d6361636865", &second, 110);
        check(&mut plain, "828785bf400a637573746f6d2d6b65790c637573746f6d2d76616c7565", &third, 164);
        let mut coded = Decoder::new(4096);
        check(&mut coded, "828684418cf1e3c2e5f23a6ba0ab90f4ff", &FIRST, 57);
        check(&mut coded, "828684be5886a8eb10649cbf", &second, 110);
        check(&mut coded, "828785bf408825a849e95ba97d7f8925a849e95bb8e8b4bf", &third, 164);
    }

    /// The responses of RFC 7541, appendix C.6, whose table has 256 bytes and
    /// loses its oldest fields.
    #[test]
    fn the_responses_of_the_standard() {
        let date = ("date", "Mon, 21 Oct 2013 20:13:21 GMT");
        let location = ("location", "https://www.example.com");
        let mut d = Decoder::new(256);
        check(
            &mut d,
            "488264025885aec3771a4b6196d07abe941054d444a8200595040b8166e082a62d1bff6e919d29ad171863c78f0b97c8e9ae82ae43d3",
            &[(":status", "302"), ("cache-control", "private"), date, location],
            222,
        );
        check(&mut d, "4883640effc1c0bf", &[(":status", "307"), ("cache-control", "private"), date, location], 222);
        check(
            &mut d,
            "88c16196d07abe941054d444a8200595040b8166e084a62d1bffc05a839bd9ab77ad94e7821dd7f2e6c7b335dfdfcd5b3960d5af27087f3672c1ab270fb5291f9587316065c003ed4ee5b1063d5007",
            &[
                (":status", "200"),
                ("cache-control", "private"),
                ("date", "Mon, 21 Oct 2013 20:13:22 GMT"),
                location,
                ("content-encoding", "gzip"),
                ("set-cookie", "foo=ASDJKHQKBZXOQWEOPIUAXQWEOIU; max-age=3600; version=1"),
            ],
            215,
        );
    }

    #[test]
    fn what_goes_out_comes_back() {
        let long = "x".repeat(5000);
        let fields: [(&str, &str); 7] = [
            (":method", "POST"),
            (":path", "/0123"),
            (":scheme", "https"),
            ("content-length", "17"),
            ("x-odd", "\u{1}\u{ff}~"),
            ("empty", ""),
            ("long", &long),
        ];
        let mut e = Encoder::default();
        let mut d = Decoder::new(0);
        for turn in 0..2 {
            let kinds = [Kind::Plain, Kind::Secret];
            let block =
                e.block(fields.iter().enumerate().map(|(i, (n, v))| (n.as_bytes(), v.as_bytes(), kinds[i % 2])));
            assert_eq!(block.starts_with(&[0x20]), turn == 0, "the size of the table comes once");
            let got = d.block(&block, 1 << 16).unwrap();
            let got: Vec<_> = got.fields.iter().map(|(n, v)| (n.to_vec(), v.to_vec())).collect();
            assert_eq!(got, fields.map(|(n, v)| (n.as_bytes().to_vec(), v.as_bytes().to_vec())));
            assert_eq!(d.size, 0);
        }
        // A secret of the static table's name: never in a table on the way.
        assert_eq!(e.block([(&b":path"[..], &b"~"[..], Kind::Secret)].into_iter()), [0x14, 1, b'~']);
    }

    #[test]
    fn what_is_no_block() {
        for (block, why) in [
            ("80", "the number 0"),
            ("be", "a field that the table does not have"),
            ("ff", "a cut number"),
            ("ff8080808001", "a number of five more bytes"),
            ("ffffffffff0f", "a number over 32 bits"),
            ("41", "no value"),
            ("4103 6161", "a cut value"),
            ("00", "no name"),
            ("0081ff00", "a name that is no Huffman code"),
            ("3fe21f", "a table larger than allowed"),
            ("202020", "three sizes"),
            ("8220", "a size after a field"),
        ] {
            assert_eq!(Decoder::new(4096).block(&unhex(block), 1 << 16), Err(NoHpack), "{why}");
        }
        assert!(Decoder::new(4096).block(&unhex("203fe11f82"), 1 << 16).is_ok(), "down and up again");
    }

    /// A small block that says one large field again and again: the list ends at
    /// its limit, and the next block is still read as the peer means it.
    #[test]
    fn a_block_that_grows_is_cut() {
        let mut d = Decoder::new(4096);
        let mut block = unhex("4001 61");
        put_string(&mut block, "\u{1}".repeat(4000).as_bytes());
        block.extend_from_slice(&[0xbe; 10_000]);
        block.extend_from_slice(&unhex("4001 62 01 63"));
        let got = d.block(&block, 16 << 10).unwrap();
        assert!(got.over);
        assert_eq!(got.fields.len(), 4);
        check(&mut d, "be", &[("b", "c")], 4067);
        // A field over the table's size leaves it empty.
        let mut block = unhex("4001 61");
        put_string(&mut block, &[1; 5000]);
        d.block(&block, 1 << 16).unwrap();
        assert_eq!((d.size, d.table.len()), (0, 0));
    }
}
