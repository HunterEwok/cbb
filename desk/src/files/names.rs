// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The names of files in a copy, which every system must take
//! (docs/protocol.md, section 1).

use std::collections::HashSet;

/// The most bytes of a path, and of a name.
pub const MOST_PATH: usize = 16 << 10;
pub const MOST_NAME: usize = 765;

fn bad(c: char) -> bool {
    c < ' ' || ('\u{7f}'..='\u{9f}').contains(&c) || "/\\:*?\"<>|".contains(c)
}

/// Whether the path is names joined by "/" that every system takes, as a receiver writes them too.
pub fn path_fits(path: &str) -> bool {
    let saved: usize = path.split('/').map(|n| saved(n).len() + 1).sum();
    !path.is_empty() && path.len() <= MOST_PATH && saved <= MOST_PATH + 1 && path.split('/').all(fits)
}

/// Whether every system takes the name.
pub fn fits(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MOST_NAME
        && saved(name).len() <= MOST_NAME
        && !matches!(name, "." | "..")
        && !name.contains(bad)
        && !name.ends_with(['.', ' '])
        && !(device(name) && plain(name))
}

fn base(name: &str) -> &str {
    name.split('.').next().unwrap_or(name)
}

/// A port of Windows, COM or LPT, and what follows it.
fn port(head: &str) -> Option<char> {
    let number = head.strip_prefix("COM").or_else(|| head.strip_prefix("LPT"))?;
    let mut number = number.chars();
    number.next().filter(|_| number.next().is_none())
}

/// A device name that Windows reserves in its plain form, which no copy may hold.
fn plain(name: &str) -> bool {
    let head = base(name).to_ascii_uppercase();
    matches!(head.as_str(), "CON" | "PRN" | "AUX" | "NUL") || port(&head).is_some_and(|n| ('1'..='9').contains(&n))
}

/// Whether the name is a device of Windows: what stands before its first dot,
/// without the spaces at the end.
pub fn device(name: &str) -> bool {
    let head = base(name).trim_end_matches(' ').to_ascii_uppercase();
    matches!(head.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        || port(&head).is_some_and(|n| n.is_ascii_digit() || matches!(n, '\u{b9}' | '\u{b2}' | '\u{b3}'))
}

/// The name under which a receiver writes it: a device of Windows gets "_" after its base.
pub fn saved(name: &str) -> String {
    let base = base(name);
    if device(name) { format!("{base}_{}", &name[base.len()..]) } else { name.to_owned() }
}

/// A name that every system takes, made of one that a system gave.
pub fn clean(given: &str) -> String {
    let mut name: String = given.chars().map(|c| if bad(c) { '_' } else { c }).collect();
    loop {
        if matches!(name.as_str(), "" | "." | "..") {
            return "_".to_owned();
        }
        let mut fixed = saved(&name);
        if fixed.ends_with(['.', ' ']) {
            fixed.push('_');
        }
        if fixed.len() <= MOST_NAME {
            return fixed;
        }
        name.pop();
    }
}

/// A clean name beside the ones taken before it, in any case: " (2)" and so
/// on goes before its extension.
pub fn free(given: &str, taken: &mut HashSet<String>) -> String {
    let clean_name = clean(given);
    let mut name = clean_name.clone();
    let mut n = 2;
    while !taken.insert(name.to_lowercase()) {
        let dot = clean_name.rfind('.').filter(|d| *d > 0).unwrap_or(clean_name.len());
        name = clean(&format!("{} ({n}){}", &clean_name[..dot], &clean_name[dot..]));
        n += 1;
    }
    name
}
