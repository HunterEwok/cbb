// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The HTTP/2 client against a fake server, and the fake platform the
//! platforms' own tests post to.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cbb_core::certs;
use rustls::{ServerConnection, StreamOwned};

use super::*;

/// A folder of one test, gone with it.
pub(super) struct Folder(pub std::path::PathBuf);

impl Folder {
    pub(super) fn new() -> Folder {
        let name = cbb_core::bytes::hex(&cbb_core::bytes::random_bytes::<8>());
        let dir = std::env::temp_dir().join(format!("cbb-wake-{name}"));
        std::fs::create_dir(&dir).unwrap();
        Folder(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A certificate and its key, made up for one test.
pub(super) fn made_up() -> (Vec<u8>, Vec<u8>) {
    let key = certs::new_key().unwrap();
    (certs::self_signed("test", &certs::signing_key(&key).unwrap()).unwrap(), key)
}

/// A fake HTTP/2 server for one request: reads the preface, the settings,
/// a request, and answers with `status` (indexed when 200, else a literal)
/// and the body.
fn fake_h2(status: u16, body: &'static [u8]) -> (SocketAddr, std::thread::JoinHandle<Vec<u8>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    let t = std::thread::spawn(move || {
        let (mut s, _) = l.accept().unwrap();
        let mut pre = [0u8; 24];
        s.read_exact(&mut pre).unwrap();
        // Our settings first, then read theirs and the request.
        s.write_all(&[0, 0, 0, 4, 0, 0, 0, 0, 0]).unwrap();
        let mut got = Vec::new();
        loop {
            let mut h = [0u8; 9];
            s.read_exact(&mut h).unwrap();
            let len = u32::from_be_bytes([0, h[0], h[1], h[2]]) as usize;
            let mut p = vec![0u8; len];
            s.read_exact(&mut p).unwrap();
            if h[3] == 1 {
                got.extend_from_slice(&p);
            }
            if h[3] == 0 && h[4] & 1 != 0 {
                break;
            }
        }
        let block: Vec<u8> = if status == 200 {
            vec![0x88]
        } else {
            let mut b = vec![0x08, 3];
            b.extend_from_slice(status.to_string().as_bytes());
            b
        };
        let end = if body.is_empty() { 0x5 } else { 0x4 };
        let mut out = vec![0, 0, block.len() as u8, 1, end, 0, 0, 0, 1];
        out.extend_from_slice(&block);
        if !body.is_empty() {
            out.extend_from_slice(&[0, 0, body.len() as u8, 0, 1, 0, 0, 0, 1]);
            out.extend_from_slice(body);
        }
        s.write_all(&out).unwrap();
        // Keep the socket open until the client reads the answer.
        let mut rest = [0u8; 64];
        let _ = s.read(&mut rest);
        got
    });
    (addr, t)
}

/// A host may have taken a request and closed before it answered: the phone would be
/// woken twice if it got the request again.
#[test]
fn a_request_that_may_have_been_taken_is_not_posted_again() {
    let (reach, taken) = platform(100, |_, body| (if body == b"lost" { 0 } else { 200 }, Vec::new()));
    let pool = h2::Pool::new(reach, apns::PRODUCTION, Duration::from_secs(5));
    assert_eq!(pool.post("/a", &[], b"one").unwrap().status, Some(200));
    let e = pool.post("/b", &[], b"lost").unwrap_err();
    assert!(e.for_log().contains("closed the connection"), "{}", e.for_log());
    assert_eq!(taken.lock().unwrap().len(), 2);
    assert_eq!(pool.post("/c", &[], b"two").unwrap().status, Some(200));
}

/// A kept connection that the host closed meanwhile takes no request.
#[test]
fn a_connection_closed_meanwhile_is_not_used() {
    let (reach, taken) = platform(1, |_, _| (200, Vec::new()));
    let pool = h2::Pool::new(reach, apns::PRODUCTION, Duration::from_secs(5));
    for n in 1..=5 {
        assert_eq!(pool.post("/a", &[], b"x").unwrap().status, Some(200));
        assert_eq!(taken.lock().unwrap().len(), n);
    }
    let (reach, _) = platform(100, |_, _| (200, Vec::new()));
    let pool = h2::Pool::new(reach, apns::PRODUCTION, Duration::from_secs(5));
    pool.post("/a", &[], b"x").unwrap();
    assert!(pool.ready(), "a good one is kept");
    pool.post("/a", &[], b"bye").unwrap();
    let start = std::time::Instant::now();
    while pool.ready() {
        assert!(start.elapsed() < Duration::from_secs(20), "the closed connection is still kept");
        std::thread::yield_now();
    }
}

#[test]
fn the_http2_client_posts_and_reads_the_status_and_the_body() {
    for (status, body) in [(200u16, &b""[..]), (410, &br#"{"reason":"Unregistered"}"#[..])] {
        let (addr, t) = fake_h2(status, body);
        let s = TcpStream::connect(addr).unwrap();
        let mut c = h2::Conn::start(s).unwrap();
        let a = c.post("api.push.apple.com", "/3/device/00ff", &[("apns-topic", "tools.cbb")], b"{}").unwrap();
        assert_eq!(a.status, Some(status));
        assert_eq!(a.body, body);
        let block = t.join().unwrap();
        assert_eq!(block, h2::header_block("api.push.apple.com", "/3/device/00ff", &[("apns-topic", "tools.cbb")]));
        assert_eq!(apns::outcome(&a).outcome, if status == 200 { Outcome::Sent } else { Outcome::Gone });
    }
}

/// Against Apple's sandbox, without a provider token: Apple answers 403
/// with its reason, which shows the HTTP/2 client, its TLS and the
/// reading of an answer on the real server. Run by hand:
/// `CBB_PUSH_LIVE_ROOTS=/etc/ssl/certs/ca-certificates.crt cargo test -p cbb-member pushd::tests::live -- --ignored`.
#[test]
#[ignore = "reaches Apple's sandbox"]
fn live_apple_sandbox_answers_without_a_token() {
    use rustls::pki_types::pem::PemObject;
    let roots = std::env::var("CBB_PUSH_LIVE_ROOTS").unwrap_or("/etc/ssl/certs/ca-certificates.crt".into());
    let mut store = rustls::RootCertStore::empty();
    store.add_parsable_certificates(
        rustls::pki_types::CertificateDer::pem_file_iter(roots).unwrap().filter_map(|c| c.ok()),
    );
    let mut cfg = rustls::ClientConfig::builder_with_provider(Arc::new(cbb_core::tls::web::provider()))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_root_certificates(store)
        .with_no_client_auth();
    cfg.alpn_protocols = vec![b"h2".to_vec()];
    let host = apns::SANDBOX;
    let tcp = std::net::ToSocketAddrs::to_socket_addrs(&(host, 443))
        .unwrap()
        .next()
        .map(TcpStream::connect)
        .unwrap()
        .unwrap();
    let conn =
        rustls::ClientConnection::new(Arc::new(cfg), rustls::pki_types::ServerName::try_from(host).unwrap()).unwrap();
    let mut tls = StreamOwned::new(conn, tcp);
    while tls.conn.is_handshaking() {
        tls.conn.complete_io(&mut tls.sock).unwrap();
    }
    assert_eq!(tls.conn.alpn_protocol(), Some(&b"h2"[..]));
    let mut c = h2::Conn::start(tls).unwrap();
    let path = format!("/3/device/{}", "00".repeat(32));
    let a = c
        .post(host, &path, &[("apns-topic", apns::TOPIC), ("apns-push-type", "alert")], apns::payload(true).as_bytes())
        .unwrap();
    std::eprintln!("status {:?} body {}", a.status, String::from_utf8_lossy(&a.body));
    assert!(String::from_utf8_lossy(&a.body).contains("reason"));
    // A second request on the same connection.
    let a = c.post(host, &path, &[("apns-topic", apns::TOPIC)], b"{}").unwrap();
    assert!(String::from_utf8_lossy(&a.body).contains("reason"));
}

/// One request a fake platform took: its header block and its body.
pub(super) type Taken = Arc<Mutex<Vec<(Vec<u8>, Vec<u8>)>>>;

/// A fake platform's answer to a header block and a body: a status and a
/// body.
type Answers = dyn Fn(&[u8], &[u8]) -> (u16, Vec<u8>);

/// A fake platform host over TLS and HTTP/2, at one address for every host
/// name: each request gets `answer`'s status and body, and a connection is
/// closed after `per_conn` requests, after one with the status 0, which
/// gets no answer, and without a word after the answer to the body `bye`. Gives the way to it and the requests
/// it took.
pub(super) fn platform(
    per_conn: usize,
    answer: impl Fn(&[u8], &[u8]) -> (u16, Vec<u8>) + Send + Sync + 'static,
) -> (super::h2::Reach, Taken) {
    let (cert, key) = made_up();
    let clock = cbb_engine::cpb::lan::tls_clock();
    let server = Arc::new(cbb_core::tls::server(&cert, &key, b"h2", &clock).unwrap());
    let client = cbb_core::tls::client(&cert, &key, b"h2", &clock).unwrap();
    let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = tcp.local_addr().unwrap();
    let taken: Taken = Arc::default();
    let (seen, answer) = (taken.clone(), Arc::new(answer));
    std::thread::spawn(move || {
        for c in tcp.incoming() {
            let Ok(c) = c else { continue };
            let (server, seen, answer) = (server.clone(), seen.clone(), answer.clone());
            std::thread::spawn(move || {
                let Ok(conn) = ServerConnection::new(server) else { return };
                let mut s = StreamOwned::new(conn, c);
                if h2_serve(&mut s, per_conn, &seen, &*answer).is_err() {
                    return;
                }
                // A graceful close, as a platform's: what the client still
                // sends is read, so no reset throws away its answer.
                s.conn.send_close_notify();
                let _ = s.flush();
                let _ = s.sock.set_read_timeout(Some(Duration::from_secs(2)));
                let mut sink = [0u8; 4096];
                while matches!(s.sock.read(&mut sink), Ok(n) if n > 0) {}
            });
        }
    });
    (super::h2::Reach::at(Arc::new(client), addr), taken)
}

fn h2_frame(kind: u8, flags: u8, stream: u32, p: &[u8]) -> Vec<u8> {
    let len = u32::try_from(p.len()).unwrap().to_be_bytes();
    let mut f = vec![len[1], len[2], len[3], kind, flags];
    f.extend_from_slice(&stream.to_be_bytes());
    f.extend_from_slice(p);
    f
}

fn h2_serve(s: &mut (impl Read + Write), per_conn: usize, seen: &Taken, answer: &Answers) -> std::io::Result<()> {
    let mut preface = [0u8; 24];
    s.read_exact(&mut preface)?;
    s.write_all(&h2_frame(4, 0, 0, &[]))?;
    let (mut block, mut body, mut served) = (Vec::new(), Vec::new(), 0);
    while served < per_conn {
        let mut h = [0u8; 9];
        s.read_exact(&mut h)?;
        let len = u32::from_be_bytes([0, h[0], h[1], h[2]]) as usize;
        let (kind, flags) = (h[3], h[4]);
        let stream = u32::from_be_bytes([h[5], h[6], h[7], h[8]]) & 0x7fff_ffff;
        let mut p = vec![0u8; len];
        s.read_exact(&mut p)?;
        match kind {
            4 if flags & 1 == 0 => s.write_all(&h2_frame(4, 1, 0, &[]))?,
            1 => block.extend_from_slice(&p),
            0 => body.extend_from_slice(&p),
            _ => {}
        }
        if (kind == 0 || kind == 1) && flags & 1 != 0 {
            let (status, reply) = answer(&block, &body);
            seen.lock().unwrap().push((std::mem::take(&mut block), std::mem::take(&mut body)));
            if status == 0 {
                // It took the request and says nothing.
                return Ok(());
            }
            let bye = seen.lock().unwrap().last().is_some_and(|(_, body)| body == b"bye");
            let digits = status.to_string();
            let mut hb = vec![0x08, u8::try_from(digits.len()).unwrap()];
            hb.extend_from_slice(digits.as_bytes());
            let mut out = h2_frame(1, if reply.is_empty() { 5 } else { 4 }, stream, &hb);
            if !reply.is_empty() {
                out.extend(h2_frame(0, 1, stream, &reply));
            }
            served += 1;
            if served == per_conn {
                // GOAWAY: no stream after this one.
                let mut p = stream.to_be_bytes().to_vec();
                p.extend_from_slice(&[0; 4]);
                out.extend(h2_frame(7, 0, 0, &p));
            }
            s.write_all(&out)?;
            s.flush()?;
            if bye {
                return Ok(());
            }
        }
    }
    Ok(())
}

/// A way to a closed port: every dial fails.
pub(super) fn nowhere() -> super::h2::Reach {
    let (cert, key) = made_up();
    let client = cbb_core::tls::client(&cert, &key, b"h2", &cbb_engine::cpb::lan::tls_clock()).unwrap();
    let addr = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    super::h2::Reach::at(Arc::new(client), addr)
}
