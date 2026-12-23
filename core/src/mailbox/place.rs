// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The place that holds the sealed copy of a group (docs/mailbox.md, "The
//! copy of the group"): who may change it, and what stands in for the entry
//! to a hub.
//!
//! PLACE and its two tokens follow from the recovery key. That is not this
//! module's matter: it takes them as they are.

use alloc::format;
use alloc::string::String;

use zeroize::Zeroizing;

use super::ask::{Ask, quoted};
use super::names::{Id, Place, Token, hash, unhex};
use crate::bytes::hex;

/// What an opening or a new place shows to a hub.
#[derive(Clone)]
pub enum Entry {
    /// The entry of the hub's group.
    Group(Token),
    /// A place that the server keeps, and one of its tokens.
    Place(Place, Token),
}

impl Entry {
    /// Reads the header's value; one of another form is no entry.
    pub fn of(s: &str) -> Option<Entry> {
        let token = |t| unhex(t).map(Zeroizing::new);
        match s.split_once('.') {
            None => token(s).map(Entry::Group),
            Some((p, t)) => Some(Entry::Place(Place(unhex(p)?), token(t)?)),
        }
    }

    /// The header's value.
    pub fn text(&self) -> Zeroizing<String> {
        let (place, token) = match self {
            Entry::Group(t) => (None, t),
            Entry::Place(p, t) => (Some(p), t),
        };
        let token = Zeroizing::new(hex(&**token));
        match place {
            None => token,
            Some(p) => Zeroizing::new(format!("{}.{}", hex(&p.0), *token)),
        }
    }
}

/// The notes beside the copy.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Note {
    /// The group begins to move to a new host.
    Began,
    /// The recovery key was used.
    Used,
}

impl Note {
    pub const ALL: [Note; 2] = [Note::Began, Note::Used];

    /// Its name in a path.
    pub fn text(self) -> &'static str {
        match self {
            Note::Began => "began",
            Note::Used => "used",
        }
    }
}

fn ask(method: &'static str, place: &Place, rest: &str) -> Ask {
    Ask::new(method, format!("group/{}{rest}", hex(&place.0)))
}

/// A put with what makes the place, if it is not there yet.
fn put(place: &Place, rest: &str, token: &Token, other: &[u8; 32], entry: Option<&Entry>) -> Ask {
    let ask = ask("PUT", place, rest).token(token).with("CBB-Other", Zeroizing::new(hex(other)));
    match entry {
        Some(e) => ask.with("CBB-Entry", e.text()),
        None => ask,
    }
}

/// The copy and its notes; whoever knows the place may read them.
pub fn get(place: &Place) -> Ask {
    ask("GET", place, "")
}

/// The host, which keeps the copy.
#[derive(Clone)]
pub struct Keeper {
    pub place: Place,
    pub put: Token,
    /// The SHA-256 of the move token, which the host does not have.
    pub mover: [u8; 32],
}

impl Keeper {
    /// Puts the copy in place of the one with this ID, or of any. If another
    /// is there, the put does nothing. With an ID it is not asked twice: the
    /// second answer would tell of the first as of a stranger's.
    pub fn copy(&self, entry: Option<&Entry>, instead: Option<&Id>) -> Ask {
        let ask = put(&self.place, "", &self.put, &self.mover, entry);
        match instead {
            Some(id) => Ask { repeats: false, ..ask.with("If-Match", quoted(id)) },
            None => ask,
        }
    }

    /// What opens this host's mailbox on a hub that it has not met.
    pub fn entry(&self) -> Entry {
        Entry::Place(self.place, self.put.clone())
    }
}

/// Whoever holds the recovery key.
#[derive(Clone)]
pub struct Mover {
    pub place: Place,
    pub token: Token,
    pub put: Token,
}

impl Mover {
    /// Puts a note in place of the one with this ID, or where there is none.
    /// Otherwise it does nothing. It is not asked twice, like a copy.
    pub fn note(&self, note: Note, entry: Option<&Entry>, instead: Option<&Id>) -> Ask {
        let ask = put(&self.place, &format!("/{}", note.text()), &self.token, &hash(&self.put), entry);
        let ask = match instead {
            Some(id) => ask.with("If-Match", quoted(id)),
            None => ask.with("If-None-Match", Zeroizing::new("*".into())),
        };
        Ask { repeats: false, ..ask }
    }

    /// Takes the note `began` away, if it is still the one with this ID.
    pub fn not_begun(&self, id: &Id) -> Ask {
        ask("DELETE", &self.place, "/began").token(&self.token).with("If-Match", quoted(id))
    }

    /// What makes the next place, and closes this one.
    pub fn entry(&self) -> Entry {
        Entry::Place(self.place, self.token.clone())
    }

    /// What the host of this place has.
    pub fn keeper(&self) -> Keeper {
        Keeper { place: self.place, put: self.put.clone(), mover: hash(&self.token) }
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use super::*;
    use crate::mailbox::address::Address;

    #[test]
    fn an_entry_reads_as_it_is_written() {
        let (group, place) = ("ab".repeat(32), format!("{}.{}", "0c".repeat(32), "0d".repeat(32)));
        for text in [&group, &place] {
            assert_eq!(*Entry::of(text).unwrap().text(), *text);
        }
        assert!(matches!(Entry::of(&place), Some(Entry::Place(Place([12, ..]), t)) if *t == [13; 32]));
        for bad in ["", "x.y", ".", &format!("{group}."), &format!(".{group}"), &format!("{place}.{group}")] {
            assert!(Entry::of(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn a_change_of_a_place_is_written_as_the_page_says() {
        let token = |b| Zeroizing::new([b; 32]);
        let mover = Mover { place: Place([1; 32]), token: token(2), put: token(3) };
        let (keeper, id, to) = (mover.keeper(), Id([4; 16]), Address::typed("[::1]:443").unwrap());
        let text = |a: &Ask| a.head(&to, 0).to_string();
        let (path, other) = ("01".repeat(32), hex(&hash(&[2; 32])));
        let copy = keeper.copy(Some(&Entry::Group(token(5))), None);
        assert_eq!(
            text(&copy),
            format!(
                "PUT /cbb/1/group/{path} HTTP/1.1\r\nHost: [::1]:443\r\nAuthorization: Bearer {}\r\n\
                 CBB-Other: {other}\r\nCBB-Entry: {}\r\n\r\n",
                "03".repeat(32),
                "05".repeat(32)
            )
        );
        let id_text = format!("If-Match: \"{}\"\r\n\r\n", "04".repeat(16));
        let again = keeper.copy(None, Some(&id));
        assert!(text(&again).ends_with(&id_text) && !text(&again).contains("Entry"));
        let began = mover.note(Note::Began, None, None);
        assert!(text(&began).starts_with(&format!("PUT /cbb/1/group/{path}/began HTTP/1.1\r\n")));
        assert!(text(&began).contains(&format!(
            "Bearer {}\r\nCBB-Other: {}\r\n",
            "02".repeat(32),
            hex(&hash(&[3; 32]))
        )));
        assert!(text(&began).ends_with("\r\nIf-None-Match: *\r\n\r\n"));
        let used = mover.note(Note::Used, None, Some(&id));
        assert!(text(&used).contains("/used HTTP/1.1\r\n") && text(&used).ends_with(&id_text));
        let gone = mover.not_begun(&id);
        assert!(text(&gone).starts_with("DELETE ") && text(&gone).ends_with(&id_text));
        assert!(!text(&get(&keeper.place)).contains("Authorization"));
        assert_eq!(
            [copy, again, began, used, gone, get(&keeper.place)].map(|a| a.repeats),
            [true, false, false, false, true, true]
        );
        assert_eq!(*mover.entry().text(), format!("{path}.{}", "02".repeat(32)));
        assert_eq!(*keeper.entry().text(), format!("{path}.{}", "03".repeat(32)));
    }
}
