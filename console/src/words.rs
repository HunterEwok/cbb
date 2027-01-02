// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Words in cells: how wide they are, where their lines break and where they are cut.

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// How many cells the text takes.
pub fn wide(text: &str) -> usize {
    text.width()
}

/// A name or an error can hold what steers a terminal, or turns its text
/// round: none of that is drawn.
pub fn clean(text: &str) -> String {
    let steers = |c: &char| (c.is_control() && *c != '\n') || matches!(c, '\u{202a}'..='\u{202e}');
    let spaces = text.replace('\t', " ");
    spaces.chars().filter(|c| !steers(c)).collect()
}

/// The lines of a text in this width. A word longer than a line goes on in the next one.
pub fn lines(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut all = Vec::new();
    for paragraph in clean(text).split('\n') {
        let (mut line, mut at) = (String::new(), 0);
        for word in paragraph.split_word_bounds() {
            let cells = wide(word);
            if at + cells <= width {
                line.push_str(word);
                at += cells;
                continue;
            }
            if word.trim().is_empty() {
                // The space at which the line breaks.
                all.push(std::mem::take(&mut line).trim_end().to_owned());
                at = 0;
                continue;
            }
            if let Some(back) = carried(&line, word, width) {
                // What holds together, as a word and its full stop, goes to the next line whole.
                let rest = line.split_off(back);
                all.push(std::mem::replace(&mut line, rest).trim_end().to_owned());
                at = wide(&line);
            } else if at > 0 {
                all.push(std::mem::take(&mut line).trim_end().to_owned());
                at = 0;
            }
            for piece in word.graphemes(true) {
                let cells = wide(piece);
                if at + cells > width && at > 0 {
                    all.push(std::mem::take(&mut line));
                    at = 0;
                }
                line.push_str(piece);
                at += cells;
            }
        }
        all.push(line.trim_end().to_owned());
    }
    all
}

/// Where the last stretch without a space begins in the line, when the word
/// belongs to it and both fit one line.
fn carried(line: &str, word: &str, width: usize) -> Option<usize> {
    let from = line.rfind(' ')? + 1;
    let tail = &line[from..];
    // Scripts without spaces break anywhere.
    let holds = !tail.is_empty() && tail.chars().all(|c| wide(c.encode_utf8(&mut [0; 4])) < 2);
    (holds && wide(tail) + wide(word) <= width).then_some(from)
}

/// The text in one line of this width, cut with dots.
pub fn cut(text: &str, width: usize, dots: &str) -> String {
    let text = clean(text).replace('\n', " ");
    if wide(&text) <= width {
        return text;
    }
    let (mut out, mut at, most) = (String::new(), 0, width.saturating_sub(wide(dots)));
    for piece in text.graphemes(true) {
        let cells = wide(piece);
        if at + cells > most {
            break;
        }
        out.push_str(piece);
        at += cells;
    }
    if width >= wide(dots) { out + dots } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_break_at_words() {
        assert_eq!(lines("one two three", 7), ["one two", "three"]);
        assert_eq!(lines("one two. Three", 7), ["one", "two.", "Three"]);
        assert_eq!(lines("first\n\nlast", 20), ["first", "", "last"]);
        assert_eq!(lines("abcdefghij", 4), ["abcd", "efgh", "ij"]);
        assert_eq!(lines("go abcdefghij", 4), ["go", "abcd", "efgh", "ij"]);
        assert_eq!(lines("", 4), [""]);
        assert_eq!(lines("ab", 0), ["a", "b"]);
    }

    #[test]
    fn wide_characters_take_two_cells() {
        let chinese = "\u{628a}\u{7fa4}\u{7ec4}";
        assert_eq!((wide(chinese), lines(chinese, 4).len()), (6, 2));
        assert_eq!(cut(chinese, 5, "..."), "\u{628a}...");
    }

    #[test]
    fn what_steers_a_terminal_is_dropped() {
        assert_eq!(clean("a\u{1b}[2Jb\tc\u{202e}d\r"), "a[2Jb cd");
        assert_eq!(lines("x\u{7}y", 9), ["xy"]);
    }

    #[test]
    fn a_long_line_is_cut() {
        assert_eq!(cut("kitchen", 7, "…"), "kitchen");
        assert_eq!(cut("kitchen", 5, "…"), "kitc…");
        assert_eq!(cut("kitchen", 2, "..."), "");
        assert_eq!(cut("a\nb", 5, "…"), "a b");
    }
}
