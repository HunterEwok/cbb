// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The collector's requests, made with curl: its configuration, the
//! tokens' headers included, goes on curl's input and a body in a file
//! of the process's own, so that no secret shows in the list of processes.

use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::error::{Context, Error, Result};

/// A request.
#[derive(Debug, Default, Clone)]
pub struct Req {
    pub method: String,
    pub url: String,
    pub headers: Vec<String>,
    pub body: Option<Vec<u8>>,
    /// The most bytes of the answer taken.
    pub max_bytes: u64,
    pub timeout: Duration,
}

impl Req {
    pub fn get(url: &str) -> Req {
        Req {
            method: "GET".into(),
            url: url.into(),
            max_bytes: 32 << 20,
            timeout: Duration::from_secs(60),
            ..Default::default()
        }
    }

    pub fn post(url: &str, body: Vec<u8>) -> Req {
        Req { method: "POST".into(), body: Some(body), ..Req::get(url) }
    }

    pub fn header(mut self, h: &str) -> Req {
        self.headers.push(h.to_string());
        self
    }
}

/// An answer: its status and body.
#[derive(Debug, Default, PartialEq)]
pub struct Answer {
    pub status: u16,
    pub body: Vec<u8>,
}

impl Answer {
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// Whether url may be asked: https, or http to this host only (cbb-bug's
/// feed on its loopback port).
fn allowed(url: &str) -> bool {
    if url.starts_with("https://") {
        return true;
    }
    let Some(rest) = url.strip_prefix("http://") else { return false };
    let host = rest.split(['/', '?']).next().unwrap_or_default();
    let host = host.rsplit_once(':').map_or(host, |(h, _)| h);
    matches!(host, "127.0.0.1" | "[::1]" | "localhost")
}

/// A value of curl's configuration, quoted.
fn quoted(v: &str) -> Result<String> {
    if v.contains(['\n', '\r']) {
        return Err(Error::msg("a request's header or address holds a line break"));
    }
    Ok(format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\"")))
}

/// Makes the request with curl and gives its answer, whatever its status.
pub fn send(q: &Req) -> Result<Answer> {
    if !allowed(&q.url) {
        return Err(Error::msg(format!("{} is neither https nor this host", q.url)));
    }
    let mut cfg = String::new();
    cfg += &format!("url = {}\n", quoted(&q.url)?);
    cfg += &format!("request = {}\n", quoted(&q.method)?);
    cfg += "silent\nshow-error\nproto = \"=https,http\"\nuser-agent = \"cbb-digest\"\n";
    cfg += &format!("max-time = {}\nmax-filesize = {}\n", q.timeout.as_secs().max(1), q.max_bytes);
    cfg += "write-out = \"\\n%{http_code}\"\n";
    for h in &q.headers {
        cfg += &format!("header = {}\n", quoted(h)?);
    }
    // The body in a file only this process's user reads, gone after.
    let file = match &q.body {
        Some(b) => {
            let path = std::env::temp_dir().join(format!("cbb-digest-{}-{}", std::process::id(), unique()));
            write_private(&path, b)?;
            cfg += &format!("data-binary = {}\n", quoted(&format!("@{}", path.display()))?);
            Some(path)
        }
        None => None,
    };
    let out = run_curl(&cfg, q.timeout + Duration::from_secs(10));
    if let Some(f) = file {
        let _ = std::fs::remove_file(f);
    }
    let out = out?;
    // The status is the last line curl writes.
    let at = out.iter().rposition(|&b| b == b'\n').unwrap_or(0);
    let status = String::from_utf8_lossy(&out[at..]).trim().parse::<u16>().unwrap_or(0);
    let body = out[..at].to_vec();
    if status == 0 {
        return Err(Error::msg(format!("{} did not answer", q.url)));
    }
    Ok(Answer { status, body })
}

fn unique() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    N.fetch_add(1, Ordering::Relaxed)
}

fn write_private(path: &std::path::Path, b: &[u8]) -> Result<()> {
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(path).context(format!("cannot make {}", path.display()))?;
    f.write_all(b).context(format!("cannot write {}", path.display()))
}

fn run_curl(cfg: &str, time: Duration) -> Result<Vec<u8>> {
    let mut child = Command::new("curl")
        .args(["-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("the collector needs curl")?;
    child
        .stdin
        .take()
        .ok_or_else(|| Error::msg("curl took no input"))?
        .write_all(cfg.as_bytes())
        .context("cannot hand curl its request")?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    let out = rx.recv_timeout(time).map_err(|_| Error::msg("curl took too long"))?.context("curl did not finish")?;
    if out.stdout.is_empty() {
        let why = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(Error::msg(format!("curl: {why}")));
    }
    Ok(out.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_https_or_this_host_is_asked() {
        assert!(allowed("https://api.github.com/x"));
        assert!(allowed("http://127.0.0.1:8792/reports?since=0"));
        assert!(allowed("http://[::1]:8792/"));
        assert!(!allowed("http://example.com/"));
        assert!(!allowed("http://127.0.0.1.example.com/"));
        assert!(!allowed("file:///etc/passwd"));
    }

    #[test]
    fn a_value_is_quoted_and_a_line_break_refused() {
        assert_eq!(quoted("a\"b\\c").unwrap(), "\"a\\\"b\\\\c\"");
        assert!(quoted("a\nheader = x").is_err());
    }
}
