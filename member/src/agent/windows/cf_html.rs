// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Windows' clipboard format for formatted text, "HTML Format" (CF_HTML):
//! UTF-8 with a header of byte offsets, where the document starts and ends,
//! and where the fragment that was copied does, between the comments
//! <!--StartFragment--> and <!--EndFragment-->.

const START_FRAGMENT: &str = "<!--StartFragment-->";
const END_FRAGMENT: &str = "<!--EndFragment-->";

/// The document of a CF_HTML block, or its fragment when the block names no
/// document; None without valid offsets.
pub fn parse(data: &[u8]) -> Option<&[u8]> {
    let end = data.iter().rposition(|b| *b != 0).map_or(0, |i| i + 1);
    let data = &data[..end];
    let header = || data.split_inclusive(|b| *b == b'\n').map_while(field);
    let offset = |key: &[u8]| header().filter(|(k, _)| *k == key).filter_map(|(_, n)| n).last();
    let part = |start: &[u8], end: &[u8]| {
        let (start, end) = (offset(start)?, offset(end)?);
        data.get(start..end)
    };
    part(b"StartHTML", b"EndHTML").or_else(|| part(b"StartFragment", b"EndFragment"))
}

/// The key of a whole line of the header, and its offset if it has one: a
/// document the block does not name is at -1.
fn field(line: &[u8]) -> Option<(&[u8], Option<usize>)> {
    let line = line.strip_suffix(b"\n")?;
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    let colon = line.iter().position(|b| *b == b':').filter(|_| !line.starts_with(b"<"))?;
    let n = std::str::from_utf8(&line[colon + 1..]).ok().and_then(|n| n.parse().ok());
    Some((&line[..colon], n))
}

/// The CF_HTML block of formatted text: the text as the document, with
/// fragment comments around all of its body when it has none of its own.
pub fn make(html: &str) -> Vec<u8> {
    let own = html.contains(START_FRAGMENT) && html.contains(END_FRAGMENT);
    let html = if own {
        html.to_string()
    } else {
        format!("<html><body>\r\n{START_FRAGMENT}{html}{END_FRAGMENT}\r\n</body></html>")
    };
    let header = |html: usize, end: usize, start_fragment: usize, end_fragment: usize| {
        format!(
            "Version:0.9\r\nStartHTML:{html:010}\r\nEndHTML:{end:010}\r\n\
             StartFragment:{start_fragment:010}\r\nEndFragment:{end_fragment:010}\r\n"
        )
    };
    let n = header(0, 0, 0, 0).len();
    let start = html.find(START_FRAGMENT).map_or(0, |i| i + START_FRAGMENT.len());
    let end = html.rfind(END_FRAGMENT).unwrap_or(html.len());
    (header(n, n + html.len(), n + start, n + end) + &html).into_bytes()
}
