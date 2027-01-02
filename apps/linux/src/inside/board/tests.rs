// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::cell::Cell;

use super::*;
use crate::fakes::Folder;
use crate::testing::{log, until};

fn board() -> Rc<Board> {
    Board::new(&gdk::Display::default().expect("a display"), log().0)
}

fn bytes(kind: &str, bytes: &'static [u8]) -> gdk::ContentProvider {
    gdk::ContentProvider::for_bytes(kind, &glib::Bytes::from_static(bytes))
}

/// Another program copies.
fn copies(all: &[gdk::ContentProvider]) {
    let clipboard = gdk::Display::default().unwrap().clipboard();
    clipboard.set_content(Some(&gdk::ContentProvider::new_union(all))).unwrap();
}

#[gtk::test]
async fn what_a_program_copied_is_read_once() {
    let board = board();
    let text = |text: &str| gdk::ContentProvider::for_value(&text.to_value());
    copies(&[text("one\r\ntwo")]);
    assert_eq!(board.read().await, Some(Item { text: "one\ntwo".into(), ..Item::default() }));
    assert_eq!(board.read().await, None);
    copies(&[text("bold"), bytes(HTML, b"<b>bold</b>\0")]);
    assert_eq!(board.read().await.unwrap().html, "<b>bold</b>");
    copies(&[text("1234"), bytes(SECRET, b"secret"), bytes(HTML, b"<b>1234</b>")]);
    assert_eq!(board.read().await, Some(Item { text: "1234".into(), secret: true, ..Item::default() }));
    copies(&[bytes("image/jpeg", b"\xff\xd8\xff")]);
    assert_eq!(board.read().await.unwrap().image, Some((b"\xff\xd8\xff".to_vec(), "image/jpeg".into())));
    let dot = glib::Bytes::from_static(&[1, 2, 3, 255]);
    let dot = gdk::MemoryTexture::new(1, 1, gdk::MemoryFormat::R8g8b8a8, &dot, 4).upcast::<gdk::Texture>();
    copies(&[gdk::ContentProvider::for_value(&dot.to_value())]);
    let (picture, kind) = board.read().await.unwrap().image.unwrap();
    assert!(picture.starts_with(b"\x89PNG") && kind == "image/png");
    let folder = Folder::new();
    let file = gdk::FileList::from_array(&[gtk::gio::File::for_path(folder.join("a"))]);
    copies(&[gdk::ContentProvider::for_value(&file.to_value())]);
    assert_eq!(board.read().await, None);
    copies(&[bytes("application/x-odd", b"1")]);
    assert_eq!(board.read().await, None);
}

#[gtk::test]
async fn what_this_app_wrote_is_no_new_copy() {
    let board = board();
    let heard = Rc::new(Cell::new(0));
    let hears = heard.clone();
    board.on_copied(move || hears.set(hears.get() + 1));
    let item = Item { text: "from the Mac".into(), html: "<i>x</i>".into(), secret: true, ..Item::default() };
    board.write(&item);
    assert_eq!(heard.get(), 0);
    let clipboard = board.clipboard.clone();
    assert!(clipboard.formats().contain_mime_type(SECRET) && clipboard.formats().contain_mime_type(HTML));
    assert_eq!(clipboard.read_text_future().await.unwrap().as_deref(), Some("from the Mac"));
    assert_eq!(board.read().await, None);
    board.clear_if_unchanged();
    assert!(clipboard.content().is_none());
    // What a person copied after it stays.
    board.write(&Item { image: Some((vec![1], "image/png".into())), ..Item::default() });
    clipboard.set_text("mine");
    until("the copy", || heard.get() > 0).await;
    board.clear_if_unchanged();
    assert_eq!(clipboard.read_text_future().await.unwrap().as_deref(), Some("mine"));
}

/// Under Wayland a copy that came waits for the window, unless the person copies something else.
#[gtk::test]
async fn a_copy_waits_for_the_keyboard() {
    let new = || {
        let it = Rc::into_inner(board()).unwrap();
        Board { guarded: true, ..it }
    };
    let clipboard = gdk::Display::default().unwrap().clipboard();
    let board = new();
    board.write(&Item { text: "late".into(), ..Item::default() });
    clipboard.set_content(gdk::ContentProvider::NONE).unwrap();
    board.active(true);
    assert_eq!(clipboard.read_text_future().await.unwrap().as_deref(), Some("late"));
    assert!(board.waits.borrow().is_none());
    board.active(false);
    board.write(&Item { text: "later".into(), ..Item::default() });
    clipboard.set_text("mine");
    assert_eq!(board.read().await.unwrap().text, "mine");
    board.active(true);
    assert_eq!(clipboard.read_text_future().await.unwrap().as_deref(), Some("mine"));
}

#[test]
fn a_formatting_in_utf_16() {
    assert_eq!(decoded(b"\xff\xfe<\0b\0"), "<b");
    assert_eq!(decoded(b"\xfe\xff\0<\0b"), "<b");
    assert_eq!(decoded("<\u{431}>".as_bytes()), "<\u{431}>");
}
