// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The text field with the keyboard's focus, read before and after a remote
//! paste to see whether it took it: the system's own fields, which give their
//! text to another process too. Browsers and most toolkits draw their fields
//! themselves, and a field for a password is never read.

use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ES_PASSWORD, GUITHREADINFO, GWL_STYLE, GetClassNameW, GetForegroundWindow, GetGUIThreadInfo, GetWindowLongW,
    GetWindowThreadProcessId, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_GETTEXT, WM_GETTEXTLENGTH,
};

/// The window classes of the system's own text fields, in lower case.
const CLASSES: [&str; 4] = ["edit", "richedit20w", "richedit50w", "richeditd2dpt"];

/// How many milliseconds a window has to answer.
const ANSWER: u32 = 200;

/// The longest text that is read.
const MOST: usize = 1 << 20;

/// The text of the field with the focus; None where there is none that can be
/// read.
pub fn focused() -> Option<String> {
    let w = with_focus()?;
    let mut class = [0u16; 64];
    // SAFETY: class is as long as said; a window that is gone has no class.
    let n = unsafe { GetClassNameW(w, class.as_mut_ptr(), class.len() as i32) };
    let class = String::from_utf16_lossy(class.get(..usize::try_from(n).ok()?)?).to_lowercase();
    // SAFETY: reads a number of the window.
    let style = unsafe { GetWindowLongW(w, GWL_STYLE) };
    if !CLASSES.contains(&class.as_str()) || style & ES_PASSWORD != 0 {
        return None;
    }
    let long = ask(w, WM_GETTEXTLENGTH, 0, 0).filter(|n| *n <= MOST)?;
    let mut text = vec![0u16; long + 1];
    let n = ask(w, WM_GETTEXT, text.len(), text.as_mut_ptr() as LPARAM)?;
    Some(String::from_utf16_lossy(&text[..n.min(long)]))
}

/// The window inside the one in front that has the keyboard.
fn with_focus() -> Option<HWND> {
    let mut info = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    // SAFETY: info says its size; a window that is gone has thread 0, which
    // asks for the thread in front.
    let ok = unsafe {
        let front = GetForegroundWindow();
        !front.is_null() && GetGUIThreadInfo(GetWindowThreadProcessId(front, null_mut()), &mut info) != 0
    };
    (ok && !info.hwndFocus.is_null()).then_some(info.hwndFocus)
}

/// What the window answers to a message of its text; None where it does not
/// answer in time.
fn ask(w: HWND, message: u32, size: usize, buffer: LPARAM) -> Option<usize> {
    let mut answer = 0;
    // SAFETY: the system carries the text of these messages between the
    // processes, into a buffer of size units that lives across the call.
    let ok = unsafe { SendMessageTimeoutW(w, message, size, buffer, SMTO_ABORTIFHUNG, ANSWER, &mut answer) };
    (ok != 0).then_some(answer)
}
