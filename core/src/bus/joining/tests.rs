// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use alloc::format;
use alloc::string::ToString;
use alloc::vec;

use super::*;

fn places() -> Vec<SocketAddr> {
    ["192.168.1.7:8764", "[fe80::1]:8764", "[2001:db8::2]:1"].map(|a| a.parse().unwrap()).to_vec()
}

fn joiner() -> Link {
    Link::Joiner { code: Zeroizing::new((0..71).collect()), addrs: places() }
}

fn host() -> Link {
    let code: Vec<u8> = (0..200).collect();
    Link::host(&code, places()).unwrap()
}

fn code_of(e: Result<Link, Error>) -> String {
    e.err().unwrap().code().to_string()
}

#[test]
fn links_there_and_back() {
    for link in [joiner(), host()] {
        assert!(Link::read(&link.text()).unwrap() == link);
        assert!(Link::read(&format!(" {}\n", *link.text())).unwrap() == link, "as it is copied");
    }
    assert!(joiner().text().starts_with("cbb://joiner?") && host().text().starts_with("cbb://pair?"));
    let Link::Host { secret, .. } = host() else { panic!() };
    assert_eq!(*secret, core::array::from_fn(|i| u8::try_from(i + 7).unwrap()));

    // A device with many addresses names the first ones.
    let many = Link::Joiner { code: Zeroizing::new(vec![1]), addrs: vec![places()[0]; 9] };
    let Link::Joiner { addrs, .. } = Link::read(&many.text()).unwrap() else { panic!() };
    assert_eq!(addrs.len(), MAX_ADDRS);
}

/// The code of a device without an address is one for the app that reaches it, and
/// says which device that is.
#[test]
fn the_code_of_a_watch_names_its_key() {
    let code: Vec<u8> = (0..71).collect();
    let link = |code: &[u8]| Link::Joiner { code: Zeroizing::new(code.to_vec()), addrs: Vec::new() };
    let text = link(&code).text();
    assert!(text.starts_with("cbb://watch?"));
    assert!(Link::read(&text).unwrap() == link(&code));
    assert_eq!(Link::watch(&text), Some(DeviceId(core::array::from_fn(|i| u8::try_from(i + 39).unwrap()))));
    // The secret of a code says nothing of its device.
    let mut other = code.clone();
    other[10] = 0;
    assert_eq!(Link::watch(&link(&other).text()), Link::watch(&text));
    for short in [0, 7, 39, 70] {
        assert_eq!(Link::watch(&link(&code[..short]).text()), None, "{short}");
    }
    for line in [joiner().text(), host().text(), "cbb://watch?".to_string().into()] {
        assert_eq!(Link::watch(&line), None);
    }
    // One with an address is not a watch's.
    let named = joiner().text().replace("joiner", "watch");
    assert_eq!(code_of(Link::read(&named)), "join/not_code");
}

#[test]
fn a_damaged_link_is_no_link() {
    for link in [joiner(), host()] {
        let (start, rest) = link.text().split_once('?').map(|(s, r)| (s.to_string(), r.to_string())).unwrap();
        let bytes = URL_SAFE_NO_PAD.decode(&rest).unwrap();
        let line = |b: &[u8]| format!("{start}?{}", URL_SAFE_NO_PAD.encode(b));
        // Where a whole address ends the rest may be missing: nothing says how
        // many there are.
        let whole = [0, 19, 38, 45].map(|n| bytes.len() - n);
        for n in 0..bytes.len() {
            let read = Link::read(&line(&bytes[..n]));
            assert_eq!(read.is_ok(), whole.contains(&n), "{n} of {}", bytes.len());
        }
        let mut newer = bytes.clone();
        newer[0] = 2;
        assert_eq!(code_of(Link::read(&line(&newer))), "join/newer");
        let more = [bytes.as_slice(), &[4, 1, 2, 3, 4, 0, 1].repeat(4)].concat();
        assert_eq!(code_of(Link::read(&line(&more))), "join/not_code", "too many addresses");
        assert_eq!(code_of(Link::read(&format!("{start}?{rest}*"))), "join/not_code");
    }
    let long = format!("cbb://joiner?{}", "A".repeat(MAX_LINK));
    for other in ["", "cbb://", "https://example.com", "12345678", &long] {
        assert_eq!(code_of(Link::read(other)), "join/not_code", "{other}");
    }
}

#[test]
fn the_digits_as_a_person_types_them() {
    for good in ["12345678", " 1234 5678 ", "1234-5678", "1234\u{a0}5678", "١٢٣٤٥٦٧٨", "۱۲۳۴۵۶۷۸", "१२३४५६७८"]
    {
        assert_eq!(typed(good).unwrap().as_slice(), b"12345678", "{good}");
    }
    for bad in ["", " ", "1234567a", "12345678901234567", "½", "①"] {
        assert_eq!(typed(bad).unwrap_err().code(), "join/digits", "{bad}");
    }
}

#[test]
fn the_name_of_a_new_device_is_shown_without_tricks() {
    assert_eq!(clean(" Phone "), "Phone");
    assert_eq!(clean("電話 📱"), "電話 📱");
    assert_eq!(clean("Pho\u{202e}ne\n\u{7}"), "Phone");
    for nothing in ["", "  ", "\u{200b}", "\u{202e}\u{202c}"] {
        assert_eq!(clean(nothing), "?");
    }
    let long = clean(&"é".repeat(1_000));
    assert!(long.len() <= 64 && long.chars().all(|c| c == 'é') && !long.is_empty());
}

#[test]
fn words() {
    let code: Vec<u8> = (0..=255).collect();
    let all = [Word::Code([7; 32]), Word::Digits, Word::Ask([9; 32]), Word::Rest(code), Word::Wrong, Word::Refused];
    for word in all {
        let said = word.encode();
        assert!(is_word(&said));
        assert_eq!(Word::decode(&said), Some(word));
    }
    for unknown in [&[][..], &[0], &[0, 7], &[0, 2, 0], &[0, 1, 1], &[0, 3], &[0, 5, 9], &[1, 0, 18]] {
        assert_eq!(Word::decode(unknown), None, "{unknown:?}");
    }
}

/// No message of the bus is taken for a word of the door, nor a word for one
/// of the bus.
#[test]
fn no_message_of_the_bus_is_a_word() {
    for kind in 0..=255 {
        assert!(!is_word(&[1, 0, kind, 0, 0]));
    }
    assert!(MessageKind::of_message(&[0, 1, 2, 0, 0, 0, 0]).is_none(), "what begins with a zero is none of the bus");
}
