// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Files of other devices on their way from the engine into the person's
//! Downloads.

use std::collections::{HashMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use super::names;
use crate::api::MediaPart;

/// Moves the parts into the folder and gives what stands there now: each file
/// and each whole folder under a name that was free. Their names come from
/// another device, so each is cleaned, and none leads out of the folder.
pub fn take(parts: &[MediaPart], into: &Path) -> io::Result<Vec<String>> {
    fs::create_dir_all(into)?;
    let mut taken: HashSet<String> =
        fs::read_dir(into)?.filter_map(Result::ok).map(|e| e.file_name().to_string_lossy().to_lowercase()).collect();
    let (mut roots, mut order) = (HashMap::new(), Vec::new());
    for part in parts {
        let mut names = part.path.split(['/', '\\']).filter(|n| !matches!(*n, "" | "." | ".."));
        let first = names.next().unwrap_or_default();
        let root = roots.entry(first).or_insert_with(|| {
            let free = names::free(first, &mut taken);
            order.push(free.clone());
            free
        });
        let mut path = into.join(&*root);
        path.extend(names.map(|n| names::saved(&names::clean(n))));
        if part.dir {
            fs::create_dir_all(&path)?;
            continue;
        }
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut file = OpenOptions::new().write(true).create_new(true).open(&path)?;
        if part.file.is_empty() {
            file.write_all(&part.data)?;
            continue;
        }
        // The new empty file holds the name; the one that came takes its place.
        match fs::rename(&part.file, &path) {
            Err(e) if e.kind() == ErrorKind::CrossesDevices => {
                io::copy(&mut fs::File::open(&part.file)?, &mut file)?;
                fs::remove_file(&part.file)?;
            }
            other => other?,
        }
    }
    Ok(order)
}
