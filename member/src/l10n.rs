// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The command line in the user's language, chosen as every console program and installer of the
//! project chooses it (packaging/l10n.sh, packaging/windows/l10n.ps1): `CBB_LANG` when it is set;
//! else the locale (`LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG`, as gettext reads them; C and POSIX
//! are English); else, when the locale is empty, the system's language (a Mac's first language in
//! its settings, as the user who ran sudo has them; Windows' display language; the system locale of
//! /etc/locale.conf or /etc/default/locale elsewhere); else English, as for a language the project
//! has no translation for. The translations are `member/l10n/<language>.json`, each an object from
//! the English text to the translated one; a text is written with `tr!`, whose `{}` take the
//! arguments in order and `{0}`, `{1}` by their place, so that a translation may put them in
//! another order.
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

/// The language of the texts: a catalog's code, or "en".
#[cfg(any(feature = "web", feature = "ui"))]
pub fn language() -> &'static str {
    lang()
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
        choose(var("CBB_LANG"), &[var("LANGUAGE"), var("LC_ALL"), var("LC_MESSAGES"), var("LANG")], system_language)
    })
}

/// The language from CBB_LANG, the locale's variables (LANGUAGE, LC_ALL,
/// LC_MESSAGES, LANG) and, only when the locale is empty, the system's.
fn choose(
    cbb_lang: Option<String>,
    env: &[Option<String>; 4],
    system: impl FnOnce() -> Option<String>,
) -> &'static str {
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
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, std::ptr::null_mut(), &mut len) } == 0
        || len == 0
    {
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
    tables().get(lang)?.get(english).map(String::as_str).filter(|t| !t.is_empty())
}

/// The catalogs, read once: language, then English text to translation.
fn tables() -> &'static HashMap<&'static str, HashMap<String, String>> {
    static TABLES: OnceLock<HashMap<&'static str, HashMap<String, String>>> = OnceLock::new();
    TABLES.get_or_init(|| {
        CATALOGS
            .iter()
            .map(|(c, json)| (*c, serde_json::from_str::<HashMap<String, String>>(json).unwrap_or_default()))
            .collect()
    })
}

/// The text in the user's language.
pub fn text(english: &'static str) -> &'static str {
    match lang() {
        "en" => english,
        l => lookup(l, english).unwrap_or(english),
    }
}

/// A message the core or the service said in English (cbb_core::en!), in
/// the user's language: the translation of the template it was made from,
/// found by its words, with its values in place; a value that is itself a
/// sentence is translated the same way. A message no template makes stays
/// as it is.
pub fn translate(msg: &str) -> String {
    match lang() {
        "en" => msg.to_string(),
        l => translate_into(l, msg, 2),
    }
}

/// translate for the language l, looking depth levels into the values.
fn translate_into(l: &str, msg: &str, depth: u8) -> String {
    if let Some(t) = lookup(l, msg) {
        return t.to_string();
    }
    let Some(table) = tables().get(l) else { return msg.to_string() };
    // The template with the most words of its own wins, as "{}: {}" would
    // take any message with a colon.
    let best = table
        .iter()
        .filter(|(k, t)| k.contains('{') && !t.is_empty())
        .filter_map(|(k, t)| matches(k, msg).map(|args| (k.len() - 2 * args.len(), t, args)))
        .max_by_key(|(own, _, _)| *own);
    let Some((_, t, args)) = best else { return msg.to_string() };
    let args: Vec<String> = args
        .into_iter()
        .map(|a| match lookup(l, &a) {
            // A word the catalogs hold, such as "relay", is translated;
            // a sentence is matched like the message.
            Some(t) => t.to_string(),
            None if depth > 0 && a.contains(' ') => translate_into(l, &a, depth - 1),
            None => a,
        })
        .collect();
    let refs: Vec<&dyn Display> = args.iter().map(|a| a as &dyn Display).collect();
    fill(t, &refs)
}

/// The English template (cbb_core::en!) msg was made from, the one with
/// the most words of its own, if any: a text of the sources, never msg's
/// own words (bugs::anonymous takes a bug report's details through it).
pub fn template_of(msg: &str) -> Option<&'static str> {
    // Every catalog holds every text of the sources (catalogs_are_complete).
    let (_, table) = tables().iter().next()?;
    template_among(table.keys().map(String::as_str), msg)
}

/// The one of templates msg was made from, the one with the most words of
/// its own, if any.
pub fn template_among<'a>(templates: impl Iterator<Item = &'a str>, msg: &str) -> Option<&'a str> {
    templates
        .filter_map(|k| {
            if k == msg {
                return Some((k.len(), k));
            }
            let args = if k.contains('{') { matches(k, msg)? } else { return None };
            Some((k.len().saturating_sub(2 * args.len()), k))
        })
        .max_by_key(|(own, _)| *own)
        .map(|(_, k)| k)
}

/// The values a template's `{}` and `{N}` take in msg, by their place, if
/// msg is made from it: each value runs to the first place where the
/// template's next words follow, and the last one to its end.
fn matches(template: &str, msg: &str) -> Option<Vec<String>> {
    // The template as words between places, with the place each one takes.
    let mut words = vec![String::new()];
    let mut places = Vec::new();
    let mut next = 0;
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                words.last_mut()?.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                words.last_mut()?.push('}');
            }
            '{' => {
                let mut index = String::new();
                for d in chars.by_ref() {
                    if d == '}' {
                        break;
                    }
                    index.push(d);
                }
                places.push(if index.is_empty() {
                    next += 1;
                    next - 1
                } else {
                    index.parse().ok()?
                });
                words.push(String::new());
            }
            c => words.last_mut()?.push(c),
        }
    }
    let mut rest = msg.strip_prefix(words[0].as_str())?;
    let mut values = vec![String::new(); places.iter().max().map_or(0, |m| m + 1)];
    for (i, place) in places.iter().enumerate() {
        let after = words[i + 1].as_str();
        let value = if i + 1 == places.len() {
            let v = rest.strip_suffix(after)?;
            rest = "";
            v
        } else {
            // Two places side by side cannot be told apart.
            if after.is_empty() {
                return None;
            }
            let at = rest.find(after)?;
            let v = &rest[..at];
            rest = &rest[at + after.len()..];
            v
        };
        if value.is_empty() {
            return None;
        }
        *values.get_mut(*place)? = value.to_string();
    }
    if places.is_empty() && !rest.is_empty() {
        return None;
    }
    Some(values)
}

/// An error as cbb shows it: its message in the user's language and, in
/// debug mode, the details under it, which stay as the causes said them.
pub fn error_text(e: &crate::error::Error) -> String {
    let msg = translate(e.message());
    let details = e.details();
    if crate::error::show_details() && !details.is_empty() {
        // The details stay in English, as the causes and the log say them.
        format!("{msg}\n  details: {}", details.replace('\n', "\n           "))
    } else {
        msg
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
    use super::{
        CATALOGS, choose, fill, first_apple_language, lookup, matches, pick, places, system_locale, tables,
        translate_into,
    };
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

    /// A message made from a template finds it: its values come back by
    /// their places, a value that is a sentence is translated too, and a
    /// message no template makes stays English.
    #[test]
    fn translates_by_templates() {
        assert_eq!(matches("cannot read {}: {}", "cannot read /a: b: c"), Some(vec!["/a".into(), "b: c".into()]));
        assert_eq!(matches("{1} before {0}", "b before a"), Some(vec!["a".into(), "b".into()]));
        assert_eq!(matches("cannot read {}", "cannot write /a"), None);
        // {{ and }} are the braces themselves, as in format!.
        assert_eq!(matches("{{{}}} is set", "{x} is set"), Some(vec!["x".into()]));
        // Two places side by side cannot be told apart, and a place takes
        // at least one character.
        assert_eq!(matches("{}{}", "ab"), None);
        assert_eq!(matches("cannot read {}: {}", "cannot read : b"), None);
        // With no places the message is the template, all of it.
        assert_eq!(matches("no key", "no key"), Some(Vec::new()));
        assert_eq!(matches("no key", "no key here"), None);
        assert_eq!(matches("{x} here", "a here"), None, "a place is {{}} or {{N}}");
        let ru = &tables()["ru"];
        let (k, t) = ru
            .iter()
            .filter(|(k, _)| k.matches("{}").count() == 1 && !k.starts_with('{') && !k.ends_with('}'))
            .min_by_key(|(k, _)| k.len())
            .unwrap();
        let msg = fill(k, &[&"X1"]);
        assert_eq!(translate_into("ru", &msg, 2), fill(t, &[&"X1"]));
        let (inner, inner_t) = ru.iter().filter(|(k, _)| !k.contains('{')).min_by_key(|(k, _)| k.len()).unwrap();
        assert_eq!(translate_into("ru", &fill(k, &[inner]), 2), fill(t, &[inner_t]));
        assert_eq!(translate_into("ru", "no template makes this", 2), "no template makes this");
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

    /// The English texts the sources give tr! (what cbb says) and en! (what
    /// the core and the service say, which cbb translates when it shows
    /// it), as Rust reads their string literals: every file of member/src,
    /// core/src and engine/src but this one and the tests.
    fn english() -> BTreeSet<String> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = Vec::new();
        let mut dirs = vec![root.join("src"), root.join("../core/src"), root.join("../engine/src")];
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    if !p.ends_with("tests") {
                        dirs.push(p);
                    }
                } else if p.extension().is_some_and(|e| e == "rs")
                    && !p.ends_with("l10n.rs")
                    && !p.ends_with("tests.rs")
                {
                    files.push(p);
                }
            }
        }
        let mut out = BTreeSet::new();
        for f in files {
            let src = std::fs::read_to_string(&f).unwrap();
            // A file's tests say nothing to a person.
            let src = src.split("#[cfg(test)]\nmod tests").next().unwrap_or_default();
            for mac in ["tr!(", "en!("] {
                texts(&f, src, mac, &mut out);
            }
        }
        assert!(out.len() > 20, "found only {} texts", out.len());
        out
    }

    /// The texts that the macro mac takes in src, the file f.
    fn texts(f: &std::path::Path, src: &str, mac: &str, out: &mut BTreeSet<String>) {
        let mut rest = src;
        while let Some(i) = rest.find(mac) {
            let word = i > 0 && rest[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_');
            rest = &rest[i + mac.len()..];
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
                        Some('\'') => text.push('\''),
                        // A line continuation skips the newline and
                        // the next line's leading spaces.
                        Some('\n') => {
                            let skip = chars.clone().take_while(|(_, c)| c.is_whitespace()).count();
                            for _ in 0..skip {
                                chars.next();
                            }
                        }
                        c => panic!("{}: an escape texts do not use: {c:?}", f.display()),
                    },
                    c => text.push(c),
                }
            }
            assert!(plain_places(&text), "{}: {text:?} takes a value other than {{}} or {{0}}", f.display());
            out.insert(text);
        }
    }

    /// Whether every place for a value in text is {} or {N}: translate
    /// matches only those.
    fn plain_places(text: &str) -> bool {
        let t = text.replace("{{", "").replace("}}", "");
        t.split('{').skip(1).all(|p| p.split_once('}').is_some_and(|(i, _)| i.chars().all(|c| c.is_ascii_digit())))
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
