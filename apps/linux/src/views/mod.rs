// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The screens of the window, drawn from the app's state and from what only
//! this window knows, such as which page is open and what stands in a field.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use cbb_desk::api::Tile;
use cbb_desk::model::App;
use cbb_desk::model::sheet::Sheet;

mod cards;
mod devices;
mod group;
mod joining;
mod keys;
pub mod main;
mod panel;
mod parts;
mod settings;
mod sheets;
mod start;

/// A camera as a widget, which gives each code that it reads.
pub type Camera = Rc<dyn Fn(Rc<dyn Fn(&str)>) -> gtk::Widget>;

/// What the window knows by itself. The state of the group is nowhere here.
pub struct Ui {
    pub app: Rc<App>,
    /// A click does not choose a tile, and tiles can be dragged.
    pub arranging: Cell<bool>,
    /// The collection whose page the window shows, by its ID.
    pub opened: RefCell<Option<String>>,
    pub dragged: RefCell<Option<Tile>>,
    pub query: RefCell<String>,
    pub online_only: Cell<bool>,
    /// The person asked for the search; with many devices it is there without that.
    pub finds: Cell<bool>,
    /// The cursor goes to the search field.
    pub find_focus: Cell<bool>,
    /// The room that the devices have, and the window's height.
    pub room: Cell<(f64, f64)>,
    pub height: Cell<f64>,
    /// The device whose ID was copied a moment ago.
    pub copied: RefCell<Option<String>>,
    pub shows_more: Cell<bool>,
    pub camera: Camera,
    kept: RefCell<Kept>,
}

/// What a sheet holds besides the app's state, by its number and a name.
type Kept = HashMap<(u64, &'static str), Rc<dyn Any>>;

impl Ui {
    pub fn new(app: Rc<App>, camera: Camera) -> Rc<Ui> {
        Rc::new(Ui {
            app,
            arranging: Cell::default(),
            opened: RefCell::default(),
            dragged: RefCell::default(),
            query: RefCell::default(),
            online_only: Cell::default(),
            finds: Cell::default(),
            find_focus: Cell::default(),
            room: Cell::default(),
            height: Cell::new(620.0),
            copied: RefCell::default(),
            shows_more: Cell::new(true),
            camera,
            kept: RefCell::default(),
        })
    }

    /// What a sheet keeps for as long as it is open.
    pub fn of<T: 'static>(&self, sheet: &Sheet, name: &'static str, first: impl FnOnce() -> T) -> Rc<T> {
        let mut kept = self.kept.borrow_mut();
        let one = kept.entry((sheet.number, name)).or_insert_with(|| Rc::new(first()));
        one.clone().downcast().expect("one name is one type")
    }

    /// What the sheets that closed kept goes.
    pub fn forget(&self) {
        let open: Vec<u64> = self.app.sheets().iter().map(|s| s.number).collect();
        self.kept.borrow_mut().retain(|(number, _), _| open.contains(number));
    }
}

/// A page outside the window.
pub fn guide(page: &str) -> String {
    format!("https://cbb.tools/{}/docs/guide/{page}.html", cbb_desk::words::language())
}
