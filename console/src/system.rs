// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the app asks of its system, as a terminal can do it: a file is named
//! by its path, a page of the site is said and not opened, and a copy goes to
//! the clipboard of the terminal's own computer where the terminal takes it.

use std::cell::RefCell;
use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{OpenOptionsExt, fchown};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::{Rc, Weak};
use std::sync::mpsc::Sender;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use cbb_desk::api::Notice;
use cbb_desk::engine::Failure;
use cbb_desk::model::App;
use cbb_desk::model::sheet::{Line, Question};
use cbb_desk::system::{Allow, PasteConsent, Refused, System};
use cbb_desk::{Later, aside, cbb, t};
use futures_channel::oneshot;

use crate::{End, Said, Start};

pub struct Console {
    app: RefCell<Weak<App>>,
    says: Sender<Said>,
    paths: Paths,
    owner: Option<(u32, u32)>,
    copies: Box<dyn Fn(&str)>,
    allows: fn(PasteConsent) -> Result<(), String>,
    cbb: Vec<OsString>,
    root: bool,
}

/// What a path means that the person types.
#[derive(Clone)]
struct Paths {
    /// The folder that `~` means.
    home: PathBuf,
}

impl Console {
    pub fn new(says: Sender<Said>, start: &Start, copies: Box<dyn Fn(&str)>) -> Console {
        let paths = Paths { home: start.home.clone() };
        Console {
            app: RefCell::default(),
            says,
            paths,
            owner: start.owner,
            copies,
            allows: start.allows,
            cbb: start.cbb.clone(),
            root: start.root,
        }
    }

    /// The app whose questions it asks.
    pub fn of(&self, app: &Rc<App>) {
        self.app.replace(Rc::downgrade(app));
    }

    /// Asks for one line; nothing when the person closed the question.
    fn asks(&self, id: &str, title: String, yes: String, label: String, first: &str) -> Later<Option<String>> {
        let Some(app) = self.app.borrow().upgrade() else { return Box::pin(async { None }) };
        let (tell, told) = oneshot::channel();
        // Closed in any other way, the question takes its end of the channel with it.
        let question = Question::new(id, title, yes, move |text| _ = tell.send(text)).line(Line {
            label,
            first: first.to_owned(),
            secret: false,
            fits: Box::new(|text| !text.trim().is_empty()),
        });
        app.ask(question);
        Box::pin(async move { told.await.ok() })
    }
}

/// Asks cbb what the system does not allow yet, and has root allow it.
fn allow(words: &[OsString], root: bool, what: &Allow) -> Result<bool, Refused> {
    let run = || {
        let mut cbb = Command::new(&words[0]);
        cbb.args(&words[1..]).env("CBB_LANG", cbb_desk::words::language());
        cbb
    };
    let args = cbb::misses(run(), what).map_err(Refused::Failed)?;
    if args.is_empty() {
        return Ok(false);
    }
    if !root {
        return Err(Refused::ByHand(format!("sudo cbb {}", args.join(" "))));
    }
    let failed = |e: std::io::Error| {
        Refused::Failed(Failure::Said(t!("The service answered something unexpected."), format!("cbb: {e}")))
    };
    let out = run().args(&args).stdin(Stdio::null()).output().map_err(failed)?;
    let said = [out.stdout, out.stderr].concat();
    cbb::ended(out.status, String::from_utf8_lossy(&said).trim()).map_err(Refused::Failed)?;
    Ok(true)
}

impl Paths {
    fn one(&self, typed: &str) -> PathBuf {
        match typed.strip_prefix('~') {
            Some("") => self.home.clone(),
            Some(rest) if rest.starts_with('/') => self.home.join(rest.trim_start_matches('/')),
            _ => typed.into(),
        }
    }

    /// The paths in a typed line: one as it stands where there is such a
    /// file, else several with quotes and backslashes, as a terminal writes
    /// them for files that are dropped on it.
    fn all(&self, typed: &str) -> Vec<PathBuf> {
        let whole = self.one(typed.trim());
        if whole.exists() {
            return vec![whole];
        }
        split(typed).iter().map(|p| self.one(p)).collect()
    }
}

/// The words of a line as a shell reads them, without its variables and patterns.
fn split(line: &str) -> Vec<String> {
    let (mut all, mut word, mut quote, mut chars) = (Vec::new(), None::<String>, None, line.chars());
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '\'' | '"') => {
                quote = Some(c);
                word.get_or_insert_default();
            }
            (None | Some('"'), '\\') => word.get_or_insert_default().extend(chars.next()),
            (None, c) if c.is_whitespace() => all.extend(word.take()),
            (_, c) => word.get_or_insert_default().push(c),
        }
    }
    all.extend(word);
    all
}

/// A new file that its owner alone reads. One that is there stays as it is.
fn written(path: &Path, text: &str, owner: Option<(u32, u32)>) -> std::io::Result<()> {
    let mut file: File = OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)?;
    let all = (|| {
        if let Some((user, group)) = owner {
            fchown(&file, Some(user), Some(group))?;
        }
        writeln!(file, "{text}")?;
        file.sync_all()
    })();
    if all.is_err() {
        // Half an invitation is of no use.
        _ = std::fs::remove_file(path);
    }
    all
}

impl System for Console {
    /// A terminal under sudo runs it; any other says what the person runs.
    fn allow(&self, what: Allow) -> Later<Result<bool, Refused>> {
        let (words, root) = (self.cbb.clone(), self.root);
        aside(move || allow(&words, root, &what))
    }

    fn allow_enter(&self, consent: PasteConsent) -> Result<(), String> {
        (self.allows)(consent)
    }

    fn pick_files(&self, folder: bool) -> Later<Vec<PathBuf>> {
        let title = if folder { t!("Folder") } else { t!("Files") };
        let asked = self.asks("send.path", title, t!("Send"), t!("Path"), "");
        let paths = self.paths.clone();
        Box::pin(async move { asked.await.map(|typed| paths.all(&typed)).unwrap_or_default() })
    }

    fn pick_invitation(&self) -> Later<Option<PathBuf>> {
        let asked = self.asks("open.path", t!("Open a file"), t!("Continue"), t!("Path"), "");
        let paths = self.paths.clone();
        Box::pin(async move { paths.all(&asked.await?).into_iter().next() })
    }

    fn save_invitation(&self, text: &str) -> Later<Result<(), Failure>> {
        let asked = self.asks("save.path", t!("Share the invitation"), t!("Save"), t!("Path"), "invitation.cbb");
        let (paths, text, owner) = (self.paths.clone(), text.to_owned(), self.owner);
        Box::pin(async move {
            let Some(typed) = asked.await else { return Ok(()) };
            let path = paths.all(&typed).into_iter().next().unwrap_or_default();
            written(&path, &text, owner).map_err(|e| {
                let why = if e.kind() == ErrorKind::AlreadyExists {
                    t!("There is a file of this name already. Choose another name.")
                } else {
                    t!("The files were not saved. Free some space on this device, then try again.")
                };
                Failure::Said(why, format!("{}: {e}", path.display()))
            })
        })
    }

    fn copy_text(&self, text: &str) {
        // OSC 52: the terminal on the person's own computer takes it, also over SSH.
        (self.copies)(&format!("\x1b]52;c;{}\x07", STANDARD.encode(text)));
    }

    fn browse(&self, link: &str) {
        if let Some(app) = self.app.borrow().upgrade() {
            let page = Question::new("page", t!("Open this page in a browser:"), t!("Done"), |_| {});
            app.ask(page.text(link.to_owned()).only_yes());
        }
    }

    fn has_camera(&self) -> bool {
        false
    }

    fn updates_itself(&self) -> bool {
        true
    }

    fn update(&self) -> Later<Result<(), Failure>> {
        _ = self.says.send(Said::Ends(End::Updates));
        // The app ends before this does.
        Box::pin(std::future::pending())
    }

    fn opens_at_sign_in(&self) -> Option<bool> {
        None
    }

    fn set_opens_at_sign_in(&self, _: bool) -> Later<Result<(), Failure>> {
        Box::pin(async { Ok(()) })
    }

    /// The card of the notice says it, and a terminal has no notifications.
    fn notify(&self, _: &Notice, _: &str, _: bool) {}

    fn take_back(&self, _: &[String]) {}

    fn prints(&self) -> bool {
        false
    }

    fn print_recovery(&self, _: &[String], _: &[String]) -> Later<Result<(), Failure>> {
        Box::pin(async { Err(Failure::Cancelled) })
    }

    fn downloads(&self) -> PathBuf {
        self.paths.home.join("Downloads")
    }

    fn incoming(&self) -> PathBuf {
        std::env::temp_dir()
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    use super::*;

    #[test]
    fn a_line_has_the_words_of_a_shell() {
        for (line, words) in [
            ("one", vec!["one"]),
            ("  one   two ", vec!["one", "two"]),
            (r"my\ file.txt 'an other' ", vec!["my file.txt", "an other"]),
            (r#""a \"b\"" '' c'd'e"#, vec![r#"a "b""#, "", "cde"]),
            (r"'a\b'", vec![r"a\b"]),
            ("   ", vec![]),
        ] {
            assert_eq!(split(line), words, "{line}");
        }
    }

    /// Root has the system allow it, another user hears what to run, and nobody does for nothing.
    #[test]
    fn what_the_system_has_to_allow() {
        let cbb = |lines: &str| ["/bin/sh", "-c", lines, "cbb"].map(OsString::from);
        let (nothing, joined) = (cbb("exit 0"), cbb(r#"test "$2" != -ask || echo joined"#));
        for root in [true, false] {
            assert!(!allow(&nothing, root, &Allow::Joined).unwrap());
        }
        assert!(allow(&joined, true, &Allow::Joined).unwrap());
        let Err(Refused::ByHand(command)) = allow(&joined, false, &Allow::Joined) else { panic!("it was allowed") };
        assert_eq!(command, "sudo cbb allow joined");
        let fails = cbb(r#"test "$2" != -ask || { echo joined; exit 0; }; echo "cbb: no systemctl" >&2; exit 1"#);
        let Err(Refused::Failed(Failure::Said(said, _))) = allow(&fails, true, &Allow::Joined) else {
            panic!("it was allowed")
        };
        assert_eq!(said, "no systemctl");
    }

    #[test]
    fn a_path_is_one_file_or_several() {
        let folder = std::env::temp_dir().join(format!("cbb-console-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let named = folder.join("two words.txt");
        std::fs::write(&named, "x").unwrap();
        let paths = Paths { home: folder.clone() };
        // It is there as it is typed.
        assert_eq!(paths.all("~/two words.txt"), std::slice::from_ref(&named));
        assert_eq!(paths.all("~/two words.txt "), std::slice::from_ref(&named));
        assert_eq!(paths.all(r"~/two\ words.txt /b"), [named, PathBuf::from("/b")]);
        assert_eq!(paths.all("~"), std::slice::from_ref(&folder));
        assert_eq!(paths.all("~other/a"), [PathBuf::from("~other/a")]);

        // An invitation is the person's alone, and writes over nothing.
        let (user, group) = std::fs::metadata(&folder).map(|m| (m.uid(), m.gid())).unwrap();
        let invitation = folder.join("invitation.cbb");
        written(&invitation, "cbb://invite", Some((user, group))).unwrap();
        assert_eq!(std::fs::read_to_string(&invitation).unwrap(), "cbb://invite\n");
        assert_eq!(std::fs::metadata(&invitation).unwrap().permissions().mode() & 0o777, 0o600);
        let again = written(&invitation, "other", None).unwrap_err();
        assert_eq!(again.kind(), ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read_to_string(&invitation).unwrap(), "cbb://invite\n");

        // Under sudo it goes to the person who ran it. A user who is not root
        // can give nothing away, and then there is no half of a file either.
        let given = folder.join("given.cbb");
        let gives = written(&given, "cbb://invite", Some((12_345, 23_456)));
        if user == 0 {
            gives.unwrap();
            let owner = std::fs::metadata(&given).unwrap();
            assert_eq!((owner.uid(), owner.gid()), (12_345, 23_456));
        } else {
            assert_eq!(gives.unwrap_err().kind(), ErrorKind::PermissionDenied);
            assert!(!given.exists());
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
