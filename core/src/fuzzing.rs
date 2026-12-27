// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The readers of network input, for the cargo fuzz targets in fuzz/ (the
//! feature `fuzzing`): each reads one body and checks what holds of every
//! body it takes.

use alloc::vec::Vec;

/// The CBOR reader: bytes it takes are the one encoding of their value.
pub fn cbor(data: &[u8]) {
    if let Ok(v) = crate::cbor::decode(data) {
        assert_eq!(v.encode(), data, "took a value that does not write back");
    }
}

/// The files of a release: keys.json, release.json and a channel's file.
pub fn release(data: &[u8]) {
    let _ = crate::release::decode_keys(data);
    let _ = crate::release::decode_release(data);
    let _ = crate::release::decode_channel(data);
}

/// A media copy's manifest.
pub fn wire(data: &[u8]) {
    let _ = crate::media::Manifest::parse(data);
}

/// The core's entry point (docs/core-api.md): any bytes get one answer, a
/// JSON object of this ABI with either `ok` or an `error` whose code is
/// one of the listed ones, and the same request gets the same answer.
pub fn api(data: &[u8]) {
    let answer = crate::api::call(data);
    let v: serde_json::Value = serde_json::from_slice(&answer).expect("the answer is not JSON");
    let o = v.as_object().expect("the answer is not an object");
    assert_eq!(o.get("abi").and_then(serde_json::Value::as_u64), Some(u64::from(crate::api::ABI)), "the answer's abi");
    match (o.get("ok"), o.get("error")) {
        (Some(_), None) => {}
        (None, Some(e)) => {
            let code = e.get("code").and_then(serde_json::Value::as_u64).expect("an error without a code");
            assert!(matches!(code, 1..=4 | 16), "an error with the unknown code {code}");
            assert!(
                e.get("name").and_then(serde_json::Value::as_str).is_some_and(|n| !n.is_empty()),
                "an error without a name"
            );
        }
        _ => panic!("an answer with both ok and error, or neither"),
    }
    assert_eq!(crate::api::call(data), answer, "the same request got another answer");
}

/// VLESS and XHTTP's answers from the forwarder (src/vless.rs), in pieces
/// whose sizes the first byte picks: an HTTP head, a chunked body, the
/// framed download and a stream's. Whatever the pieces, the framed packets
/// read back are those that the framing of the same packets gives in one go.
pub fn vless(data: &[u8]) {
    use crate::http::{Chunked, parse_head};
    use crate::vless::{Down, frame};
    let Some((&step, data)) = data.split_first() else { return };
    let step = usize::from(step).max(1);
    let _ = parse_head(data);
    let mut chunked = Chunked::default();
    let mut body = Vec::new();
    let (mut down, mut whole, mut stream) = (Down::default(), Down::default(), Down::stream());
    let mut got = Vec::new();
    let mut broke = false;
    for piece in data.chunks(step) {
        let _ = chunked.push(piece, &mut body);
        let _ = stream.push(piece);
        match down.push(piece) {
            Ok(p) => got.extend(p),
            Err(_) => {
                broke = true;
                break;
            }
        }
    }
    // The same bytes at once give the same packets, unless the pieces
    // broke the reader first (a packet held past its limit).
    if !broke && let Ok(all) = whole.push(data) {
        assert_eq!(got, all, "the packets depend on how the bytes came");
    }
    // Packets framed and read back are themselves.
    let packets: Vec<&[u8]> = data.chunks(step.saturating_mul(3)).collect();
    let mut wire = alloc::vec![0u8, 0u8];
    for p in &packets {
        wire.extend(frame(p).expect("a piece under 64 KiB"));
    }
    let mut back = Down::default();
    let read: Vec<Vec<u8>> = wire.chunks(step).flat_map(|c| back.push(c).expect("framed packets read")).collect();
    assert_eq!(read, packets, "framed packets did not read back");
}

/// What a server with mailboxes answers (docs/mailbox.md), and what a person
/// types or scans of its address: the first byte picks the sizes of the
/// pieces. The frames of a live connection are the same however they come,
/// and an address that is taken is written again as itself.
pub fn mailbox(data: &[u8]) {
    use crate::mailbox::address::Address;
    use crate::mailbox::answer::{self, Failure, Head};
    use crate::mailbox::frames::{Heard, Reader};
    let Some((&step, data)) = data.split_first() else { return };
    if let Ok(Some(h)) = Head::read(data) {
        let _ = h.failure(data.get(h.http.len..).unwrap_or_default());
    }
    let _ = Failure::of(500, None, data);
    let _ = (answer::about(data), answer::opened(data), answer::put(data));
    let heard = |step: usize| -> (Vec<Heard>, bool) {
        let (mut r, mut all) = (Reader::default(), Vec::new());
        for piece in data.chunks(step) {
            if r.push(piece).is_err() {
                return (all, true);
            }
            loop {
                match r.take() {
                    Ok(Some(h)) => all.push(h),
                    Ok(None) => break,
                    Err(_) => return (all, true),
                }
            }
        }
        (all, false)
    };
    let ((pieces, broke), (whole, broke_whole)) = (heard(usize::from(step).max(1)), heard(data.len().max(1)));
    // The bytes at once break before the frames that came first are read.
    if !broke_whole {
        assert!(!broke && pieces == whole, "the frames depend on how the bytes came");
    }
    let Ok(text) = core::str::from_utf8(data) else { return };
    if let Ok(a) = Address::from_link(text) {
        assert_eq!(Address::from_link(&a.link()), Ok(a), "a link written again gives another address");
    }
    if let Ok(a) = Address::typed(text) {
        assert_eq!(Address::from_link(&a.link()), Ok(a), "the link of a typed address gives another");
    }
}

/// The recovery sheet's text or QR code, as typed or scanned: no input
/// panics, and one it takes is written again (`text`, and `qr` when it
/// named its group) and reads back as the same secret and group.
pub fn sheet(data: &[u8]) {
    let Ok(input) = core::str::from_utf8(data) else { return };
    let Ok(read) = crate::sheet::read(input) else { return };
    let again = crate::sheet::read(&crate::sheet::text(&read.secret)).expect("a sheet written again does not read");
    assert_eq!(*again.secret, *read.secret, "the sheet's text gives another secret");
    if let Some(group) = read.group {
        let qr = crate::sheet::read(&crate::sheet::qr(&read.secret, &group)).expect("a QR written again does not read");
        assert_eq!((&qr.secret, qr.group), (&read.secret, Some(group)), "the QR gives another secret or group");
    }
}

/// The hardware key's object (5FC121) as a card gives it back: no bytes
/// panic; an object that reads is cbb's of this version, and opening it
/// with any answer of the card either fails or gives 32 bytes, never a
/// panic (the fuzzer cannot forge the AEAD's tag, so it fails).
pub fn yubikey_object(data: &[u8]) {
    let read = crate::sheet::yubikey::read(data);
    if read.is_ok() {
        assert!(crate::sheet::yubikey::is_ours(data), "read an object that is not ours");
    }
    let card = data.get(..65).unwrap_or_default();
    let z = [7u8; 32];
    if let Ok(secret) = crate::sheet::yubikey::open(&z, card, data) {
        panic!("an object nobody sealed opened to {} bytes", secret.len());
    }
}

/// A request of another device of the group (docs/bus-exchange.md, "Protocols"), after a
/// byte that names its protocol: one that reads says the same after it is
/// written again. The same for the answers and the list of an offer.
pub fn message(data: &[u8]) {
    use crate::bus::content::{read_list, write_list};
    use crate::bus::group_time::Reading;
    use crate::bus::message::{PROTOCOLS, Request, State};
    let Some((on, body)) = data.split_first() else { return };
    let on = PROTOCOLS.get(usize::from(*on)).map_or(u16::from(*on), |p| p.number);
    if let Ok(r) = Request::decode(on, body) {
        assert_eq!(r.protocol(), on, "a request of another protocol");
        let again = Request::decode(on, &r.encode()).expect("a request written again does not read");
        assert_eq!(again, r, "a request written again says something else");
    }
    if let Ok(s) = State::decode(body) {
        assert_eq!(State::decode(&s.encode()), Ok(s), "a state written again says something else");
    }
    if let Ok(r) = Reading::decode(body) {
        assert_eq!(Reading::decode(&r.encode()), Ok(r), "a reading written again says something else");
    }
    if let Some(files) = read_list(body)
        && let Some(list) = write_list(&files)
    {
        assert_eq!(read_list(&list), Some(files), "a list written again names other files");
    }
}

/// What a neighbour announces (docs/bus.md, "Finding each other"): a line
/// with the name, then the TXT record. A name that reads is written back as
/// it was, and so are the marks; no device of the group is recognized.
pub fn announcement(data: &[u8]) {
    use crate::bus::recognition::{Marks, Place, Recognition, Secret, txt};
    let Some(end) = data.iter().position(|b| *b == b'\n') else { return };
    let (name, record) = data.split_at(end);
    let record = record.split_first().map_or(record, |(_, r)| r);
    let place = core::str::from_utf8(name).ok().and_then(|n| Place::of(n, 8764));
    if let Some(place) = &place {
        let digits: alloc::string::String = place.name.iter().map(|b| alloc::format!("{b:02x}")).collect();
        assert!(name.starts_with(digits.as_bytes()), "took a name that does not write back");
    }
    let Some(text) = txt(record, "m") else { return };
    let Some(marks) = Marks::read(text) else { return };
    assert_eq!(marks.text(), text, "took marks that do not write back");
    let mut by = Recognition::default();
    by.know(Some(&Secret::new([1; 32])), Some(&Secret::new([2; 32])), None);
    if let Some(place) = &place {
        assert!(!by.fits(place, &marks, 0), "recognized marks nobody of the group made");
        let _ = by.clock_off(place, &marks, 0);
    }
}

/// What a neighbour sends over a connection it made (docs/bus.md): in pieces
/// whose sizes the first byte picks, after the proof when that byte is odd.
/// Without the proof nothing reaches the bus and nothing is answered, and
/// how the bytes were cut changes nothing.
pub fn connection(data: &[u8]) {
    use crate::bus::link::{Act, Links, Way};
    use crate::bus::recognition::{DIAL, Exported, Secret, Shared};
    use core::net::{IpAddr, Ipv4Addr};
    let Some((&step, data)) = data.split_first() else { return };
    let proves = step % 2 == 1;
    let exported = Exported::new([3; 32]);
    let by = Shared::default();
    by.lock().know(Some(&Secret::new([1; 32])), None, None);
    let dial = by.lock().dial(&exported, None);
    let run = |size: usize| {
        let mut l = Links::default();
        l.recognize(&by);
        let c = l.accepted(IpAddr::V4(Ipv4Addr::new(192, 168, 0, 9))).expect("the first connection is taken");
        assert!(l.opened(0, c, [3; 32], exported.clone(), Way::Group), "an open connection");
        if proves {
            let length = u32::try_from(DIAL).unwrap_or_default().to_be_bytes();
            l.came(0, c, &length);
            l.came(0, c, &dial);
        }
        data.chunks(size).for_each(|piece| l.came(1, c, piece));
        let got: Vec<Vec<u8>> = core::iter::from_fn(|| l.receive(1)).map(|(_, m)| m).collect();
        let answers = core::iter::from_fn(|| l.act()).filter(|a| matches!(a, Act::Write(..))).count();
        (got, answers)
    };
    let (got, answers) = run(usize::from(step).max(1));
    if !proves {
        assert!(got.is_empty() && answers == 0, "an end that proved nothing was heard");
    }
    assert_eq!(run(data.len().max(1)), (got, answers), "the messages depend on how the bytes came");
}

/// A web server's certificate chain compressed with Brotli, whose length the
/// first two bytes announce: a client unpacks it before it knows the server.
#[cfg(feature = "web")]
pub fn chain(data: &[u8]) {
    let Some((announced, packed)) = data.split_first_chunk::<2>() else { return };
    let mut chain = alloc::vec![0; usize::from(u16::from_be_bytes(*announced))];
    let _ = crate::tls::unpack_chain(packed, &mut chain);
}

/// The heads of one direction of an HTTP/2 connection: blocks of HPACK, each
/// behind its length in one byte. What is read is written and read again.
#[cfg(feature = "web")]
pub fn hpack(data: &[u8]) {
    use crate::http2::{Decoder, Encoder, Kind};
    const MOST: usize = 16 << 10;
    let (mut decoder, mut encoder, mut again) = (Decoder::new(4096), Encoder::default(), Decoder::new(0));
    let mut rest = data;
    while let Some((len, more)) = rest.split_first() {
        let (block, more) = more.split_at(usize::from(*len).min(more.len()));
        rest = more;
        let Ok(got) = decoder.block(block, MOST) else { return };
        let fields = got.fields.iter().map(|(n, v)| (&**n, &**v, if v.len() > 9 { Kind::Secret } else { Kind::Plain }));
        let block = encoder.block(fields);
        assert_eq!(again.block(&block, MOST).map(|b| b.fields), Ok(got.fields));
    }
}

/// Both sides of an HTTP/2 connection against a peer that sends anything. The
/// first byte says which side, whether the peer begins as it must, and whether
/// the caller answers; the second one the size of the pieces.
#[cfg(feature = "web")]
pub fn http2(data: &[u8]) {
    use crate::http2::{Connection, Event, Limits};
    let Some(([how, size], data)) = data.split_first_chunk() else { return };
    let limits = Limits { stream_window: 65_535, connection_window: 100_000, queue: 1000, ..Limits::SERVER };
    let begin = || {
        let mut c = if how & 1 == 0 { Connection::server(limits) } else { Connection::client(limits) };
        if how & 1 == 1 {
            for end in [false, true] {
                c.request("POST", "h", "/", &[], end).expect("a new connection takes a request");
            }
        }
        if how & 2 == 0 {
            if how & 1 == 0 {
                c.feed(0, b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n").expect("the preface");
            }
            c.feed(0, &[0, 0, 0, 4, 0, 0, 0, 0, 0]).expect("empty settings");
        }
        c
    };
    let events = |c: &mut Connection| core::iter::from_fn(|| c.event()).collect::<Vec<_>>();
    let mut whole = begin();
    let mut pieces = begin();
    if how & 4 == 0 {
        // Pieces of any size say the same. What waits to be sent is limited after
        // each piece, so an end for that is not compared.
        let one = whole.feed(0, data);
        let many = data.chunks(usize::from(*size).max(1)).try_for_each(|part| pieces.feed(0, part));
        if whole.take_outgoing(usize::MAX).len() < 200 << 10 {
            assert_eq!(one, many);
            assert_eq!(events(&mut whole), events(&mut pieces));
        }
        return;
    }
    // A caller that answers, resets and reads.
    for (i, part) in (0u64..).zip(data.chunks(usize::from(*size).max(1))) {
        let fed = pieces.feed(i.saturating_mul(10), part);
        for event in events(&mut pieces) {
            match event {
                Event::Request { stream, head } => {
                    let end = head.path.len() & 1 == 0;
                    let _ = pieces.respond(stream, 200, &[("a", "b")], end);
                    let _ = pieces.send(stream, &head.path, end);
                }
                Event::Data { stream, data } => {
                    pieces.consumed(stream, data.len());
                    let _ = pieces.send(stream, &data, data.len() & 1 == 0);
                    if data.len() == 7 {
                        pieces.reset(stream, crate::http2::Code::CANCEL);
                    }
                }
                Event::End { stream } => drop(pieces.send(stream, b"end", true)),
                Event::Response { .. } => drop(pieces.request("GET", "h", "/", &[], true)),
                _ => {}
            }
        }
        assert!(pieces.open_streams() <= limits.streams as usize);
        let out = pieces.take_outgoing(4096);
        assert!(out.len() <= 4096);
        if fed.is_err() {
            break;
        }
    }
    assert!(pieces.waiting(1).unwrap_or(0) <= limits.queue);
}
