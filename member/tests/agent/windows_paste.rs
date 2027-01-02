// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Remote paste on Windows: into a text field of the system's own, in a
//! window of the test that has the keyboard's focus.

use std::cell::Cell;
use std::ptr::{null, null_mut};
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::Duration;

use serde_json::{Value, json};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, CallWindowProcW, CreateWindowExW, DestroyWindow, DispatchMessageW, ES_AUTOVSCROLL, ES_MULTILINE,
    ES_PASSWORD, ES_WANTRETURN, GWLP_WNDPROC, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId, MSG,
    PostMessageW, PostThreadMessageW, SendMessageW, SetForegroundWindow, SetWindowLongPtrW, TranslateMessage, WM_CHAR,
    WM_GETTEXT, WM_GETTEXTLENGTH, WM_PASTE, WM_QUIT, WNDPROC, WS_EX_TOPMOST, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};

use crate::common::Msg;
use crate::computer::{Session, until};
use crate::windows::{Clipboard, EXCLUDED, FILES, PNG, TEXT, wide};

/// What the field does with a paste.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Lines,
    /// One whose text nobody reads.
    Password,
    /// One that takes the keys and not the clipboard.
    TakesNoPaste,
}

/// A window that is a text field and has the focus, until it is dropped.
struct Field {
    window: isize,
    thread: u32,
    /// What the clipboard was marked with at each paste.
    pastes: mpsc::Receiver<bool>,
    pump: Option<JoinHandle<()>>,
}

thread_local! {
    /// The field's own procedure, and whether it takes a paste.
    static OWN: Cell<(WNDPROC, bool)> = const { Cell::new((None, true)) };
    static PASTES: Cell<Option<mpsc::Sender<bool>>> = const { Cell::new(None) };
}

unsafe extern "system" fn watched(w: HWND, message: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    let (own, takes) = OWN.get();
    // Ctrl+V comes as a character, from which the field makes the message.
    if !takes && (message == WM_PASTE || message == WM_CHAR && a == 0x16) {
        return 0;
    }
    if message == WM_PASTE
        && let Some(to) = PASTES.take()
    {
        let _ = to.send(Clipboard::marked());
        PASTES.set(Some(to));
    }
    // SAFETY: the window's own procedure, with what it was called with.
    unsafe { CallWindowProcW(own, w, message, a, b) }
}

impl Field {
    fn new(kind: Kind) -> Field {
        let (ready, started) = mpsc::channel();
        let (to, pastes) = mpsc::channel();
        let pump = std::thread::spawn(move || {
            // Without a title: a field takes the one it is made with as its text.
            let class = wide("EDIT");
            let style = match kind {
                Kind::Password => ES_PASSWORD as u32,
                _ => (ES_MULTILINE | ES_WANTRETURN | ES_AUTOVSCROLL) as u32,
            };
            // SAFETY: the name ends with a NUL and outlives the call; the
            // window belongs to this thread, which takes its messages and
            // destroys it.
            unsafe {
                let w = CreateWindowExW(
                    WS_EX_TOPMOST,
                    class.as_ptr(),
                    null(),
                    WS_OVERLAPPEDWINDOW | WS_VISIBLE | style,
                    100,
                    100,
                    500,
                    300,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    null(),
                );
                assert!(!w.is_null(), "{}", std::io::Error::last_os_error());
                PASTES.set(Some(to));
                let own = SetWindowLongPtrW(w, GWLP_WNDPROC, watched as *const () as isize);
                OWN.set((std::mem::transmute::<isize, WNDPROC>(own), kind != Kind::TakesNoPaste));
                // Windows gives the focus only to the program that has it, so
                // this thread joins that one's input for the moment.
                let has = GetWindowThreadProcessId(GetForegroundWindow(), null_mut());
                let me = GetCurrentThreadId();
                let joined = has != 0 && has != me && AttachThreadInput(me, has, 1) != 0;
                BringWindowToTop(w);
                SetForegroundWindow(w);
                SetFocus(w);
                if joined {
                    AttachThreadInput(me, has, 0);
                }
                ready.send((w as isize, me)).unwrap();
                let mut m: MSG = std::mem::zeroed();
                while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
                    TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
                DestroyWindow(w);
            }
        });
        let (window, thread) = started.recv().unwrap();
        let f = Field { window, thread, pastes, pump: Some(pump) };
        // SAFETY: no pointers are passed.
        until("the test's window has the focus", || {
            (unsafe { GetForegroundWindow() } as isize == window).then_some(())
        });
        f
    }

    fn text(&self) -> String {
        // SAFETY: the buffer is as long as the message says.
        unsafe {
            let w = self.window as HWND;
            let n = SendMessageW(w, WM_GETTEXTLENGTH, 0, 0) as usize;
            let mut text = vec![0u16; n + 1];
            let n = SendMessageW(w, WM_GETTEXT, text.len(), text.as_mut_ptr() as isize) as usize;
            String::from_utf16(&text[..n]).unwrap().replace("\r\n", "\n")
        }
    }

    fn holds(&self, text: &str) {
        let end = std::time::Instant::now() + Duration::from_secs(10);
        while self.text() != text {
            assert!(std::time::Instant::now() < end, "the field has {:?}, not {text:?}", self.text());
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Whether the clipboard was marked at the next paste.
    fn paste(&self) -> bool {
        self.pastes.recv_timeout(Duration::from_secs(10)).expect("a paste")
    }
}

impl Drop for Field {
    fn drop(&mut self) {
        // SAFETY: no pointers are passed.
        unsafe {
            PostMessageW(self.window as HWND, 0, 0, 0);
            PostThreadMessageW(self.thread, WM_QUIT, 0, 0);
        }
        let _ = self.pump.take().unwrap().join();
    }
}

fn went_in(m: &Msg) {
    assert_eq!(m.h, json!({"op": "injected", "seq": m.h["seq"]}));
}

#[track_caller]
fn refused(m: &Msg, why: &str, words: &str) {
    assert!(m.h["refused"] == true && m.error().contains(words) && m.s("why") == why, "{why}, {words}: {:?}", m.h);
}

/// A text is pasted into the field with the focus, and the clipboard has
/// what it had again; a secret is marked while it is there.
#[test]
fn pastes_into_the_focused_window() {
    let Some(s) = Session::new() else { return };
    let (_a, mut w) = s.link();
    let f = Field::new(Kind::Lines);
    s.clipboard.put_text("there before");
    w.expect("copied");
    went_in(&w.inject(json!({"seq": 1, "method": "paste"}), "pasted \u{e9} \u{3b1}\u{20ac} line\ntwo, "));
    f.holds("pasted \u{e9} \u{3b1}\u{20ac} line\ntwo, ");
    assert_eq!(s.clipboard.text().as_deref(), Some("there before"));
    went_in(&w.inject(json!({"seq": 2, "method": "paste", "kind": "secret"}), "a secret"));
    f.holds("pasted \u{e9} \u{3b1}\u{20ac} line\ntwo, a secret");
    assert_eq!(s.clipboard.text().as_deref(), Some("there before"));
    assert_eq!((f.paste(), f.paste()), (false, true), "the secret alone is marked");
    refused(&w.inject(json!({"seq": 3, "method": "speak"}), "x"), "", "not \"speak\"");
}

/// Whatever the clipboard held is there again after a paste: nothing, a
/// marked copy, an image, a file.
#[test]
fn gives_the_clipboard_back() {
    let Some(s) = Session::new() else { return };
    let (_a, mut w) = s.link();
    let f = Field::new(Kind::Lines);
    went_in(&w.inject(json!({"seq": 1, "method": "paste"}), "1"));
    until("the clipboard is empty", || s.clipboard.text().is_none().then_some(()));
    let file = s.dir.join("a b");
    std::fs::write(&file, b"hi").unwrap();
    let examples = crate::examples("clipboard.json");
    let png = examples["windows"]["write"].as_array().unwrap().iter().find(|c| c["name"] == "a PNG").unwrap();
    let png = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, png["put"]["data"].as_str().unwrap())
        .unwrap();
    let marked: Vec<u8> = wide("hunter2").iter().flat_map(|u| u.to_le_bytes()).collect();
    let mut text = String::from("1");
    for (i, copy) in [
        vec![(TEXT.into(), marked), (EXCLUDED.into(), vec![0])],
        vec![(PNG.into(), png)],
        vec![Clipboard::of_file(&file)],
    ]
    .iter()
    .enumerate()
    {
        s.clipboard.put(copy);
        // So that the agent has seen it before the paste.
        if i == 0 {
            w.expect("clipboard");
        } else {
            s.service.next("copied_media").take();
        }
        went_in(&w.inject(json!({"seq": i + 2, "method": "paste"}), "x"));
        text.push('x');
        f.holds(&text);
        if let [(FILES, _)] = &copy.iter().map(|(f, d)| (f.as_str(), d)).collect::<Vec<_>>()[..] {
            until("the file is back", || (s.clipboard.files() == [file.clone()]).then_some(()));
            continue;
        }
        for (format, data) in copy {
            until(&format!("{format} is back"), || {
                s.clipboard.get(format).is_some_and(|g| g.starts_with(data)).then_some(())
            });
        }
    }
    assert!(s.service.next_within("copied_media", Duration::from_secs(1)).is_none(), "the way back is no copy");
}

/// A text that is asked to be typed is typed key by key, whatever its
/// characters; so is one that the field did not take as a paste.
#[test]
fn types_key_by_key() {
    let Some(s) = Session::new() else { return };
    let (_a, mut w) = s.link();
    s.clipboard.put_text("there before");
    w.expect("copied");
    let text = "typed \u{416}\u{20ac} \u{1f600}, ".repeat(20);
    let f = Field::new(Kind::Lines);
    went_in(&w.inject(json!({"seq": 1, "method": "type"}), &text));
    f.holds(&text);
    assert!(f.pastes.try_recv().is_err(), "it was pasted");
    assert_eq!(s.clipboard.text().as_deref(), Some("there before"));
    drop(f);
    let f = Field::new(Kind::TakesNoPaste);
    went_in(&w.inject(json!({"seq": 2, "method": "paste"}), "all the same"));
    f.holds("all the same");
    drop(f);
    // What a password field holds is not read, so nobody knows whether it
    // took the paste, and it is not typed on top.
    let f = Field::new(Kind::Password);
    went_in(&w.inject(json!({"seq": 3, "method": "paste"}), "once"));
    f.holds("once");
}

/// Enter is pressed only when the session's own user allowed it; so is a
/// typed line break, which is Return.
#[test]
fn presses_enter_only_with_the_users_consent() {
    let Some(s) = Session::new() else { return };
    let (_a, mut w) = s.link();
    let f = Field::new(Kind::Lines);
    let asks: [(Value, &str); 3] = [
        (json!({"seq": 1, "method": "paste", "enter": true}), "a"),
        (json!({"seq": 2, "method": "type", "enter": true}), "a"),
        (json!({"seq": 3, "method": "type"}), "a\nb"),
    ];
    for (h, text) in &asks {
        refused(&w.inject(h.clone(), text), "enter_off", "presses Enter only when its user allowed it");
    }
    assert_eq!(f.text(), "");
    s.setting("paste-consent.json", r#"{"enter":true,"no_lock_check":false}"#);
    for (h, text) in &asks {
        went_in(&w.inject(h.clone(), text));
    }
    f.holds("a\na\na\nb");
}

/// The group's files are on the clipboard first and then the keys; they stay
/// there for the next paste. A copy that cannot be had presses no key.
#[test]
fn pastes_files() {
    let Some(s) = Session::new() else { return };
    let (_a, mut w) = s.link();
    let f = Field::new(Kind::Lines);
    let file = json!({"path": "a.txt", "size": 2});
    w.send(&json!({"op": "inject", "seq": 1, "kind": "media", "method": "paste"}), b"01ab");
    let mut from = s.service.next("paste_media");
    assert_eq!(from.first.s("value"), "01ab", "the copy that the paste names");
    from.give("", &[(file, b"hi")]);
    went_in(&w.expect("injected"));
    f.paste();
    let files = s.clipboard.files();
    assert_eq!(files.iter().map(|f| std::fs::read(f).unwrap()).collect::<Vec<_>>(), [b"hi"]);
    w.send(&json!({"op": "inject", "seq": 2, "kind": "media", "method": "paste"}), b"02");
    s.service.next("paste_media").answer(json!({"error": "no such copy", "done": true}), b"");
    let m = w.expect("injected");
    assert!(m.h["refused"] != true && m.s("detail").contains("no such copy"), "{:?}", m.h);
    assert!(f.pastes.recv_timeout(Duration::from_millis(500)).is_err(), "it pressed the keys");
}
