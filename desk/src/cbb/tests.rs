// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;

/// A cbb of a few lines of the shell.
fn cbb(lines: &str) -> Command {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", lines, "cbb"]);
    command
}

#[test]
fn what_cbb_names_is_what_the_administrator_runs() {
    let secret = Allow::Invitation("cbb://join#secret".into());
    let names =
        r#"test "$*" = "allow -ask invitation" && test "$(cat)" = "cbb://join#secret" && echo invitation a.example"#;
    assert_eq!(misses(cbb(names), &secret).unwrap(), ["allow", "invitation", "a.example"]);
    for (what, word) in [
        (Allow::Joined, "joined"),
        (Allow::Internet, "internet"),
        (Allow::Server("cbb://server?addr=a.example:443".into()), "server"),
    ] {
        let nothing = misses(cbb(&format!("test \"$3\" = {word}")), &what).unwrap();
        assert!(nothing.is_empty(), "{word}");
    }
}

#[test]
fn why_cbb_did_not_say_it() {
    let Err(Failure::Said(text, cause)) = misses(cbb("echo 'cbb: the service is away' >&2; exit 1"), &Allow::Joined)
    else {
        panic!("cbb failed")
    };
    assert_eq!((&text[..], &cause[..]), ("the service is away", "cbb exited with 1\ncbb: the service is away"));
    let Err(Failure::Said(_, cause)) = misses(Command::new("/nothing/cbb"), &Allow::Internet) else {
        panic!("there is no such program")
    };
    assert!(cause.starts_with("cbb allow -ask internet: "));
}
