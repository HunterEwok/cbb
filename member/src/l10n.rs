// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The command line in the user's language (docs/roadmap.md, item 49), chosen
//! as every console program and installer of the project chooses it
//! (packaging/l10n.sh, packaging/windows/l10n.ps1): `CBB_LANG` when it is
//! set; else the locale (`LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG`, as
//! gettext reads them; C and POSIX are English); else, when the locale is
//! empty, the system's language (a Mac's first language in its settings, as
//! the user who ran sudo has them; Windows' display language; the system
//! locale of /etc/locale.conf or /etc/default/locale elsewhere); else
//! English, as for a language the project has no translation for. The translations are `member/l10n/<language>.json`, each an
//! object from the English text to the translated one; a text is written
//! with `tr!`, whose `{}` take the arguments in order and `{0}`, `{1}` by
//! their place, so that a translation may put them in another order.
//!
//! Only what the command line says to its user is translated; the service's
//! log and the errors the service sends stay in English.

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::OnceLock;

/// The languages of the project besides English, with their translations.
const CATALOGS: &[(&str, &str)] = &[
    ("zh", include_str!("../l10n/zh.json")),
    ("es", include_str!("../l10n/es.json")),
    ("ru", include_str!("../l10n/ru.json")),
    ("ar", include_str!("../l10n/ar.json")),
    ("sw", include_str!("../l10n/sw.json")),
    ("he", include_str!("../l10n/he.json")),
    ("hi", include_str!("../l10n/hi.json")),
];

/// The languages of the catalogs, besides English.
#[cfg_attr(not(any(target_os = "macos", target_os = "linux")), allow(dead_code))]
pub const LANGS: [&str; 7] = ["zh", "es", "ru", "ar", "sw", "he", "hi"];

/// The text in the user's language, or the English one as it is.
macro_rules! tr {
    ($s:literal) => {
        $crate::l10n::text($s)
    };
    ($s:literal, $($a:expr),+ $(,)?) => {
        $crate::l10n::fill($crate::l10n::text($s), &[$(&$a as &dyn ::std::fmt::Display),+])
    };
}

/// The language of the locale the variables give, in their order of
/// precedence: one of the catalogs' or "en". `LANGUAGE` is a list, and C
/// and POSIX mean English.
pub fn pick(vars: &[Option<String>]) -> &'static str {
    for v in vars.iter().flatten() {
        if v.is_empty() {
            continue;
        }
        for entry in v.split(':') {
            let code = entry.split(['_', '.', '@', '-']).next().unwrap_or("").to_ascii_lowercase();
            if code == "c" || code == "posix" || code == "en" {
                return "en";
            }
            if let Some((c, _)) = CATALOGS.iter().find(|(c, _)| *c == code) {
                return c;
            }
        }
        // The first variable set decides, as in gettext; a language the
        // project has no words for is English.
        return "en";
    }
    "en"
}

/// The user's language, read once.
fn lang() -> &'static str {
    // Tests compare the English texts, whatever the developer's locale.
    if cfg!(test) {
        return "en";
    }
    static LANG: OnceLock<&'static str> = OnceLock::new();
    LANG.get_or_init(|| {
        let var = |k: &str| std::env::var(k).ok();
        choose(
            var("CBB_LANG"),
            &[var("LANGUAGE"), var("LC_ALL"), var("LC_MESSAGES"), var("LANG")],
            system_language,
        )
    })
}

/// The language from CBB_LANG, the locale's variables (LANGUAGE, LC_ALL,
/// LC_MESSAGES, LANG) and, only when the locale is empty, the system's.
fn choose(cbb_lang: Option<String>, env: &[Option<String>; 4], system: impl FnOnce() -> Option<String>) -> &'static str {
    if let Some(l) = cbb_lang.filter(|l| !l.is_empty()) {
        return pick(&[Some(l)]);
    }
    let locale = &env[1..];
    let Some(first) = locale.iter().flatten().find(|v| !v.is_empty()) else {
        return pick(&[system()]);
    };
    // LANGUAGE counts only when the locale is not C, as in gettext.
    if is_c(first) {
        return "en";
    }
    pick(env)
}

/// Whether a locale is C or POSIX, in which LANGUAGE does not count.
fn is_c(locale: &str) -> bool {
    locale == "C" || locale.starts_with("C.") || locale == "POSIX"
}

/// The system's language when the locale says none, as packaging/l10n.sh
/// reads it.
#[cfg(target_os = "macos")]
fn system_language() -> Option<String> {
    // The languages of the user who ran sudo, since root has none set.
    let sudo_user = std::env::var("SUDO_USER").ok().filter(|u| !u.is_empty());
    let mut cmd = match sudo_user {
        Some(u) if unsafe { libc::geteuid() } == 0 => {
            let mut c = std::process::Command::new("/usr/bin/sudo");
            c.args(["-n", "-u", &u, "/usr/bin/defaults"]);
            c
        }
        _ => std::process::Command::new("/usr/bin/defaults"),
    };
    let out = cmd.args(["read", "-g", "AppleLanguages"]).stderr(std::process::Stdio::null()).output().ok()?;
    first_apple_language(&String::from_utf8_lossy(&out.stdout))
}

/// The first language of `defaults read -g AppleLanguages`, a list such as
/// `(\n    "ru-GB",\n    "en-GB"\n)`.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn first_apple_language(list: &str) -> Option<String> {
    list.lines().find_map(|l| {
        let l = l.trim_start().trim_start_matches('"');
        let end = l.find(|c: char| !(c.is_ascii_alphabetic() || c == '-')).unwrap_or(l.len());
        (end > 0 && l.starts_with(|c: char| c.is_ascii_alphabetic())).then(|| l[..end].to_string())
    })
}

#[cfg(windows)]
fn system_language() -> Option<String> {
    use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
    let (mut count, mut len) = (0u32, 0u32);
    // SAFETY: the first call asks only for the length of the list.
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, std::ptr::null_mut(), &mut len) } == 0 || len == 0 {
        return None;
    }
    let mut buf = vec![0u16; len as usize];
    // SAFETY: buf holds len UTF-16 units, as the first call asked for.
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, buf.as_mut_ptr(), &mut len) } == 0 {
        return None;
    }
    // A list of names, each ended by a NUL; the first is the display language.
    let first: Vec<u16> = buf.iter().copied().take_while(|&c| c != 0).collect();
    Some(String::from_utf16_lossy(&first)).filter(|l| !l.is_empty())
}

#[cfg(not(any(target_os = "macos", windows)))]
fn system_language() -> Option<String> {
    ["/etc/locale.conf", "/etc/default/locale"]
        .iter()
        .find_map(|f| std::fs::read_to_string(f).ok().and_then(|text| system_locale(&text)))
}

/// The locale a system locale file sets (KEY=value lines, values maybe
/// quoted), in the variables' order of precedence.
#[cfg_attr(any(target_os = "macos", windows), allow(dead_code))]
fn system_locale(text: &str) -> Option<String> {
    let get = |key: &str| {
        text.lines().find_map(|l| {
            let v = l.trim().strip_prefix(key)?.strip_prefix('=')?;
            Some(v.trim().trim_matches(['"', '\'']).to_string()).filter(|v| !v.is_empty())
        })
    };
    let locale = [get("LC_ALL"), get("LC_MESSAGES"), get("LANG")];
    let first = locale.iter().flatten().next()?.clone();
    match get("LANGUAGE") {
        Some(list) if !is_c(&first) => Some(list),
        _ => Some(first),
    }
}

/// The translation of an English text into the language, if there is one.
pub fn lookup(lang: &str, english: &str) -> Option<&'static str> {
    static TABLES: OnceLock<HashMap<&'static str, HashMap<String, String>>> = OnceLock::new();
    let tables = TABLES.get_or_init(|| {
        CATALOGS
            .iter()
            .map(|(c, json)| (*c, serde_json::from_str::<HashMap<String, String>>(json).unwrap_or_default()))
            .collect()
    });
    tables.get(lang)?.get(english).map(String::as_str).filter(|t| !t.is_empty())
}

/// The text in the user's language.
pub fn text(english: &'static str) -> &'static str {
    match lang() {
        "en" => english,
        l => lookup(l, english).unwrap_or(english),
    }
}

/// The text with its `{}` (in order) and `{N}` (by place) replaced by the
/// arguments; `{{` and `}}` are braces.
pub fn fill(template: &str, args: &[&dyn Display]) -> String {
    let mut out = String::with_capacity(template.len() + 16 * args.len());
    let mut next = 0;
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push('}');
            }
            '{' => {
                let mut index = String::new();
                for d in chars.by_ref() {
                    if d == '}' {
                        break;
                    }
                    index.push(d);
                }
                let i = if index.is_empty() {
                    next += 1;
                    next - 1
                } else {
                    index.parse().unwrap_or(usize::MAX)
                };
                if let Some(a) = args.get(i) {
                    out.push_str(&a.to_string());
                }
            }
            c => out.push(c),
        }
    }
    out
}

/// The arguments a text takes: its `{}` and `{N}`, by place.
#[cfg(test)]
fn places(template: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut next = 0;
    let mut rest = template.replace("{{", "").replace("}}", "");
    while let Some(start) = rest.find('{') {
        let end = rest[start..].find('}').map_or(rest.len(), |e| start + e);
        let index = &rest[start + 1..end];
        out.push(if index.is_empty() {
            next += 1;
            next - 1
        } else {
            index.parse().unwrap_or(usize::MAX)
        });
        rest = rest[(end + 1).min(rest.len())..].to_string();
    }
    out.sort_unstable();
    out
}

#[cfg(test)]
mod tests {
    use super::{CATALOGS, choose, fill, first_apple_language, lookup, pick, places, system_locale};
    use std::collections::{BTreeSet, HashMap};

    fn s(v: &str) -> Option<String> {
        Some(v.to_string())
    }

    /// The first variable set decides; a list and the parts after the
    /// language are read; C and an unknown language are English.
    #[test]
    fn picks_the_language() {
        assert_eq!(pick(&[None, s("ru_RU.UTF-8")]), "ru");
        assert_eq!(pick(&[s(""), s("he_IL")]), "he");
        assert_eq!(pick(&[s("sw:ru"), s("ru_RU.UTF-8")]), "sw");
        assert_eq!(pick(&[s("fr_FR.UTF-8"), s("ru_RU")]), "en");
        assert_eq!(pick(&[s("C.UTF-8"), s("zh_CN")]), "en");
        assert_eq!(pick(&[s("zh-Hans")]), "zh");
        assert_eq!(pick(&[None, None]), "en");
    }

    /// CBB_LANG first, then the locale, then the system's language only
    /// when the locale is empty; C is English and keeps the system out.
    #[test]
    fn chooses_like_the_installers() {
        let none: [Option<String>; 4] = [None, None, None, None];
        let ru = || s("ru-GB");
        assert_eq!(choose(s("he"), &[None, None, None, s("ru_RU.UTF-8")], ru), "he");
        assert_eq!(choose(s("fr"), &none, ru), "en");
        assert_eq!(choose(s(""), &[None, None, None, s("es_ES.UTF-8")], ru), "es");
        assert_eq!(choose(None, &[None, None, None, s("en_GB.UTF-8")], ru), "en");
        assert_eq!(choose(None, &[s("zh:en"), None, None, s("en_GB.UTF-8")], ru), "zh");
        assert_eq!(choose(None, &[s("zh"), None, None, s("C.UTF-8")], ru), "en");
        assert_eq!(choose(None, &[s("zh"), None, None, s("POSIX")], ru), "en");
        assert_eq!(choose(None, &none, ru), "ru");
        assert_eq!(choose(None, &[s("zh"), s(""), None, None], ru), "ru");
        assert_eq!(choose(None, &none, || None), "en");
        assert_eq!(choose(None, &none, || s("fr-FR")), "en");
    }

    /// A Mac's list, Windows' name and a system locale file are read as the
    /// installers read them.
    #[test]
    fn reads_the_system_language() {
        assert_eq!(first_apple_language("(\n    \"ru-GB\",\n    \"en-GB\"\n)\n").as_deref(), Some("ru-GB"));
        assert_eq!(first_apple_language("(\n    \"zh-Hans-CN\"\n)").as_deref(), Some("zh-Hans-CN"));
        assert_eq!(first_apple_language("(\n    en\n)").as_deref(), Some("en"));
        assert_eq!(first_apple_language(""), None);
        assert_eq!(system_locale("# set by localectl\nLANG=\"ru_RU.UTF-8\"\n").as_deref(), Some("ru_RU.UTF-8"));
        assert_eq!(system_locale("LANG=en_US.UTF-8\nLC_MESSAGES=he_IL.UTF-8\n").as_deref(), Some("he_IL.UTF-8"));
        assert_eq!(system_locale("LANG=es_ES.UTF-8\nLANGUAGE=sw:es\n").as_deref(), Some("sw:es"));
        assert_eq!(system_locale("LANG=C.UTF-8\nLANGUAGE=ru\n").as_deref(), Some("C.UTF-8"));
        assert_eq!(system_locale("LC_TIME=ru_RU.UTF-8\n"), None);
    }

    /// The arguments go in order, or by their place.
    #[test]
    fn fills_the_arguments() {
        assert_eq!(fill("Joined the group {} as {}.", &[&"ab", &"cd"]), "Joined the group ab as cd.");
        assert_eq!(fill("{1}: {0}", &[&"a", &2]), "2: a");
        assert_eq!(fill("{{}} {}", &[&"x"]), "{} x");
        assert_eq!(fill("no {}", &[]), "no ");
    }

    /// The English texts the sources give tr!, as Rust reads their string
    /// literals.
    fn english() -> BTreeSet<String> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut out = BTreeSet::new();
        let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).collect();
        files.retain(|p| p.extension().is_some_and(|e| e == "rs") && !p.ends_with("l10n.rs"));
        for f in files {
            let src = std::fs::read_to_string(&f).unwrap();
            let mut rest = src.as_str();
            while let Some(i) = rest.find("tr!(") {
                let word = i > 0 && rest[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_');
                rest = &rest[i + 4..];
                let at = rest.len() - rest.trim_start().len();
                if word || !rest[at..].starts_with('"') {
                    continue;
                }
                rest = &rest[at + 1..];
                let mut text = String::new();
                let mut chars = rest.char_indices();
                while let Some((j, c)) = chars.next() {
                    match c {
                        '"' => {
                            rest = &rest[j..];
                            break;
                        }
                        '\\' => match chars.next().map(|(_, c)| c) {
                            Some('n') => text.push('\n'),
                            Some('t') => text.push('\t'),
                            Some('"') => text.push('"'),
                            Some('\\') => text.push('\\'),
                            // A line continuation skips the newline and
                            // the next line's leading spaces.
                            Some('\n') => {
                                let skip = chars.clone().take_while(|(_, c)| c.is_whitespace()).count();
                                for _ in 0..skip {
                                    chars.next();
                                }
                            }
                            c => panic!("{}: an escape tr! texts do not use: {c:?}", f.display()),
                        },
                        c => text.push(c),
                    }
                }
                out.insert(text);
            }
        }
        assert!(out.len() > 20, "found only {} texts", out.len());
        out
    }

    /// Every catalog translates every text, takes the same arguments, and
    /// holds nothing else.
    #[test]
    fn catalogs_are_complete() {
        let english = english();
        for (lang, json) in CATALOGS {
            let table: HashMap<String, String> = serde_json::from_str(json).unwrap();
            for e in &english {
                let t = lookup(lang, e).unwrap_or_else(|| panic!("{lang}: no translation of {e:?}"));
                assert_eq!(places(t), places(e), "{lang}: the arguments of {e:?}");
                assert_eq!(t.ends_with('\n'), e.ends_with('\n'), "{lang}: the end of {e:?}");
            }
            for k in table.keys() {
                assert!(english.contains(k), "{lang}: {k:?} is no text of the sources");
            }
        }
    }
}
