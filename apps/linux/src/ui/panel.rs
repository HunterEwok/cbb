// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The one widget that places parts and draws surfaces. The toolkit's own
//! boxes know no most size and no tiles of one width, so the plans are here.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use gtk::gdk::RGBA;
use gtk::glib;
use gtk::graphene::{Point, Rect};
use gtk::gsk;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::node::{Align, HearsSize, Limits};
use super::skin::{self, paint};

/// The room around something: before and after it as the person reads.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Edges {
    pub before: f64,
    pub top: f64,
    pub after: f64,
    pub bottom: f64,
}

impl Edges {
    const fn across(self) -> f64 {
        self.before + self.after
    }

    const fn down(self) -> f64 {
        self.top + self.bottom
    }
}

/// The same on both sides, across and down.
pub const fn edges(across: f64, down: f64) -> Edges {
    Edges { before: across, top: down, after: across, bottom: down }
}

/// Each side on its own.
pub const fn sides(before: f64, top: f64, after: f64, bottom: f64) -> Edges {
    Edges { before, top, after, bottom }
}

/// Where the parts stand.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Plan {
    /// One over another.
    #[default]
    Pile,
    Column {
        gap: f64,
    },
    Row {
        gap: f64,
    },
    Wrap {
        gap: f64,
    },
    Tiles {
        least: f64,
        most: f64,
        tall: f64,
        gap: f64,
    },
    Places {
        at: Vec<(f64, f64)>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Fill {
    #[default]
    None,
    Flat(RGBA),
    /// From the top down.
    Falls(RGBA, RGBA),
    /// Two halves, from corner to corner.
    Split(RGBA, RGBA),
    /// What the window stands on: the theme's ground with its grid or its light.
    Window,
}

/// A stroke or a filled part of a drawing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    pub data: &'static str,
    pub color: RGBA,
    /// The width of the line; 0 for a filled part.
    pub width: f64,
}

/// How a surface looks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Face {
    pub ground: Fill,
    pub line: Option<RGBA>,
    pub stroke: f64,
    pub dashed: bool,
    pub radius: f64,
    pub clips: bool,
    /// A drawing on a grid of 24 in the middle of one of `grid`.
    pub marks: Vec<Mark>,
    pub grid: f64,
    /// The drawing turns round where the person reads from the right.
    pub turns: bool,
    /// The modules of a QR code.
    pub code: Vec<String>,
    /// Circles around the middle, by their radius as a part of the smaller side.
    pub rings: Vec<f64>,
}

impl Face {
    /// The room that the outline takes.
    fn edge(&self) -> f64 {
        if self.line.is_some() && !self.dashed { self.stroke } else { 0.0 }
    }
}

/// A part with its place.
#[derive(Clone)]
pub struct Kid {
    pub widget: gtk::Widget,
    pub limits: Limits,
    pub grows: bool,
}

const ACROSS: gtk::Orientation = gtk::Orientation::Horizontal;
const DOWN: gtk::Orientation = gtk::Orientation::Vertical;

fn up(n: f64) -> i32 {
    n.ceil() as i32
}

impl Kid {
    /// The least and the natural width with the margin.
    fn across(&self) -> (f64, f64) {
        let l = &self.limits;
        let (min, natural, ..) = self.widget.measure(ACROSS, -1);
        let (min, natural) = within(f64::from(min), f64::from(natural), l.width, l.min_width, l.max_width);
        (min + l.margin.across(), natural + l.margin.across())
    }

    /// The same of the height, in a room of that width.
    fn down(&self, room: f64) -> (f64, f64) {
        let l = &self.limits;
        let width = if room < 0.0 { -1 } else { self.wide(room - l.margin.across()) };
        let (min, natural, ..) = self.widget.measure(DOWN, width);
        let (min, natural) = within(f64::from(min), f64::from(natural), l.height, l.min_height, l.max_height);
        (min + l.margin.down(), natural + l.margin.down())
    }

    /// Its own width in a room without the margin.
    fn wide(&self, room: f64) -> i32 {
        let l = &self.limits;
        let (least, natural, ..) = self.widget.measure(ACROSS, -1);
        let free = if l.across == Align::Fill { room } else { room.min(f64::from(natural)) };
        up(l.width.unwrap_or(free).min(l.max_width).max(l.min_width)).max(least)
    }

    fn tall(&self, width: i32, room: f64) -> i32 {
        let l = &self.limits;
        let (least, natural, ..) = self.widget.measure(DOWN, width);
        let free = if l.down == Align::Fill { room } else { room.min(f64::from(natural)) };
        (l.height.unwrap_or(free).min(l.max_height).max(l.min_height) as i32).max(least)
    }

    /// Puts it into a room of a place `whole` wide.
    fn place(&self, x: f64, y: f64, width: f64, height: f64, whole: f64, mirrored: bool) {
        let m = self.limits.margin;
        let (wide, high) = (width - m.across(), height - m.down());
        let w = self.wide(wide);
        let h = self.tall(w, high);
        let shift = |align, free: f64| match align {
            Align::Start => 0.0,
            Align::Fill | Align::Middle => free / 2.0,
            Align::End => free,
        };
        let left = x + m.before + shift(self.limits.across, wide - f64::from(w)).max(0.0);
        let left = if mirrored { whole - left - f64::from(w) } else { left };
        let top = y + m.top + shift(self.limits.down, high - f64::from(h)).max(0.0);
        self.widget.size_allocate(&gtk::Allocation::new(left.round() as i32, top.round() as i32, w, h), -1);
    }
}

/// A size between the least and the most, unless it is given.
fn within(min: f64, natural: f64, given: Option<f64>, least: f64, most: f64) -> (f64, f64) {
    if let Some(size) = given {
        return (size.max(min), size.max(min));
    }
    let min = min.max(least);
    (min, natural.min(most).max(min))
}

/// Shares the room among parts in a line: each of those that do not grow gets
/// its natural size where there is room for it, and the growing ones the rest.
fn share(sizes: &[(f64, f64, bool)], room: f64) -> Vec<f64> {
    let mut given: Vec<f64> = sizes.iter().map(|s| s.0).collect();
    let mut free = (room - given.iter().sum::<f64>()).max(0.0);
    // The smallest wishes first, so that one long text takes no room of a short one.
    let mut wishes: Vec<usize> = (0..sizes.len()).filter(|&i| !sizes[i].2).collect();
    wishes.sort_by(|&a, &b| (sizes[a].1 - sizes[a].0).total_cmp(&(sizes[b].1 - sizes[b].0)));
    for (n, &i) in wishes.iter().enumerate() {
        let gets = (sizes[i].1 - sizes[i].0).min(free / (wishes.len() - n) as f64);
        given[i] += gets;
        free -= gets;
    }
    // The growing ones become as equal as their least sizes let them.
    let mut growing: Vec<usize> = (0..sizes.len()).filter(|&i| sizes[i].2).collect();
    let mut all = free + growing.iter().map(|&i| sizes[i].0).sum::<f64>();
    growing.sort_by(|&a, &b| sizes[b].0.total_cmp(&sizes[a].0));
    for (n, &i) in growing.iter().enumerate() {
        given[i] = sizes[i].0.max(all / (growing.len() - n) as f64);
        all -= given[i];
    }
    given
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Panel {
        pub plan: RefCell<Plan>,
        pub face: RefCell<Face>,
        pub pad: Cell<Edges>,
        pub kids: RefCell<Vec<Kid>>,
        pub sized: RefCell<Option<HearsSize>>,
        pub last: Cell<(i32, i32)>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Panel {
        const NAME: &'static str = "CbbPanel";
        type Type = super::Panel;
        type ParentType = gtk::Widget;

        fn class_init(class: &mut Self::Class) {
            class.set_css_name("cbb-panel");
        }
    }

    impl ObjectImpl for Panel {
        fn dispose(&self) {
            self.kids.take().iter().for_each(|k| k.widget.unparent());
        }
    }

    impl Panel {
        /// The room that it takes for itself, across and down.
        fn own(&self) -> Edges {
            let (pad, edge) = (self.pad.get(), self.face.borrow().edge());
            Edges { before: pad.before + edge, top: pad.top + edge, after: pad.after + edge, bottom: pad.bottom + edge }
        }

        fn widths(&self, gap: f64, room: f64) -> Vec<f64> {
            let kids = self.kids.borrow();
            let sizes: Vec<_> = kids.iter().map(|k| (k.across().0, k.across().1, k.grows)).collect();
            if room < 0.0 {
                return sizes.iter().map(|s| s.1).collect();
            }
            share(&sizes, room - gaps(gap, kids.len()))
        }

        fn across(&self) -> (f64, f64) {
            let kids = self.kids.borrow();
            let widest =
                || kids.iter().map(Kid::across).fold((0.0, 0.0), |a: (f64, f64), b| (a.0.max(b.0), a.1.max(b.1)));
            let all = |gap| {
                let sum = kids.iter().map(Kid::across).fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
                (sum.0 + gaps(gap, kids.len()), sum.1 + gaps(gap, kids.len()))
            };
            match &*self.plan.borrow() {
                Plan::Pile | Plan::Column { .. } => widest(),
                Plan::Row { gap } => all(*gap),
                Plan::Wrap { gap } => (widest().0, all(*gap).1),
                Plan::Tiles { least, .. } => (*least, *least),
                Plan::Places { .. } => (widest().0, 400.0_f64.max(widest().0)),
            }
        }

        fn down(&self, room: f64) -> (f64, f64) {
            let kids = self.kids.borrow();
            let highest = |sizes: &mut dyn Iterator<Item = (f64, f64)>| {
                sizes.fold((0.0, 0.0), |a: (f64, f64), b| (a.0.max(b.0), a.1.max(b.1)))
            };
            match &*self.plan.borrow() {
                Plan::Pile => highest(&mut kids.iter().map(|k| k.down(room))),
                Plan::Column { gap } => {
                    let sum = kids.iter().map(|k| k.down(room)).fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
                    (sum.0 + gaps(*gap, kids.len()), sum.1 + gaps(*gap, kids.len()))
                }
                Plan::Row { gap } => highest(&mut kids.iter().zip(self.widths(*gap, room)).map(|(k, w)| k.down(w))),
                Plan::Wrap { gap } => {
                    let tall = lay(&kids, *gap, room, |_, _, _, _, _| {});
                    (tall, tall)
                }
                Plan::Tiles { least, most, tall, gap } => {
                    let rows = kids.len().div_ceil(columns(*least, *most, *gap, room, kids.len()).0) as f64;
                    let all = (rows * (tall + gap) - gap).max(0.0);
                    (all, all)
                }
                Plan::Places { .. } => (highest(&mut kids.iter().map(|k| k.down(-1.0))).0, 400.0),
            }
        }

        fn allocate(&self, width: f64, height: f64) {
            let (kids, own) = (self.kids.borrow(), self.own());
            let (x, y) = (own.before, own.top);
            let (w, h) = ((width - own.across()).max(0.0), (height - own.down()).max(0.0));
            let mirrored = self.obj().direction() == gtk::TextDirection::Rtl;
            let put = |k: &Kid, left: f64, top: f64, wide: f64, high: f64| {
                k.place(x + left, y + top, wide, high, width, mirrored)
            };
            match &*self.plan.borrow() {
                Plan::Pile => kids.iter().for_each(|k| put(k, 0.0, 0.0, w, h)),
                Plan::Column { gap } => {
                    let sizes: Vec<_> = kids.iter().map(|k| (k.down(w).0, k.down(w).1, k.grows)).collect();
                    let mut top = 0.0;
                    for (k, high) in kids.iter().zip(share(&sizes, h - gaps(*gap, kids.len()))) {
                        put(k, 0.0, top, w, high);
                        top += high + gap;
                    }
                }
                Plan::Row { gap } => {
                    let mut left = 0.0;
                    for (k, wide) in kids.iter().zip(self.widths(*gap, w)) {
                        put(k, left, 0.0, wide, h);
                        left += wide + gap;
                    }
                }
                Plan::Wrap { gap } => _ = lay(&kids, *gap, w, put),
                Plan::Tiles { least, most, tall, gap } => {
                    let (columns, wide) = columns(*least, *most, *gap, w, kids.len());
                    for (i, k) in kids.iter().enumerate() {
                        put(k, (i % columns) as f64 * (wide + gap), (i / columns) as f64 * (tall + gap), wide, *tall);
                    }
                }
                Plan::Places { at } => {
                    let side = w.min(h);
                    for (k, (dx, dy)) in kids.iter().zip(at) {
                        let (wide, high) = (k.across().1, k.down(k.across().1).1);
                        put(k, w / 2.0 + dx * side - wide / 2.0, h / 2.0 + dy * side - high / 2.0, wide, high);
                    }
                }
            }
        }
    }

    impl WidgetImpl for Panel {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, room: i32) -> (i32, i32, i32, i32) {
            let own = self.own();
            let (min, natural) = if orientation == ACROSS {
                let (min, natural) = self.across();
                (min + own.across(), natural + own.across())
            } else {
                let inner = if room < 0 { -1.0 } else { (f64::from(room) - own.across()).max(0.0) };
                let (min, natural) = self.down(inner);
                (min + own.down(), natural + own.down())
            };
            (up(min), up(natural).max(up(min)), -1, -1)
        }

        fn size_allocate(&self, width: i32, height: i32, _: i32) {
            self.allocate(f64::from(width), f64::from(height));
            if self.last.replace((width, height)) != (width, height) {
                let hears = self.sized.borrow().clone();
                if let Some(hears) = hears {
                    // What it hears may draw the window again, which waits for the end of this.
                    glib::idle_add_local_once(move || hears(f64::from(width), f64::from(height)));
                }
            }
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let obj = self.obj();
            let (width, height) = (obj.width() as f32, obj.height() as f32);
            let face = self.face.borrow();
            let whole = Rect::new(0.0, 0.0, width, height);
            let round = gsk::RoundedRect::from_rect(whole, (face.radius as f32).min(width / 2.0).min(height / 2.0));
            ground(snapshot, face.ground, &round);
            if !face.code.is_empty() {
                code(snapshot, &face.code, width, height);
            }
            drawing(snapshot, &face, width, height, obj.direction() == gtk::TextDirection::Rtl);
            circles(snapshot, &face, width, height);
            if face.clips {
                snapshot.push_rounded_clip(&round);
            }
            self.kids.borrow().iter().for_each(|k| obj.snapshot_child(&k.widget, snapshot));
            if face.clips {
                snapshot.pop();
            }
            outline(snapshot, &face, &round);
        }
    }
}

glib::wrapper! {
    pub struct Panel(ObjectSubclass<imp::Panel>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Panel {
    pub fn new(role: gtk::AccessibleRole) -> Panel {
        glib::Object::builder().property("accessible-role", role).build()
    }

    /// Takes the parts in their order; one that is not among them goes.
    pub fn set_kids(&self, kids: Vec<Kid>) {
        let before = self.imp().kids.take();
        for old in before.iter().filter(|o| !kids.iter().any(|k| k.widget == o.widget)) {
            old.widget.unparent();
        }
        let same = before.len() == kids.len()
            && before
                .iter()
                .zip(&kids)
                .all(|(a, b)| a.widget == b.widget && a.limits == b.limits && a.grows == b.grows);
        let mut last: Option<gtk::Widget> = None;
        for kid in &kids {
            if kid.widget.parent().is_none() || kid.widget.prev_sibling() != last {
                kid.widget.insert_after(self, last.as_ref());
            }
            last = Some(kid.widget.clone());
        }
        self.imp().kids.replace(kids);
        if !same {
            self.queue_resize();
        }
    }

    pub fn set_look(&self, plan: &Plan, face: &Face, pad: Edges) {
        let imp = self.imp();
        if *imp.plan.borrow() != *plan || imp.pad.get() != pad || imp.face.borrow().edge() != face.edge() {
            imp.plan.replace(plan.clone());
            imp.pad.set(pad);
            self.queue_resize();
        }
        if *imp.face.borrow() != *face {
            imp.face.replace(face.clone());
            self.queue_draw();
        }
    }

    pub fn on_sized(&self, hears: Option<HearsSize>) {
        self.imp().sized.replace(hears);
    }
}

fn gaps(gap: f64, count: usize) -> f64 {
    gap * count.saturating_sub(1) as f64
}

/// How many tiles stand in a row, and how wide each is.
fn columns(least: f64, most: f64, gap: f64, room: f64, count: usize) -> (usize, f64) {
    if room < 0.0 {
        return (count.max(1), least);
    }
    let columns = (((room + gap) / (least + gap)) as usize).max(1);
    (columns, ((room - gaps(gap, columns)) / columns as f64).min(most))
}

/// Puts the parts into lines, and gives their height.
fn lay(kids: &[Kid], gap: f64, room: f64, mut put: impl FnMut(&Kid, f64, f64, f64, f64)) -> f64 {
    let (mut x, mut y, mut tall) = (0.0, 0.0, 0.0_f64);
    for k in kids {
        let wide = k.across().1;
        let wide = if room < 0.0 { wide } else { wide.min(room).max(k.across().0) };
        let high = k.down(wide).1;
        if x > 0.0 && room >= 0.0 && x + wide > room {
            (x, y, tall) = (0.0, y + tall + gap, 0.0);
        }
        put(k, x, y, wide, high);
        (x, tall) = (x + wide + gap, tall.max(high));
    }
    y + tall
}

// MARK: Drawing

fn stop(at: f32, color: RGBA) -> gsk::ColorStop {
    gsk::ColorStop::new(at, color)
}

fn ground(snapshot: &gtk::Snapshot, fill: Fill, round: &gsk::RoundedRect) {
    if fill == Fill::None {
        return;
    }
    let rect = *round.bounds();
    snapshot.push_rounded_clip(round);
    let from = Point::new(0.0, 0.0);
    match fill {
        Fill::None => {}
        Fill::Flat(color) => snapshot.append_color(&color, &rect),
        Fill::Falls(a, b) => {
            snapshot.append_linear_gradient(
                &rect,
                &from,
                &Point::new(0.0, rect.height()),
                &[stop(0.0, a), stop(1.0, b)],
            );
        }
        Fill::Split(a, b) => {
            let to = Point::new(rect.width(), rect.height());
            snapshot.append_linear_gradient(&rect, &from, &to, &[stop(0.5, a), stop(0.5, b)]);
        }
        Fill::Window => window(snapshot, &rect),
    }
    snapshot.pop();
}

/// The theme's ground with its grid, or the light that falls from the top of a glass theme.
fn window(snapshot: &gtk::Snapshot, rect: &Rect) {
    const STEP: f32 = 24.0;
    let p = paint();
    snapshot.append_color(&p.background, rect);
    let (width, height) = (rect.width(), rect.height());
    if p.theme.style.grid {
        for i in 1..=(width / STEP) as i32 {
            snapshot.append_color(&p.grid, &Rect::new(i as f32 * STEP, 0.0, 1.0, height));
        }
        for i in 1..=(height / STEP) as i32 {
            snapshot.append_color(&p.grid, &Rect::new(0.0, i as f32 * STEP, width, 1.0));
        }
    } else if p.theme.style.is_glass() {
        let light = skin::shade(p.palette.accent, if p.palette.dark { 0.16 } else { 0.10 });
        let stops = [stop(0.0, light), stop(1.0, skin::shade(p.palette.accent, 0.0))];
        let (rx, ry) = (width * 0.6, height * 0.9);
        snapshot.append_radial_gradient(rect, &Point::new(width / 2.0, 0.0), rx, ry, 0.0, 1.0, &stops);
    }
}

thread_local! {
    /// The drawings as paths: each is read once.
    static PATHS: RefCell<HashMap<&'static str, gsk::Path>> = RefCell::default();
}

fn path(data: &'static str) -> gsk::Path {
    PATHS.with_borrow_mut(|all| {
        all.entry(data).or_insert_with(|| gsk::Path::parse(data).expect("an icon's path reads")).clone()
    })
}

fn round_stroke(width: f64) -> gsk::Stroke {
    gsk::Stroke::builder(width as f32).line_cap(gsk::LineCap::Round).line_join(gsk::LineJoin::Round).build()
}

fn drawing(snapshot: &gtk::Snapshot, face: &Face, width: f32, height: f32, mirrored: bool) {
    if face.marks.is_empty() {
        return;
    }
    let scale = width.min(height) / face.grid as f32;
    let shift = (face.grid as f32 - 24.0) / 2.0;
    snapshot.save();
    if face.turns && mirrored {
        snapshot.translate(&Point::new(width, 0.0));
        snapshot.scale(-1.0, 1.0);
    }
    snapshot.scale(scale, scale);
    snapshot.translate(&Point::new(shift, shift));
    for mark in &face.marks {
        if mark.width > 0.0 {
            snapshot.append_stroke(&path(mark.data), &round_stroke(mark.width), &mark.color);
        } else {
            snapshot.append_fill(&path(mark.data), gsk::FillRule::Winding, &mark.color);
        }
    }
    snapshot.restore();
}

/// A reader needs four light modules around the code, and black on white in every theme.
fn code(snapshot: &gtk::Snapshot, rows: &[String], width: f32, height: f32) {
    let builder = gsk::PathBuilder::new();
    for (y, row) in rows.iter().enumerate() {
        let mut x = 0;
        for run in row.as_bytes().chunk_by(|a, b| a == b) {
            if run[0] == b'1' {
                builder.add_rect(&Rect::new(x as f32 + 4.0, y as f32 + 4.0, run.len() as f32, 1.02));
            }
            x += run.len();
        }
    }
    let side = width.min(height);
    snapshot.append_color(&RGBA::WHITE, &Rect::new(0.0, 0.0, side, side));
    snapshot.save();
    let scale = side / (rows.len() as f32 + 8.0);
    snapshot.scale(scale, scale);
    snapshot.append_fill(&builder.to_path(), gsk::FillRule::Winding, &RGBA::BLACK);
    snapshot.restore();
}

fn circles(snapshot: &gtk::Snapshot, face: &Face, width: f32, height: f32) {
    let Some(line) = face.line.filter(|_| !face.rings.is_empty()) else { return };
    for ring in &face.rings {
        let builder = gsk::PathBuilder::new();
        builder.add_circle(&Point::new(width / 2.0, height / 2.0), *ring as f32 * width.min(height));
        snapshot.append_stroke(&builder.to_path(), &gsk::Stroke::new(1.0), &line);
    }
}

fn outline(snapshot: &gtk::Snapshot, face: &Face, round: &gsk::RoundedRect) {
    let Some(line) = face.line.filter(|_| face.stroke > 0.0 && face.rings.is_empty()) else { return };
    let stroke = face.stroke as f32;
    if !face.dashed {
        snapshot.append_border(round, &[stroke; 4], &[line; 4]);
        return;
    }
    let mut inner = *round;
    inner.shrink(stroke / 2.0, stroke / 2.0, stroke / 2.0, stroke / 2.0);
    let builder = gsk::PathBuilder::new();
    builder.add_rounded_rect(&inner);
    let dashes = gsk::Stroke::builder(stroke).dash(&[4.0 * stroke, 3.0 * stroke]).build();
    snapshot.append_stroke(&builder.to_path(), &dashes, &line);
}
