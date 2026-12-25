// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The program cbb-mailbox: its few words and its life. What it may hold is in
//! its settings file ([`crate::settings`]).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cbb_core::bytes::hex;
use cbb_core::error::{Error, Result, Wrap};

use crate::boxes::Openers;
use crate::clock::System;
use crate::server::{Config, Front, Server};
use crate::settings::{EXAMPLE, Settings};
use crate::tls::Tls;

/// Where the settings are unless the command line says it.
const SETTINGS: &str = "/etc/cbb-mailbox.conf";

const USAGE: &str = "\
cbb-mailbox is the server with mailboxes of cbb.

  cbb-mailbox [-settings FILE]            serve
  cbb-mailbox show-key [-settings FILE]   print the server's key
  cbb-mailbox example                     print a settings file with every
                                          setting, its default and what it does
  cbb-mailbox version

The settings are in /etc/cbb-mailbox.conf unless -settings names another file.
The server reads them when it starts, and does not start with a line that it
does not take.
CBB_DEBUG=1 shows the details of errors and logs each request; 0 does not.
";

/// Whether the details show: as the variable CBB_DEBUG says, else as the
/// build.
pub fn debug(var: Option<&str>) -> bool {
    match var {
        Some("1") => true,
        Some("0") => false,
        _ => cfg!(debug_assertions),
    }
}

/// The file that the rest of the command line names.
fn file(args: &[String]) -> Result<PathBuf> {
    match args {
        [] => Ok(SETTINGS.into()),
        [flag, file] if flag == "-settings" => Ok(file.into()),
        [one] if one == "-settings" => Err(Error::msg(cbb_core::en!("{} needs a value", one))),
        [one, ..] => Err(Error::msg(cbb_core::en!("unknown argument {}; see cbb-mailbox -h", one))),
    }
}

/// The settings with their folder.
fn settings(file: &Path, state_dir: Option<String>) -> Result<(Settings, PathBuf)> {
    let s = Settings::read(file)?;
    let system = || state_dir.filter(|d| !d.is_empty()).unwrap_or_else(|| "/var/lib/cbb-mailbox".into()).into();
    let dir = s.folder.clone().unwrap_or_else(system);
    Ok((s, dir))
}

fn serve(s: Settings, dir: PathBuf, debug: bool, stop: impl FnOnce(&Server) + Send + 'static) -> Result<()> {
    if s.tiers.is_empty() {
        return Err(Error::msg(cbb_core::en!(
            "the settings have no tier, so nobody could open a mailbox: [tier 0] is for whoever has no pass"
        )));
    }
    let server = Arc::new(Server::start(Config {
        listen: s.listen,
        dir,
        front: s.front,
        openers: Openers::Anyone,
        tiers: s.tiers,
        totals: s.totals,
        times: s.times,
        debug,
        clock: Arc::new(System),
        log: Arc::new(|s| eprintln!("{s}")),
    })?);
    let s = server.clone();
    std::thread::spawn(move || {
        stop(&s);
        s.stop();
    });
    let r = server.wait().map_or(Ok(()), Err);
    server.stop();
    r
}

/// Runs the program and returns its exit status.
pub fn command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    run(
        args,
        std::env::var("STATE_DIRECTORY").ok(),
        std::env::var("CBB_DEBUG").ok(),
        |_| crate::sys::wait_for_stop(),
        out,
        err,
    )
}

fn run(
    args: &[String],
    state_dir: Option<String>,
    debug_var: Option<String>,
    stop: impl FnOnce(&Server) + Send + 'static,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    match args.first().map(String::as_str) {
        Some("version" | "-version" | "--version") => {
            let _ = writeln!(out, "cbb-mailbox {}", version());
            return 0;
        }
        Some("-h" | "-help" | "--help" | "help") => {
            let _ = write!(out, "{USAGE}");
            return 0;
        }
        Some("example") => {
            let _ = write!(out, "{EXAMPLE}");
            return 0;
        }
        _ => {}
    }
    let debug = debug(debug_var.as_deref());
    // The standard error is this program's log, so the cause is there in a
    // release too: whoever reads it runs the server.
    let mut tell = |e: Error| {
        let _ = writeln!(err, "cbb-mailbox: {}", e.for_log());
    };
    let show = args.first().is_some_and(|a| a == "show-key");
    let read = file(args.get(usize::from(show)..).unwrap_or_default()).and_then(|f| settings(&f, state_dir));
    let (s, dir) = match read {
        Ok(read) => read,
        Err(e) => {
            tell(e);
            return 2;
        }
    };
    let done = if show { show_key(&s, &dir).map(|k| drop(writeln!(out, "{k}"))) } else { serve(s, dir, debug, stop) };
    match done {
        Ok(()) => 0,
        Err(e) => {
            tell(e);
            1
        }
    }
}

/// The key of the server, which is made if there is none yet.
fn show_key(s: &Settings, dir: &Path) -> Result<String> {
    let Front::Tls(keys) = &s.front else {
        return Err(Error::msg(cbb_core::en!("behind a web server the server has no key of its own")));
    };
    crate::disk::private_dir(dir).map_err(|e| Error::with(cbb_core::en!("cannot make {}", dir.display()), e))?;
    Ok(hex(&Tls::load(keys.clone(), dir).wrap(cbb_core::en!("cannot show the server's key"))?.key()))
}

/// The version of the release that built it, as the other programs say it.
fn version() -> &'static str {
    option_env!("CBB_VERSION").unwrap_or("dev")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disk::tests::Folder;

    /// A folder for the server, and beside it a settings file with these
    /// lines.
    struct Place(Folder, PathBuf);

    impl Place {
        fn new(lines: &str) -> Place {
            let f = Folder::new();
            let file = f.0.with_extension("conf");
            std::fs::write(&file, lines).unwrap();
            Place(f, file)
        }

        fn says(&self, words: &str, debug: &str) -> (i32, String, String) {
            self.says_until(words, debug, |_| {})
        }

        /// Runs the program; the word FILE stands for the settings file.
        fn says_until(
            &self,
            words: &str,
            debug: &str,
            stop: impl FnOnce(&Server) + Send + 'static,
        ) -> (i32, String, String) {
            let file = self.1.display().to_string();
            let args: Vec<_> = words.split_whitespace().map(|w| w.replace("FILE", &file)).collect();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let state = Some(self.0.0.display().to_string());
            let status = run(&args, state, Some(debug.into()), stop, &mut out, &mut err);
            (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.1);
        }
    }

    const SOME: &str = "listen = 127.0.0.1:0\n[tier 0]\n";

    #[test]
    fn a_wrong_line_is_refused() {
        let p = Place::new(SOME);
        for bad in ["serve", "-settings", "-settings FILE more", "-tier 0", "show-key -dir x", "-settings FILE.not"] {
            let (status, out, err) = p.says(bad, "0");
            assert_eq!((status, out.as_str()), (2, ""), "{bad}");
            assert!(err.starts_with("cbb-mailbox: "), "{bad}: {err}");
        }
        // One in the file, by its number, in a release too.
        let p = Place::new(&format!("{SOME}packets = 1000\n"));
        let (status, out, err) = p.says("-settings FILE", "0");
        assert_eq!((status, out.as_str()), (2, ""));
        let why = "line 3: tier 0: packets: it is from 1 to 128";
        assert_eq!(err, format!("cbb-mailbox: {}, {why}\n", p.1.display()));
        // Without a tier it could serve nobody.
        let none = Place::new("listen = 127.0.0.1:0");
        let (status, _, err) = none.says("-settings FILE", "0");
        assert!(status == 1 && err.contains("the settings have no tier"), "{err}");
        assert!(!p.0.0.exists() && !none.0.0.exists(), "nothing was made");
    }

    #[test]
    fn it_serves_until_it_is_stopped() {
        let p = Place::new(SOME);
        assert_eq!(p.says("-settings FILE", "0"), (0, String::new(), String::new()));
        let (status, key, _) = p.says("show-key -settings FILE", "0");
        assert_eq!((status, key.trim().len()), (0, 64));
        assert_eq!(p.says("show-key -settings FILE", "0").1, key);
        std::fs::write(&p.1, "client-header = X").unwrap();
        assert_eq!(p.says("show-key -settings FILE", "0").0, 1);
        // The folder that the file names goes before the system's.
        let other = Folder::new();
        std::fs::write(&p.1, format!("folder = {}", other.0.display())).unwrap();
        assert_ne!(p.says("show-key -settings FILE", "0").1, key);
        assert!(other.0.exists());
    }

    /// The log has the message and the cause, in a release too.
    #[test]
    fn a_failed_start_says_why() {
        let p = Place::new(SOME);
        std::fs::write(&p.0.0, b"a file where the folder should be").unwrap();
        for debug in ["1", "0"] {
            let (status, _, err) = p.says("-settings FILE", debug);
            assert_eq!(status, 1);
            assert!(err.contains("cannot make the folder") && err.contains("os error"), "{err}");
        }
        std::fs::remove_file(&p.0.0).unwrap();
        assert_eq!((debug(None), debug(Some("x"))), (cfg!(debug_assertions), cfg!(debug_assertions)));
    }

    /// A server that ends by an error of its own says the cause in both
    /// modes: a new start with CBB_DEBUG=1 would not bring the error back.
    #[test]
    fn an_end_by_an_error_says_why() {
        for debug in ["1", "0"] {
            let (status, _, err) = Place::new(SOME).says_until("-settings FILE", debug, |s| {
                assert!(!s.accept_from(|| Err(std::io::Error::other("the listener is gone"))));
            });
            assert_eq!(status, 1);
            assert!(err.contains("cannot accept connections any more: the listener is gone"), "{err}");
        }
    }

    #[test]
    fn it_says_its_version_and_its_words() {
        let p = Place::new(SOME);
        for asks in ["version", "--version"] {
            assert_eq!(p.says(asks, "0"), (0, format!("cbb-mailbox {}\n", version()), String::new()));
        }
        for asks in ["-h", "--help"] {
            assert_eq!(p.says(asks, "0"), (0, USAGE.to_string(), String::new()));
        }
        assert_eq!(p.says("example", "0"), (0, EXAMPLE.to_string(), String::new()));
        assert!(USAGE.contains(&format!("in {SETTINGS} unless")));
    }
}
