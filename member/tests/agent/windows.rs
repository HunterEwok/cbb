// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The other programs of a Windows session: the clipboard as one of them
//! has it, through the Win32 API.

use std::os::windows::ffi::{OsStrExt as _, OsStringExt as _};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use serde_json::json;
use windows_sys::Win32::Foundation::{GlobalFree, HWND};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    RegisterClipboardFormatW, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE};

use crate::computer::Session;
use crate::service::LIMIT;

/// The formats with which a program copies a text and files.
pub const TEXT: &str = "CF_UNICODETEXT";
pub const FILES: &str = "CF_HDROP";
pub const HTML: &str = "HTML Format";
pub const PNG: &str = "PNG";
/// The mark of a copy that clipboard monitors leave alone.
pub const EXCLUDED: &str = "ExcludeClipboardContentFromMonitorProcessing";

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// The number of a format: a standard one's own, else what the session gives
/// its name.
fn number(format: &str) -> u32 {
    match format {
        "CF_DIB" => 8,
        "CF_UNICODETEXT" => 13,
        "CF_HDROP" => 15,
        "CF_DIBV5" => 17,
        // SAFETY: the name ends with a NUL and outlives the call.
        name => unsafe { RegisterClipboardFormatW(wide(name).as_ptr()) },
    }
}

/// The open clipboard, until it is dropped.
struct Open(HWND);

impl Open {
    /// Opens the clipboard once no other program has it.
    fn new() -> Open {
        let class = wide("STATIC");
        // SAFETY: the class is one of Windows' own and its name ends with a
        // NUL; the window is this thread's, which destroys it.
        let window = unsafe {
            CreateWindowExW(0, class.as_ptr(), null(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), null_mut(), null())
        };
        assert!(!window.is_null(), "{}", std::io::Error::last_os_error());
        let end = Instant::now() + LIMIT;
        // SAFETY: the window is this thread's.
        while unsafe { OpenClipboard(window) } == 0 {
            assert!(Instant::now() < end, "another program keeps the clipboard: {}", std::io::Error::last_os_error());
            std::thread::sleep(Duration::from_millis(5));
        }
        Open(window)
    }

    fn set(&self, format: &str, data: &[u8]) {
        // SAFETY: the block is as long as what goes into it, and is the
        // clipboard's once it takes it.
        unsafe {
            let block = GlobalAlloc(GMEM_MOVEABLE, data.len().max(1));
            assert!(!block.is_null());
            let at = GlobalLock(block).cast::<u8>();
            std::ptr::copy_nonoverlapping(data.as_ptr(), at, data.len());
            GlobalUnlock(block);
            if SetClipboardData(number(format), block).is_null() {
                let e = std::io::Error::last_os_error();
                GlobalFree(block);
                panic!("{format}: {e}");
            }
        }
    }

    fn get(&self, format: &str) -> Option<Vec<u8>> {
        // SAFETY: the block is the clipboard's, which stays open meanwhile.
        unsafe {
            let block = GetClipboardData(number(format));
            if block.is_null() {
                return None;
            }
            let at = GlobalLock(block).cast::<u8>();
            assert!(!at.is_null(), "{format}: {}", std::io::Error::last_os_error());
            let data = std::slice::from_raw_parts(at, GlobalSize(block)).to_vec();
            GlobalUnlock(block);
            Some(data)
        }
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        // SAFETY: this thread opened the clipboard and made the window.
        unsafe {
            CloseClipboard();
            DestroyWindow(self.0);
        }
    }
}

/// The clipboard as another program has it.
pub struct Clipboard(());

impl Clipboard {
    pub fn new(_name: &str, _dir: &Path) -> Clipboard {
        let c = Clipboard(());
        c.put(&[]);
        c
    }

    /// Copies, as a program does that offers these formats.
    pub fn put(&self, formats: &[(String, Vec<u8>)]) {
        let open = Open::new();
        // SAFETY: the clipboard is open.
        assert_ne!(unsafe { EmptyClipboard() }, 0);
        for (format, data) in formats {
            open.set(format, data);
        }
    }

    /// Copies a text.
    pub fn put_text(&self, text: &str) {
        self.put(&[(TEXT.into(), wide(text).iter().flat_map(|u| u.to_le_bytes()).collect())]);
    }

    pub fn get(&self, format: &str) -> Option<Vec<u8>> {
        // Windows would make some formats of others on the way.
        // SAFETY: no pointers are passed.
        if unsafe { IsClipboardFormatAvailable(number(format)) } == 0 {
            return None;
        }
        Open::new().get(format)
    }

    pub fn text(&self) -> Option<String> {
        let data = self.get(TEXT)?;
        let units: Vec<u16> = data.as_chunks().0.iter().map(|b| u16::from_le_bytes(*b)).collect();
        let end = units.iter().position(|u| *u == 0).expect("a text without its NUL");
        Some(String::from_utf16(&units[..end]).unwrap())
    }

    /// The paths of the files that were copied.
    pub fn files(&self) -> Vec<PathBuf> {
        let Some(data) = self.get(FILES) else { return Vec::new() };
        let at = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
        let units: Vec<u16> = data[at..].as_chunks().0.iter().map(|b| u16::from_le_bytes(*b)).collect();
        units
            .split(|u| *u == 0)
            .take_while(|p| !p.is_empty())
            .map(|p| std::ffi::OsString::from_wide(p).into())
            .collect()
    }

    /// Whether the copy is marked; for a window that is asked to paste, which
    /// may look without opening the clipboard.
    pub fn marked() -> bool {
        // SAFETY: no pointers are passed.
        unsafe { IsClipboardFormatAvailable(number(EXCLUDED)) != 0 }
    }

    /// The copy of a file, as Explorer makes it: where the paths start, a
    /// point, and that they are UTF-16.
    pub fn of_file(path: &Path) -> (String, Vec<u8>) {
        let mut data: Vec<u8> = [20u32, 0, 0, 0, 1].iter().flat_map(|n| n.to_le_bytes()).collect();
        data.extend(path.as_os_str().encode_wide().chain([0, 0]).flat_map(|u| u.to_le_bytes()));
        (FILES.into(), data)
    }
}

/// One session has one agent: the second ends at once and without an error;
/// the next one links after the first has gone.
#[test]
fn a_session_has_one_agent() {
    let Some(s) = Session::new() else { return };
    let (a, _w) = s.link();
    let mut second = s.agent();
    assert!(second.end().success(), "{}", second.log());
    second.says("cbb: another agent links this session's clipboard already\n");
    assert!(s.service.next_within("watch", Duration::ZERO).is_none());
    drop(a);
    let _third = s.agent();
    s.service.watch(0);
}

/// Of the quick actions only what leaves the computer as it is can be tried
/// here: to stop a shutdown that nobody asked for, and one that there is not.
#[test]
fn refuses_what_it_cannot_do() {
    let Some(s) = Session::new() else { return };
    let (_a, mut w) = s.link();
    for (name, why) in
        [("cancel-shutdown", "no reboot or shutdown is pending here"), ("dance", "has no action \"dance\"")]
    {
        w.send(&json!({"op": "act", "seq": 5, "name": name}), b"");
        let m = w.expect("acted");
        // A user who may not shut the computer down may not stop it either.
        let may_not = name != "dance" && m.error() == "the user signed in here may not shut this PC down";
        assert!(m.h["refused"] == true && (m.error().contains(why) || may_not), "{name}: {:?}", m.h);
    }
}
