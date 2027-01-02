// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::cell::Cell;
use std::time::Duration;

use super::*;
use crate::fakes::Folder;
use crate::testing::until;

/// A picture with the code of a text, as a source of GStreamer.
fn shows(folder: &Folder, text: &str) -> String {
    let modules = qr::make(text);
    let side = modules.len() + 8;
    let dark = |x: usize, y: usize| {
        let module = |at: usize| (at / 8).checked_sub(4);
        let row = module(y).and_then(|y| modules.get(y));
        module(x).and_then(|x| row?.as_bytes().get(x)) == Some(&b'1')
    };
    let wide = side * 8;
    let pixels: Vec<u8> =
        (0..wide * wide).flat_map(|at| [if dark(at % wide, at / wide) { 0 } else { 255 }; 3]).collect();
    let bytes = glib::Bytes::from_owned(pixels);
    let picture = gdk::MemoryTexture::new(wide as i32, wide as i32, gdk::MemoryFormat::R8g8b8, &bytes, wide * 3);
    let file = folder.join("code.png");
    picture.save_to_png(&file).unwrap();
    // The camera's picture is wider than it is high.
    format!(
        "filesrc location={} ! pngdec ! imagefreeze ! videoconvert ! videobox left=-60 right=-60 fill=white",
        file.display()
    )
}

fn of_these(elements: Vec<String>) -> Opens {
    Box::new(move || Box::pin(std::future::ready(Ok(Sources { elements: elements.clone(), keeps: None }))))
}

/// The first source that works gives the pictures, and the code in them is read.
#[gtk::test]
async fn a_code_before_the_camera_is_read() {
    let folder = Folder::new();
    let seen: Rc<RefCell<Vec<String>>> = Rc::default();
    let camera = of(of_these(vec!["nosuchsrc".into(), shows(&folder, "cbb://join#one")]), |why| panic!("{why}"));
    let reads = seen.clone();
    let view = camera(Rc::new(move |text: &str| reads.borrow_mut().push(text.to_owned())));
    let window = gtk::Window::builder().child(&view).default_width(300).default_height(300).build();
    window.present();
    until("the code", || !seen.borrow().is_empty()).await;
    assert_eq!(seen.borrow()[0], "cbb://join#one");
    assert!(view.downcast_ref::<gtk::Picture>().unwrap().paintable().is_some());
    // It stops with its view.
    window.set_child(gtk::Widget::NONE);
    glib::timeout_future(Duration::from_millis(500)).await;
    let before = seen.borrow().len();
    glib::timeout_future(Duration::from_millis(300)).await;
    assert_eq!(seen.borrow().len(), before);
    window.destroy();
}

#[gtk::test]
async fn why_no_camera_works() {
    let ends = "videotestsrc num-buffers=1 ! identity error-after=1".to_owned();
    for (opens, why) in [
        (of_these(vec!["nosuchsrc".into(), "odd\0".into(), ends]), "nosuchsrc"),
        (Box::new(|| Box::pin(std::future::ready(Err("the person did not allow it".to_owned()))) as Later<_>), "allow"),
    ] as [(Opens, &str); 2]
    {
        let said: Rc<RefCell<String>> = Rc::default();
        let tells = said.clone();
        let camera = of(opens, move |why| _ = tells.replace(why.to_owned()));
        let window = gtk::Window::builder().child(&camera(Rc::new(|_: &str| {}))).build();
        window.present();
        until("a reason", || !said.borrow().is_empty()).await;
        assert!(said.borrow().contains(why), "{}", said.borrow());
        window.destroy();
    }
}

#[test]
fn a_camera_that_is_gone_is_not_started() {
    let came = Cell::new(0);
    run(&["videotestsrc".into()], &|| came.get() > 1, |_| came.set(came.get() + 1)).unwrap();
    assert_eq!(came.get(), 2);
}

#[test]
fn without_gstreamer_there_is_no_camera() {
    let none = Path::new("libno-such-library.so.0");
    assert!(Gst::load(none, none).err().unwrap().contains("libno-such-library"));
    // Another library has other functions. Not GTK's: it may link GStreamer, and then finds them there.
    let other = Path::new("libglib-2.0.so.0");
    assert!(Gst::load(other, other).err().unwrap().contains("gst_init_check"));
    assert!(library().is_ok());
}

#[test]
fn the_light_of_a_pixel() {
    assert_eq!(gray(&[0, 0, 0, 9, 255, 255, 255, 9]), [0, 255]);
}

#[cfg(feature = "inside")]
#[test]
fn in_a_sandbox_the_desktop_gives_the_camera() {
    use crate::testing::{Desk, desk, wait};
    let desk = desk(Desk::default());
    assert!(is_there());
    let given = wait(sources()).unwrap();
    assert!(given.keeps.is_some() && given.elements[0].starts_with("pipewiresrc fd="));
    desk.with(|d| d.answer = 1);
    assert_eq!(wait(sources()).err().unwrap(), "the person did not allow it");
}

#[cfg(not(feature = "inside"))]
#[test]
fn the_cameras_of_this_computer() {
    let given = crate::testing::wait(sources()).unwrap();
    assert_eq!(given.elements, ["autovideosrc", "v4l2src"]);
    _ = is_there();
}
