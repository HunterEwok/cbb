// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The codes of the format's errors (docs/mailbox.md, "Errors"), which the
//! server answers and a client goes by.

/// The kinds of the app API (docs/api.md, "Messages").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Refused = 1,
    Failed = 2,
    Unavailable = 3,
    Bug = 4,
}

impl Kind {
    /// The kind of a number in an answer.
    pub fn of(n: u64) -> Option<Kind> {
        [Kind::Refused, Kind::Failed, Kind::Unavailable, Kind::Bug].into_iter().find(|k| *k as u64 == n)
    }
}

macro_rules! codes {
    ($($name:ident $code:literal $status:literal $kind:ident $message:literal;)*) => {
        /// Why a request was not done.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
        pub enum Code { $($name),* }

        impl Code {
            pub const ALL: &'static [Code] = &[$(Code::$name),*];

            /// The code as an answer carries it.
            pub fn text(self) -> &'static str {
                match self { $(Code::$name => $code),* }
            }

            /// The code of a text; None for one of a later server.
            pub fn of(text: &str) -> Option<Code> {
                Code::ALL.iter().find(|c| c.text() == text).copied()
            }

            /// The status of HTTP that fits it.
            pub fn status(self) -> u16 {
                match self { $(Code::$name => $status),* }
            }

            pub fn kind(self) -> Kind {
                match self { $(Code::$name => Kind::$kind),* }
            }

            /// What an answer says about it.
            pub fn message(self) -> &'static str {
                match self { $(Code::$name => $message),* }
            }
        }
    };
}

codes! {
    Malformed "request/malformed" 400 Refused "The request does not have the form of the format.";
    NoLength "request/no_length" 411 Refused "The body has no Content-Length.";
    TooLarge "request/too_large" 413 Refused "The body is too large.";
    Slow "request/slow" 408 Failed "The request did not come in time.";
    Unknown "request/unknown" 404 Unavailable "The server has no such path, method or version.";
    Refused "access/refused" 403 Refused "The token is not right, or the mailbox is not open.";
    Pass "access/pass" 403 Refused "Opening a mailbox without a pass is off here.";
    Entry "access/entry" 403 Refused "A new mailbox or place needs the present entry of this hub.";
    Tier "tier/refused" 403 Refused "The mailbox's tier does not allow this.";
    Closed "mailbox/closed" 404 Refused "The mailbox is not open.";
    Away "mailbox/away" 409 Failed "The owner is not connected.";
    Busy "mailbox/busy" 429 Failed "Too much waits for the owner.";
    BoxFull "mailbox/full" 507 Failed "The mailbox has no room for the item.";
    NoItem "item/none" 404 Refused "There is no such item.";
    Older "item/older" 409 Refused "A newer item is there already.";
    Changed "item/changed" 412 Refused "The item is another one by now.";
    Over "item/over" 409 Refused "The item's life ended during the upload.";
    NoGroup "group/none" 404 Refused "There is nothing at this place.";
    GroupChanged "group/changed" 412 Refused "The copy or the note is another one by now.";
    GroupUsed "group/used" 409 Refused "The place is closed.";
    ShareFull "share/full" 429 Failed "This source has taken its share.";
    ServerFull "server/full" 503 Failed "The server has no room.";
    Stopping "server/stopping" 503 Failed "The server is about to stop.";
    Broken "server/broken" 500 Bug "The server failed at something it did not expect.";
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;

    /// The codes are those of the page's table, with its statuses and kinds.
    #[test]
    fn the_codes_are_the_pages() {
        let page = include_str!("../../../docs/mailbox.md");
        let mut rows = 0;
        for line in page.lines() {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let [_, code, status, kind, ..] = cells[..] else { continue };
            let (Some(code), Ok(status)) = (code.strip_prefix('`').and_then(|c| c.strip_suffix('`')), status.parse())
            else {
                continue;
            };
            rows += 1;
            let c = Code::ALL.iter().find(|c| c.text() == code).unwrap_or_else(|| panic!("{code} is not in the code"));
            let k = ["refused", "failed", "unavailable", "bug"][c.kind() as usize - 1];
            assert_eq!((c.status(), k), (status, kind), "{code}");
            assert_eq!((Code::of(code), Kind::of(c.kind() as u64)), (Some(*c), Some(c.kind())));
        }
        assert_eq!((rows, Code::of("a/b"), Kind::of(5)), (Code::ALL.len(), None, None));
    }
}
