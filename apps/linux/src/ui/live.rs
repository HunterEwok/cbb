// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Makes the widgets follow the parts: one that is there already stays and
//! takes what changed, so that the focus, the scroll and the typed text live on.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{accessible, gdk, glib, pango};

use cbb_desk::ui::touch;

use crate::guard::guard;

use super::menu;
use super::node::{Align, Chord, Foreign, Key, Kind, Label, Limits, Look, Node};
use super::panel::{Face, Kid, Panel, Plan};

/// A part on the window.
pub struct Live {
    slot: Rc<Slot>,
    pub widget: gtk::Widget,
    /// The parts inside it.
    pub kids: Vec<Live>,
}

/// What a widget shows now.
struct Slot {
    node: RefCell<Rc<Node>>,
    /// The widget takes what the node says, so what it says of itself is no word of the person.
    applies: Cell<bool>,
}

impl Slot {
    fn node(&self) -> Rc<Node> {
        self.node.borrow().clone()
    }
}

type Makes = Rc<dyn Fn(&Foreign) -> gtk::Widget>;

thread_local! {
    static FOREIGN: RefCell<Option<Makes>> = const { RefCell::new(None) };
    /// What asked for the focus while the window was drawn.
    static WANTS: RefCell<Option<gtk::Widget>> = const { RefCell::new(None) };
}

/// Who makes the widgets of what the views only place.
pub fn on_foreign(makes: impl Fn(&Foreign) -> gtk::Widget + 'static) {
    FOREIGN.set(Some(Rc::new(makes)));
}

fn foreign(what: &Foreign) -> gtk::Widget {
    let makes = FOREIGN.with_borrow(Clone::clone);
    makes.map_or_else(|| gtk::Box::default().upcast(), |makes| makes(what))
}

/// The part that is to have the focus since the last draw.
pub fn wants_focus() -> Option<gtk::Widget> {
    WANTS.take()
}

impl Live {
    pub fn node(&self) -> Rc<Node> {
        self.slot.node()
    }

    /// Each part in it, itself first.
    pub fn all(&self) -> Vec<&Live> {
        let mut all = vec![self];
        all.extend(self.kids.iter().flat_map(Live::all));
        all
    }
}

/// The widget for the node: the one that is there, where it is of its kind, or a new one.
pub fn patch(there: Option<Live>, node: Rc<Node>) -> Live {
    if let Some(mut live) = there.filter(|l| same(&l.node(), &node)) {
        let before = live.slot.node.replace(node.clone());
        live.slot.applies.set(true);
        apply(&mut live, &node, Some(&before));
        live.slot.applies.set(false);
        return live;
    }
    let slot = Rc::new(Slot { node: RefCell::new(node.clone()), applies: Cell::new(true) });
    let widget = make(&node, &slot);
    listen(&widget, &slot, &node);
    let mut live = Live { slot, widget, kids: Vec::new() };
    apply(&mut live, &node, None);
    live.slot.applies.set(false);
    live
}

/// Puts the nodes on the panel, each on the part of its kind, key and mark that is
/// there, else on one of its kind that no other node is for: what has the focus
/// keeps it when a neighbour comes or goes.
fn fill(panel: &Panel, there: &mut Vec<Live>, nodes: &[Rc<Node>], place: impl Fn(&Node) -> Limits) {
    let mut before = std::mem::take(there);
    let marks: HashSet<&str> = nodes.iter().map(|n| n.mark()).filter(|m| !m.is_empty()).collect();
    for node in nodes {
        let of =
            |fits: &dyn Fn(&str) -> bool| before.iter().position(|l| same(&l.node(), node) && fits(l.node().mark()));
        let at = of(&|mark| mark == node.mark()).or_else(|| of(&|mark| !marks.contains(mark)));
        there.push(patch(at.map(|i| before.remove(i)), node.clone()));
    }
    let kids = there.iter().zip(nodes).map(|(l, n)| Kid { widget: l.widget.clone(), limits: place(n), grows: n.grows });
    panel.set_kids(kids.collect());
}

/// What a widget is made for is the same: the rest it can take.
fn same(a: &Node, b: &Node) -> bool {
    let kind = match (&a.kind, &b.kind) {
        (Kind::Label(_), Kind::Label(_)) | (Kind::Panel(_), Kind::Panel(_)) => role(a) == role(b),
        (Kind::Push(x), Kind::Push(y)) => x.look == y.look && x.on.is_some() == y.on.is_some(),
        (Kind::Field(x), Kind::Field(y)) => x.secret == y.secret,
        (a, b) => std::mem::discriminant(a) == std::mem::discriminant(b),
    };
    kind && a.key == b.key && a.drag.is_some() == b.drag.is_some() && a.takes_files.is_some() == b.takes_files.is_some()
}

/// What it is for a screen reader, which a widget says once.
fn role(n: &Node) -> gtk::AccessibleRole {
    match &n.kind {
        _ if n.silent => gtk::AccessibleRole::Presentation,
        _ if n.heading => gtk::AccessibleRole::Heading,
        Kind::Label(_) => gtk::AccessibleRole::Label,
        Kind::Panel(p) if p.dialog => gtk::AccessibleRole::Dialog,
        Kind::Panel(_) if !n.name.is_empty() => gtk::AccessibleRole::Img,
        _ => gtk::AccessibleRole::Generic,
    }
}

// MARK: Made once

fn make(n: &Node, slot: &Rc<Slot>) -> gtk::Widget {
    match &n.kind {
        Kind::Label(_) => {
            gtk::Label::builder().accessible_role(role(n)).wrap_mode(pango::WrapMode::WordChar).build().upcast()
        }
        Kind::Panel(_) => Panel::new(role(n)).upcast(),
        Kind::Push(p) => {
            let button: gtk::Button =
                if p.on.is_some() { gtk::ToggleButton::new().upcast() } else { gtk::Button::new() };
            button.set_css_classes(&["cbb", p.look.class()]);
            button.set_child(Some(&Panel::new(gtk::AccessibleRole::Presentation)));
            let s = slot.clone();
            button.connect_clicked(move |b| {
                if s.applies.get() {
                    return;
                }
                let Kind::Push(p) = &s.node().kind else { return };
                if let (Some(on), Some(t)) = (p.on, b.downcast_ref::<gtk::ToggleButton>()) {
                    // It shows what is so, which the press has yet to change.
                    t.set_active(on);
                }
                if let Some(opens) = &p.opens {
                    guard(|| _ = menu::open(b.upcast_ref(), &opens(), None));
                }
                if let Some(does) = &p.does {
                    guard(|| does());
                }
                touch();
            });
            button.upcast()
        }
        Kind::Switch { .. } => {
            let switch = gtk::Switch::new();
            let s = slot.clone();
            switch.connect_state_set(move |w, now| {
                let node = s.node();
                let Kind::Switch { on, changes } = &node.kind else { return glib::Propagation::Stop };
                if !s.applies.get() && now != *on {
                    guard(|| changes(now));
                    // It goes back until the next state says the other.
                    let (w, s) = (w.clone(), s.clone());
                    glib::idle_add_local_once(move || {
                        s.applies.set(true);
                        if let Kind::Switch { on, .. } = s.node().kind {
                            w.set_active(on);
                        }
                        s.applies.set(false);
                    });
                    touch();
                }
                if s.applies.get() { glib::Propagation::Proceed } else { glib::Propagation::Stop }
            });
            switch.upcast()
        }
        Kind::Check { .. } => {
            let check = gtk::CheckButton::new();
            let s = slot.clone();
            check.connect_toggled(move |c| {
                if let (false, Kind::Check { changes, .. }) = (s.applies.get(), &s.node().kind) {
                    guard(|| changes(c.is_active()));
                    touch();
                }
            });
            check.upcast()
        }
        Kind::Field(f) => entry(f.secret, slot).upcast(),
        Kind::Pick { .. } => {
            let pick = gtk::DropDown::builder().model(&gtk::StringList::new(&[])).build();
            let s = slot.clone();
            pick.connect_selected_notify(move |p| {
                if let (false, Kind::Pick { choices, chosen, changes }) = (s.applies.get(), &s.node().kind)
                    && let Some((value, _)) = choices.get(p.selected() as usize)
                    && value != chosen
                {
                    guard(|| changes(value));
                    touch();
                }
            });
            pick.upcast()
        }
        Kind::Scroll(_) => gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .propagate_natural_width(true)
            .child(&Panel::new(gtk::AccessibleRole::Generic))
            .build()
            .upcast(),
        Kind::Progress(_) => {
            let bar = gtk::ProgressBar::new();
            let s = slot.clone();
            let last = Cell::new(0);
            bar.add_tick_callback(move |b, clock| {
                // What is under way without an end moves to and fro.
                if matches!(s.node().kind, Kind::Progress(None)) && clock.frame_time() - last.get() > 100_000 {
                    last.set(clock.frame_time());
                    b.pulse();
                }
                glib::ControlFlow::Continue
            });
            bar.upcast()
        }
        Kind::Ring => gtk::Spinner::builder().spinning(true).build().upcast(),
        Kind::Foreign(what) => foreign(what),
    }
}

fn entry(secret: bool, slot: &Rc<Slot>) -> gtk::Entry {
    let entry = gtk::Entry::builder().visibility(!secret).build();
    if secret {
        entry.set_input_purpose(gtk::InputPurpose::Password);
    }
    entry.set_input_hints(gtk::InputHints::NO_SPELLCHECK | gtk::InputHints::NO_EMOJI | gtk::InputHints::PRIVATE);
    let s = slot.clone();
    entry.connect_changed(move |e| {
        let Kind::Field(f) = &s.node().kind else { return };
        // A recovery key has four lines, and a field one.
        let text = e.text().replace(['\n', '\r'], " ");
        if !s.applies.get() && text != f.text {
            guard(|| (f.changes)(text));
            touch();
        }
    });
    let s = slot.clone();
    entry.connect_activate(move |_| {
        if let Kind::Field(f) = &s.node().kind
            && let Some(enters) = &f.enters
        {
            guard(|| enters());
            touch();
        }
    });
    entry
}

/// What any part may take: keys, a menu, files and a drag.
fn listen(widget: &gtk::Widget, slot: &Rc<Slot>, n: &Node) {
    let keys = gtk::EventControllerKey::new();
    let s = slot.clone();
    keys.connect_key_pressed(move |c, key, _, held| {
        let node = s.node();
        let chord = chord(key, held);
        let menu = key == gdk::Key::Menu || (key == gdk::Key::F10 && held.contains(gdk::ModifierType::SHIFT_MASK));
        if let (true, Some(opens), Some(widget)) = (menu, &node.menu, c.widget()) {
            guard(|| _ = menu::open(&widget, &opens(), None));
            return glib::Propagation::Stop;
        }
        let mut took = false;
        guard(|| took = node.keys.as_ref().is_some_and(|takes| takes(chord)));
        if took {
            touch();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    widget.add_controller(keys);
    if n.menu.is_some() {
        let opens = |slot: &Rc<Slot>| {
            let s = slot.clone();
            move |g: &gtk::EventController, x: f64, y: f64| {
                if let (Some(opens), Some(widget)) = (&s.node().menu, g.widget()) {
                    guard(|| _ = menu::open(&widget, &opens(), Some((x, y))));
                    return true;
                }
                false
            }
        };
        let click = gtk::GestureClick::builder().button(gdk::BUTTON_SECONDARY).build();
        let open = opens(slot);
        click.connect_pressed(move |g, _, x, y| {
            if open(g.upcast_ref(), x, y) {
                g.set_state(gtk::EventSequenceState::Claimed);
            }
        });
        widget.add_controller(click);
        let hold = gtk::GestureLongPress::builder().touch_only(true).build();
        let open = opens(slot);
        hold.connect_pressed(move |g, x, y| {
            if open(g.upcast_ref(), x, y) {
                g.set_state(gtk::EventSequenceState::Claimed);
            }
        });
        widget.add_controller(hold);
    }
    if n.takes_files.is_some() {
        let drop = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
        let s = slot.clone();
        drop.connect_drop(move |_, value, _, _| {
            let files: Vec<PathBuf> = value
                .get::<gdk::FileList>()
                .map(|l| l.files().iter().filter_map(|f| f.path()).collect())
                .unwrap_or_default();
            match &s.node().takes_files {
                Some(takes) if !files.is_empty() => {
                    guard(|| takes(files));
                    touch();
                    true
                }
                _ => false,
            }
        });
        widget.add_controller(drop);
    }
    if n.drag.is_some() {
        drags(widget, slot);
    }
}

fn drags(widget: &gtk::Widget, slot: &Rc<Slot>) {
    let source = gtk::DragSource::builder().actions(gdk::DragAction::MOVE).build();
    source.connect_prepare(|_, _, _| Some(gdk::ContentProvider::for_value(&"cbb".to_value())));
    let s = slot.clone();
    source.connect_drag_begin(move |_, _| {
        if let Some(drag) = &s.node().drag {
            guard(|| (drag.begins)());
            touch();
        }
    });
    let s = slot.clone();
    source.connect_drag_end(move |_, _, _| {
        if let Some(drag) = &s.node().drag {
            guard(|| (drag.ends)());
            touch();
        }
    });
    widget.add_controller(source);
    let target = gtk::DropTarget::new(glib::Type::STRING, gdk::DragAction::MOVE);
    let s = slot.clone();
    target.connect_enter(move |_, _, _| match &s.node().drag {
        Some(drag) if (drag.may)() => {
            guard(|| (drag.enters)());
            gdk::DragAction::MOVE
        }
        _ => gdk::DragAction::empty(),
    });
    let s = slot.clone();
    target.connect_drop(move |_, _, _, _| {
        let node = s.node();
        let Some(drag) = node.drag.as_ref().filter(|d| (d.may)()) else { return false };
        guard(|| (drag.dropped)());
        touch();
        true
    });
    widget.add_controller(target);
}

pub fn chord(key: gdk::Key, held: gdk::ModifierType) -> Chord {
    let of = match key {
        gdk::Key::Return | gdk::Key::KP_Enter => Key::Enter,
        gdk::Key::Escape => Key::Escape,
        gdk::Key::Delete => Key::Delete,
        gdk::Key::Left => Key::Left,
        gdk::Key::Right => Key::Right,
        gdk::Key::Up => Key::Up,
        gdk::Key::Down => Key::Down,
        gdk::Key::Home => Key::Home,
        gdk::Key::End => Key::End,
        key => key.to_lower().to_unicode().map_or(Key::Other, Key::Char),
    };
    Chord {
        key: of,
        ctrl: held.contains(gdk::ModifierType::CONTROL_MASK),
        alt: held.contains(gdk::ModifierType::ALT_MASK),
    }
}

// MARK: Taken each time

/// Gives the widget what differs from the node before; everything when there is none.
fn apply(live: &mut Live, n: &Rc<Node>, before: Option<&Rc<Node>>) {
    let w = live.widget.clone();
    let b = before.map(|b| &**b);
    if b.is_none_or(|b| b.id != n.id) {
        w.set_widget_name(&n.id);
    }
    if b.map_or(!n.name.is_empty(), |b| b.name != n.name) {
        w.update_property(&[accessible::Property::Label(&n.name)]);
    }
    if b.map_or(!n.hint.is_empty(), |b| b.hint != n.hint) {
        w.update_property(&[accessible::Property::Description(&n.hint)]);
    }
    if b.map_or(!n.tip.is_empty(), |b| b.tip != n.tip) {
        w.set_tooltip_text((!n.tip.is_empty()).then_some(&n.tip));
    }
    if b.map_or(n.opacity != 1.0, |b| b.opacity != n.opacity) {
        w.set_opacity(n.opacity);
    }
    if b.map_or(!n.enabled, |b| b.enabled != n.enabled) {
        w.set_sensitive(n.enabled);
    }
    if b.map_or(n.covered, |b| b.covered != n.covered) {
        w.set_can_focus(!n.covered);
        w.update_state(&[accessible::State::Hidden(n.covered)]);
    }
    match &n.kind {
        Kind::Label(l) => words(w.downcast_ref().expect("a label"), l, b, n.live),
        Kind::Panel(p) => {
            let panel: &Panel = w.downcast_ref().expect("a panel");
            panel.set_focusable(p.takes_focus);
            panel.on_sized(n.sized.clone());
            panel.set_look(&p.plan, &p.face, p.pad);
            fill(panel, &mut live.kids, &p.kids, |n| n.limits);
        }
        Kind::Push(p) => {
            let radius = p.radius.unwrap_or(super::paint().theme.style.button);
            w.set_css_classes(&["cbb", p.look.class(), &format!("radius-{}", radius.round())]);
            if let (Some(on), Some(t)) = (p.on, w.downcast_ref::<gtk::ToggleButton>())
                && t.is_active() != on
            {
                t.set_active(on);
            }
            let panel = w.downcast_ref::<gtk::Button>().and_then(|b| b.child()).and_downcast::<Panel>();
            let panel = panel.expect("a button's content is a panel");
            panel.set_look(&Plan::Pile, &Face::default(), p.pad);
            fill(&panel, &mut live.kids, std::slice::from_ref(&p.kid), |kid| {
                let middle = |own, room| if own == Align::Fill { room } else { own };
                let down = if p.look == Look::Bare { Align::Fill } else { Align::Middle };
                Limits {
                    across: middle(kid.limits.across, p.inside),
                    down: middle(kid.limits.down, down),
                    ..kid.limits
                }
            });
            if p.opens.is_some() && b.is_none() {
                w.update_property(&[accessible::Property::HasPopup(true)]);
            }
            let asked = b.is_some_and(|b| matches!(&b.kind, Kind::Push(p) if p.focus));
            if p.focus && !asked {
                WANTS.set(Some(w.clone()));
            }
        }
        Kind::Switch { on, .. } => {
            let s: &gtk::Switch = w.downcast_ref().expect("a switch");
            // Told even what it is already, it stops on the way that a press sent it.
            if s.state() != *on {
                s.set_active(*on);
                s.set_state(*on);
            }
        }
        Kind::Check { text, on, .. } => {
            let c: &gtk::CheckButton = w.downcast_ref().expect("a check button");
            c.set_active(*on);
            if c.label().as_deref().unwrap_or_default() != text {
                c.set_label((!text.is_empty()).then_some(text));
            }
        }
        Kind::Field(f) => {
            let e: &gtk::Entry = w.downcast_ref().expect("an entry");
            e.set_placeholder_text((!f.hollow.is_empty()).then_some(&f.hollow));
            EditableExt::set_alignment(e, if f.centred { 0.5 } else { 0.0 });
            e.set_width_chars(1);
            if f.mono {
                e.add_css_class("mono");
            }
            if e.text() != f.text {
                e.set_text(&f.text);
                e.set_position(-1);
            }
            let asked = b.is_some_and(|b| matches!(&b.kind, Kind::Field(f) if f.focus));
            if f.focus && !asked {
                WANTS.set(Some(w.clone()));
            }
        }
        Kind::Pick { choices, chosen, .. } => {
            let d: &gtk::DropDown = w.downcast_ref().expect("a drop-down");
            if b.is_none_or(|b| !matches!(&b.kind, Kind::Pick { choices: old, .. } if old == choices)) {
                let texts: Vec<&str> = choices.iter().map(|c| c.1.as_str()).collect();
                d.set_model(Some(&gtk::StringList::new(&texts)));
            }
            let at = choices.iter().position(|c| c.0 == *chosen).map_or(gtk::INVALID_LIST_POSITION, |i| i as u32);
            if d.selected() != at {
                d.set_selected(at);
            }
        }
        Kind::Progress(part) => {
            let bar: &gtk::ProgressBar = w.downcast_ref().expect("a progress bar");
            if let Some(part) = part {
                bar.set_fraction(*part);
            }
        }
        Kind::Scroll(kid) => {
            // The system puts a panel, which does not scroll itself, into a part that does.
            let port = w.downcast_ref::<gtk::ScrolledWindow>().and_then(|s| s.child()).and_downcast::<gtk::Viewport>();
            let panel = port.and_then(|p| p.child()).and_downcast::<Panel>().expect("a scrolled panel");
            fill(&panel, &mut live.kids, std::slice::from_ref(kid), |n| n.limits);
        }
        Kind::Ring | Kind::Foreign(_) => {}
    }
}

fn words(w: &gtk::Label, l: &Label, before: Option<&Node>, live: bool) {
    let b = before.and_then(|b| if let Kind::Label(b) = &b.kind { Some(b) } else { None });
    if b == Some(l) {
        return;
    }
    if b.is_none_or(|b| b.text != l.text) {
        w.set_text(&l.text);
        if b.is_some() && live && !l.text.is_empty() {
            w.announce(&l.text, gtk::AccessibleAnnouncementPriority::Medium);
        }
    }
    let attributes = pango::AttrList::new();
    // A point is 4/3 of a pixel at the usual density, and the person's text size multiplies points.
    attributes.insert(pango::AttrSize::new((l.size * 0.75 * f64::from(pango::SCALE)).round() as i32));
    if l.bold {
        attributes.insert(pango::AttrInt::new_weight(pango::Weight::Semibold));
    }
    if l.mono {
        attributes.insert(pango::AttrString::new_family("monospace"));
    }
    let part = |c: f32| (c * 65535.0) as u16;
    attributes.insert(pango::AttrColor::new_foreground(part(l.color.red), part(l.color.green), part(l.color.blue)));
    w.set_attributes(Some(&attributes));
    let (at, justify) = match l.align {
        Align::Start | Align::Fill => (0.0, gtk::Justification::Left),
        Align::Middle => (0.5, gtk::Justification::Center),
        Align::End => (1.0, gtk::Justification::Right),
    };
    w.set_xalign(at);
    w.set_justify(justify);
    w.set_wrap(l.lines != 1);
    w.set_lines(if l.lines == 0 { -1 } else { l.lines });
    w.set_ellipsize(if l.lines == 0 { pango::EllipsizeMode::None } else { pango::EllipsizeMode::End });
    w.set_selectable(l.selects);
}

#[cfg(test)]
mod tests;
