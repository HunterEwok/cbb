// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb, the member of a group on computers and small devices such as
//! routers and small boards: a member without CA keys that joins by QR code
//! through the phone and syncs (docs/design.md); on computers its helper,
//! cbb-helper, does what needs Go.
//!
//! The program is this library and a main that calls [`main`]; the library
//! also lets the Aurora app run the same member in its own process
//! (`ffi/`, feature `aurora`).

#[macro_use]
mod l10n;
#[macro_use]
mod stdio;

mod actions;
mod admin;
mod allow_cli;
// A phone has an app of its own for its clipboard.
#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "macos", windows))]
mod agent;
mod awaynet;
#[cfg(feature = "web")]
pub mod bugd;
pub mod bugs;
pub mod changes;
mod cli;
mod clients;
mod confirm;
pub mod control;
pub mod copies;
#[cfg(target_os = "linux")]
mod dbus;
mod devices_cli;
#[cfg(feature = "web")]
pub mod digestd;
mod discovery;
pub mod error;
mod fail;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod fds;
pub mod files;
#[cfg(any(feature = "fuzzing", test))]
#[allow(clippy::expect_used, clippy::panic, reason = "a fuzz target reports a broken promise by panicking")]
pub mod fuzzing;
mod global_cli;
mod group_cli;
mod help;
mod helper;
mod install;
mod interfaces;
mod invite_cli;
#[cfg(target_os = "linux")]
mod labels;
#[cfg(unix)]
mod lockcheck;
#[cfg_attr(
    not(any(target_os = "linux", target_os = "freebsd", target_os = "macos", windows)),
    allow(dead_code, reason = "a phone's app keeps the log")
)]
mod logfile;
mod media_cli;
mod mediafile;
pub mod nearby;
mod networks;
mod next;
mod nextimage;
#[cfg(unix)]
mod nextlink;

#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "macos", windows))]
mod ops;
#[cfg(unix)]
#[cfg_attr(
    not(any(target_os = "linux", target_os = "freebsd", target_os = "macos", windows)),
    allow(dead_code, reason = "the agent's side of it, and a phone has no agent")
)]
mod ownerkey;
mod pair_cli;
#[cfg(unix)]
mod pastehelper;
mod peer;
mod peripheral;
pub mod piv;
#[cfg(feature = "web")]
pub mod pushd;
mod refusals;
mod releases;
mod remotepaste;
mod rootless;
mod sekey;
mod status_text;
#[cfg(all(unix, not(target_os = "macos")))]
mod third_party {
    pub mod pcsclite;
}
mod service;
mod settings;
mod sys;
mod testbuild;
mod tpm;
#[cfg(all(unix, feature = "ui"))]
mod ui_cli;
#[cfg(target_os = "linux")]
mod uinput;
mod update;
mod update_os;
pub mod uptime;
mod vault;

use crate::sys::UnixStream;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::Duration;

use cbb_core::clip;

/// The longest a mute or sync turned off for a while lasts.
pub(crate) const MAX_MUTE_MS: i64 = 30 * 24 * 3600 * 1000;
use error::{Context, Error, Result};
use pair_cli::Allow;

/// What cbb and cbb help print: the commands most people need, one line
/// each, grouped by task (docs/reference/cli.md, "Help"). cbb help advanced
/// adds the admins', internet-sync and remote-control commands, cbb help
/// all every command a person types; the commands that systems and
/// installers start (service, agent, paste-helper, next) are only in the
/// command reference.
fn help_short() -> &'static str {
    tr!("Connect Beyond Borders: one clipboard for your computers and phones.

Usage: cbb <command> [arguments]

Start
  new                  Create a group, with this computer as its main device
  pair                 Join a group: show this device's code and digits
  leave                Leave the group

Every day
  ui                   Open the app in this terminal (not on Windows)
  copy                 Send standard input to the group
  send                 Send files to a device
  paste [-o DIR]       Print the clipboard's text, or save files in DIR
  sync [on|off]        Pause or resume syncing on this device
  status               Show this device, its group and the group's devices

Devices
  pair                 Add a device, on the main device or an admin
  invite               Add a device from afar
  rename DEVICE NAME   Give a device another name
  remove DEVICE        Remove a device from the group

This computer
  update               Install the newest release
  version              Print the version

More: cbb help advanced (admins, over the internet, remote control)
      cbb help all (every command). One command: cbb help COMMAND.
Guide: https://cbb.tools/docs/
")
}

/// The commands of cbb help advanced, in cbb help all too.
fn help_advanced() -> &'static str {
    tr!("Admins and settings of the group (on its main device)
  admin <name or ID>      Make a phone or a computer an admin (on the main device).
  admin -alone on|off     Let the devices that admins add come in without a question on
                          the main device, or ask about each; it asks once for each admin.
  keys [proven|hardware]  Show or set which keys may be the main device or an admin (on the
                          main device; hardware by default).
  ttl [copy [hidden]]     Show or set how long a copy lives in the group: an ordinary
                          copy 1m to 1h (5m by default), a hidden text 5s to 2m (1m by
                          default); every device's copies then carry it; - keeps a
                          value as it is.
  recovery [-yes | -yubikey] [-leave <name or ID>]...
                          Make this computer the group's main device with the recovery
                          key, typed from the sheet or sealed on a YubiKey, when the main
                          device is lost; -leave names a device, such as the lost one,
                          to remove from the group. You get a new recovery key: with -yes
                          it is printed and nothing is asked.
  group-copy [-off] [<name or ID>]
                          Show which phones and computers have the newest copy of the group,
                          which a move to another device needs; with a name, let one keep a
                          copy (each does by default), or with -off not.

Over the internet
  global [on|off]         Show, or turn on or off, sync over the internet on this device;
                          cbb global -h lists the rest.
  global server [-|LINK|default]
                          Show the server where the group's devices meet over the internet,
                          or give the group another one, such as your own, by its link.

Remote control
  sync -on DEVICE on|off  Turn sync on or off on another device of the group.
  mute -on DEVICE [-for DURATION]
                          Keep a device's copies from the group for a while, or until
                          cbb unmute -on ends it.
  unmute -on DEVICE       End a device's mute.
  paste -on DEVICE [-type] [-enter] [-hidden]
                          Put standard input, or this clipboard, where the focus is on
                          another device that allows remote paste.
  paste -on DEVICE [-enter] [-image] FILE...
                          Paste files there, or with -image one image.
  paste-receive [on [-enter] [-console] [-no-lock-check] | off]
                          Show, or turn on or off, remote paste on this device;
                          off -on DEVICE or off -all turns it off elsewhere.
  action [enable NAME | disable NAME | off]
                          Show this device's quick actions, or turn one on or off here.
  action -on DEVICE NAME  Run the quick action NAME on another device;
                          action off -on DEVICE or -all turns them off elsewhere.
  keyboard [on [-layout us|ru] [-rate N] [-pastes] | off | pair | type [TEXT]]
                          Make this Linux computer a Bluetooth keyboard for a TV, a tablet
                          or a computer near it: pair lets a new one find it for two
                          minutes, type types TEXT or standard input there.
  remote [add [-appletv | -roku -consent] [-name NAME] ADDRESS | code | cancel
         | remove TV | pastes TV on|off | type [-tv TV] [TEXT]]
                          Be the remote of a TV on the local network: an Android TV, a
                          Google TV or an Apple TV pairs with the code it shows, which code
                          reads from standard input, a Roku over plain HTTP; type types TEXT
                          or standard input in its text field.
")
}

/// The everyday commands in full, the first part of cbb help all.
fn help_all_first() -> &'static str {
    tr!("Usage: cbb <command> [arguments]

Start
  new                     Create a group with this computer as its main device.
  pair                    In no group: show this device's QR code and eight digits, which
                          the group's main device scans or takes; this device then joins.
  pair -code              In no group: join by the code of the main device, typed here.
  pair -invite FILE|- [-yes]
                          Join from another network with an invitation from cbb invite:
                          its file, or with - its text on standard input. It shows this
                          device's fingerprint, which the person who invited you compares;
                          -yes agrees to reach the group's server without the question.
  leave [-yes]            Leave the group: delete this device's keys and the group's files,
                          keep the settings; then it can join this group or another one.

Every day
  ui                      Open the app in this terminal, with keys instead of a mouse: the
                          devices, files, adding and joining, settings (not on Windows).
  copy [-hidden]          Send standard input to the group; -hidden for a password or the
                          like, which lives shorter and is never shown.
  copy -type html -text TEXT FILE
                          Send TEXT with the formatting in FILE to the group.
  send -on DEVICE FILE... Send files and folders to a device, which saves them; both
                          devices must be connected.
  paste [-terminal [-lines] [-hidden]]
                          Print this member's clipboard text; -terminal makes it
                          safe to paste into a terminal.
  paste -o DIR            Save the files that other devices sent here in the folder DIR,
                          or with none the clipboard's images or files.
  watch [-0]              Print every text the group sends here, one per line
                          (with -0, each followed by a zero byte).
  sync [on | off [-for DURATION]]
                          Show or set whether this clipboard syncs with the group; off
                          for a while, or until cbb sync on. A new device syncs.
  status                  Show this device, its group and the group's devices.

Devices
  pair                    In a group, on its main device: add a device. It shows a QR code
                          for the new device, and takes the digits that one shows; you
                          confirm the device by its name. On an admin: type the digits or
                          the code of the new device, which go to the main device; the
                          person there confirms it.
  pair -code              On the main device: the same, with the digits or the code of the
                          new one typed first.
  invite [-for DURATION] [-o FILE]
                          Invite a device from another network, on the main device: shows a
                          QR code for the app and writes a file for a computer. It is for
                          one device and holds for an hour, or up to 24h with -for; you
                          compare the fingerprint of the device and confirm it.
  rename <name or ID> <new name>
                          Give a device of the group another name (on the main device).
  remove <name or ID>     Remove a device from the group (on the main device).

This computer
  update [-check]         Install the newest signed release, as root or administrator;
                          -check only says whether there is one. The previous version
                          comes back if the new one does not start.
  version                 Print the version and the platform.
  help [advanced|all|COMMAND]
                          Print the short help, the advanced commands, every command,
                          or one command.

")
}

/// The rarely needed commands, the last part of cbb help all.
fn help_all_last() -> &'static str {
    tr!("
Rarely needed
  network                 Take the network this computer is on now as one where the group
                          is: it publishes itself and takes connections only on those.
  config [max-copy|max-copy-away SIZE]
                          Show or set the most images and files this device sends or
                          takes at once, on the local network and over the internet.
  update -auto [on|off]   Show, or turn on or off, daily automatic updates.
  update -mirror [URL|default]
                          Show or set where updates come from: GitHub, then dl.cbb.tools,
                          or another https:// mirror.
  install [options]       Windows, after winget: install the service from this copy
                          (the options of install.ps1, such as -Express).

The state directory is /var/lib/cbb (CBB_STATE), the control socket /run/cbb/control.sock
(CBB_SOCKET); on OpenWrt /etc/cbb/state and /var/run/cbb/control.sock; installed without
root (install.sh --rootless, CBB_ROOTLESS=1), ~/.local/state/cbb and
$XDG_RUNTIME_DIR/cbb/control.sock. Before the command, -state DIR and -socket
PATH set others, and -debug, or CBB_DEBUG=1, shows the details of errors.
The commands that systems and installers start (service, agent, paste-helper, next) are in
the command reference: https://cbb.tools/docs/
")
}

/// Every command a person types, as cbb help all prints it.
fn help_all() -> String {
    format!("{}{}{}", help_all_first(), help_advanced(), help_all_last())
}

/// cbb help [advanced|all|COMMAND]: the short help, the advanced commands,
/// every command, or what help.rs says of one.
fn help(topic: Option<&str>) -> Result<String> {
    Ok(match topic {
        None => help_short().to_string(),
        Some("advanced") => format!("{}\n\n{}", tr!("Usage: cbb <command> [arguments]"), help_advanced()),
        Some("all") => help_all(),
        Some(cmd) => {
            help::of(cmd).ok_or_else(|| Error::msg(tr!("no command \"{}\"; cbb help all lists every command", cmd)))?
        }
    })
}

/// Reports whether this is an OpenWrt router, whose /var is in RAM and
/// which keeps /etc across upgrades.
pub(crate) fn openwrt() -> bool {
    std::path::Path::new("/etc/openwrt_release").exists()
}

#[derive(Clone)]
pub(crate) struct Global {
    state: PathBuf,
    socket: PathBuf,
    /// The socket as messages name it: the path, or for a rootless
    /// install's own socket its place in the user's runtime directory,
    /// which says where it is without the user's number.
    socket_name: String,
}

impl Global {
    /// The state and the socket at paths someone gave, named as given.
    pub(crate) fn at(state: PathBuf, socket: PathBuf) -> Global {
        let socket_name = socket.display().to_string();
        Global { state, socket, socket_name }
    }

    /// The name of the socket the administrator's commands use, beside the
    /// service's own.
    fn admin_socket_name(&self) -> String {
        control::admin_socket(std::path::Path::new(&self.socket_name)).display().to_string()
    }
}

/// The program cbb: reads the arguments and runs the command.
pub fn main() {
    error::from_env();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let state = std::env::var_os("CBB_STATE").map(PathBuf::from).unwrap_or_else(|| {
        if rootless::is() {
            rootless::state_dir()
        } else {
            if openwrt() { PathBuf::from("/etc/cbb/state") } else { sys::default_state() }
        }
    });
    let mut g = match std::env::var_os("CBB_SOCKET") {
        Some(given) => Global::at(state, PathBuf::from(given)),
        None if rootless::is() => Global { state, socket: rootless::socket(), socket_name: rootless::socket_name() },
        None => Global::at(state, sys::default_socket(openwrt())),
    };
    while let Some(a) = args.first().cloned() {
        match flag(&a) {
            Some("state") if args.len() > 1 => g.state = PathBuf::from(args.remove(1)),
            Some("socket") if args.len() > 1 => g = Global::at(g.state, PathBuf::from(args.remove(1))),
            Some("debug") => error::set_show_details(true),
            _ => break,
        }
        args.remove(0);
    }
    let code = match args.first().map(String::as_str) {
        None => {
            eprint!("{}", help_short());
            2
        }
        Some(cmd) => {
            let rest = &args[1..];
            // Before the command does anything.
            if help::asked(rest)
                && let Some(text) = help::after(cmd.trim_start_matches('-'))
            {
                print!("{text}");
                std::process::exit(0);
            }
            let res = match cmd {
                "pair" => pair_cli::pair(&g, rest),
                "invite" => invite_cli::invite(&g, rest),
                "keyboard" => devices_cli::keyboard(&g, rest),
                "recovery" => cli::recovery(&g, rest),
                "remote" => devices_cli::remote(&g, rest),
                "next" => std::process::exit(next::run(&g, rest)),
                "service" => cmd_service(&g, rest),
                #[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "macos", windows))]
                "agent" if rest.is_empty() => agent::run(&g.socket),
                #[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "macos", windows))]
                "agent" => Err(Error::msg(tr!("cbb agent takes no arguments"))),
                "copy" => cmd_copy(&g, rest),
                "send" => media_cli::send_to(&g, rest),
                "paste" => cmd_paste(&g, rest),
                "status" => cmd_status(&g, rest),
                "leave" => group_cli::leave(&g, rest),
                "global" => global_cli::global(&g, rest),
                "watch" => cmd_watch(&g, rest),
                "sync" => cmd_sync(&g, rest),
                "paste-receive" => cmd_paste_receive(&g, rest),
                "action" => cmd_action(&g, rest),
                #[cfg(unix)]
                "paste-helper" => pastehelper::run(&g.socket, rest),
                #[cfg(all(unix, feature = "ui"))]
                "ui" => ui_cli::ui(&g, rest),
                #[cfg(not(all(unix, feature = "ui")))]
                "ui" => Err(Error::msg(tr!("this build of cbb has no app for the terminal"))),
                "update" => cmd_update(&g, rest),
                "remove" => cli::remove(&g, rest),
                "rename" => cli::rename(&g, rest),
                "keys" => cli::keys(&g, rest),
                "ttl" => cli::ttl(&g, rest),
                "admin" => cli::admin(&g, rest),
                "group-copy" => cli::group_copy(&g, rest),
                "new" => cli::new(&g, rest),
                "mute" | "unmute" => cli::mute(&g, rest, cmd == "unmute"),
                "config" => cli::config(&g, rest),
                "network" => cli::network(&g, rest),
                "install" => install::run(rest),
                // Run by the windows on Linux and Windows, as the person and as the administrator.
                "allow" => allow_cli::allow(&g, rest),
                // Run by cbb itself as the administrator, through UAC.
                "confirm-key" => confirm::register_cli(rest, &|q| {
                    request(&g, &control::Message::new(q, Vec::new())).map(|m| m.header)
                }),
                // Run by the installer as root.
                "confirm-setup" => confirm::setup_cli(rest),
                // Run by cbb itself as the user who ran it with sudo.
                "own-command" => own_command_cli(rest),
                "own-paste-consent" => own_paste_consent_cli(rest),
                "version" | "-version" | "--version" => {
                    // A build for tests only is never to be mistaken for a
                    // release: its clock moves at a file's word.
                    println!(
                        "cbb {} ({}/{}){}",
                        service::VERSION,
                        std::env::consts::OS,
                        std::env::consts::ARCH,
                        testbuild::version_note()
                    );
                    println!("{}", core_version());
                    Ok(())
                }
                "help" | "-h" | "-help" | "--help" => match rest {
                    [] | [_] => help(rest.first().map(String::as_str)).map(|text| print!("{text}")),
                    _ => Err(cli::usage("cbb help [advanced|all|COMMAND]")),
                },
                // cbb cbb status: the program's name typed twice, as after a
                // path to cbb.exe.
                "cbb" if !rest.is_empty() => {
                    eprintln!(
                        "{}",
                        tr!(
                            "cbb: unknown command \"cbb\"; the command comes right after the program: cbb {}",
                            rest.join(" ")
                        )
                    );
                    std::process::exit(2)
                }
                _ => {
                    eprintln!("{}", tr!("cbb: unknown command {}; cbb help lists the commands", format!("{:?}", cmd)));
                    std::process::exit(2)
                }
            };
            match res {
                Ok(()) => 0,
                Err(e) => {
                    eprintln!("cbb: {}", crate::l10n::error_text(&e));
                    if cli::is_usage(&e) { 2 } else { confirm::exit_code(&e).unwrap_or(1) }
                }
            }
        }
    };
    std::process::exit(code);
}

/// The name of a flag, with one dash or two.
pub(crate) fn flag(a: &str) -> Option<&str> {
    a.strip_prefix("--").or_else(|| a.strip_prefix('-')).filter(|f| !f.is_empty())
}

pub(crate) fn host_name() -> String {
    let name = sys::host_name();
    let name: String = name.split('.').next().unwrap_or("").chars().take(64).collect();
    if cbb_core::names::device_ok(&name) { name } else { "member".into() }
}

/// Every address of a place that the person names: only some of them may lead there.
fn resolve(s: &str) -> Result<Vec<std::net::SocketAddr>> {
    use std::net::ToSocketAddrs;
    let found = s.to_socket_addrs().context(tr!("{} is not host:port", format!("{:?}", s)))?;
    let found: Vec<_> = found.collect();
    if found.is_empty() { Err(Error::msg(tr!("{} has no address", format!("{:?}", s)))) } else { Ok(found) }
}

/// Draws text as a QR code with half blocks, black on white whatever the
/// terminal's colors, as cbb pair does.
pub(crate) fn qr(text: &str) -> String {
    let Ok(code) = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::M) else {
        return String::new();
    };
    let size = code.width() as i32;
    let quiet = 2;
    let n = size + 2 * quiet;
    let black = |x: i32, y: i32| {
        let (x, y) = (x - quiet, y - quiet);
        x >= 0 && y >= 0 && x < size && y < size && code[(x as usize, y as usize)] == qrcode::Color::Dark
    };
    let mut out = String::new();
    for y in (0..n).step_by(2) {
        out.push_str("  ");
        for x in 0..n {
            let fg = if black(x, y) { "30" } else { "97" };
            let bg = if black(x, y + 1) { "40" } else { "107" };
            out.push_str(&format!("\x1b[{fg};{bg}m▀"));
        }
        out.push_str("\x1b[0m\n");
    }
    out
}

fn cmd_service(g: &Global, args: &[String]) -> Result<()> {
    let mut cfg = service::Config {
        state_dir: g.state.clone(),
        socket: g.socket.clone(),
        socket_name: g.socket_name.clone(),
        name: host_name(),
        port: Some(settings::get("CBB_PORT").and_then(|p| p.trim().parse().ok()).unwrap_or(cbb_engine::cpb::lan::PORT)),
        peers: Vec::new(),
        mdns: true,
    };
    let mut run_user = None;
    let mut i = 0;
    while i < args.len() {
        let next = || args.get(i + 1).cloned().ok_or_else(|| Error::msg(tr!("{} needs a value", args[i])));
        match flag(&args[i]) {
            Some("name") => cfg.name = next()?,
            // As the Go service takes them, after the command too (launchd's
            // plist and FreeBSD's rc script).
            Some("state") => cfg.state_dir = PathBuf::from(next()?),
            Some("socket") => {
                cfg.socket = PathBuf::from(next()?);
                cfg.socket_name = cfg.socket.display().to_string();
            }
            Some("user") => run_user = Some(next()?),
            Some("peer") => cfg.peers.extend(resolve(&next()?)?),
            Some("port") => cfg.port = Some(next()?.parse().context(tr!("the port is a number"))?),
            Some("no-mdns") => {
                cfg.mdns = false;
                i += 1;
                continue;
            }
            Some("no-listen") => {
                cfg.port = None;
                i += 1;
                continue;
            }
            _ => return Err(Error::msg(tr!("unknown argument {}; see cbb help", format!("{:?}", args[i])))),
        }
        i += 2;
    }
    if !cbb_core::names::device_ok(&cfg.name) {
        return Err(Error::msg(tr!("the device name must be 1 to 64 bytes without control characters")));
    }
    if let Some(u) = run_user {
        // Started as root: the mDNS sockets first, then the user.
        if cfg.mdns
            && let Err(e) = discovery::open_first()
        {
            eprintln!("{}", tr!("cbb: opening the mDNS sockets as root: {}", e));
        }
        sys::run_as(&u)?;
    }
    // After the user: a change of user resets what a process lets others
    // read of it.
    sys::no_dumps();
    #[cfg(windows)]
    {
        // Under the service manager, which gives it no standard error, the
        // service logs to ProgramData\cbb\logs\service.log; started by
        // hand, in the console until Ctrl+C.
        let run: sys::service_windows::Run = Box::new(move |in_service| {
            if !in_service {
                return service::run(cfg);
            }
            logfile::set(&sys::program_data().join("cbb").join("logs").join("service.log"))?;
            let res = service::run(cfg);
            if let Err(e) = &res {
                service::log_line(&cbb_core::said!("cbb: {}", e.for_user()));
            }
            res
        });
        match sys::service_windows::run("cbb", run, service::request_stop) {
            Ok(res) => res,
            Err(run) => run(false),
        }
    }
    #[cfg(not(windows))]
    {
        // Started by launchd (packaging/macos/tools.cbb.plist), its own log,
        // moved aside past 1 MiB as on Windows; standard error follows it, so
        // a crash lands there too.
        #[cfg(target_os = "macos")]
        if std::env::var("XPC_SERVICE_NAME").as_deref() == Ok("tools.cbb")
            && let Err(e) = logfile::set(std::path::Path::new("/Library/Logs/cbb/service.log"))
        {
            eprintln!("{}", tr!("cbb: the log: {}", crate::l10n::error_text(&e)));
        }
        service::run(cfg)
    }
}

/// Connects to the service's control socket, which only the members of the
/// cbb group may use.
pub(crate) fn connect(g: &Global) -> Result<UnixStream> {
    match UnixStream::connect(&g.socket) {
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => Err(Error::msg(tr!(
            "no permission to use the CBB service; add your user to the cbb group and log in again"
        ))),
        c => c.context(tr!("cannot reach the CBB service at {}; {}", g.socket_name, not_running())),
    }
}

/// The hint when the service cannot be reached: systemd's command where
/// systemd runs, else `cbb service` itself (NextPi on the ZX Spectrum Next, say,
/// has no systemd).
fn not_running() -> String {
    hint(std::path::Path::new("/run/systemd/system").is_dir(), rootless::systemctl())
}

fn hint(systemd: bool, systemctl: &str) -> String {
    if systemd {
        tr!("is it running ({} status cbb)?", systemctl)
    } else {
        tr!("is it running (start it with cbb service)?").to_string()
    }
}

/// Sends one request to the service and returns its answer.
pub(crate) fn request(g: &Global, m: &control::Message) -> Result<control::Message> {
    let mut m = m.clone();
    let conn = open(g, &mut m.header, &m.payload)?;
    send(conn, &m)
}

fn send(conn: UnixStream, m: &control::Message) -> Result<control::Message> {
    let mut w = conn.try_clone().context(tr!("cannot reach the service"))?;
    control::write(&mut w, m)?;
    let answer =
        control::Reader::new(conn).read()?.ok_or_else(|| Error::msg(tr!("the service closed the connection")))?;
    check(answer)
}

/// Connects to the socket for a request with the header h: the
/// administrator's for what changes the group, the control socket else.
/// Without the administrator's, an admin request goes on the control
/// socket, where the user confirms it with the system's prompt
/// (confirm.rs), which fills in h.auth.
pub(crate) fn open(g: &Global, h: &mut control::Header, payload: &[u8]) -> Result<UnixStream> {
    Ok(if control::needs_admin(h) {
        let path = control::admin_socket(&g.socket);
        match UnixStream::connect(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied && confirm::supported() => {
                if chip_confirms(g, h)? {
                    return connect(g);
                }
                // Confirmed first: the service waits a short time only for
                // a connection's first request.
                confirm::prepare(h, payload, &|q| request(g, &control::Message::new(q, Vec::new())).map(|m| m.header))?;
                connect(g)?
            }
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                return Err(Error::msg(tr!(
                    "this command changes the group, so only the administrator may run it; run it with sudo"
                )));
            }
            c => c.context(tr!("cannot reach the CBB service at {}; {}", g.admin_socket_name(), not_running()))?,
        }
    } else {
        connect(g)?
    })
}

/// Whether the owner key in this Mac's chip signs what `h` does: the chip asks the
/// person then, and nothing else does.
fn chip_confirms(g: &Global, h: &control::Header) -> Result<bool> {
    if !cfg!(target_os = "macos") || !confirm::owner_signs(&h.op) {
        return Ok(false);
    }
    let status = control::Header { op: "status".into(), ..Default::default() };
    let status = request(g, &control::Message::new(status, Vec::new()))?.header.status;
    Ok(status.is_some_and(|s| s.owner_key == "chip"))
}

pub(crate) fn check(m: control::Message) -> Result<control::Message> {
    if m.header.error.is_empty() {
        return Ok(m);
    }
    // A device that refused with a word of the catalogue: what to turn on
    // there, with the device's own words underneath.
    if let Some(advice) = cli::refusal(&m.header.why) {
        let mut under = m.header.error;
        if !m.header.details.is_empty() {
            under = format!("{under}\n{}", m.header.details);
        }
        return Err(Error::with(advice, Detail(under)));
    }
    let e = Error::msg(m.header.error.clone());
    if m.header.details.is_empty() { Err(e) } else { Err(Error::with(m.header.error, Detail(m.header.details))) }
}

/// The details the service sent with an error.
#[derive(Debug)]
struct Detail(String);

impl std::fmt::Display for Detail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Detail {}

fn cmd_copy(g: &Global, args: &[String]) -> Result<()> {
    fn use_text() -> &'static str {
        "cbb copy [-hidden] < text\n       cbb copy -type html -text TEXT FILE"
    }
    let (mut hidden, mut typ, mut alt, mut files) = (false, String::new(), String::new(), Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("hidden") => hidden = true,
            // An image goes the way of a file.
            Some("image") => {
                files.extend(it.by_ref().cloned());
                return Err(Error::msg(to_one_device(&files)));
            }
            Some("type") => typ = it.next().cloned().ok_or_else(|| cli::usage(use_text()))?,
            Some("text") => alt = it.next().cloned().ok_or_else(|| cli::usage(use_text()))?,
            Some(_) => return Err(cli::usage(use_text())),
            None => {
                files.push(a.clone());
                files.extend(it.by_ref().cloned());
            }
        }
    }
    if !typ.is_empty() || !alt.is_empty() {
        return match files.as_slice() {
            [file] if !hidden && typ.eq_ignore_ascii_case("html") && !alt.is_empty() => {
                media_cli::copy_html(g, file, &alt).map(|m| copied(&m))
            }
            _ => Err(cli::usage(use_text())),
        };
    }
    if !files.is_empty() {
        return Err(Error::msg(to_one_device(&files)));
    }
    let mut text = Vec::new();
    std::io::stdin()
        .take(clip::MAX_TEXT as u64 + 1)
        .read_to_end(&mut text)
        .context(tr!("cannot read standard input"))?;
    let h = control::Header {
        op: "copy".into(),
        kind: if hidden { "secret".into() } else { String::new() },
        ..Default::default()
    };
    request(g, &control::Message::new(h, text)).map(|m| copied(&m))
}

/// Why cbb copy takes no files.
fn to_one_device(files: &[String]) -> String {
    let files = if files.is_empty() { "FILE".to_owned() } else { files.join(" ") };
    tr!("only a text goes to every device; send files to one device: cbb send -on DEVICE {}", files)
}

/// Says that a copy went nowhere, when the person turned that off.
fn copied(answer: &control::Message) {
    let Some(s) = &answer.header.standing else { return };
    if s.sync_off {
        println!("{}", tr!("Sync is off: the copy stayed on this device."));
    } else if s.muted {
        println!("{}", tr!("This device is muted: the copy stayed on it."));
    }
}

fn cmd_paste(g: &Global, args: &[String]) -> Result<()> {
    if args.iter().any(|a| flag(a) == Some("on")) {
        return media_cli::paste_on(g, args);
    }
    let (mut terminal, mut lines, mut hidden, mut out) = (false, false, false, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("terminal") => terminal = true,
            Some("lines") => lines = true,
            Some("hidden") => hidden = true,
            Some("o") => out = Some(it.next().cloned().ok_or_else(|| cli::usage("-o takes a folder"))?),
            _ => return Err(cli::usage("cbb paste [-terminal [-lines] [-hidden]] | -o DIR | -on DEVICE ...")),
        }
    }
    if let Some(dir) = out {
        if terminal || lines || hidden {
            return Err(cli::usage(tr!("-o saves images or files; -terminal, -lines and -hidden are for a text")));
        }
        return media_cli::paste_to(g, &dir);
    }
    if (lines || hidden) && !terminal {
        return Err(cli::usage(tr!("-lines and -hidden go with -terminal")));
    }
    let m =
        request(g, &control::Message::new(control::Header { op: "paste".into(), ..Default::default() }, Vec::new()))?;
    let mut out = m.payload;
    if terminal {
        if m.header.kind == "secret" && !hidden {
            return Err(Error::msg(tr!("the clipboard holds a hidden text; add -hidden to paste it")));
        }
        let (text, dropped) = terminal_text(&String::from_utf8_lossy(&out), lines);
        if dropped > 0 {
            eprintln!(
                "{}",
                tr!("cbb: pasted only the first line; {} more left out (add -lines to paste them)", dropped)
            );
        }
        out = text.into_bytes();
    }
    // Flushed here: a full disk fails the paste rather than lose the text
    // quietly at exit.
    stdio::whole(&out).context(tr!("cannot write the text"))
}

/// Makes a text safe to paste into a terminal, as the full member's
/// terminalText does: it drops the control characters of C0 but tab and line
/// feed, DEL and those of C1, ends with no line feed, and unless `all` keeps
/// only the first line, returning how many lines it left out.
fn terminal_text(text: &str, all: bool) -> (String, usize) {
    let text: String = text
        .replace("\r\n", "\n")
        .chars()
        .filter(|&c| c == '\t' || c == '\n' || !(c < ' ' || ('\u{7f}'..'\u{a0}').contains(&c)))
        .filter(|&c| c != char::REPLACEMENT_CHARACTER)
        .collect();
    let text = text.trim_matches('\n');
    match text.split_once('\n') {
        Some((first, rest)) if !all => (first.to_string(), rest.matches('\n').count() + 1),
        _ => (text.to_string(), 0),
    }
}

fn cmd_status(g: &Global, args: &[String]) -> Result<()> {
    if !args.is_empty() {
        return Err(cli::usage("cbb status"));
    }
    let ask = |op: &str| {
        request(g, &control::Message::new(control::Header { op: op.into(), ..Default::default() }, Vec::new()))
    };
    let s = ask("status")?.header.status.ok_or_else(|| Error::msg(tr!("the service sent no status")))?;
    let devs = if s.group.is_empty() { Vec::new() } else { ask("devices")?.header.devices };
    let limit = awaynet::limit_note(&awaynet::Net::system(), s.away.as_ref());
    print!("{}", status_text::write_status(&s, &devs, uptime::wall_ms(), &limit));
    Ok(())
}

/// Shows sync, or turns it on or off here, as cbb sync on a full member.
fn cmd_sync(g: &Global, args: &[String]) -> Result<()> {
    fn use_text() -> &'static str {
        "cbb sync [on | off [-for DURATION]]\n       cbb sync -on DEVICE on|off"
    }
    let (mut on, mut for_ms, mut word) = (String::new(), 0, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("on") => on = it.next().cloned().ok_or_else(|| cli::usage(use_text()))?,
            Some("for") => {
                let d = it.next().ok_or_else(|| cli::usage(use_text()))?;
                for_ms = go_duration_ms(d).ok_or_else(|| cli::usage(use_text()))?;
                if for_ms == 0 || for_ms > MAX_MUTE_MS {
                    return Err(cli::usage(tr!("-for is from 1ms to {}", cli::go_duration(MAX_MUTE_MS))));
                }
            }
            None if word.is_none() && (a == "on" || a == "off") => word = Some(a.clone()),
            _ => return Err(cli::usage(use_text())),
        }
    }
    if !on.is_empty() && word.is_none() {
        return Err(cli::usage(use_text()));
    }
    if for_ms != 0 && (word.as_deref() != Some("off") || !on.is_empty()) {
        return Err(cli::usage(tr!("-for goes with cbb sync off on this device")));
    }
    let h = match &word {
        Some(w) => {
            control::Header { op: "sync".into(), on: Some(w == "on"), device: on.clone(), for_ms, ..Default::default() }
        }
        None => control::Header { op: "status".into(), ..Default::default() },
    };
    request(g, &control::Message::new(h, Vec::new()))?;
    if let Some(w) = word.as_ref().filter(|_| !on.is_empty()) {
        println!("{}", if w == "on" { tr!("Sync is on on {} now.", on) } else { tr!("Sync is off on {} now.", on) });
        return Ok(());
    }
    let m =
        request(g, &control::Message::new(control::Header { op: "status".into(), ..Default::default() }, Vec::new()))?;
    let st = m.header.status.unwrap_or_default();
    if st.group.is_empty() {
        return Err(Error::msg(tr!(
            "this device is in no group; run cbb new here to start one, or cbb pair to join one"
        )));
    }
    println!("{}", status_text::sync_line(&st));
    Ok(())
}

/// Reads a duration as Go writes one, such as 0s, 90s, 15m, 72h or 1h30m,
/// in milliseconds.
pub(crate) fn go_duration_ms(s: &str) -> Option<i64> {
    let mut total: i64 = 0;
    let mut num = String::new();
    let mut rest = s;
    if rest.is_empty() {
        return None;
    }
    while !rest.is_empty() {
        let digits = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        num.clear();
        num.push_str(&rest[..digits]);
        rest = &rest[digits..];
        let unit_len = rest.find(|c: char| c.is_ascii_digit()).unwrap_or(rest.len());
        let unit = match &rest[..unit_len] {
            "ms" => 1,
            "s" => 1000,
            "m" => 60_000,
            "h" => 3_600_000,
            _ => return None,
        };
        rest = &rest[unit_len..];
        total = total.checked_add(num.parse::<i64>().ok()?.checked_mul(unit)?)?;
    }
    Some(total)
}

fn cmd_paste_receive(g: &Global, args: &[String]) -> Result<()> {
    fn use_text() -> &'static str {
        "cbb paste-receive [on [-enter] [-console] [-no-lock-check] | off [-on DEVICE | -all]]"
    }
    // As on Go's flag package, the flags may come before on or off too.
    let mut h = control::Header { op: "status".into(), ..Default::default() };
    let (mut on_flags, mut off_flags) = (false, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match (a.as_str(), flag(a)) {
            ("on" | "off", _) if h.name.is_empty() => {
                h.op = "paste_receive".into();
                h.name = a.clone();
            }
            (_, Some("enter")) => (h.enter, on_flags) = (true, true),
            (_, Some("console")) => (h.console, on_flags) = (true, true),
            (_, Some("no-lock-check")) => (h.no_lock_check, on_flags) = (true, true),
            (_, Some("on")) => {
                h.device = it.next().cloned().ok_or_else(|| cli::usage(use_text()))?;
                off_flags = true;
            }
            (_, Some("all")) => (h.all, off_flags) = (true, true),
            _ => return Err(cli::usage(use_text())),
        }
    }
    if on_flags && h.name != "on" || off_flags && h.name != "off" {
        return Err(cli::usage(use_text()));
    }
    if h.all && !h.device.is_empty() {
        return Err(cli::usage(use_text()));
    }
    if h.console && rootless::is() {
        return Err(Error::msg(tr!(
            "text consoles need the console helper, which runs as root; this device is installed without root, so remote paste reaches tmux only"
        )));
    }
    let (all, device) = (h.all, h.device.clone());
    // What this device's own switch allows, the user who runs this says
    // as that user too, for the session's agent (actions::PASTE_CONSENT_FILE).
    let consent = match h.name.as_str() {
        "on" => Some(actions::PasteConsent { enter: h.enter, no_lock_check: h.no_lock_check }),
        "off" if !all && device.is_empty() => Some(actions::PasteConsent::default()),
        _ => None,
    };
    let m = request(g, &control::Message::new(h, Vec::new()))?;
    if let Some(c) = consent {
        own_paste_consent(c)?;
    }
    if all {
        println!("{}", tr!("Remote paste is off on every device of the group."));
        return Ok(());
    }
    if !device.is_empty() {
        println!("{}", tr!("Remote paste is off on {}.", device));
        return Ok(());
    }
    let p = m.header.status.and_then(|s| s.paste).ok_or_else(|| Error::msg(tr!("this device is in no group")))?;
    println!("{}", paste_line(&p));
    Ok(())
}

/// How remote paste stands here, as cbb paste-receive on a full member says
/// it.
fn paste_line(p: &control::Paste) -> String {
    if !p.on {
        return tr!("Remote paste is off: the group's devices cannot paste here.").into();
    }
    let line = match (p.enter, p.console) {
        (true, true) => {
            tr!("Remote paste is on: the group's devices may paste here, press Enter, and reach text consoles.")
        }
        (true, false) => tr!("Remote paste is on: the group's devices may paste here and press Enter."),
        (false, true) => {
            tr!("Remote paste is on: the group's devices may paste here and reach text consoles, without Enter.")
        }
        (false, false) => tr!("Remote paste is on: the group's devices may paste here, without Enter."),
    };
    let line = if p.no_lock_check {
        tr!("{} It pastes also where nothing tells whether the session is locked.", line)
    } else {
        line.to_string()
    };
    if p.targets.is_empty() {
        return tr!(
            "{} Nothing here can paste yet: the desktop connector, the Mac app or the tmux and console helpers do it.",
            line
        );
    }
    line
}

fn action_usage() -> &'static str {
    tr!(
        "cbb action [enable NAME [-yes] | disable NAME | off |\n                   add NAME [-yes] -- PROGRAM ARGS | remove NAME]"
    )
}

/// cbb action: shows this device's quick actions and sets them, as on a
/// full member (docs/design.md, "Quick actions"). Enabling says what it lets
/// the group's devices do and asks first; for reboot, as root, it writes the
/// polkit rule that lets the service ask logind, and disabling takes it
/// back.
fn cmd_action(g: &Global, args: &[String]) -> Result<()> {
    let usage = || cli::usage(action_usage());
    let (verb, name) = match args {
        [] => {
            let m = request(
                g,
                &control::Message::new(control::Header { op: "status".into(), ..Default::default() }, Vec::new()),
            )?;
            let st = m
                .header
                .status
                .filter(|s| !s.group.is_empty())
                .ok_or_else(|| Error::msg(tr!("this device is in no group")))?;
            for a in &st.actions {
                println!("{:<16} {}", a.name, action_line(a));
            }
            return Ok(());
        }
        [v, a, d] if v == "off" && flag(a) == Some("on") => {
            let h = control::Header { op: "actions_off".into(), device: d.clone(), ..Default::default() };
            request(g, &control::Message::new(h, Vec::new()))?;
            println!("{}", tr!("The quick actions are off on {}.", d));
            return Ok(());
        }
        [v, a] if v == "off" && flag(a) == Some("all") => {
            let h = control::Header { op: "actions_off".into(), all: true, ..Default::default() };
            request(g, &control::Message::new(h, Vec::new()))?;
            println!("{}", tr!("The quick actions are off on every device of the group."));
            return Ok(());
        }
        [a, d, name] if flag(a) == Some("on") && flag(name).is_none() => {
            let h =
                control::Header { op: "action_on".into(), device: d.clone(), name: name.clone(), ..Default::default() };
            request(g, &control::Message::new(h, Vec::new()))?;
            println!("{}", tr!("{} ran {}.", d, name));
            return Ok(());
        }
        [v] if v == "off" => {
            let m = request(
                g,
                &control::Message::new(control::Header { op: "actions_off".into(), ..Default::default() }, Vec::new()),
            )?;
            // The rights go too, when this runs as root here.
            if let Err(e) = grant(&on_actions(m.header.status.as_ref()))
                && is_root()
            {
                eprintln!("{}", tr!("cbb: the actions are off, but the rights stay: {}", crate::l10n::error_text(&e)));
            }
            println!("{}", tr!("The quick actions are off here."));
            return Ok(());
        }
        [v, name] if v == "remove" => {
            let h = control::Header { op: "action_remove".into(), name: name.clone(), ..Default::default() };
            let m = request(g, &control::Message::new(h, Vec::new()))?;
            grant(&on_actions(m.header.status.as_ref()))?;
            if !actions::PRESETS.contains(&name.as_str()) {
                own_command(name, &[])?;
            }
            println!("{}", tr!("{} is removed.", name));
            return Ok(());
        }
        [v, name, ..] if v == "enable" || v == "disable" || v == "add" => (v.as_str(), name.clone()),
        _ => return Err(usage()),
    };
    let mut a = control::Action { name, on: verb != "disable", ..Default::default() };
    let mut yes = false;
    let mut rest = args[2..].iter();
    while let Some(arg) = rest.next() {
        match flag(arg) {
            _ if arg == "--" && verb == "add" => {
                a.command = rest.by_ref().cloned().collect();
                break;
            }
            Some("yes") if a.on => yes = true,
            _ => return Err(usage()),
        }
    }
    if verb == "add"
        && let Some(why) = actions::check_own(&a.name, &a.command)
    {
        return Err(Error::msg(why));
    }
    if a.on && rootless::is() && !actions::rights(std::slice::from_ref(&a.name)).is_empty() {
        return Err(Error::msg(tr!(
            "{} needs a polkit rule, which only root writes; this device is installed without root, so it runs only the actions that need none",
            a.name
        )));
    }
    if a.on && !yes {
        print!("{}{}", action_warning(&a), tr!("Type yes to turn it on: "));
        std::io::stdout().flush().ok();
        let mut line = String::new();
        std::io::stdin().read_line(&mut line).context(tr!("cannot read the answer"))?;
        if !line.trim().eq_ignore_ascii_case("yes") {
            println!("{}", tr!("Nothing changed."));
            return Err(Error::msg(tr!("the action stays as it was")));
        }
    }
    let h = control::Header { op: "action_set".into(), actions: vec![a.clone()], ..Default::default() };
    let m = request(g, &control::Message::new(h, Vec::new()))?;
    if let Err(e) = grant(&on_actions(m.header.status.as_ref())) {
        if a.on {
            // Without the right the action would only fail; leave it off.
            let off = control::Action { on: false, ..a.clone() };
            let h = control::Header { op: "action_set".into(), actions: vec![off], ..Default::default() };
            let _ = request(g, &control::Message::new(h, Vec::new()));
        }
        return Err(e.context(tr!("giving the service the right to {}", a.name)));
    }
    // The session's agent runs a command only when its user set it here.
    if !a.command.is_empty() {
        own_command(&a.name, &a.command)?;
    }
    println!("{}: {}.", a.name, action_line(&a));
    Ok(())
}

/// Sets, or with none removes, this user's own command of the action name,
/// which the agent of the user's session then runs.
fn own_command(name: &str, command: &[String]) -> Result<()> {
    let Some(dir) = actions::user_config_dir() else {
        return Err(Error::msg(tr!(
            "cannot find this user's settings folder, so the agent of the user's session would not run the command"
        )));
    };
    // Under sudo the folder is another user's: cbb writes it as that user,
    // never with root's rights.
    #[cfg(unix)]
    if let Some((uid, gid, home)) = actions::sudo_user() {
        use std::os::unix::process::CommandExt;
        let exe = std::env::current_exe().map_err(|e| Error::with(tr!("cannot find cbb"), e))?;
        let status = std::process::Command::new(exe)
            .arg("own-command")
            .arg(name)
            .arg("--")
            .args(command)
            .env_clear()
            .env("HOME", &home)
            .env("PATH", "/usr/bin:/bin")
            .current_dir("/")
            .uid(uid)
            .gid(gid)
            .status()
            .map_err(|e| Error::with(tr!("cannot run cbb as the user"), e))?;
        return if status.success() {
            Ok(())
        } else {
            Err(Error::msg(tr!("cannot write the command in this user's settings folder")))
        };
    }
    actions::set_own_command(&dir.join("cbb"), name, command)
}

/// After this device joined, where the service turned everything on: remote paste may
/// press Enter in the session of the user who ran cbb too, by that user's own word
/// beside the service's switch, and the service has the rights of the actions that are
/// on, which an action that was turned off before took from it. Only root gives them;
/// the installer gave them to a new install. What did not work is said, and it is
/// false then.
pub(crate) fn allows_here(g: &Global, what: Allow) -> bool {
    let mut all = true;
    let enter = actions::PasteConsent { enter: true, no_lock_check: false };
    if what != Allow::Rights
        && let Err(e) = own_paste_consent(enter)
    {
        eprintln!("{}", tr!("cbb: remote paste will not press Enter in this session: {}", l10n::error_text(&e)));
        all = false;
    }
    if !is_root() {
        return all;
    }
    let given = match what {
        Allow::Coming => grant(&actions::PRESETS.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>()),
        Allow::Came | Allow::Rights => actions_on(g).and_then(|on| grant(&on)),
    };
    if let Err(e) = given {
        eprintln!("{}", tr!("cbb: some quick actions have no right to run: {}", l10n::error_text(&e)));
        all = false;
    }
    all
}

/// Whether the service has the rights of the actions that are on, as far as the user
/// who runs cbb can tell: most systems show the rule to root alone.
pub(crate) fn rights_stand(g: &Global) -> bool {
    rootless::is()
        || !cfg!(target_os = "linux")
        || actions_on(g).is_ok_and(|on| actions::stands(std::path::Path::new("/"), &on))
}

/// The names of the actions that are on here.
fn actions_on(g: &Global) -> Result<Vec<String>> {
    let status = control::Message::new(group_cli::header("status"), Vec::new());
    request(g, &status).map(|m| on_actions(m.header.status.as_ref()))
}

/// Writes what the user who runs cbb allows a remote paste in the user's
/// session, in that user's settings, never with root's rights: under sudo
/// cbb writes it as that user, and also root's own, which the text
/// console's helper reads.
fn own_paste_consent(c: actions::PasteConsent) -> Result<()> {
    #[cfg(unix)]
    if let Some((uid, gid, home)) = actions::sudo_user() {
        use std::os::unix::process::CommandExt;
        let exe = std::env::current_exe().map_err(|e| Error::with(tr!("cannot find cbb"), e))?;
        let mut cmd = std::process::Command::new(exe);
        cmd.arg("own-paste-consent");
        if c.enter {
            cmd.arg("enter");
        }
        if c.no_lock_check {
            cmd.arg("no-lock-check");
        }
        let status = cmd
            .env_clear()
            .env("HOME", &home)
            .env("PATH", "/usr/bin:/bin")
            .current_dir("/")
            .uid(uid)
            .gid(gid)
            .status()
            .map_err(|e| Error::with(tr!("cannot run cbb as the user"), e))?;
        if !status.success() {
            return Err(Error::msg(tr!("cannot write the consent in this user's settings folder")));
        }
    }
    let dir = actions::own_settings_dir().ok_or_else(|| {
        Error::msg(tr!(
            "cannot find this user's settings folder, so the session would not press Enter or skip the lock check"
        ))
    })?;
    actions::set_paste_consent(&dir, c)
}

/// cbb own-paste-consent [enter] [no-lock-check]: what cbb runs as the user
/// who ran cbb paste-receive with sudo, to write the user's consent.
fn own_paste_consent_cli(args: &[String]) -> Result<()> {
    let mut c = actions::PasteConsent::default();
    for a in args {
        match a.as_str() {
            "enter" => c.enter = true,
            "no-lock-check" => c.no_lock_check = true,
            _ => return Err(cli::usage("cbb own-paste-consent [enter] [no-lock-check]")),
        }
    }
    let dir = actions::user_config_dir()
        .map(|d| d.join("cbb"))
        .ok_or_else(|| Error::msg(tr!("cannot find this user's settings folder")))?;
    actions::set_paste_consent(&dir, c)
}

/// cbb own-command NAME -- [COMMAND...]: what cbb runs as the user who ran
/// it with sudo, to set (or with no command remove) the user's own command.
fn own_command_cli(args: &[String]) -> Result<()> {
    match args {
        [name, sep, command @ ..] if sep == "--" && !name.is_empty() => own_command(name, command),
        _ => Err(cli::usage("cbb own-command NAME -- [COMMAND...]")),
    }
}

/// Writes or removes the polkit rule for the actions in on;
/// a rootless install has none, nor has a system other than Linux.
fn grant(on: &[String]) -> Result<()> {
    if rootless::is() || !cfg!(target_os = "linux") {
        return Ok(());
    }
    // Only root writes the rule; a user's actions that need no right leave it
    // to root, as the polkit directory is not theirs to read.
    if actions::rights(on).is_empty() && !is_root() {
        return Ok(());
    }
    actions::grant(std::path::Path::new("/"), on).map(|_| ())
}

/// The names of the actions a status says are on.
fn on_actions(st: Option<&control::Status>) -> Vec<String> {
    st.iter().flat_map(|s| &s.actions).filter(|a| a.on).map(|a| a.name.clone()).collect()
}

fn is_root() -> bool {
    sys::is_root()
}

/// How an action stands and who may run it, as on a full member.
fn action_line(a: &control::Action) -> String {
    let run = if a.command.is_empty() { String::new() } else { format!(": {}", a.command.join(" ")) };
    if !a.on {
        return format!("off{run}");
    }
    tr!("on, for {}{}", tr!("every device of the group"), run)
}

/// What turning a on lets the group's devices do, and the rights it grants
/// here.
fn action_warning(a: &control::Action) -> String {
    let what = match a.name.as_str() {
        actions::LOCK => tr!("lock this device's screen"),
        actions::SLEEP => tr!("put this device to sleep"),
        actions::REBOOT => tr!("reboot this device, a minute after they ask"),
        actions::SHUTDOWN => tr!("shut this device down, a minute after they ask"),
        actions::CANCEL => tr!("cancel a reboot or shutdown that is pending"),
        actions::RESTART => tr!("restart the CBB service here"),
        actions::LAYOUT => tr!("switch the layout this device's Bluetooth keyboard types in"),
        _ => tr!("run this action here"),
    };
    let what = if a.command.is_empty() {
        what.to_string()
    } else {
        tr!("run {} here as the user signed in", a.command.join(" "))
    };
    let who = tr!("the group's devices");
    let mut s = tr!("Turning {} on lets {} {}, from wherever they are in the group.\n", a.name, who, what);
    let rights = actions::rights(std::slice::from_ref(&a.name));
    if !rights.is_empty() {
        s += tr!("It gives the CBB service these rights, in a polkit rule, and no others:\n");
        for r in rights {
            s += &format!("  {r}\n");
        }
        if !is_root() {
            s += tr!("Writing the rule needs root: run this with sudo.\n");
        }
    }
    s + tr!("Any device of the group can turn it off from afar, and only you turn it on again.\n\n")
}

fn cmd_watch(g: &Global, args: &[String]) -> Result<()> {
    let zero = match args {
        [] => false,
        [a] if a == "-0" => true,
        _ => return Err(cli::usage("cbb watch [-0]")),
    };
    let conn = connect(g)?;
    let mut w = conn.try_clone().context(tr!("cannot reach the service"))?;
    control::write(
        &mut w,
        &control::Message::new(control::Header { op: "watch".into(), ..Default::default() }, Vec::new()),
    )?;
    let mut r = control::Reader::new(conn);
    let first = r.read()?.ok_or_else(|| Error::msg(tr!("the service closed the connection")))?;
    check(first)?;
    let mut last = 0;
    while let Some(mut m) = r.read()? {
        if m.header.op != "write" || m.header.seq <= last {
            continue;
        }
        last = m.header.seq;
        m.payload.push(if zero { 0 } else { b'\n' });
        stdio::whole(&m.payload).context(tr!("cannot write the text"))?;
    }
    Err(Error::msg(tr!("the service stopped")))
}

/// cbb update: checks for and installs the newest signed release
/// (update.rs), and sets automatic updates and the mirror.
fn cmd_update(g: &Global, args: &[String]) -> Result<()> {
    fn update_usage() -> &'static str {
        "cbb update [-check] | -auto [on|off] | -mirror [URL|default]"
    }
    let (mut check, mut timer) = (false, false);
    let (mut auto, mut mirror, mut method): (Option<String>, Option<String>, Option<String>) = (None, None, None);
    let mut i = 0;
    while i < args.len() {
        let value = |i: &mut usize| -> String {
            match args.get(*i + 1) {
                Some(v) if !v.starts_with('-') => {
                    *i += 1;
                    v.clone()
                }
                _ => String::new(),
            }
        };
        match flag(&args[i]) {
            Some("check") => check = true,
            Some("timer") => timer = true,
            Some("auto") => auto = Some(value(&mut i)),
            Some("mirror") => mirror = Some(value(&mut i)),
            Some("installed-by") => method = Some(value(&mut i)),
            _ => return Err(cli::usage(update_usage())),
        }
        i += 1;
    }
    let modes = [check || timer, auto.is_some(), mirror.is_some(), method.is_some()].iter().filter(|b| **b).count();
    if modes > 1 || (check && timer) {
        return Err(cli::usage(update_usage()));
    }
    // Refused before anything on the system is looked at.
    if auto.as_deref().is_some_and(|a| !["", "on", "off"].contains(&a)) {
        return Err(cli::usage("cbb update -auto [on|off]"));
    }
    if method.as_deref().is_some_and(|m| !["get", "brew", "winget", "docker", "package"].contains(&m)) {
        return Err(cli::usage("cbb update -installed-by get|brew|winget|docker|package"));
    }
    // A rootless install's user owns its files and updates it.
    let root = is_root() || rootless::is();
    let need_root = || {
        Err(Error::msg(if cfg!(windows) {
            tr!("run it in a terminal opened as administrator")
        } else {
            tr!("run it with sudo")
        }))
    };
    let (dir, work) = update::paths();
    let mut st = if root { update::load_state(&dir)? } else { update::State::default() };
    let exe = update_os::installed_program()?;
    if let Some(m) = method {
        if !["get", "brew", "winget", "docker", "package"].contains(&m.as_str()) {
            return Err(Error::msg(tr!("-installed-by takes get, brew, winget, docker or package")));
        }
        if !root {
            return need_root();
        }
        st.method = m;
        return update::save_state(&dir, &st);
    }
    let method = update::method(&st);
    if let Some(a) = auto {
        if !root {
            return need_root();
        }
        let on = match a.as_str() {
            "" => {
                println!(
                    "{}",
                    match st.auto {
                        None => "unset",
                        Some(true) => "on",
                        Some(false) => "off",
                    }
                );
                return Ok(());
            }
            "on" => true,
            "off" => false,
            _ => return Err(Error::msg(tr!("-auto takes on or off"))),
        };
        if let Some(how) = update::method_command(&method).filter(|_| on) {
            return Err(Error::msg(tr!("this copy is updated by {}: {}", update::method_name(&method), how)));
        }
        update::set_timer(on, &exe)?;
        st.auto = Some(on);
        update::save_state(&dir, &st)?;
        println!(
            "{}",
            if on {
                tr!("Automatic updates are on: once a day this device checks for a signed release and installs it.")
            } else {
                tr!("Automatic updates are off; cbb update installs a release by hand.")
            }
        );
        return Ok(());
    }
    if let Some(m) = mirror {
        if !root {
            return need_root();
        }
        match m.as_str() {
            "" if st.mirror.is_empty() => {
                println!("{}", tr!("Updates come from GitHub, or {} when GitHub does not answer.", update::MIRROR))
            }
            "" => println!("{}", tr!("Updates come from {}.", st.mirror)),
            "default" => {
                st.mirror.clear();
                update::save_state(&dir, &st)?;
            }
            url => {
                update::Source::mirror(url)?;
                st.mirror = url.trim_end_matches('/').into();
                update::save_state(&dir, &st)?;
            }
        }
        return Ok(());
    }
    if !check && !root {
        return need_root();
    }
    // install.ps1 stops every program in Program Files\cbb, this one too:
    // the update runs from a copy outside it.
    if cfg!(windows) && !check && std::env::var_os("CBB_UPDATE_FROM").is_none() {
        return update_os::update_from_copy(&dir, &exe, args);
    }

    // The timer logs to update.log, each line stamped.
    let log_file = if timer {
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("update.log");
        if std::fs::metadata(&path).map(|m| m.len() > 1 << 20).unwrap_or(false) {
            let _ = std::fs::rename(&path, dir.join("update.log.old"));
        }
        std::fs::OpenOptions::new().create(true).append(true).open(&path).ok().map(std::cell::RefCell::new)
    } else {
        None
    };
    let log = |line: &str| {
        if let Some(f) = &log_file {
            let _ = writeln!(f.borrow_mut(), "{} {line}", stamp(update::now_ms()));
        }
        println!("{line}");
    };
    if timer && !update::due(&st, update::now_ms()) {
        return Ok(());
    }
    let res = (|| -> Result<()> {
        let (roots, sources) = match testbuild::env_os("CBB_RELEASE_DIR") {
            Some(d) => {
                let roots = match testbuild::env_os("CBB_RELEASE_ROOTS") {
                    Some(f) => {
                        let f = std::path::Path::new(&f);
                        let roots = update::read_roots(f)?;
                        eprintln!(
                            "{}",
                            tr!(
                                "cbb: release files are checked against the roots in {}, not the built-in ones (CBB_RELEASE_ROOTS, for tests only)",
                                f.display()
                            )
                        );
                        roots
                    }
                    None => cbb_core::release::pinned_roots(),
                };
                (roots, vec![update::Source::Dir(PathBuf::from(d))])
            }
            None => (cbb_core::release::pinned_roots(), update::Source::defaults(&st.mirror)?),
        };
        let archive = update_os::archive_name().ok_or_else(|| {
            Error::msg(tr!("the release has no archive for {}/{}", std::env::consts::OS, std::env::consts::ARCH))
        })?;
        let status = || -> Result<String> {
            let m = request(
                g,
                &control::Message::new(control::Header { op: "version".into(), ..Default::default() }, Vec::new()),
            )?;
            Ok(m.header.status.map(|s| s.version).unwrap_or_default())
        };
        let healthy = |v: &str, within: Duration| update::wait_healthy(&status, v, within);
        let work =
            if root { work.clone() } else { std::env::temp_dir().join(format!("cbb-update-{}", std::process::id())) };
        update::work_dir(&work)?;
        let link = ServiceLink(g);
        let u = update::Updater {
            work: work.clone(),
            roots,
            sources,
            installed: service::VERSION.into(),
            archive,
            programs: update_os::programs(&exe),
            now_ms: update::now_ms(),
            install: &update::install,
            healthy: &healthy,
            log: &log,
            group: Some(&link),
        };
        let found = u.check(&st);
        if !root {
            let _ = std::fs::remove_dir_all(&work);
        }
        let found = match found {
            Err(e) if timer && e.message().starts_with("this build pins no release keys") => return Ok(()),
            r => r.map_err(|e| update::prefixed(e, tr!("checking for an update")))?,
        };
        let r = &found.release;
        if root {
            st.seen = found.seen.clone();
            st.checked_ms = update::now_ms();
            st.available = if found.newer && !found.failed { r.version.clone() } else { String::new() };
            update::save_state(&dir, &st)?;
            if found.source != update::FROM_GROUP {
                u.archives_for_group(found.source, r);
            }
        }
        let v = service::VERSION;
        let other = update::method_command(&method);
        // The Mac app comes with the service's release, from the package that
        // installed it.
        let app = || u.apply_app(found.source, r, &|pkg| update_os::install_app(pkg, &r.version));
        match () {
            // The service was updated, and its app was not.
            _ if !check && other.is_none() && r.version == v && update_os::app_behind(v) => return app(),
            _ if !found.newer => log(&tr!("CBB {} is the newest release; this device runs {}.", r.version, v)),
            _ if other.is_some() => {
                if !timer {
                    log(&tr!(
                        "CBB {} is available; this device runs {}. This copy is updated by {}: {}",
                        r.version,
                        v,
                        update::method_name(&method),
                        other.unwrap_or_default()
                    ));
                }
            }
            _ if check => {
                let how = if cfg!(windows) { tr!("cbb update, as administrator") } else { tr!("sudo cbb update") };
                log(&tr!("CBB {} is available; this device runs {}. To install it: {}", r.version, v, how))
            }
            _ if v == "dev" => {
                return Err(Error::msg(tr!(
                    "this is a development build; cbb update installs {} only over a release",
                    r.version
                )));
            }
            _ if found.failed && timer => {
                log(&tr!("Skipping {}, which did not start here before; cbb update tries it again.", r.version))
            }
            _ => {
                if found.failed {
                    log(&tr!("{} did not start here before; trying it again.", r.version));
                }
                let res = u.apply(found.source, &mut st, r);
                update::save_state(&dir, &st)?;
                res?;
                if update_os::app_behind(&r.version) {
                    return app();
                }
            }
        }
        Ok(())
    })();
    if let (Err(e), true) = (&res, timer) {
        log(&cbb_core::said!("cbb update: {}", e.for_user()));
    }
    res
}

/// The service as cbb update's link to the group (update::Group), as Go's
/// cbb update asks it: a service that does not run costs nothing but the
/// group's help.
struct ServiceLink<'a>(&'a Global);

impl ServiceLink<'_> {
    fn open(&self, op: &str, wait: Duration) -> Result<(UnixStream, control::Reader<UnixStream>)> {
        let path = if control::is_admin(op) { control::admin_socket(&self.0.socket) } else { self.0.socket.clone() };
        let c = UnixStream::connect(&path).context(tr!("cannot reach the service"))?;
        let _ = c.set_read_timeout(Some(wait));
        let _ = c.set_write_timeout(Some(wait));
        let r = control::Reader::new(c.try_clone().context(tr!("cannot reach the service"))?);
        Ok((c, r))
    }

    fn answer(r: &mut control::Reader<UnixStream>) -> Result<control::Message> {
        check(r.read()?.ok_or_else(|| Error::msg(tr!("the service closed the connection")))?)
    }

    fn ask(&self, op: &str, payload: Vec<u8>) -> Result<control::Message> {
        let (mut c, mut r) = self.open(op, Duration::from_secs(10))?;
        control::write(
            &mut c,
            &control::Message::new(control::Header { op: op.into(), ..Default::default() }, payload),
        )?;
        Self::answer(&mut r)
    }
}

impl update::Group for ServiceLink<'_> {
    fn share(&self, set: &serde_json::value::RawValue) {
        let _ = self.ask("release", set.get().as_bytes().to_vec());
    }

    fn held(&self) -> Result<Box<serde_json::value::RawValue>> {
        let m = self.ask("release_held", Vec::new())?;
        serde_json::from_slice(&m.payload).context(tr!("the service's release does not decode"))
    }

    fn get(&self, sha: &str, size: i64, path: &std::path::Path) -> Result<()> {
        use std::io::Write;
        // The service tries its peers for a while before it answers.
        let (mut c, mut r) = self.open("release_get", Duration::from_secs(15 * 60))?;
        let h = control::Header { op: "release_get".into(), value: sha.into(), ..Default::default() };
        control::write(&mut c, &control::Message::new(h, Vec::new()))?;
        let first = Self::answer(&mut r)?;
        if first.header.part.as_ref().map(|p| p.size) != Some(size) {
            return Err(Error::msg(tr!("the service answered with another file")));
        }
        // Whole or not at all: a download that breaks leaves nothing.
        let mut f = crate::files::Atomic::create(path, 0o644).map_err(|e| e.context(tr!("cannot keep the archive")))?;
        let mut got: i64 = 0;
        loop {
            let m = Self::answer(&mut r)?;
            got += m.payload.len() as i64;
            if got > size {
                return Err(Error::msg(tr!("the service sent more than the archive")));
            }
            f.write_all(&m.payload).context(tr!("cannot keep the archive"))?;
            if m.header.done {
                break;
            }
        }
        if got != size {
            return Err(Error::msg(tr!("the service sent less than the archive")));
        }
        f.commit().map_err(|e| e.context(tr!("cannot keep the archive")))
    }

    fn keep(&self, sha: &str, size: i64, path: &std::path::Path) {
        use std::io::Read;
        let res = (|| -> Result<()> {
            let mut f = std::fs::File::open(path).context(tr!("cannot read the archive"))?;
            let (mut c, mut r) = self.open("release_file", Duration::from_secs(120))?;
            let part = control::Part { size, ..Default::default() };
            let h = control::Header {
                op: "release_file".into(),
                value: sha.into(),
                part: Some(part),
                ..Default::default()
            };
            control::write(&mut c, &control::Message::new(h, Vec::new()))?;
            let mut buf = vec![0; 1 << 20];
            loop {
                let n = f.read(&mut buf).context(tr!("cannot read the archive"))?;
                if n == 0 {
                    break;
                }
                let h = control::Header { op: "data".into(), ..Default::default() };
                control::write(&mut c, &control::Message::new(h, buf[..n].to_vec()))?;
            }
            Self::answer(&mut r).map(|_| ())
        })();
        if let Err(e) = res {
            eprintln!("{}", tr!("cbb: the service did not take the archive to serve to the group: {}", e.for_log()));
        }
    }

    fn want(&self) -> Vec<String> {
        self.ask("release_want", Vec::new())
            .ok()
            .and_then(|m| serde_json::from_slice::<Option<Vec<String>>>(&m.payload).ok().flatten())
            .unwrap_or_default()
    }
}

/// A time in UTC as 2006-01-02T15:04:05Z, for the update log.
fn stamp(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem / 60 % 60, rem % 60)
}

/// The line of `cbb version` that names the core: its version, the ABI of
/// its entry point and, in a release build, the commit it was built from
/// (docs/core-api.md).
fn core_version() -> String {
    use cbb_core::api;
    let source = if api::SOURCE.is_empty() { String::from("unknown") } else { String::from(api::SOURCE) };
    // As the Go cbb's line, which the installers and sign.sh look for.
    format!("rules: the Rust core {}, abi {}, source {source} (built in)", api::VERSION, api::ABI)
}

#[cfg(all(test, feature = "web"))]
#[path = "../tests/common/port.rs"]
mod testport;

#[cfg(test)]
mod tests {
    use super::{control, core_version, help, help_all, help_short, hint, on_actions, qr, terminal_text};

    /// The short help fits one screen of 80 columns, and every command it
    /// and cbb help advanced name is in cbb help all, which cbb help COMMAND
    /// reads.
    #[test]
    fn help_levels() {
        assert!(help_short().lines().count() <= 30, "{}", help_short());
        let all = help_all();
        for text in [help_short(), &all] {
            for line in text.lines() {
                assert!(line.chars().count() <= 92, "too long: {line}");
            }
        }
        assert!(help_short().lines().all(|l| l.chars().count() <= 80));
        let advanced = help(Some("advanced")).unwrap();
        for text in [help_short(), advanced.as_str()] {
            for line in text.lines().filter(|l| l.starts_with("  ") && !l.starts_with("   ")) {
                let cmd = line.split_whitespace().next().unwrap();
                assert!(!help(Some(cmd)).unwrap().is_empty(), "{cmd} is not in cbb help all");
            }
        }
        // The commands systems start are not in the list, and say who starts
        // them.
        for cmd in ["service", "agent", "next"] {
            let text = help(Some(cmd)).unwrap();
            assert!(!all.contains(&format!("\n  {cmd} ")) && text.starts_with(&format!("usage: cbb {cmd}")), "{text}");
            assert!(text.contains("Systems and installers start it."), "{text}");
        }
        assert!(help(Some("frobnicate")).is_err());
        assert!(help(Some("update")).unwrap().contains("update -mirror"));
    }

    #[test]
    fn only_the_actions_that_are_on() {
        assert!(on_actions(None).is_empty());
        let a = |name: &str, on| control::Action { name: name.into(), on, ..Default::default() };
        let st = control::Status {
            actions: vec![a("lock", true), a("sleep", false), a("reboot", true)],
            ..Default::default()
        };
        assert_eq!(on_actions(Some(&st)), ["lock", "reboot"]);
    }

    /// Without systemd (NextPi), the hint names cbb service, not systemctl.
    #[test]
    fn hint_without_systemd() {
        assert_eq!(hint(true, "systemctl --user"), "is it running (systemctl --user status cbb)?");
        assert_eq!(hint(false, "systemctl"), "is it running (start it with cbb service)?");
    }

    /// cbb version names the core's version and the ABI of its entry
    /// point.
    #[test]
    fn names_the_core() {
        let line = core_version();
        assert!(
            line.starts_with(&format!(
                "rules: the Rust core {}, abi {}, source ",
                cbb_core::api::VERSION,
                cbb_core::api::ABI
            )),
            "{line}"
        );
    }

    #[test]
    fn qr_reads_back() {
        // Two modules a line, a quiet zone of two on each side: read the
        // modules back from the colors and compare.
        let url = "http://192.168.1.20:8766/";
        let out = qr(url);
        let code = qrcode::QrCode::with_error_correction_level(url, qrcode::EcLevel::M).unwrap();
        let size = code.width() as i32;
        let lines: Vec<&str> = out.trim_end_matches('\n').split('\n').collect();
        assert_eq!(lines.len() as i32, (size + 4 + 1) / 2);
        for (i, line) in lines.iter().enumerate() {
            let cells: Vec<&str> = line.split("\x1b[").skip(1).collect();
            let cells = &cells[..cells.len() - 1]; // the reset
            assert_eq!(cells.len() as i32, size + 4, "line {i}");
            for (x, cell) in cells.iter().enumerate() {
                let colors: Vec<&str> = cell.trim_end_matches("m▀").split(';').collect();
                for (half, y) in [2 * i as i32, 2 * i as i32 + 1].into_iter().enumerate() {
                    let (mx, my) = (x as i32 - 2, y - 2);
                    let want = mx >= 0
                        && my >= 0
                        && mx < size
                        && my < size
                        && code[(mx as usize, my as usize)] == qrcode::Color::Dark;
                    assert_eq!(colors[half] == "30" || colors[half] == "40", want, "module {mx},{my}");
                }
            }
        }
    }

    #[test]
    fn terminal_text_is_safe() {
        for (input, all, want, dropped) in [
            ("ls -l\n", false, "ls -l", 0),
            ("a\tb", false, "a\tb", 0),
            ("echo \x1b[201~; rm -rf ~\n", false, "echo [201~; rm -rf ~", 0),
            ("x\u{9b}31my\x7f\0", false, "x31my", 0),
            ("one\r\ntwo\nthree\n", false, "one", 2),
            ("one\r\ntwo\nthree\n", true, "one\ntwo\nthree", 0),
            ("\n\nfirst\n", false, "first", 0),
            ("line\rover", false, "lineover", 0),
        ] {
            assert_eq!(terminal_text(input, all), (want.to_string(), dropped), "{input:?}");
        }
    }

    /// cbb update's link to the group over the control sockets: what the
    /// service holds and wants, an archive it sends whole or not at all,
    /// and one handed to it to serve.
    #[cfg(unix)]
    #[test]
    fn the_update_s_link_to_the_service() {
        use super::update::Group as _;
        use std::os::unix::net::UnixListener;

        let dir = std::env::temp_dir().join(format!("cbb-link-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let g = super::Global::at(dir.clone(), dir.join("cbb.sock"));
        let kept = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        for path in [g.socket.clone(), control::admin_socket(&g.socket)] {
            let ln = UnixListener::bind(&path).unwrap();
            let kept = kept.clone();
            std::thread::spawn(move || {
                for c in ln.incoming() {
                    let Ok(mut c) = c else { return };
                    let mut r = control::Reader::new(c.try_clone().unwrap());
                    let Ok(Some(m)) = r.read() else { continue };
                    let h = control::Header::default();
                    let part = |size| control::Header {
                        part: Some(control::Part { size, ..Default::default() }),
                        ..Default::default()
                    };
                    let data = |p: &[u8], done| {
                        control::Message::new(
                            control::Header { op: "reply".into(), done, ..Default::default() },
                            p.to_vec(),
                        )
                    };
                    let answers: Vec<control::Message> = match (m.header.op.as_str(), m.header.value.as_str()) {
                        ("release", _) => vec![control::reply(h, Vec::new())],
                        ("release_held", _) => vec![control::reply(h, br#"{"keys":1}"#.to_vec())],
                        ("release_want", _) => vec![control::reply(h, br#"["abc"]"#.to_vec())],
                        ("release_get", "whole") => {
                            vec![control::partial(part(5)), data(b"hel", false), data(b"lo", true)]
                        }
                        ("release_get", "short") => vec![control::partial(part(5)), data(b"hi", true)],
                        ("release_get", "long") => vec![control::partial(part(5)), data(b"hello!", true)],
                        ("release_get", "other") => vec![control::partial(part(9))],
                        ("release_get", _) => vec![control::failure(&super::Error::msg("no such archive"))],
                        ("release_file", _) => {
                            let size = m.header.part.map(|p| p.size).unwrap_or_default() as usize;
                            let mut got = Vec::new();
                            while got.len() < size {
                                let Ok(Some(d)) = r.read() else { break };
                                got.extend(d.payload);
                            }
                            kept.lock().unwrap().push(got);
                            vec![control::reply(h, Vec::new())]
                        }
                        _ => vec![control::failure(&super::Error::msg("unknown"))],
                    };
                    for a in answers {
                        let _ = control::write(&mut c, &a);
                    }
                }
            });
        }

        let link = super::ServiceLink(&g);
        link.share(&serde_json::value::RawValue::from_string("{}".into()).unwrap());
        assert_eq!(link.held().unwrap().get(), r#"{"keys":1}"#);
        assert_eq!(link.want(), ["abc"]);

        let out = dir.join("archive");
        link.get("whole", 5, &out).unwrap();
        assert_eq!(std::fs::read(&out).unwrap(), b"hello");
        let err = |sha: &str| link.get(sha, 5, &dir.join(sha)).unwrap_err().message().to_string();
        assert!(err("short").contains("less than the archive"), "{}", err("short"));
        assert!(err("long").contains("more than the archive"));
        assert!(err("other").contains("another file"));
        assert!(err("gone").contains("no such archive"));
        assert!(!dir.join("short").exists() && !dir.join("long").exists(), "a broken download leaves nothing");

        std::fs::write(dir.join("served"), b"the archive").unwrap();
        link.keep("abc", 11, &dir.join("served"));
        assert_eq!(kept.lock().unwrap().as_slice(), [b"the archive".to_vec()]);
        // An archive that is not there is not handed on, and says so only
        // in the log.
        link.keep("abc", 11, &dir.join("none"));
        assert_eq!(kept.lock().unwrap().len(), 1);

        // No service: its help costs nothing.
        let none = super::Global::at(dir.clone(), dir.join("gone").join("cbb.sock"));
        let link = super::ServiceLink(&none);
        assert!(link.want().is_empty());
        assert!(link.held().is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A fake service on a Global's sockets in a folder of its own: each
    /// request gets `answer`'s messages.
    #[cfg(unix)]
    pub(crate) fn fake_service(
        name: &str,
        answer: impl Fn(&control::Message) -> Vec<control::Message> + Send + Sync + 'static,
    ) -> super::Global {
        use std::os::unix::net::UnixListener;
        let dir = std::env::temp_dir().join(format!("cbb-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let g = super::Global::at(dir.clone(), dir.join("cbb.sock"));
        let answer = std::sync::Arc::new(answer);
        for path in [g.socket.clone(), control::admin_socket(&g.socket)] {
            let ln = UnixListener::bind(&path).unwrap();
            let answer = answer.clone();
            std::thread::spawn(move || {
                for c in ln.incoming() {
                    let Ok(mut c) = c else { return };
                    let Ok(Some(m)) = control::Reader::new(c.try_clone().unwrap()).read() else { continue };
                    for a in answer(&m) {
                        let _ = control::write(&mut c, &a);
                    }
                }
            });
        }
        g
    }

    /// cbb status asks the service for its status and the devices.
    #[cfg(unix)]
    #[test]
    fn status_through_the_service() {
        let g = fake_service("status", |m| {
            let h = control::Header::default;
            match m.header.op.as_str() {
                "status" => {
                    let status = control::Status { group: "g".into(), ..Default::default() };
                    vec![control::reply(control::Header { status: Some(status), ..h() }, Vec::new())]
                }
                "devices" => vec![control::reply(h(), Vec::new())],
                _ => vec![control::failure(&super::Error::msg("unknown"))],
            }
        });
        super::cmd_status(&g, &[]).unwrap();
        assert!(super::cmd_status(&g, &["-what".to_string()]).is_err_and(|e| super::cli::is_usage(&e)));
        std::fs::remove_dir_all(&g.state).unwrap();
        assert!(super::cmd_status(&super::Global::at(g.state.clone(), g.state.join("gone.sock")), &[]).is_err());
    }

    /// cbb sync and cbb paste-receive ask the service what their words say,
    /// refuse the words that do not go together, and say how things stand.
    #[cfg(unix)]
    #[test]
    fn sync_and_paste_receive_through_the_service() {
        let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::<control::Header>::new()));
        let seen = asked.clone();
        let g = fake_service("sync", move |m| {
            seen.lock().unwrap().push(m.header.clone());
            let paste = control::Paste { on: true, enter: true, ..Default::default() };
            let status =
                control::Status { group: "g".into(), mode: "shared".into(), paste: Some(paste), ..Default::default() };
            vec![control::reply(control::Header { status: Some(status), ..Default::default() }, Vec::new())]
        });
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let last = || asked.lock().unwrap().iter().rev().find(|h| h.op != "status").cloned();

        super::cmd_sync(&g, &a(&["off", "-for", "15m"])).unwrap();
        let h = last().unwrap();
        assert_eq!((h.op.as_str(), h.on, h.for_ms), ("sync", Some(false), 900_000));
        super::cmd_sync(&g, &a(&["-on", "pi", "on"])).unwrap();
        let h = last().unwrap();
        assert_eq!((h.on, h.device.as_str()), (Some(true), "pi"));
        super::cmd_sync(&g, &[]).unwrap();
        for bad in
            [&["-on", "pi"][..], &["on", "-for", "1h"], &["off", "-for", "0s"], &["off", "-for", "x"], &["maybe"]]
        {
            assert!(super::cmd_sync(&g, &a(bad)).is_err(), "{bad:?}");
        }

        super::cmd_paste_receive(&g, &a(&["on", "-enter"])).unwrap();
        let h = last().unwrap();
        assert_eq!((h.op.as_str(), h.name.as_str(), h.enter), ("paste_receive", "on", true));
        super::cmd_paste_receive(&g, &a(&["off", "-all"])).unwrap();
        assert!(last().unwrap().all);
        super::cmd_paste_receive(&g, &a(&["off", "-on", "pi"])).unwrap();
        assert_eq!(last().unwrap().device, "pi");
        super::cmd_paste_receive(&g, &[]).unwrap();
        for bad in [&["off", "-enter"][..], &["on", "-all"], &["off", "-all", "-on", "pi"], &["-what"]] {
            assert!(super::cmd_paste_receive(&g, &a(bad)).is_err(), "{bad:?}");
        }
        std::fs::remove_dir_all(&g.state).unwrap();
    }

    /// The durations as Go writes them, the remote paste line for each
    /// switch, and the update log's time stamps.
    #[test]
    fn durations_paste_lines_and_stamps() {
        use super::go_duration_ms as d;
        assert_eq!(d("1h30m"), Some(5_400_000));
        assert_eq!(d("90s"), Some(90_000));
        assert_eq!(d("250ms"), Some(250));
        assert_eq!(d("0s"), Some(0));
        for bad in ["", "5", "1d", "h", "9223372036854775807h"] {
            assert_eq!(d(bad), None, "{bad}");
        }

        let line = |p: control::Paste| super::paste_line(&p);
        let on = |enter, console| control::Paste {
            on: true,
            enter,
            console,
            targets: vec!["tmux".into()],
            ..Default::default()
        };
        assert!(line(control::Paste::default()).contains("is off"));
        assert!(line(on(true, true)).contains("press Enter, and reach text consoles"));
        assert!(line(on(true, false)).ends_with("and press Enter."));
        assert!(line(on(false, true)).contains("text consoles, without Enter"));
        assert!(line(on(false, false)).ends_with("paste here, without Enter."));
        let unlocked = control::Paste { no_lock_check: true, targets: Vec::new(), ..on(false, false) };
        let l = line(unlocked);
        assert!(l.contains("whether the session is locked") && l.contains("Nothing here can paste yet"), "{l}");

        assert_eq!(super::stamp(0), "1970-01-01T00:00:00Z");
        assert_eq!(super::stamp(951_782_400_000), "2000-02-29T00:00:00Z");
        assert_eq!(super::stamp(1_795_444_496_789), "2026-11-23T14:34:56Z");
        assert_eq!(super::stamp(-1000), "1969-12-31T23:59:59Z");
    }

    /// cbb watch prints each new text once, in order, and ends when the
    /// service stops.
    #[cfg(unix)]
    #[test]
    fn watch_prints_each_text_once() {
        let g = fake_service("watch", |m| {
            let h = control::Header::default;
            let write = |seq, text: &[u8]| {
                control::Message::new(control::Header { op: "write".into(), seq, ..h() }, text.to_vec())
            };
            match m.header.op.as_str() {
                "watch" => vec![
                    control::reply(h(), Vec::new()),
                    write(1, b"one"),
                    write(1, b"one again"),
                    control::Message::new(control::Header { op: "status".into(), seq: 5, ..h() }, Vec::new()),
                    write(2, b"two"),
                ],
                _ => vec![control::failure(&super::Error::msg("unknown"))],
            }
        });
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let e = super::cmd_watch(&g, &[]).unwrap_err();
        assert!(e.to_string().contains("stopped"), "{e}");
        assert!(super::cmd_watch(&g, &a(&["-x"])).is_err());
        std::fs::remove_dir_all(&g.state).unwrap();
    }

    /// cbb action asks the service what its words say (docs/reference/cli.md,
    /// "cbb action"), lists the actions as they stand, and refuses the words
    /// its usage does not take.
    #[cfg(unix)]
    #[test]
    fn action_commands_ask_the_service_what_their_usage_says() {
        let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::<control::Header>::new()));
        let seen = asked.clone();
        let g = fake_service("action", move |m| {
            seen.lock().unwrap().push(m.header.clone());
            // Nothing is on, so no polkit rule is ever written.
            let actions = vec![
                control::Action { name: "lock".into(), ..Default::default() },
                control::Action { name: "backup".into(), command: vec!["/bin/true".into()], ..Default::default() },
            ];
            let status = control::Status { group: "g".into(), actions, ..Default::default() };
            vec![control::reply(control::Header { status: Some(status), ..Default::default() }, Vec::new())]
        });
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let last = || asked.lock().unwrap().last().cloned().unwrap();

        super::cmd_action(&g, &[]).unwrap();
        assert_eq!(last().op, "status");

        super::cmd_action(&g, &a(&["off", "-on", "pi"])).unwrap();
        let h = last();
        assert_eq!((h.op.as_str(), h.device.as_str(), h.all), ("actions_off", "pi", false));
        super::cmd_action(&g, &a(&["off", "-all"])).unwrap();
        let h = last();
        assert_eq!((h.op.as_str(), h.device.as_str(), h.all), ("actions_off", "", true));
        super::cmd_action(&g, &a(&["-on", "pi", "lock"])).unwrap();
        let h = last();
        assert_eq!((h.op.as_str(), h.device.as_str(), h.name.as_str()), ("action_on", "pi", "lock"));
        super::cmd_action(&g, &a(&["off"])).unwrap();
        let h = last();
        assert_eq!((h.op.as_str(), h.device.as_str(), h.all), ("actions_off", "", false));
        // A preset has no command of the user's own to remove.
        super::cmd_action(&g, &a(&["remove", "lock"])).unwrap();
        let h = last();
        assert_eq!((h.op.as_str(), h.name.as_str()), ("action_remove", "lock"));

        super::cmd_action(&g, &a(&["enable", "lock", "-yes"])).unwrap();
        let h = last();
        assert_eq!(h.op, "action_set");
        let want = control::Action { name: "lock".into(), on: true, ..Default::default() };
        assert_eq!(h.actions, vec![want]);
        super::cmd_action(&g, &a(&["enable", "reboot", "-yes"])).unwrap();
        let h = last();
        assert!(h.actions[0].on, "{:?}", h.actions);
        super::cmd_action(&g, &a(&["disable", "lock"])).unwrap();
        let h = last();
        assert_eq!(h.actions, vec![control::Action { name: "lock".into(), ..Default::default() }]);

        let before = asked.lock().unwrap().len();
        for bad in [
            &["what"][..],
            &["enable"],
            &["enable", "reboot", "-any-key", "-yes"],
            &["disable", "lock", "-yes"],
            &["enable", "lock", "phone"],
            &["enable", "lock", "--", "/bin/true"],
            &["off", "-on"],
            &["off", "-sometimes"],
            // A command of the user's own is by its full path, and its name is not a preset's.
            &["add", "backup", "-yes", "--", "true"],
            &["add", "lock", "-yes", "--", "/bin/true"],
            &["add", "Backup", "-yes", "--", "/bin/true"],
            &["add", "backup", "-yes"],
        ] {
            assert!(super::cmd_action(&g, &a(bad)).is_err(), "{bad:?}");
        }
        assert_eq!(asked.lock().unwrap().len(), before, "a refused command asks the service nothing");
        std::fs::remove_dir_all(&g.state).unwrap();
    }

    /// The line of an action and what turning it on lets the admins do, as
    /// docs/reference/cli.md says, with the rights it needs.
    #[test]
    fn an_action_says_who_runs_it_and_what_it_lets_them_do() {
        let act = |name: &str, on, command: &[&str]| control::Action {
            name: name.into(),
            on,
            command: command.iter().map(|s| s.to_string()).collect(),
        };
        assert_eq!(super::action_line(&act("lock", false, &[])), "off");
        assert_eq!(super::action_line(&act("backup", false, &["/bin/b", "-x"])), "off: /bin/b -x");
        assert_eq!(super::action_line(&act("lock", true, &[])), "on, for every device of the group");
        assert_eq!(super::action_line(&act("reboot", true, &[])), "on, for every device of the group");
        assert_eq!(super::action_line(&act("backup", true, &["/bin/b"])), "on, for every device of the group: /bin/b");

        let w = super::action_warning(&act("lock", true, &[]));
        assert!(w.starts_with("Turning lock on lets the group's devices lock this device's screen"), "{w}");
        assert!(
            w.ends_with("Any device of the group can turn it off from afar, and only you turn it on again.\n\n"),
            "{w}"
        );
        assert!(w.contains("  org.freedesktop.login1.lock-sessions\n"), "{w}");
        let w = super::action_warning(&act("restart", true, &[]));
        assert!(!w.contains("polkit"), "restart needs no right: {w}");
        let w = super::action_warning(&act("reboot", true, &[]));
        assert!(!w.contains("hardware"), "{w}");
        assert!(w.contains("reboot this device, a minute after they ask"), "{w}");
        assert!(w.contains("polkit rule"), "{w}");
        for r in crate::actions::rights(&["reboot".to_string()]) {
            assert!(w.contains(&format!("  {r}\n")), "{r}: {w}");
        }
        let w = super::action_warning(&act("shutdown", true, &[]));
        assert!(w.contains("shut this device down"), "{w}");
        for (name, what) in [
            ("sleep", "put this device to sleep"),
            ("cancel-shutdown", "cancel a reboot or shutdown"),
            ("restart", "restart the CBB service here"),
            ("keyboard-layout", "Bluetooth keyboard"),
        ] {
            let w = super::action_warning(&act(name, true, &[]));
            assert!(w.contains(what), "{name}: {w}");
        }
        let w = super::action_warning(&act("backup", true, &["/bin/b", "now"]));
        assert!(w.contains("run /bin/b now here as the user signed in"), "{w}");
    }
}
