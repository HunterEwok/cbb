// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The clipboard and the processes of a real Windows session. What changes
//! the clipboard runs only where CBB_TEST_CLIPBOARD=1 says that it may.

use std::ptr::{null, null_mut};
use std::sync::{Arc, Mutex};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, LocalFree};
use windows_sys::Win32::Security::Authorization::{GetSecurityInfo, SE_KERNEL_OBJECT};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACL, CreateWellKnownSid, DACL_SECURITY_INFORMATION, EqualSid, GetAce, WinLocalServiceSid,
};
use windows_sys::Win32::Storage::FileSystem::SYNCHRONIZE;
use windows_sys::Win32::System::Threading::CreateMutexW;

use super::{examples, picture, text};
use crate::agent::Log;
use crate::agent::connector::{Board, Item, Takes};
use crate::agent::media::Image;
use crate::agent::stop::Stop;
use crate::agent::windows::{cache_dir, downloads, only, open, preset, rights};
use crate::fail::Fail;

fn quiet() -> Log {
    Arc::new(|_: &str| {})
}

/// The one clipboard that the tests of this process share.
static CLIPBOARD: Mutex<()> = Mutex::new(());

/// A board of the session, and one that is another program to it.
fn boards() -> Option<(Arc<dyn Board>, Arc<dyn Board>)> {
    if std::env::var_os("CBB_TEST_CLIPBOARD").is_none_or(|v| v != "1") {
        eprintln!("the session's clipboard stays as it is: set CBB_TEST_CLIPBOARD=1 to run this test");
        return None;
    }
    Some((open(&quiet()).unwrap().0, open(&quiet()).unwrap().0))
}

/// What one program copies another one finds, whatever it is, and the copy
/// is told once.
#[test]
fn a_copy_is_what_another_program_finds() {
    let _one = CLIPBOARD.lock().unwrap_or_else(|e| e.into_inner());
    let Some((ours, theirs)) = boards() else { return };
    assert_eq!(ours.takes(), Takes { images: true, files: true, html: true });
    assert_eq!(ours.target().unwrap().name(), "desktop");
    let all = examples("connector.json", "image_forms");
    let image = |name: &str| {
        let c = all.iter().find(|c| text(&c["name"]) == name).unwrap();
        let data = Arc::new(STANDARD.decode(text(&c["data"])).unwrap());
        Item { image: Some(Image { kind: text(&c["type"]).into(), data }), ..Default::default() }
    };
    let here = std::env::current_exe().unwrap();
    let stop = Stop::new();
    for it in [
        Item::text("a\n\u{43f}\u{440}\u{438} \u{1f600}\n".as_bytes(), false),
        Item::text(b"secret", true),
        Item { text: b"x".to_vec(), html: b"<b>x</b>".to_vec(), ..Default::default() },
        Item { files: vec![here.clone()], ..Default::default() },
        Item { files: vec![here.clone(), here.parent().unwrap().into()], ..Default::default() },
        image("an animated GIF"),
    ] {
        theirs.write(&it).unwrap();
        assert!(theirs.holds(&it.text));
        let mut got = ours.next(&stop).unwrap().unwrap();
        if !it.html.is_empty() {
            let html = String::from_utf8(std::mem::take(&mut got.html)).unwrap();
            assert!(html.contains("<b>x</b>"), "{html}");
            got.html = it.html.clone();
        }
        assert_eq!(got, it);
        assert!(!ours.holds(&it.text), "it is the other program's");
    }
    // A PNG may come back as the bitmap of it.
    let png = examples("windows.json", "bitmap_write").swap_remove(2);
    assert_eq!(png["name"], "RGBA");
    let data = Arc::new(STANDARD.decode(text(&png["data"])).unwrap());
    let it = Item { image: Some(Image { kind: "image/png".into(), data }), ..Default::default() };
    theirs.write(&it).unwrap();
    let got = ours.next(&stop).unwrap().unwrap().image.unwrap();
    assert_eq!(got.kind, "image/png");
    assert_eq!(picture(&got.data), picture(&it.image.unwrap().data));
    // Only the program that wrote it last gives it up.
    ours.clear_if_unchanged().unwrap();
    assert!(ours.current().unwrap().is_some());
    theirs.clear_if_unchanged().unwrap();
    assert_eq!(ours.current().unwrap(), None);
    ours.close();
    theirs.close();
}

/// An image that is none, or that is too large to open, is not written, and
/// what was there stays.
#[test]
fn writes_no_broken_image() {
    let _one = CLIPBOARD.lock().unwrap_or_else(|e| e.into_inner());
    let Some((ours, _)) = boards() else { return };
    ours.write(&Item::text(b"there before", false)).unwrap();
    let image = Image { kind: "image/png".into(), data: Arc::new(b"no image".to_vec()) };
    ours.write(&Item { image: Some(image), ..Default::default() }).unwrap_err();
    assert_eq!(ours.current().unwrap(), Some(Item::text(b"there before", false)));
    ours.close();
}

#[test]
fn knows_the_users_folders() {
    assert!(downloads().unwrap().is_absolute());
    assert!(cache_dir().unwrap().is_absolute());
}

/// A session has one agent: a second one is told so.
#[test]
fn a_second_agent_is_told() {
    let first = only();
    assert!(only().is_none());
    std::mem::drop(first);
}

/// Of the quick actions only what leaves the computer as it is can be tried.
#[test]
fn refuses_an_action_it_has_not() {
    for (name, words) in [
        ("dance", &["no action \"dance\""][..]),
        ("cancel-shutdown", &["no reboot or shutdown is pending", "may not shut this PC down"]),
    ] {
        match preset(name) {
            Err(Fail::Refused { reason, .. }) => assert!(words.iter().any(|w| reason.contains(w)), "{name}: {reason}"),
            other => panic!("{name}: {other:?}"),
        }
    }
}

/// The entries of the access list of h that let sid have access.
fn entries(h: HANDLE, sid: &mut [u64]) -> (u32, usize) {
    let (mut list, mut descriptor) = (null_mut::<ACL>(), null_mut());
    // SAFETY: the list lies in the descriptor, which is freed after the last
    // look at it; each entry begins as one that allows.
    unsafe {
        let r = GetSecurityInfo(
            h,
            SE_KERNEL_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut list,
            null_mut(),
            &mut descriptor,
        );
        assert_eq!(r, 0);
        assert!(!list.is_null(), "no access list");
        let count = u32::from((*list).AceCount);
        let mut of_sid = 0;
        for i in 0..count {
            let mut entry = null_mut();
            assert_ne!(GetAce(list, i, &mut entry), 0);
            let entry = entry.cast::<ACCESS_ALLOWED_ACE>();
            let allows = (*entry).Header.AceType == 0 && (*entry).Mask & SYNCHRONIZE != 0;
            let whose = (&raw mut (*entry).SidStart).cast();
            if allows && EqualSid(whose, sid.as_mut_ptr().cast()) != 0 {
                of_sid += 1;
            }
        }
        LocalFree(descriptor);
        (count, of_sid)
    }
}

/// The access that an account is given comes beside what the list had.
#[test]
fn adds_an_entry_to_an_access_list() {
    let mut sid = [0u64; 9];
    let mut size = 72;
    let name: Vec<u16> = format!("cbb-test-access-{}\0", std::process::id()).encode_utf16().collect();
    // SAFETY: the name ends with a NUL, the SID's buffer is as long as said,
    // and the handle is closed once.
    unsafe {
        assert_ne!(CreateWellKnownSid(WinLocalServiceSid, null_mut(), sid.as_mut_ptr().cast(), &mut size), 0);
        // One without a name has no access list.
        let h = CreateMutexW(null(), 0, name.as_ptr());
        assert!(!h.is_null());
        let (before, none) = entries(h, &mut sid);
        assert_eq!(none, 0);
        rights::grant(h, sid.as_mut_ptr().cast(), SYNCHRONIZE).unwrap();
        assert_eq!(entries(h, &mut sid), (before + 1, 1));
        CloseHandle(h);
    }
}

/// Without the service's account, as on a PC where CBB is not installed, it
/// says so; with it, the account may look this process up.
#[test]
fn says_when_the_service_has_no_account() {
    if let Err(e) = rights::let_service_query() {
        assert!(e.for_log().contains("the service's account"), "{}", e.for_log());
    }
}
