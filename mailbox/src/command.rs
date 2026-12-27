// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The program cbb-mailbox: its few words and its life. What it may hold is in
//! its settings file ([`crate::settings`]).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cbb_core::error::{Error, Result};

use crate::clock::System;
use crate::confine::confine;
use crate::link;
use crate::server::{Config, Front, Server};
use crate::settings::{Door, EXAMPLE, OPEN_EXAMPLE, Settings};
use crate::tls::Keys;

/// Where the settings are unless the command line says it.
const SETTINGS: &str =
    if cfg!(target_os = "freebsd") { "/usr/local/etc/cbb-mailbox.conf" } else { "/etc/cbb-mailbox.conf" };
/// Where the folder is unless the settings or the system say it.
const FOLDER: &str = if cfg!(target_os = "freebsd") {
    "/var/db/cbb-mailbox"
} else if cfg!(target_os = "macos") {
    "/Library/Application Support/cbb-mailbox"
} else {
    "/var/lib/cbb-mailbox"
};

const USAGE: &str = "\
cbb-mailbox is the server with mailboxes of cbb.

  cbb-mailbox [-settings FILE]             serve
  cbb-mailbox link ADDRESS [-settings FILE]
                                           print the link of the server, whose
                                           name or address on the internet is
                                           ADDRESS; whoever has it may use the
                                           server
  cbb-mailbox new-path [-settings FILE]    have the next start make another link;
                                           the old one goes on working until the
                                           file path.old is gone
  cbb-mailbox example [open]               print a settings file with every
                                           setting, its default and what it does;
                                           open: of a server for everybody
  cbb-mailbox version

The settings are in /etc/cbb-mailbox.conf, on FreeBSD in
/usr/local/etc/cbb-mailbox.conf, unless -settings names another file; without
that file the defaults hold. The server reads them when it starts, and does not
start with a line that it does not take.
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

/// The file that the rest of the command line names, if it names one.
fn file(args: &[String]) -> Result<Option<PathBuf>> {
    match args {
        [] => Ok(None),
        [flag, file] if flag == "-settings" => Ok(Some(file.into())),
        [one] if one == "-settings" => Err(Error::msg(cbb_core::en!("{} needs a value", one))),
        [one, ..] => Err(Error::msg(cbb_core::en!("unknown argument {}; see cbb-mailbox -h", one))),
    }
}

/// The settings with their folder.
fn settings(file: Option<PathBuf>, state_dir: Option<String>) -> Result<(Settings, PathBuf)> {
    let s = Settings::read(file.as_deref().unwrap_or(Path::new(SETTINGS)), file.is_some())?;
    let system = || state_dir.filter(|d| !d.is_empty()).unwrap_or_else(|| FOLDER.into()).into();
    let dir = s.folder.clone().unwrap_or_else(system);
    Ok((s, dir))
}

/// Closes the process, which has one thread, to everything but the folder and the
/// port of the server, as far as the system can, and says how far.
fn close(s: &Settings, folder: &Path) -> Result<()> {
    if matches!(s.front, Front::Tls(Keys::Files(..))) {
        // Whatever renews them may put others there.
        eprintln!("mailbox: the certificate lies elsewhere, so this process stays open to the files of its user");
        return Ok(());
    }
    crate::disk::private_dir(folder)
        .map_err(|e| Error::with(cbb_core::en!("cannot make the folder {}", folder.display()), e))?;
    match confine(folder, s.listen.port()) {
        Ok(Some(c)) => {
            let or = |closed, open| if closed { "" } else { open };
            eprintln!(
                "{}",
                cbb_core::said!(
                    "mailbox: this process reaches its own folder and port only{}{}",
                    or(c.network, "; this kernel does not close the network to it"),
                    or(c.processes, "; this kernel does not keep signals from it"),
                )
            );
        }
        Ok(None) => {
            eprintln!("mailbox: this system has no way to close the process to the other files of its user");
        }
        // It serves all the same.
        Err(e) => {
            let line = cbb_core::said!("mailbox: the process could not be closed to the other files: {}", e);
            eprintln!("{line}");
        }
    }
    Ok(())
}

/// How the program runs.
struct How {
    debug: bool,
    /// The process has one thread and nothing else to do.
    alone: bool,
}

fn serve(s: Settings, dir: PathBuf, how: &How, stop: impl FnOnce(&Server) + Send + 'static) -> Result<()> {
    if s.tiers.is_empty() {
        return Err(Error::msg(cbb_core::en!(
            "with path = none the settings need a tier, or nobody could open a mailbox: [tier 0] is for whoever has no pass"
        )));
    }
    let paths = link::paths(&s.door, &dir)?;
    if !paths.is_empty() {
        eprintln!(
            "{}",
            cbb_core::said!(
                "mailbox: only whoever has the link may use this server; cbb-mailbox link ADDRESS prints it"
            )
        );
    }
    if how.alone {
        close(&s, &dir)?;
    }
    let server = Arc::new(Server::start(Config {
        listen: s.listen,
        dir,
        front: s.front,
        paths,
        shares: matches!(s.door, Door::Open),
        tiers: s.tiers,
        totals: s.totals,
        times: s.times,
        debug: how.debug,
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

/// What the command line asks for.
enum Does<'a> {
    Serve,
    Link(&'a str),
    NewPath,
}

/// Runs the program and returns its exit status.
pub fn command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    run(
        args,
        std::env::var("STATE_DIRECTORY").ok(),
        std::env::var("CBB_DEBUG").ok(),
        |_| crate::sys::wait_for_stop(),
        true,
        out,
        err,
    )
}

fn run(
    args: &[String],
    state_dir: Option<String>,
    debug_var: Option<String>,
    stop: impl FnOnce(&Server) + Send + 'static,
    alone: bool,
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
            let open = args.get(1).is_some_and(|a| a == "open");
            let _ = write!(out, "{}", if open { OPEN_EXAMPLE } else { EXAMPLE });
            return 0;
        }
        _ => {}
    }
    let how = How { debug: debug(debug_var.as_deref()), alone };
    // The standard error is this program's log, so the cause is there in a
    // release too: whoever reads it runs the server.
    let mut tell = |e: Error| {
        let _ = writeln!(err, "cbb-mailbox: {}", e.for_log());
    };
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (does, rest) = match words.as_slice() {
        ["link", place, ..] if *place != "-settings" => (Does::Link(place), 2),
        ["link", ..] => {
            tell(Error::msg(cbb_core::en!("{} needs a value", "link")));
            return 2;
        }
        ["new-path", ..] => (Does::NewPath, 1),
        _ => (Does::Serve, 0),
    };
    let read = file(args.get(rest..).unwrap_or_default()).and_then(|f| settings(f, state_dir));
    let (s, dir) = match read {
        Ok(read) => read,
        Err(e) => {
            tell(e);
            return 2;
        }
    };
    let done = match does {
        Does::Link(place) => link::link(&s, &dir, place).map(|l| drop(writeln!(out, "{l}"))),
        Does::NewPath => link::new_path(&s, &dir),
        Does::Serve => serve(s, dir, &how, stop),
    };
    match done {
        Ok(()) => 0,
        Err(e) => {
            tell(e);
            1
        }
    }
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
            let status = run(&args, state, Some(debug.into()), stop, false, &mut out, &mut err);
            (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.1);
        }
    }

    const SOME: &str = "listen = 127.0.0.1:0\n[tier 0]\n";
    const LINK: &str = "link a:1 -settings FILE";

    #[test]
    fn a_wrong_line_is_refused() {
        let p = Place::new(SOME);
        for bad in [
            "serve",
            "-settings",
            "-settings FILE more",
            "-tier 0",
            "link",
            "link -settings FILE",
            "link a -dir x",
            "new-path x",
            "-settings FILE.not",
        ] {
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
        let none = Place::new("listen = 127.0.0.1:0\npath = none");
        let (status, _, err) = none.says("-settings FILE", "0");
        assert!(status == 1 && err.contains("the settings need a tier"), "{err}");
        assert!(!p.0.0.exists() && !none.0.0.exists(), "nothing was made");
    }

    #[test]
    fn it_serves_until_it_is_stopped() {
        let p = Place::new(SOME);
        assert_eq!(p.says("-settings FILE", "0"), (0, String::new(), String::new()));
        let (status, link, _) = p.says(LINK, "0");
        assert!(status == 0 && link.starts_with("cbb://server?addr=a%3A1&path=") && link.contains("&fp="), "{link}");
        assert_eq!(p.says(LINK, "0").1, link);
        // Another path after the next start.
        assert_eq!(p.says("new-path -settings FILE", "0"), (0, String::new(), String::new()));
        assert_eq!(p.says(LINK, "0").0, 1, "none before it");
        assert_eq!(p.says("-settings FILE", "0").0, 0);
        assert_ne!(p.says(LINK, "0").1, link);
        // The folder that the file names goes before the system's.
        let other = Folder::new();
        std::fs::write(&p.1, format!("folder = {}\nlisten = 127.0.0.1:0", other.0.display())).unwrap();
        assert_eq!((p.says(LINK, "0").0, other.0.exists()), (1, false), "a link makes nothing");
        assert_eq!((p.says("-settings FILE", "0").0, p.says(LINK, "0").0), (0, 0));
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
        assert_eq!(p.says("example open", "0"), (0, OPEN_EXAMPLE.to_string(), String::new()));
        assert!(USAGE.contains(SETTINGS));
    }
}
