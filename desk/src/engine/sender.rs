// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Files and folders of this computer for one device of the group, which
//! saves them (docs/apps.md, "Files on phones and tablets"). The app reads
//! them as its user, since the service opens no file that a program names,
//! and hands their bytes over the control socket (docs/core-api.md,
//! `send_media`).

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;

use serde_json::{Value, json};

use super::{Away, Failure};
use crate::api::{ClipSendMedia, error::Kind};
use crate::files::{hex, tree};

const MOST_HEADER: u64 = 64 << 10;

/// Returns once the device has them all. How far they are the service tells
/// every app (`clip_files_moving`).
pub fn send(stream: UnixStream, files: &ClipSendMedia) -> Result<(), Failure> {
    let wrote = write(&stream, files);
    if let Err(Went::Files(refused)) = wrote {
        return Err(Failure::new("clip/files", Kind::Failed, "The files cannot be read.", refused.to_string()));
    }
    // The service may have refused them midway and said why.
    let answer = match (answer(&stream), wrote) {
        (Err(_), Err(Went::Socket(e))) => return Err(Failure::Away(Away::Broken, e.to_string())),
        (answer, _) => answer?,
    };
    refused(&answer).map_or(Ok(()), Err)
}

enum Went {
    Files(tree::Refused),
    Socket(std::io::Error),
}

impl From<std::io::Error> for Went {
    fn from(e: std::io::Error) -> Went {
        Went::Socket(e)
    }
}

/// The request with its files, message by message: each part, then its bytes, and the end.
fn write(mut to: &UnixStream, files: &ClipSendMedia) -> Result<(), Went> {
    message(&mut to, "send_media", json!({ "device": hex(&files.device) }), &[])?;
    for part in &files.parts {
        let what = if part.dir {
            json!({ "path": part.path, "dir": true })
        } else {
            json!({ "path": part.path, "size": part.size })
        };
        message(&mut to, "part", json!({ "part": what }), &[])?;
        if part.dir {
            continue;
        }
        let mut file = tree::Reader::open(part).map_err(Went::Files)?;
        while let Some(bytes) = file.more().map_err(Went::Files)? {
            message(&mut to, "data", json!({}), bytes)?;
        }
    }
    message(&mut to, "part", json!({ "done": true }), &[])?;
    Ok(())
}

fn message(to: &mut impl Write, op: &str, args: Value, payload: &[u8]) -> std::io::Result<()> {
    let mut line = json!({ "op": op, "args": args, "len": payload.len() }).to_string();
    line.push('\n');
    to.write_all(line.as_bytes())?;
    to.write_all(payload)
}

fn answer(from: &UnixStream) -> Result<Value, Failure> {
    let broken = |why: String| Failure::Away(Away::Broken, why);
    let mut line = Vec::new();
    BufReader::new(from.take(MOST_HEADER)).read_until(b'\n', &mut line).map_err(|e| broken(e.to_string()))?;
    if line.is_empty() {
        return Err(broken("the service closed the connection".into()));
    }
    serde_json::from_slice(&line).map_err(|e| broken(format!("the header of an answer does not read: {e}")))
}

/// Why the files did not go; nothing when they did. A device's refusal comes
/// with its word, and the details of an engine's error begin with its code:
/// the app has its own words for both.
fn refused(answer: &Value) -> Option<Failure> {
    let text = |key: &str| answer.get(key).and_then(Value::as_str).unwrap_or_default();
    let (error, details, why) = (text("error"), text("details"), text("why"));
    if error.is_empty() {
        return None;
    }
    if !why.is_empty() {
        return Some(Failure::new(&format!("command/{why}"), Kind::Refused, error, details));
    }
    let code = details.split([':', ' ']).next().filter(|c| c.contains('/')).unwrap_or("service/refused");
    Some(Failure::new(code, Kind::Failed, error, details))
}

#[cfg(test)]
mod tests;
