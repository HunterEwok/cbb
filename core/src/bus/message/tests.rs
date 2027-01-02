// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use alloc::format;
use alloc::vec;

use super::*;
use crate::bus::card::tests::card;
use crate::bus::limits::{INSIDE, bytes_of};

const OBJECT: Object = Object { sha256: [4; 32], length: 70_000 };
const MADE: Made = Made { age: 12, clock: 1 << 40 };

fn state() -> State {
    State {
        takes: Takes { copies: true, hidden: false, files: true, carries: Carries { paste: false, actions: true } },
        settings: 1 << 33,
        kept: Some(OBJECT),
        muted: Some(60),
        key: KeyPlace::File,
        form: "phone".into(),
        os: Some("linux".into()),
        os_version: Some("Debian 13".into()),
        mac: Some([2, 0, 0, 0, 0, 1]),
        card: Some(card(1, 2)),
        copy: Some(Edition { epoch: 3, state: 70_000 }),
        group: Some(OBJECT),
        release: Some(Release { keys: 7, channel: 1 << 33, set: OBJECT, archives: vec![[8; 32], [9; 32]] }),
    }
}

fn here(text: &str) -> Text {
    Text::Here(Zeroizing::new(text.into()))
}

fn copy(text: &str) -> Copy {
    Copy { id: Id([1; 16]), stamp: 1 << 40, made: MADE, text: Some(here(text)), hidden: false, html: None }
}

fn hidden(text: Option<&str>) -> Copy {
    Copy { hidden: true, text: text.map(here), ..copy("") }
}

fn local_secret() -> LocalSecret {
    let (secret, return_key) = (Zeroizing::new([5; 32]), Zeroizing::new([6; 32]));
    LocalSecret { number: Number { epoch: 2, count: 3 }, secret, return_key }
}

fn paste(what: What) -> Request {
    orders(Order::Paste(Paste { what, hidden: true, typed: false, enter: true }))
}

fn orders(order: Order) -> Request {
    Request::Do(Do { made: MADE, order })
}

fn offer(purpose: Purpose, list: List) -> Request {
    Request::Offer(Offer { id: Id([1; 16]), purpose, list, made: MADE })
}

fn bring(code: &str, secret: Option<AdminSecret>) -> Request {
    let code = carried::Code(Zeroizing::new(code.into()));
    Request::Code(Bring { number: Id([1; 16]), made: MADE, code, secret })
}

fn all() -> Vec<Request> {
    let long = "x".repeat(INSIDE);
    let little = State {
        kept: None,
        muted: None,
        key: KeyPlace::Unknown,
        os: None,
        os_version: None,
        mac: None,
        card: None,
        copy: None,
        group: None,
        release: None,
        ..state()
    };
    let formatted = |text, html| Request::Copy(Copy { text: Some(text), html: Some(html), ..copy("") });
    vec![
        Request::State(state().into()),
        Request::State(little.into()),
        Request::Clock,
        Request::Copy(copy("Grüße, 世界")),
        Request::Copy(copy("")),
        Request::Copy(copy(&long)),
        formatted(here("a"), here("<b>a</b>")),
        formatted(Text::Object(OBJECT), Text::Object(OBJECT)),
        Request::Copy(hidden(Some("hunter2"))),
        Request::Copy(hidden(None)),
        Request::Get(Get { object: OBJECT, from: 0, instead: None }),
        Request::Get(Get { object: OBJECT, from: u32::MAX, instead: Some(7) }),
        offer(Purpose::Files, List::Here(vec![7; INSIDE])),
        offer(Purpose::Paste, List::Object(OBJECT)),
        Request::Done(Id([1; 16]), Arrived::Saved),
        Request::Done(Id([1; 16]), Arrived::NoRoom),
        paste(What::Text(here(&long))),
        paste(What::Text(Text::Object(OBJECT))),
        paste(What::Offer(Id([3; 16]))),
        orders(Order::Action("lock".into())),
        orders(Order::Set(Set { switch: Switch::Mute, on: true, for_ms: MAX_FOR_MS })),
        bring(&"x".repeat(MAX_LINK), AdminSecret::from_bytes(&[9; 32])),
        bring("12345678", None),
        Request::CodeState(Id([1; 16])),
        Request::LocalSecret(local_secret()),
        Request::Leave,
    ]
}

/// The request with its field `key` replaced or added, or without it.
fn with(r: &Request, key: u16, v: Option<Value<'_>>) -> Read<Request> {
    let body = r.encode();
    let (first, rest) = body.split_first().unwrap();
    let Value::Map(mut fields) = cbor::decode(rest).unwrap() else { panic!("a map") };
    fields.retain(|(k, _)| *k != key);
    fields.extend(v.map(|v| (key, v)));
    fields.sort_by_key(|(k, _)| *k);
    Request::decode(r.protocol(), &framed(*first, &Value::Map(fields).encode()))
}

fn refused(r: &Request, key: u16, v: Value<'_>) -> Malformed {
    with(r, key, Some(v)).unwrap_err()
}

#[test]
fn every_message_reads_back() {
    for r in all() {
        assert_eq!(Request::decode(r.protocol(), &r.encode()), Ok(r));
    }
    let s = state();
    assert_eq!(State::decode(&s.encode()), Ok(s), "the answer to a state is one");
    for sure in [true, false] {
        let r = Reading { clock: 1, group: 1 << 40, error: 30, sure };
        assert_eq!(Reading::decode(&r.encode()), Ok(r));
    }
    for given in [Given::In(7), Given::Here(Zeroizing::new(vec![5; SHORT]))] {
        assert!(Given::decode(&given.encode()) == Ok(given));
    }
    let name = "x".repeat(64);
    for stands in [
        Stands::Open { wrong: false },
        Stands::Open { wrong: true },
        Stands::Asks { name: name.clone() },
        Stands::In { name, device: DeviceId([7; 32]) },
        Stands::Refused,
        Stands::Closed(Why::Late),
        Stands::Closed(Why::Unsaved),
        Stands::Closed(Why::Ended),
    ] {
        assert!(stands.encode().len() <= bytes_of(1));
        assert_eq!(Stands::decode(&stands.encode()), Ok(stands));
    }
    for lost in [vec![], vec![(1, 1); ROWS]] {
        let t = Took { transfer: 7, up_to: 9, lost };
        assert_eq!(Took::decode(&t.encode()), Ok(t));
    }
}

/// Each request fits what its protocol takes, and the bus gives it as often as it
/// may be done.
#[test]
fn a_message_fits_its_protocol() {
    let is_once = |form: &RequestResponse<'_>| matches!(form.modes, RequestModes::All(RequestMode::AtMostOnce));
    let of = |r: &Request| {
        let p = PROTOCOLS.iter().find(|p| p.number == r.protocol()).unwrap();
        let Form::RequestResponse(form) = p.form else { panic!("requests") };
        form
    };
    for r in all() {
        let form = of(&r);
        assert!(r.encode().len() <= bytes_of(form.longest_request), "{r:?}");
        assert!(r.answer() <= form.longest_response, "{r:?}");
        let once = matches!(r, Request::Copy(_) | Request::Get(_) | Request::Offer(_) | Request::Done(..))
            || matches!(r, Request::Do(_) | Request::Code(_));
        assert_eq!(is_once(&form), once, "{r:?}");
    }
    let all = PROTOCOLS.iter().filter(|p| matches!(&p.form, Form::RequestResponse(r) if is_once(r)));
    assert_eq!(all.count(), ONCE);
    let took = Took { transfer: u32::MAX, up_to: u32::MAX, lost: vec![(u32::MAX, u32::MAX); ROWS] };
    assert!(took.encode().len() <= bytes_of(1));
    assert!(Given::Here(Zeroizing::new(vec![0; SHORT])).encode().len() <= bytes_of(STATE));
}

/// The bytes themselves, which every version of the messages has to write.
#[test]
fn the_bytes_of_a_message_stay_the_same() {
    let id = |n: u8| [&[0x00, 0x50][..], &[n; 16]].concat();
    let copy = Copy { stamp: 300, made: Made { age: 2, clock: 9 }, html: Some(here("b")), ..copy("a") };
    let want = [&[1, 0xA6][..], &id(1), &[1, 0x19, 1, 44, 2, 2, 3, 0x61, b'a', 5, 9, 7, 0x61, b'b']].concat();
    assert_eq!(*Request::Copy(copy).encode(), want);
    let of = |r: Request| r.encode().to_vec();
    assert_eq!(of(Request::Clock), [2, 0xA0]);
    assert_eq!(of(Request::Leave), [3, 0xA0]);
    assert_eq!(of(Request::Done(Id([7; 16]), Arrived::Failed)), [&[3, 0xA2][..], &id(7), &[1, 3]].concat());
    let get = Get { object: Object { sha256: [4; 32], length: 9 }, from: 5, instead: Some(6) };
    let object = [&[0x82, 0x58, 32][..], &[4; 32], &[9]].concat();
    assert_eq!(of(Request::Get(get)), [&[1, 0xA3, 0][..], &object, &[1, 5, 2, 6]].concat());
    let set =
        Do { made: Made { age: 2, clock: 9 }, order: Order::Set(Set { switch: Switch::Mute, on: true, for_ms: 60 }) };
    let mute = u8::try_from(Switch::Mute.number()).unwrap();
    assert_eq!(of(Request::Do(set)), [1, 0xA6, 0, 2, 1, 9, 3, 3, 4, mute, 5, 1, 6, 0x18, 60]);
    let took = Took { transfer: 1, up_to: 2, lost: vec![(3, 4)] };
    assert_eq!(*took.encode(), [4, 0xA3, 0, 1, 1, 2, 2, 0x81, 0x82, 3, 4]);
    assert_eq!(*Given::In(5).encode(), [0xA1, 0, 5]);
}

/// A message has one encoding: another one of the same fields is no message, so
/// that no two readers can take it differently.
#[test]
fn a_message_in_another_encoding_is_refused() {
    let id = [7; 16];
    let of =
        |head: &[u8], tail: &[u8]| Request::decode(protocol::OBJECT, &[&[3][..], head, &[0x50], &id, tail].concat());
    assert_eq!(of(&[0xA2, 0], &[1, 1]), Ok(Request::Done(Id(id), Arrived::Saved)));
    for (what, head, tail) in [
        ("a number in more bytes than it needs", &[0xA2, 0][..], &[1, 0x18, 1][..]),
        ("a key in more bytes than it needs", &[0xA2, 0x18, 0], &[1, 1]),
        ("the count in more bytes than it needs", &[0xB8, 2, 0], &[1, 1]),
        ("a map without its count", &[0xBF, 0], &[1, 1, 0xFF]),
        ("a key twice", &[0xA3, 0], &[1, 1, 1, 2]),
        ("a byte after the end", &[0xA2, 0], &[1, 1, 0]),
        ("keys out of order", &[0xA2, 1, 1, 0], &[]),
    ] {
        assert!(matches!(of(head, tail), Err(Malformed::Cbor(_))), "{what}");
    }
}

#[test]
fn unknown_fields_are_passed_over_and_unknown_requests_named() {
    for r in all() {
        assert_eq!(with(&r, 900, Some(Value::Uint(1))), Ok(r.clone()));
        let mut later = r.encode();
        later[0] = 200;
        assert_eq!(Request::decode(r.protocol(), &later), Err(Malformed::Unknown), "{r:?}");
        // The same body on another protocol is another request, or none.
        assert_ne!(Request::decode(protocol::CONTENT, &r.encode()), Ok(r));
    }
    assert_eq!(Malformed::Unknown.code(), ErrorCode::NOT_SUPPORTED);
    assert_eq!(Malformed::Field("x").code(), ErrorCode::MALFORMED_REQUEST);
    let later = [
        (offer(Purpose::Files, List::Object(OBJECT)), 1, "a purpose"),
        (orders(Order::Action("lock".into())), 3, "an order"),
        (orders(Order::Set(Set { switch: Switch::Mute, on: true, for_ms: 0 })), 4, "a switch"),
    ];
    for (r, key, what) in later {
        assert_eq!(refused(&r, key, Value::Uint(99)), Malformed::Unknown, "{what} of a later version");
    }
}

#[test]
fn broken_messages_are_refused() {
    let of = |r: &Request, cases: &[(u16, Value<'_>, &'static str)]| {
        for (key, v, rule) in cases {
            assert_eq!(refused(r, *key, v.clone()), Malformed::Field(rule), "{key}, {rule}");
        }
    };
    let row = |sha256: &'static [u8], length| Value::Array(vec![Value::Bytes(sha256), Value::Uint(length)]);
    let (good, short) = (&[4; 32][..], &[4; 31][..]);
    let long = "x".repeat(INSIDE + 1);
    let most = |n: usize| u64::try_from(n).unwrap();
    of(
        &Request::Copy(copy("x")),
        &[
            (0, Value::Bytes(&[1; 15]), "copy/id"),
            (3, Value::Text(&long), "copy/text"),
            (3, Value::Uint(1), "copy/text"),
            (4, row(good, 9), "copy/text"),
            (6, Value::Uint(2), "copy/hidden"),
            (7, Value::Bytes(&[1]), "copy/html"),
            (8, row(good, most(MAX_HTML) + 1), "copy/html"),
        ],
    );
    let object = Request::Copy(Copy { text: Some(Text::Object(OBJECT)), ..copy("") });
    of(
        &object,
        &[
            (4, row(good, most(MAX_TEXT) + 1), "copy/text"),
            (4, row(good, 0), "copy/text"),
            (4, row(short, 9), "copy/text"),
            (4, Value::Array(vec![]), "copy/text"),
        ],
    );
    assert_eq!(with(&object, 4, None), Err(Malformed::Field("copy/text")), "a copy of nothing");
    assert_eq!(refused(&Request::Copy(hidden(Some("x"))), 7, Value::Text("x")), Malformed::Field("copy/text"));

    let p = paste(What::Text(here("x")));
    of(
        &p,
        &[
            (4, Value::Text(&long), "do/text"),
            (5, row(good, 9), "do/text"),
            (6, Value::Bytes(&[1; 16]), "do/paste"),
            (7, Value::Uint(2), "do/how"),
            (0, Value::Text("x"), "age"),
        ],
    );
    let longer = paste(What::Text(Text::Object(OBJECT)));
    of(&longer, &[(5, row(good, most(MAX_PASTE) + 1), "do/text")]);
    let long_name = "x".repeat(MAX_ACTION + 1);
    of(
        &orders(Order::Action("lock".into())),
        &[(4, Value::Text(""), "do/action"), (4, Value::Text(&long_name), "do/action")],
    );
    let set = orders(Order::Set(Set { switch: Switch::Mute, on: true, for_ms: 0 }));
    of(&set, &[(5, Value::Uint(2), "do/on"), (6, Value::Uint(MAX_FOR_MS + 1), "do/for")]);

    let files = offer(Purpose::Files, List::Here(vec![1]));
    let list = vec![1; INSIDE + 1];
    of(
        &files,
        &[
            (2, Value::Bytes(&[]), "offer/list"),
            (2, Value::Bytes(&list), "offer/list"),
            (3, row(good, 9), "offer/list"),
            (0, Value::Uint(1), "offer/id"),
        ],
    );
    of(&offer(Purpose::Files, List::Object(OBJECT)), &[(3, row(good, most(LIST) + 1), "offer/list")]);
    of(
        &Request::Done(Id([1; 16]), Arrived::Saved),
        &[(1, Value::Uint(0), "done/how"), (1, Value::Uint(9), "done/how")],
    );
    of(
        &Request::Get(Get { object: OBJECT, from: 0, instead: None }),
        &[(0, row(good, 0), "get/object"), (1, Value::Uint(1 << 32), "get/from"), (2, Value::Text("x"), "get/instead")],
    );
    of(
        &Request::LocalSecret(local_secret()),
        &[
            (0, Value::Uint(1 << 16), "local/epoch"),
            (1, Value::Uint(1 << 32), "local/count"),
            (2, Value::Bytes(&[5; 31]), "local/secret"),
            (2, Value::Text("x"), "local/secret"),
            (3, Value::Bytes(&[6; 33]), "local/return_key"),
        ],
    );
    let long_code = "x".repeat(MAX_LINK + 1);
    of(
        &bring("12345678", None),
        &[
            (2, Value::Bytes(&[1; 15]), "code/number"),
            (3, Value::Text(""), "code/code"),
            (3, Value::Text(&long_code), "code/code"),
            (4, Value::Bytes(&[1; 31]), "code/secret"),
            (4, Value::Text("x"), "code/secret"),
        ],
    );
    of(&Request::CodeState(Id([1; 16])), &[(0, Value::Bytes(&[1; 17]), "code/number")]);
    of(
        &Request::State(state().into()),
        &[
            (11, Value::Uint(1), "state/copy"),
            (11, Value::Array(vec![Value::Uint(1 << 16), Value::Uint(1)]), "state/copy"),
            (11, Value::Array(vec![Value::Uint(1), Value::Uint(1 << 32)]), "state/copy"),
            (12, row(good, most(MAX_COPY) + 1), "state/group"),
        ],
    );
    for body in [&[][..], &[1], &[1, 1], &[1, 0x80]] {
        assert!(Request::decode(protocol::COPY, body).is_err(), "{body:?}");
    }

    // The answers.
    let stands = |m| Stands::decode(&Value::Map(m).encode());
    let is = |n| (0, Value::Uint(n));
    assert_eq!(stands(vec![is(3), (2, Value::Text("x"))]), Err(Malformed::Field("code/device")));
    assert_eq!(stands(vec![is(2)]), Err(Malformed::Field("code/name")));
    assert_eq!(stands(vec![is(6)]), Err(Malformed::Unknown), "of a later version");
    assert_eq!(stands(vec![is(5), (4, Value::Uint(99))]), Ok(Stands::Closed(Why::Ended)), "it is over in any case");
    let given = |v| Given::decode(&Value::Map(vec![v]).encode()).err();
    let whole = vec![0; SHORT + 1];
    assert_eq!(given((1, Value::Bytes(&[]))), Some(Malformed::Field("get/bytes")));
    assert_eq!(given((1, Value::Bytes(&whole))), Some(Malformed::Field("get/bytes")));
    assert_eq!(given((0, Value::Uint(1 << 32))), Some(Malformed::Field("get/transfer")));
    for lost in [vec![(1, 1); ROWS + 1], vec![(0, 1)], vec![(5, 4)]] {
        let took = Took { transfer: 1, up_to: 1, lost };
        assert_eq!(Took::decode(&took.encode()), Err(Malformed::Field("took/lost")));
    }
}

/// What a device says of itself, from the examples every reader shares.
#[test]
fn a_state_names_its_system_or_is_refused() {
    #[derive(serde::Deserialize)]
    struct Example {
        what: String,
        message: String,
        os: Option<String>,
        os_version: Option<String>,
        mac: Option<String>,
        #[serde(default)]
        paste: bool,
        #[serde(default)]
        actions: bool,
        #[serde(default)]
        files: bool,
        muted: Option<u64>,
        release: Option<ItsRelease>,
        #[serde(default)]
        key: u8,
        refused: Option<String>,
    }
    #[derive(serde::Deserialize, Debug, PartialEq)]
    struct ItsRelease {
        keys: u64,
        channel: u64,
        sha256: String,
        length: u64,
        archives: Vec<String>,
    }
    let its = |r: Release| ItsRelease {
        keys: r.keys,
        channel: r.channel,
        sha256: crate::bytes::hex(&r.set.sha256),
        length: r.set.length,
        archives: r.archives.iter().map(|a| crate::bytes::hex(a)).collect(),
    };
    let examples: Vec<Example> =
        serde_json::from_str(include_str!("../../../../testdata/bus/state.json")).expect("the examples");
    for e in examples {
        let digits = |i| u8::from_str_radix(&e.message[i..i + 2], 16).unwrap();
        let bytes: Vec<u8> = (0..e.message.len()).step_by(2).map(digits).collect();
        let r = match (Request::decode(protocol::STATE, &bytes), &e.refused) {
            (Ok(r), None) => r,
            (Err(rule), Some(want)) => {
                assert_eq!(rule.to_string(), *want, "{}", e.what);
                continue;
            }
            (got, _) => panic!("{}: {got:?}", e.what),
        };
        assert_eq!(*r.encode(), bytes, "{}", e.what);
        let Request::State(s) = r else { panic!("{}: a state", e.what) };
        let mac = s.mac.map(|m| m.map(|b| crate::bytes::hex(&[b])).join(":"));
        assert_eq!((s.os, s.os_version, mac), (e.os, e.os_version, e.mac), "{}", e.what);
        assert_eq!(s.takes.carries, Carries { paste: e.paste, actions: e.actions }, "{}", e.what);
        assert_eq!((s.takes.files, s.muted), (e.files, e.muted), "{}", e.what);
        assert_eq!(s.release.map(its), e.release, "{}", e.what);
        assert_eq!(s.key.number(), e.key, "{}", e.what);
    }
}

#[test]
fn a_key_place_nobody_knows_is_unknown() {
    let r = Request::State(state().into());
    let read = |v| match with(&r, 5, Some(v)) {
        Ok(Request::State(s)) => Ok(s.key),
        Ok(_) => panic!("a state reads as another message"),
        Err(e) => Err(e),
    };
    assert_eq!(read(Value::Uint(2)), Ok(KeyPlace::Hardware));
    assert_eq!(read(Value::Uint(3)), Ok(KeyPlace::Unknown));
    assert_eq!(read(Value::Uint(258)), Ok(KeyPlace::Unknown), "no number is cut to one that is known");
    assert_eq!(read(Value::Text("hardware")), Err(Malformed::Field("state/key")));
}

/// What a person copies or sends, and the secrets, stand in no log.
#[test]
fn a_message_never_shows_what_is_in_it() {
    let list = List::Here(b"hunter2".to_vec());
    for r in [
        Request::Copy(copy("hunter2")),
        Request::Copy(Copy { html: Some(here("hunter2")), ..copy("") }),
        Request::Copy(hidden(Some("hunter2"))),
        paste(What::Text(here("hunter2"))),
        offer(Purpose::Files, list),
        bring("hunter2", None),
    ] {
        let shown = format!("{r:?}");
        assert!(!shown.contains("hunter2") && !shown.contains("104, 117"), "{shown}");
    }
    let shown = format!("{:?}", Request::Copy(Copy { text: Some(Text::Object(OBJECT)), ..copy("") }));
    assert!(!shown.contains("4, 4"), "the hash says which text it is: {shown}");
    let shown = format!("{:?}", Request::LocalSecret(local_secret()));
    assert!(!shown.contains("5, 5") && !shown.contains("6, 6"), "a local secret is shown");
    let shown = format!("{:?}", bring("1", AdminSecret::from_bytes(&[5; 32])));
    assert!(!shown.contains("5, 5"), "what opens the owner key is shown");
}

/// Every word of a refusal has its own code, and comes back from it.
#[test]
fn a_word_goes_as_a_code_and_comes_back() {
    for word in refusal::ALL {
        let code = code_of(word);
        // The sender's own word, which no device sends.
        let own = word == refusal::NO_ANSWER;
        assert_eq!((word_of(code) == word, code == ErrorCode::EXECUTION_FAILED), (!own, own), "{word}");
    }
    let mut codes: Vec<u16> = WORDS.iter().map(|(_, c)| c.value()).collect();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), WORDS.len());
    assert_eq!((code_of("no such word"), word_of(ErrorCode::EXECUTION_FAILED)), (ErrorCode::EXECUTION_FAILED, ""));
}

/// A log names a copy by eight hexadecimal digits, zeros too: who reads the log
/// finds a copy by them.
#[test]
fn a_log_names_an_id_by_eight_digits() {
    let mut id = [0xee; 16];
    id[..5].copy_from_slice(&[0x00, 0x0a, 0xf0, 0x07, 0x99]);
    assert_eq!(Id(id).to_string(), "000af007");
}
