// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Remote paste on Windows (docs/design.md, "Remote paste"): through the
//! clipboard and Ctrl+V, or typed with the keys of SendInput that no keyboard
//! layout changes.
//!
//! It refuses on the secure desktop (an administrator prompt, the lock
//! screen), which a program of the session cannot reach, and where the window
//! with the focus runs at a higher integrity level than the agent, such as a
//! program run as administrator: Windows drops the keys sent to it without an
//! error.

use std::ptr::null_mut;
use std::sync::MutexGuard;
use std::time::Duration;

use cbb_core::refusal;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TOKEN_MANDATORY_LABEL, TOKEN_QUERY,
    TokenIntegrityLevel,
};
use windows_sys::Win32::System::StationsAndDesktops::{
    CloseDesktop, DESKTOP_READOBJECTS, GetUserObjectInformationW, OpenInputDesktop, UOI_NAME,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, SendInput};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use super::clipboard::Clipboard;
use super::field;
use super::keys::{self, Key};
use crate::agent::connector::{How, Target};
use crate::agent::put_in::{Took, Ways, paste_through, put_in};
use crate::agent::remote_apps::remote_app;
use crate::agent::stop::Stop;
use crate::agent::watch::Watch;
use crate::error::{Error, Result};
use crate::fail::{Fail, refuse, refuse_as};

/// Lets the window with the focus take a batch of keys before the next.
const KEY_PAUSE: Duration = Duration::from_millis(3);

/// How many keys go in one call.
const BATCH: usize = 64;

impl Watch<Clipboard> {
    fn one_paste(&self) -> MutexGuard<'_, ()> {
        self.board.pasting.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Target for Watch<Clipboard> {
    fn name(&self) -> &'static str {
        "desktop"
    }

    fn inject(&self, text: &str, how: &How, stop: &Stop) -> Result<(), Fail> {
        let _one = self.one_paste();
        if how.method != "paste" && how.method != "type" {
            return refuse(format!("this desktop pastes or types, not {:?}", how.method));
        }
        reachable()?;
        let press = || Ok(send(&keys::paste(), stop)?);
        let paste = |took: &Took| paste_through(self, text.as_bytes(), how.secret, &press, took, &self.log);
        let typed = || Ok(send(&keys::typing(text), stop)?);
        let ways =
            Ways { paste: &paste, typed: Some(&typed), remote: Some(&remote_in_front), field: Some(&field::focused) };
        put_in(&ways, text, how)?;
        if how.enter {
            send(&keys::enter(), stop)?;
        }
        Ok(())
    }

    fn inject_media(&self, write: &mut dyn FnMut() -> Result<()>, how: &How, stop: &Stop) -> Result<(), Fail> {
        let _one = self.one_paste();
        reachable()?;
        write()?;
        send(&keys::paste(), stop)?;
        if how.enter {
            send(&keys::enter(), stop)?;
        }
        Ok(())
    }
}

/// Whether keys reach the window with the focus now, else why not.
fn reachable() -> Result<(), Fail> {
    if !input_desktop().is_some_and(|name| name.eq_ignore_ascii_case("Default")) {
        return refuse_as(refusal::LOCKED, "the secure desktop shows (the lock screen or an administrator prompt)");
    }
    let Some(pid) = process_in_front() else { return refuse_as(refusal::NO_FIELD, "no window has the focus") };
    // SAFETY: the pseudo-handle of this process needs no closing.
    let Some(mine) = integrity(unsafe { GetCurrentProcess() }) else { return Ok(()) };
    if Process::open(pid).and_then(|p| integrity(p.0)).is_none_or(|theirs| theirs > mine) {
        return refuse_as(
            refusal::ADMIN_WINDOW,
            "the window with the focus runs as administrator, and Windows drops keys sent to it",
        );
    }
    Ok(())
}

/// The name of the desktop that takes the input; None for the secure one,
/// which a process of the session cannot open.
fn input_desktop() -> Option<String> {
    let mut name = [0u16; 256];
    // SAFETY: the desktop is closed after use, and name is as long as said.
    let ok = unsafe {
        let d = OpenInputDesktop(0, 0, DESKTOP_READOBJECTS);
        if d.is_null() {
            return None;
        }
        let size = std::mem::size_of_val(&name) as u32;
        let ok = GetUserObjectInformationW(d, UOI_NAME, name.as_mut_ptr().cast(), size, null_mut());
        CloseDesktop(d);
        ok
    };
    (ok != 0).then(|| String::from_utf16_lossy(name.split(|u| *u == 0).next().unwrap_or_default()))
}

/// The process of the window with the focus.
fn process_in_front() -> Option<u32> {
    let mut pid = 0;
    // SAFETY: pid is valid for the call to write; a window that is gone
    // gives 0.
    unsafe {
        let w = GetForegroundWindow();
        if w.is_null() || GetWindowThreadProcessId(w, &mut pid) == 0 {
            return None;
        }
    }
    (pid != 0).then_some(pid)
}

/// A process open for questions.
struct Process(HANDLE);

impl Process {
    fn open(pid: u32) -> Option<Process> {
        // SAFETY: no pointers are passed; the handle is checked and owned.
        let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        (!h.is_null()).then_some(Process(h))
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: the handle is this value's own.
        unsafe { CloseHandle(self.0) };
    }
}

/// The integrity level of a process: the last number of its token's
/// mandatory label, 0x2000 for a user's programs, 0x3000 as administrator.
fn integrity(process: HANDLE) -> Option<u32> {
    let mut token: HANDLE = null_mut();
    // SAFETY: the token is closed; the buffer is as long as the first call
    // asks for and aligned for the structure, whose SID lies in it.
    unsafe {
        if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let mut n = 0;
        GetTokenInformation(token, TokenIntegrityLevel, null_mut(), 0, &mut n);
        let mut buf = vec![0u64; (n as usize).div_ceil(8).max(4)];
        let ok = GetTokenInformation(token, TokenIntegrityLevel, buf.as_mut_ptr().cast(), n, &mut n);
        CloseHandle(token);
        if ok == 0 {
            return None;
        }
        let sid = (*buf.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
        let last = u32::from(*GetSidSubAuthorityCount(sid)).checked_sub(1)?;
        Some(*GetSidSubAuthority(sid, last))
    }
}

/// Whether the window with the focus shows another computer's screen or a
/// virtual machine.
fn remote_in_front() -> bool {
    let Some(p) = process_in_front().and_then(Process::open) else { return false };
    let mut path = [0u16; 1024];
    let mut n = path.len() as u32;
    // SAFETY: path has n units; n then says how many were written.
    let ok = unsafe { QueryFullProcessImageNameW(p.0, 0, path.as_mut_ptr(), &mut n) };
    ok != 0 && remote_app(&String::from_utf16_lossy(&path[..n as usize]))
}

/// Presses the keys, a batch at a time, until stop.
fn send(keys: &[Key], stop: &Stop) -> Result<()> {
    for batch in keys.chunks(BATCH) {
        if stop.stopped() {
            return Err(Error::msg(cbb_core::en!("the agent stops")));
        }
        let inputs: Vec<INPUT> = batch.iter().map(input).collect();
        // SAFETY: inputs has as many of this size.
        let sent = unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
        if sent as usize != inputs.len() {
            let e = std::io::Error::last_os_error();
            return Err(Error::with(format!("the system took {sent} of {} keys", inputs.len()), e));
        }
        std::thread::sleep(KEY_PAUSE);
    }
    Ok(())
}

fn input(k: &Key) -> INPUT {
    let (vk, scan, flags) = k.event();
    let ki = KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, ..Default::default() };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}
