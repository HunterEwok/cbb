// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb's way to the group's hub over VLESS with XHTTP
//! (docs/protocol.md, section 11, "VLESS"), for networks that block
//! WireGuard and AmneziaWG: HTTPS to the forwarder's own site, whose web
//! server passes the offer's path to the forwarder. As internal/vless's
//! client, it is a local UDP port: the tunnel (src/tunnel.rs) sends its
//! WireGuard packets there, and they go to the forwarder inside VLESS, in
//! XHTTP's `packet-up` mode, which is plain HTTP requests: one GET carries
//! the forwarder's answers, POSTs carry the packets, at most 32 KiB each,
//! one after another, gathered for 10 to 50 ms. A session that fails is
//! dropped and the next packet opens a new one.
//!
//! The TLS is rustls with the core's provider (cbb_core::tls::web), the
//! site's certificate checked against the roots of the system (or
//! SSL_CERT_FILE). Unlike Xray's client, which speaks HTTP/2 in a browser's
//! ClientHello, it speaks HTTP/1.1 in rustls's own: a difference a network
//! can see, not a weakness, as the packets are WireGuard with the member
//! TLS inside. The bytes of VLESS and XHTTP are the core's
//! (cbb_core::vless).

use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cbb_core::tls::rustls::pki_types::pem::PemObject;
use cbb_core::tls::rustls::pki_types::{CertificateDer, ServerName};
use cbb_core::tls::rustls::{self, ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use cbb_core::vless::{self as cv, Body, Chunked, Down, Link};
use serde_json::Value;

use crate::error::{Context, Error, Result};

/// The CA bundles of the common Linux systems, the first that exists
/// taken, unless SSL_CERT_FILE names one.
#[cfg(not(any(target_vendor = "apple", windows)))]
const ROOTS: &[&str] = &[
    "/etc/ssl/certs/ca-certificates.crt",
    "/etc/pki/tls/certs/ca-bundle.crt",
    "/etc/ssl/ca-bundle.pem",
    "/etc/ssl/cert.pem",
];

/// Android's CA folders: the one the system updates (Android 14 and
/// later), then the one the system image holds.
#[cfg(not(any(target_vendor = "apple", windows)))]
const ROOT_DIRS: &[&str] = &["/apex/com.android.conscrypt/cacerts", "/system/etc/security/cacerts"];

/// How long a connection or a request may take.
const TIMEOUT: Duration = Duration::from_secs(10);
/// How often the threads look whether they should stop.
const POLL: Duration = Duration::from_millis(250);
/// The packets held while no session carries them; older ones are dropped,
/// as a network would.
const MAX_QUEUE: usize = 64;
/// The longest wait before a failed session is tried again.
const MAX_BACKOFF: Duration = Duration::from_secs(30);

type Tls = StreamOwned<ClientConnection, TcpStream>;

/// What the threads share: the link, the web under it and where answers go.
struct Ctx {
    link: Link,
    web: Arc<dyn Web>,
    /// VLESS's request header, which the first upload of a session carries.
    header: Vec<u8>,
    out: Out,
    stop: Arc<AtomicBool>,
    log: Arc<dyn Fn(&str) + Send + Sync>,
}

/// Where the forwarder's answers go.
enum Out {
    /// The local UDP port, to the tunnel's socket, which the packets come
    /// from.
    Udp { udp: UdpSocket, peer: Mutex<Option<SocketAddr>> },
    /// The local connection whose bytes the stream carries (`Stream`).
    Stream(TcpStream),
}

/// The running way. Dropping it stops it.
pub struct Client {
    addr: SocketAddr,
    ctx: Arc<Ctx>,
    thread: Option<JoinHandle<()>>,
}

/// Checks the `vless` settings of a hub's offer: XHTTP, which this member
/// speaks; an older forwarder's REALITY is refused.
pub fn check_offer(offer: &Value) -> Result<()> {
    Link::from_offer(offer).map(|_| ())
}

impl Client {
    /// Starts the way for the `vless` settings of a hub's offer. Nothing is
    /// sent until the tunnel sends its first packet.
    pub fn start(offer: &Value, log: Arc<dyn Fn(&str) + Send + Sync>) -> Result<Client> {
        let link = Link::from_offer(offer)?;
        let web = web_for(&link)?;
        let udp = UdpSocket::bind("127.0.0.1:0")
            .context(cbb_core::en!("cannot open the local port of the way over VLESS"))?;
        udp.set_read_timeout(Some(POLL)).context(cbb_core::en!("cannot open the local port of the way over VLESS"))?;
        let addr = udp.local_addr().context(cbb_core::en!("cannot open the local port of the way over VLESS"))?;
        let header = cv::request_header(&link.id);
        let out = Out::Udp { udp, peer: Mutex::new(None) };
        let ctx = Arc::new(Ctx { link, web, header, out, stop: Arc::new(AtomicBool::new(false)), log });
        let thread = {
            let ctx = ctx.clone();
            std::thread::spawn(move || upload(&ctx))
        };
        Ok(Client { addr, ctx, thread: Some(thread) })
    }

    /// The local address the tunnel sends to.
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.ctx.stop.store(true, Ordering::SeqCst);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// A TCP stream over VLESS to the forwarder's registrations
/// (docs/protocol.md, section 13, "VLESS"), as internal/vless's
/// DialRegistration: a local port that takes one connection, whose bytes go
/// inside VLESS with the registrations' user ID and path, in XHTTP's
/// `packet-up` mode. The stream ends when either side closes. Dropping it
/// stops it.
pub struct Stream {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Stream {
    /// Opens the stream's local port for the way in `link` (the group's
    /// XHTTP settings or the project's); nothing is sent before a
    /// connection to it.
    pub fn registration(link: &Link, log: Arc<dyn Fn(&str) + Send + Sync>) -> Result<Stream> {
        let mut link = link.clone();
        link.path = cv::registration_path(&link.path).to_string();
        link.id = cv::REGISTRATION_ID;
        let web = web_for(&link)?;
        let what = "cannot open the local port of the stream over VLESS";
        let ln = std::net::TcpListener::bind("127.0.0.1:0").context(what)?;
        ln.set_nonblocking(true).context(what)?;
        let addr = ln.local_addr().context(what)?;
        let stop = Arc::new(AtomicBool::new(false));
        let thread = {
            let stop = stop.clone();
            std::thread::spawn(move || {
                let deadline = Instant::now() + TIMEOUT;
                let tcp = loop {
                    if stop.load(Ordering::SeqCst) || Instant::now() > deadline {
                        return;
                    }
                    match ln.accept() {
                        // Only this user's own connection, from 127.0.0.1:
                        // any local user may connect to a loopback port.
                        Ok((t, from))
                            if from.ip() == std::net::IpAddr::from([127, 0, 0, 1])
                                && crate::tunnel::own_user(&crate::tunnel::tcp_table(), from, Some(addr)) =>
                        {
                            break t;
                        }
                        Ok(_) => {}
                        Err(_) => std::thread::sleep(Duration::from_millis(20)),
                    }
                };
                drop(ln);
                if tcp.set_nonblocking(false).is_err() || tcp.set_read_timeout(Some(POLL)).is_err() {
                    return;
                }
                let Ok(reader) = tcp.try_clone() else { return };
                let header = cv::stream_header(&link.id, cv::REGISTRATION_PORT);
                let ctx = Arc::new(Ctx { link, web, header, out: Out::Stream(tcp), stop, log });
                carry(&ctx, &reader);
            })
        };
        Ok(Stream { addr, stop, thread: Some(thread) })
    }

    /// The local address to connect to.
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// The stream's uploads: the local connection's bytes, gathered, in one
/// session, until either side ends it.
fn carry(ctx: &Arc<Ctx>, tcp: &TcpStream) {
    let mut session = Session::open(ctx);
    let mut queue: VecDeque<Vec<u8>> = VecDeque::new();
    let mut buf = vec![0u8; 16 << 10];
    let queued = |q: &VecDeque<Vec<u8>>| q.iter().map(Vec::len).sum::<usize>();
    'run: while !ctx.stop.load(Ordering::SeqCst) && !session.ended.load(Ordering::SeqCst) {
        let mut reader = tcp;
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => queue.push_back(buf[..n].to_vec()),
            Err(e) if timed_out(&e) => continue,
            Err(_) => break,
        }
        let until = Instant::now() + Duration::from_millis(u64::from(between(10, 50)));
        while Instant::now() < until && queued(&queue) < cv::MAX_POST {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => queue.push_back(buf[..n].to_vec()),
                Err(e) if timed_out(&e) => break,
                Err(_) => break 'run,
            }
        }
        while !queue.is_empty() {
            if let Err(e) = session.send(ctx, &mut queue) {
                if !ctx.stop.load(Ordering::SeqCst) {
                    (ctx.log)(&cbb_core::said!("cbb: the stream over VLESS: {}", e.for_log()));
                }
                break 'run;
            }
        }
    }
    let _ = tcp.shutdown(std::net::Shutdown::Both);
    ctx.stop.store(true, Ordering::SeqCst);
}

/// The TLS of the web server: TLS 1.3, HTTP/1.1, the trust of the system:
/// the CA file SSL_CERT_FILE names; else, on Apple's systems and Windows,
/// which keep no CA file that every app may read, the system's own check;
/// else the system's CA files (Linux's bundles, Android's folders).
fn tls_config() -> Result<ClientConfig> {
    let builder = ClientConfig::builder_with_provider(Arc::new(cbb_core::tls::web::provider()))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .context(cbb_core::en!("cannot set up the TLS of the way over VLESS"))?;
    let mut config = match std::env::var_os("SSL_CERT_FILE") {
        Some(p) => {
            builder.with_root_certificates(roots_of(std::path::Path::new(&p), read_roots(std::path::Path::new(&p))?)?)
        }
        None => system_trust(builder)?,
    }
    .with_no_client_auth();
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(config)
}

type Builder = rustls::ConfigBuilder<ClientConfig, rustls::WantsVerifier>;
type WithTrust = rustls::ConfigBuilder<ClientConfig, rustls::client::WantsClientCert>;

/// The system's own check of a certificate, on Apple's systems and Windows.
#[cfg(any(target_vendor = "apple", windows))]
fn system_trust(builder: Builder) -> Result<WithTrust> {
    let verifier = rustls_platform_verifier::Verifier::new(Arc::new(cbb_core::tls::web::provider()))
        .map_err(|e| Error::msg(cbb_core::en!("the system's check of certificates for the way over VLESS: {}", e)))?;
    Ok(builder.dangerous().with_custom_certificate_verifier(Arc::new(verifier)))
}

/// The system's CA files: the first of Linux's bundles that exists, else
/// the folders of Android, one certificate in each file.
#[cfg(not(any(target_vendor = "apple", windows)))]
fn system_trust(builder: Builder) -> Result<WithTrust> {
    if let Some(p) = ROOTS.iter().map(std::path::Path::new).find(|p| p.exists()) {
        return Ok(builder.with_root_certificates(roots_of(p, read_roots(p)?)?));
    }
    let mut certs = Vec::new();
    for dir in ROOT_DIRS.iter().map(std::path::Path::new) {
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        for e in entries.flatten() {
            certs.extend(read_roots(&e.path()).unwrap_or_default());
        }
        if !certs.is_empty() {
            return Ok(builder.with_root_certificates(roots_of(dir, certs)?));
        }
    }
    Err(Error::msg(cbb_core::en!(
        "the system has no CA certificates for the way over VLESS; install them or set SSL_CERT_FILE"
    )))
}

/// The roots from certs, read at path, with the bench's own CA in the
/// time-scaled bench build.
fn roots_of(path: &std::path::Path, certs: Vec<CertificateDer<'static>>) -> Result<RootCertStore> {
    let mut roots = RootCertStore::empty();
    roots.add_parsable_certificates(certs);
    // The time-scaled bench build only, never a release: the CA of the
    // bench's web server in front of a forwarder too, whose certificate no
    // public CA signs (docs/maintainers/testbench-catalogue.md, W46). A file that is not
    // there yet is skipped.
    #[cfg(feature = "benchtime")]
    if let Some(file) = crate::testbuild::env_os("CBB_TEST_XHTTP_CA")
        && let Ok(extra) = read_roots(std::path::Path::new(&file))
    {
        roots.add_parsable_certificates(extra);
    }
    if roots.is_empty() {
        return Err(Error::msg(cbb_core::en!("{} has no CA certificates", path.display())));
    }
    Ok(roots)
}

fn read_roots(path: &std::path::Path) -> Result<Vec<CertificateDer<'static>>> {
    let certs = CertificateDer::pem_file_iter(path).context(cbb_core::en!("cannot read {}", path.display()))?;
    // A bundle may hold an entry rustls cannot read; the rest still count.
    Ok(certs.filter_map(|c| c.ok()).collect())
}

/// Random bytes; the system always has them where the tunnel runs.
fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    let _ = getrandom::fill(&mut b);
    b
}

/// A number from lo to hi, both included.
fn between(lo: u32, hi: u32) -> u32 {
    lo + u32::from_le_bytes(random()) % (hi - lo + 1)
}

/// A session's ID as Xray's client makes it: a random UUID.
fn session_id() -> String {
    random_uuid()
}

/// A random UUID (version 4), as a session's ID or a group's VLESS user ID.
pub(crate) fn random_uuid() -> String {
    let mut b: [u8; 16] = random();
    b[6] = b[6] & 0x0f | 0x40;
    b[8] = b[8] & 0x3f | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
}

/// Xray's padding of a request: 100 to 1000 X's.
fn padding() -> usize {
    between(100, 1000) as usize
}

fn timed_out(e: &io::Error) -> bool {
    matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut)
}

/// One request of XHTTP's `packet-up` mode, for whatever web carries it.
pub struct WebRequest<'a> {
    /// The link's site and path (`cv::target`, `cv::referer`).
    pub link: &'a Link,
    /// `{path}/{session}` or `{path}/{session}/{seq}`.
    pub target: String,
    /// The `Referer`, with Xray's padding.
    pub referer: String,
    /// The upload's body; empty for the download.
    pub body: Vec<u8>,
    /// The upload's number; None for the download.
    pub seq: Option<u64>,
}

/// The web under the way over VLESS: how XHTTP's requests reach the
/// forwarder's site. cbb's own is TLS on a TCP connection (`Native`); an
/// Apple Watch, whose apps may not open connections to the internet, gives
/// its URLSession instead (`set_web`, the API's watch network, D-146).
pub trait Web: Send + Sync {
    /// A session's uploads, in order.
    fn uploads(&self) -> Box<dyn Uploads>;
    /// Starts a session's download; `stop` says when to give up waiting.
    fn download(&self, req: &WebRequest<'_>, stop: &AtomicBool) -> Result<Box<dyn Download>>;
}

/// A session's uploads, one after another.
pub trait Uploads: Send {
    /// Sends one upload and waits for its answer's status.
    fn send(&mut self, req: &WebRequest<'_>, stop: &AtomicBool) -> Result<u16>;
}

/// A session's download, as its body comes.
pub trait Download: Send {
    /// What came of the body since the last call: Some bytes, None when
    /// nothing came for a while (about POLL); an error once the download
    /// ends or fails.
    fn next(&mut self) -> Result<Option<Vec<u8>>>;
}

/// The web an Apple Watch's app gives the member, while it has one.
static HOST_WEB: Mutex<Option<Arc<dyn Web>>> = Mutex::new(None);

/// Puts the host's web under every way over VLESS that starts from now on,
/// or cbb's own again (None).
pub fn set_web(web: Option<Arc<dyn Web>>) {
    *HOST_WEB.lock().unwrap_or_else(|e| e.into_inner()) = web;
}

/// Whether the host's web carries the ways over VLESS: a host with no
/// sockets to the internet, as an Apple Watch's app (D-146), which reaches
/// a hub only that way.
pub fn host_web() -> bool {
    HOST_WEB.lock().unwrap_or_else(|e| e.into_inner()).is_some()
}

/// The web for a way to the link's site: the host's, or TLS on TCP to the
/// link's address.
fn web_for(link: &Link) -> Result<Arc<dyn Web>> {
    if let Some(w) = HOST_WEB.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        return Ok(w);
    }
    let endpoint: SocketAddr = link
        .endpoint
        .parse()
        .map_err(|_| Error::msg(cbb_core::en!("{} is not an address", format!("{:?}", link.endpoint))))?;
    Ok(Arc::new(Native { endpoint, tls: Arc::new(tls_config()?) }))
}

/// cbb's own web: TLS 1.3 with HTTP/1.1 on a TCP connection to the site's
/// address from the offer.
struct Native {
    endpoint: SocketAddr,
    tls: Arc<ClientConfig>,
}

impl Native {
    /// A TLS connection to the web server, its handshake done.
    fn connect(&self, link: &Link) -> Result<Tls> {
        let what = || format!("cannot reach the forwarder's site at {}", self.endpoint);
        let tcp = TcpStream::connect_timeout(&self.endpoint, TIMEOUT).context(what())?;
        let _ = tcp.set_nodelay(true);
        tcp.set_read_timeout(Some(TIMEOUT)).context(what())?;
        tcp.set_write_timeout(Some(TIMEOUT)).context(what())?;
        let name = ServerName::try_from(link.server_name.clone())
            .map_err(|_| Error::msg(cbb_core::en!("{} is not a server name", format!("{:?}", link.server_name))))?;
        let conn = ClientConnection::new(self.tls.clone(), name).context(what())?;
        let mut tls = StreamOwned::new(conn, tcp);
        while tls.conn.is_handshaking() {
            tls.conn.complete_io(&mut tls.sock).context(cbb_core::en!("the TLS with {} fails", link.server_name))?;
        }
        tls.sock.set_read_timeout(Some(POLL)).context(what())?;
        Ok(tls)
    }
}

impl Web for Native {
    fn uploads(&self) -> Box<dyn Uploads> {
        Box::new(NativeUploads { endpoint: self.endpoint, tls: self.tls.clone(), post: None, left: 0 })
    }

    fn download(&self, req: &WebRequest<'_>, stop: &AtomicBool) -> Result<Box<dyn Download>> {
        let mut tls = self.connect(req.link)?;
        let head = request_head(req);
        tls.write_all(head.as_bytes())
            .and_then(|_| tls.flush())
            .context(cbb_core::en!("cannot ask the forwarder's site for the download"))?;
        let mut buf = Vec::new();
        let head = read_head(stop, &mut tls, &mut buf, Some(Instant::now() + TIMEOUT))?;
        if head.status != 200 {
            return Err(Error::msg(cbb_core::en!("the forwarder's site answers the download with {}", head.status)));
        }
        let left = match head.body {
            Body::Length(n) => n,
            _ => u64::MAX,
        };
        Ok(Box::new(NativeDownload { tls, body: head.body, chunked: Chunked::default(), left, data: buf, done: false }))
    }
}

/// The HTTP/1.1 head of a request, as `cv::request` writes it, with the
/// request's own `Referer`.
fn request_head(req: &WebRequest<'_>) -> String {
    let (target, referer, host) = (&req.target, &req.referer, &req.link.server_name);
    match req.seq {
        Some(_) => format!(
            "POST {target} HTTP/1.1\r\nHost: {host}\r\nReferer: {referer}\r\nContent-Length: {}\r\nContent-Type: application/octet-stream\r\nConnection: keep-alive\r\n\r\n",
            req.body.len()
        ),
        None => format!(
            "GET {target} HTTP/1.1\r\nHost: {host}\r\nReferer: {referer}\r\nAccept: */*\r\nConnection: keep-alive\r\n\r\n"
        ),
    }
}

/// A session's uploads on one connection at a time.
struct NativeUploads {
    endpoint: SocketAddr,
    tls: Arc<ClientConfig>,
    post: Option<Tls>,
    /// The requests the connection still takes before a new one, as Xray's
    /// client drops its connections after a few hundred.
    left: u32,
}

impl Uploads for NativeUploads {
    fn send(&mut self, req: &WebRequest<'_>, stop: &AtomicBool) -> Result<u16> {
        if self.post.is_none() || self.left == 0 {
            let native = Native { endpoint: self.endpoint, tls: self.tls.clone() };
            self.post = Some(native.connect(req.link)?);
            self.left = between(600, 900);
        }
        let tls = self.post.as_mut().expect("connected");
        let head = request_head(req);
        let sent = tls.write_all(head.as_bytes()).and_then(|_| tls.write_all(&req.body)).and_then(|_| tls.flush());
        if let Err(e) = sent {
            self.post = None;
            return Err(Error::with(cbb_core::en!("cannot upload to the forwarder's site"), e));
        }
        let head = match read_answer(stop, tls) {
            Ok(h) => h,
            Err(e) => {
                self.post = None;
                return Err(e);
            }
        };
        if head.status != 200 || head.close {
            self.post = None;
        }
        self.left = self.left.saturating_sub(1);
        Ok(head.status)
    }
}

/// A download on its own connection, its body as HTTP/1.1 frames it.
struct NativeDownload {
    tls: Tls,
    body: Body,
    chunked: Chunked,
    /// What a body of known length still holds.
    left: u64,
    /// What came and is not read yet.
    data: Vec<u8>,
    /// The body ended.
    done: bool,
}

impl Download for NativeDownload {
    fn next(&mut self) -> Result<Option<Vec<u8>>> {
        if self.done {
            return Err(Error::msg(cbb_core::en!("the forwarder ended the download")));
        }
        if self.data.is_empty() {
            let mut chunk = [0u8; 16 << 10];
            match self.tls.read(&mut chunk) {
                Ok(0) => return Err(Error::msg(cbb_core::en!("the forwarder ended the download"))),
                Ok(n) => self.data.extend_from_slice(&chunk[..n]),
                Err(e) if timed_out(&e) => return Ok(None),
                Err(e) => return Err(Error::with(cbb_core::en!("the download from the forwarder's site fails"), e)),
            }
        }
        let body = match self.body {
            Body::Chunked => {
                let mut out = Vec::new();
                self.chunked.push(&self.data, &mut out)?;
                self.done = self.chunked.done();
                out
            }
            Body::Length(_) => {
                let n = (self.data.len() as u64).min(self.left) as usize;
                self.left -= n as u64;
                self.done = self.left == 0;
                self.data[..n].to_vec()
            }
            Body::Close => std::mem::take(&mut self.data),
        };
        self.data.clear();
        Ok(Some(body))
    }
}

/// Reads an answer's head, leaving in buf what came after it.
fn read_head(stop: &AtomicBool, tls: &mut Tls, buf: &mut Vec<u8>, deadline: Option<Instant>) -> Result<cv::Head> {
    let mut chunk = [0u8; 4096];
    loop {
        if let Some(h) = cv::parse_head(buf)? {
            buf.drain(..h.len);
            return Ok(h);
        }
        match tls.read(&mut chunk) {
            Ok(0) => return Err(Error::msg(cbb_core::en!("the forwarder's site closed the connection"))),
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(e) if timed_out(&e) => {
                if stop.load(Ordering::SeqCst) || deadline.is_some_and(|d| Instant::now() > d) {
                    return Err(Error::msg(cbb_core::en!("the forwarder's site does not answer")));
                }
            }
            Err(e) => return Err(Error::with(cbb_core::en!("the connection to the forwarder's site fails"), e)),
        }
    }
}

/// Reads an upload's answer to its end.
fn read_answer(stop: &AtomicBool, tls: &mut Tls) -> Result<cv::Head> {
    let deadline = Instant::now() + TIMEOUT;
    let mut data = Vec::new();
    let head = read_head(stop, tls, &mut data, Some(deadline))?;
    let mut chunked = Chunked::default();
    let mut body = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        match head.body {
            Body::Length(n) => {
                body.append(&mut data);
                if body.len() as u64 >= n {
                    return Ok(head);
                }
            }
            Body::Chunked => {
                chunked.push(&std::mem::take(&mut data), &mut body)?;
                if chunked.done() {
                    return Ok(head);
                }
            }
            Body::Close => body.append(&mut data),
        }
        if body.len() > 64 << 10 {
            return Err(Error::msg(cbb_core::en!("the forwarder's site answers an upload at length")));
        }
        match tls.read(&mut chunk) {
            Ok(0) if head.body == Body::Close => return Ok(head),
            Ok(0) => return Err(Error::msg(cbb_core::en!("the forwarder's site closed the connection"))),
            Ok(n) => data.extend_from_slice(&chunk[..n]),
            Err(e) if timed_out(&e) => {
                if stop.load(Ordering::SeqCst) || Instant::now() > deadline {
                    return Err(Error::msg(cbb_core::en!("the forwarder's site does not answer")));
                }
            }
            Err(e) => return Err(Error::with(cbb_core::en!("the connection to the forwarder's site fails"), e)),
        }
    }
}

/// One XHTTP session: its download in a thread of its own, its uploads in
/// order.
struct Session {
    id: String,
    seq: u64,
    uploads: Box<dyn Uploads>,
    ended: Arc<AtomicBool>,
    down: Option<JoinHandle<()>>,
}

impl Session {
    fn open(ctx: &Arc<Ctx>) -> Session {
        let id = session_id();
        let ended = Arc::new(AtomicBool::new(false));
        let down = {
            let (ctx, id, ended) = (ctx.clone(), id.clone(), ended.clone());
            std::thread::spawn(move || {
                if let Err(e) = download(&ctx, &id, &ended)
                    && !ctx.stop.load(Ordering::SeqCst)
                    && !ended.load(Ordering::SeqCst)
                {
                    (ctx.log)(&cbb_core::said!("cbb: the way over VLESS: {}", e.for_log()));
                }
                ended.store(true, Ordering::SeqCst);
                // A stream ends with its one session.
                if let Out::Stream(t) = &ctx.out {
                    let _ = t.shutdown(std::net::Shutdown::Both);
                }
            })
        };
        Session { id, seq: 0, uploads: ctx.web.uploads(), ended, down: Some(down) }
    }

    /// Sends what fits of the queue in one upload; the first carries VLESS's
    /// request header before its packets.
    fn send(&mut self, ctx: &Ctx, queue: &mut VecDeque<Vec<u8>>) -> Result<()> {
        if self.ended.load(Ordering::SeqCst) {
            return Err(Error::msg(cbb_core::en!("the forwarder ended the session")));
        }
        let mut body = if self.seq == 0 { ctx.header.clone() } else { Vec::new() };
        if let Out::Stream(_) = ctx.out {
            // A stream's bytes as they are, split where an upload is full.
            while let Some(p) = queue.front_mut() {
                let room = cv::MAX_POST.saturating_sub(body.len());
                if p.len() > room {
                    body.extend(p.drain(..room));
                    break;
                }
                body.append(p);
                queue.pop_front();
            }
        }
        while let (Out::Udp { .. }, Some(p)) = (&ctx.out, queue.front()) {
            let f = cv::frame(p)?;
            if body.len() + f.len() > cv::MAX_POST {
                if f.len() + 26 > cv::MAX_POST {
                    queue.pop_front(); // never fits; a WireGuard packet is far smaller
                    continue;
                }
                break;
            }
            body.extend_from_slice(&f);
            queue.pop_front();
        }
        let req = web_request(ctx, &self.id, Some(self.seq), body);
        let status = self.uploads.send(&req, &ctx.stop)?;
        if status != 200 {
            return Err(Error::msg(cbb_core::en!("the forwarder's site answers an upload with {}", status)));
        }
        self.seq += 1;
        Ok(())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.ended.store(true, Ordering::SeqCst);
        if let Some(t) = self.down.take() {
            let _ = t.join();
        }
    }
}

/// A request of the session `id`: its upload `seq`, or its download.
fn web_request<'a>(ctx: &'a Ctx, id: &'a str, seq: Option<u64>, body: Vec<u8>) -> WebRequest<'a> {
    let target = cv::target(&ctx.link, id, seq);
    let referer = cv::referer(&ctx.link, &target, padding());
    WebRequest { link: &ctx.link, target, referer, body, seq }
}

/// The session's download: the forwarder's answers, passed to the tunnel.
fn download(ctx: &Ctx, id: &str, ended: &AtomicBool) -> Result<()> {
    let mut d = ctx.web.download(&web_request(ctx, id, None, Vec::new()), &ctx.stop)?;
    let mut down = if let Out::Stream(_) = ctx.out { Down::stream() } else { Down::default() };
    loop {
        if ctx.stop.load(Ordering::SeqCst) || ended.load(Ordering::SeqCst) {
            return Ok(());
        }
        let Some(body) = d.next()? else { continue };
        let packets = down.push(&body)?;
        match &ctx.out {
            Out::Udp { udp, peer } => {
                let peer = *peer.lock().unwrap();
                if let Some(p) = peer {
                    for pkt in packets {
                        let _ = udp.send_to(&pkt, p);
                    }
                }
            }
            Out::Stream(t) => {
                let mut w = t;
                for pkt in packets {
                    w.write_all(&pkt).context(cbb_core::en!("the stream over VLESS cannot pass its bytes on"))?;
                }
            }
        }
    }
}

/// The uploads: the tunnel's packets, gathered, in the current session.
fn upload(ctx: &Arc<Ctx>) {
    let mut queue: VecDeque<Vec<u8>> = VecDeque::new();
    let mut session: Option<Session> = None;
    let mut buf = vec![0u8; 64 << 10];
    let mut retry_at = Instant::now();
    let mut backoff = Duration::from_secs(1);
    let mut said = false;
    while !ctx.stop.load(Ordering::SeqCst) {
        if !receive(ctx, &mut buf, &mut queue, None) {
            continue;
        }
        // Gather what else comes for a moment, as Xray's client does
        // between its uploads.
        let until = Instant::now() + Duration::from_millis(u64::from(between(10, 50)));
        while Instant::now() < until && queue.len() < MAX_QUEUE {
            receive(ctx, &mut buf, &mut queue, Some(until));
        }
        while !queue.is_empty() && !ctx.stop.load(Ordering::SeqCst) {
            if session.as_ref().is_some_and(|s| s.ended.load(Ordering::SeqCst)) {
                session = None;
            }
            if session.is_none() {
                if Instant::now() < retry_at {
                    break;
                }
                session = Some(Session::open(ctx));
            }
            match session.as_mut().expect("opened").send(ctx, &mut queue) {
                Ok(()) => {
                    backoff = Duration::from_secs(1);
                    said = false;
                }
                Err(e) => {
                    if !said {
                        (ctx.log)(&cbb_core::said!("cbb: the way over VLESS: {}", e.for_log()));
                        said = true;
                    }
                    session = None;
                    retry_at = Instant::now() + backoff;
                    backoff = (backoff * 2).min(MAX_BACKOFF);
                    break;
                }
            }
        }
    }
}

/// Takes a packet of the tunnel into the queue, waiting at most until the
/// deadline (or POLL); reports whether one came.
fn receive(ctx: &Ctx, buf: &mut [u8], queue: &mut VecDeque<Vec<u8>>, until: Option<Instant>) -> bool {
    let Out::Udp { udp, peer } = &ctx.out else { return false };
    if let Some(u) = until {
        let wait = u.saturating_duration_since(Instant::now()).max(Duration::from_millis(1));
        let _ = udp.set_read_timeout(Some(wait.min(POLL)));
    } else {
        let _ = udp.set_read_timeout(Some(POLL));
    }
    match udp.recv_from(buf) {
        // Only the tunnel on this computer sends here: the first sender a
        // socket of this user, and then only it.
        Ok((n, from))
            if from.ip().is_loopback()
                && match *peer.lock().unwrap() {
                    Some(p) => p == from,
                    None => crate::tunnel::own_udp(&crate::tunnel::udp_table(), from),
                } =>
        {
            *peer.lock().unwrap() = Some(from);
            queue.push_back(buf[..n].to_vec());
            if queue.len() > MAX_QUEUE {
                queue.pop_front();
            }
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_ids_are_uuids() {
        let id = session_id();
        assert_eq!(id.len(), 36);
        assert_eq!(&id[14..15], "4");
        assert!(matches!(&id[19..20], "8" | "9" | "a" | "b"));
        assert_ne!(id, session_id());
        for _ in 0..1000 {
            let p = padding();
            assert!((100..=1000).contains(&p));
        }
    }
}

#[cfg(test)]
#[path = "nettest/vless.rs"]
mod net_tests;
