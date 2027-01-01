// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! `cbb agent` in a session of its own (docs/design.md, "The user's
//! session"): the real program, a service that the test plays on its control
//! socket, and the desktop's other side. On Linux and FreeBSD that is a real
//! X server, a compositor and portals that the test plays; on Windows the
//! clipboard and the windows of the one who runs the tests, and on a Mac a
//! pasteboard of the test's own. The tests check what goes over the socket
//! and what other programs see, and so not how the agent is made.

#[cfg(unix)]
#[path = "../common/mod.rs"]
mod common;
#[cfg(windows)]
#[path = "../common"]
mod common {
    mod bin;
    mod wire;
    pub use bin::cbb;
    pub use wire::{Msg, UnixListener, UnixStream, read, send};
}
mod program;
#[cfg_attr(not(any(target_os = "linux", target_os = "freebsd")), allow(dead_code, reason = "Linux's tests use more"))]
mod service;

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod bus;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod desktops;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod fds;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod link;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod media;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod paste;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod portal;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod session;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod sway;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod wayland;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod wayland_session;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod x11;

#[cfg(any(target_os = "macos", windows))]
mod computer;
#[cfg(any(target_os = "macos", windows))]
mod copies;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
mod windows_paste;

/// The examples in testdata/agent: inputs, and what the agent answers.
fn examples(name: &str) -> serde_json::Value {
    let at = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/agent").join(name);
    let text = std::fs::read(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()));
    serde_json::from_slice(&text).unwrap()
}

/// A PNG's picture as the examples write one: RGBA, row by row.
fn pixels(data: &[u8]) -> serde_json::Value {
    use base64::Engine as _;
    let mut d = png::Decoder::new(std::io::Cursor::new(data));
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    let rgba = base64::engine::general_purpose::STANDARD.encode(&buf[..info.buffer_size()]);
    serde_json::json!({"width": info.width, "height": info.height, "rgba": rgba})
}
