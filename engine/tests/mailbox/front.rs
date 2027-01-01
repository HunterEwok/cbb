// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A server that says what the test has it say, over HTTP/2.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use cbb_core::certs::{Cert, new_key, self_signed, signing_key};
use cbb_core::http2::{Connection, Event, Limits};
use cbb_core::mailbox::address::Address;
use cbb_core::tls::{Session, provider, rustls};
use cbb_engine::cpb::lan::tls_clock;

use super::own::LONG;

/// The head of a request, and the connection on which it came.
#[derive(Debug)]
pub struct Request {
    pub wire: usize,
    pub stream: u32,
    pub method: String,
    pub path: String,
    /// The bytes of its path and its fields.
    pub size: usize,
}

struct Wire {
    tcp: TcpStream,
    tls: Session,
    h2: Connection,
}

impl Wire {
    fn flush(&mut self) {
        while !self.tls.is_handshaking() {
            let plain = self.h2.take_outgoing(16 << 10);
            if plain.is_empty() {
                break;
            }
            self.tls.write(&plain).unwrap();
        }
        // The client may be gone.
        let _ = self.tcp.write_all(&self.tls.take_outgoing());
    }
}

type Wires = Arc<Mutex<Vec<Arc<Mutex<Wire>>>>>;

pub struct Front {
    pub address: Address,
    wires: Wires,
    pub requests: Receiver<Request>,
    pub bodies: Receiver<Vec<u8>>,
    /// The kind of each frame, and the length of what is in it.
    pub frames: Receiver<(u8, usize)>,
}

impl Front {
    /// One that speaks this protocol; without any it takes no notice of what a client offers.
    pub fn new(protocol: &[u8]) -> Front {
        let der = new_key().unwrap();
        let cert = self_signed("odd", &signing_key(&der).unwrap()).unwrap();
        let key = Some(Cert::parse(&cert).unwrap().key_hash());
        let mut cfg = rustls::ServerConfig::builder_with_details(Arc::new(provider()), tls_clock())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert.into()], rustls::pki_types::PrivatePkcs8KeyDer::from(der).into())
            .unwrap();
        cfg.alpn_protocols = Some(protocol.to_vec()).into_iter().filter(|p| !p.is_empty()).collect();
        let cfg = Arc::new(cfg);
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let ((ask, requests), (tell, bodies), (say, frames)) = (channel(), channel(), channel());
        let wires = Wires::default();
        let all = wires.clone();
        std::thread::spawn(move || {
            while let Ok((tcp, _)) = l.accept() {
                let read = tcp.try_clone().unwrap();
                let (tls, h2) = (Session::server(cfg.clone()).unwrap(), Connection::server(Limits::SERVER));
                let wire = Arc::new(Mutex::new(Wire { tcp, tls, h2 }));
                let mut all = all.lock().unwrap();
                all.push(wire.clone());
                let (n, ask, tell, say) = (all.len() - 1, ask.clone(), tell.clone(), say.clone());
                std::thread::spawn(move || reads(n, read, &wire, (&ask, &tell, &say)));
            }
        });
        let address = Address { key, ..Address::typed(&format!("127.0.0.1:{port}")).unwrap() };
        Front { address, wires, requests, bodies, frames }
    }

    #[track_caller]
    pub fn request(&self) -> Request {
        self.requests.recv_timeout(LONG).unwrap()
    }

    /// How many connections there were.
    pub fn count(&self) -> usize {
        self.wires.lock().unwrap().len()
    }

    fn wire(&self, n: usize) -> Arc<Mutex<Wire>> {
        self.wires.lock().unwrap()[n].clone()
    }

    pub fn on<T>(&self, wire: usize, f: impl FnOnce(&mut Connection) -> T) -> T {
        let wire = self.wire(wire);
        let mut wire = wire.lock().unwrap();
        let r = f(&mut wire.h2);
        wire.flush();
        r
    }

    /// Answers with this body.
    pub fn answers(&self, r: &Request, body: &[u8]) {
        self.says(r, 200, body);
    }

    /// The same with this status.
    pub fn says(&self, r: &Request, status: u16, body: &[u8]) {
        self.on(r.wire, |h2| {
            h2.respond(r.stream, status, &[], false).unwrap();
            h2.send(r.stream, body, true).unwrap();
        });
    }

    /// Bytes inside the TLS that need be no HTTP/2.
    pub fn raw(&self, wire: usize, b: &[u8]) {
        let wire = self.wire(wire);
        let mut wire = wire.lock().unwrap();
        wire.tls.write(b).unwrap();
        wire.flush();
    }

    /// The connection breaks off.
    pub fn cut(&self, wire: usize) {
        self.wire(wire).lock().unwrap().tcp.shutdown(Shutdown::Both).unwrap();
    }
}

type Tells<'a> = (&'a Sender<Request>, &'a Sender<Vec<u8>>, &'a Sender<(u8, usize)>);

fn reads(n: usize, mut tcp: TcpStream, wire: &Mutex<Wire>, (ask, tell, say): Tells<'_>) {
    let mut buf = [0; 16 << 10];
    // Behind what a client says first.
    let (mut plain, mut at) = (Vec::new(), 24);
    let mut bodies = std::collections::BTreeMap::<u32, Vec<u8>>::new();
    while let Ok(got @ 1..) = tcp.read(&mut buf) {
        let mut wire = wire.lock().unwrap();
        let fine = wire.tls.feed(&buf[..got]).is_ok();
        while let len @ 1.. = wire.tls.read(&mut buf) {
            // One that spoke no HTTP/2 may have given up already.
            let _ = wire.h2.feed(0, &buf[..len]);
            plain.extend_from_slice(&buf[..len]);
            while let Some(&[a, b, c, kind, ..]) = plain.get(at..).filter(|f| f.len() >= 9) {
                let len = u32::from_be_bytes([0, a, b, c]) as usize;
                at += 9 + len;
                let _ = say.send((kind, len));
            }
            while let Some(event) = wire.h2.event() {
                match event {
                    Event::Request { stream, head } => {
                        let field = |n: &str| head.field(n).map_or(0, <[u8]>::len);
                        let size = head.path.len()
                            + ["authorization", "cbb-pad", "content-length"].map(field).iter().sum::<usize>();
                        drop(ask.send(Request {
                            wire: n,
                            stream,
                            method: String::from_utf8_lossy(&head.method).into(),
                            path: String::from_utf8_lossy(&head.path).into(),
                            size,
                        }));
                    }
                    Event::Data { stream, data } => {
                        bodies.entry(stream).or_default().extend_from_slice(&data);
                        wire.h2.consumed(stream, data.len());
                    }
                    Event::End { stream } => drop(tell.send(bodies.remove(&stream).unwrap_or_default())),
                    _ => {}
                }
            }
        }
        wire.flush();
        if !fine {
            return;
        }
    }
}
