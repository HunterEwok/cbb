// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The phone apps through the C functions of ffi (include/cbb_core.h), on
//! Linux with software keys, for internal/service's TestFFI* tests.
//!
//! On a group of 0.6: -group06 makes one in -dir (the admin key standing
//! for the root key) and prints "Group <device> <group tag>"; -join-window
//! <QR code text> joins one by its home window, or -join-digits <six
//! digits> by the one window announced on the local network, keeping the set in -dir,
//! and prints "Joined <device> <group tag> <member's name>" or "JOIN FAILED
//! <message>"; with -admin it offers its admin key too, for the root to
//! make it an admin later (cbb admin). The member of 0.6 then runs in -dir,
//! dialing each -peer, and takes "WINDOW", which opens its home window (at
//! once with -window): see window_new for what it prints. -invite TEXT
//! joins by a remote invitation of 0.6 through its guest tunnel, printing
//! "Fingerprint <fingerprint>" first, then as -join-window does. -resume
//! <device> runs the member of the group it joined before in -dir again,
//! as the app does when it opens.
//!
//! The member prints "WRITE <kind> <text>" for each text for the
//! clipboard, "MUTE <true|false> <for_ms> <by>" when an
//! admin muted it or ended the mute, "SYNC <off> <by>" when an admin turned
//! its sync off or on, "CHANGE <copy as JSON>" for each copy that became
//! the group's, and "LOG <line>" for each log line. It takes "COPY
//! <text>" (printing "REFUSED <reason>" when the member does not send it),
//! "PEERS", answered "PEERS <count of members connected here>", "SYNC OFF <ms>", "SYNC ON" and
//! "MUTED", answered "MUTED <sync off> <muted>", "DEVICES", answered
//! "DEVICES <the devices as a JSON array>", "CALL <request as JSON>",
//! answered "ANSWER <answer as JSON>" (cbb_member_call), and "MANAGE
//! <request as JSON>" (cbb_member_manage with the admin key), answered
//! "MANAGED <answer as JSON>", "NEWROOT <request as JSON>" (a change of
//! root, cbb_member_manage with the new root key it makes), answered
//! "NEWROOTED <answer as JSON>", on standard input, and "INVITE <seconds>",
//! which makes a remote invitation with the admin key and prints "INVITE
//! <text>", then "INVITE JOINING <name> <fingerprint>" for each device that
//! uses it, "INVITE DONE <name>" or "INVITE FAILED <message>"; "INVITE
//! ANSWER <yes|no> <fingerprint>" answers about the joining device with that
//! fingerprint. "WATCH ADD <name>"
//! adds a watch as the root does (add_watch), answered "WATCH ADDED <answer
//! as JSON>", "WATCH ADMIN" makes it an admin with the key it offered,
//! answered "WATCH ADMINED <answer as JSON>", and "WATCH <request as JSON>"
//! asks for an action from the wrist (cbb_member_manage_watch), answered
//! "WATCH SAW <what the watch was shown, label and type>" and "WATCHED
//! <answer as JSON>". -keys N gives a second phone
//! keys of its own.
//!
//! With -card FILE a YubiKey kept in FILE stands for the one the app reads
//! over NFC: "PIV <request as JSON>" (cbb_piv) is answered "PIV <answer as
//! JSON>".
//!
//!   phone-on-linux -name phone -dir /tmp/p -join-window 'cbb://pair?…' -peer 127.0.0.1:8765

use std::process::ExitCode;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use cbb_ffi::{
    cbb_free, cbb_group_new, cbb_invite_answer, cbb_invite_free, cbb_invite_new, cbb_invite_next, cbb_joiner_free,
    cbb_joiner_new, cbb_joiner_new_admin, cbb_joiner_next, cbb_member_call, cbb_member_manage, cbb_member_manage_watch,
    cbb_member_start, cbb_piv, cbb_window_free, cbb_window_new, cbb_window_next,
};
use p256::ecdsa::SigningKey;
use p256::ecdsa::signature::hazmat::PrehashSigner;

/// The key's signing callback, as the app's KeyStore::sign is.
unsafe extern "C" fn sign(ctx: *mut core::ffi::c_void, digest: *const u8, sig: *mut u8, sig_len: *mut usize) -> i32 {
    // SAFETY: ctx is the key main keeps alive; digest is 32 bytes and sig
    // has 72 bytes of room, as cbb_core.h says.
    unsafe {
        let key = &*(ctx as *const SigningKey);
        let d = std::slice::from_raw_parts(digest, 32);
        let Ok(s): Result<p256::ecdsa::Signature, _> = key.sign_prehash(d) else { return 1 };
        let der = s.to_der();
        let b = der.as_bytes();
        std::ptr::copy_nonoverlapping(b.as_ptr(), sig, b.len());
        sig_len.write(b.len());
    }
    0
}

/// Takes an answer of the library as JSON.
fn take(p: *mut u8, n: usize) -> serde_json::Value {
    // SAFETY: p and n are an answer of the library, given back once.
    let v = unsafe { serde_json::from_slice(std::slice::from_raw_parts(p, n)).unwrap_or_default() };
    // SAFETY: as above.
    unsafe { cbb_free(p, n) };
    v
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let name = arg("-name").unwrap_or_else(|| "phone".into());
    // -keys N gives a second phone keys of its own.
    let keys: u8 = arg("-keys").and_then(|k| k.parse().ok()).unwrap_or(0);
    if let Some(f) = arg("-card") {
        card::set(&f);
    }
    let key = SigningKey::from_slice(&[7u8.wrapping_add(keys.wrapping_mul(2)); 32]).expect("a valid scalar");
    let public = key.verifying_key().to_sec1_point(false);
    let public_b64 = STANDARD.encode(public.as_bytes());
    let admin = args.iter().any(|a| a == "-admin");
    let admin_key = SigningKey::from_slice(&[8u8.wrapping_add(keys.wrapping_mul(2)); 32]).expect("a valid scalar");
    let admin_public = STANDARD.encode(admin_key.verifying_key().to_sec1_point(false).as_bytes());
    let peers: Vec<String> =
        args.windows(2).filter(|w| w.first().is_some_and(|a| a == "-peer")).filter_map(|w| w.get(1).cloned()).collect();
    // A group of 0.6 (-group06, the admin key standing for the root key)
    // or joining one by a home window (-join-window <QR code text>, or
    // -join-digits <six digits> with the one window announced on the local network); then
    // the member of 0.6 runs in -dir, which takes "WINDOW" too (and opens it
    // at once with -window).
    let window = args.iter().any(|a| a == "-window");
    if args.iter().any(|a| a == "-group06") {
        let Some(dir) = arg("-dir") else {
            eprintln!("phone-on-linux: -group06 needs -dir");
            return ExitCode::FAILURE;
        };
        let req = serde_json::json!({
            "dir": dir, "name": name, "os": "aurora", "store": "hardware", "root_public": admin_public,
            "public": public_b64,
        })
        .to_string();
        let mut n = 0usize;
        let ctx = &admin_key as *const SigningKey as *mut _;
        // SAFETY: req and n live for the call, the key too.
        let made = take(unsafe { cbb_group_new(req.as_ptr(), req.len(), sign, ctx, &mut n) }, n);
        let group = made["ok"].clone();
        if group.is_null() {
            eprintln!("phone-on-linux: {made}");
            return ExitCode::FAILURE;
        }
        let device = group["device"].as_str().unwrap_or_default().to_string();
        let id = group["group"].as_str().unwrap_or_default();
        println!("Group {device} {}", id.get(..16).unwrap_or(id));
        let admin = Some((&admin_key, admin_public.as_str()));
        return run_live(&key, &public_b64, &name, &dir, peers, &device, admin, window);
    }
    let (qr, digits, invite) = (arg("-join-window"), arg("-join-digits"), arg("-invite"));
    if qr.is_some() || digits.is_some() || invite.is_some() {
        let Some(dir) = arg("-dir") else {
            eprintln!("phone-on-linux: -join-window, -join-digits and -invite need -dir");
            return ExitCode::FAILURE;
        };
        let code = (qr.unwrap_or_default(), digits.unwrap_or_default(), invite.unwrap_or_default());
        let admin = admin.then_some((&admin_key, admin_public.as_str()));
        let Some(device) = join_window(&key, &public_b64, admin, &name, &dir, &code) else {
            return ExitCode::FAILURE;
        };
        return run_live(&key, &public_b64, &name, &dir, peers, &device, admin, window);
    }
    if let Some(device) = arg("-resume") {
        // The app opened again on the group it joined before in -dir, as
        // device.
        let Some(dir) = arg("-dir") else {
            eprintln!("phone-on-linux: -resume needs -dir");
            return ExitCode::FAILURE;
        };
        let admin = admin.then_some((&admin_key, admin_public.as_str()));
        return run_live(&key, &public_b64, &name, &dir, peers, &device, admin, window);
    }
    eprintln!("phone-on-linux: give -group06, -join-window, -join-digits, -invite or -resume");
    ExitCode::FAILURE
}

unsafe extern "C" fn event(_: *mut core::ffi::c_void, ev: *const u8, len: usize) {
    // SAFETY: the library gives len readable bytes at ev for the call.
    let v: serde_json::Value =
        unsafe { serde_json::from_slice(std::slice::from_raw_parts(ev, len)).unwrap_or_default() };
    let s = |k: &str| v[k].as_str().unwrap_or_default().replace('\n', "\\n");
    match v["type"].as_str() {
        Some("write") => println!("WRITE {} {}", s("kind"), s("text")),
        Some("log") => println!("LOG {}", s("line")),
        Some("copy") => println!("CHANGE {}", v["copy"]),
        Some("mute") => println!("MUTE {} {} {}", v["muted"], v["for_ms"], s("by")),
        Some("sync") => println!("SYNC {} {}", v["off"], s("by")),
        _ => {}
    }
}

/// Runs the member of 0.6 whose group's set is in dir, as the app does
/// once it made or joined the group, until standard input ends; with
/// window, it opens its pairing window at once.
#[allow(clippy::too_many_arguments)]
fn run_live(
    key: &SigningKey,
    public_b64: &str,
    name: &str,
    dir: &str,
    peers: Vec<String>,
    device: &str,
    admin: Option<(&SigningKey, &str)>,
    window: bool,
) -> ExitCode {
    let req = serde_json::json!({
        "dir": dir, "name": name, "os": "aurora", "os_version": "Aurora OS 5.1.5", "version": "0.6.0",
        "device": device, "public": public_b64, "peers": peers, "mdns": false,
    })
    .to_string();
    serve(key, &req, admin, window)
}

/// Starts the member with req and takes the commands on standard input
/// until it ends.
fn serve(key: &SigningKey, req: &str, admin: Option<(&SigningKey, &str)>, window: bool) -> ExitCode {
    let mut admin = admin;
    // The root key the app makes when it changes the group's root to this
    // phone (NEWROOT): none of its other keys (seeds 7 and 8 up).
    let new_root = SigningKey::from_slice(&[0x66u8; 32]).expect("a valid scalar");
    let new_root_public = STANDARD.encode(new_root.verifying_key().to_sec1_point(false).as_bytes());
    let (mut ans, mut n) = (std::ptr::null_mut(), 0usize);
    let ctx = key as *const SigningKey as *mut core::ffi::c_void;
    // SAFETY: req, ans and n live for the call; the key outlives the member,
    // which runs until the process ends.
    let m = unsafe { cbb_member_start(req.as_ptr(), req.len(), sign, event, ctx, &mut ans, &mut n) };
    let started = take(ans, n);
    if m.is_null() {
        eprintln!("phone-on-linux: {started}");
        return ExitCode::FAILURE;
    }
    let call = |req: String| -> serde_json::Value {
        let mut n = 0usize;
        // SAFETY: m runs; req and n live for the call.
        take(unsafe { cbb_member_call(m, req.as_ptr(), req.len(), &mut n) }, n)
    };
    let mut inviting: Option<std::sync::Arc<Inviting>> = None;
    let mut windows: Option<std::sync::Arc<Windowing>> = None;
    if window {
        windows = window_new(m, admin);
    }
    for line in std::io::stdin().lines() {
        let Ok(line) = line else { break };
        if line == "WINDOW" {
            // The one open window closes before the next opens.
            drop(windows.take());
            windows = window_new(m, admin);
        } else if let Some(text) = line.strip_prefix("COPY ") {
            let a = call(serde_json::json!({ "op": "copy", "args": { "text": text } }).to_string());
            if let Some(e) = a.get("error") {
                println!("REFUSED {}", e["message"].as_str().unwrap_or_default());
            }
        } else if line == "PEERS" {
            let a = call(serde_json::json!({ "op": "peers" }).to_string());
            // The members connected here: not those online through a
            // connected computer.
            let direct = |ps: &Vec<serde_json::Value>| ps.iter().filter(|p| p["through"] != true).count();
            println!("PEERS {}", a["ok"]["peers"].as_array().map_or(0, direct));
        } else if line == "DEVICES" {
            let a = call(serde_json::json!({ "op": "devices" }).to_string());
            println!("DEVICES {}", a["ok"]["devices"]);
        } else if let Some(req) = line.strip_prefix("CALL ") {
            println!("ANSWER {}", call(req.to_string()));
        } else if line == "MUTED" || line == "SYNC ON" || line.starts_with("SYNC OFF ") {
            let a = if line == "MUTED" {
                call(serde_json::json!({ "op": "muted" }).to_string())
            } else {
                let ms: i64 = line.strip_prefix("SYNC OFF ").and_then(|v| v.parse().ok()).unwrap_or(0);
                let args = serde_json::json!({ "on": line == "SYNC ON", "for_ms": ms });
                call(serde_json::json!({ "op": "sync", "args": args }).to_string())
            };
            println!("MUTED {} {}", a["ok"]["sync_off"], a["ok"]["muted"]);
        } else if let Some(req) = line.strip_prefix("PIV ") {
            let r: serde_json::Value = serde_json::from_str(req).unwrap_or_default();
            println!("PIV {}", card::piv(&r));
        } else if let Some(name) = line.strip_prefix("WATCH ADD ") {
            // The root adds its watch, which offers the key it made
            // (add_watch); the watch keeps its device ID.
            match admin {
                Some((k, public)) => {
                    let req = serde_json::json!({
                        "action": "add_watch", "name": name, "os": "harmonyos",
                        "key": STANDARD.encode(watch::spki()),
                    })
                    .to_string();
                    let got = manage(m, k, public, &req);
                    watch::admitted(&got["ok"]);
                    println!("WATCH ADDED {got}");
                }
                None => println!("WATCH ADDED {{\"error\":{{\"message\":\"this phone is not an admin\"}}}}"),
            }
        } else if line == "WATCH ADMIN" {
            // The root makes the watch an admin with the key it offered.
            match admin {
                Some((k, public)) => {
                    let req = serde_json::json!({ "action": "make_admin", "device": watch::device() }).to_string();
                    println!("WATCH ADMINED {}", manage(m, k, public, &req));
                }
                None => println!("WATCH ADMINED {{\"error\":{{\"message\":\"this phone is not an admin\"}}}}"),
            }
        } else if let Some(req) = line.strip_prefix("WATCH ") {
            // What the watch asked from the wrist, signed on the watch
            // (cbb_member_manage_watch); "refuse" makes the watch refuse.
            let mut r: serde_json::Value = serde_json::from_str(req).unwrap_or_default();
            watch::fill(&mut r);
            let refuse = r["refuse"].as_bool().unwrap_or(false);
            let req = r.to_string();
            let mut n = 0usize;
            let ctx = usize::from(refuse) as *mut core::ffi::c_void;
            // SAFETY: m runs; req and n live for the call; the callback's
            // context is a flag, no pointer.
            let got = take(unsafe { cbb_member_manage_watch(m, req.as_ptr(), req.len(), watch::sign, ctx, &mut n) }, n);
            println!("WATCH SAW {}", watch::seen());
            println!("WATCHED {got}");
        } else if let Some(req) = line.strip_prefix("NEWROOT ") {
            // A change of root with the recovery key (change_preview,
            // change_root), signed by the new root key the app makes for
            // it, fixed here; MANAGE signs with it once the change took.
            let r = manage(m, &new_root, &new_root_public, req);
            if r["ok"]["seq"].is_u64() {
                admin = Some((&new_root, new_root_public.as_str()));
            }
            println!("NEWROOTED {r}");
        } else if let Some(req) = line.strip_prefix("MANAGE ") {
            match admin {
                Some((k, public)) => println!("MANAGED {}", manage(m, k, public, req)),
                None => println!("MANAGED {{\"error\":{{\"message\":\"this phone is not an admin\"}}}}"),
            }
        } else if let Some(answer) = line.strip_prefix("INVITE ANSWER ") {
            let (yes, fingerprint) = answer.split_once(' ').unwrap_or((answer, ""));
            if let Some(i) = &inviting {
                // SAFETY: the invitation lives until inviting is dropped, and
                // the fingerprint's bytes during the call.
                unsafe { cbb_invite_answer(i.0, i32::from(yes == "yes"), fingerprint.as_ptr(), fingerprint.len()) };
            }
        } else if let Some(secs) = line.strip_prefix("INVITE ") {
            inviting = None;
            match admin {
                Some((k, public)) => inviting = invite_new(m, k, public, secs),
                None => println!("INVITE FAILED this phone is not an admin"),
            }
        }
    }
    ExitCode::SUCCESS
}

/// A pairing window of 0.6 the phone opened, freed when dropped.
struct Windowing(*mut cbb_ffi::window::Window);

// SAFETY: the library's window may be used from any thread.
unsafe impl Send for Windowing {}
unsafe impl Sync for Windowing {}

impl Drop for Windowing {
    fn drop(&mut self) {
        // SAFETY: the window is freed once, here.
        unsafe { cbb_window_free(self.0) };
    }
}

/// Opens the member's home window of 0.6 with the admin key (the root key
/// on a phone that made its group), as the app does: the member port
/// listens first. It prints "WINDOW <QR code text>" and "WINDOW DIGITS
/// <six digits>", then from a thread of its own "WINDOW JOINING" when a
/// device dials it, "WINDOW DONE <name>" when one joined (the window then
/// closes), "WINDOW FAILED <message>" for an attempt that failed (the
/// window stays open) and "WINDOW CLOSED <message>" when its time is up or
/// it took three wrong codes.
fn window_new(
    m: *const cbb_ffi::member::Member,
    admin: Option<(&SigningKey, &str)>,
) -> Option<std::sync::Arc<Windowing>> {
    let Some((key, public)) = admin else {
        println!("WINDOW FAILED this phone has no admin key");
        return None;
    };
    let listen = serde_json::json!({ "op": "listen", "args": { "kind": "home", "port": 0 } }).to_string();
    let mut n = 0usize;
    // SAFETY: m runs; listen and n live for the call.
    let got = take(unsafe { cbb_member_call(m, listen.as_ptr(), listen.len(), &mut n) }, n);
    if let Some(e) = got.get("error") {
        println!("WINDOW FAILED {}", e["message"].as_str().unwrap_or_default());
        return None;
    }
    let req = serde_json::json!({ "public": public, "addrs": ["127.0.0.1"], "expires": 0, "mdns": false }).to_string();
    let mut ans = std::ptr::null_mut();
    let ctx = key as *const SigningKey as *mut core::ffi::c_void;
    // SAFETY: m runs; req, ans and n live for the call; the key outlives the
    // window.
    let w = unsafe { cbb_window_new(m, req.as_ptr(), req.len(), sign, ctx, &mut ans, &mut n) };
    let created = take(ans, n);
    if w.is_null() {
        println!("WINDOW FAILED {}", created["error"]["message"].as_str().unwrap_or_default());
        return None;
    }
    println!("WINDOW {}", created["ok"]["qr"].as_str().unwrap_or_default());
    println!("WINDOW DIGITS {}", created["ok"]["digits"].as_str().unwrap_or_default());
    let windowing = std::sync::Arc::new(Windowing(w));
    let held = std::sync::Arc::downgrade(&windowing);
    std::thread::spawn(move || {
        let mut version = 0u64;
        loop {
            // Holds the window only for one wait, so that dropping it
            // (another WINDOW, or the end) ends this thread.
            let Some(w) = held.upgrade() else { return };
            let mut n = 0usize;
            // SAFETY: w keeps the window for the call.
            let st = take(unsafe { cbb_window_next(w.0, version, 1000, &mut n) }, n);
            drop(w);
            let ok = &st["ok"];
            let v = ok["version"].as_u64().unwrap_or(version);
            if v == version {
                continue;
            }
            version = v;
            let text = |k: &str| ok[k].as_str().unwrap_or_default().to_string();
            match ok["state"].as_str() {
                Some("joining") => println!("WINDOW JOINING"),
                Some("done") => {
                    println!("WINDOW DONE {}", text("name"));
                    return;
                }
                Some("failed") => {
                    println!("WINDOW FAILED {}", ok["error"]["message"].as_str().unwrap_or_default())
                }
                Some("closed") => {
                    println!("WINDOW CLOSED {}", ok["error"]["message"].as_str().unwrap_or_default());
                    return;
                }
                _ => {}
            }
        }
    });
    Some(windowing)
}

/// Joins a group of 0.6 by a home window's QR code, or by its six digits
/// with the one window announced on the local network, as the app does, keeping the set
/// in dir: it prints "Joined <device> <group tag> <member's name>", the tag
/// the first 16 hex characters of the group's ID, or "JOIN FAILED
/// <message>". With admin it offers that key, for the root to make it an
/// admin later. code is the QR code's text, the digits and a remote
/// invitation's text, one of them given: by an invitation it prints
/// "Fingerprint <fingerprint>" first, which the inviting admin compares.
/// It answers the device ID.
fn join_window(
    key: &SigningKey,
    public_b64: &str,
    admin: Option<(&SigningKey, &str)>,
    name: &str,
    dir: &str,
    (qr, digits, invite): &(String, String, String),
) -> Option<String> {
    let mut req = serde_json::json!({
        "dir": dir, "qr": qr, "digits": digits, "invite": invite, "name": name, "os": "aurora",
        "public": public_b64,
    });
    if let Some((_, public)) = admin {
        req["admin_public"] = public.into();
    }
    let req = req.to_string();
    let (mut ans, mut n) = (std::ptr::null_mut(), 0usize);
    let ctx = key as *const SigningKey as *mut core::ffi::c_void;
    // SAFETY: req, ans and n live for the call; the keys outlive the joiner.
    let j = unsafe {
        match admin {
            Some((k, _)) => {
                let admin_ctx = k as *const SigningKey as *mut core::ffi::c_void;
                cbb_joiner_new_admin(req.as_ptr(), req.len(), sign, ctx, sign, admin_ctx, &mut ans, &mut n)
            }
            None => cbb_joiner_new(req.as_ptr(), req.len(), sign, ctx, &mut ans, &mut n),
        }
    };
    let created = take(ans, n);
    if j.is_null() {
        println!("JOIN FAILED {}", created["error"]["message"].as_str().unwrap_or_default());
        return None;
    }
    if let Some(fp) = created["ok"]["fingerprint"].as_str() {
        println!("Fingerprint {fp}");
    }
    let mut version = 0u64;
    let joined = loop {
        // SAFETY: j is the joiner, used by this thread only.
        let st = take(unsafe { cbb_joiner_next(j, version, 1000, &mut n) }, n);
        let ok = &st["ok"];
        if ok.is_null() {
            println!("JOIN FAILED {}", st["error"]["message"].as_str().unwrap_or_default());
            break None;
        }
        let v = ok["version"].as_u64().unwrap_or(version);
        if v == version {
            continue;
        }
        version = v;
        match ok["state"].as_str() {
            Some("done") => {
                let group = ok["group"].as_str().unwrap_or_default();
                let device = ok["device"].as_str().unwrap_or_default().to_string();
                println!(
                    "Joined {device} {} {}",
                    group.get(..16).unwrap_or(group),
                    ok["name"].as_str().unwrap_or_default()
                );
                break Some(device);
            }
            Some("failed") => {
                println!("JOIN FAILED {}", ok["error"]["message"].as_str().unwrap_or_default());
                break None;
            }
            _ => {}
        }
    };
    // SAFETY: j is freed once.
    unsafe { cbb_joiner_free(j) };
    joined
}

/// An invitation the phone made, freed when dropped.
struct Inviting(*mut cbb_ffi::invite::Invite);

// SAFETY: the library's invitation may be used from any thread.
unsafe impl Send for Inviting {}
unsafe impl Sync for Inviting {}

impl Drop for Inviting {
    fn drop(&mut self) {
        // SAFETY: the invitation is freed once, here.
        unsafe { cbb_invite_free(self.0) };
    }
}

/// Makes a remote invitation with the admin key, as the app does, and
/// prints its states from a thread of its own until it ends.
fn invite_new(
    m: *const cbb_ffi::member::Member,
    key: &SigningKey,
    public: &str,
    secs: &str,
) -> Option<std::sync::Arc<Inviting>> {
    let req = serde_json::json!({
        "public": public, "expires": secs.trim().parse::<u64>().unwrap_or(0),
    })
    .to_string();
    let (mut ans, mut n) = (std::ptr::null_mut(), 0usize);
    let ctx = key as *const SigningKey as *mut core::ffi::c_void;
    // SAFETY: m runs; req, ans and n live for the call; the key outlives the
    // invitation.
    let i = unsafe { cbb_invite_new(m, req.as_ptr(), req.len(), sign, ctx, &mut ans, &mut n) };
    let created = take(ans, n);
    if i.is_null() {
        println!("INVITE FAILED {}", created["error"]["message"].as_str().unwrap_or_default());
        return None;
    }
    println!("INVITE {}", created["ok"]["invite"].as_str().unwrap_or_default());
    let inviting = std::sync::Arc::new(Inviting(i));
    let held = inviting.clone();
    std::thread::spawn(move || {
        let i = held.0 as *const cbb_ffi::invite::Invite;
        let mut version = 0u64;
        loop {
            let mut n = 0usize;
            // SAFETY: held keeps the invitation until this thread ends.
            let st = take(unsafe { cbb_invite_next(i, version, 1000, &mut n) }, n);
            let ok = &st["ok"];
            let v = ok["version"].as_u64().unwrap_or(version);
            if v == version {
                continue;
            }
            version = v;
            match ok["state"].as_str() {
                Some("joining") => println!(
                    "INVITE JOINING {} {}",
                    ok["joining"]["name"].as_str().unwrap_or_default(),
                    ok["joining"]["fingerprint"].as_str().unwrap_or_default()
                ),
                Some("done") => {
                    println!("INVITE DONE {}", ok["name"].as_str().unwrap_or_default());
                    return;
                }
                Some("failed") => {
                    println!("INVITE FAILED {}", ok["error"]["message"].as_str().unwrap_or_default());
                    return;
                }
                _ => {}
            }
        }
    });
    Some(inviting)
}

/// Signs an admin's change or command (cbb_member_manage): req is the
/// request without the key, which the admin key fills in.
fn manage(m: *const cbb_ffi::member::Member, key: &SigningKey, public: &str, req: &str) -> serde_json::Value {
    let mut r: serde_json::Value = serde_json::from_str(req).unwrap_or_default();
    r["public"] = public.into();
    let req = r.to_string();
    let mut n = 0usize;
    let ctx = key as *const SigningKey as *mut core::ffi::c_void;
    // SAFETY: m runs; req, n and the key live for the call.
    take(unsafe { cbb_member_manage(m, req.as_ptr(), req.len(), sign, ctx, &mut n) }, n)
}

mod card {
    //! A YubiKey 5 as far as the core's `cbb_piv` talks to it on a group of
    //! 0.6 (docs/protocol.md, "The recovery key on a YubiKey (0.6)"): GET
    //! VERSION, GET METADATA of the retired slots (6A88 for an empty one, as
    //! the firmware answers) and 9B, the PIN 123456, GET DATA (PRINTED after
    //! the PIN, the certificate objects without it) and PUT DATA, chained
    //! commands, the management key's challenge and response (AES-192, the
    //! factory key), GENERATE in a retired slot and ECDH with its key. What
    //! the card holds is kept in the file, so that a later run reads the
    //! same card; the touch is not asked.

    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use aes::cipher::{Array, BlockCipherDecrypt as _, BlockCipherEncrypt as _, KeyInit as _};
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;

    use cbb_core::sheet::yubikey as yk;
    use cbb_member::piv::factory_management_key;
    use p256::elliptic_curve::sec1::ToSec1Point as _;

    /// The card's lasting state.
    #[derive(serde::Serialize, serde::Deserialize)]
    struct Held {
        /// PIV objects by their tag, hex.
        objects: BTreeMap<String, String>,
        /// The retired slots' keys by slot: the private scalar and the PIN
        /// and touch policies.
        slots: BTreeMap<u8, (String, u8, u8)>,
        /// The management key and whether it is the factory one.
        mgmt: (String, bool),
    }

    impl Default for Held {
        fn default() -> Held {
            Held {
                objects: BTreeMap::new(),
                slots: BTreeMap::new(),
                mgmt: (STANDARD.encode(factory_management_key()), true),
            }
        }
    }

    #[derive(Default)]
    struct Session {
        selected: bool,
        verified: bool,
        authed: bool,
        witness: Option<[u8; 16]>,
        chain: Vec<u8>,
    }

    const AES192: u8 = 0x0a;
    const P256: u8 = 0x11;
    const GENERATED: u8 = 0x01;

    static FILE: Mutex<Option<String>> = Mutex::new(None);
    static SESSION: Mutex<Option<Session>> = Mutex::new(None);

    pub fn set(f: &str) {
        *FILE.lock().unwrap() = Some(f.to_string());
    }

    fn load() -> Held {
        let f = FILE.lock().unwrap().clone().unwrap_or_default();
        std::fs::read(&f).ok().and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or_default()
    }

    fn save(h: &Held) {
        let f = FILE.lock().unwrap().clone().unwrap_or_default();
        let _ = std::fs::write(f, serde_json::to_vec(h).unwrap());
    }

    fn hex(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }

    fn tlv(tag: u8, v: &[u8]) -> Vec<u8> {
        let mut out = vec![tag];
        match v.len() {
            n if n < 0x80 => out.push(n as u8),
            n if n < 0x100 => out.extend_from_slice(&[0x81, n as u8]),
            n => out.extend_from_slice(&[0x82, (n >> 8) as u8, n as u8]),
        }
        out.extend_from_slice(v);
        out
    }

    fn read(b: &[u8], tag: u8) -> Option<(&[u8], &[u8])> {
        if b.len() < 2 || b[0] != tag {
            return None;
        }
        let (n, i) = match b[1] {
            0x81 => (usize::from(*b.get(2)?), 3),
            0x82 => (usize::from(*b.get(2)?) << 8 | usize::from(*b.get(3)?), 4),
            l => (usize::from(l), 2),
        };
        Some((b.get(i..i + n)?, b.get(i + n..)?))
    }

    fn cipher(key: &[u8], block: &[u8], encrypt: bool) -> Option<Vec<u8>> {
        let c = aes::Aes192::new_from_slice(key).ok()?;
        let mut b: Array<u8, _> = <[u8; 16]>::try_from(block).ok()?.into();
        if encrypt {
            c.encrypt_block(&mut b);
        } else {
            c.decrypt_block(&mut b);
        }
        Some(b.to_vec())
    }

    fn sw(mut data: Vec<u8>, w: u16) -> Vec<u8> {
        data.extend_from_slice(&w.to_be_bytes());
        data
    }

    fn scalar(h: &Held, slot: u8) -> Option<p256::SecretKey> {
        let (k, _, _) = h.slots.get(&slot)?;
        p256::SecretKey::from_slice(&STANDARD.decode(k).ok()?).ok()
    }

    /// One APDU to the card.
    fn transmit(apdu: &[u8]) -> Vec<u8> {
        let mut guard = SESSION.lock().unwrap();
        let s = guard.get_or_insert_with(Session::default);
        let (cla, ins, p1, p2) = (apdu[0], apdu[1], apdu[2], apdu[3]);
        let data = if apdu.len() > 5 { apdu[5..5 + usize::from(apdu[4])].to_vec() } else { Vec::new() };
        if cla & 0x10 != 0 {
            s.chain.extend(data);
            return sw(vec![], 0x9000);
        }
        let data = [std::mem::take(&mut s.chain), data].concat();
        let mut h = load();
        let mgmt = STANDARD.decode(&h.mgmt.0).unwrap_or_default();
        match ins {
            0xa4 => {
                *s = Session { selected: true, ..Session::default() };
                sw(vec![], 0x9000)
            }
            _ if !s.selected => sw(vec![], 0x6d00),
            0xfd => sw(vec![5, 7, 1], 0x9000),
            0xf7 if p2 == 0x9b => sw([tlv(0x01, &[AES192]), tlv(0x05, &[u8::from(h.mgmt.1)])].concat(), 0x9000),
            0xf7 if (0x82..=0x95).contains(&p2) => match (h.slots.get(&p2), scalar(&h, p2)) {
                (Some((_, pin, touch)), Some(k)) => {
                    let point = k.public_key().to_sec1_point(false).as_bytes().to_vec();
                    let m = [tlv(0x01, &[P256]), tlv(0x02, &[*pin, *touch]), tlv(0x03, &[GENERATED])];
                    sw([&m[..], &[tlv(0x04, &tlv(0x86, &point))]].concat().concat(), 0x9000)
                }
                _ => sw(vec![], 0x6a88),
            },
            0xf7 => sw(vec![], 0x6a82),
            0x20 => {
                let mut want = [0xffu8; 8];
                want[..6].copy_from_slice(b"123456");
                s.verified = data == want;
                sw(vec![], if s.verified { 0x9000 } else { 0x63c2 })
            }
            0xcb => {
                let Some(tag) = data.get(2..5) else { return sw(vec![], 0x6a80) };
                let secret = tag == [0x5f, 0xc1, 0x09];
                if secret && !s.verified {
                    return sw(vec![], 0x6982);
                }
                match h.objects.get(&hex(tag)) {
                    Some(v) => sw(tlv(0x53, &STANDARD.decode(v).unwrap_or_default()), 0x9000),
                    None => sw(vec![], 0x6a82),
                }
            }
            0x87 if p2 == 0x9b => {
                if p1 != AES192 {
                    return sw(vec![], 0x6a86);
                }
                let (outer, _) = read(&data, 0x7c).unwrap();
                let (first, rest) = read(outer, 0x80).unwrap();
                if first.is_empty() {
                    let w = [0x5au8; 16];
                    s.witness = Some(w);
                    return sw(tlv(0x7c, &tlv(0x80, &cipher(&mgmt, &w, true).unwrap())), 0x9000);
                }
                if Some(first) != s.witness.take().as_ref().map(|w| &w[..]) {
                    return sw(vec![], 0x6982);
                }
                let (challenge, _) = read(rest, 0x81).unwrap();
                s.authed = true;
                sw(tlv(0x7c, &tlv(0x82, &cipher(&mgmt, challenge, true).unwrap())), 0x9000)
            }
            0x87 if p1 == P256 => {
                // The PIN before each use of the key.
                if !std::mem::take(&mut s.verified) {
                    return sw(vec![], 0x6982);
                }
                let Some(k) = scalar(&h, p2) else { return sw(vec![], 0x6a82) };
                let (outer, _) = read(&data, 0x7c).unwrap();
                let (_, rest) = read(outer, 0x82).unwrap();
                let (e, _) = read(rest, 0x85).unwrap();
                match yk::ecdh(&k, e) {
                    Ok(z) => sw(tlv(0x7c, &tlv(0x82, z.as_ref())), 0x9000),
                    Err(_) => sw(vec![], 0x6a80),
                }
            }
            0x87 => sw(vec![], 0x6a86),
            0x47 if (0x82..=0x95).contains(&p2) => {
                if !s.authed || h.slots.contains_key(&p2) {
                    return sw(vec![], 0x6982);
                }
                let (spec, _) = read(&data, 0xac).unwrap();
                let (pin, touch) = (spec[5], spec[8]);
                // A test's key, the same on every run.
                let k = p256::SecretKey::from_slice(&[p2; 32]).unwrap();
                let point = k.public_key().to_sec1_point(false).as_bytes().to_vec();
                h.slots.insert(p2, (STANDARD.encode(k.to_bytes()), pin, touch));
                save(&h);
                let mut out = vec![0x7f];
                out.extend(tlv(0x49, &tlv(0x86, &point)));
                sw(out, 0x9000)
            }
            0x47 => sw(vec![], 0x6a86),
            0xdb => {
                if !s.authed {
                    return sw(vec![], 0x6982);
                }
                let (tag, rest) = read(&data, 0x5c).unwrap();
                let (v, _) = read(rest, 0x53).unwrap();
                h.objects.insert(hex(tag), STANDARD.encode(v));
                save(&h);
                sw(vec![], 0x9000)
            }
            _ => sw(vec![], 0x6d00),
        }
    }

    pub unsafe extern "C" fn carry(
        _: *mut core::ffi::c_void,
        apdu: *const u8,
        len: usize,
        out: *mut u8,
        cap: usize,
        out_len: *mut usize,
    ) -> i32 {
        // SAFETY: as cbb_core.h's cbb_transmit_fn says.
        unsafe {
            let r = transmit(std::slice::from_raw_parts(apdu, len));
            if r.len() > cap {
                return 1;
            }
            std::ptr::copy_nonoverlapping(r.as_ptr(), out, r.len());
            out_len.write(r.len());
        }
        0
    }

    /// The answers a fake CCID reader in front of the card has for the
    /// app's bulk-in reads, in transfers of 64 bytes, as a YubiKey on USB
    /// sends them.
    static READER: std::sync::Mutex<std::collections::VecDeque<Vec<u8>>> =
        std::sync::Mutex::new(std::collections::VecDeque::new());

    fn reader_says(seq: u8, status: u8, data: &[u8]) {
        let mut m = vec![0x80];
        m.extend_from_slice(&u32::try_from(data.len()).unwrap_or(0).to_le_bytes());
        m.extend_from_slice(&[0, seq, status, 0, 0]);
        m.extend_from_slice(data);
        let mut q = READER.lock().unwrap_or_else(|e| e.into_inner());
        for c in m.chunks(64) {
            q.push_back(c.to_vec());
        }
    }

    /// cbb_transmit_fn for the transport `ccid_bulk`: a write is a CCID
    /// message to the reader, which answers on the next reads, a time
    /// extension before each APDU's answer as while a YubiKey waits for
    /// its touch; a read with nothing waiting is empty.
    pub unsafe extern "C" fn carry_ccid(
        _: *mut core::ffi::c_void,
        data: *const u8,
        len: usize,
        out: *mut u8,
        cap: usize,
        out_len: *mut usize,
    ) -> i32 {
        // SAFETY: as cbb_core.h's cbb_transmit_fn says.
        unsafe {
            if len > 0 {
                let m = std::slice::from_raw_parts(data, len);
                if m.len() < 10 {
                    return 1;
                }
                match m[0] {
                    0x62 => reader_says(m[6], 0, &[0x3b, 0x8d, 0x80]),
                    0x6f => {
                        let r = transmit(&m[10..]);
                        reader_says(m[6], 0x80, &[]);
                        reader_says(m[6], 0, &r);
                    }
                    _ => reader_says(m[6], 0x40, &[]),
                }
                out_len.write(0);
                return 0;
            }
            let next = READER.lock().unwrap_or_else(|e| e.into_inner()).pop_front().unwrap_or_default();
            if next.len() > cap {
                return 1;
            }
            std::ptr::copy_nonoverlapping(next.as_ptr(), out, next.len());
            out_len.write(next.len());
        }
        0
    }

    /// cbb_piv on the card: through the fake CCID reader when the request
    /// asks for the transport `ccid_bulk`.
    pub fn piv(req: &serde_json::Value) -> serde_json::Value {
        let f = if req["transport"] == "ccid_bulk" { carry_ccid } else { carry };
        let req = req.to_string();
        let mut n = 0usize;
        // SAFETY: req and n live for the call; neither carrier needs a context.
        super::take(unsafe { super::cbb_piv(req.as_ptr(), req.len(), f, std::ptr::null_mut(), &mut n) }, n)
    }
}

/// The app's watch as an admin: its key, its device ID and admin CA, and
/// what it was shown to sign.
mod watch {
    use std::sync::Mutex;

    use p256::ecdsa::SigningKey;
    use p256::ecdsa::signature::hazmat::PrehashSigner as _;

    /// The watch's admin key; fixed, as a test's, and none of the phone's
    /// own keys (seeds 7 and 8 up).
    fn key() -> SigningKey {
        SigningKey::from_slice(&[0x77u8; 32]).unwrap()
    }

    static ADMITTED: Mutex<Option<serde_json::Value>> = Mutex::new(None);
    static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());

    /// The key point the watch hands the phone, SEC1 uncompressed.
    fn point() -> Vec<u8> {
        key().verifying_key().to_sec1_point(false).as_bytes().to_vec()
    }

    pub fn spki() -> Vec<u8> {
        cbb_core::certs::p256_spki_of(&point())
    }

    pub fn admitted(ok: &serde_json::Value) {
        if !ok.is_null() {
            *ADMITTED.lock().unwrap() = Some(ok.clone());
        }
    }

    /// The watch's device ID, as the phone added it.
    pub fn device() -> serde_json::Value {
        ADMITTED.lock().unwrap().clone().unwrap_or_default()["device"].clone()
    }

    /// Adds the watch's key, which signs, to a request from the wrist.
    pub fn fill(r: &mut serde_json::Value) {
        use base64::Engine as _;
        r["public"] = base64::engine::general_purpose::STANDARD.encode(point()).into();
    }

    /// The types of the records and commands the watch was shown, since
    /// the last call.
    pub fn seen() -> String {
        std::mem::take(&mut *SEEN.lock().unwrap()).join(",")
    }

    /// The watch's side of the link: it reads what it is shown and signs
    /// it, unless ctx says it refuses.
    pub unsafe extern "C" fn sign(
        ctx: *mut core::ffi::c_void,
        body: *const u8,
        len: usize,
        sig: *mut u8,
        sig_len: *mut usize,
    ) -> i32 {
        use base64::Engine as _;
        // SAFETY: body is len readable bytes, as cbb_core.h says.
        let body = unsafe { std::slice::from_raw_parts(body, len) };
        // The watch reads what it signs through the core, as the watch
        // apps do (describe_signed), and signs nothing it cannot read.
        let req = serde_json::json!({
            "abi": 1, "op": "describe_signed",
            "args": { "message": base64::engine::general_purpose::STANDARD.encode(body) },
        });
        let v: serde_json::Value =
            serde_json::from_slice(&cbb_core::api::call(req.to_string().as_bytes())).unwrap_or_default();
        let Some(kind) = v["ok"]["type"].as_str() else { return 1 };
        SEEN.lock().unwrap().push(format!("{} {kind}", v["ok"]["label"].as_str().unwrap_or("?")));
        if !ctx.is_null() {
            return 1;
        }
        let Ok(s): Result<p256::ecdsa::Signature, _> = key().sign_prehash(&cbb_core::bytes::sha256(body)) else {
            return 1;
        };
        let der = s.to_der();
        let b = der.as_bytes();
        // SAFETY: sig has 72 bytes of room and sig_len is writable.
        unsafe {
            std::ptr::copy_nonoverlapping(b.as_ptr(), sig, b.len());
            sig_len.write(b.len());
        }
        0
    }
}
