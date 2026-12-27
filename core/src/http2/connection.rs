// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One connection of HTTP/2, as its client or as its server.

use alloc::collections::{BTreeMap, VecDeque};
use alloc::vec::Vec;
use core::ops::Bound;

use super::frame::{self, Code, Fault, Head, MOST};
use super::head::{self, Request, Response};
use super::hpack::{self, Decoder, Encoder, Field, Kind};

/// What this side allows the peer, and itself. The peer learns the numbers of
/// its side in the settings.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// The streams that may be open at once: a server takes no more, a client
    /// opens no more.
    pub streams: u32,
    /// What the peer may send before this side has consumed it: on one stream and
    /// on all of them. At least 65,535 each.
    pub stream_window: u32,
    pub connection_window: u32,
    /// What the peer's table of header fields may grow to.
    pub header_table: u32,
    /// The size of a head, packed as well as unpacked.
    pub head: u32,
    /// The bytes of one stream that may wait for the line.
    pub queue: usize,
}

impl Limits {
    /// A client that opens the connection as Chrome does.
    pub const CHROME: Limits = Limits {
        streams: 100,
        stream_window: 6_291_456,
        connection_window: 15_728_640,
        header_table: 65_536,
        head: 262_144,
        queue: 256 << 10,
    };
    /// A server for strangers.
    pub const SERVER: Limits = Limits {
        streams: 64,
        stream_window: 256 << 10,
        connection_window: 1 << 20,
        header_table: 4096,
        head: 16 << 10,
        queue: 256 << 10,
    };
}

/// The window of a connection and of its streams before anybody says another.
const DEFAULT_WINDOW: u32 = 65_535;
/// How much may wait for a peer that does not read, beside the bodies.
const MOST_WAITING: usize = 256 << 10;
/// The most frames that a head comes in: each of the client's full ones, and some.
const HEAD_FRAMES: u32 = 32;
/// The most answers before the last one (1xx) to one request.
const MOST_INFORMATIONAL: u8 = 8;
/// A window that opens by less makes frames that are mostly heads.
const SMALL_WINDOW: u32 = 1024;
/// How many streams that this side reset are remembered. What the peer sent before
/// it heard of a reset comes within the time of the way there and back.
const MOST_RESET: usize = 256;
/// The least that `take_outgoing` gives when there is more.
const LEAST_TAKE: usize = 2048;
/// The part of a body that is worth a frame when more of it waits.
const LEAST_DATA: usize = 1024;

/// What happened on the connection.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A server got the head of a request.
    Request { stream: u32, head: Request },
    /// A client got the head of a response.
    Response { stream: u32, head: Response },
    /// A part of the peer's body. The peer may send as much again once the caller
    /// says that it consumed it ([`Connection::consumed`]), also after the
    /// stream's end.
    Data { stream: u32, data: Vec<u8> },
    /// The peer has said all on this stream.
    End { stream: u32 },
    /// The stream ended early. `untaken` says that the server certainly did not
    /// begin to work on the request, so it may go again.
    Reset { stream: u32, code: Code, untaken: bool },
    /// The answer to a [`Connection::ping`].
    Pong([u8; 8]),
    /// The peer takes no new streams; the ones that it took go on.
    Closing(Code),
}

/// Why the connection does not do what the caller asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denied {
    /// As many streams are open as may be, or the peer does not read.
    Busy,
    /// The connection takes no new streams, or it failed: another one does.
    Closing,
    /// The stream has ended, or this side has said all on it.
    Ended,
    /// The head is larger than the peer takes, or it is no head.
    Head,
}

impl core::fmt::Display for Denied {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Denied::Busy => "HTTP/2: too many streams are open",
            Denied::Closing => "HTTP/2: the connection takes no new streams",
            Denied::Ended => "HTTP/2: the stream has ended",
            Denied::Head => "HTTP/2: the peer does not take such a head",
        })
    }
}

impl core::error::Error for Denied {}

/// What ends one stream, and what ends the connection.
enum Wrong {
    Stream(Code),
    Connection(Fault),
}

impl From<Fault> for Wrong {
    fn from(fault: Fault) -> Wrong {
        Wrong::Connection(fault)
    }
}

fn fault(code: Code, why: &'static str) -> Fault {
    Fault { code, why }
}

fn protocol(why: &'static str) -> Fault {
    fault(Code::PROTOCOL_ERROR, why)
}

fn calm(why: &'static str) -> Fault {
    fault(Code::ENHANCE_YOUR_CALM, why)
}

/// What the peer sends that costs it nothing and this side something, such as a
/// stream that it opens and resets at once. It may do so much at once and so much
/// each second.
#[derive(Debug)]
struct Patience {
    left: u64,
    /// When `left` was counted, in milliseconds.
    at: u64,
}

impl Patience {
    /// In thousandths of a frame.
    const MOST: u64 = 500_000;
    const EACH_MS: u64 = 20;
    const FRAME: u64 = 1000;

    fn pass(&mut self, now: u64) {
        let more = now.saturating_sub(self.at).saturating_mul(Self::EACH_MS);
        self.left = self.left.saturating_add(more).min(Self::MOST);
        self.at = self.at.max(now);
    }

    fn spend(&mut self) -> Result<(), Fault> {
        self.left = self.left.checked_sub(Self::FRAME).ok_or_else(|| calm("too many frames that say nothing"))?;
        Ok(())
    }
}

/// What the peer said in its settings.
#[derive(Debug)]
struct Peer {
    window: u32,
    streams: u32,
    head: u32,
}

/// What the peer may still send, and what this side has consumed of it and has
/// not said yet.
#[derive(Debug)]
struct Inward {
    most: u32,
    left: u32,
    credit: u32,
}

impl Inward {
    fn new(most: u32) -> Inward {
        Inward { most, left: most, credit: 0 }
    }

    /// Takes `n` bytes that came.
    fn take(&mut self, n: u32) -> Option<()> {
        self.left = self.left.checked_sub(n)?;
        Some(())
    }

    /// Counts `n` consumed bytes, and gives what to tell the peer once it is
    /// half of the window.
    fn consume(&mut self, n: u32) -> Option<u32> {
        let out = self.most.saturating_sub(self.left).saturating_sub(self.credit);
        self.credit = self.credit.saturating_add(n.min(out));
        if self.credit < self.most >> 1 {
            return None;
        }
        let more = core::mem::take(&mut self.credit);
        self.left = self.left.saturating_add(more);
        Some(more)
    }
}

#[derive(Debug)]
struct Stream {
    /// What this side may send.
    window: i64,
    inward: Inward,
    /// The part of this side's body that waits for the line.
    queue: VecDeque<u8>,
    /// The body ends with `queue`.
    ending: bool,
    /// This side, and the peer, have said all.
    ended: bool,
    peer_ended: bool,
    /// The head of the answer has gone (a server's) or come (a client's).
    answered: bool,
    informational: u8,
    /// What is left of the body's length, if the peer told it.
    length: Option<u64>,
}

/// A head whose frames are not all here.
#[derive(Debug)]
struct Partial {
    stream: u32,
    end: bool,
    block: Vec<u8>,
    frames: u32,
}

/// One connection. The caller feeds what came ([`Connection::feed`]), takes the
/// events ([`Connection::event`]) and sends what waits
/// ([`Connection::take_outgoing`]).
#[derive(Debug)]
pub struct Connection {
    server: bool,
    limits: Limits,
    incoming: Vec<u8>,
    /// What the peer sends first has come: a client's preface, its settings.
    prefaced: bool,
    settled: bool,
    /// Frames that wait for the line; those with bodies are made when it is free.
    out: Vec<u8>,
    events: VecDeque<Event>,
    streams: BTreeMap<u32, Stream>,
    /// The last streams that this side reset, the oldest first.
    reset: VecDeque<u32>,
    /// The stream whose body went last; the next one follows it.
    turn: u32,
    /// The number of a client's next stream, or the last one that a server saw.
    number: u32,
    /// The last stream of the peer that this side took, once it told the peer.
    last: Option<u32>,
    window: i64,
    inward: Inward,
    peer: Peer,
    partial: Option<Partial>,
    decoder: Decoder,
    encoder: Encoder,
    patience: Patience,
    /// Pings of this side without an answer.
    pings: u32,
    /// How many bytes go with a ping and with the answer to one.
    filling: Option<fn() -> usize>,
    /// This side, and the peer, said that they take no new streams.
    closing: bool,
    peer_closing: bool,
    failed: Option<Fault>,
}

impl Connection {
    /// A client's side; its first frames wait to be sent.
    pub fn client(limits: Limits) -> Connection {
        let mut c = Connection::new(false, limits);
        c.out.extend_from_slice(frame::PREFACE);
        c.start(&[
            (frame::HEADER_TABLE_SIZE, limits.header_table),
            (frame::ENABLE_PUSH, 0),
            (frame::INITIAL_WINDOW_SIZE, limits.stream_window),
            (frame::MAX_HEADER_LIST_SIZE, limits.head),
        ]);
        c
    }

    /// A server's side.
    pub fn server(limits: Limits) -> Connection {
        let mut c = Connection::new(true, limits);
        c.start(&[
            (frame::HEADER_TABLE_SIZE, limits.header_table),
            (frame::MAX_CONCURRENT_STREAMS, limits.streams),
            (frame::INITIAL_WINDOW_SIZE, limits.stream_window),
            (frame::MAX_HEADER_LIST_SIZE, limits.head),
        ]);
        c
    }

    fn new(server: bool, mut limits: Limits) -> Connection {
        // A smaller window or table would hold for the peer only once it knows it.
        limits.stream_window = limits.stream_window.clamp(DEFAULT_WINDOW, MOST);
        limits.connection_window = limits.connection_window.clamp(DEFAULT_WINDOW, MOST);
        limits.header_table = limits.header_table.max(4096);
        Connection {
            server,
            limits,
            incoming: Vec::new(),
            prefaced: !server,
            settled: false,
            out: Vec::new(),
            events: VecDeque::new(),
            streams: BTreeMap::new(),
            reset: VecDeque::new(),
            turn: 0,
            number: if server { 0 } else { 1 },
            last: None,
            window: i64::from(DEFAULT_WINDOW),
            inward: Inward::new(limits.connection_window),
            peer: Peer { window: DEFAULT_WINDOW, streams: u32::MAX, head: u32::MAX },
            partial: None,
            decoder: Decoder::new(limits.header_table as usize),
            encoder: Encoder::default(),
            patience: Patience { left: Patience::MOST, at: 0 },
            pings: 0,
            filling: None,
            closing: false,
            peer_closing: false,
            failed: None,
        }
    }

    /// Queues the first settings and the connection's window.
    fn start(&mut self, settings: &[(u16, u32)]) {
        let mut payload = Vec::new();
        for (id, value) in settings {
            payload.extend_from_slice(&id.to_be_bytes());
            payload.extend_from_slice(&value.to_be_bytes());
        }
        frame::put(&mut self.out, frame::SETTINGS, 0, 0, &payload);
        let more = self.limits.connection_window.saturating_sub(DEFAULT_WINDOW);
        if more > 0 {
            frame::put(&mut self.out, frame::WINDOW_UPDATE, 0, 0, &more.to_be_bytes());
        }
    }

    /// Takes what came from the peer, in pieces of any size; `now` is any clock's
    /// milliseconds that only go forward. An error ends the connection: what
    /// waits to be sent tells the peer why, and nothing else happens.
    pub fn feed(&mut self, now: u64, data: &[u8]) -> Result<(), Fault> {
        if let Some(fault) = self.failed {
            return Err(fault);
        }
        self.patience.pass(now);
        let mut incoming = core::mem::take(&mut self.incoming);
        incoming.extend_from_slice(data);
        let mut rest = incoming.as_slice();
        let done = self.frames(&mut rest).and_then(|()| {
            // A peer that asks and does not read.
            if self.out.len() > MOST_WAITING { Err(calm("the answers are not read")) } else { Ok(()) }
        });
        if let Err(fault) = done {
            self.fail(fault);
            return Err(fault);
        }
        let read = incoming.len().saturating_sub(rest.len());
        incoming.drain(..read);
        self.incoming = incoming;
        Ok(())
    }

    fn fail(&mut self, fault: Fault) {
        self.failed = Some(fault);
        self.streams.clear();
        self.partial = None;
        self.goaway(fault.code);
    }

    fn goaway(&mut self, code: Code) {
        let last = *self.last.get_or_insert(if self.server { self.number } else { 0 });
        let mut payload = [0; 8];
        let (a, b) = payload.split_at_mut(4);
        a.copy_from_slice(&last.to_be_bytes());
        b.copy_from_slice(&code.0.to_be_bytes());
        frame::put(&mut self.out, frame::GOAWAY, 0, 0, &payload);
        self.closing = true;
    }

    /// Reads the whole frames at the start of `rest`.
    fn frames(&mut self, rest: &mut &[u8]) -> Result<(), Fault> {
        if !self.prefaced {
            let n = rest.len().min(frame::PREFACE.len());
            if rest.get(..n) != frame::PREFACE.get(..n) {
                return Err(protocol("the client does not speak HTTP/2"));
            }
            let Some(after) = rest.get(frame::PREFACE.len()..) else { return Ok(()) };
            *rest = after;
            self.prefaced = true;
        }
        while let Some((head, after)) = rest.split_first_chunk() {
            let head = Head::read(head);
            if head.len > frame::PAYLOAD {
                return Err(fault(Code::FRAME_SIZE_ERROR, "a frame over the size agreed"));
            }
            if !self.settled && (head.kind != frame::SETTINGS || head.has(frame::ACK)) {
                return Err(protocol("the settings do not come first"));
            }
            let Some((payload, after)) = after.split_at_checked(head.len) else { break };
            *rest = after;
            self.settled = true;
            match self.frame(head, payload) {
                Ok(()) => {}
                Err(Wrong::Connection(fault)) => return Err(fault),
                Err(Wrong::Stream(code)) => {
                    // A peer may make this side reset streams, too.
                    self.patience.spend()?;
                    self.end_stream(head.stream, code);
                }
            }
        }
        Ok(())
    }

    fn frame(&mut self, head: Head, payload: &[u8]) -> Result<(), Wrong> {
        if let Some(partial) = &self.partial
            && (head.kind != frame::CONTINUATION || head.stream != partial.stream)
        {
            return Err(protocol("a frame inside a head").into());
        }
        let of_stream = matches!(
            head.kind,
            frame::DATA
                | frame::HEADERS
                | frame::PRIORITY
                | frame::RST_STREAM
                | frame::PUSH_PROMISE
                | frame::CONTINUATION
        );
        let of_connection = matches!(head.kind, frame::SETTINGS | frame::PING | frame::GOAWAY);
        if of_stream && head.stream == 0 || of_connection && head.stream != 0 {
            return Err(protocol("a frame on a stream where it cannot be").into());
        }
        match head.kind {
            frame::DATA => self.data(head, payload),
            frame::HEADERS => self.headers(head, payload),
            frame::CONTINUATION => self.continuation(head, payload),
            frame::PRIORITY => {
                self.patience.spend()?;
                if payload.len() != 5 {
                    return Err(fault(Code::FRAME_SIZE_ERROR, "a priority of a wrong size").into());
                }
                Ok(())
            }
            frame::RST_STREAM => Ok(self.rst_stream(head, payload)?),
            frame::SETTINGS => Ok(self.settings(head, payload)?),
            frame::PUSH_PROMISE => Err(protocol("a pushed stream, which nobody allowed").into()),
            frame::PING => Ok(self.pinged(head, payload)?),
            frame::GOAWAY => Ok(self.goes(payload)?),
            frame::WINDOW_UPDATE => self.window_update(head, payload),
            // A kind that this side does not know.
            _ => Ok(self.patience.spend()?),
        }
    }

    /// Whether nobody opened this stream yet.
    fn idle(&self, stream: u32) -> bool {
        let ours = stream & 1 == 1;
        !ours || if self.server { stream > self.number } else { stream >= self.number }
    }

    fn data(&mut self, head: Head, payload: &[u8]) -> Result<(), Wrong> {
        // All of the payload counts, its filling too.
        let whole = payload.len() as u32;
        self.inward.take(whole).ok_or_else(|| fault(Code::FLOW_CONTROL_ERROR, "more than the connection's window"))?;
        let data = unpadded(head, payload)?;
        if self.idle(head.stream) {
            return Err(protocol("a body on a stream that nobody opened").into());
        }
        let filling = whole.saturating_sub(data.len() as u32);
        let Some(stream) = self.streams.get_mut(&head.stream) else {
            self.late(head.stream)?;
            if data.is_empty() {
                self.patience.spend()?;
            }
            self.consumed_of_all(whole as usize);
            return Ok(());
        };
        let wrong = if stream.peer_ended {
            Some(Code::STREAM_CLOSED)
        } else if stream.inward.take(whole).is_none() {
            Some(Code::FLOW_CONTROL_ERROR)
        } else if !self.server && !stream.answered {
            Some(Code::PROTOCOL_ERROR)
        } else {
            match &mut stream.length {
                None => None,
                Some(left) => match left.checked_sub(data.len() as u64) {
                    Some(now) if now == 0 || !head.has(frame::END_STREAM) => {
                        *left = now;
                        None
                    }
                    _ => Some(Code::PROTOCOL_ERROR),
                },
            }
        };
        if let Some(code) = wrong {
            self.consumed_of_all(whole as usize);
            return Err(Wrong::Stream(code));
        }
        if data.is_empty() {
            if !head.has(frame::END_STREAM) {
                self.patience.spend()?;
            }
        } else {
            self.events.push_back(Event::Data { stream: head.stream, data: data.to_vec() });
        }
        if filling > 0 {
            self.consumed(head.stream, filling as usize);
        }
        if head.has(frame::END_STREAM) {
            self.peer_end(head.stream);
        }
        Ok(())
    }

    /// Whether a body or a head may come on a stream that is not open any more: one
    /// that this side reset, or did not take when it closed, of which the peer may
    /// not have heard.
    fn late(&self, stream: u32) -> Result<(), Fault> {
        if self.reset.contains(&stream) || self.last.is_some_and(|last| self.server && stream > last) {
            return Ok(());
        }
        Err(fault(Code::STREAM_CLOSED, "more on a stream that had ended"))
    }

    fn headers(&mut self, head: Head, payload: &[u8]) -> Result<(), Wrong> {
        let mut block = unpadded(head, payload)?;
        if head.has(frame::WITH_PRIORITY) {
            block = block.get(5..).ok_or_else(|| fault(Code::FRAME_SIZE_ERROR, "a head without its priority"))?;
        }
        if self.server && head.stream & 1 == 0 || !self.server && self.idle(head.stream) {
            return Err(protocol("a head on a stream that nobody opened").into());
        }
        self.partial =
            Some(Partial { stream: head.stream, end: head.has(frame::END_STREAM), block: Vec::new(), frames: 0 });
        self.fragment(head, block)
    }

    fn continuation(&mut self, head: Head, payload: &[u8]) -> Result<(), Wrong> {
        self.fragment(head, payload)
    }

    /// Takes the next part of a head, and the whole head with its last one.
    fn fragment(&mut self, head: Head, part: &[u8]) -> Result<(), Wrong> {
        let most = self.limits.head as usize;
        let partial = self.partial.as_mut().ok_or_else(|| protocol("the rest of a head that did not begin"))?;
        partial.frames = partial.frames.saturating_add(1);
        if partial.frames > HEAD_FRAMES || partial.block.len().saturating_add(part.len()) > most {
            return Err(calm("a head without an end").into());
        }
        partial.block.extend_from_slice(part);
        if !head.has(frame::END_HEADERS) {
            return Ok(());
        }
        let Some(partial) = self.partial.take() else { return Ok(()) };
        // The table of the fields needs every head, also one that nobody wants.
        let block = self
            .decoder
            .block(&partial.block, most)
            .map_err(|_| fault(Code::COMPRESSION_ERROR, "a head that cannot be unpacked"))?;
        if self.server { self.asked(&partial, block) } else { self.answered(&partial, block) }
    }

    /// A server got a head: a request, or the fields after one.
    fn asked(&mut self, partial: &Partial, block: hpack::Block) -> Result<(), Wrong> {
        let id = partial.stream;
        if id <= self.number {
            return self.trailers(partial, &block);
        }
        self.number = id;
        if self.closing {
            // The peer learns from GOAWAY that nobody took it.
            return Ok(self.patience.spend()?);
        }
        if self.streams.len() >= self.limits.streams as usize {
            return Err(Wrong::Stream(Code::REFUSED_STREAM));
        }
        if block.over {
            return Err(Wrong::Stream(Code::ENHANCE_YOUR_CALM));
        }
        let (head, length) = Request::read(block.fields).map_err(|_| Wrong::Stream(Code::PROTOCOL_ERROR))?;
        if partial.end && length.is_some_and(|n| n > 0) {
            return Err(Wrong::Stream(Code::PROTOCOL_ERROR));
        }
        self.open(id, length);
        self.events.push_back(Event::Request { stream: id, head });
        if partial.end {
            self.peer_end(id);
        }
        Ok(())
    }

    /// A client got a head: a response, one before it, or the fields after it.
    fn answered(&mut self, partial: &Partial, block: hpack::Block) -> Result<(), Wrong> {
        let id = partial.stream;
        let Some(stream) = self.streams.get_mut(&id).filter(|s| !s.answered) else {
            return self.trailers(partial, &block);
        };
        if block.over {
            return Err(Wrong::Stream(Code::ENHANCE_YOUR_CALM));
        }
        let (head, length) = Response::read(block.fields).map_err(|_| Wrong::Stream(Code::PROTOCOL_ERROR))?;
        if head.status < 200 {
            stream.informational = stream.informational.saturating_add(1);
            if partial.end || head.status == 101 || stream.informational > MOST_INFORMATIONAL {
                return Err(Wrong::Stream(Code::PROTOCOL_ERROR));
            }
            return Ok(());
        }
        if partial.end && length.is_some_and(|n| n > 0) {
            return Err(Wrong::Stream(Code::PROTOCOL_ERROR));
        }
        stream.answered = true;
        stream.length = length;
        self.events.push_back(Event::Response { stream: id, head });
        if partial.end {
            self.peer_end(id);
        }
        Ok(())
    }

    /// The fields after a body: they are checked and passed over.
    fn trailers(&mut self, partial: &Partial, block: &hpack::Block) -> Result<(), Wrong> {
        self.patience.spend()?;
        let Some(stream) = self.streams.get(&partial.stream) else { return Ok(self.late(partial.stream)?) };
        if stream.peer_ended {
            return Err(Wrong::Stream(Code::STREAM_CLOSED));
        }
        if !partial.end || stream.length.is_some_and(|n| n > 0) || head::check(&block.fields).is_err() {
            return Err(Wrong::Stream(Code::PROTOCOL_ERROR));
        }
        self.peer_end(partial.stream);
        Ok(())
    }

    fn rst_stream(&mut self, head: Head, payload: &[u8]) -> Result<(), Fault> {
        let code = payload.try_into().map(u32::from_be_bytes);
        let code = Code(code.map_err(|_| fault(Code::FRAME_SIZE_ERROR, "a reset of a wrong size"))?);
        if self.idle(head.stream) {
            return Err(protocol("a reset of a stream that nobody opened"));
        }
        self.patience.spend()?;
        if self.streams.remove(&head.stream).is_some() {
            let untaken = !self.server && code == Code::REFUSED_STREAM;
            self.events.push_back(Event::Reset { stream: head.stream, code, untaken });
        }
        Ok(())
    }

    fn settings(&mut self, head: Head, payload: &[u8]) -> Result<(), Fault> {
        self.patience.spend()?;
        let (settings, rest) = payload.as_chunks::<6>();
        if !rest.is_empty() || head.has(frame::ACK) && !payload.is_empty() {
            return Err(fault(Code::FRAME_SIZE_ERROR, "settings of a wrong size"));
        }
        if head.has(frame::ACK) {
            return Ok(());
        }
        for [i0, i1, v0, v1, v2, v3] in settings {
            let value = u32::from_be_bytes([*v0, *v1, *v2, *v3]);
            match u16::from_be_bytes([*i0, *i1]) {
                frame::ENABLE_PUSH if value > 1 || !self.server && value != 0 => {
                    return Err(protocol("a setting that cannot be"));
                }
                frame::MAX_FRAME_SIZE if !(frame::PAYLOAD as u32..1 << 24).contains(&value) => {
                    return Err(protocol("a setting that cannot be"));
                }
                frame::MAX_CONCURRENT_STREAMS => self.peer.streams = value,
                frame::MAX_HEADER_LIST_SIZE => self.peer.head = value,
                frame::INITIAL_WINDOW_SIZE => {
                    let too_much = || fault(Code::FLOW_CONTROL_ERROR, "a window over the largest");
                    if value > MOST {
                        return Err(too_much());
                    }
                    // Open streams get the difference, which may take from them.
                    let more = i64::from(value).saturating_sub(i64::from(self.peer.window));
                    self.peer.window = value;
                    for stream in self.streams.values_mut() {
                        stream.window = stream.window.saturating_add(more);
                        if stream.window > i64::from(MOST) {
                            return Err(too_much());
                        }
                    }
                }
                // This side keeps no table and makes no larger frame.
                _ => {}
            }
        }
        frame::put(&mut self.out, frame::SETTINGS, frame::ACK, 0, &[]);
        Ok(())
    }

    fn pinged(&mut self, head: Head, payload: &[u8]) -> Result<(), Fault> {
        let payload: [u8; 8] =
            payload.try_into().map_err(|_| fault(Code::FRAME_SIZE_ERROR, "a ping of a wrong size"))?;
        if !head.has(frame::ACK) {
            self.patience.spend()?;
            frame::put(&mut self.out, frame::PING, frame::ACK, 0, &payload);
            self.fill();
        } else if let Some(left) = self.pings.checked_sub(1) {
            self.pings = left;
            self.events.push_back(Event::Pong(payload));
        } else {
            self.patience.spend()?;
        }
        Ok(())
    }

    /// The peer said that it goes.
    fn goes(&mut self, payload: &[u8]) -> Result<(), Fault> {
        self.patience.spend()?;
        let Some(([a, b, c, d, e, f, g, h], _)) = payload.split_first_chunk() else {
            return Err(fault(Code::FRAME_SIZE_ERROR, "a goodbye of a wrong size"));
        };
        let last = u32::from_be_bytes([*a, *b, *c, *d]) & MOST;
        let code = Code(u32::from_be_bytes([*e, *f, *g, *h]));
        self.peer_closing = true;
        if !self.server {
            // The server did not take the streams after its last one.
            for stream in self.streams.split_off(&last.saturating_add(1)).into_keys() {
                self.events.push_back(Event::Reset { stream, code: Code::REFUSED_STREAM, untaken: true });
            }
        }
        self.events.push_back(Event::Closing(code));
        Ok(())
    }

    fn window_update(&mut self, head: Head, payload: &[u8]) -> Result<(), Wrong> {
        let more = payload.try_into().map(u32::from_be_bytes);
        let more = more.map_err(|_| fault(Code::FRAME_SIZE_ERROR, "a window of a wrong size"))? & MOST;
        if more < SMALL_WINDOW {
            self.patience.spend()?;
        }
        if head.stream == 0 {
            if more == 0 {
                return Err(protocol("a window that opens by nothing").into());
            }
            self.window = self.window.saturating_add(i64::from(more));
            if self.window > i64::from(MOST) {
                return Err(fault(Code::FLOW_CONTROL_ERROR, "a window over the largest").into());
            }
            return Ok(());
        }
        if self.idle(head.stream) {
            return Err(protocol("a window of a stream that nobody opened").into());
        }
        let Some(stream) = self.streams.get_mut(&head.stream) else { return Ok(()) };
        if more == 0 {
            return Err(Wrong::Stream(Code::PROTOCOL_ERROR));
        }
        stream.window = stream.window.saturating_add(i64::from(more));
        if stream.window > i64::from(MOST) {
            return Err(Wrong::Stream(Code::FLOW_CONTROL_ERROR));
        }
        Ok(())
    }

    fn open(&mut self, id: u32, length: Option<u64>) {
        let stream = Stream {
            window: i64::from(self.peer.window),
            inward: Inward::new(self.limits.stream_window),
            queue: VecDeque::new(),
            ending: false,
            ended: false,
            peer_ended: false,
            answered: false,
            informational: 0,
            length,
        };
        self.streams.insert(id, stream);
    }

    /// The peer has said all on a stream.
    fn peer_end(&mut self, id: u32) {
        self.events.push_back(Event::End { stream: id });
        if let Some(stream) = self.streams.get_mut(&id) {
            stream.peer_ended = true;
            if stream.ended {
                self.streams.remove(&id);
            }
        }
    }

    /// Ends a stream for what the peer did on it.
    fn end_stream(&mut self, id: u32, code: Code) {
        self.put_reset(id, code);
        if self.streams.remove(&id).is_some() {
            self.events.push_back(Event::Reset { stream: id, code, untaken: false });
        }
    }

    fn put_reset(&mut self, id: u32, code: Code) {
        frame::put(&mut self.out, frame::RST_STREAM, 0, id, &code.0.to_be_bytes());
        if self.reset.len() >= MOST_RESET {
            self.reset.pop_front();
        }
        self.reset.push_back(id);
    }

    /// What happened next.
    pub fn event(&mut self) -> Option<Event> {
        self.events.pop_front()
    }

    /// Opens a stream with a request, and gives its number. `fields` are in lower
    /// case; `end` says that no body follows.
    pub fn request(
        &mut self,
        method: &str,
        authority: &str,
        path: &str,
        fields: &[(&str, &str)],
        end: bool,
    ) -> Result<u32, Denied> {
        if self.server || self.closing || self.peer_closing || self.number > MOST {
            return Err(Denied::Closing);
        }
        if self.streams.len() >= self.limits.streams.min(self.peer.streams) as usize || self.out.len() > MOST_WAITING {
            return Err(Denied::Busy);
        }
        // The order of Chrome.
        let pseudo = [(":method", method), (":authority", authority), (":scheme", "https"), (":path", path)];
        let id = self.number;
        self.head(id, &pseudo, fields, end)?;
        self.number = id.saturating_add(2);
        self.open(id, None);
        self.ended_if(id, end);
        Ok(id)
    }

    /// Answers a request. `end` says that no body follows.
    pub fn respond(&mut self, stream: u32, status: u16, fields: &[(&str, &str)], end: bool) -> Result<(), Denied> {
        if !self.server || self.streams.get(&stream).is_none_or(|s| s.answered) {
            return Err(Denied::Ended);
        }
        if !(200..1000).contains(&status) {
            return Err(Denied::Head);
        }
        self.head(stream, &[(":status", &alloc::format!("{status}"))], fields, end)?;
        if let Some(s) = self.streams.get_mut(&stream) {
            s.answered = true;
        }
        self.ended_if(stream, end);
        Ok(())
    }

    fn head(&mut self, id: u32, pseudo: &[(&str, &str)], fields: &[(&str, &str)], end: bool) -> Result<(), Denied> {
        let all = || pseudo.iter().chain(fields).map(|(n, v)| (n.as_bytes(), v.as_bytes()));
        let size = all().fold(0usize, |sum, (n, v)| sum.saturating_add(hpack::size(n, v)));
        let of_caller: Vec<Field> =
            fields.iter().map(|(n, v)| (hpack::Text::from(n.as_bytes()), hpack::Text::from(v.as_bytes()))).collect();
        let plain = |v: &str| v.bytes().all(|b| (0x21..0x7f).contains(&b));
        if size > self.peer.head as usize || head::check(&of_caller).is_err() || !pseudo.iter().all(|(_, v)| plain(v)) {
            return Err(Denied::Head);
        }
        let block = self.encoder.block(all().map(|(n, v)| {
            let secret = matches!(n, b":path" | b"authorization" | b"cookie");
            (n, v, if secret { Kind::Secret } else { Kind::Plain })
        }));
        let mut parts = block.chunks(frame::PAYLOAD).peekable();
        let (mut kind, mut flags) = (frame::HEADERS, if end { frame::END_STREAM } else { 0 });
        while let Some(part) = parts.next() {
            if parts.peek().is_none() {
                flags |= frame::END_HEADERS;
            }
            frame::put(&mut self.out, kind, flags, id, part);
            (kind, flags) = (frame::CONTINUATION, 0);
        }
        Ok(())
    }

    /// Notes that this side has said all on a stream, if it has.
    fn ended_if(&mut self, id: u32, end: bool) {
        if !end {
            return;
        }
        if let Some(stream) = self.streams.get_mut(&id) {
            stream.ended = true;
            if stream.peer_ended {
                self.streams.remove(&id);
            }
        }
    }

    /// Queues a part of a body, as much of it as there is room for, and says how
    /// much that was. `end` ends the body once all of `data` is queued.
    pub fn send(&mut self, stream: u32, data: &[u8], end: bool) -> Result<usize, Denied> {
        let most = self.limits.queue;
        let server = self.server;
        let stream = self.streams.get_mut(&stream).filter(|s| !s.ended && !s.ending && (s.answered || !server));
        let stream = stream.ok_or(Denied::Ended)?;
        let n = data.len().min(most.saturating_sub(stream.queue.len()));
        stream.queue.extend(data.iter().take(n));
        stream.ending = end && n == data.len();
        Ok(n)
    }

    /// How many bytes of a stream's body wait for the line; None once the stream
    /// has ended or this side has said all on it.
    pub fn waiting(&self, stream: u32) -> Option<usize> {
        self.streams.get(&stream).filter(|s| !s.ended).map(|s| s.queue.len())
    }

    /// Says that the caller is done with so many bytes of a stream's body, so that
    /// the peer may send more.
    pub fn consumed(&mut self, stream: u32, n: usize) {
        self.consumed_of_all(n);
        self.consumed_of_one(stream, n);
    }

    /// The same for the window of one stream: a caller that has a sender wait holds
    /// this back and not that of all, which other streams need.
    pub fn consumed_of_one(&mut self, stream: u32, n: usize) {
        let n = u32::try_from(n).unwrap_or(u32::MAX);
        let more = self.streams.get_mut(&stream).filter(|s| !s.peer_ended).and_then(|s| s.inward.consume(n));
        if let Some(more) = more {
            frame::put(&mut self.out, frame::WINDOW_UPDATE, 0, stream, &more.to_be_bytes());
        }
    }

    /// The same for the window of all streams together.
    pub fn consumed_of_all(&mut self, n: usize) {
        let n = u32::try_from(n).unwrap_or(u32::MAX);
        if self.failed.is_none()
            && let Some(more) = self.inward.consume(n)
        {
            frame::put(&mut self.out, frame::WINDOW_UPDATE, 0, 0, &more.to_be_bytes());
        }
    }

    /// Ends a stream early. No event of it comes any more.
    pub fn reset(&mut self, stream: u32, code: Code) {
        if self.streams.remove(&stream).is_none() {
            return;
        }
        self.put_reset(stream, code);
        let mut passed = 0usize;
        self.events.retain(|event| match event {
            Event::Data { stream: s, data } if *s == stream => {
                passed = passed.saturating_add(data.len());
                false
            }
            Event::Request { stream: s, .. } | Event::Response { stream: s, .. } | Event::End { stream: s } => {
                *s != stream
            }
            _ => true,
        });
        self.consumed_of_all(passed);
    }

    /// Asks the peer for a sign of life; [`Event::Pong`] brings `payload` back.
    pub fn ping(&mut self, payload: [u8; 8]) {
        if self.failed.is_none() {
            self.pings = self.pings.saturating_add(1);
            frame::put(&mut self.out, frame::PING, 0, 0, &payload);
            self.fill();
        }
    }

    /// Has each ping and each answer to one go with so many bytes that say nothing:
    /// alone, they have a length by which anybody knows them.
    pub fn fills(&mut self, filling: fn() -> usize) {
        self.filling = Some(filling);
    }

    fn fill(&mut self) {
        if let Some(filling) = self.filling {
            frame::put(&mut self.out, frame::FILLING, 0, 0, &alloc::vec![0; filling().min(frame::PAYLOAD)]);
        }
    }

    /// Takes no new streams any more, and tells the peer. The open ones go on.
    pub fn close(&mut self) {
        if !self.closing {
            self.goaway(Code::NO_ERROR);
        }
    }

    /// Whether no new stream can be opened here.
    pub fn closing(&self) -> bool {
        self.closing || self.peer_closing || self.number > MOST
    }

    /// How many streams are open.
    pub fn open_streams(&self) -> usize {
        self.streams.len()
    }

    /// The next bytes for the line, at most about `most` (and at least 2 KiB, if
    /// there are so many). The bodies of all streams take turns, frame by frame, and
    /// each frame is made here: a caller that takes little at a time, and only
    /// when the line is free, lets a short request pass a long one.
    pub fn take_outgoing(&mut self, most: usize) -> Vec<u8> {
        let most = most.max(LEAST_TAKE);
        while self.out.len() < most && self.put_data(most.saturating_sub(self.out.len())) {}
        if self.out.len() <= most {
            return core::mem::take(&mut self.out);
        }
        let rest = self.out.split_off(most);
        core::mem::replace(&mut self.out, rest)
    }

    /// Makes the next frame with a part of a body, of at most `room` bytes.
    fn put_data(&mut self, room: usize) -> bool {
        let Some(room) = room.checked_sub(frame::HEAD) else { return false };
        let line = usize::try_from(self.window).unwrap_or(0);
        let ready = |s: &Stream| {
            let open = line.min(usize::try_from(s.window).unwrap_or(0));
            !s.ended && if s.queue.is_empty() { s.ending } else { open > 0 }
        };
        let after = (Bound::Excluded(self.turn), Bound::Unbounded);
        let mut turns = self.streams.range(after).chain(self.streams.range(..=self.turn));
        let Some(id) = turns.find(|(_, s)| ready(s)).map(|(id, _)| *id) else { return false };
        let Some(stream) = self.streams.get_mut(&id) else { return false };
        let may = stream.queue.len().min(line).min(usize::try_from(stream.window).unwrap_or(0)).min(frame::PAYLOAD);
        let n = may.min(room);
        if n < may.min(LEAST_DATA) {
            return false;
        }
        let part: Vec<u8> = stream.queue.drain(..n).collect();
        let end = stream.ending && stream.queue.is_empty();
        stream.window = stream.window.saturating_sub(n as i64);
        self.window = self.window.saturating_sub(n as i64);
        frame::put(&mut self.out, frame::DATA, if end { frame::END_STREAM } else { 0 }, id, &part);
        self.turn = id;
        self.ended_if(id, end);
        true
    }
}

/// The payload without its filling.
fn unpadded(head: Head, payload: &[u8]) -> Result<&[u8], Fault> {
    if !head.has(frame::PADDED) {
        return Ok(payload);
    }
    payload
        .split_first()
        .and_then(|(filling, rest)| rest.get(..rest.len().checked_sub(usize::from(*filling))?))
        .ok_or_else(|| protocol("a frame that is all filling"))
}
