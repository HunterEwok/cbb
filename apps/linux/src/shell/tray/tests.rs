// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::time::Instant;

use cbb_desk::api::{AppState, EngineStatusResult};
use cbb_desk::settings::Settings;
use ksni::Tray as _;

use super::*;
use crate::fakes::{FakeEngine, FakeSystem};
use crate::testing::{self, Desk, desk, until};

fn app(engine: Rc<FakeEngine>) -> Rc<App> {
    logged(engine).0
}

/// As app, with the lines of its log.
fn logged(engine: Rc<FakeEngine>) -> (Rc<App>, Rc<RefCell<Vec<String>>>) {
    let (log, lines) = testing::log();
    let settings = Rc::new(Settings::new(None, log.clone()));
    let logic = Box::new(cbb_screens::Screens::default());
    (App::new(engine, logic, Rc::new(FakeSystem::new()), settings, log, crate::guard::spawn()), lines)
}

/// The app's answer that there is a group of this name.
fn group(name: &str) -> AppState {
    AppState { engine: Some(EngineStatusResult { group: name.into(), ..Default::default() }), ..Default::default() }
}

#[gtk::test]
fn the_glyph_in_two_colours() {
    for face in [Face::Alone, Face::Group, Face::Online] {
        let (black, white) = (icon(face, true), icon(face, false));
        assert_eq!(black.data.len(), (black.width * black.height * 4) as usize);
        let solid = |icon: &Icon| icon.data.chunks(4).filter(|p| p[0] == 255).map(|p| p[1]).collect::<Vec<u8>>();
        assert!(!solid(&black).is_empty() && solid(&black).iter().all(|light| *light < 60), "{face:?}");
        assert!(solid(&white).iter().all(|light| *light > 200), "{face:?}");
    }
}

#[gtk::test]
fn the_lines_of_the_menu() {
    let does: Option<Rc<dyn Fn()>> = Some(Rc::new(|| {}));
    let line = |text: &str| Line { text: text.into(), on: None, enabled: true, does: does.clone(), lines: Vec::new() };
    let all = [
        Line { does: None, ..line("state") },
        line(""),
        Line { on: Some(true), ..line("my_sync") },
        Line { does: None, lines: vec![line("inner")], ..line("more") },
    ];
    let shown = Shown { face: Face::Alone, light: false, state: "off".into(), menu: all.iter().map(entry).collect() };
    let told = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let tells = told.clone();
    let tells = Box::new(move |did, token| tells.lock().unwrap().push((did, token)));
    let mut item = Item { icon: icon(shown.face, false), shown, tells };
    assert_eq!((item.title(), item.id(), item.tool_tip().description), ("CBB".into(), ID.into(), "off".into()));
    assert_eq!(item.icon_pixmap().len(), 1);
    let menu = item.menu();
    assert!(matches!(&menu[0], MenuItem::Standard(l) if !l.enabled));
    assert!(matches!(&menu[1], MenuItem::Separator));
    let MenuItem::Checkmark(check) = &menu[2] else { panic!("no mark") };
    assert!(check.checked && check.label == "my__sync");
    (check.activate)(&mut item);
    let MenuItem::SubMenu(more) = &menu[3] else { panic!("no menu in the menu") };
    let MenuItem::Standard(inner) = &more.submenu[0] else { panic!("no line in it") };
    (inner.activate)(&mut item);
    item.activate(0, 0);
    let told = told.lock().unwrap();
    assert_eq!(*told, [(Did::Press(vec![2]), None), (Did::Press(vec![3, 0]), None), (Did::Open, None)]);
    assert!(
        find(&all, &[3, 0]).is_some()
            && find(&all, &[3]).is_none()
            && find(&all, &[9]).is_none()
            && find(&all, &[]).is_none()
    );
}

/// Calls a method of the icon, as the panel does.
async fn panel(
    bus: &gio::DBusConnection,
    icon: &str,
    path: &str,
    interface: &str,
    method: &str,
    with: glib::Variant,
) -> glib::Variant {
    let asks = bus.call_future(Some(icon), path, interface, method, Some(&with), None, gio::DBusCallFlags::NONE, 5000);
    asks.await.expect("the icon answers")
}

/// The number of a line of the menu by its text.
fn number(node: &glib::Variant, text: &str) -> Option<i32> {
    let node = if node.is_type(glib::VariantTy::VARIANT) { node.as_variant()? } else { node.clone() };
    let label = glib::VariantDict::new(Some(&node.child_value(1))).lookup::<String>("label").ok().flatten();
    if label.as_deref() == Some(text) {
        return node.child_value(0).get();
    }
    node.child_value(2).iter().find_map(|child| number(&child, text))
}

/// The whole way: the panel of the desktop shows the icon, and a press in its menu reaches the app.
#[gtk::test]
fn the_panel_shows_the_icon_and_presses_it() {
    // The thread of the panel speaks to the loop of the window.
    glib::MainContext::default().block_on(pressed_in_the_panel());
}

async fn pressed_in_the_panel() {
    let desk = desk(Desk { scheme: 2, ..Desk::default() });
    let engine = FakeEngine::new(AppState::default());
    let app = app(engine.clone());
    app.start();
    let asked = Rc::new(Cell::new(0));
    let opens = asked.clone();
    app.on_window_asked(move || opens.set(opens.get() + 1));
    let over = Rc::new(Cell::new(false));
    let ends = over.clone();
    let tray = Tray::new(&app, move || ends.set(true));
    until("the icon", || desk.with(|d| !d.icons.is_empty())).await;
    let icon = desk.with(|d| d.icons[0].clone());
    let bus = gio::bus_get_future(gio::BusType::Session).await.unwrap();
    let item = "org.kde.StatusNotifierItem";
    // The app opens by itself where there is no group yet.
    until("the first start", || asked.get() > 0).await;
    let before = asked.get();
    // With the word of the panel the window opens in front of the others.
    let word = ("the word",).to_variant();
    panel(&bus, &icon, "/StatusNotifierItem", item, "ProvideXdgActivationToken", word).await;
    panel(&bus, &icon, "/StatusNotifierItem", item, "Activate", (1i32, 1i32).to_variant()).await;
    until("the press", || asked.get() > before).await;
    assert_eq!(super::super::window::TOKEN.take().as_deref(), Some("the word"));
    // The glyph follows the look of the desktop.
    until("the light look", || tray.0.shown.borrow().as_ref().is_some_and(|s| s.light)).await;
    // What changed in the group is in the menu of the panel.
    let state = || tray.0.shown.borrow().as_ref().map(|s| s.state.clone());
    let before = state();
    let group = EngineStatusResult { group: "g".into(), ..EngineStatusResult::default() };
    engine.says(AppState { engine: Some(group), ..AppState::default() });
    until("the group", || state() != before).await;
    let menu = "com.canonical.dbusmenu";
    let layout = (0i32, -1i32, Vec::<String>::new()).to_variant();
    let layout = panel(&bus, &icon, "/MenuBar", menu, "GetLayout", layout).await;
    let quit = number(&layout.child_value(1), "Quit").expect("a line to quit");
    let press = (quit, "clicked", glib::Variant::from_variant(&"".to_variant()), 0u32).to_variant();
    panel(&bus, &icon, "/MenuBar", menu, "Event", press).await;
    until("the end", || over.get()).await;
    tray.end();
}

/// A panel that does not answer keeps neither the app nor its end waiting, and the log says so; once it answers, the
/// icon shows what is so by then.
#[gtk::test]
fn a_silent_panel_keeps_nobody_waiting() {
    glib::MainContext::default().block_on(async {
        let desk = desk(Desk { silent: true, ..Desk::default() });
        let engine = FakeEngine::new(AppState::default());
        let (app, lines) = logged(engine.clone());
        app.start();
        let from = Instant::now();
        let tray = Tray::new(&app, || {});
        assert!(from.elapsed() < GO, "{:?}", from.elapsed());
        until("the icon", || desk.with(|d| !d.icons.is_empty())).await;
        // The loop goes on meanwhile, and the state changes.
        let state = || tray.0.shown.borrow().as_ref().map(|s| s.state.clone()).unwrap();
        let before = state();
        engine.says(group("g"));
        until("the group", || state() != before).await;
        let said = |words: &str| lines.borrow().iter().any(|l| l.contains(words));
        until("the line in the log", || said("no icon in the panel: it does not answer")).await;
        assert!(!tray.0.answered.get());
        desk.panel_answers();
        until("the answer", || tray.0.answered.get()).await;
        let (bus, icon) =
            (gio::bus_get_future(gio::BusType::Session).await.unwrap(), desk.with(|d| d.icons[0].clone()));
        let asks = ("org.kde.StatusNotifierItem", "ToolTip").to_variant();
        let end = Instant::now() + Duration::from_secs(20);
        loop {
            let properties = "org.freedesktop.DBus.Properties";
            let tip = panel(&bus, &icon, "/StatusNotifierItem", properties, "Get", asks.clone()).await;
            if tip.print(false).contains(&state()) {
                break;
            }
            assert!(Instant::now() < end, "the icon says {tip}, not {:?}", state());
            glib::timeout_future(Duration::from_millis(5)).await;
        }
        tray.end();
        assert!(!said("the icon is left in the panel"));
    });
}

/// The app ends at once while a panel has never answered, and soon where one answers no more.
#[gtk::test]
fn ends_beside_a_silent_panel() {
    glib::MainContext::default().block_on(async {
        for answers_first in [false, true] {
            let desk = desk(Desk { silent: !answers_first, ..Desk::default() });
            let engine = FakeEngine::new(AppState::default());
            let (app, lines) = logged(engine.clone());
            app.start();
            let tray = Tray::new(&app, || {});
            until("the icon", || desk.with(|d| !d.icons.is_empty())).await;
            if answers_first {
                until("the answer", || tray.0.answered.get()).await;
                desk.with(|d| d.silent = true);
                desk.panel_restarts();
                until("the icon again", || desk.with(|d| d.icons.len() > 1)).await;
                // The app goes on, whatever the icon shows.
                engine.says(group("g"));
                let shown = tray.0.shown.borrow().clone();
                until("the group", || *tray.0.shown.borrow() != shown).await;
            }
            let from = Instant::now();
            tray.end();
            let took = from.elapsed();
            assert!(took < if answers_first { GO * 3 } else { GO }, "{took:?}");
            let left = lines.borrow().iter().any(|l| l.contains("the icon is left in the panel: it does not answer"));
            assert_eq!(left, answers_first);
        }
    });
}
