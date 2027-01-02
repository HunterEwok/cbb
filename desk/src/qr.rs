// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! QR codes: the picture of an invitation, and what a camera sees.

/// The code of the text, a string of '1' (dark) and '0' a row; none for a text that does not fit.
pub fn make(text: &str) -> Vec<String> {
    let Ok(code) = qrcode::QrCode::with_error_correction_level(text.as_bytes(), qrcode::EcLevel::M) else {
        return Vec::new();
    };
    let width = code.width();
    let bit = |c: &qrcode::Color| if *c == qrcode::Color::Dark { '1' } else { '0' };
    code.to_colors().chunks(width).map(|row| row.iter().map(bit).collect()).collect()
}

/// The texts of the codes in a grey picture, a byte a pixel and no gap between its rows.
pub fn read(gray: &[u8], width: usize, height: usize) -> Vec<String> {
    if width.checked_mul(height).is_none_or(|n| n == 0 || n > gray.len()) {
        return Vec::new();
    }
    let mut picture = rqrr::PreparedImage::prepare_from_greyscale(width, height, |x, y| gray[y * width + x]);
    picture.detect_grids().into_iter().filter_map(|g| g.decode().ok()).map(|(_, text)| text).collect()
}

#[cfg(test)]
mod tests;
