// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The crate as C functions (include/cbb_screens.h), which the library of the
//! phones has too.
#![allow(unsafe_code)]

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, PoisonError};

use cbb_api::v1 as api;
use prost::Message;
use zeroize::Zeroize;

use crate::{Screens, wipe};

/// The screens of one app, for any of its threads.
#[derive(Default)]
pub struct Handle(Mutex<Screens>);

/// The screens of an app, nothing open. cbb_screens_free ends them.
#[unsafe(no_mangle)]
pub extern "C" fn cbb_screens_new() -> *mut Handle {
    Box::into_raw(Box::default())
}

/// Ends the screens; NULL does nothing.
///
/// # Safety
/// `screens` is NULL or came from `cbb_screens_new`, and nobody uses it any more.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbb_screens_free(screens: *mut Handle) {
    if !screens.is_null() {
        // SAFETY: it came from Box::into_raw, and this is its end.
        drop(unsafe { Box::from_raw(screens) });
    }
}

/// Takes the `len` bytes of an encoded `ScreenInput` at `input`, which it
/// overwrites with zeros, and returns the encoded `ScreenOutput`, its length in
/// `output_len`. `cbb_screens_done` takes it back. NULL only when an argument is
/// NULL.
///
/// # Safety
/// `screens` came from `cbb_screens_new`; `input` is `len` bytes that may be
/// written, `output_len` a place for a length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbb_screens_take(
    screens: *const Handle,
    input: *mut u8,
    len: usize,
    output_len: *mut usize,
) -> *mut u8 {
    if screens.is_null() || output_len.is_null() || (input.is_null() && len > 0) {
        return std::ptr::null_mut();
    }
    let bytes: &mut [u8] = if len == 0 {
        &mut []
    } else {
        // SAFETY: the caller gives len bytes that may be written.
        unsafe { std::slice::from_raw_parts_mut(input, len) }
    };
    let read = api::ScreenInput::decode(&*bytes);
    bytes.zeroize();
    // SAFETY: the caller's handle lives until cbb_screens_free.
    let mut screens = unsafe { &*screens }.0.lock().unwrap_or_else(PoisonError::into_inner);
    let mut out = match read {
        Ok(read) => taken(&mut screens, |s| s.take(read)),
        Err(e) => bug("screens/bytes", "The input of the screens could not be read.", e.to_string()),
    };
    let written = out.encode_to_vec().into_boxed_slice();
    wipe(&mut out);
    // SAFETY: the caller's place for a length.
    unsafe { *output_len = written.len() };
    Box::into_raw(written).cast()
}

/// What `f` makes of the screens, or the defect that it ran into. The screens
/// are closed then. What the engine said of the group stays, since it says it
/// again only when it changes, and so does the count of the requests: an answer
/// to one from before belongs to none of the later ones.
fn taken(screens: &mut Screens, f: impl FnOnce(&mut Screens) -> api::ScreenOutput) -> api::ScreenOutput {
    catch_unwind(AssertUnwindSafe(|| f(screens))).unwrap_or_else(|what| {
        *screens = Screens { known: std::mem::take(&mut screens.known), last: screens.last, ..Screens::default() };
        let text = what.downcast_ref::<&str>().map(|s| (*s).to_owned());
        let text = text.or_else(|| what.downcast_ref::<String>().cloned());
        bug("screens/panic", "The screens had an error and closed.", text.unwrap_or_default())
    })
}

fn bug(code: &str, message: &str, details: String) -> api::ScreenOutput {
    let kind = api::error::Kind::Bug as i32;
    let bug = api::Error { code: code.into(), kind, message: message.into(), details };
    api::ScreenOutput { bug: Some(bug), ..Default::default() }
}

/// Erases and gives back an output of `cbb_screens_take` with the length it
/// wrote; NULL does nothing.
///
/// # Safety
/// `output` and `len` are what `cbb_screens_take` gave, once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbb_screens_done(output: *mut u8, len: usize) {
    if !output.is_null() {
        // SAFETY: it came from Box::into_raw of a slice with this length.
        let mut bytes = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(output, len)) };
        bytes.zeroize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take(screens: *mut Handle, bytes: &mut [u8]) -> api::ScreenOutput {
        let mut len = 0;
        // SAFETY: the handle and the bytes live through the calls, and the output goes back once.
        unsafe {
            let out = cbb_screens_take(screens, bytes.as_mut_ptr(), bytes.len(), &raw mut len);
            let read = api::ScreenOutput::decode(std::slice::from_raw_parts(out, len)).expect("an output");
            cbb_screens_done(out, len);
            read
        }
    }

    #[test]
    fn bytes_go_in_and_come_out_and_the_input_is_erased() {
        let screens = cbb_screens_new();
        let open = api::ScreenOpen { screen: "MV".into(), ..Default::default() };
        let mut bytes = api::ScreenInput { input: Some(api::screen_input::Input::Open(open)) }.encode_to_vec();
        let out = take(screens, &mut bytes);
        assert_eq!((out.requests.len(), out.screens.len(), out.bug), (1, 1, None));
        assert!(bytes.iter().all(|b| *b == 0));
        assert_eq!(take(screens, &mut [0xff]).bug.expect("a defect").code, "screens/bytes");
        // SAFETY: nobody uses it any more.
        unsafe { cbb_screens_free(screens) };
    }

    #[test]
    fn a_defect_is_said_and_closes_the_screens() {
        let mut screens = Screens::default();
        let root = api::engine_hello_result::Role::Root as i32;
        let group = Some(api::GroupSnapshotResult { role: root, ..Default::default() });
        let state = api::AppState { group, ..Default::default() };
        let event = api::Event { event: Some(api::event::Event::StateChanged(state)) };
        screens.take(api::ScreenInput { input: Some(api::screen_input::Input::Event(event)) });
        let open = api::ScreenOpen { screen: "MV".into(), ..Default::default() };
        let first = screens.take(api::ScreenInput { input: Some(api::screen_input::Input::Open(open.clone())) });
        let late = first.requests[0].id;
        let out = taken(&mut screens, |_| panic!("a defect of the test"));
        let bug = out.bug.expect("a defect");
        assert_eq!((bug.code.as_str(), bug.details.as_str()), ("screens/panic", "a defect of the test"));
        let error = Some(api::response::Result::Error(api::Error::default()));
        let answer = api::Response { id: late, result: error };
        let out = screens.take(api::ScreenInput { input: Some(api::screen_input::Input::Answer(answer)) });
        assert_eq!(out, api::ScreenOutput::default(), "the screen that asked is closed");
        let out = screens.take(api::ScreenInput { input: Some(api::screen_input::Input::Open(open)) });
        assert!(out.requests[0].id > late);
        let Some(api::screen::Content::Move(m)) = &out.screens[0].content else { panic!("{out:?}") };
        assert!(!m.restores, "the group is known still");
    }
}
