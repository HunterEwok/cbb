// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The Rust core's one entry point as C functions (docs/core-api.md), for
//! every program that links the core: `cbb_call`, `cbb_free` and `cbb_abi`,
//! declared in `include/cbb_core.h`. The Swift kit links them through that
//! header and the Kotlin kit through JNA, so the phones do not write the
//! group's rules again and none of them needs generated bindings. A request and its answer are JSON bytes, so the binding stays
//! one function wide and each caller decodes with its own JSON reader.

// As in the core: nothing outside the tests may panic, since a panic here is
// a crash of the phone's app. The C functions are the only unsafe code.
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented
    )
)]

/// Answers one request of the core (docs/core-api.md). It never fails: a
/// refusal is an answer with an error code, a message for the user and
/// the details under it, which the apps show in debug mode and always log.
pub fn call(request: Vec<u8>) -> Vec<u8> {
    cbb_core::api::call(&request)
}

/// The version of the request and answer shapes this library speaks.
pub fn abi() -> u32 {
    cbb_core::api::ABI
}

/// The C form of `abi`.
#[unsafe(no_mangle)]
pub extern "C" fn cbb_abi() -> u32 {
    cbb_core::api::ABI
}

/// The C form of `call`: answers the `len` bytes at `request` with bytes
/// the caller owns and gives back with `cbb_free`, their length written to
/// `answer_len`. A null `request` with `len` 0 is an empty request. It
/// returns null only when `answer_len` is null or `request` is null with a
/// length.
///
/// # Safety
///
/// `request` must point to `len` readable bytes (or be null with `len`
/// 0) and `answer_len` to a writable `size_t`, for the time of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbb_call(request: *const u8, len: usize, answer_len: *mut usize) -> *mut u8 {
    if answer_len.is_null() || (request.is_null() && len != 0) {
        return core::ptr::null_mut();
    }
    let req: &[u8] = if len == 0 {
        &[]
    } else {
        // SAFETY: the caller gives len readable bytes at request, not null.
        unsafe { core::slice::from_raw_parts(request, len) }
    };
    let answer = boxed(guard::answer(|| cbb_core::api::call(req)));
    // SAFETY: the caller gives a writable size_t at answer_len, not null.
    unsafe { answer_len.write(answer.len()) };
    Box::into_raw(answer).cast::<u8>()
}

/// Gives back an answer of `cbb_call`, with the length it wrote. Null does
/// nothing.
///
/// # Safety
///
/// `answer` must be null or what `cbb_call` returned, with its length, and
/// not given back before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbb_free(answer: *mut u8, len: usize) {
    if answer.is_null() {
        return;
    }
    // SAFETY: answer and len are a boxed slice cbb_call let go of.
    let mut answer = unsafe { Box::from_raw(core::ptr::slice_from_raw_parts_mut(answer, len)) };
    // An answer may hold a secret (a new key, a copy's key and text): it is
    // wiped before its memory goes back.
    cbb_core::secret::Zeroize::zeroize(&mut answer[..]);
}

/// An answer as the boxed slice C gets, of its exact length: a Vec with
/// room to spare is copied, and the bytes it leaves behind wiped, so that
/// shrinking it leaves no copy of a secret in freed memory.
fn boxed(mut answer: Vec<u8>) -> Box<[u8]> {
    if answer.len() == answer.capacity() {
        return answer.into_boxed_slice();
    }
    let out: Box<[u8]> = answer.as_slice().into();
    cbb_core::secret::Zeroize::zeroize(&mut answer);
    out
}

pub mod guard;
mod room;

pub mod engine;
/// The logic of the apps' screens (screens/, docs/screens.md): its C functions
/// are in this library too.
pub use cbb_screens::c as screens;

/// The answer of the last panic this library caught, for a function that
/// could only answer null (docs/core-api.md, "Panics"), given back with
/// `cbb_free`; null when nothing panicked or `answer_len` is null.
///
/// # Safety
///
/// `answer_len` must be null or point to a writable `size_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbb_last_panic(answer_len: *mut usize) -> *mut u8 {
    match guard::last_answer() {
        Some(a) if !answer_len.is_null() => {
            let a = a.into_boxed_slice();
            // SAFETY: the caller gives a writable size_t at answer_len, not null.
            unsafe { answer_len.write(a.len()) };
            Box::into_raw(a).cast::<u8>()
        }
        _ => core::ptr::null_mut(),
    }
}

/// Panics inside the guard and answers it, code 5, given back with
/// `cbb_free`: the wrappers' tests check that a panic is an answer and the
/// app goes on.
///
/// # Safety
///
/// `answer_len` must point to a writable `size_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbb_test_panic(answer_len: *mut usize) -> *mut u8 {
    if answer_len.is_null() {
        return core::ptr::null_mut();
    }
    let a = guard::test_panic().into_boxed_slice();
    // SAFETY: the caller gives a writable size_t at answer_len, not null.
    unsafe { answer_len.write(a.len()) };
    Box::into_raw(a).cast::<u8>()
}

mod answer;
pub mod piv;
pub mod qr;

/// Hands an answer to C: its bytes, which the caller gives back with
/// `cbb_free`, their length written to `answer_len` when not null.
fn to_c(answer: Vec<u8>, answer_len: *mut usize) -> *mut u8 {
    if answer_len.is_null() {
        return core::ptr::null_mut();
    }
    let answer = boxed(answer);
    // SAFETY: the caller gives a writable size_t at answer_len, not null.
    unsafe { answer_len.write(answer.len()) };
    Box::into_raw(answer).cast::<u8>()
}

/// The texts of the QR codes in a grey frame (src/qr.rs): `gray` holds
/// `height` rows of `width` bytes, `stride` bytes apart. The answer is
/// `{"texts": [...]}`; null only when `answer_len` is null or `gray` is.
///
/// # Safety
///
/// `gray` must point to `stride * (height - 1) + width` readable bytes and
/// `answer_len` to a writable `size_t`, for the time of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbb_qr_read(
    gray: *const u8,
    width: usize,
    height: usize,
    stride: usize,
    answer_len: *mut usize,
) -> *mut u8 {
    if gray.is_null() {
        return core::ptr::null_mut();
    }
    // The length is checked before a slice is made of gray: one that
    // overflows, or passes what a slice can hold, is refused here.
    let Some(len) = qr::frame_len(width, height, stride) else {
        return to_c(guard::answer(qr::refused), answer_len);
    };
    // SAFETY: the caller gives that many readable bytes at gray.
    let frame = unsafe { core::slice::from_raw_parts(gray, len) };
    to_c(guard::answer(|| qr::read(frame, width, height, stride)), answer_len)
}

/// The QR code of `len` bytes of text at `text`, for an app that cannot
/// draw one itself (an Apple Watch's): the answer is `{"ok": {"modules":
/// [...]}}`, a string of '1' (dark) and '0' per row, or an error; null only when
/// `answer_len` is null or `text` is null with a length.
///
/// # Safety
///
/// `text` must point to `len` readable bytes (or be null with `len` 0) and
/// `answer_len` to a writable `size_t`, for the time of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbb_qr_make(text: *const u8, len: usize, answer_len: *mut usize) -> *mut u8 {
    if text.is_null() && len != 0 {
        return core::ptr::null_mut();
    }
    let bytes: &[u8] = if len == 0 {
        &[]
    } else {
        // SAFETY: the caller gives len readable bytes at text, not null.
        unsafe { core::slice::from_raw_parts(text, len) }
    };
    to_c(guard::answer(|| qr_make(bytes)), answer_len)
}

/// What `cbb_qr_make` answers.
fn qr_make(text: &[u8]) -> Vec<u8> {
    #[derive(serde::Serialize)]
    struct Made {
        modules: Vec<String>,
    }
    answer::answer(
        core::str::from_utf8(text)
            .map_err(|_| cbb_core::error::Error::msg("the text is not UTF-8"))
            .and_then(answer::modules)
            .map(|modules| Made { modules }),
    )
}

/// The digits of a new device in `len` bytes of text at `text`, as a person typed them
/// in any script that the core reads, for an app that compares them itself (an iPhone
/// with its watch's): the answer is `{"ok": {"digits": "..."}}`, in ASCII, or an error;
/// null only when `answer_len` is null or `text` is null with a length.
///
/// # Safety
///
/// As for [`cbb_qr_make`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbb_digits_read(text: *const u8, len: usize, answer_len: *mut usize) -> *mut u8 {
    if text.is_null() && len != 0 {
        return core::ptr::null_mut();
    }
    let bytes: &[u8] = if len == 0 {
        &[]
    } else {
        // SAFETY: the caller gives len readable bytes at text, not null.
        unsafe { core::slice::from_raw_parts(text, len) }
    };
    to_c(guard::answer(|| digits_read(bytes)), answer_len)
}

/// What `cbb_digits_read` answers.
fn digits_read(text: &[u8]) -> Vec<u8> {
    #[derive(serde::Serialize)]
    struct Read {
        digits: String,
    }
    let read = core::str::from_utf8(text).ok().and_then(|t| cbb_core::bus::joining::typed(t).ok());
    let digits = read.and_then(|d| String::from_utf8(d.to_vec()).ok());
    answer::answer(
        digits.map(|digits| Read { digits }).ok_or_else(|| cbb_core::error::Error::msg("these are no digits")),
    )
}

/// Starts the app API's engine (src/engine.rs, docs/api.md): `config` is an
/// encoded `EngineConfig`, `host` the platform's callbacks. Writes an
/// encoded `Response` to `answer` (`done`, or the error), with its length
/// in `answer_len`, to give back with `cbb_free`; returns the engine, or
/// null when it did not start.
///
/// # Safety
///
/// `config` must point to `len` readable bytes, `host` to a `cbb_host`
/// whose callbacks work with its `ctx` from any thread for the rest of the
/// process, and `answer` and `answer_len` must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbb_engine_open(
    config: *const u8,
    len: usize,
    host: *const engine::Host,
    answer: *mut *mut u8,
    answer_len: *mut usize,
) -> *mut engine::Engine {
    if (config.is_null() && len != 0) || host.is_null() || answer.is_null() || answer_len.is_null() {
        return core::ptr::null_mut();
    }
    let cfg: &[u8] = if len == 0 {
        &[]
    } else {
        // SAFETY: the caller gives len readable bytes at config.
        unsafe { core::slice::from_raw_parts(config, len) }
    };
    // SAFETY: the caller gives a cbb_host at host.
    let host = unsafe { *host };
    let (e, ans) = guard::or(|| (None, engine::panicked()), || engine::Engine::open(cfg, host));
    let ans = boxed(ans);
    // SAFETY: the caller gives writable pointers at answer and answer_len.
    unsafe {
        answer_len.write(ans.len());
        answer.write(Box::into_raw(ans).cast::<u8>());
    }
    e.map_or(core::ptr::null_mut(), |e| Box::into_raw(Box::new(e)))
}

/// Answers an encoded `Request` with an encoded `Response`, its length in
/// `answer_len`, to give back with `cbb_free`. An operation that waits for
/// the network or a person blocks, so the app calls it off its main thread.
///
/// # Safety
///
/// `e` must be an engine of `cbb_engine_open`; `request` must point to
/// `len` readable bytes and `answer_len` be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbb_engine_call(
    e: *const engine::Engine,
    request: *const u8,
    len: usize,
    answer_len: *mut usize,
) -> *mut u8 {
    // SAFETY: as the function's contract says.
    let Some(e) = (unsafe { e.as_ref() }) else { return core::ptr::null_mut() };
    if (request.is_null() && len != 0) || answer_len.is_null() {
        return core::ptr::null_mut();
    }
    let req: &[u8] = if len == 0 {
        &[]
    } else {
        // SAFETY: the caller gives len readable bytes at request.
        unsafe { core::slice::from_raw_parts(request, len) }
    };
    let ans = boxed(guard::or(engine::panicked, || e.call(req)));
    // SAFETY: the caller gives a writable size_t at answer_len.
    unsafe { answer_len.write(ans.len()) };
    Box::into_raw(ans).cast::<u8>()
}

/// Stops the engine. The pointer stays valid for the rest of the process,
/// so that a call on another thread gets an answer instead of freed
/// memory; closing it again does nothing.
///
/// # Safety
///
/// `e` must be null or an engine of `cbb_engine_open`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbb_engine_close(e: *mut engine::Engine) {
    // SAFETY: e is null or a box cbb_engine_open let go of and nothing frees.
    if let Some(e) = unsafe { e.as_ref() } {
        guard::or(|| (), || e.close());
    }
}

/// Answers the `request` of `cbb_host.chip_sign` (docs/core-api.md): with
/// `outcome` 0 the `len` bytes at `bytes` are the signature; 1 says that the person
/// did not confirm, 2 that the chip does not have the key any more, 3 that it
/// makes no such signature, and another number that it did not work this time;
/// `bytes` are then the cause as UTF-8 text, or nothing. From any thread, also
/// inside `chip_sign`, after `chip_cancel` and after `cbb_engine_close`: an answer
/// that nobody waits for goes nowhere.
///
/// # Safety
///
/// `bytes` must point to `len` readable bytes, or be null with `len` 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbb_chip_signed(request: u64, outcome: i32, bytes: *const u8, len: usize) {
    let bytes: &[u8] = if bytes.is_null() || len == 0 {
        &[]
    } else {
        // SAFETY: the caller gives len readable bytes at bytes, not null.
        unsafe { core::slice::from_raw_parts(bytes, len) }
    };
    guard::or(|| (), || engine::signed(request, outcome, bytes));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The library answers as the core does.
    #[test]
    fn answers_as_the_core() {
        let req = format!(r#"{{"abi":{},"op":"version"}}"#, abi());
        let answer: serde_json::Value = serde_json::from_slice(&call(req.into_bytes())).unwrap();
        assert_eq!(answer["ok"]["abi"], abi());
        let answer: serde_json::Value = serde_json::from_slice(&call(b"nonsense".to_vec())).unwrap();
        assert_eq!(answer["error"]["name"], "request");
    }

    /// The C functions answer as the core does, give the answer back, and
    /// refuse null pointers without reading them.
    #[test]
    fn answers_through_c() {
        assert_eq!(cbb_abi(), abi());
        let req = format!(r#"{{"abi":{},"op":"version"}}"#, abi()).into_bytes();
        let mut n = 0usize;
        // SAFETY: req and n live for the call; the answer is freed once.
        let got = unsafe {
            let p = cbb_call(req.as_ptr(), req.len(), &mut n);
            assert!(!p.is_null());
            let got = core::slice::from_raw_parts(p, n).to_vec();
            cbb_free(p, n);
            got
        };
        assert_eq!(got, call(req.clone()));
        // SAFETY: null pointers are refused or read as an empty request.
        unsafe {
            assert!(cbb_call(req.as_ptr(), 0, core::ptr::null_mut()).is_null());
            assert!(cbb_call(core::ptr::null(), 3, &mut n).is_null());
            let p = cbb_call(core::ptr::null(), 0, &mut n);
            let answer: serde_json::Value = serde_json::from_slice(core::slice::from_raw_parts(p, n)).unwrap();
            assert_eq!(answer["error"]["name"], "request");
            cbb_free(p, n);
            cbb_free(core::ptr::null_mut(), 0);
        }
    }

    /// The C functions of the QR codes read no byte past
    /// what they are given, refuse null pointers, and hand back answers
    /// that free cleanly; Miri runs this (docs/testing.md, "Unsafe code").
    #[test]
    fn qr_through_c() {
        let error = |p: *mut u8, n: usize| -> serde_json::Value {
            assert!(!p.is_null());
            // SAFETY: p is an answer of n bytes, freed once here.
            unsafe {
                let v = serde_json::from_slice(core::slice::from_raw_parts(p, n)).unwrap();
                cbb_free(p, n);
                v
            }
        };
        let mut n = 0usize;
        // A frame of exactly stride * (height - 1) + width bytes, in a box
        // of that size, so that a read past it is an error under Miri.
        let (w, h, stride) = (4usize, 3usize, 6usize);
        let frame = vec![255u8; stride * (h - 1) + w].into_boxed_slice();
        // SAFETY: frame holds the bytes the size names; n is writable.
        unsafe {
            let got = error(cbb_qr_read(frame.as_ptr(), w, h, stride, &mut n), n);
            assert!(got.get("ok").is_some() || got.get("error").is_some(), "{got}");
            assert!(cbb_qr_read(core::ptr::null(), w, h, stride, &mut n).is_null());
            assert!(cbb_qr_read(frame.as_ptr(), w, h, stride, core::ptr::null_mut()).is_null());
            // A stride narrower than the width is refused, not read.
            let got = error(cbb_qr_read(frame.as_ptr(), w, 1, w - 1, &mut n), n);
            assert!(got.get("error").is_some(), "{got}");
            // A size whose length overflows is refused before a slice is
            // made of the pointer, so no byte of it is read.
            let got = error(cbb_qr_read(frame.as_ptr(), w, h, usize::MAX, &mut n), n);
            assert!(got.get("error").is_some(), "{got}");
            let got = error(cbb_qr_read(frame.as_ptr(), w, 2, isize::MAX as usize, &mut n), n);
            assert!(got.get("error").is_some(), "{got}");
        }
        // A code made here reads back as the text it was made of: a square
        // of modules, each row as long as the code is tall.
        // SAFETY: the texts live for each call; n is writable.
        unsafe {
            let text = b"cbb://watch?n=Watch&c=00ff";
            let got = error(cbb_qr_make(text.as_ptr(), text.len(), &mut n), n);
            let rows = got["ok"]["modules"].as_array().unwrap();
            assert!(rows.len() >= 21, "{got}");
            assert!(rows.iter().all(|r| r.as_str().unwrap().len() == rows.len()
                && r.as_str().unwrap().bytes().all(|c| c == b'0' || c == b'1')));
            let bad = [0xffu8, 0xfe];
            let got = error(cbb_qr_make(bad.as_ptr(), bad.len(), &mut n), n);
            assert_eq!(got["error"]["message"], "the text is not UTF-8");
            assert!(cbb_qr_make(core::ptr::null(), 1, &mut n).is_null());
            assert!(cbb_qr_make(text.as_ptr(), text.len(), core::ptr::null_mut()).is_null());
        }
        // SAFETY: the texts live for each call; n is writable.
        unsafe {
            for text in ["4907 2273", "٤٩٠٧-٢٢٧٣", "۴۹۰۷۲۲۷۳", "४९०७ २२७३"] {
                let got = error(cbb_digits_read(text.as_ptr(), text.len(), &mut n), n);
                assert_eq!(got["ok"]["digits"], "49072273", "{text}");
            }
            for text in [&b""[..], b"cbb://watch?aB3_", &[0xff, 0xfe]] {
                let got = error(cbb_digits_read(text.as_ptr(), text.len(), &mut n), n);
                assert_eq!(got["error"]["message"], "these are no digits");
            }
            assert!(cbb_digits_read(core::ptr::null(), 1, &mut n).is_null());
            assert!(cbb_digits_read(b"1".as_ptr(), 1, core::ptr::null_mut()).is_null());
        }
        // SAFETY: p is an answer of n bytes, freed once.
        unsafe {
            assert!(to_c(Vec::new(), core::ptr::null_mut()).is_null());
            let p = to_c(b"{}".to_vec(), &mut n);
            assert_eq!((core::slice::from_raw_parts(p, n), n), (&b"{}"[..], 2));
            cbb_free(p, n);
        }
    }

    /// include/cbb_core.h declares the C functions this library exports.
    #[test]
    fn the_header_declares_them() {
        let h = include_str!("../include/cbb_core.h");
        for decl in [
            "uint32_t cbb_abi(void);",
            "uint8_t *cbb_call(const uint8_t *request, size_t len, size_t *answer_len);",
            "void cbb_free(uint8_t *answer, size_t len);",
            "uint8_t *cbb_engine_call(const cbb_engine *e, const uint8_t *request, size_t len, size_t *answer_len);",
            "void cbb_engine_close(cbb_engine *e);",
        ] {
            assert!(h.contains(decl), "{decl}");
        }
    }
}
