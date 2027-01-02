// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How the app does what only the system can (`cbb_desk::system::System`).

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use adw::prelude::*;
use cbb_desk::api::{Notice, error::Kind};
use cbb_desk::engine::Failure;
use cbb_desk::log::Log;
use cbb_desk::model::told::Teller;
use cbb_desk::settings::Settings;
use cbb_desk::system::{Allow, PasteConsent, Refused, System};
use cbb_desk::{Later, aside, t};
use gtk::{gdk, gio, glib};

use super::sign_in::SignIn;
use super::{admin, camera, notes, paper};

/// The desktop that the app runs in.
#[derive(Clone)]
pub struct Desktop(Rc<Inside>);

/// Who hears of it, once somebody does.
type Hears<F> = Option<Rc<F>>;

struct Inside {
    gtk: adw::Application,
    settings: Rc<Settings>,
    log: Rc<Log>,
    window: RefCell<glib::WeakRef<gtk::Window>>,
    updated: RefCell<Hears<dyn Fn()>>,
    active: RefCell<Hears<dyn Fn(bool)>>,
    sign_in: SignIn,
    open_keys: Arc<AtomicBool>,
    places: Arc<admin::Places>,
}

impl Desktop {
    pub fn new(gtk: adw::Application, settings: Rc<Settings>, log: Rc<Log>) -> Desktop {
        Desktop::with(gtk, settings, log, admin::Places::default())
    }

    fn with(gtk: adw::Application, settings: Rc<Settings>, log: Rc<Log>, places: admin::Places) -> Desktop {
        let all = glib::system_config_dirs().into_iter().map(|dir| dir.join("autostart")).collect();
        let sign_in = SignIn { all, own: glib::user_config_dir().join("autostart") };
        let (window, updated, active, open_keys) = Default::default();
        Desktop(Rc::new(Inside {
            gtk,
            settings,
            log,
            window,
            updated,
            active,
            sign_in,
            open_keys,
            places: Arc::new(places),
        }))
    }

    /// The window over which the system's own dialogs stand.
    pub fn set_window(&self, window: &gtk::Window) {
        self.0.window.replace(window.downgrade());
        let this = self.clone();
        window.connect_is_active_notify(move |window| {
            let hears = this.0.active.borrow().clone();
            if let Some(hears) = hears {
                hears(window.is_active());
            }
        });
    }

    fn window(&self) -> Option<gtk::Window> {
        // GTK breaks when a dialog is to stand over a window that was never on the screen.
        self.0.window.borrow().upgrade().filter(WidgetExt::is_mapped)
    }

    /// An update was installed.
    pub fn on_updated(&self, hears: impl Fn() + 'static) {
        self.0.updated.replace(Some(Rc::new(hears)));
    }

    /// The app's window got the keyboard, or lost it.
    pub fn on_active(&self, hears: impl Fn(bool) + 'static) {
        self.0.active.replace(Some(Rc::new(hears)));
    }

    /// Whether the engine in the app keeps its keys without a key of the desktop's; that engine says it.
    pub fn open_keys(&self) -> Arc<AtomicBool> {
        self.0.open_keys.clone()
    }

    /// What the person picked; the log says why where the picker failed.
    fn picked<T>(&self, what: Result<T, glib::Error>) -> Option<T> {
        match what {
            Ok(picked) => Some(picked),
            Err(e) => {
                if !was_closed(&e) {
                    self.0.log.write(&format!("the picker of files: {e}"));
                }
                None
            }
        }
    }
}

/// The person closed the dialog.
fn was_closed(e: &glib::Error) -> bool {
    e.matches(gtk::DialogError::Dismissed) || e.matches(gtk::DialogError::Cancelled)
}

impl System for Desktop {
    fn allow(&self, what: Allow) -> Later<Result<bool, Refused>> {
        // The engine inside the app is no service, and the sandbox runs nothing.
        if cfg!(feature = "inside") {
            return Box::pin(std::future::ready(Ok(false)));
        }
        let details = Teller::new(self.0.settings.clone(), self.0.log.clone()).details();
        let places = self.0.places.clone();
        aside(move || admin::allow(&places, &what, details))
    }

    fn allow_enter(&self, consent: PasteConsent) -> Result<(), String> {
        // The app with the engine inside puts no text in other apps.
        if cfg!(feature = "inside") {
            return Ok(());
        }
        let folder = glib::user_config_dir().join("cbb");
        consent.keep(&folder).map_err(|e| format!("{}: {e}", folder.display()))
    }

    fn keys_lie_open(&self) -> bool {
        self.0.open_keys.load(Ordering::Relaxed)
    }

    fn pick_files(&self, folder: bool) -> Later<Vec<PathBuf>> {
        let this = self.clone();
        Box::pin(async move {
            let (dialog, window) = (gtk::FileDialog::builder().modal(true).build(), this.window());
            if folder {
                let one = this.picked(dialog.select_folder_future(window.as_ref()).await);
                return one.and_then(|f| f.path()).into_iter().collect();
            }
            let files = this.picked(dialog.open_multiple_future(window.as_ref()).await);
            let files = files.into_iter().flat_map(|all| all.iter::<gio::File>().flatten().collect::<Vec<_>>());
            files.filter_map(|f| f.path()).collect()
        })
    }

    fn pick_invitation(&self) -> Later<Option<PathBuf>> {
        let this = self.clone();
        Box::pin(async move {
            let dialog = gtk::FileDialog::builder().modal(true).build();
            this.picked(dialog.open_future(this.window().as_ref()).await)?.path()
        })
    }

    fn save_invitation(&self, text: &str) -> Later<Result<(), Failure>> {
        let (this, text) = (self.clone(), text.to_owned());
        Box::pin(async move {
            let dialog = gtk::FileDialog::builder().modal(true).initial_name("invitation.cbb").build();
            let file = match dialog.save_future(this.window().as_ref()).await {
                Ok(file) => file,
                Err(e) if was_closed(&e) => return Ok(()),
                Err(e) => return Err(not_saved(&e)),
            };
            // The invitation is for one person: nobody else of this computer reads it.
            let private = gio::FileCreateFlags::PRIVATE | gio::FileCreateFlags::REPLACE_DESTINATION;
            let written = file.replace_contents_future(text, None, false, private).await;
            written.map(|_| ()).map_err(|(_, e)| not_saved(&e))
        })
    }

    fn copy_text(&self, text: &str) {
        if let Some(display) = gdk::Display::default() {
            display.clipboard().set_text(text);
        }
    }

    fn browse(&self, link: &str) {
        let (this, launcher) = (self.clone(), gtk::UriLauncher::new(link));
        glib::spawn_future_local(async move {
            if let Err(e) = launcher.launch_future(this.window().as_ref()).await {
                this.0.log.write(&format!("the browser: {e}"));
            }
        });
    }

    fn has_camera(&self) -> bool {
        camera::is_there()
    }

    fn updates_itself(&self) -> bool {
        !cfg!(feature = "inside")
    }

    fn update(&self) -> Later<Result<(), Failure>> {
        let this = self.clone();
        Box::pin(async move {
            let details = Teller::new(this.0.settings.clone(), this.0.log.clone()).details();
            let places = this.0.places.clone();
            aside(move || admin::update(&places, details)).await?;
            let updated = this.0.updated.borrow().clone();
            if let Some(updated) = updated {
                updated();
            }
            Ok(())
        })
    }

    fn opens_at_sign_in(&self) -> Option<bool> {
        if cfg!(feature = "inside") { Some(self.0.settings.opens_at_sign_in()) } else { self.0.sign_in.is_on() }
    }

    #[cfg(not(feature = "inside"))]
    fn set_opens_at_sign_in(&self, on: bool) -> Later<Result<(), Failure>> {
        let set = self.0.sign_in.set(on).map_err(|e| no_sign_in(&e));
        Box::pin(std::future::ready(set))
    }

    /// The sandbox reaches no autostart folder: the desktop keeps the entry.
    #[cfg(feature = "inside")]
    fn set_opens_at_sign_in(&self, on: bool) -> Later<Result<(), Failure>> {
        use super::portal;
        let settings = self.0.settings.clone();
        Box::pin(async move {
            let bus = portal::bus().await.map_err(|e| no_sign_in(&e))?;
            let options = glib::VariantDict::new(None);
            options.insert("autostart", on);
            options.insert("commandline", vec!["cbb-desktop".to_owned(), super::QUIET.to_owned()]);
            let asked =
                portal::ask(&bus, "Background", "RequestBackground", vec!["".to_variant()], None, options).await;
            let is_on = match asked {
                Ok(results) => results.lookup::<bool>("autostart").ok().flatten() == Some(true),
                Err(portal::Refused::Declined) => false,
                Err(e) => return Err(no_sign_in(&e)),
            };
            settings.set_opens_at_sign_in(is_on);
            if is_on == on { Ok(()) } else { Err(no_sign_in(&"the desktop did not allow it")) }
        })
    }

    fn notify(&self, refusal: &Notice, text: &str, can_allow: bool) {
        let why = refusal.args.get("why").filter(|_| can_allow);
        self.0.gtk.send_notification(Some(&notes::name(&refusal.id)), &notes::of(text, why.map(String::as_str)));
    }

    fn take_back(&self, ids: &[String]) {
        for id in ids {
            self.0.gtk.withdraw_notification(&notes::name(id));
        }
    }

    fn print_recovery(&self, lines: &[String], modules: &[String]) -> Later<Result<(), Failure>> {
        let (this, lines, modules) = (self.clone(), lines.to_vec(), modules.to_vec());
        // The system's dialog runs a loop of its own, so nothing of the app is on the stack then.
        Box::pin(async move {
            glib::timeout_future(std::time::Duration::ZERO).await;
            paper::print(this.window().as_ref(), &lines, &modules)
        })
    }

    fn downloads(&self) -> PathBuf {
        glib::user_special_dir(glib::UserDirectory::Downloads).unwrap_or_else(|| glib::home_dir().join("Downloads"))
    }

    fn incoming(&self) -> PathBuf {
        glib::user_cache_dir().join("cbb/incoming")
    }
}

fn no_sign_in(e: &dyn std::fmt::Display) -> Failure {
    Failure::new("app/sign_in", Kind::Failed, "The autostart entry was not changed.", e.to_string())
}

fn not_saved(e: &glib::Error) -> Failure {
    super::said(t!("The files were not saved. Free some space on this device, then try again."), e)
}

#[cfg(test)]
mod tests;
