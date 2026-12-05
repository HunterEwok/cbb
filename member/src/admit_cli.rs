// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The command line's admitting commands, as the Go cbb's (cmd/cbb): cbb
//! pair on the group's root or an admin, which opens a pairing window, and
//! cbb invite, a remote invitation
//! the admin confirms here.

use std::io::{BufRead, Read, Write};

use crate::cli::usage;
use crate::control::{self, Header, Message, Reader};
use crate::error::{Context, Error, Result};
use crate::sys::UnixStream;
use crate::{Global, check, flag, open, request};

/// The longest line cbb pair -code reads: a window's QR code text, with
/// its addresses, ID and key, with room to spare.
const MAX_QR_TEXT: usize = 1024;

/// How long an invitation is valid by default, and at most, as the
/// service keeps it (`crate::inviter`).
const INVITE_LIFETIME_MS: i64 = 3_600_000;
const INVITE_MAX_MS: i64 = 24 * 3_600_000;

/// The file cbb invite writes by default.
const INVITE_FILE: &str = "cbb.cbbinvite";

/// A request on its own connection, for the operations that answer more
/// than once: the writer, the reader and the first answer.
pub(crate) fn stream(g: &Global, mut h: Header) -> Result<(UnixStream, Reader<UnixStream>, Message)> {
    let conn = open(g, &mut h, &[])?;
    let mut w = conn.try_clone().context(tr!("cannot reach the service"))?;
    control::write(&mut w, &Message::new(h, Vec::new()))?;
    let mut r = Reader::new(conn);
    let first = check(next(&mut r)?)?;
    Ok((w, r, first))
}

/// The service's next message on r.
pub(crate) fn next(r: &mut Reader<UnixStream>) -> Result<Message> {
    r.read()?.ok_or_else(|| Error::msg(tr!("the service closed the connection")))
}

/// A line from standard input, at most max bytes, without its line ending.
fn read_line(max: usize) -> Result<String> {
    let mut line = String::new();
    std::io::stdin().lock().take(max as u64 + 1).read_line(&mut line).context(tr!("cannot read standard input"))?;
    if line.len() > max {
        return Err(Error::msg(tr!("the input is longer than {} bytes", max)));
    }
    Ok(line.trim_end_matches(['\r', '\n']).to_string())
}

/// Whether standard input is a terminal, where a prompt helps.
fn interactive() -> bool {
    use std::io::IsTerminal;
    std::io::stdin().is_terminal()
}

/// cbb pair in a group, on its root or an admin: a window opens for a new
/// device; -admin, on the root, makes the phone that joins an admin; -app
/// FILE writes the window into an app's file instead of the terminal. -qr
/// admitted a device that waited for the group to dial it, which is gone
/// on 0.6 (D-119).
pub(crate) fn pair(g: &Global, args: &[String]) -> Result<()> {
    let (mut admins, mut app) = (false, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("admin") => admins = true,
            Some("app") => app = Some(it.next().cloned().ok_or_else(|| usage(pair_usage()))?),
            Some("qr") => return Err(Error::msg(crate::service::on_live::LISTENING_JOINER_GONE)),
            _ => return Err(usage(pair_usage())),
        }
    }
    match app {
        Some(app) => window_app(g, admins, &app),
        None => window(g, admins),
    }
}

/// What cbb pair takes, as Go's pairUsage.
pub(crate) fn pair_usage() -> &'static str {
    tr!("cbb pair [-admin] [-app FILE]   in a group, on its root or an admin: open a pairing
                                window with six digits and a QR code; -admin, on the root,
                                makes the phone that joins an admin; -app writes the window
                                into an app's FILE
       cbb pair -code [address:port]   in no group: join a pairing window by its six digits
       cbb pair -invite FILE [-app FILE]   in no group: join from afar with an invitation;
                                -app writes the key fingerprint into an app's FILE")
}

/// Opens a pairing window and waits for the device that joins with its
/// code.
fn window(g: &Global, admins: bool) -> Result<()> {
    let (_w, mut r, m) = stream(g, Header { op: "pair".into(), admins, ..Default::default() })?;
    if m.header.kind != HOME_WINDOW {
        return Err(Error::msg(no_home_window()));
    }
    if admins {
        println!(
            "{}",
            tr!(
                "The phone that joins with this code becomes an admin of the group. It may then\nadd, remove and renew devices, freeze other admins and choose the hub. Give\nthe code only to your own phone."
            )
        );
        println!();
    }
    home_window(g, &mut r, &m)
}

/// Why a window that is not of 0.6 opens nothing.
fn no_home_window() -> &'static str {
    tr!("the service opened no pairing window of a group of 0.6")
}

/// cbb pair -app FILE: the window as one line of JSON in the app's own
/// file (code, the six digits; qr, the QR code's text; address; expires,
/// its seconds), rewritten with refused when a device fails and done and
/// name when one joins. Removing the file closes the window.
fn window_app(g: &Global, admins: bool, app: &str) -> Result<()> {
    let out = std::sync::Mutex::new(crate::open_app_file(app)?);
    let (_w, mut r, m) = stream(g, Header { op: "pair".into(), admins, ..Default::default() })?;
    if m.header.kind != HOME_WINDOW {
        return Err(Error::msg(no_home_window()));
    }
    let base = serde_json::json!({
        "code": m.header.code,
        "qr": m.header.invite,
        "address": m.header.address,
        "expires": m.header.expires,
    });
    let write = |extra: serde_json::Value| -> Result<()> {
        let mut line = base.clone();
        if let (Some(o), Some(e)) = (line.as_object_mut(), extra.as_object()) {
            o.extend(e.clone());
        }
        let mut f = out.lock().unwrap_or_else(|e| e.into_inner());
        f.set_len(0)
            .and_then(|_| std::io::Seek::rewind(&mut *f))
            .and_then(|_| f.write_all(format!("{line}\n").as_bytes()))
            .and_then(|_| f.sync_all())
            .context(tr!("cannot write the pairing window"))
    };
    write(serde_json::json!({}))?;
    crate::watch_app_file(app.to_string());
    loop {
        let m = check(next(&mut r)?)?;
        if m.header.done {
            return write(serde_json::json!({"done": true, "name": m.header.name}));
        }
        if m.header.refused {
            write(serde_json::json!({"refused": m.header.detail}))?;
        }
    }
}

/// The kind of the answer that opens a home window of a group of 0.6.
pub(crate) const HOME_WINDOW: &str = "home-window";

/// A home window of a group of 0.6 (docs/protocol.md, "Pairing in 0.6"):
/// its six digits and its QR code, which carries them for a phone; each
/// device that fails is told here, and the third failure closes the
/// window.
fn home_window(g: &Global, r: &mut Reader<UnixStream>, m: &Message) -> Result<()> {
    let code = &m.header.code;
    let (a, b) = code.split_at(3.min(code.len()));
    println!("{}", tr!("Pairing code: {} {}\n", a, b));
    if !m.header.invite.is_empty() && !m.header.address.is_empty() {
        print!("{}", crate::qr(&m.header.invite));
        println!("{}", tr!("\nOn a phone, scan this QR code in the app."));
    }
    println!("{}", tr!("On the new computer run cbb pair -code and type the code."));
    // Six digits name no window: without mDNS the new computer finds the
    // window by its QR code's text, which carries its addresses, ID and
    // key (cbb pair -code ADDRESS dials another address for it).
    match (m.header.address.is_empty(), m.header.invite.is_empty()) {
        (false, false) => {
            println!(
                "{}",
                tr!(
                    "If it cannot find this one: cbb pair -code {}, and type this line instead of the code:",
                    m.header.address
                )
            );
            println!("  {}", m.header.invite);
        }
        (true, false) => {
            println!("{}", tr!("If it cannot find this one, type this line instead of the code:"));
            println!("  {}", m.header.invite);
        }
        (false, true) => println!("{}", tr!("If it cannot find this one: cbb pair -code {}", m.header.address)),
        (true, true) => {}
    }
    println!("{}", tr!("\nWaiting up to {} minutes. Press Ctrl+C to cancel.", m.header.expires / 60));
    loop {
        std::io::stdout().flush().ok();
        let m = check(next(r)?)?;
        if m.header.done {
            println!("{}", tr!("{} joined the group.", m.header.name));
            admin_hint(g);
            return Ok(());
        }
        if m.header.refused {
            println!("{}", tr!("A device did not pair: {}", crate::l10n::translate(&m.header.detail)));
            println!("{}", tr!("The window stays open; a wrong code spends one of three tries."));
        }
    }
}

/// The six digits a home window shows (spaces dropped), or its QR code's
/// text, from standard input, with a prompt on a terminal.
pub(crate) fn window_code() -> Result<cbb_core::secret::Zeroizing<String>> {
    if interactive() {
        print!("{}", tr!("The six digits the pairing window shows (or its QR code's text): "));
        std::io::stdout().flush().ok();
    }
    let line = cbb_core::secret::Zeroizing::new(read_line(MAX_QR_TEXT)?);
    let text = line.trim();
    if text.starts_with(cbb_core::join::invitation::WINDOW_PREFIX) {
        return Ok(cbb_core::secret::Zeroizing::new(text.to_string()));
    }
    let digits: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if cbb_core::join::invitation::home_secret(&digits).is_none() {
        return Err(Error::msg(tr!(
            "type the six digits the pairing window shows (cbb pair on the group's root or an admin), or its QR code's text"
        )));
    }
    Ok(cbb_core::secret::Zeroizing::new(digits))
}

/// Suggests a second admin when this computer, the root, is the group's
/// only one, as Go's adminHint.
fn admin_hint(g: &Global) {
    let Ok(m) = request(g, &Message::new(Header { op: "devices".into(), ..Default::default() }, Vec::new())) else {
        return;
    };
    let devs = &m.header.devices;
    if devs.iter().any(|d| d.admin && !d.root) || !devs.iter().any(|d| d.this && d.root) {
        return;
    }
    println!(
        "{}",
        tr!(
            "This computer is the group's only admin. Make another computer one with cbb admin NAME,\nso that the group can still admit and remove devices if this one is lost; a new root\ncomes only from the recovery key (cbb recovery)."
        )
    );
}

/// cbb invite: a remote invitation as a QR code and in a file, valid for a
/// while, and the confirmation here of the device that uses it. On an
/// admin that is not the hub it goes through a hub, the first connected
/// one or -hub's.
pub(crate) fn invite(g: &Global, args: &[String]) -> Result<()> {
    fn use_text() -> &'static str {
        tr!(
            "cbb invite [-phone] [-for DURATION] [-o FILE | -app FILE -answers FILE] [-hub DEVICE]   (valid for up to 24h)"
        )
    }
    let (mut valid, mut out, mut hub) = (INVITE_LIFETIME_MS, INVITE_FILE.to_string(), String::new());
    let mut phone = false;
    let (mut app, mut answers) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("for") => {
                valid = it.next().and_then(|d| crate::go_duration_ms(d)).ok_or_else(|| usage(use_text()))?;
            }
            Some("o") => out = it.next().cloned().ok_or_else(|| usage(use_text()))?,
            Some("hub") => hub = it.next().cloned().ok_or_else(|| usage(use_text()))?,
            Some("phone") => phone = true,
            Some("app") => app = Some(it.next().cloned().ok_or_else(|| usage(use_text()))?),
            Some("answers") => answers = Some(it.next().cloned().ok_or_else(|| usage(use_text()))?),
            _ => return Err(usage(use_text())),
        }
    }
    if valid <= 0 || valid > INVITE_MAX_MS || app.is_some() != answers.is_some() {
        return Err(usage(use_text()));
    }
    // A group of 0.6 invites a computer, or with -phone a phone.
    let kind = if phone { "phone".to_string() } else { String::new() };
    let h = Header { op: "invite".into(), expires: valid / 1000, device: hub, kind, ..Default::default() };
    if let (Some(app), Some(answers)) = (app, answers) {
        return invite_app(g, h, &app, &answers);
    }
    let (mut w, mut r, m) = stream(g, h)?;
    // The file is a secret until it is used: only its owner reads it, and
    // it never replaces another file.
    write_new(&out, &format!("{}\n", m.header.invite)).context(tr!("writing the invitation"))?;
    let _remove = Removed(out.clone());
    on_interrupt(&out);
    // The date as the numbers say it in every language (2026-12-03 14:05).
    let until = crate::cli::local_minute(crate::uptime::wall_ms() + m.header.expires * 1000);
    println!("{}", tr!("The invitation is valid until {}.\n", until));
    // A group of 0.6 invites one kind of device: a computer, or a phone.
    let only = m.header.invite.starts_with(cbb_core::join::invitation::PREFIX);
    if !only || phone {
        println!("{}", tr!("On a new phone, open the CBB app, tap Join with an invitation and scan this:\n"));
        print!("{}", crate::qr(&m.header.invite));
    }
    if !only || !phone {
        println!("{}", tr!("\nSend it in the file {}. On the new computer run:", out));
        println!("\n  cbb pair -invite {out}\n");
    }
    println!(
        "{}",
        tr!(
            "Pass the code or the file only through a channel you trust: until it is used,\nwhoever has it can ask to join.\nYou confirm the device here before it is admitted. Keep this running; Ctrl+C\ncancels the invitation, and the file is deleted when it ends."
        )
    );
    loop {
        std::io::stdout().flush().ok();
        let m = check(next(&mut r)?)?;
        if m.header.done {
            println!("{}", tr!("{} joined the group.", m.header.name));
            return Ok(());
        }
        if m.header.refused {
            println!(
                "{}",
                tr!(
                    "\nA device tried the invitation and was not admitted: {}",
                    crate::l10n::translate(&m.header.detail)
                )
            );
            println!("{}", tr!("The invitation stays open for another attempt."));
            continue;
        }
        let Some(j) = m.header.joining else { continue };
        println!(
            "{}",
            tr!("\n{} ({}, device {}) used the invitation.", j.name, crate::status_text::os_name(&j.os), j.id)
        );
        println!("{}", tr!("Its key fingerprint:  {}", j.fingerprint.get(..23).unwrap_or(&j.fingerprint)));
        println!("{}", tr!("The new device shows its fingerprint too; admit it only if they are the same."));
        print!("{}", tr!("Admit it? Type yes to admit: "));
        std::io::stdout().flush().ok();
        let yes = read_line(256).is_ok_and(|l| l.trim().eq_ignore_ascii_case("yes"));
        control::write(
            &mut w,
            &Message::new(
                Header { op: "answer".into(), consent: yes, device: j.id.clone(), ..Default::default() },
                Vec::new(),
            ),
        )?;
        if !yes {
            println!("{}", tr!("Not admitted. The invitation stays open for another attempt."));
        }
    }
}

/// cbb invite -app: the desktop apps' invitation, as cbb runs as the
/// administrator for them. The app makes both files; cbb writes the
/// invitation's state into app, one line of JSON each time it changes
/// ({"invite","expires"}, with "joining" {"name","os","id","fingerprint"}
/// while it asks, and "done" with "name" at the end), and reads the user's
/// answers, a line of yes or no each, from answers. Removing app cancels.
fn invite_app(g: &Global, h: Header, app: &str, answers: &str) -> Result<()> {
    let out = std::sync::Mutex::new(crate::open_app_file(app)?);
    // Opened now, as app is, so that no link put in its place later counts.
    let mut answers = crate::open_app_file_read(answers)?;
    let (mut w, mut r, m) = stream(g, h)?;
    let (text, expires) = (m.header.invite.clone(), m.header.expires);
    let write = |extra: serde_json::Value| -> Result<()> {
        let mut line = serde_json::json!({"invite": text, "expires": expires});
        if let (Some(o), Some(e)) = (line.as_object_mut(), extra.as_object()) {
            o.extend(e.clone());
        }
        let mut f = out.lock().unwrap_or_else(|e| e.into_inner());
        f.set_len(0)
            .and_then(|_| std::io::Seek::rewind(&mut *f))
            .and_then(|_| f.write_all(format!("{line}\n").as_bytes()))
            .and_then(|_| f.sync_all())
            .context(tr!("cannot write the invitation"))
    };
    write(serde_json::json!({}))?;
    crate::watch_app_file(app.to_string());
    let mut used = 0;
    loop {
        let m = check(next(&mut r)?)?;
        if m.header.done {
            write(serde_json::json!({"done": true, "name": m.header.name}))?;
            return Ok(());
        }
        let Some(j) = m.header.joining else { continue };
        write(serde_json::json!({"joining": {"name": j.name, "os": j.os, "id": j.id, "fingerprint": j.fingerprint}}))?;
        let yes = next_answer(&mut answers, &mut used)?;
        control::write(
            &mut w,
            &Message::new(
                Header { op: "answer".into(), consent: yes, device: j.id.clone(), ..Default::default() },
                Vec::new(),
            ),
        )?;
        write(serde_json::json!({}))?;
    }
}

/// The app's next answer in its answers file, the line after the used
/// ones: waits for it as long as the service waits for the user.
fn next_answer(f: &mut std::fs::File, used: &mut usize) -> Result<bool> {
    let until = std::time::Instant::now() + crate::pair::CONFIRM_WAIT + std::time::Duration::from_secs(10);
    loop {
        let mut all = String::new();
        std::io::Seek::rewind(f).context(tr!("cannot read the answers"))?;
        Read::by_ref(f).take(64 * 1024).read_to_string(&mut all).context(tr!("cannot read the answers"))?;
        // A line counts once it is whole: a later one, or the newline, ends it.
        if let Some(line) = all.lines().nth(*used)
            && (all.ends_with('\n') || all.lines().count() > *used + 1)
        {
            *used += 1;
            return Ok(line.trim().eq_ignore_ascii_case("yes"));
        }
        if std::time::Instant::now() > until {
            *used = all.lines().count();
            return Ok(false);
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

/// Writes a new file only its owner reads; an existing one stays.
fn write_new(path: &str, text: &str) -> std::io::Result<()> {
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(path)?;
    // On Windows the file would take its folder's access list: it is
    // narrowed to its owner before the invitation goes in.
    #[cfg(windows)]
    if let Err(e) = crate::sys::owner_only(std::path::Path::new(path)) {
        drop(f);
        let _ = std::fs::remove_file(path);
        return Err(std::io::Error::other(e.for_log()));
    }
    f.write_all(text.as_bytes())?;
    f.sync_all()
}

/// Removes the invitation's file when cbb invite ends.
struct Removed(String);

impl Drop for Removed {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// The invitation's file, for Ctrl+C.
static INVITATION: std::sync::OnceLock<std::ffi::CString> = std::sync::OnceLock::new();

/// What Ctrl+C says once it cancelled the invitation, in the user's
/// language, set before the handler is: a handler only reads it.
static CANCELLED: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();

/// Has Ctrl+C, or a stop, delete the invitation's file at path before the
/// process ends: the invitation goes with the connection.
fn on_interrupt(path: &str) {
    let Ok(c) = std::ffi::CString::new(path) else { return };
    if INVITATION.set(c).is_err() {
        return;
    }
    let _ = CANCELLED.set(tr!("\nThe invitation is cancelled and its file deleted.\n"));
    #[cfg(unix)]
    {
        extern "C" fn cancel(_: libc::c_int) {
            // Only what is safe in a signal handler.
            unsafe {
                if let Some(p) = INVITATION.get() {
                    libc::unlink(p.as_ptr());
                }
                if let Some(t) = CANCELLED.get() {
                    libc::write(1, t.as_ptr().cast(), t.len());
                }
                libc::_exit(130);
            }
        }
        unsafe {
            libc::signal(libc::SIGINT, cancel as *const () as libc::sighandler_t);
            libc::signal(libc::SIGTERM, cancel as *const () as libc::sighandler_t);
        }
    }
    #[cfg(windows)]
    {
        unsafe extern "system" fn cancel(_: u32) -> windows_sys::core::BOOL {
            if let Some(p) = INVITATION.get() {
                let _ = std::fs::remove_file(p.to_string_lossy().as_ref());
            }
            if let Some(t) = CANCELLED.get() {
                let _ = std::io::stdout().write_all(t.as_bytes());
            }
            std::process::exit(130);
        }
        unsafe {
            windows_sys::Win32::System::Console::SetConsoleCtrlHandler(Some(cancel), 1);
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// cbb invite takes a lifetime of up to 24h and -app only with
    /// -answers (docs/reference/cli.md), before it asks the service.
    #[test]
    fn invite_refuses_what_its_usage_does_not_take() {
        let dir = std::env::temp_dir().join(format!("cbb-invite-usage-{}", std::process::id()));
        let g = Global::at(dir.clone(), dir.join("gone").join("cbb.sock"));
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for args in [
            &["-for", "25h"][..],
            &["-for", "0s"],
            &["-for", "soon"],
            &["-for"],
            &["-app", "a.json"],
            &["-answers", "b.txt"],
            &["-o"],
            &["-hub"],
            &["-other"],
        ] {
            let e = invite(&g, &a(args)).unwrap_err();
            assert!(crate::cli::is_usage(&e), "{args:?}: {e}");
        }
    }

    /// cbb invite -app, for the desktop apps: the invitation's state goes
    /// into the app's file as a line of JSON each time it changes, the
    /// user's answers come from the answers file, and done names the
    /// device that joined.
    #[test]
    fn invite_for_an_app_writes_its_state_and_reads_its_answers() {
        use std::os::unix::net::UnixListener;
        let dir = std::env::temp_dir().join(format!("cbb-invite-app-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let g = Global::at(dir.clone(), dir.join("cbb.sock"));
        let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::<Header>::new()));
        for path in [g.socket.clone(), control::admin_socket(&g.socket)] {
            let ln = UnixListener::bind(&path).unwrap();
            let asked = asked.clone();
            std::thread::spawn(move || {
                for c in ln.incoming() {
                    let Ok(mut c) = c else { return };
                    let mut r = Reader::new(c.try_clone().unwrap());
                    let Ok(Some(m)) = r.read() else { continue };
                    asked.lock().unwrap().push(m.header.clone());
                    let h = Header::default;
                    let invite = Header { invite: "cbb://join#abc".into(), expires: 600, ..h() };
                    let _ = control::write(&mut c, &control::partial(invite));
                    let joining = control::Joining {
                        id: "ab12".into(),
                        name: "laptop".into(),
                        os: "linux".into(),
                        fingerprint: "AAAA BBBB".into(),
                    };
                    let _ = control::write(&mut c, &control::partial(Header { joining: Some(joining), ..h() }));
                    // The answer comes before the service goes on.
                    if let Ok(Some(a)) = r.read() {
                        asked.lock().unwrap().push(a.header.clone());
                    }
                    let _ = control::write(
                        &mut c,
                        &control::reply(Header { done: true, name: "laptop".into(), ..h() }, Vec::new()),
                    );
                }
            });
        }
        // The app's files stay: removing the state file cancels.
        let app = std::env::temp_dir().join(format!("cbb-invite-app-{}.json", std::process::id()));
        let answers = std::env::temp_dir().join(format!("cbb-invite-answers-{}.txt", std::process::id()));
        std::fs::write(&app, "").unwrap();
        std::fs::write(&answers, "yes\n").unwrap();
        let s = |p: &std::path::Path| p.to_string_lossy().into_owned();
        let args: Vec<String> = ["-phone", "-for", "10m", "-hub", "mac", "-app", &s(&app), "-answers", &s(&answers)]
            .map(String::from)
            .into();
        invite(&g, &args).unwrap();

        let asked = asked.lock().unwrap();
        let (h, a) = (&asked[0], &asked[1]);
        assert_eq!((h.op.as_str(), h.expires, h.device.as_str(), h.kind.as_str()), ("invite", 600, "mac", "phone"));
        assert_eq!((a.op.as_str(), a.consent, a.device.as_str()), ("answer", true, "ab12"));
        let last: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&app).unwrap()).unwrap();
        assert_eq!(
            last,
            serde_json::json!({ "invite": "cbb://join#abc", "expires": 600, "done": true, "name": "laptop" })
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// cbb pair's usage names each way docs/reference/cli.md gives it.
    /// cbb pair takes -admin and -app FILE only, and a service that opens
    /// no window of 0.6 opens nothing, in the terminal or for an app.
    #[test]
    fn pair_needs_a_window_of_the_group() {
        let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = asked.clone();
        let g = crate::tests::fake_service("pair-window", move |m| {
            seen.lock().unwrap().push(m.header.admins);
            vec![control::reply(Header { kind: "other".into(), ..Default::default() }, Vec::new())]
        });
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for args in [a(&["-code"]), a(&["-app"]), a(&["pi"])] {
            assert!(pair(&g, &args).as_ref().is_err_and(crate::cli::is_usage), "{args:?}");
        }
        assert!(asked.lock().unwrap().is_empty());
        // The app makes its file; cbb only writes into it.
        let file = g.state.join("window.json");
        std::fs::write(&file, "").unwrap();
        for args in [a(&["-admin"]), a(&[]), a(&["-app", file.to_str().unwrap()])] {
            let err = pair(&g, &args).unwrap_err().to_string();
            assert!(err.contains("no pairing window of a group of 0.6"), "{args:?}: {err}");
        }
        assert_eq!(*asked.lock().unwrap(), [true, false, false]);
        std::fs::remove_dir_all(&g.state).unwrap();
    }

    #[test]
    fn pair_usage_names_each_way() {
        let u = pair_usage();
        for want in
            ["cbb pair [-admin] [-app FILE]", "cbb pair -code [address:port]", "cbb pair -invite FILE [-app FILE]"]
        {
            assert!(u.contains(want), "{want}: {u}");
        }
    }
}
