// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app's words in the person's language. The English text is the key, as
//! in the Mac app; `go run ./tools/strings` writes the other languages into
//! `texts/` from `apps/l10n`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Display;
use std::rc::Rc;

/// The languages of the app, each by its own name.
pub const LANGUAGES: [(&str, &str); 8] = [
    ("en", "English"),
    ("zh", "\u{4e2d}\u{6587}"),
    ("es", "Espa\u{f1}ol"),
    ("ru", "\u{420}\u{443}\u{441}\u{441}\u{43a}\u{438}\u{439}"),
    ("ar", "\u{627}\u{644}\u{639}\u{631}\u{628}\u{64a}\u{629}"),
    ("sw", "Kiswahili"),
    ("he", "\u{5e2}\u{5d1}\u{5e8}\u{5d9}\u{5ea}"),
    ("hi", "\u{939}\u{93f}\u{928}\u{94d}\u{926}\u{940}"),
];

const TEXTS: [(&str, &str); 7] = [
    ("zh", include_str!("../texts/zh.json")),
    ("es", include_str!("../texts/es.json")),
    ("ru", include_str!("../texts/ru.json")),
    ("ar", include_str!("../texts/ar.json")),
    ("sw", include_str!("../texts/sw.json")),
    ("he", include_str!("../texts/he.json")),
    ("hi", include_str!("../texts/hi.json")),
];

type Texts = Rc<HashMap<String, String>>;

thread_local! {
    static NOW: RefCell<(&'static str, Texts)> = RefCell::new(("en", Texts::default()));
}

/// The code of the language that the app speaks now.
pub fn language() -> &'static str {
    NOW.with_borrow(|now| now.0)
}

pub fn right_to_left() -> bool {
    matches!(language(), "ar" | "he")
}

/// The first of the wishes that the app speaks, English without one. The
/// wishes are codes and locales: the person's choice, `CBB_LANG`, the
/// system's. `LANGUAGE` is a list, and C and POSIX mean English.
pub fn choose<'a>(wishes: impl IntoIterator<Item = Option<&'a str>>) -> &'static str {
    for wish in wishes.into_iter().flatten().flat_map(|w| w.split(':')) {
        let code = wish.split(['-', '_', '.', '@']).next().unwrap_or("").to_ascii_lowercase();
        let code = match code.as_str() {
            // The code of Hebrew before 1989, which some systems still give.
            "iw" => "he",
            "c" | "posix" => "en",
            other => other,
        };
        if let Some((code, _)) = LANGUAGES.iter().find(|l| l.0 == code) {
            return code;
        }
    }
    "en"
}

/// The language that the person chose, or that of the surroundings.
pub fn of_surroundings(chosen: &str) -> &'static str {
    let env = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
    let locale = env("LC_ALL").or_else(|| env("LC_MESSAGES")).or_else(|| env("LANG"));
    // gettext reads LANGUAGE only where the locale is not C.
    let list = env("LANGUAGE")
        .filter(|_| locale.as_deref().is_some_and(|l| !matches!(l.split('.').next(), Some("C" | "POSIX"))));
    choose([Some(chosen), env("CBB_LANG").as_deref(), list.as_deref(), locale.as_deref()])
}

/// Speaks the language from now on, on this thread.
pub fn speak(language: &str) {
    let code = LANGUAGES.iter().find(|l| l.0 == language).map_or("en", |l| l.0);
    NOW.set((code, Rc::new(texts(code))));
}

/// The texts of a language, by the English.
pub fn texts(language: &str) -> HashMap<String, String> {
    TEXTS.iter().find(|t| t.0 == language).map_or_else(HashMap::new, |t| serde_json::from_str(t.1).unwrap_or_default())
}

/// The text in the language of the app.
pub fn text(english: &str) -> String {
    NOW.with_borrow(|now| now.1.get(english).cloned()).unwrap_or_else(|| english.to_owned())
}

/// Puts the values into the places of a text: `%@`, `%lld` and `%s` in
/// their order, `%2$@` by its number, `%%` for a percent sign.
pub fn fill(text: &str, with: &[&dyn Display]) -> String {
    let (mut out, mut rest, mut next) = (String::with_capacity(text.len() + 16), text, 0);
    while let Some(at) = rest.find('%') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        match place(&rest[1..]) {
            Some((len, Place::Percent)) => {
                out.push('%');
                rest = &rest[1 + len..];
            }
            Some((len, Place::Value(number))) => {
                let index = number.map_or_else(|| (next, next += 1).0, |n| n - 1);
                match with.get(index) {
                    Some(value) => out.push_str(&value.to_string()),
                    None => out.push_str(&rest[..1 + len]),
                }
                rest = &rest[1 + len..];
            }
            None => {
                out.push('%');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

enum Place {
    Percent,
    Value(Option<usize>),
}

/// The place that begins after a percent sign, and its length.
fn place(rest: &str) -> Option<(usize, Place)> {
    if rest.starts_with('%') {
        return Some((1, Place::Percent));
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let (number, mut len) = match digits {
        0 => (None, 0),
        n if rest[n..].starts_with('$') => (Some(rest[..n].parse().ok().filter(|n| *n > 0)?), n + 1),
        _ => return None,
    };
    len += rest[len..].bytes().take(2).take_while(|b| *b == b'l').count();
    let kind = rest.as_bytes().get(len)?;
    (kind.is_ascii_lowercase() || *kind == b'@').then_some((len + 1, Place::Value(number)))
}

/// The text in the language of the app, with what goes into its places.
#[macro_export]
macro_rules! t {
    ($s:literal) => {
        $crate::words::text($s)
    };
    ($s:literal, $($a:expr),+ $(,)?) => {
        $crate::words::fill(&$crate::words::text($s), &[$(&$a as &dyn ::std::fmt::Display),+])
    };
}

/// The names in one line.
pub fn list<S: AsRef<str>>(names: impl IntoIterator<Item = S>) -> String {
    let between = match language() {
        "ar" => "\u{60c} ",
        "zh" => "\u{3001}",
        _ => ", ",
    };
    names.into_iter().map(|n| n.as_ref().to_owned()).collect::<Vec<_>>().join(between)
}

/// A size of files.
pub fn size(bytes: u64) -> String {
    let (mut n, mut unit) = (bytes as f64, 0);
    while n >= 1000.0 && unit < 3 {
        n /= 1000.0;
        unit += 1;
    }
    let number = if unit > 1 && n < 100.0 { format!("{n:.1}") } else { format!("{n:.0}") };
    let number = number.strip_suffix(".0").unwrap_or(&number).to_owned();
    let number = if matches!(language(), "ru" | "es") { number.replace('.', ",") } else { number };
    format!("{number}\u{a0}{}", ["B", "KB", "MB", "GB"][unit])
}

#[cfg(test)]
mod tests;
