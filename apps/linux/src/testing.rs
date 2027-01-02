// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the tests of the parts share: a desktop on the session's bus, and the
//! work of a window's thread. They run under a display and a bus of their
//! own (docs/testing.md).

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write;
use std::os::fd::AsFd;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError, mpsc};
use std::time::{Duration, Instant};

use cbb_desk::log::Log;
use gtk::gio::prelude::*;
use gtk::{gio, glib};

/// A log and what was written to it.
pub fn log() -> (Rc<Log>, Rc<RefCell<Vec<String>>>) {
    let lines: Rc<RefCell<Vec<String>>> = Rc::default();
    let (log, keeps) = (Rc::new(Log::new(None)), lines.clone());
    log.also(move |line| keeps.borrow_mut().push(line.to_owned()));
    (log, lines)
}

/// Runs a future with a loop of its own, as the window's thread has one.
pub fn wait<T>(future: impl Future<Output = T>) -> T {
    let context = glib::MainContext::new();
    context.with_thread_default(|| context.block_on(future)).expect("the loop is this thread's")
}

/// Waits until something is so, while the loop goes on.
pub async fn until(what: &str, is: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while !is() {
        assert!(Instant::now() < end, "{what} did not come");
        glib::timeout_future(Duration::from_millis(5)).await;
    }
}

/// How the desktop behaves, and what it was asked.
#[derive(Default)]
pub struct Desk {
    /// The answer to a request: 0 yes, 1 the person said no, 2 something broke.
    pub answer: u32,
    /// The methods themselves fail.
    pub broken: bool,
    pub autostart: bool,
    pub secret: Vec<u8>,
    pub scheme: u32,
    pub asked: Vec<String>,
    /// The panel takes an icon without an answer until [`Held::panel_answers`].
    pub silent: bool,
    /// The icons that came to the panel.
    pub icons: Vec<String>,
}

static DESK: Mutex<Option<Desk>> = Mutex::new(None);
/// The loop of the desktop's thread, and its connection.
static RUNS: OnceLock<(glib::MainContext, gio::DBusConnection)> = OnceLock::new();

thread_local! {
    /// The calls that a silent panel has yet to answer, on the desktop's thread.
    static WAITS: RefCell<Vec<gio::DBusMethodInvocation>> = const { RefCell::new(Vec::new()) };
}

/// What a test has of the desktop: no other test has it at the same time.
pub struct Held {
    _one: MutexGuard<'static, ()>,
}

/// The desktop of the session, made when the first test asks for it.
pub fn desk(desk: Desk) -> Held {
    static ONE: Mutex<()> = Mutex::new(());
    static MADE: OnceLock<()> = OnceLock::new();
    let held = Held { _one: ONE.lock().unwrap_or_else(PoisonError::into_inner) };
    *DESK.lock().unwrap_or_else(PoisonError::into_inner) = Some(desk);
    MADE.get_or_init(|| {
        let (ready, is) = mpsc::channel();
        std::thread::spawn(move || serve(&ready));
        is.recv().expect("the desktop runs: start the tests with dbus-run-session");
    });
    held
}

impl Held {
    pub fn with<T>(&self, of: impl FnOnce(&mut Desk) -> T) -> T {
        with(of)
    }

    pub fn asked(&self, what: &str) -> bool {
        self.with(|desk| desk.asked.iter().any(|a| a.contains(what)))
    }

    /// The silent panel answers what it was asked, and everything from now on.
    pub fn panel_answers(&self) {
        self.with(|desk| desk.silent = false);
        RUNS.get().expect("the desktop runs").0.invoke(|| WAITS.take().into_iter().for_each(|c| c.return_value(None)));
    }

    /// The panel starts again: the icons come to it once more.
    pub fn panel_restarts(&self) {
        let (_, bus) = RUNS.get().expect("the desktop runs");
        name(bus, "ReleaseName", &(PANEL,).to_variant());
        name(bus, "RequestName", &(PANEL, 4u32).to_variant());
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        self.panel_answers();
    }
}

fn with<T>(of: impl FnOnce(&mut Desk) -> T) -> T {
    of(DESK.lock().unwrap_or_else(PoisonError::into_inner).as_mut().expect("a test has the desktop"))
}

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PANEL: &str = "org.kde.StatusNotifierWatcher";
const OBJECT: &str = "/org/freedesktop/portal/desktop";
const SEEN: &str = r#"<node>
<interface name="org.freedesktop.portal.Secret">
  <method name="RetrieveSecret"><arg type="h" direction="in"/><arg type="a{sv}" direction="in"/><arg type="o" direction="out"/></method>
</interface>
<interface name="org.freedesktop.portal.Camera">
  <method name="AccessCamera"><arg type="a{sv}" direction="in"/><arg type="o" direction="out"/></method>
  <method name="OpenPipeWireRemote"><arg type="a{sv}" direction="in"/><arg type="h" direction="out"/></method>
  <property name="IsCameraPresent" type="b" access="read"/>
</interface>
<interface name="org.freedesktop.portal.Background">
  <method name="RequestBackground"><arg type="s" direction="in"/><arg type="a{sv}" direction="in"/><arg type="o" direction="out"/></method>
</interface>
<interface name="org.freedesktop.portal.Settings">
  <method name="ReadOne"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="v" direction="out"/></method>
</interface>
<interface name="org.freedesktop.portal.OpenURI">
  <method name="OpenURI"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="a{sv}" direction="in"/><arg type="o" direction="out"/></method>
  <property name="version" type="u" access="read"/>
</interface>
<interface name="org.freedesktop.Notifications">
  <method name="Notify"><arg type="s" direction="in"/><arg type="u" direction="in"/><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="as" direction="in"/><arg type="a{sv}" direction="in"/><arg type="i" direction="in"/><arg type="u" direction="out"/></method>
  <method name="CloseNotification"><arg type="u" direction="in"/></method>
</interface>
<interface name="org.kde.StatusNotifierWatcher">
  <method name="RegisterStatusNotifierItem"><arg type="s" direction="in"/></method>
  <method name="RegisterStatusNotifierHost"><arg type="s" direction="in"/></method>
  <property name="IsStatusNotifierHostRegistered" type="b" access="read"/>
  <property name="ProtocolVersion" type="i" access="read"/>
  <property name="RegisteredStatusNotifierItems" type="as" access="read"/>
</interface>
</node>"#;

/// The portals, the notifications and the panel of a desktop, on a thread and a connection of their own.
fn serve(ready: &mpsc::Sender<()>) {
    let context = glib::MainContext::new();
    _ = context.with_thread_default(|| {
        let none = gio::Cancellable::NONE;
        let address = gio::dbus_address_get_for_bus_sync(gio::BusType::Session, none).expect("a session bus");
        let flags = gio::DBusConnectionFlags::AUTHENTICATION_CLIENT | gio::DBusConnectionFlags::MESSAGE_BUS_CONNECTION;
        let bus = gio::DBusConnection::for_address_sync(&address, flags, None, none).expect("the session bus");
        let node = gio::DBusNodeInfo::for_xml(SEEN).expect("the interfaces read");
        for (path, interface) in [
            (OBJECT, "org.freedesktop.portal.Secret"),
            (OBJECT, "org.freedesktop.portal.Camera"),
            (OBJECT, "org.freedesktop.portal.Background"),
            (OBJECT, "org.freedesktop.portal.Settings"),
            (OBJECT, "org.freedesktop.portal.OpenURI"),
            ("/org/freedesktop/Notifications", "org.freedesktop.Notifications"),
            ("/StatusNotifierWatcher", PANEL),
        ] {
            let interface = node.lookup_interface(interface).expect("it is above");
            let answers = |bus: gio::DBusConnection,
                           sender: Option<&str>,
                           _: &str,
                           _: Option<&str>,
                           method: &str,
                           arguments: glib::Variant,
                           call: gio::DBusMethodInvocation| {
                answer(&bus, sender.unwrap_or_default(), method, &arguments, call);
            };
            let property = |_: gio::DBusConnection, _: Option<&str>, _: &str, _: &str, name: &str| match name {
                "ProtocolVersion" => 0i32.to_variant(),
                "version" => 3u32.to_variant(),
                "RegisteredStatusNotifierItems" => Vec::<String>::new().to_variant(),
                _ => true.to_variant(),
            };
            bus.register_object(path, &interface).method_call(answers).property(property).build().expect("registered");
        }
        for one in [PORTAL, "org.freedesktop.Notifications", PANEL] {
            name(&bus, "RequestName", &(one, 4u32).to_variant());
        }
        _ = RUNS.set((context.clone(), bus));
        _ = ready.send(());
        glib::MainLoop::new(Some(&context), false).run();
    });
}

/// Takes a name on the bus, or gives it back.
fn name(bus: &gio::DBusConnection, method: &str, with: &glib::Variant) {
    let to = "org.freedesktop.DBus";
    let (path, flags) = ("/org/freedesktop/DBus", gio::DBusCallFlags::NONE);
    let did = bus.call_sync(Some(to), path, to, method, Some(with), None, flags, 5000, gio::Cancellable::NONE);
    assert_eq!(did.expect("an answer").get::<(u32,)>(), Some((1,)), "{method} {with}: it is somebody else's here");
}

fn answer(
    bus: &gio::DBusConnection,
    sender: &str,
    method: &str,
    arguments: &glib::Variant,
    call: gio::DBusMethodInvocation,
) {
    let (broken, code) = with(|desk| {
        desk.asked.push(format!("{method} {arguments}"));
        (desk.broken, desk.answer)
    });
    if broken {
        return call.return_dbus_error("org.freedesktop.portal.Error.Failed", "the desktop broke");
    }
    let mut results: HashMap<&str, glib::Variant> = HashMap::new();
    let path = match method {
        "RetrieveSecret" => {
            let fds = call.message().unix_fd_list().expect("a descriptor comes");
            let mut out = std::fs::File::from(fds.get(0).expect("the first one"));
            out.write_all(&with(|desk| desk.secret.clone())).expect("the secret goes");
            arguments.child_value(1)
        }
        "AccessCamera" => arguments.child_value(0),
        "RequestBackground" => {
            results.insert("autostart", with(|desk| desk.autostart).to_variant());
            arguments.child_value(1)
        }
        "OpenURI" => arguments.child_value(2),
        "OpenPipeWireRemote" => {
            let null = std::fs::File::open("/dev/null").expect("it opens");
            let fds = gio::UnixFDList::new();
            fds.append(null.as_fd()).expect("it goes along");
            let handle = glib::Variant::tuple_from_iter([glib::variant::Handle(0).to_variant()]);
            return call.return_value_with_unix_fd_list(Some(&handle), Some(&fds));
        }
        "ReadOne" => {
            let scheme = with(|desk| desk.scheme).to_variant();
            return call.return_value(Some(&glib::Variant::tuple_from_iter([glib::Variant::from_variant(&scheme)])));
        }
        "Notify" => return call.return_value(Some(&(7u32,).to_variant())),
        "RegisterStatusNotifierItem" => {
            let silent = with(|desk| {
                desk.icons.push(arguments.child_value(0).get().expect("a name"));
                desk.silent
            });
            return if silent { WAITS.with_borrow_mut(|all| all.push(call)) } else { call.return_value(None) };
        }
        _ => return call.return_value(None),
    };
    let options = glib::VariantDict::new(Some(&path));
    let token: String = options.lookup("handle_token").expect("text").expect("a token");
    let request = format!("{OBJECT}/request/{}/{token}", sender.trim_start_matches(':').replace('.', "_"));
    let handle = glib::variant::ObjectPath::try_from(request.clone()).expect("a path");
    call.return_value(Some(&(handle,).to_variant()));
    let said = (code, results).to_variant();
    bus.emit_signal(Some(sender), &request, "org.freedesktop.portal.Request", "Response", Some(&said))
        .expect("it goes");
}
