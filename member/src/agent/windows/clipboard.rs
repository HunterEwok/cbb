// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The clipboard of a Windows session. Its change counter is the clipboard's
//! sequence number. A password manager marks a secret with the formats that
//! Windows documents for clipboard monitors and the clipboard history, and a
//! secret is written with them. Windows programs end lines with CR LF: a text
//! is read with LF and written with CR LF, so that the group carries one
//! form; it ends at its first NUL, as the format does.
//!
//! What is read: a copy of files before anything else; a text, with its
//! formatted text beside it unless it is a secret; else an image: the "GIF"
//! that browsers put there for an animation, the "PNG" of browsers and Office,
//! or the bitmap as a PNG. An image is written as a PNG and as a bitmap with
//! opacity, from which Windows makes its older forms, a GIF also as itself;
//! files with the drop effect that tells Explorer to copy them, never to move
//! them.

use std::os::windows::ffi::OsStrExt;
use std::ptr::{null, null_mut};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use windows_sys::Win32::Foundation::{GlobalFree, HANDLE, HWND};
use windows_sys::Win32::Globalization::{CP_ACP, MultiByteToWideChar};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber, IsClipboardFormatAvailable,
    OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows_sys::Win32::System::Ole::{CF_DIB, CF_DIBV5, CF_HDROP, CF_UNICODETEXT, DROPEFFECT_COPY};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE, MSG, PostThreadMessageW, WM_APP,
    WM_QUIT,
};
use windows_sys::w;

use super::{cf_html, dib, drop, text};
use crate::agent::connector::{Item, MAX_HTML, MAX_IMAGE, Target};
use crate::agent::images;
use crate::agent::media::{GIF, Image, PNG};
use crate::agent::watch::{Held, Pasteboard, Watch};
use crate::error::{Context, Error, Result};

/// The most bytes of a list of copied files that is read.
const MAX_LIST: usize = 4 << 20;

/// How often the clipboard is asked for while another program has it open,
/// and the wait between.
const OPEN_TRIES: u32 = 20;
const OPEN_WAIT: Duration = Duration::from_millis(25);

/// The error of the last call, which did what.
fn failed(what: &str) -> Error {
    Error::with(what.to_string(), std::io::Error::last_os_error())
}

/// The formats that Windows knows by a name.
#[derive(Clone, Copy)]
struct Formats {
    png: u32,
    gif: u32,
    html: u32,
    drop_effect: u32,
    /// A clipboard monitor skips an item with it.
    exclude: u32,
    /// The older mark, which KeePass and other password managers set too.
    viewer_ignore: u32,
    /// The clipboard history and the cloud clipboard skip an item where
    /// these are the number 0.
    history: u32,
    cloud: u32,
}

impl Formats {
    fn new() -> Result<Formats> {
        let named = |name: *const u16| {
            // SAFETY: each name is a literal that ends with a NUL.
            let format = unsafe { RegisterClipboardFormatW(name) };
            if format == 0 { Err(failed("a clipboard format could not be registered")) } else { Ok(format) }
        };
        Ok(Formats {
            png: named(w!("PNG"))?,
            gif: named(w!("GIF"))?,
            html: named(w!("HTML Format"))?,
            drop_effect: named(w!("Preferred DropEffect"))?,
            exclude: named(w!("ExcludeClipboardContentFromMonitorProcessing"))?,
            viewer_ignore: named(w!("Clipboard Viewer Ignore"))?,
            history: named(w!("CanIncludeInClipboardHistory"))?,
            cloud: named(w!("CanUploadToCloudClipboard"))?,
        })
    }
}

type Call = Box<dyn FnOnce(Window) + Send>;

/// The window that owns what this program writes, which only the thread that
/// made it uses.
#[derive(Clone, Copy)]
struct Window(HWND);

/// The clipboard. Its calls run on one thread, which has a hidden window: the
/// clipboard needs one as the owner of what this program writes, and tells it
/// when another program takes over.
pub struct Clipboard {
    calls: Mutex<mpsc::Sender<Call>>,
    thread: u32,
    formats: Formats,
    /// One paste at a time (paste.rs).
    pub pasting: Mutex<()>,
}

impl Clipboard {
    pub fn open() -> Result<Clipboard> {
        let formats = Formats::new()?;
        let (calls, todo) = mpsc::channel();
        let (ready, made) = mpsc::channel();
        std::thread::spawn(move || clipboard_thread(&ready, &todo));
        let thread = made.recv().context("the clipboard's thread ended")??;
        Ok(Clipboard { calls: Mutex::new(calls), thread, formats, pasting: Mutex::new(()) })
    }

    /// Runs f on the clipboard's thread while the clipboard is open.
    fn with<T: Send + 'static>(&self, f: impl FnOnce(Open) -> Result<T> + Send + 'static) -> Result<T> {
        let (tx, done) = mpsc::channel();
        let formats = self.formats;
        let call: Call = Box::new(move |window| {
            let _ = tx.send(Open::new(window, formats).and_then(f));
        });
        let gone = || Error::msg("the clipboard's thread ended");
        self.calls.lock().unwrap_or_else(|e| e.into_inner()).send(call).map_err(|_| gone())?;
        // SAFETY: the message has no pointers; the thread has a queue since
        // it made its window.
        if unsafe { PostThreadMessageW(self.thread, WM_APP, 0, 0) } == 0 {
            return Err(failed("the clipboard's thread takes no calls"));
        }
        done.recv().map_err(|_| gone())?
    }
}

/// Makes the window, says so, and runs the calls until the thread is told to
/// quit.
fn clipboard_thread(ready: &mpsc::Sender<Result<u32>>, todo: &mpsc::Receiver<Call>) {
    // SAFETY: the class is a literal; a message-only window has no parent to
    // outlive, and is destroyed here.
    let window = unsafe {
        CreateWindowExW(0, w!("STATIC"), null(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), null_mut(), null())
    };
    if window.is_null() {
        let _ = ready.send(Err(failed("the clipboard's window could not be made")));
        return;
    }
    // SAFETY: it has no preconditions.
    let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));
    let mut m = MSG::default();
    // SAFETY: m is valid for the call to write; 0 is WM_QUIT, -1 an error.
    while unsafe { GetMessageW(&mut m, null_mut(), 0, 0) } > 0 {
        if m.hwnd.is_null() && m.message == WM_APP {
            while let Ok(call) = todo.try_recv() {
                call(Window(window));
            }
        } else {
            // SAFETY: m is a message that GetMessageW gave.
            unsafe { DispatchMessageW(&m) };
        }
    }
    // SAFETY: the window is this thread's own.
    unsafe { DestroyWindow(window) };
}

/// The clipboard while this program has it open.
struct Open {
    formats: Formats,
}

impl Drop for Open {
    fn drop(&mut self) {
        // SAFETY: this thread opened the clipboard.
        unsafe { CloseClipboard() };
    }
}

impl Open {
    /// Opens the clipboard, waiting a little while another program has it
    /// open.
    fn new(window: Window, formats: Formats) -> Result<Open> {
        let mut tries = 1;
        loop {
            // SAFETY: the window is this thread's own.
            if unsafe { OpenClipboard(window.0) } != 0 {
                return Ok(Open { formats });
            }
            if tries == OPEN_TRIES {
                return Err(failed("another program keeps the clipboard open"));
            }
            tries += 1;
            std::thread::sleep(OPEN_WAIT);
        }
    }

    fn has(&self, format: u32) -> bool {
        // SAFETY: no pointers are passed.
        unsafe { IsClipboardFormatAvailable(format) != 0 }
    }

    /// The bytes of a format, at most most of them.
    fn bytes(&self, format: u32, most: usize) -> Result<Vec<u8>> {
        let what = "the clipboard cannot be read";
        // SAFETY: the clipboard is open, and keeps the block while it is; the
        // block is locked while its bytes are copied, as many as it has.
        unsafe {
            let h = GetClipboardData(format);
            if h.is_null() {
                return Err(failed(what));
            }
            let n = GlobalSize(h);
            if n > most {
                return Err(Error::msg(cbb_core::en!("the copy is larger than {} bytes", most)));
            }
            let p = GlobalLock(h).cast::<u8>();
            if p.is_null() {
                return Err(failed(what));
            }
            let data = std::slice::from_raw_parts(p, n).to_vec();
            GlobalUnlock(h);
            Ok(data)
        }
    }

    /// Whether the clipboard holds the format as the number 0.
    fn zero(&self, format: u32) -> bool {
        self.has(format) && self.bytes(format, 64).is_ok_and(|b| b.starts_with(&[0; 4]))
    }

    fn secret(&self) -> bool {
        let f = &self.formats;
        self.has(f.exclude) || self.has(f.viewer_ignore) || self.zero(f.history) || self.zero(f.cloud)
    }

    fn item(&self) -> Result<Option<Item>> {
        let secret = self.secret();
        if self.has(CF_HDROP.into()) {
            let files = drop::parse(&self.bytes(CF_HDROP.into(), MAX_LIST)?, ansi)?;
            let files: Vec<_> = files.into_iter().map(Into::into).collect();
            return Ok((!files.is_empty()).then(|| Item { files, secret, ..Default::default() }));
        }
        if self.has(CF_UNICODETEXT.into()) {
            let text = text::parse(&self.bytes(CF_UNICODETEXT.into(), usize::MAX)?);
            // One that is too large or cannot be read is left out, and its
            // text goes alone.
            let html = if secret || text.is_empty() || !self.has(self.formats.html) {
                None
            } else {
                self.bytes(self.formats.html, MAX_HTML).ok()
            };
            let html = html.and_then(|b| cf_html::parse(&b).map(<[u8]>::to_vec)).unwrap_or_default();
            return Ok(Some(Item { text, secret, html, ..Default::default() }));
        }
        let image = |kind: &str, data: Vec<u8>| Image { kind: kind.into(), data: Arc::new(data) };
        let image = if self.has(self.formats.gif) {
            image(GIF, self.bytes(self.formats.gif, MAX_IMAGE)?)
        } else if self.has(self.formats.png) {
            image(PNG, self.bytes(self.formats.png, MAX_IMAGE)?)
        } else if let Some(f) = [CF_DIBV5, CF_DIB].into_iter().map(u32::from).find(|f| self.has(*f)) {
            image(PNG, dib::to_png(&self.bytes(f, MAX_IMAGE)?)?)
        } else {
            return Ok(None);
        };
        Ok(Some(Item { image: Some(image), secret, ..Default::default() }))
    }

    /// Empties the clipboard; what is put into it from then on is this
    /// program's.
    fn empty(&self) -> Result<()> {
        // SAFETY: the clipboard is open.
        if unsafe { EmptyClipboard() } == 0 {
            return Err(failed("the clipboard cannot be emptied"));
        }
        Ok(())
    }

    /// Puts data into the emptied clipboard in a format.
    fn put(&self, format: u32, data: &[u8]) -> Result<()> {
        let what = "the clipboard cannot be written";
        // SAFETY: the block is as long as data, locked while it is written,
        // and the clipboard's from SetClipboardData on, unless that fails.
        unsafe {
            let h = GlobalAlloc(GMEM_MOVEABLE, data.len());
            if h.is_null() {
                return Err(failed(what));
            }
            let p = GlobalLock(h).cast::<u8>();
            if p.is_null() {
                let e = failed(what);
                GlobalFree(h);
                return Err(e);
            }
            std::ptr::copy_nonoverlapping(data.as_ptr(), p, data.len());
            GlobalUnlock(h);
            if SetClipboardData(format, h as HANDLE).is_null() {
                let e = failed(what);
                GlobalFree(h);
                return Err(e);
            }
        }
        Ok(())
    }

    /// Puts the forms of an item into the clipboard in place of what it
    /// holds, with the marks of a secret if it is one: all of it, or nothing.
    fn write(&self, forms: &[(u32, Vec<u8>)], secret: bool) -> Result<()> {
        self.empty()?;
        let f = &self.formats;
        let marks = [(f.exclude, 1), (f.viewer_ignore, 1), (f.history, 4), (f.cloud, 4)];
        let marked = marks.iter().filter(|_| secret).try_for_each(|(format, n)| self.put(*format, &[0; 4][..*n]));
        let written = marked.and_then(|()| forms.iter().try_for_each(|(format, data)| self.put(*format, data)));
        if written.is_err() {
            let _ = self.empty();
        }
        written
    }
}

/// A text in the system's code page.
fn ansi(text: &[u8]) -> String {
    let n = i32::try_from(text.len()).unwrap_or(0);
    // SAFETY: text has n bytes; the second call writes as many units as the
    // first said, for which there is room.
    unsafe {
        let units = MultiByteToWideChar(CP_ACP, 0, text.as_ptr(), n, null_mut(), 0);
        let mut wide = vec![0u16; units.max(0) as usize];
        MultiByteToWideChar(CP_ACP, 0, text.as_ptr(), n, wide.as_mut_ptr(), units);
        String::from_utf16_lossy(&wide)
    }
}

/// The forms in which the clipboard takes an item, the best first.
fn forms(it: &Item, f: &Formats) -> Result<Vec<(u32, Vec<u8>)>> {
    let mut forms = Vec::new();
    if let Some(img) = &it.image {
        let p = images::decode(&img.kind, &img.data)?;
        let bitmap = dib::make(&p);
        let (width, height) = (p.width, p.height);
        std::mem::drop(p); // its memory goes to the PNG
        if img.kind == PNG {
            forms.push((f.png, img.data.to_vec()));
        } else {
            if img.kind == GIF {
                forms.push((f.gif, img.data.to_vec()));
            }
            forms.push((f.png, dib::made_to_png(&bitmap, width, height)?));
        }
        forms.push((CF_DIBV5.into(), bitmap));
    } else if !it.files.is_empty() {
        let paths: Vec<Vec<u16>> = it.files.iter().map(|p| p.as_os_str().encode_wide().collect()).collect();
        if paths.iter().any(|p| p.contains(&0)) {
            return Err(Error::msg("a path with a NUL"));
        }
        forms.push((CF_HDROP.into(), drop::make(paths.iter().map(Vec::as_slice))));
        forms.push((f.drop_effect, DROPEFFECT_COPY.to_le_bytes().to_vec()));
        return Ok(forms);
    }
    if it.image.is_none() || !it.text.is_empty() {
        forms.push((CF_UNICODETEXT.into(), text::make(&it.text)));
    }
    if let Some(html) = std::str::from_utf8(&it.html).ok().filter(|h| !h.is_empty()) {
        let mut block = cf_html::make(html);
        block.push(0);
        forms.push((f.html, block));
    }
    Ok(forms)
}

fn sequence_number() -> i64 {
    // SAFETY: it has no preconditions.
    i64::from(unsafe { GetClipboardSequenceNumber() })
}

impl Pasteboard for Clipboard {
    fn count(&self) -> i64 {
        sequence_number()
    }

    fn read(&self) -> Result<Held> {
        self.with(|c| Ok(Held { count: sequence_number(), item: c.item() }))
    }

    fn write(&self, it: &Item) -> Result<i64> {
        let forms = forms(it, &self.formats)?;
        let secret = it.secret;
        self.with(move |c| c.write(&forms, secret))?;
        // Closing the clipboard counts too, as Windows adds the forms that it
        // makes of a text, so the counter is read after it.
        Ok(sequence_number())
    }

    fn clear(&self) -> Result<i64> {
        self.with(|c| c.empty())?;
        Ok(sequence_number())
    }

    fn target(watch: &Watch<Clipboard>) -> Option<&dyn Target> {
        Some(watch)
    }

    fn close(&self) {
        // SAFETY: the message has no pointers.
        unsafe { PostThreadMessageW(self.thread, WM_QUIT, 0, 0) };
    }
}
