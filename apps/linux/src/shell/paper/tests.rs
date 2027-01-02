// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::time::Duration;

use gtk::glib;

use super::*;

#[test]
fn the_sheet_is_black_on_white_in_the_middle() {
    let (wide, tall) = (400, 400);
    let mut sheet = cairo::ImageSurface::create(cairo::Format::ARgb32, wide, tall).unwrap();
    let c = cairo::Context::new(&sheet).unwrap();
    draw(&c, f64::from(wide), &["CBB".into(), "ABCD EFGH".into()], &["10".into(), "01".into()]).unwrap();
    drop(c);
    let stride = sheet.stride() as usize;
    let data = sheet.data().unwrap();
    let black = |x: usize, y: usize| data[y * stride + x * 4..][..4] == [0, 0, 0, 255];
    // Two modules of 100 points each, from 100 to 300.
    assert!(black(150, 86) && black(250, 186));
    assert!(!black(250, 86) && !black(150, 186) && !black(50, 86));
    let words = (272..340).flat_map(|y| (0..400).map(move |x| (x, y))).filter(|(x, y)| black(*x, *y)).count();
    assert!(words > 50, "{words}");
}

/// The person closes the system's dialog.
#[gtk::test]
fn nothing_is_printed_after_a_no() {
    glib::timeout_add_local(Duration::from_millis(20), || {
        let all = gtk::Window::list_toplevels();
        let Some(asks) = all.iter().find_map(|w| w.downcast_ref::<gtk::PrintUnixDialog>()).filter(|d| d.is_visible())
        else {
            return glib::ControlFlow::Continue;
        };
        #[allow(deprecated)]
        asks.response(gtk::ResponseType::Cancel);
        glib::ControlFlow::Break
    });
    assert!(matches!(print(None, &["CBB".into()], &["1".into()]), Err(Failure::Cancelled)));
}
