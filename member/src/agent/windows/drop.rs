// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Files on the clipboard of Windows, as Explorer copies them: CF_HDROP, the
//! header DROPFILES and the paths, each ended by a NUL, the list by another.

use crate::error::{Error, Result};

/// The size of DROPFILES: the offset of the paths, a point, and two BOOLs,
/// the last saying that the paths are UTF-16.
const HEADER: usize = 20;

/// The paths of a CF_HDROP block; an older program gives them in the
/// system's code page, which ansi reads.
pub fn parse(data: &[u8], ansi: impl Fn(&[u8]) -> String) -> Result<Vec<String>> {
    let word = |at: usize| data.get(at..at + 4).and_then(|b| b.first_chunk()).map(|b| u32::from_le_bytes(*b));
    let (Some(at), Some(wide)) = (word(0), word(16)) else {
        return Err(Error::msg("a list of copied files without its header"));
    };
    let paths = usize::try_from(at).ok().filter(|at| *at >= HEADER).and_then(|at| data.get(at..));
    let paths = paths.ok_or_else(|| Error::msg("a list of copied files whose paths are outside it"))?;
    Ok(if wide != 0 {
        let units: Vec<u16> = paths.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).collect();
        units.split(|u| *u == 0).take_while(|p| !p.is_empty()).map(String::from_utf16_lossy).collect()
    } else {
        paths.split(|b| *b == 0).take_while(|p| !p.is_empty()).map(ansi).collect()
    })
}

/// The CF_HDROP block of paths.
pub fn make<'a>(paths: impl Iterator<Item = &'a [u16]>) -> Vec<u8> {
    let mut data = vec![0; HEADER];
    data[0] = HEADER as u8;
    data[16] = 1;
    for p in paths {
        data.extend(p.iter().chain(&[0]).flat_map(|u| u.to_le_bytes()));
    }
    data.extend([0, 0]);
    data
}
