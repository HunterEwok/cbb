// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The recovery sheet on paper, or in a PDF, which the system's print dialog
//! offers too.

use std::cell::RefCell;
use std::rc::Rc;

use cbb_desk::engine::Failure;
use cbb_desk::t;
use gtk::cairo;
use gtk::pango;
use gtk::prelude::*;

/// In points: the side of the QR code, the room around all and between the parts.
const CODE: f64 = 200.0;
const EDGE: f64 = 36.0;
const TEXT: i32 = 15;

/// Asks where to print and prints.
pub fn print(window: Option<&gtk::Window>, lines: &[String], modules: &[String]) -> Result<(), Failure> {
    let job = gtk::PrintOperation::builder()
        .job_name(t!("Recovery key"))
        .n_pages(1)
        .unit(gtk::Unit::Points)
        .embed_page_setup(true)
        .build();
    let (lines, modules) = (lines.to_vec(), modules.to_vec());
    let broke: Rc<RefCell<Option<cairo::Error>>> = Rc::default();
    let breaks = broke.clone();
    job.connect_draw_page(move |job, page, _| {
        if let Err(e) = draw(&page.cairo_context(), page.width(), &lines, &modules) {
            breaks.replace(Some(e));
            job.cancel();
        }
    });
    let ended = job.run(gtk::PrintOperationAction::PrintDialog, window);
    if let Some(e) = broke.take() {
        return Err(super::said(t!("Could not print the sheet."), e));
    }
    match ended {
        Ok(gtk::PrintOperationResult::Cancel) => Err(Failure::Cancelled),
        Ok(_) => Ok(()),
        Err(e) => Err(super::said(t!("Could not print the sheet."), e)),
    }
}

/// Black on white in the middle of the page, whatever the window looks like.
pub fn draw(c: &cairo::Context, width: f64, lines: &[String], modules: &[String]) -> Result<(), cairo::Error> {
    c.set_source_rgb(0.0, 0.0, 0.0);
    let mut top = EDGE;
    if !modules.is_empty() {
        let side = CODE / modules.len() as f64;
        let left = (width - CODE) / 2.0;
        for (y, row) in modules.iter().enumerate() {
            for (x, _) in row.bytes().enumerate().filter(|(_, m)| *m == b'1') {
                c.rectangle(left + x as f64 * side, top + y as f64 * side, side, side);
            }
        }
        c.fill()?;
        top += CODE + EDGE;
    }
    let layout = pangocairo::functions::create_layout(c);
    let mut font = pango::FontDescription::from_string("monospace");
    font.set_absolute_size(f64::from(TEXT * pango::SCALE));
    layout.set_font_description(Some(&font));
    layout.set_text(&lines.join("\n"));
    let wide = f64::from(layout.pixel_size().0);
    c.move_to((width - wide) / 2.0, top);
    pangocairo::functions::show_layout(c, &layout);
    c.status()
}

#[cfg(test)]
mod tests;
