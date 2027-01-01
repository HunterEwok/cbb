// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A watch whose phone is not near: its app sends the requests to the group's server
//! (docs/mailbox-client.md, "Over the app").

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::thread::JoinHandle;
use std::time::Duration;

use cbb_api::v1::event::Event as E;
use cbb_api::v1::host_request::{Does, Send};
use cbb_api::v1::host_request_answer::{End, Head, Says, Why};
use cbb_core::http2::{Connection, Event, Limits};
use cbb_core::tls::rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use cbb_core::tls::rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use cbb_core::tls::rustls::{self, DigitallySignedStruct, SignatureScheme};
use cbb_core::tls::{Session, web};
use cbb_engine::cpb::Cpb;
use cbb_engine::cpb::lan::tls_clock;

use super::*;

/// What the system under the app does.
#[derive(Default)]
struct System {
    /// The sockets of the requests under way.
    socks: Mutex<BTreeMap<u64, TcpStream>>,
    over: AtomicBool,
    /// It has no network.
    off: AtomicBool,
    /// It takes only a certificate that a public CA signed, whatever the app says.
    strict: AtomicBool,
    /// What the requests that went asked, and how many the engine ended.
    went: Mutex<Vec<String>>,
    ended: AtomicUsize,
}

/// Asks the engine which server this is, as the app does when its system asks it.
#[derive(Debug)]
struct Asks(u64, Engines);

#[derive(Clone)]
struct Engines(Arc<Cpb>);

impl std::fmt::Debug for Engines {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the engine")
    }
}

impl ServerCertVerifier for Asks {
    fn verify_server_cert(
        &self,
        own: &CertificateDer<'_>,
        rest: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let certificates = std::iter::once(own).chain(rest).map(|c| c.to_vec()).collect();
        let asks = api::HostRequestServer { request: self.0, certificates };
        let is = self.1.0.call(Op::HostRequestServer(asks));
        is.map(|_| ServerCertVerified::assertion()).map_err(|e| rustls::Error::General(e.code))
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        unreachable!()
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(message, cert, dss, &web::provider().signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        web::provider().signature_verification_algorithms.supported_schemes()
    }
}

fn cut(e: impl std::fmt::Display) -> (Why, String) {
    (Why::Cut, e.to_string())
}

impl System {
    /// Sends one request, and hands the engine what comes.
    fn sends(&self, engine: &Arc<Cpb>, number: u64, s: &Send) -> Result<(), (Why, String)> {
        let says = |says| {
            let answer = api::HostRequestAnswer { request: number, says: Some(says) };
            engine.call(Op::HostRequestAnswer(answer)).map(drop).map_err(|e| cut(e.code))
        };
        if self.off.load(Ordering::SeqCst) {
            return Err((Why::Unreachable, "the Internet connection appears to be offline".into()));
        }
        if self.strict.load(Ordering::SeqCst) {
            return Err((Why::System, "an SSL error has occurred".into()));
        }
        let (authority, path) = s.url.strip_prefix("https://").unwrap().split_once('/').unwrap();
        let mut sock = TcpStream::connect(authority).map_err(|e| (Why::Unreachable, e.to_string()))?;
        self.socks.lock().unwrap().insert(number, sock.try_clone().unwrap());
        let cfg = web::client(Arc::new(Asks(number, Engines(engine.clone()))), b"h2", &tls_clock()).unwrap();
        let mut tls = Session::client(Arc::new(cfg), ServerName::try_from("localhost").unwrap()).unwrap();
        let mut h2 = Connection::client(Limits::CLIENT);
        let mut stream = None;
        let mut buf = [0; 16 << 10];
        loop {
            if stream.is_none() && !tls.is_handshaking() {
                let length = s.body.len().to_string();
                let mut fields: Vec<_> = s.fields.iter().map(|f| (f.name.as_str(), f.value.as_str())).collect();
                assert!(fields.iter().all(|f| f.0 != "content-length"), "the system counts it");
                if !s.body.is_empty() {
                    fields.push(("content-length", &length));
                }
                let n = h2.request(&s.method, authority, &format!("/{path}"), &fields, s.body.is_empty()).unwrap();
                if !s.body.is_empty() {
                    assert_eq!(h2.send(n, &s.body, true), Ok(s.body.len()));
                    says(Says::Sent(true))?;
                }
                stream = Some(n);
                let what = path.rsplit('/').next().unwrap();
                self.went.lock().unwrap().push(format!("{} {}", s.method, if what.len() < 9 { what } else { "box" }));
            }
            if !tls.is_handshaking() {
                tls.write(&h2.take_outgoing(usize::MAX)).unwrap();
            }
            sock.write_all(&tls.take_outgoing()).map_err(cut)?;
            let n = match sock.read(&mut buf).map_err(cut)? {
                0 => return Err(cut("it ended")),
                n => n,
            };
            tls.feed(&buf[..n]).map_err(|e| cut(e.for_log()))?;
            while let n @ 1.. = tls.read(&mut buf) {
                h2.feed(0, &buf[..n]).unwrap();
            }
            while let Some(event) = h2.event() {
                match event {
                    Event::Response { head, .. } => {
                        let retry = head.field("retry-after").map(|v| String::from_utf8_lossy(v).into_owned());
                        let (status, retry_after) = (head.status.into(), retry.unwrap_or_default());
                        says(Says::Head(Head { status, retry_after }))?;
                    }
                    Event::Data { stream, data } => {
                        h2.consumed(stream, data.len());
                        says(Says::Bytes(data.to_vec()))?;
                    }
                    Event::End { .. } => return Ok(()),
                    Event::Reset { code, .. } => return Err(cut(code)),
                    _ => {}
                }
            }
        }
    }

    fn cancels(&self, number: u64) {
        if let Some(sock) = self.socks.lock().unwrap().remove(&number) {
            let _ = sock.shutdown(Shutdown::Both);
        }
    }

    /// The network is another one: what went over the last one ends without a word.
    fn moves(&self, d: &Device) {
        d.engine.call(Op::HostNetwork(api::HostNetwork {})).unwrap();
    }
}

/// The app of a device without sockets, for as long as this is there.
struct App(Arc<System>, Option<JoinHandle<()>>);

impl App {
    fn of(d: &Device) -> App {
        let (system, engine, events) = (Arc::new(System::default()), d.engine.clone(), d.events.clone());
        let me = system.clone();
        let run = move || {
            let mut heard = 0;
            while !me.over.load(Ordering::SeqCst) {
                let new = events.lock().unwrap()[heard..].to_vec();
                heard += new.len();
                for r in new.into_iter().filter_map(|e| if let E::HostRequest(r) = e { Some(r) } else { None }) {
                    let Some(Does::Send(send)) = r.does else {
                        me.ended.fetch_add(1, Ordering::SeqCst);
                        me.cancels(r.request);
                        continue;
                    };
                    let (me, engine) = (me.clone(), engine.clone());
                    std::thread::spawn(move || {
                        let (why, details) =
                            me.sends(&engine, r.request, &send).err().unwrap_or((Why::Done, String::new()));
                        let end = Says::End(End { why: why.into(), details });
                        let end = api::HostRequestAnswer { request: r.request, says: Some(end) };
                        // One that the engine ended has no end of its own.
                        let _ = engine.call(Op::HostRequestAnswer(end));
                        me.cancels(r.request);
                    });
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            let all: Vec<u64> = me.socks.lock().unwrap().keys().copied().collect();
            all.into_iter().for_each(|n| me.cancels(n));
        };
        App(system, Some(std::thread::spawn(run)))
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.0.over.store(true, Ordering::SeqCst);
        self.1.take().unwrap().join().unwrap();
    }
}

/// A watch of a group whose main device is a computer: it came by an invitation and
/// exchanges over the group's server, and its engine opens no connection.
fn alone(tag: &str, own: &Own) -> (Device, Device, App) {
    let (host, watch) = (host(tag, own), Device::without_sockets(tag, "Watch"));
    let app = App::of(&watch);
    let (invites, line) = invite(&host);
    let joins = joins(&watch, &line);
    let (version, fingerprint) = asked(&host, &invites);
    assert_eq!(shows(&watch, &joins), fingerprint);
    host.answer(&invites, version, A::Confirm(true)).unwrap();
    host.done(&invites);
    watch.done(&joins);
    until("its mailbox is open", &[&host, &watch], || away(&watch).server.unwrap().connected);
    (host, watch, app)
}

fn exchange(one: &Device, other: &Device, text: &str) {
    for (from, to) in [(one, other), (other, one)] {
        let text = format!("{text} of {}", from.name);
        from.copy(&text);
        until(&text, &[one, other], || to.came(&text) == 1);
    }
}

#[test]
fn a_watch_alone_joins_and_exchanges_over_the_server() {
    let own = Own::new(None);
    let (host, watch, app) = alone("watch-alone", &own);
    exchange(&host, &watch, "the first");
    let went = app.0.went.lock().unwrap().clone();
    assert!(["GET live", "POST units"].iter().all(|w| went.iter().any(|o| o == w)), "{went:?}");

    // Another network: the live answer begins anew, without a wait.
    let ended = app.0.ended.load(Ordering::SeqCst);
    app.0.moves(&watch);
    until("its live answer ended", &[&watch], || app.0.ended.load(Ordering::SeqCst) > ended);
    exchange(&host, &watch, "after the change");

    // The person turns the internet off: everything under way ends, and nothing goes.
    watch.engine.call(Op::AwaySet(api::AwaySet { on: false, consent: false })).unwrap();
    until("nothing is under way", &[&watch], || app.0.socks.lock().unwrap().is_empty());
    watch.copy("nobody gets this");
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(host.came("nobody gets this"), 0);
    until("the host sees that it is away", &[&host, &watch], || !host.online().contains(&"Watch".into()));
    assert!(app.0.socks.lock().unwrap().is_empty());
}

/// Why it does not go is what the person hears: no network, and a server with a
/// certificate that the system of the watch does not take.
#[test]
fn a_watch_says_why_it_does_not_reach_the_server() {
    let own = Own::new(None);
    let (host, watch, app) = alone("watch-why", &own);
    let why = |code: &str| {
        app.0.moves(&watch);
        until(code, &[&watch], || {
            let server = away(&watch).server.unwrap();
            let cause = server.detail.strip_prefix(code).and_then(|d| d.strip_prefix(": "));
            !server.error.is_empty() && cause.is_some_and(|c| !c.is_empty())
        });
    };
    app.0.off.store(true, Ordering::SeqCst);
    why("server/unreachable");
    app.0.off.store(false, Ordering::SeqCst);
    app.0.strict.store(true, Ordering::SeqCst);
    why("server/certificate");
    app.0.strict.store(false, Ordering::SeqCst);
    app.0.moves(&watch);
    until("it is connected again", &[&watch], || away(&watch).server.unwrap().connected);
    exchange(&host, &watch, "after all");
}
