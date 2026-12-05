// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The host's web under the way over VLESS (D-146): an Apple Watch's app
//! may not open connections to the internet (Apple's TN3135), only
//! URLSession's requests, so the member's XHTTP goes through the app's
//! callbacks here instead of TLS on a TCP connection. The requests are the
//! same: the uploads' POSTs, one after another, and the download's GET,
//! whose body the app hands on as it comes.

use std::ffi::CString;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use cbb_core::vless::Link;
use cbb_member::error::{Error, Result};
use cbb_member::vless::{Download, Uploads, Web, WebRequest};

/// The app's web, as C callbacks; `ctx` is passed back to each.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWeb {
    pub ctx: *mut core::ffi::c_void,
    /// Sends a POST to url with the Referer and the len bytes at body;
    /// returns the answer's HTTP status, or a negative value when it failed
    /// or took more than 10 seconds.
    pub upload: Option<
        unsafe extern "C" fn(
            ctx: *mut core::ffi::c_void,
            url: *const core::ffi::c_char,
            referer: *const core::ffi::c_char,
            body: *const u8,
            len: usize,
        ) -> i32,
    >,
    /// Starts a GET of url with the Referer; returns a handle above 0 for
    /// the download, writing the answer's HTTP status to status, or 0 or
    /// less when it failed.
    pub open: Option<
        unsafe extern "C" fn(
            ctx: *mut core::ffi::c_void,
            url: *const core::ffi::c_char,
            referer: *const core::ffi::c_char,
            status: *mut i32,
        ) -> i64,
    >,
    /// Writes to buf at most cap bytes of the download's body that came,
    /// waiting at most wait_ms for some; returns how many, 0 when none came,
    /// a negative value once the body ended or the download failed.
    pub read: Option<
        unsafe extern "C" fn(ctx: *mut core::ffi::c_void, handle: i64, buf: *mut u8, cap: usize, wait_ms: u32) -> i64,
    >,
    /// Ends the download and forgets the handle.
    pub close: Option<unsafe extern "C" fn(ctx: *mut core::ffi::c_void, handle: i64)>,
}

// SAFETY: the app's callbacks may be called from any thread, as the
// header's contract says, and ctx is only passed back to them.
unsafe impl Send for CWeb {}
// SAFETY: as above.
unsafe impl Sync for CWeb {}

/// How long one read waits for the download's body.
const WAIT_MS: u32 = 250;

/// The URL of a request: the site by its name, on the offer's port.
fn url(req: &WebRequest<'_>) -> Result<CString> {
    let port = port(req.link);
    let url = match port {
        443 => format!("https://{}{}", req.link.server_name, req.target),
        p => format!("https://{}:{p}{}", req.link.server_name, req.target),
    };
    CString::new(url).map_err(|_| Error::msg("the forwarder's site is not a URL"))
}

/// The port of the offer's address, 443 when it names none.
fn port(link: &Link) -> u16 {
    link.endpoint.rsplit_once(':').and_then(|(_, p)| p.parse().ok()).unwrap_or(443)
}

fn c(s: &str) -> Result<CString> {
    CString::new(s).map_err(|_| Error::msg("the request holds a NUL"))
}

impl CWeb {
    fn complete(&self) -> bool {
        self.upload.is_some() && self.open.is_some() && self.read.is_some() && self.close.is_some()
    }
}

/// The app's web for the member.
pub(crate) struct HostWeb(pub(crate) CWeb);

impl Web for HostWeb {
    fn uploads(&self) -> Box<dyn Uploads> {
        Box::new(HostUploads(self.0))
    }

    fn download(&self, req: &WebRequest<'_>, _stop: &AtomicBool) -> Result<Box<dyn Download>> {
        let (url, referer) = (url(req)?, c(&req.referer)?);
        let open = self.0.open.ok_or_else(|| Error::msg("the app gives no web"))?;
        let mut status = 0i32;
        // SAFETY: the strings live through the call, status is writable.
        let handle = unsafe { open(self.0.ctx, url.as_ptr(), referer.as_ptr(), &mut status) };
        if handle <= 0 {
            return Err(Error::msg("cannot ask the forwarder's site for the download"));
        }
        let d = HostDownload { web: self.0, handle };
        if status != 200 {
            return Err(Error::msg(format!("the forwarder's site answers the download with {status}")));
        }
        Ok(Box::new(d))
    }
}

struct HostUploads(CWeb);

impl Uploads for HostUploads {
    fn send(&mut self, req: &WebRequest<'_>, _stop: &AtomicBool) -> Result<u16> {
        let (url, referer) = (url(req)?, c(&req.referer)?);
        let upload = self.0.upload.ok_or_else(|| Error::msg("the app gives no web"))?;
        // SAFETY: the strings and the body live through the call.
        let status = unsafe { upload(self.0.ctx, url.as_ptr(), referer.as_ptr(), req.body.as_ptr(), req.body.len()) };
        u16::try_from(status).map_err(|_| Error::msg("cannot upload to the forwarder's site"))
    }
}

struct HostDownload {
    web: CWeb,
    handle: i64,
}

impl Download for HostDownload {
    fn next(&mut self) -> Result<Option<Vec<u8>>> {
        let read = self.web.read.ok_or_else(|| Error::msg("the app gives no web"))?;
        let mut buf = vec![0u8; 16 << 10];
        // SAFETY: buf has cap writable bytes.
        let n = unsafe { read(self.web.ctx, self.handle, buf.as_mut_ptr(), buf.len(), WAIT_MS) };
        match usize::try_from(n) {
            Ok(0) => Ok(None),
            Ok(n) => {
                buf.truncate(n.min(buf.len()));
                Ok(Some(buf))
            }
            Err(_) => Err(Error::msg("the forwarder ended the download")),
        }
    }
}

impl Drop for HostDownload {
    fn drop(&mut self) {
        if let Some(close) = self.web.close {
            // SAFETY: the handle came from open and is closed once.
            unsafe { close(self.web.ctx, self.handle) };
        }
    }
}

/// Puts the app's web under the member's ways over VLESS from now on, or
/// cbb's own again (None); false when a callback is missing.
pub(crate) fn set(web: Option<&CWeb>) -> bool {
    match web {
        Some(w) if w.complete() => {
            cbb_member::vless::set_web(Some(Arc::new(HostWeb(*w))));
            true
        }
        Some(_) => false,
        None => {
            cbb_member::vless::set_web(None);
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(endpoint: &str) -> Link {
        Link { endpoint: endpoint.into(), server_name: "site.example".into(), path: "/p".into(), id: [0; 16] }
    }

    #[test]
    fn urls_name_the_site_on_the_offers_port() {
        let l = link("192.0.2.1:443");
        let req =
            WebRequest { link: &l, target: "/p/s/0".into(), referer: String::new(), body: Vec::new(), seq: Some(0) };
        assert_eq!(url(&req).unwrap().to_str().unwrap(), "https://site.example/p/s/0");
        let l = link("[2001:db8::1]:8443");
        let req = WebRequest { link: &l, target: "/p/s".into(), referer: String::new(), body: Vec::new(), seq: None };
        assert_eq!(url(&req).unwrap().to_str().unwrap(), "https://site.example:8443/p/s");
    }

    #[test]
    fn a_web_without_every_callback_is_refused() {
        let w = CWeb { ctx: core::ptr::null_mut(), upload: None, open: None, read: None, close: None };
        assert!(!set(Some(&w)));
        assert!(set(None));
    }
}
