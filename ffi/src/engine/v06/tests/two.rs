// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Devices of one group on the engine, as the apps run them: a phone makes
//! the group and opens its home window, another joins by its QR code; they
//! sync copies, images and files, carry out the main device's commands,
//! and the other phone becomes the main device with the recovery key. Each
//! device is an engine of its own in this process, with its keys in files.

use super::*;
use api::engine_hello_result::Role;
use api::process_open::Kind as Open;

/// A device's engine on a folder of its own, closed and removed at the end.
struct Phone {
    app: &'static App,
    dir: String,
    e: Engine,
}

impl Phone {
    fn new(tag: &str, name: &str, group_key: bool) -> Phone {
        let app = app();
        let dir = dir(tag);
        let e = open_named(app, &dir, name, group_key);
        Phone { app, dir, e }
    }

    fn c(&self) -> Calls<'_> {
        Calls { e: &self.e, id: 0 }
    }

    /// This device's ID, once it is in a group.
    fn id(&self) -> Vec<u8> {
        let R::DevicesList(l) = self.c().ok(Op::DevicesList(api::DevicesList { offline: true })) else { panic!() };
        l.devices.into_iter().find(|d| d.self_).expect("this device in its list").id
    }

    fn names(&self) -> Vec<String> {
        let R::DevicesList(l) = self.c().ok(Op::DevicesList(api::DevicesList { offline: true })) else { panic!() };
        let mut n: Vec<String> = l.devices.into_iter().map(|d| d.name).collect();
        n.sort();
        n
    }

    fn has_set(&self) -> bool {
        std::path::Path::new(&self.dir).join(cbb_member::set::FILE_NAME).exists()
    }

    fn open(&self, kind: Open) -> Result<(String, api::ProcessState), api::Error> {
        match self.c().call(Op::ProcessOpen(api::ProcessOpen { kind: Some(kind) }))? {
            R::ProcessOpen(p) => Ok((p.process, p.state.unwrap())),
            r => panic!("{r:?}"),
        }
    }

    fn answer(&self, p: &str, a: api::process_answer::Answer) -> Result<R, api::Error> {
        self.c().call(Op::ProcessAnswer(api::ProcessAnswer {
            process: p.into(),
            answer: Some(a),
            ..Default::default()
        }))
    }

    /// The process's states from version v on until one want takes,
    /// failing when the process ends in another.
    fn until(&self, p: &str, mut v: u64, want: impl Fn(&Ps) -> bool) -> api::ProcessState {
        for _ in 0..120 {
            let R::ProcessState(st) =
                self.c().ok(Op::ProcessNext(api::ProcessNext { process: p.into(), version: v, timeout_ms: 1000 }))
            else {
                panic!()
            };
            let state = st.state.as_ref().unwrap();
            if want(state) {
                return st;
            }
            let ended = matches!(state, Ps::Done(_) | Ps::Closed(_)) || matches!(state, Ps::Failed(f) if !f.retry);
            assert!(!ended, "the process ended in {st:?}");
            v = st.version;
        }
        panic!("the process {p} did not come to the state");
    }

    /// The process's end: done, failed or closed.
    fn end(&self, p: &str) -> Ps {
        let ended = |s: &Ps| matches!(s, Ps::Done(_) | Ps::Closed(_)) || matches!(s, Ps::Failed(f) if !f.retry);
        self.until(p, 0, ended).state.unwrap()
    }

    /// How many times process p failed and stayed open, as its events told.
    fn retries(&self, p: &str) -> usize {
        let events = self.app.events.lock().unwrap();
        events
            .iter()
            .filter(|e| {
                matches!(&e.event, Some(api::event::Event::Process(st))
                    if st.process == p && matches!(&st.state, Some(Ps::Failed(f)) if f.retry))
            })
            .count()
    }

    /// The copy with text that arrived here.
    fn arrived(&self, text: &str) -> api::Copy {
        self.app.wait_for(&format!("the copy {text}"), |e| match &e.event {
            Some(api::event::Event::ClipArrived(c)) if c.text == text => Some(c.clone()),
            _ => None,
        })
    }

    /// Waits up to 30 s until cond holds.
    fn until_true(&self, what: &str, cond: impl Fn(&Phone) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while !cond(self) {
            assert!(Instant::now() < deadline, "no {what} within 30 s");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        self.e.close();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// A phone that made its group and kept the sheet: the group's main device,
/// with the recovery sheet's QR code.
fn root(tag: &str) -> (Phone, String) {
    let r = Phone::new(tag, "Root phone", true);
    let (p, st) = r.open(Open::CreateGroup(Default::default())).unwrap();
    let Some(Ps::ShowRecovery(sheet)) = st.state else { panic!("no sheet") };
    r.answer(&p, api::process_answer::Answer::Saved(true)).unwrap();
    assert!(matches!(r.end(&p), Ps::Done(_)));
    (r, sheet.qr)
}

/// The main device's home window, with the member port open.
fn window(r: &Phone) -> (String, api::process_state::ShowCode) {
    let R::HostListen(l) = r.c().ok(Op::HostListen(api::HostListen { port: 0 })) else { panic!() };
    assert_ne!(l.port, 0);
    let (p, st) = r
        .open(Open::AddDevice(api::process_open::AddDevice {
            addrs: vec!["127.0.0.1".into()],
            expires_s: 0,
            ..Default::default()
        }))
        .unwrap();
    let Some(Ps::ShowCode(code)) = st.state else { panic!("no code: {st:?}") };
    (p, code)
}

fn join_qr(qr: &str) -> Open {
    Open::Join(api::process_open::Join {
        code: Some(api::process_open::join::Code::Qr(qr.into())),
        ..Default::default()
    })
}

/// A group of the main device and a phone that joined by its window.
fn two(tag: &str) -> (Phone, Phone, String) {
    let (r, sheet) = root(&format!("{tag}-root"));
    let (w, code) = window(&r);
    let b = Phone::new(&format!("{tag}-phone"), "Phone 1", false);
    let (j, _) = b.open(join_qr(&code.qr)).unwrap();
    {
        let e = b.end(&j);
        assert!(matches!(e, Ps::Done(_)), "{e:?}");
    }
    assert!(matches!(r.end(&w), Ps::Done(_)));
    (r, b, sheet)
}

/// Phone b dials the main device r, which listens, and both see the other.
fn connect(r: &Phone, b: &Phone) {
    let R::HostListen(l) = r.c().ok(Op::HostListen(api::HostListen { port: 0 })) else { panic!() };
    let found = api::HostFound { key: "phone 0".into(), addrs: vec![format!("127.0.0.1:{}", l.port)], device: r.id() };
    b.c().ok(Op::HostFound(found));
    for p in [b, r] {
        let R::HostWait(w) = p.c().ok(Op::HostWait(api::HostWait { timeout_ms: 30_000 })) else { panic!() };
        assert!(w.connected, "the two phones connect");
    }
}

#[test]
fn a_new_phone_joins_by_the_main_devices_window() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, _) = root("window");
    // Once only.
    assert_eq!(r.open(Open::CreateGroup(Default::default())).unwrap_err().code, "group/already");
    let (w, code) = window(&r);
    assert!(code.qr.starts_with("cbb://pair?addr=127.0.0.1:"), "{}", code.qr);
    assert!(code.digits.len() == 6 && code.digits.chars().all(|c| c.is_ascii_digit()));
    let a = code.announce.as_ref().expect("an app without mDNS announces the window itself");
    assert!(code.qr.ends_with(&format!("fp={}&i={}&c={}", a.fingerprint, a.window, code.digits)), "{}", code.qr);
    assert_ne!(a.port, 0);

    let b = Phone::new("window-tablet", "Tablet", false);
    let (j, _) = b.open(join_qr(&code.qr)).unwrap();
    let e = b.end(&j);
    let Ps::Done(done) = e else { panic!("{e:?}") };
    let Ps::Done(admitted) = r.end(&w) else { panic!() };
    assert_eq!(done.admitted_by.unwrap().name, "Root phone", "the device that let it in");
    assert_eq!(admitted.device.unwrap().name, "Tablet");
    assert!(b.has_set(), "the new phone keeps the set its member then starts on");
    let h = b.c().hello();
    assert!(h.in_group);
    assert_eq!(h.role, Role::Member as i32);
    assert_eq!(r.names(), ["Root phone", "Tablet"]);
    let R::DevicesView(v) = r.c().ok(Op::DevicesView(Default::default())) else { panic!() };
    let tiles: Vec<Vec<u8>> = v
        .tiles
        .into_iter()
        .map(|t| match t.tile {
            Some(api::tile::Tile::Device(d)) => d,
            t => panic!("{t:?}"),
        })
        .collect();
    assert_eq!(tiles, [r.id(), b.id()], "the tiles, this device first");
    // In a group, it joins no other.
    assert_eq!(b.open(join_qr(&code.qr)).unwrap_err().code, "group/already");
}

/// A device of the local network that opens pairings and sends nothing
/// never holds the window: the new phone joins all the while, and no try is
/// counted against the window.
#[test]
fn a_dialer_that_sends_nothing_keeps_no_one_out() {
    let _calm = crate::guard::no_panics_on_purpose();
    use p256::pkcs8::EncodePrivateKey as _;
    let (r, _) = root("silent");
    let (w, code) = window(&r);
    let port = u16::try_from(code.announce.as_ref().expect("the window's port").port).unwrap();
    let stranger = p256::ecdsa::SigningKey::from_slice(&[9; 32]).unwrap();
    let der = stranger.to_pkcs8_der().unwrap().as_bytes().to_vec();
    let silent = || {
        let cfg = cbb_core::tls::bykey::client(
            &cbb_core::tls::bykey::OwnKey::pkcs8(&der).unwrap(),
            None,
            cbb_core::tls::bykey::any_key(),
            cbb_core::alpn::PAIR,
            &cbb_member::tls::clock(),
        )
        .unwrap();
        let sock = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        let mut s =
            cbb_core::tls::Session::client(std::sync::Arc::new(cfg), cbb_core::tls::bykey::unsent_name()).unwrap();
        cbb_member::tls::handshake(&mut s, &sock, "the handshake").unwrap();
        (sock, s)
    };
    let _held = [silent(), silent()];
    let b = Phone::new("silent-tablet", "Tablet", false);
    let (j, _) = b.open(join_qr(&code.qr)).unwrap();
    let e = b.end(&j);
    assert!(matches!(e, Ps::Done(_)), "{e:?}");
    let Ps::Done(admitted) = r.end(&w) else { panic!() };
    assert_eq!(admitted.device.unwrap().name, "Tablet");
    assert_eq!(r.retries(&w), 0, "the silent dialers counted no try");
}

#[test]
fn a_window_needs_the_member_port_open() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, _) = root("noport");
    let add = Open::AddDevice(api::process_open::AddDevice {
        addrs: vec!["127.0.0.1".into()],
        expires_s: 0,
        ..Default::default()
    });
    assert!(r.open(add).is_err());
}

#[test]
fn a_wrong_code_joins_no_one_and_writes_nothing_and_three_close_the_window() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, _) = root("wrong");
    let (w, code) = window(&r);
    let other = if code.digits == "000000" { "000001" } else { "000000" };
    let wrong = code.qr.replace(&format!("c={}", code.digits), &format!("c={other}"));
    for n in 1..=3 {
        let j = Phone::new(&format!("wrong-{n}"), &format!("Wrong {n}"), false);
        let (p, _) = j.open(join_qr(&wrong)).unwrap();
        let Ps::Failed(f) = j.end(&p) else { panic!("a wrong code joined") };
        assert!(
            f.error.as_ref().unwrap().details.contains("not the window's")
                || f.error.as_ref().unwrap().message.contains("not the window's"),
            "{f:?}"
        );
        assert!(!j.has_set(), "the refused phone keeps no group");
        assert!(!j.c().hello().in_group);
        assert_eq!(r.names(), ["Root phone"], "nothing reached the records");
        if n < 3 {
            // The window stays open for the next try.
            r.until_true("the window's failed try", |r| r.retries(&w) >= n);
        }
    }
    // Closed after the third, the window takes not even the right digits.
    assert!(matches!(r.end(&w), Ps::Closed(_)));
    let late = Phone::new("wrong-late", "Late", false);
    let (p, _) = late.open(join_qr(&code.qr)).unwrap();
    assert!(matches!(late.end(&p), Ps::Failed(_)));
    assert_eq!(r.names(), ["Root phone"]);
}

#[test]
fn a_window_lets_one_device_join_and_then_closes() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, _) = root("once");
    let (w, code) = window(&r);
    let first = Phone::new("once-tablet", "Tablet", false);
    let (p, _) = first.open(join_qr(&code.qr)).unwrap();
    assert!(matches!(first.end(&p), Ps::Done(_)));
    assert!(matches!(r.end(&w), Ps::Done(_)));
    let second = Phone::new("once-laptop", "Laptop", false);
    let (p, _) = second.open(join_qr(&code.qr)).unwrap();
    assert!(matches!(second.end(&p), Ps::Failed(_)));
    assert_eq!(r.names(), ["Root phone", "Tablet"]);
}

#[test]
fn a_closed_window_lets_no_one_join() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, _) = root("closed");
    let (w, code) = window(&r);
    r.c().ok(Op::ProcessClose(api::ProcessClose { process: w }));
    let b = Phone::new("closed-tablet", "Tablet", false);
    if let Ok((p, _)) = b.open(join_qr(&code.qr)) {
        let e = b.end(&p);
        assert!(matches!(e, Ps::Failed(_)), "{e:?}");
    }
    assert!(!b.has_set());
    assert_eq!(r.names(), ["Root phone"]);
}

#[test]
fn a_joiner_takes_six_digits_and_a_windows_code() {
    let _calm = crate::guard::no_panics_on_purpose();
    let b = Phone::new("codes", "Tablet", false);
    for d in ["", "12345", "1234567", "12a456"] {
        let digits = Open::Join(api::process_open::Join {
            code: Some(api::process_open::join::Code::Digits(d.into())),
            ..Default::default()
        });
        assert!(b.open(digits).is_err(), "{d:?}");
    }
    assert!(b.open(join_qr("cbb://join?code=1")).is_err());
    // An invitation needs the person's consent, and one that is none fails
    // at once, before any dialing.
    let invite = |text: &str, consent| {
        Open::Join(api::process_open::Join {
            code: Some(api::process_open::join::Code::Invite(text.into())),
            consent,
            ..Default::default()
        })
    };
    assert_eq!(b.open(invite("cbb://join#{}", false)).unwrap_err().code, "join/consent");
    for text in ["cbb://join#{}", "cbb://invite#{}", "not an invitation"] {
        assert!(b.open(invite(text, true)).is_err(), "{text}");
    }
    assert!(!b.has_set());
}

#[test]
fn a_main_device_without_a_hub_cannot_invite() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, _) = root("invite");
    let invite = |hub: Vec<u8>| Open::Invite(api::process_open::Invite { expires_s: 600, hub });
    assert!(r.open(invite(Vec::new())).is_err(), "no hub is connected");
    assert!(r.open(invite(r.id())).is_err(), "a phone is no hub");
    assert!(r.open(invite(vec![1, 2, 3])).is_err(), "not a device");
}

#[test]
fn a_lone_phone_says_why_it_does_not_sync() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, _) = root("why");
    let why = |r: &Phone| {
        let R::DevicesWhy(w) = r.c().ok(Op::DevicesWhy(Default::default())) else { panic!() };
        w.why.into_iter().map(|w| w.code).collect::<Vec<_>>()
    };
    assert_eq!(why(&r), ["only_device"]);
    r.c().ok(Op::ClipSync(api::ClipSync { on: false, for_ms: 0 }));
    assert_eq!(why(&r), ["sync_off", "only_device"]);
    r.c().ok(Op::ClipSync(api::ClipSync { on: true, for_ms: 0 }));
    // Sync off for a time ends by itself; on for a time is no setting.
    r.c().ok(Op::ClipSync(api::ClipSync { on: false, for_ms: 60_000 }));
    // A time goes only with sync off: on is on.
    let R::Standing(on) = r.c().ok(Op::ClipSync(api::ClipSync { on: true, for_ms: 60_000 })) else { panic!() };
    assert!(!on.sync_off && on.sync_off_until_ms == 0, "{on:?}");
    let R::HostWait(w) = r.c().ok(Op::HostWait(api::HostWait { timeout_ms: 50 })) else { panic!() };
    assert!(!w.connected, "no other device connects");
    r.c().ok(Op::HostPause(Default::default()));
    r.c().ok(Op::HostResume(Default::default()));
    // A device that is not there: the member dials it until the app lost it.
    r.c().ok(Op::HostFound(api::HostFound {
        key: "nsd-name".into(),
        addrs: vec!["127.0.0.1:9".into()],
        device: Vec::new(),
    }));
    r.c().ok(Op::HostLost(api::HostLost { key: "nsd-name".into() }));
}

#[test]
fn the_main_device_signs_its_own_records() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, b, _) = two("records");
    let level = |p: &Phone, l: api::KeyLevel| p.c().call(Op::GroupKeyLevel(api::GroupKeyLevel { level: l as i32 }));
    assert!(level(&b, api::KeyLevel::KeyHardware).unwrap_err().code.starts_with("rights/"), "only the main device");
    assert!(level(&r, api::KeyLevel::Unspecified).is_err());
    // A key in a file is never an admin's, so no group lets one in (D-151).
    assert!(level(&r, api::KeyLevel::KeyFiles).is_err());
    // The phone's key is in hardware by its own word, which attestation
    // does not prove.
    assert!(level(&r, api::KeyLevel::KeyProven).is_err());
    let R::GroupKeyLevel(_) = level(&r, api::KeyLevel::KeyHardware).unwrap() else { panic!() };
    let snapshot = |p: &Phone| match p.c().ok(Op::GroupSnapshot(Default::default())) {
        R::GroupSnapshot(g) => g,
        r => panic!("{r:?}"),
    };
    assert_eq!(snapshot(&r).key_level, api::KeyLevel::KeyHardware as i32);
    r.c().ok(Op::GroupLifetimes(api::GroupLifetimes { copy_ms: Some(120_000), secret_ms: None }));
    r.c().ok(Op::GroupLifetimes(api::GroupLifetimes { copy_ms: None, secret_ms: Some(30_000) }));
    let g = snapshot(&r);
    assert_eq!((g.copy_ttl_ms, g.secret_ttl_ms), (120_000, 30_000), "a lifetime left out keeps its value");
    // A device that is no admin renames no one.
    let rename = Op::DevicesDisplayName(api::DevicesDisplayName { device: r.id(), name: "x".into() });
    assert!(b.c().call(rename).unwrap_err().code.starts_with("rights/"));
}

#[test]
fn two_phones_sync_and_carry_out_the_main_devices_commands() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, b, _) = two("sync");
    connect(&r, &b);
    let (rid, bid) = (r.id(), b.id());

    b.c().ok(Op::ClipSend(api::ClipSend { text: "hello from two".into(), secret: false }));
    let got = r.arrived("hello from two");
    assert_eq!(got.origin.as_ref().unwrap().id, bid);
    let button = |board: &str| match r.c().ok(Op::ClipButton(api::ClipButton { board: board.into() })) {
        R::ClipButton(c) => c,
        r => panic!("{r:?}"),
    };
    let opened = |board: &str, changed| match r.c().ok(Op::ClipOpened(api::ClipOpened { board: board.into(), changed }))
    {
        R::ClipButton(c) => c,
        r => panic!("{r:?}"),
    };
    let swap = button("on the root phone");
    assert!(swap.sends, "the gesture sends what the phone holds");
    assert_eq!(swap.copy.unwrap().id, got.id, "and takes the group's copy");
    r.c().ok(Op::ClipTook(api::ClipTook { copy: got.id.clone() }));
    assert!(button("hello from two").copy.is_none(), "a clipboard holding the group's text takes nothing");
    assert_eq!(
        opened("on the root phone", false).copy.unwrap().id,
        got.id,
        "opening on an unchanged clipboard takes the copy"
    );
    let o = opened("on the root phone", true);
    assert!(o.sends && o.copy.is_none(), "opening on a changed clipboard only sends");

    use api::command_send::Command;
    let command =
        |c: Command| match r.c().ok(Op::CommandSend(api::CommandSend { device: bid.clone(), command: Some(c) })) {
            R::CommandSend(s) => s,
            r => panic!("{r:?}"),
        };
    let standing = |pick: fn(&api::Standing) -> bool| {
        b.app.wait_for("the standing", move |e| match &e.event {
            Some(api::event::Event::ClipStanding(s)) if pick(s) => Some(s.clone()),
            _ => None,
        })
    };
    assert_eq!(
        command(Command::Mute(api::command_send::Mute { for_ms: 60_000 })).status,
        api::CommandStatus::Done as i32
    );
    let muted = standing(|s| s.muted);
    assert_eq!(muted.by.unwrap().id, rid, "muted by the main device");
    assert_eq!(
        command(Command::SyncOff(api::command_send::Mute { for_ms: 0 })).status,
        api::CommandStatus::Done as i32
    );
    standing(|s| s.sync_off);
    b.c().ok(Op::HostLost(api::HostLost { key: "phone 0".into() }));
}

#[test]
fn a_phones_picture_and_files_reach_the_other_phone() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, b, _) = two("media");
    connect(&r, &b);
    let out = dir("media-out");
    let mut png = vec![0u8; (5 << 20) + 1234];
    for (i, x) in png.iter_mut().enumerate() {
        *x = (i.wrapping_mul(2_654_435_761) >> 13) as u8;
    }
    let part = |t: &str, path: &str, dir: bool, data: &[u8]| api::MediaPart {
        r#type: t.into(),
        path: path.into(),
        dir,
        size: data.len() as u64,
        data: data.to_vec(),
        ..Default::default()
    };
    let send = |parts| match r.c().ok(Op::ClipSendMedia(api::ClipSendMedia { text: String::new(), parts })) {
        R::ClipSendMedia(s) => s.copy.unwrap(),
        r => panic!("{r:?}"),
    };
    let arrived = |id: &[u8]| {
        let id = id.to_vec();
        b.app.wait_for("the copy", move |e| match &e.event {
            Some(api::event::Event::ClipArrived(c)) if c.id == id => Some(c.clone()),
            _ => None,
        })
    };
    let fetch = |id: &[u8], into: &str, max| {
        let into = format!("{out}/{into}");
        b.c().call(Op::ClipMedia(api::ClipMedia { copy: id.to_vec(), into, max })).map(|r| match r {
            R::ClipMedia(m) => m.parts,
            r => panic!("{r:?}"),
        })
    };

    let sent = send(vec![part("image/png", "", false, &png)]);
    assert_eq!(sent.kind, api::CopyKind::Media as i32);
    assert!(!arrived(&sent.id).unread);
    let parts = fetch(&sent.id, "picture", 64 << 20).unwrap();
    assert_eq!(parts.len(), 1);
    assert_eq!(std::fs::read(&parts[0].file).unwrap(), png);

    let files = send(vec![part("", "docs", true, b""), part("", "docs/one.txt", false, b"one")]);
    assert_eq!(arrived(&files.id).kind, api::CopyKind::Files as i32);
    assert!(fetch(&files.id, "small", 1).is_err(), "over the limit, nothing is fetched");
    let opened = fetch(&files.id, "files", 1 << 20).unwrap();
    assert_eq!(opened.iter().map(|p| p.path.as_str()).collect::<Vec<_>>(), ["docs", "docs/one.txt"]);
    let one = opened.iter().find(|p| !p.dir).unwrap();
    assert_eq!(std::fs::read_to_string(&one.file).unwrap(), "one");
    let _ = std::fs::remove_dir_all(&out);
}

#[test]
fn the_other_phone_becomes_the_main_device_with_the_recovery_key() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, b, sheet) = two("change");
    let notices = |p: &Phone| match p.c().ok(Op::GroupNotices(Default::default())) {
        R::GroupNotices(n) => n.notices,
        r => panic!("{r:?}"),
    };
    assert!(notices(&b).is_empty(), "a new group tells nothing");
    assert!(b.c().call(Op::GroupDismiss(api::GroupDismiss { id: "AAAA".into() })).is_err());
    b.c().ok(Op::GroupDismiss(api::GroupDismiss { id: cbb_core::bytes::b64::encode(&[9; 32]) }));
    assert!(notices(&b).is_empty());
    b.c().ok(Op::GroupRootChangeSeen(Default::default()));

    let (rid, bid) = (r.id(), b.id());
    drop(r);
    let (p, st) = b.open(Open::ChangeRoot(Default::default())).unwrap();
    assert!(matches!(st.state, Some(Ps::NeedKey(_))));
    let sheet_answer = |qr: &str| {
        api::process_answer::Answer::Sheet(api::process_answer::Sheet {
            sheet: Some(api::process_answer::sheet::Sheet::Qr(qr.into())),
        })
    };
    b.answer(&p, sheet_answer(&sheet)).unwrap();
    let st = b.until(&p, 0, |s| matches!(s, Ps::Preview(_)));
    let Some(Ps::Preview(preview)) = st.state else { panic!() };
    assert!(!preview.waiting);
    assert_eq!(preview.rows.len(), 1, "every other device, with what the change does to it: {preview:?}");
    assert_eq!(preview.rows[0].device.as_ref().unwrap().id, rid);

    let leave =
        |ids: Vec<Vec<u8>>| api::process_answer::Answer::LeaveOut(api::process_answer::LeaveOut { devices: ids });
    assert!(b.answer(&p, leave(vec![bid.clone()])).is_err(), "the phone that becomes the main device stays");
    b.answer(&p, leave(vec![rid.clone()])).unwrap();
    let st = b.until(&p, st.version, |s| matches!(s, Ps::Preview(_)));
    let Some(Ps::Preview(preview)) = st.state else { panic!() };
    assert_eq!(preview.rows.iter().map(|r| r.outcome.as_str()).collect::<Vec<_>>(), ["out"]);

    let no_key = b.answer(&p, api::process_answer::Answer::Confirm(true)).unwrap_err();
    assert_eq!(no_key.code, "process/no_key", "the app makes the new main device's key once the person said yes");
    b.c().ok(Op::HostGroupKey(api::HostGroupKey { key: b.app.root.public(), offer: false }));
    b.answer(&p, api::process_answer::Answer::Confirm(true)).unwrap();
    let Ps::Done(done) = b.end(&p) else { panic!() };
    assert!(done.root_generation > 0);
    b.until_true("the phone as the main device", |b| b.c().hello().role == Role::Root as i32);

    // The main device changes the main device no more.
    let (p, _) = b.open(Open::ChangeRoot(Default::default())).unwrap();
    let again =
        b.answer(&p, sheet_answer(&sheet)).and_then(|_| b.answer(&p, api::process_answer::Answer::Confirm(true)));
    assert!(again.is_err());
}

/// Sync over the internet needs the member's tunnel (the feature `tunnel`),
/// which the iPhone's and Android's builds take.
#[cfg(feature = "tunnel")]
#[test]
fn a_phone_is_no_hub_and_the_relay_is_the_groups() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, b, _) = two("away");
    connect(&r, &b);
    let pin = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";
    // A hub is a computer, a router or a board, never a phone (D-134).
    for device in [r.id(), b.id()] {
        let serve = api::AwayServe {
            device,
            on: true,
            forwarder: "127.0.0.1:9".into(),
            forwarder_key: pin.into(),
            consent: true,
            ..Default::default()
        };
        assert!(r.c().call(Op::AwayServe(serve)).is_err());
    }

    let relays =
        |p: &Phone, list: Vec<String>, consent| p.c().call(Op::AwayRelays(api::AwayRelays { relays: list, consent }));
    assert_eq!(relays(&r, vec![format!("127.0.0.1:1 {pin}")], false).unwrap_err().code, "away/consent");
    assert!(relays(&r, vec!["127.0.0.1:1 nope".into()], true).is_err(), "not a relay's key");
    assert!(relays(&r, vec!["default".into(), format!("127.0.0.1:1 {pin}")], true).is_err(), "default goes alone");
    assert!(relays(&b, vec![format!("127.0.0.1:1 {pin}")], true).unwrap_err().code.starts_with("rights/"));

    // The main device's key renews the group's server credentials for
    // each server that needs them; a device that is no admin has no key.
    let period = |p: &Phone| {
        p.c().call(Op::HostPeriod(Default::default())).map(|r| match r {
            R::HostPeriod(x) => (x.due, x.overdue),
            r => panic!("{r:?}"),
        })
    };
    assert_eq!(period(&r).unwrap(), (false, false));
    assert!(period(&b).unwrap_err().code.starts_with("rights/"));

    // Nothing listens at the relay's address.
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let at = format!("127.0.0.1:{port}");
    let R::AwayRelays(set) = relays(&r, vec![format!("{at} {pin}")], true).unwrap() else { panic!() };
    assert_eq!(set.relays, std::slice::from_ref(&at));
    assert_eq!(period(&r).unwrap(), (false, false));

    b.c().ok(Op::AwaySet(api::AwaySet { on: true, consent: true }));
    let away = |p: &Phone| match p.c().ok(Op::AwayStatus(Default::default())) {
        R::Away(a) => a,
        r => panic!("{r:?}"),
    };
    b.until_true("the phone's try at the group's relay", |b| {
        away(b).relay.is_some_and(|e| e.endpoint == at && !e.error.is_empty())
    });
    let relay = away(&b).relay.unwrap();
    assert!(!relay.connected, "the relay does not take it");
    assert_eq!(relay.online, 0);

    // None again: the phone meets nobody at a relay.
    let R::AwayRelays(none) = relays(&r, Vec::new(), false).unwrap() else { panic!() };
    assert!(none.relays.is_empty());
    b.until_true("the phone without the relay", |b| away(b).relay.is_none());
}

#[test]
fn calls_while_the_engine_closes_answer_or_fail() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, _) = root("closing");
    let calls = std::sync::atomic::AtomicUsize::new(0);
    let started = std::sync::Barrier::new(5);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for i in 0..500 {
                    let mut c = r.c();
                    let _ = c.call(Op::ClipCurrent(Default::default()));
                    let _ = c.call(Op::DevicesList(api::DevicesList { offline: true }));
                    calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    if i == 0 {
                        started.wait();
                    }
                }
            });
        }
        started.wait();
        r.e.close();
    });
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 2000);
    assert_eq!(r.c().call(Op::ClipCurrent(Default::default())).unwrap_err().code, "engine/closed");
}

#[test]
fn a_phone_gives_its_push_vault_what_opens_a_copy() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, b, _) = two("opening");
    connect(&r, &b);
    let R::HostPushOpening(o) = b.c().ok(Op::HostPushOpening(Default::default())) else { panic!() };
    assert!(!o.sealing.is_empty(), "the sealing secrets of the epochs it holds");
    assert!(o.sealing.iter().all(|s| s.secret.len() == 32));
    assert_eq!(o.origins.len(), 2, "both devices are origins");
    assert!(o.origins.iter().all(|x| !x.key.is_empty() && !x.frozen));
    assert_eq!(o.window_ms, 300_000, "the group's lifetime of an ordinary copy");
    assert!(!o.halted && !o.too_old);
}

/// The why codes of a phone.
fn why_codes(p: &Phone) -> Vec<String> {
    let R::DevicesWhy(w) = p.c().ok(Op::DevicesWhy(Default::default())) else { panic!() };
    w.why.into_iter().map(|w| w.code).collect()
}

/// The recovery sheet's answer to a change of the main device.
fn sheet_answer(qr: &str) -> api::process_answer::Answer {
    api::process_answer::Answer::Sheet(api::process_answer::Sheet {
        sheet: Some(api::process_answer::sheet::Sheet::Qr(qr.into())),
    })
}

#[test]
fn the_main_device_leaves_by_removing_every_other_device() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, b, sheet) = two("farewell");
    connect(&r, &b);
    let refused = r.c().call(Op::GroupLeave(Default::default())).unwrap_err();
    assert_eq!((refused.code.as_str(), refused.details.as_str()), ("group/root_leaves", "Phone 1"));
    assert!(r.c().hello().in_group, "a refused leave changes nothing");

    let R::GroupLeave(left) = r.c().ok(Op::GroupLeave(api::GroupLeave { remove_all: true, wait_ms: 30_000 })) else {
        panic!()
    };
    assert_eq!((left.removed, left.reached), (vec!["Phone 1".to_string()], vec!["Phone 1".to_string()]));
    assert!(!r.c().hello().in_group && !r.has_set(), "the main device left");

    // The phone that was connected took its removal and says so; it can
    // no longer become the main device with the sheet, since its own record
    // went with the removal.
    b.until_true("the removal", |b| why_codes(b).iter().any(|c| c == "removed"));
    let (p, _) = b.open(Open::ChangeRoot(Default::default())).unwrap();
    b.c().ok(Op::HostGroupKey(api::HostGroupKey { key: b.app.root.public(), offer: false }));
    let changed =
        b.answer(&p, sheet_answer(&sheet)).and_then(|_| b.answer(&p, api::process_answer::Answer::Confirm(true)));
    let refused = changed.expect_err("a removed phone takes the group back");
    assert!(refused.message.contains("removed from the group"), "{refused:?}");
}

#[test]
fn a_device_that_missed_the_main_devices_leave_keeps_the_group_and_may_take_it_with_the_sheet() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, b, sheet) = two("missed");
    let rid = r.id();
    let R::GroupLeave(left) = r.c().ok(Op::GroupLeave(api::GroupLeave { remove_all: true, wait_ms: 1 })) else {
        panic!()
    };
    assert_eq!(left.removed, ["Phone 1"]);
    assert!(left.reached.is_empty(), "nobody was connected");
    drop(r);

    assert!(b.c().hello().in_group, "the phone that missed it keeps the group");
    let (p, _) = b.open(Open::ChangeRoot(Default::default())).unwrap();
    b.answer(&p, sheet_answer(&sheet)).unwrap();
    let st = b.until(&p, 0, |s| matches!(s, Ps::Preview(_)));
    let leave = api::process_answer::Answer::LeaveOut(api::process_answer::LeaveOut { devices: vec![rid] });
    b.answer(&p, leave).unwrap();
    b.until(&p, st.version, |s| matches!(s, Ps::Preview(_)));
    b.c().ok(Op::HostGroupKey(api::HostGroupKey { key: b.app.root.public(), offer: false }));
    b.answer(&p, api::process_answer::Answer::Confirm(true)).unwrap();
    assert!(matches!(b.end(&p), Ps::Done(_)));
    b.until_true("the phone as the main device", |b| b.c().hello().role == Role::Root as i32);
}

#[test]
fn a_member_phone_offers_its_admin_key_and_a_new_one_after_a_take_back() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, b, _) = two("offer");
    connect(&r, &b);
    let bid = b.id();
    let offers = |r: &Phone| {
        let R::DevicesList(l) = r.c().ok(Op::DevicesList(api::DevicesList { offline: true })) else { panic!() };
        l.devices.iter().find(|d| d.id == bid).is_some_and(|d| d.offers_admin)
    };
    let make = |r: &Phone| r.c().call(Op::AdminsMake(api::AdminsMake { device: bid.clone() }));
    assert!(!offers(&r), "a phone that joined without one offers no admin key");
    assert!(make(&r).is_err());

    // The app hands its admin key over as a member's: the engine offers it.
    let offer = |key: Vec<u8>| b.c().call(Op::HostGroupKey(api::HostGroupKey { key, offer: true }));
    offer(b.app.root.public()).unwrap();
    b.until_true("the offer kept on disk", |b| std::path::Path::new(&b.dir).join("admin-offer").exists());
    r.until_true("the root keeps the offer", offers);
    make(&r).unwrap();
    b.until_true("the phone an admin", |b| b.c().hello().role == Role::Admin as i32);
    assert!(!offers(&r), "an admin offers nothing");
    // An admin's key is the admin's: handing it over again offers nothing.
    offer(b.app.root.public()).unwrap();

    // One action on a device at a time (DC15): the root's state shows the
    // phone an admin before the next.
    r.until_true(
        "the root's state waits for nothing",
        |r| matches!(r.c().ok(Op::StateGet(Default::default())), R::State(s) if s.pending.is_empty()),
    );
    r.c().ok(Op::AdminsTake(api::AdminsTake { device: bid.clone() }));
    b.until_true("the phone a member again", |b| b.c().hello().role == Role::Member as i32);
    let e = offer(b.app.root.public()).unwrap_err();
    assert_eq!(e.code, "admin/taken_back", "{e:?}");
    // The app's new key signs only once its person allows it.
    let new = FileKey::new(&cbb_core::identity::new_key().unwrap()).unwrap();
    let e = offer(new.public()).unwrap_err();
    assert_eq!(e.code, "admin/locked", "{e:?}");
}

#[test]
fn a_phone_that_offers_its_admin_key_as_it_joins_is_a_member_until_the_root_makes_it_one() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, _) = root("later-root");
    let R::HostListen(_) = r.c().ok(Op::HostListen(api::HostListen { port: 0 })) else { panic!() };
    let (w, st) = r
        .open(Open::AddDevice(api::process_open::AddDevice {
            addrs: vec!["127.0.0.1".into()],
            expires_s: 0,
            ..Default::default()
        }))
        .unwrap();
    let Some(Ps::ShowCode(code)) = st.state else { panic!("no code: {st:?}") };
    // The app hands its admin key over before it joins: the joiner offers it.
    let b = Phone::new("later-phone", "Phone 1", true);
    let (j, _) = b.open(join_qr(&code.qr)).unwrap();
    assert!(matches!(b.end(&j), Ps::Done(_)));
    assert!(matches!(r.end(&w), Ps::Done(_)));
    connect(&r, &b);
    // A plain member (D-148), whose offer the root keeps.
    assert_eq!(b.c().hello().role, Role::Member as i32);
    let bid = b.id();
    let offers = |r: &Phone| {
        let R::DevicesList(l) = r.c().ok(Op::DevicesList(api::DevicesList { offline: true })) else { panic!() };
        l.devices.iter().find(|d| d.id == bid).is_some_and(|d| d.offers_admin)
    };
    r.until_true("the root keeps the offer", offers);
    r.c().ok(Op::AdminsMake(api::AdminsMake { device: bid.clone() }));
    b.until_true("the phone an admin", |b| b.c().hello().role == Role::Admin as i32);
}

/// A phone that joins by its own code (D-154) shows cbb://joiner?…, and a
/// phone of the group that scanned it opens a window for that key alone:
/// no digits and no QR code, announced under the id the code gives. The
/// joining phone's app finds that window itself (no_mdns) and hands it
/// over; the phone then joins.
#[test]
fn a_phone_joins_by_its_own_code() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, _) = root("own-code");
    let b = Phone::new("own-code-tablet", "Tablet", false);
    let own = Open::Join(api::process_open::Join {
        code: Some(api::process_open::join::Code::OwnCode(api::process_open::join::OwnCode {})),
        ..Default::default()
    });
    let (j, st) = b.open(own).unwrap();
    let Some(Ps::ShowCode(shown)) = st.state else { panic!("no own code: {st:?}") };
    assert!(shown.qr.starts_with("cbb://joiner?"), "{}", shown.qr);
    assert!(!shown.modules.is_empty() && shown.digits.is_empty());
    let link = cbb_core::join::invitation::JoinerLink::parse(&shown.qr).expect("the code reads back");
    assert_eq!(link.name, "Tablet");
    let look_for = shown.announce.expect("the app browses for the window itself").window;
    assert_eq!(look_for, cbb_core::bytes::hex(&link.id()));

    let R::HostListen(l) = r.c().ok(Op::HostListen(api::HostListen { port: 0 })) else { panic!() };
    let add = |joiner: &str| {
        r.open(Open::AddDevice(api::process_open::AddDevice {
            addrs: vec!["127.0.0.1".into()],
            joiner: joiner.into(),
            ..Default::default()
        }))
    };
    assert!(add("cbb://pair?x").is_err(), "a window's code is no joiner's code");
    let (w, st) = add(&shown.qr).unwrap();
    let Some(Ps::ShowCode(code)) = st.state else { panic!("no window: {st:?}") };
    assert!(code.qr.is_empty() && code.digits.is_empty() && code.modules.is_empty(), "{code:?}");
    let a = code.announce.expect("the phone announces the window itself");
    assert_eq!(a.window, look_for, "the window goes by the code's id");

    // What the joining phone's app found by its own browsing.
    let found = |fingerprint: &str| {
        b.answer(
            &j,
            api::process_answer::Answer::Found(api::process_answer::Found {
                addrs: vec![format!("127.0.0.1:{}", l.port)],
                fingerprint: fingerprint.into(),
            }),
        )
    };
    assert!(found("not hex").is_err());
    found(&a.fingerprint).unwrap();
    let e = b.end(&j);
    assert!(matches!(e, Ps::Done(_)), "{e:?}");
    assert!(matches!(r.end(&w), Ps::Done(_)));
    assert_eq!(r.names(), ["Root phone", "Tablet"]);
}

#[test]
fn a_phone_in_no_group_restores_the_group_with_the_recovery_key() {
    let _calm = crate::guard::no_panics_on_purpose();
    let (r, sheet) = root("restore-root");
    let R::HostListen(l) = r.c().ok(Op::HostListen(api::HostListen { port: 0 })) else { panic!() };
    let c = Phone::new("restore-new", "New phone", true);
    assert!(!c.has_set());
    let (p, st) = c.open(Open::ChangeRoot(Default::default())).unwrap();
    assert!(matches!(st.state, Some(Ps::NeedKey(_))));
    c.answer(&p, sheet_answer(&sheet)).unwrap();
    // A host that browses itself is asked for the group's devices.
    let st = c.until(&p, 0, |s| matches!(s, Ps::Connecting(x) if x.browse.is_some()));
    let Some(Ps::Connecting(conn)) = st.state else { panic!() };
    assert_eq!(conn.browse.unwrap().group.len(), 16, "the sheet's QR code names the group");
    let found = api::process_answer::Answer::Found(api::process_answer::Found {
        addrs: vec![format!("127.0.0.1:{}", l.port)],
        fingerprint: String::new(),
    });
    c.answer(&p, found).unwrap();
    let Ps::Done(done) = c.end(&p) else { panic!() };
    assert!(c.has_set());
    let me = done.device.unwrap().id;
    c.until_true("the new phone as the main device", |c| c.c().hello().role == Role::Root as i32);
    r.until_true("the old main device learns of the change", |r| {
        let R::DevicesList(l) = r.c().ok(Op::DevicesList(api::DevicesList { offline: true })) else { panic!() };
        l.devices.iter().any(|d| d.id == me)
    });
}
