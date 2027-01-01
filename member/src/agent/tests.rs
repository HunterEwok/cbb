// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The tests of the session's agent. What reads and makes the forms of a
//! Windows clipboard, and the watch of a clipboard that counts its changes,
//! are tested on every system; the desktops of Linux and FreeBSD there, and
//! the real clipboard of Windows on Windows.

use std::path::{Path, PathBuf};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod board;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod desktop;
#[cfg(target_os = "linux")] // the portals are
mod ei;
mod forms;
mod presets;
mod vectors;
mod watch;
#[cfg(windows)]
mod windows;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod wl;

/// What tells a test that it runs on its own.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
const ALONE: &str = "A_TEST_ALONE";

/// Whether the test runs in a process of its own with these variables. If
/// not, it runs the test so, by its full name: the environment is the whole
/// process's, and the other tests read it.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
#[track_caller]
pub(crate) fn alone(test: &str, vars: &[(&str, &str)]) -> bool {
    if std::env::var_os(ALONE).is_some() {
        return true;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([test, "--exact", "--nocapture"])
        .env(ALONE, "1")
        .envs(vars.iter().copied())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    let failed = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && said.contains("1 passed"), "{said}{failed}");
    false
}

/// A folder of a test's own, removed after it.
pub(crate) struct Scratch(PathBuf);

impl Scratch {
    pub(crate) fn new() -> Scratch {
        Scratch(super::media::temp_dir(&std::env::temp_dir(), "cbb-agent-test-").unwrap())
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The examples under key in the file name.
fn examples(name: &str, key: &str) -> Vec<Value> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/agent").join(name);
    let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let list = key.split('.').fold(&file, |v, k| &v[k]).as_array().unwrap();
    assert!(!list.is_empty());
    list.clone()
}

/// Bytes as the examples write them: a string where they are UTF-8, else
/// {"b64": "..."}.
fn raw(v: &Value) -> Vec<u8> {
    match v {
        Value::String(s) => s.clone().into_bytes(),
        v => STANDARD.decode(text(&v["b64"])).unwrap(),
    }
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_else(|| panic!("no string: {v}"))
}

fn flag(v: &Value) -> bool {
    v.as_bool().unwrap_or_else(|| panic!("no boolean: {v}"))
}

/// A PNG's size and its pixels as RGBA.
fn picture(data: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut d = png::Decoder::new(std::io::Cursor::new(data));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut r = d.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    buf.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::GrayscaleAlpha => buf.chunks(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        other => panic!("{other:?}"),
    };
    (info.width, info.height, seen(rgba))
}

/// The pixels without the colors of those that nobody sees.
fn seen(mut rgba: Vec<u8>) -> Vec<u8> {
    for p in rgba.chunks_mut(4).filter(|p| p[3] == 0) {
        p.fill(0);
    }
    rgba
}
