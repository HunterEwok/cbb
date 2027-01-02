// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use gtk::glib;

fn main() -> glib::ExitCode {
    let (code, next) = cbb_desktop::shell::run();
    let Some(next) = next else { return code };
    eprintln!("cbb-desktop: {}: {}", next.program.display(), next.run());
    glib::ExitCode::FAILURE
}
