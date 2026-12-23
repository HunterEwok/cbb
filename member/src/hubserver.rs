// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The hub's server apart from the service (docs/mailbox-hub.md): a program of a user of its own, `cbb hub-server`, to which the
//! service connects over a local socket. Strangers reach this program from
//! the internet, and its user reads neither the keys of the service nor the
//! clipboard. It speaks with the service's user only.

use std::io::{Read, Write};
use std::net::Shutdown;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use cbb_core::mailbox::frames::of;
use cbb_mailbox::beside::{self, How};
use cbb_mailbox::frames;

use crate::error::{Context, Error, Result};
use crate::hub::Process;
use crate::peer;
use crate::sys::{UnixListener, UnixStream};

/// The frames of the page that the service sends before a server runs.
const ERASE: u64 = 7;
/// Its answer.
const ERASED: [u8; 3] = [0xa1, 0, 8];
/// How long the server may take to empty its folder.
const PATIENCE: Duration = Duration::from_secs(30);

/// What the command line of `cbb hub-server` says.
#[derive(Debug, Default, PartialEq)]
struct Args {
    /// The user of the service, the only one served.
    user: Option<String>,
    /// Where to wait for the service; None when the connection with it is
    /// the standard input.
    socket: Option<PathBuf>,
    /// The folder of the server.
    folder: Option<PathBuf>,
    /// The log, where the system keeps none of what the server says.
    log: Option<PathBuf>,
}

fn parse(args: &[String]) -> Result<Args> {
    let mut a = Args::default();
    let mut it = args.iter();
    while let Some(name) = it.next() {
        let mut value = || it.next().ok_or_else(|| Error::msg(cbb_core::en!("{} needs a value", name)));
        match crate::flag(name) {
            Some("for") => a.user = Some(value()?.clone()),
            Some("socket") => a.socket = Some(value()?.into()),
            Some("dir") => a.folder = Some(value()?.into()),
            Some("log") => a.log = Some(value()?.into()),
            _ => return Err(Error::msg(cbb_core::en!("unknown argument {}; see cbb help", format!("{:?}", name)))),
        }
    }
    if a.socket.is_some() && (a.user.is_none() || a.folder.is_none()) {
        return Err(Error::msg(cbb_core::en!("-socket needs -for and -dir")));
    }
    Ok(a)
}

/// `cbb hub-server`: without arguments beside the service that starts it,
/// with `-for` apart from it. Returns the exit status.
pub fn command(args: &[String]) -> Result<i32> {
    let a = parse(args)?;
    if let Some(log) = &a.log {
        crate::logfile::set(log)?;
    }
    crate::sys::no_dumps();
    let Some(user) = a.user else {
        return Ok(beside::run(std::io::stdin(), std::io::stdout(), beside::how(a.folder)));
    };
    let folder = a.folder.or_else(|| std::env::var_os("STATE_DIRECTORY").map(PathBuf::from));
    let folder = folder.ok_or_else(|| Error::msg(cbb_core::en!("-for needs -dir, or STATE_DIRECTORY")))?;
    let only = peer::Account::named(&user)?;
    match a.socket {
        #[cfg(unix)]
        None => {
            use std::os::fd::AsFd;
            // systemd has accepted it (packaging/linux/cbb-hub.socket).
            let fd = std::io::stdin().as_fd().try_clone_to_owned().context(cbb_core::en!("the standard input"))?;
            let s = UnixStream::from(fd);
            if !only.is_at(&s) {
                return Err(stranger());
            }
            serve(s, beside::how(Some(folder)))
        }
        #[cfg(not(unix))]
        None => Err(Error::msg(cbb_core::en!("-for needs -socket"))),
        #[cfg(not(windows))]
        Some(path) => wait(&path, &only, &folder).map(|()| 1),
        #[cfg(windows)]
        Some(path) => as_service(Box::new(move || wait(&path, &only, &folder))).map(|()| 1),
    }
}

/// Runs `serves` under Windows' service manager until that stops it, or in
/// the console.
#[cfg(windows)]
fn as_service(serves: Box<dyn FnOnce() -> Result<()> + Send>) -> Result<()> {
    use crate::sys::service_windows;

    static ENDS: Mutex<Option<std::sync::mpsc::Sender<Result<()>>>> = Mutex::new(None);
    fn stop() {
        if let Some(ends) = ENDS.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
            // Nobody listens any more: it has ended.
            let _ = ends.send(Ok(()));
        }
    }
    let run: service_windows::Run = Box::new(move |in_service| {
        if !in_service {
            return serves();
        }
        let (tell, ended) = std::sync::mpsc::channel();
        *ENDS.lock().unwrap_or_else(PoisonError::into_inner) = Some(tell.clone());
        std::thread::spawn(move || tell.send(serves()));
        // The end of the process ends the server; its files are whole at
        // every moment.
        let end = ended.recv().unwrap_or(Ok(()));
        if let Err(e) = &end {
            crate::service::log_line(&cbb_core::said!("cbb: {}", e.for_log()));
        }
        end
    });
    match service_windows::run("cbb-hub", run, stop) {
        Ok(end) => end,
        Err(run) => run(false),
    }
}

fn stranger() -> Error {
    Error::msg(cbb_core::en!("a connection from another user than the service's was refused"))
}

/// Serves the service on `s` until one of the two ends it.
fn serve(s: UnixStream, how: How) -> Result<i32> {
    let ends = |e| Error::with(cbb_core::en!("the connection with the service"), e);
    let (input, output) = (s.try_clone().map_err(ends)?, s.try_clone().map_err(ends)?);
    let status = beside::run(input, output, how);
    // Its end tells the service that the port and the folder are free.
    let _ = s.shutdown(Shutdown::Both);
    Ok(status)
}

/// Waits for the service at `path`, time after time.
fn wait(path: &Path, only: &peer::Account, folder: &Path) -> Result<()> {
    let listener = listen(path)?;
    let log: cbb_mailbox::Log = Arc::new(crate::service::log_line);
    let how = || How { confine: false, log: log.clone(), ..beside::how(Some(folder.to_owned())) };
    // Once: the process waits for the next connection, and stays closed.
    accept(&listener, only, &how, &|e| {
        crate::service::log_line(&cbb_core::said!("cbb: the hub's server: {}", e.for_log()));
    });
    Ok(())
}

/// Serves the user `only` on one connection after the other, and nobody
/// else.
fn accept(listener: &UnixListener, only: &peer::Account, how: &dyn Fn() -> How, says: &dyn Fn(&Error)) {
    for s in listener.incoming() {
        let served = s.context(cbb_core::en!("waiting for the service")).and_then(|s| {
            if !only.is_at(&s) {
                return Err(stranger());
            }
            serve(s, how())
        });
        if let Err(e) = served {
            says(&e);
        }
    }
}

/// Listens at `path`, where a server before this one may have left its
/// socket. The folder is the installer's: it lets in the service.
fn listen(path: &Path) -> Result<UnixListener> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(Error::with(cbb_core::en!("cannot remove {}", path.display()), e));
        }
        _ => {}
    }
    let l = UnixListener::bind(path).context(cbb_core::en!("cannot listen at {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // The folder lets in the group of the service, and the server asks
        // the system who is there.
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o660))
            .context(cbb_core::en!("cannot narrow {}", path.display()))?;
    }
    Ok(l)
}

/// The service's end of the connection. The one that reads it notes its end.
struct Output(UnixStream, Arc<(Mutex<bool>, Condvar)>);

impl Read for Output {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        *self.1.0.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.1.1.notify_all();
    }
}

struct Input(UnixStream);

impl Write for Input {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.write(b)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.0.flush()
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        // It may be gone already.
        let _ = self.0.shutdown(Shutdown::Write);
    }
}

/// Connects to the server at `path`.
pub fn connect(path: &Path) -> std::io::Result<Process> {
    let s = UnixStream::connect(path)
        .map_err(|e| std::io::Error::new(e.kind(), cbb_core::said!("{}: {}", path.display(), e)))?;
    let over = Arc::new((Mutex::new(false), Condvar::new()));
    let input = Box::new(Input(s.try_clone()?));
    let output = Box::new(Output(s.try_clone()?, over.clone()));
    let end = move |wait| {
        let open = |over: &mut bool| !*over;
        let guard = over.0.lock().unwrap_or_else(PoisonError::into_inner);
        let (over, _) = over.1.wait_timeout_while(guard, wait, open).unwrap_or_else(PoisonError::into_inner);
        if *over {
            return "its own log says why".into();
        }
        let _ = s.shutdown(Shutdown::Both);
        "it did not end by itself".into()
    };
    Ok(Process { input, output, log: None, end: Box::new(end) })
}

/// Has the server at `path` empty its folder.
pub fn erase(path: &Path) -> std::io::Result<()> {
    let mut s = UnixStream::connect(path)?;
    s.set_read_timeout(Some(PATIENCE))?;
    s.write_all(&of(ERASE, 0, |e| e))?;
    match frames::read(&mut s, 64 << 10)? {
        Some(b) if b == ERASED => Ok(()),
        // The server's log has the reason, which is a frame here.
        _ => Err(std::io::Error::other("the server of the hub did not erase it; its own log says why")),
    }
}

#[cfg(test)]
mod tests;
