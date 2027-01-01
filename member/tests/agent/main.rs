// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! `cbb agent` in a session of its own (docs/design.md, "The user's
//! session"): the real program, a service that the test plays on its control
//! socket, and the desktop's other side: a real X server, a compositor and
//! portals that the test plays. The tests check what goes over the socket
//! and what other programs see, and so not how the agent is made.

#![cfg(any(target_os = "linux", target_os = "freebsd"))]

mod bus;
#[path = "../common/mod.rs"]
mod common;
mod desktops;
mod fds;
mod link;
mod media;
mod paste;
mod portal;
mod service;
mod session;
mod sway;
mod wayland;
mod wayland_session;
mod x11;

/// The examples in testdata/agent, which the Go agent's tests write: inputs
/// and its answers to them.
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
