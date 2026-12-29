// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use alloc::vec::Vec;

use super::frame::{self, Head, PREFACE};
use super::*;

/// One frame as bytes.
fn frame(kind: u8, flags: u8, stream: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    frame::put(&mut out, kind, flags, stream, payload);
    out
}

/// The frames in these bytes.
fn frames(mut b: &[u8]) -> Vec<(Head, Vec<u8>)> {
    let mut out = Vec::new();
    while let Some((head, rest)) = b.split_first_chunk() {
        let head = Head::read(head);
        let (payload, rest) = rest.split_at(head.len);
        out.push((head, payload.to_vec()));
        b = rest;
    }
    assert!(b.is_empty(), "a cut frame");
    out
}

fn setting(id: u16, value: u32) -> Vec<u8> {
    [&id.to_be_bytes()[..], &value.to_be_bytes()].concat()
}

fn events(c: &mut Connection) -> Vec<Event> {
    core::iter::from_fn(|| c.event()).collect()
}

/// Everything that waits for the line.
fn sent(c: &mut Connection) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let part = c.take_outgoing(16 << 10);
        if part.is_empty() {
            return out;
        }
        out.extend_from_slice(&part);
    }
}

/// A client and a server that know each other's settings.
fn pair(client: Limits, server: Limits) -> (Connection, Connection) {
    let (mut c, mut s) = (Connection::client(client), Connection::server(server));
    pump(&mut c, &mut s);
    assert_eq!((events(&mut c), events(&mut s)), (vec![], vec![]));
    (c, s)
}

/// Carries what waits both ways until nothing does.
fn pump(c: &mut Connection, s: &mut Connection) {
    loop {
        let (a, b) = (sent(c), sent(s));
        if a.is_empty() && b.is_empty() {
            return;
        }
        s.feed(0, &a).unwrap();
        c.feed(0, &b).unwrap();
    }
}

/// A server that a client's preface and settings reached, and took them.
fn server(limits: Limits) -> Connection {
    let mut s = Connection::server(limits);
    s.feed(0, PREFACE).unwrap();
    s.feed(0, &frame(frame::SETTINGS, 0, 0, &[])).unwrap();
    sent(&mut s);
    s
}

/// A client whose server sent its settings, with one request, whose body is open.
fn client_with_request() -> Connection {
    let mut c = Connection::client(Limits::CLIENT);
    c.feed(0, &frame(frame::SETTINGS, 0, 0, &[])).unwrap();
    assert_eq!(c.request("POST", "example.test", "/", &[], false), Ok(1));
    sent(&mut c);
    c
}

/// The block of a GET of `/`, in the static table's numbers.
const GET: [u8; 5] = [0x82, 0x87, 0x84, 0x01, 0x00];

fn get() -> Vec<u8> {
    let mut block = GET.to_vec();
    block[4] = 1;
    block.push(b'h');
    block
}

fn ask(stream: u32) -> Vec<u8> {
    frame(frame::HEADERS, frame::END_HEADERS | frame::END_STREAM, stream, &get())
}

fn names(fields: &[Field]) -> Vec<(&str, &str)> {
    let text = |t| core::str::from_utf8(t).unwrap();
    fields.iter().map(|(n, v)| (text(n), text(v))).collect()
}

/// The reset that the connection sent for a stream, or None.
fn reset_of(c: &mut Connection, stream: u32) -> Option<Code> {
    let all = frames(&sent(c));
    let one = all.iter().find(|(h, _)| h.kind == frame::RST_STREAM && h.stream == stream)?;
    Some(Code(u32::from_be_bytes(one.1[..].try_into().unwrap())))
}

/// The client begins with its settings and the window of the connection.
#[test]
fn a_client_begins_with_its_limits() {
    let first = sent(&mut Connection::client(Limits::CLIENT));
    let first = first.strip_prefix(&PREFACE[..]).unwrap();
    let want = [
        frame(
            frame::SETTINGS,
            0,
            0,
            &[setting(1, 65_536), setting(2, 0), setting(4, 6_291_456), setting(6, 262_144)].concat(),
        ),
        frame(frame::WINDOW_UPDATE, 0, 0, &0x00ef_0001u32.to_be_bytes()),
    ];
    assert_eq!(first, want.concat());
}

#[test]
fn a_request_and_its_answer() {
    let (mut c, mut s) = pair(Limits::CLIENT, Limits::SERVER);
    let fields = [("content-type", "application/cbor"), ("content-length", "5")];
    let id = c.request("POST", "example.test", "/way?x=1", &fields, false).unwrap();
    assert_eq!(c.send(id, b"hello", true), Ok(5));
    pump(&mut c, &mut s);
    let got = events(&mut s);
    let [Event::Request { stream: 1, head }, Event::Data { stream: 1, data }, Event::End { stream: 1 }] = &got[..]
    else {
        panic!("{got:?}")
    };
    assert_eq!((&*head.method, &*head.path, &*head.authority), (&b"POST"[..], &b"/way?x=1"[..], &b"example.test"[..]));
    assert_eq!(names(&head.fields), fields);
    assert_eq!(head.field("content-length"), Some(&b"5"[..]));
    assert_eq!(data, b"hello");
    s.consumed(id, 5);
    s.respond(id, 200, &[("x", "y")], false).unwrap();
    assert_eq!(s.respond(id, 200, &[], false), Err(Denied::Ended), "one answer");
    s.send(id, b"wor", false).unwrap();
    s.send(id, b"ld", false).unwrap();
    s.send(id, b"", true).unwrap();
    assert_eq!(s.send(id, b"more", true), Err(Denied::Ended));
    pump(&mut c, &mut s);
    let got = events(&mut c);
    let [Event::Response { stream: 1, head }, Event::Data { data, .. }, Event::End { stream: 1 }] = &got[..] else {
        panic!("{got:?}")
    };
    assert_eq!((head.status, names(&head.fields)), (200, vec![("x", "y")]));
    assert_eq!(data, b"world");
    assert_eq!((c.open_streams(), s.open_streams()), (0, 0));
}

/// Bytes in pieces of any size say the same.
#[test]
fn pieces_of_any_size() {
    let mut c = Connection::client(Limits::CLIENT);
    let id = c.request("PUT", "example.test", "/", &[], false).unwrap();
    c.send(id, &[7; 3000], true).unwrap();
    let all = sent(&mut c);
    let told = |size: usize| {
        let mut s = Connection::server(Limits::SERVER);
        all.chunks(size).for_each(|part| s.feed(0, part).unwrap());
        (events(&mut s), sent(&mut s))
    };
    let whole = told(all.len());
    assert_eq!(whole.0.len(), 3);
    for size in [1, 2, 9, 10, 1000] {
        assert_eq!(told(size), whole, "{size}");
    }
}

/// A short request passes a long one that does not fit the line.
#[test]
fn a_long_body_lets_a_short_one_pass() {
    let (mut c, mut s) = pair(Limits::CLIENT, Limits { stream_window: 1 << 20, ..Limits::SERVER });
    let long = c.request("POST", "h", "/long", &[], false).unwrap();
    assert_eq!(c.send(long, &[1; 200_000], true), Ok(200_000));
    let mut line = c.take_outgoing(4096);
    assert!(line.len() <= 4096);
    let short = c.request("POST", "h", "/short", &[], false).unwrap();
    c.send(short, &[2; 1000], true).unwrap();
    line.extend(c.take_outgoing(4096));
    line.extend(c.take_outgoing(4096));
    s.feed(0, &line).unwrap();
    assert!(events(&mut s).contains(&Event::End { stream: short }), "the short one is whole after 12 KiB");
    assert!(c.waiting(long).unwrap() > 180_000);
    // Two long ones take turns.
    let other = c.request("POST", "h", "/other", &[], false).unwrap();
    c.send(other, &[3; 200_000], true).unwrap();
    let before = c.waiting(long).unwrap();
    sent_part(&mut c, 40 << 10);
    let (a, b) = (before - c.waiting(long).unwrap(), 200_000 - c.waiting(other).unwrap());
    assert!(a.min(b) > 16_000, "{a} {b}");
}

fn sent_part(c: &mut Connection, mut n: usize) {
    while n > 0 {
        n = n.saturating_sub(c.take_outgoing(8 << 10).len());
    }
}

/// Nobody sends more than the other side consumed, and the windows open again.
#[test]
fn windows_hold_a_fast_sender() {
    let limits = Limits { stream_window: 65_535, connection_window: 100_000, ..Limits::SERVER };
    let (mut c, mut s) = pair(Limits { queue: 1 << 20, ..Limits::CLIENT }, limits);
    let ids = [0, 1].map(|_| c.request("POST", "h", "/", &[], false).unwrap());
    for id in ids {
        assert_eq!(c.send(id, &[1; 300_000], true), Ok(300_000));
    }
    let (mut total, mut ended) = (0, 0);
    let mut turns = 0;
    while ended < 2 {
        pump(&mut c, &mut s);
        let mut got = 0;
        for event in events(&mut s) {
            match event {
                Event::Data { stream, data } => {
                    got += data.len();
                    s.consumed(stream, data.len());
                }
                Event::End { .. } => ended += 1,
                _ => {}
            }
        }
        assert!(got <= 100_000, "{got} bytes at once");
        total += got;
        turns += 1;
        assert!(turns < 100, "the windows stay closed");
    }
    assert_eq!(total, 600_000);
}

/// A queue takes what it has room for, and says so.
#[test]
fn a_queue_has_an_end() {
    let (mut c, _) = pair(Limits { queue: 1000, ..Limits::CLIENT }, Limits::SERVER);
    let id = c.request("POST", "h", "/", &[], false).unwrap();
    assert_eq!(c.send(id, &[1; 1500], true), Ok(1000));
    assert_eq!(c.send(id, &[1; 500], true), Ok(0));
    sent(&mut c);
    assert_eq!(c.send(id, &[1; 500], true), Ok(500), "the end waits for the last byte");
    let last = frames(&sent(&mut c)).pop().unwrap().0;
    assert_eq!((last.len, last.flags), (500, frame::END_STREAM));
}

/// New settings change the windows of the open streams, also below nothing.
#[test]
fn a_window_that_shrinks() {
    let mut c = client_with_request();
    c.send(1, &[1; 60_000], false).unwrap();
    sent(&mut c);
    c.feed(0, &frame(frame::SETTINGS, 0, 0, &setting(frame::INITIAL_WINDOW_SIZE, 100))).unwrap();
    c.send(1, &[1; 50], false).unwrap();
    assert!(frames(&sent(&mut c)).iter().all(|(h, _)| h.kind != frame::DATA));
    let short = 60_000 - 100;
    c.feed(0, &frame(frame::WINDOW_UPDATE, 0, 1, &(short as u32).to_be_bytes())).unwrap();
    assert_eq!(c.waiting(1), Some(50), "nothing is open yet");
    c.feed(0, &frame(frame::WINDOW_UPDATE, 0, 1, &20u32.to_be_bytes())).unwrap();
    let all = frames(&sent(&mut c));
    assert_eq!(all.iter().map(|(h, _)| (h.kind, h.len)).collect::<Vec<_>>(), [(frame::DATA, 20)]);
}

#[test]
fn pings_and_goodbyes() {
    let (mut c, mut s) = pair(Limits::CLIENT, Limits::SERVER);
    c.ping(*b"12345678");
    pump(&mut c, &mut s);
    assert_eq!(events(&mut c), [Event::Pong(*b"12345678")]);
    let id = c.request("GET", "h", "/", &[], true).unwrap();
    pump(&mut c, &mut s);
    s.close();
    // It was on its way when the server closed.
    let late = c.request("POST", "h", "/", &[], false).unwrap();
    c.send(late, b"body", true).unwrap();
    s.feed(0, &sent(&mut c)).unwrap();
    assert_eq!(events(&mut s).len(), 2, "only the first request");
    s.respond(id, 204, &[], true).unwrap();
    pump(&mut c, &mut s);
    let got = events(&mut c);
    assert_eq!(got[0], Event::Reset { stream: late, code: Code::REFUSED_STREAM, untaken: true });
    assert_eq!(got[1], Event::Closing(Code::NO_ERROR));
    assert!(matches!(&got[2], Event::Response { head, .. } if head.status == 204));
    assert!(c.closing() && s.closing());
    assert_eq!(c.request("GET", "h", "/", &[], true), Err(Denied::Closing));
}

/// Alone, a ping and the answer to it have a length by which anybody knows them.
#[test]
fn pings_go_with_a_filling() {
    let (mut c, mut s) = pair(Limits::CLIENT, Limits::SERVER);
    c.fills(|| 7);
    s.fills(|| usize::MAX);
    c.ping(*b"12345678");
    let asked = sent(&mut c);
    let kinds = |all: &[u8]| frames(all).iter().map(|(h, _)| (h.kind, h.len)).collect::<Vec<_>>();
    assert_eq!(kinds(&asked), [(frame::PING, 8), (frame::FILLING, 7)]);
    s.feed(0, &asked).unwrap();
    let answered = sent(&mut s);
    assert_eq!(kinds(&answered), [(frame::PING, 8), (frame::FILLING, frame::PAYLOAD)], "at most a frame");
    c.feed(0, &answered).unwrap();
    // Nobody hears of it.
    assert_eq!((events(&mut c), events(&mut s)), (vec![Event::Pong(*b"12345678")], vec![]));
}

/// Only the server's own word says that it did not take a request.
#[test]
fn what_may_go_again() {
    for (code, untaken) in [(Code::REFUSED_STREAM, true), (Code::CANCEL, false), (Code::NO_ERROR, false)] {
        let mut c = client_with_request();
        c.feed(0, &frame(frame::RST_STREAM, 0, 1, &code.0.to_be_bytes())).unwrap();
        assert_eq!(events(&mut c), [Event::Reset { stream: 1, code, untaken }]);
    }
    let mut c = client_with_request();
    c.feed(0, &frame(frame::GOAWAY, 0, 0, &[0, 0, 0, 1, 0, 0, 0, 2])).unwrap();
    assert_eq!(events(&mut c), [Event::Closing(Code::INTERNAL_ERROR)], "it took the stream");
    assert_eq!(c.open_streams(), 1);
}

#[test]
fn a_server_refuses_too_many_streams() {
    let mut s = server(Limits { streams: 2, ..Limits::SERVER });
    s.feed(0, &[ask(1), ask(3), ask(5)].concat()).unwrap();
    assert_eq!(reset_of(&mut s, 5), Some(Code::REFUSED_STREAM));
    assert_eq!(events(&mut s).len(), 4);
    s.reset(1, Code::CANCEL);
    s.feed(0, &ask(7)).unwrap();
    assert_eq!(events(&mut s).len(), 2);
    let (mut c, mut s) = pair(Limits::CLIENT, Limits { streams: 1, ..Limits::SERVER });
    c.request("GET", "h", "/", &[], true).unwrap();
    assert_eq!(c.request("GET", "h", "/", &[], true), Err(Denied::Busy), "a client keeps to it");
    pump(&mut c, &mut s);
}

/// The body that a reset passes over does not close the connection's window.
#[test]
fn a_reset_gives_the_window_back() {
    let limits = Limits { stream_window: 65_535, connection_window: 65_535, ..Limits::SERVER };
    let (mut c, mut s) = pair(Limits::CLIENT, limits);
    for _ in 0..5 {
        let id = c.request("POST", "h", "/", &[], false).unwrap();
        c.send(id, &[1; 60_000], false).unwrap();
        s.feed(0, &sent(&mut c)).unwrap();
        assert!(matches!(s.event(), Some(Event::Request { .. })));
        s.reset(id, Code::CANCEL);
        assert_eq!(events(&mut s), []);
        pump(&mut c, &mut s);
        assert_eq!(events(&mut c), [Event::Reset { stream: id, code: Code::CANCEL, untaken: false }]);
    }
}

#[test]
fn heads_that_are_none() {
    let pseudo = [(":method", "GET"), (":scheme", "https"), (":authority", "h"), (":path", "/")];
    let with = |more: &[(&'static str, &'static str)]| [&pseudo[..], more].concat();
    let without = |name: &str| pseudo.iter().copied().filter(|(n, _)| *n != name).collect::<Vec<_>>();
    let cases = [
        ("without a method", without(":method")),
        ("without a scheme", without(":scheme")),
        ("without a path", without(":path")),
        ("without a server", without(":authority")),
        ("a path twice", with(&[(":path", "/")])),
        ("another server", with(&[("host", "other")])),
        ("a status", with(&[(":status", "200")])),
        ("a pseudo-header field at the end", with(&[("a", "b"), (":path", "/x")])),
        ("upper case", with(&[("Accept", "x")])),
        ("a name with a space", with(&[("a b", "x")])),
        ("no name", with(&[("", "x")])),
        ("a line end", with(&[("a", "b\r\nc: d")])),
        ("a space at the edge", with(&[("a", " b")])),
        ("a connection's field", with(&[("connection", "close")])),
        ("a transfer encoding", with(&[("transfer-encoding", "chunked")])),
        ("te", with(&[("te", "gzip")])),
        ("two lengths", with(&[("content-length", "1"), ("content-length", "2")])),
        ("a length that is none", with(&[("content-length", "+1")])),
        ("a body that does not come", with(&[("content-length", "1")])),
        ("a path without a slash", [&without(":path")[..], &[(":path", "x")]].concat()),
    ];
    let mut s = server(Limits::SERVER);
    let mut encoder = hpack::Encoder::default();
    let mut send = |s: &mut Connection, stream, fields: &[(&str, &str)]| {
        let block = encoder.block(fields.iter().map(|(n, v)| (n.as_bytes(), v.as_bytes(), hpack::Kind::Plain)));
        s.feed(0, &frame(frame::HEADERS, frame::END_HEADERS | frame::END_STREAM, stream, &block)).unwrap();
    };
    for (i, (why, fields)) in cases.iter().enumerate() {
        let id = i as u32 * 2 + 1;
        send(&mut s, id, fields);
        assert_eq!(reset_of(&mut s, id), Some(Code::PROTOCOL_ERROR), "{why}");
        assert_eq!(events(&mut s), [], "{why}");
    }
    send(&mut s, 101, &with(&[("host", "h"), ("te", "trailers"), ("a", ""), ("cookie", "a"), ("cookie", "b")]));
    let Some(Event::Request { head, .. }) = s.event() else { panic!("the good one") };
    assert_eq!(head.field("cookie"), None, "which one holds?");
}

#[test]
fn answers_that_are_none() {
    let head = |block: &[u8], flags| frame(frame::HEADERS, frame::END_HEADERS | flags, 1, block);
    let early = head(&[0x08, 3, b'1', b'0', b'3'], 0);
    let cases: [(&str, Vec<u8>); 8] = [
        ("no status", head(&[0x00, 1, b'a', 1, b'b'], 0)),
        ("a status of two digits", head(&[0x08, 2, b'2', b'0'], 0)),
        ("an early answer at the end", head(&[0x08, 3, b'1', b'0', b'3'], frame::END_STREAM)),
        ("another protocol", head(&[0x08, 3, b'1', b'0', b'1'], 0)),
        ("early answers without an end", early.repeat(9)),
        ("a body before the head", frame(frame::DATA, 0, 1, b"x")),
        ("less than the length", [head(&[0x88, 0x0f, 13, 1, b'5'], 0), frame(frame::DATA, 1, 1, b"four")].concat()),
        ("more than the length", [head(&[0x88, 0x0f, 13, 1, b'3'], 0), frame(frame::DATA, 0, 1, b"four")].concat()),
    ];
    for (why, bytes) in cases {
        let mut c = client_with_request();
        c.feed(0, &bytes).unwrap();
        assert_eq!(reset_of(&mut c, 1), Some(Code::PROTOCOL_ERROR), "{why}");
        assert_eq!(
            events(&mut c).last(),
            Some(&Event::Reset { stream: 1, code: Code::PROTOCOL_ERROR, untaken: false }),
            "{why}"
        );
    }
    // Early answers and the fields after the body are passed over.
    let mut c = client_with_request();
    let after = head(&[0x00, 1, b'a', 1, b'b'], frame::END_STREAM);
    c.feed(0, &[early.repeat(3), head(&[0x88], 0), after].concat()).unwrap();
    let got = events(&mut c);
    assert!(matches!(&got[..], [Event::Response { .. }, Event::End { .. }]), "{got:?}");
}

/// What ends the connection, and with which word.
#[test]
fn what_a_client_may_not_do() {
    let settings = |id, value| frame(frame::SETTINGS, 0, 0, &setting(id, value));
    let window = |stream, more: u32| frame(frame::WINDOW_UPDATE, 0, stream, &more.to_be_bytes());
    let half = frame(frame::HEADERS, 0, 1, &get());
    let cases: Vec<(&str, Code, Vec<u8>)> = vec![
        ("a body on an idle stream", Code::PROTOCOL_ERROR, frame(frame::DATA, 0, 1, b"x")),
        ("a body on stream 0", Code::PROTOCOL_ERROR, frame(frame::DATA, 0, 0, b"x")),
        ("a server's stream", Code::PROTOCOL_ERROR, ask(2)),
        ("a reset of an idle stream", Code::PROTOCOL_ERROR, frame(frame::RST_STREAM, 0, 1, &[0; 4])),
        ("a window of an idle stream", Code::PROTOCOL_ERROR, window(1, 1)),
        ("a window of nothing", Code::PROTOCOL_ERROR, window(0, 0)),
        ("a window over the largest", Code::FLOW_CONTROL_ERROR, window(0, frame::MOST)),
        ("a push", Code::PROTOCOL_ERROR, frame(frame::PUSH_PROMISE, 4, 1, &[0, 0, 0, 2])),
        ("the rest of no head", Code::PROTOCOL_ERROR, frame(frame::CONTINUATION, 4, 1, &[])),
        ("a ping inside a head", Code::PROTOCOL_ERROR, [half.clone(), frame(frame::PING, 0, 0, &[0; 8])].concat()),
        ("another stream inside", Code::PROTOCOL_ERROR, [half, frame(frame::CONTINUATION, 4, 3, &[])].concat()),
        ("no HPACK", Code::COMPRESSION_ERROR, frame(frame::HEADERS, 4, 1, &[0x80])),
        ("all filling", Code::PROTOCOL_ERROR, frame(frame::HEADERS, 0xc, 1, &[1])),
        ("a cut priority", Code::FRAME_SIZE_ERROR, frame(frame::HEADERS, 0x24, 1, &[0; 4])),
        ("a short priority", Code::FRAME_SIZE_ERROR, frame(frame::PRIORITY, 0, 1, &[0; 4])),
        ("a short ping", Code::FRAME_SIZE_ERROR, frame(frame::PING, 0, 0, &[0; 7])),
        ("a ping on a stream", Code::PROTOCOL_ERROR, frame(frame::PING, 0, 1, &[0; 8])),
        ("settings on a stream", Code::PROTOCOL_ERROR, frame(frame::SETTINGS, 0, 1, &[])),
        ("cut settings", Code::FRAME_SIZE_ERROR, frame(frame::SETTINGS, 0, 0, &[0; 5])),
        ("settings in the answer to them", Code::FRAME_SIZE_ERROR, frame(frame::SETTINGS, 1, 0, &[0; 6])),
        ("a push of 2", Code::PROTOCOL_ERROR, settings(frame::ENABLE_PUSH, 2)),
        ("a small frame", Code::PROTOCOL_ERROR, settings(frame::MAX_FRAME_SIZE, 100)),
        ("a large window", Code::FLOW_CONTROL_ERROR, settings(frame::INITIAL_WINDOW_SIZE, 1 << 31)),
        ("a short goodbye", Code::FRAME_SIZE_ERROR, frame(frame::GOAWAY, 0, 0, &[0; 7])),
        ("a large frame", Code::FRAME_SIZE_ERROR, vec![0, 0x40, 1, 0, 0, 0, 0, 0, 1]),
    ];
    for (why, code, bytes) in cases {
        let mut s = server(Limits::SERVER);
        let fault = s.feed(0, &bytes).expect_err(why);
        assert_eq!(fault.code, code, "{why}: {fault}");
        assert_eq!(s.feed(0, &[]), Err(fault), "it stays");
        let (head, payload) = frames(&sent(&mut s)).pop().unwrap();
        assert_eq!((head.kind, &payload[4..]), (frame::GOAWAY, &code.0.to_be_bytes()[..]), "{why}");
    }
    for bytes in [&b"GET / HTTP/1.1\r\n"[..], b"PRI * HTTP/1"] {
        assert!(Connection::server(Limits::SERVER).feed(0, bytes).is_err());
    }
    let mut c = Connection::client(Limits::CLIENT);
    assert!(c.feed(0, &frame(frame::PING, 0, 0, &[0; 8])).is_err(), "the settings come first");
    // Nothing was consumed: one stream over its window is reset, and all of them
    // over the connection's end it.
    let mut s = server(Limits { stream_window: 65_535, connection_window: 100_000, ..Limits::SERVER });
    let open = |id| frame(frame::HEADERS, frame::END_HEADERS, id, &get());
    let part = |id| frame(frame::DATA, 0, id, &[0; 16_000]);
    s.feed(0, &[open(1), part(1).repeat(5)].concat()).unwrap();
    assert_eq!(reset_of(&mut s, 1), Some(Code::FLOW_CONTROL_ERROR));
    s.feed(0, &[open(3), part(3)].concat()).unwrap();
    assert_eq!(s.feed(0, &part(3)).unwrap_err().code, Code::FLOW_CONTROL_ERROR);
}

/// A name, and the bytes of each turn.
type Flood<'a> = (&'a str, &'a dyn Fn(u32) -> Vec<u8>);

/// What a peer can do without end and at no cost of its own ends the
/// connection, while the same at an ordinary pace goes on.
#[test]
fn floods_end_the_connection() {
    let reset = |id| [ask(id), frame(frame::RST_STREAM, 0, id, &Code::CANCEL.0.to_be_bytes())].concat();
    // The server itself resets it, for a window that is too large.
    let made = |id| [ask(id), frame(frame::WINDOW_UPDATE, 0, id, &frame::MOST.to_be_bytes())].concat();
    let window = |id: u32| {
        let open = if id == 1 { ask(1) } else { Vec::new() };
        [open, frame(frame::WINDOW_UPDATE, 0, 1, &1u32.to_be_bytes())].concat()
    };
    let body = |id: u32| {
        let open = if id == 1 { frame(frame::HEADERS, frame::END_HEADERS, 1, &get()) } else { Vec::new() };
        [open, frame(frame::DATA, 0, 1, &[])].concat()
    };
    let floods: [Flood<'_>; 9] = [
        ("streams opened and reset", &reset),
        ("streams that this side resets", &made),
        ("pings", &|_| frame(frame::PING, 0, 0, &[0; 8])),
        ("settings", &|_| frame(frame::SETTINGS, 0, 0, &[])),
        ("bodies of nothing", &body),
        ("small windows", &window),
        ("priorities", &|_| frame(frame::PRIORITY, 0, 1, &[0; 5])),
        ("unknown frames", &|_| frame(0x42, 0, 0, &[])),
        ("goodbyes", &|_| frame(frame::GOAWAY, 0, 0, &[0; 8])),
    ];
    for (why, flood) in floods {
        let run = |pace: u64, turns: u32| {
            let mut s = server(Limits::SERVER);
            for i in 0..turns {
                if let Err(fault) = s.feed(u64::from(i) * pace, &flood(i * 2 + 1)) {
                    return Err((i, fault.code));
                }
                events(&mut s);
                sent(&mut s);
            }
            Ok(())
        };
        let (turns, code) = run(0, 5000).expect_err(why);
        assert!(turns <= 500 && code == Code::ENHANCE_YOUR_CALM, "{why}: {code} after {turns}");
        run(50, 5000).unwrap_or_else(|(i, code)| panic!("{why}: {code} after {i} at 20 each second"));
    }
}

/// Heads without an end, and heads that grow when they are unpacked.
#[test]
fn heads_have_a_size() {
    for part in [&[][..], &[0u8; 100], &[0; 16_384]] {
        let mut s = server(Limits::SERVER);
        s.feed(0, &frame(frame::HEADERS, 0, 1, &[])).unwrap();
        let ended = (0..100).find_map(|_| s.feed(0, &frame(frame::CONTINUATION, 0, 1, part)).err());
        assert_eq!(ended.unwrap().code, Code::ENHANCE_YOUR_CALM);
    }
    let mut s = server(Limits::SERVER);
    let mut block = get();
    block.extend_from_slice(&[0x40, 1, b'a', 0x7f, 0xa1, 0x1d]);
    block.extend_from_slice(&[b'x'; 3872]);
    block.extend_from_slice(&[0xbe; 10_000]);
    s.feed(0, &frame(frame::HEADERS, 5, 1, &block)).unwrap();
    assert_eq!(reset_of(&mut s, 1), Some(Code::ENHANCE_YOUR_CALM));
    // The connection goes on, and its table is right.
    let mut block = get();
    block.push(0xbe);
    s.feed(0, &frame(frame::HEADERS, 5, 3, &block)).unwrap();
    let Some(Event::Request { stream: 3, head }) = s.event() else { panic!() };
    assert_eq!(head.field("a").unwrap().len(), 3872);
    // A client does not send what the server does not take.
    let (mut c, _) = pair(Limits::CLIENT, Limits::SERVER);
    let long = "x".repeat(17_000);
    assert_eq!(c.request("GET", "h", "/", &[("a", &long)], true), Err(Denied::Head));
    assert_eq!(c.request("GET", "h", "/a b", &[], true), Err(Denied::Head));
    assert_eq!(c.request("GET", "h", "/", &[("a", "b\nc")], true), Err(Denied::Head));
    assert_eq!(c.request("GET", "h", "/", &[], true), Ok(1), "a refused request takes no number");
}

/// A peer that asks and never reads.
#[test]
fn answers_that_nobody_reads() {
    let mut s = server(Limits::SERVER);
    let long = "x".repeat(8000);
    let mut ended = None;
    for i in 0..100 {
        ended = s.feed(i * 1000, &ask(i as u32 * 2 + 1)).err();
        if ended.is_some() {
            break;
        }
        events(&mut s);
        s.respond(i as u32 * 2 + 1, 200, &[("a", &long)], true).unwrap();
    }
    assert_eq!(ended.unwrap().code, Code::ENHANCE_YOUR_CALM);
}

/// Frames for a stream that has just ended are passed over, and their table and
/// their window count.
#[test]
fn late_frames() {
    let mut s = server(Limits::SERVER);
    s.feed(0, &frame(frame::HEADERS, frame::END_HEADERS, 1, &get())).unwrap();
    s.reset(1, Code::CANCEL);
    let after = frame(frame::HEADERS, 5, 1, &[0x40, 1, b'a', 1, b'b']);
    s.feed(0, &[frame(frame::DATA, 0, 1, b"late"), after].concat()).unwrap();
    s.feed(0, &frame(frame::WINDOW_UPDATE, 0, 1, &5000u32.to_be_bytes())).unwrap();
    assert_eq!(events(&mut s), []);
    let mut block = get();
    block.push(0xbe);
    s.feed(0, &frame(frame::HEADERS, 5, 3, &block)).unwrap();
    let Some(Event::Request { head, .. }) = s.event() else { panic!() };
    assert_eq!(names(&head.fields), [("a", "b")]);
    // A body after its own end is no late frame.
    s.feed(0, &frame(frame::DATA, 0, 3, b"more")).unwrap();
    assert_eq!(reset_of(&mut s, 3), Some(Code::STREAM_CLOSED));
    // Nor is one on a stream that ended well, or that was passed over.
    for late in [frame(frame::DATA, 0, 7, b"more"), frame(frame::DATA, 0, 5, b"x"), ask(7), ask(5)] {
        let mut s = server(Limits::SERVER);
        s.feed(0, &ask(7)).unwrap();
        s.respond(7, 200, &[], true).unwrap();
        assert_eq!(s.feed(0, &late).unwrap_err().code, Code::STREAM_CLOSED);
    }
}
