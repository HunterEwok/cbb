// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use gtk::gio;

use cbb_desk::kids;

use crate::testing::until;
use crate::ui::{Dragging, button, column, field, label, row};

use super::*;

type Heard = Rc<RefCell<Vec<String>>>;

/// The part in a window, and what it says.
fn shown(make: impl FnOnce(&Heard) -> Node) -> (Live, Heard, gtk::Window) {
    let heard = Heard::default();
    let live = patch(None, Rc::new(make(&heard)));
    let window = gtk::Window::builder().child(&live.widget).build();
    window.present();
    (live, heard, window)
}

fn says(heard: &Heard, text: &str) -> impl Fn() + Clone + use<> {
    let (heard, text) = (heard.clone(), text.to_owned());
    move || heard.borrow_mut().push(text.clone())
}

fn hears<T: IsA<gtk::EventController> + IsA<glib::Object>>(live: &Live) -> Vec<T> {
    let all = live.widget.observe_controllers();
    all.iter::<glib::Object>().filter_map(|c| c.ok()?.downcast().ok()).collect()
}

fn key(live: &Live, key: gdk::Key, held: gdk::ModifierType) -> bool {
    let keys: Vec<gtk::EventControllerKey> = hears(live);
    keys.last().unwrap().emit_by_name("key-pressed", &[&glib::translate::IntoGlib::into_glib(key), &0u32, &held])
}

fn open(live: &Live) -> Option<gtk::PopoverMenu> {
    let mut kid = live.widget.first_child();
    while let Some(w) = kid {
        if let Some(menu) = w.downcast_ref::<gtk::PopoverMenu>() {
            return Some(menu.clone());
        }
        kid = w.next_sibling();
    }
    None
}

#[gtk::test]
async fn a_menu_opens_by_each_way_and_does_what_its_line_says() {
    let (live, heard, _window) = shown(|heard| {
        let (send, all) = (says(heard, "send"), says(heard, "all"));
        label("A device").menu(move || {
            vec![
                menu::line("Send", send.clone()),
                menu::line("Sync", || ()).on(true),
                menu::between(),
                menu::says("Nobody"),
                menu::says("More").lines(vec![menu::line("All", all.clone())]),
            ]
        })
    });
    let click: gtk::GestureClick = hears(&live).into_iter().find(|c: &gtk::GestureClick| c.button() == 3).unwrap();
    let hold: gtk::GestureLongPress = hears(&live).pop().unwrap();
    assert!(hold.is_touch_only());
    let ways: [&dyn Fn(); 4] = [
        &|| click.emit_by_name("pressed", &[&1i32, &2f64, &2f64]),
        &|| hold.emit_by_name("pressed", &[&2f64, &2f64]),
        &|| assert!(key(&live, gdk::Key::Menu, gdk::ModifierType::empty())),
        &|| assert!(key(&live, gdk::Key::F10, gdk::ModifierType::SHIFT_MASK)),
    ];
    for opens in ways {
        opens();
        let menu = open(&live).expect("the menu");
        assert!(menu.activate_action("cbb-menu.line1", None).is_ok());
        assert!(menu.activate_action("cbb-menu.line4", None).is_ok());
        assert_eq!(heard.take(), ["send", "all"]);
        menu.popdown();
        until("the menu is gone", || open(&live).is_none()).await;
    }
}

#[gtk::test]
fn a_menu_shows_what_is_so_and_what_cannot_be_pressed() {
    let (live, ..) = shown(|_| label("A device"));
    let menu = menu::open(&live.widget, &[menu::says("Nobody"), menu::line("Sync", || ()).on(true)], None);
    let model = menu.menu_model().unwrap().item_link(0, gio::MENU_LINK_SECTION).unwrap();
    let text = |i| model.item_attribute_value(i, gio::MENU_ATTRIBUTE_LABEL, None).and_then(|t| t.get::<String>());
    assert_eq!([text(0), text(1)], [Some("Nobody".into()), Some("Sync".into())]);
    menu.unparent();
}

#[gtk::test]
fn a_part_takes_the_keys_that_are_its_own() {
    let (live, heard, _window) = shown(|heard| {
        let heard = heard.clone();
        label("x").keys(move |chord| {
            let took = chord.ctrl && chord.key == Key::Char('f');
            heard.borrow_mut().push(format!("{took} {}", chord.alt));
            took
        })
    });
    let touched = Rc::new(Cell::new(0));
    let t = touched.clone();
    cbb_desk::ui::on_touch(Rc::new(move || t.set(t.get() + 1)));
    assert!(key(&live, gdk::Key::F, gdk::ModifierType::CONTROL_MASK));
    assert!(!key(&live, gdk::Key::f, gdk::ModifierType::ALT_MASK));
    assert!(!key(&live, gdk::Key::Menu, gdk::ModifierType::empty()), "it has no menu");
    assert_eq!(heard.take(), ["true false", "false true", "false false"]);
    assert_eq!(touched.get(), 1, "only what was taken draws the window again");
}

#[gtk::test]
fn enter_in_a_field_goes_on() {
    let (live, heard, _window) = shown(|heard| {
        let enters = says(heard, "enter");
        let mut node = field("12", |_| ());
        if let Kind::Field(f) = &mut node.kind {
            f.enters = Some(Rc::new(enters));
        }
        node
    });
    live.widget.emit_by_name::<()>("activate", &[]);
    assert_eq!(heard.take(), ["enter"]);
}

#[gtk::test]
fn files_that_are_dropped_on_a_device_go_to_it() {
    let (live, heard, _window) = shown(|heard| {
        let heard = heard.clone();
        label("x").takes_files(move |files| heard.borrow_mut().push(format!("{files:?}")))
    });
    let target: gtk::DropTarget = hears(&live).pop().unwrap();
    let drop = |files: &[gio::File]| -> bool {
        let value = glib::BoxedValue(gdk::FileList::from_array(files).to_value());
        target.emit_by_name("drop", &[&value, &0f64, &0f64])
    };
    assert!(drop(&[gio::File::for_path("/tmp/a"), gio::File::for_path("/tmp/b")]));
    assert!(!drop(&[gio::File::for_uri("https://example.com/c")]), "it is not on this computer");
    assert_eq!(heard.take(), [r#"["/tmp/a", "/tmp/b"]"#]);
}

#[gtk::test]
fn a_device_is_dragged_to_another_place_where_it_may_go() {
    let may = Rc::new(Cell::new(true));
    let (live, heard, _window) = shown(|heard| {
        let may = may.clone();
        label("x").drag(Dragging {
            begins: Rc::new(says(heard, "begins")),
            ends: Rc::new(says(heard, "ends")),
            may: Rc::new(move || may.get()),
            enters: Rc::new(says(heard, "enters")),
            dropped: Rc::new(says(heard, "dropped")),
        })
    });
    let target: gtk::DropTarget = hears(&live).pop().unwrap();
    let enter = || target.emit_by_name::<gdk::DragAction>("enter", &[&0f64, &0f64]);
    let drop = || target.emit_by_name::<bool>("drop", &[&glib::BoxedValue("cbb".to_value()), &0f64, &0f64]);
    assert_eq!(enter(), gdk::DragAction::MOVE);
    assert!(drop());
    may.set(false);
    assert!(enter().is_empty() && !drop());
    assert_eq!(heard.take(), ["enters", "dropped"]);
}

#[gtk::test]
fn a_press_that_breaks_leaves_the_window() {
    let (live, heard, _window) = shown(|heard| {
        let pressed = says(heard, "pressed");
        button("b", "Go", Look::Bare, move || {
            pressed();
            panic!("a defect of the test");
        })
    });
    for _ in 0..2 {
        live.widget.downcast_ref::<gtk::Button>().unwrap().emit_clicked();
    }
    assert_eq!(heard.take(), ["pressed", "pressed"]);
}

/// Parts without keys, as the lines of a page: one goes, and what has the focus keeps it.
#[gtk::test]
async fn the_focus_stays_when_a_neighbour_goes() {
    let line = |id: &str| Some(row(0.0, kids![label(id), button(id, id, Look::Plain, || ())]));
    let page = |ids: &[&str]| Rc::new(column(0.0, ids.iter().map(|id| line(id)).collect::<Vec<_>>()));
    let live = patch(None, page(&["a", "b", "c"]));
    let window = gtk::Window::builder().child(&live.widget).build();
    window.present();
    let focused = |live: &Live| {
        let all = live.all();
        all.iter().find(|l| l.widget.has_focus()).map(|l| l.node().id.clone()).unwrap_or_default()
    };
    live.all().iter().find(|l| l.node().id == "b").unwrap().widget.grab_focus();
    let live = patch(Some(live), page(&["b", "c"]));
    until("the focus", || window.is_active()).await;
    assert_eq!(focused(&live), "b");
    let live = patch(Some(live), page(&["new", "a", "b", "c"]));
    assert_eq!(focused(&live), "b");
}
