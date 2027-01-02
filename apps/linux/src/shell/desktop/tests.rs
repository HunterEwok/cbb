// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::cell::Cell;
use std::time::Duration;

use super::*;
use crate::fakes::Folder;
use crate::testing::{Desk, desk, log, until};

fn desktop() -> (Desktop, Rc<RefCell<Vec<String>>>, gtk::Window) {
    let (log, lines) = log();
    let none = admin::Places { cbb: Vec::new(), pkexec: Vec::new(), ..Default::default() };
    let gtk =
        adw::Application::builder().application_id("tools.cbb.Test").flags(gio::ApplicationFlags::NON_UNIQUE).build();
    let desktop = Desktop::with(gtk, Rc::new(Settings::new(None, log.clone())), log, none);
    let window = gtk::Window::new();
    desktop.set_window(&window);
    window.present();
    (desktop, lines, window)
}

/// What the person does in the system's dialog for files, as soon as it is there.
#[allow(deprecated)]
fn answers(response: gtk::ResponseType, file: Option<PathBuf>) {
    glib::spawn_future_local(async move {
        let dialog = || {
            let all = gtk::Window::list_toplevels();
            all.into_iter().filter_map(|w| w.downcast::<gtk::FileChooserDialog>().ok()).find(|d| d.is_visible())
        };
        until("the dialog", || dialog().is_some()).await;
        let dialog = dialog().unwrap();
        if let Some(file) = file {
            let chosen = gio::File::for_path(file);
            // The dialog takes it only after it read the folder that it began with.
            for _ in 0..50 {
                if dialog.action() == gtk::FileChooserAction::Save {
                    dialog.set_current_folder(chosen.parent().as_ref()).unwrap();
                    dialog.set_current_name(&chosen.basename().unwrap().to_string_lossy());
                } else {
                    dialog.set_file(&chosen).unwrap();
                }
                glib::timeout_future(Duration::from_millis(200)).await;
                if dialog.file().is_some_and(|f| f.path() == chosen.path()) {
                    break;
                }
            }
        }
        // GTK breaks when its dialog goes while it still reads the folder.
        glib::timeout_future(Duration::from_millis(400)).await;
        dialog.response(response);
    });
}

#[gtk::test]
async fn the_person_picks_files() {
    let (desktop, lines, _window) = desktop();
    let folder = Folder::new();
    let file = folder.join("a.txt");
    std::fs::write(&file, "a").unwrap();
    answers(gtk::ResponseType::Accept, Some(file.clone()));
    assert_eq!(desktop.pick_files(false).await, std::slice::from_ref(&file));
    answers(gtk::ResponseType::Accept, Some(file.clone()));
    assert_eq!(desktop.pick_invitation().await, Some(file));
    answers(gtk::ResponseType::Cancel, None);
    assert!(desktop.pick_files(true).await.is_empty());
    answers(gtk::ResponseType::Cancel, None);
    assert_eq!(desktop.pick_invitation().await, None);
    answers(gtk::ResponseType::Cancel, None);
    assert!(desktop.save_invitation("x").await.is_ok());
    assert!(lines.borrow().is_empty(), "{:?}", lines.borrow());
}

#[gtk::test]
async fn nobody_else_reads_a_saved_invitation() {
    use std::os::unix::fs::PermissionsExt;
    let (desktop, _, _window) = desktop();
    let folder = Folder::new();
    let file = folder.join("mine.cbb");
    answers(gtk::ResponseType::Accept, Some(file.clone()));
    desktop.save_invitation("cbb://join#x").await.unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "cbb://join#x");
    assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o077, 0);
    let e = glib::Error::new(gio::IOErrorEnum::NoSpace, "full");
    assert!(matches!(not_saved(&e), Failure::Said(_, cause) if cause.contains("full")));
    assert!(desktop.picked::<()>(Err(e)).is_none());
}

#[gtk::test]
async fn what_it_gives_to_the_desktop() {
    let desk = desk(Desk::default());
    let (desktop, lines, _window) = desktop();
    desktop.copy_text("123-456");
    let board = gdk::Display::default().unwrap().clipboard();
    assert_eq!(board.read_text_future().await.unwrap().as_deref(), Some("123-456"));
    // GTK 4.14 gives a link to the portal, a newer one outside a sandbox to the browser itself (test.sh).
    let browser = std::env::var_os("CBB_TEST_BROWSER").expect("run the tests with test.sh");
    let opened = || std::fs::read_to_string(&browser).unwrap_or_default().contains("https://cbb.tools");
    desktop.browse("https://cbb.tools");
    until("the link", || desk.asked("https://cbb.tools") || opened()).await;
    assert!(lines.borrow().is_empty(), "{:?}", lines.borrow());
    desk.with(|d| d.broken = true);
    desktop.browse("nobody-opens-it:link");
    until("a word on the browser", || !lines.borrow().is_empty()).await;
    assert!(lines.borrow()[0].contains("the browser: "));
    desk.with(|d| d.broken = false);
    assert!(desktop.incoming().ends_with("cbb/incoming") && desktop.downloads().is_absolute());
    assert_eq!(desktop.updates_itself(), cfg!(not(feature = "inside")));

    // A refused command, with a button where the person can allow it, until it is over.
    let app = &desktop.0.gtk;
    app.register(gio::Cancellable::NONE).unwrap();
    let mut notice = Notice { id: "n1".into(), ..Notice::default() };
    notice.args.insert("why".into(), "paste_off".into());
    desktop.notify(&notice, "Mac wants to paste", true);
    until("the notification", || desk.asked("Notify")).await;
    assert!(desk.asked("Mac wants to paste") && desk.asked("app.allow"));
    desktop.take_back(&["n1".into()]);
    until("its end", || desk.asked("CloseNotification")).await;
}

#[gtk::test]
async fn it_hears_of_its_window() {
    let (desktop, _, window) = desktop();
    let active = Rc::new(Cell::new(0));
    window.notify("is-active");
    let hears = active.clone();
    desktop.on_active(move |now| hears.set(hears.get() + 1 + i32::from(now)));
    window.notify("is-active");
    assert!(active.get() > 0);
    desktop.on_updated(|| {});
}

/// Without a program in the installer's place nothing is run.
#[gtk::test]
async fn an_update_without_an_installed_cbb_says_so() {
    let (desktop, _, _window) = desktop();
    assert!(matches!(desktop.update().await, Err(Failure::Said(text, _)) if text.contains("install it again")));
}

#[cfg(feature = "inside")]
#[gtk::test]
async fn the_desktop_keeps_the_sign_in_of_a_sandbox() {
    let desk = desk(Desk { autostart: true, ..Desk::default() });
    let (desktop, _, _window) = desktop();
    desktop.set_opens_at_sign_in(true).await.unwrap();
    assert!(desk.asked("'cbb-desktop', '--quiet'"));
    assert_eq!(desktop.opens_at_sign_in(), Some(true));
    desk.with(|d| d.autostart = false);
    desktop.set_opens_at_sign_in(false).await.unwrap();
    assert_eq!(desktop.opens_at_sign_in(), Some(false));
    for answer in [1, 2] {
        desk.with(|d| d.answer = answer);
        assert!(matches!(desktop.set_opens_at_sign_in(true).await, Err(Failure::Engine(e)) if e.code == "app/sign_in"));
    }
    assert!(desktop.has_camera());
}
