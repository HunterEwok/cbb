# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""Mistakes to put into the code one at a time: the tests must catch each.
Every one is a name, the tests that look at it, and the changes: a file, the
text that is there once, and what takes its place."""

CORE = ["-p", "cbb-core", "--all-features", "--lib", "bus"]
AWAY = ["-p", "cbb-core", "--all-features", "--test", "away"]
CONTENT = ["-p", "cbb-core", "--all-features", "--test", "content"]
COMMANDS = ["-p", "cbb-core", "--all-features", "--test", "commands"]
TROUBLES = ["-p", "cbb-core", "--all-features", "--test", "troubles"]
SERVER = ["-p", "cbb-mailbox", "--lib"]
ENGINE = ["-p", "cbb-engine", "--all-features", "--test", "mailbox"]

NODE = "core/src/bus/node.rs"
UNIT = "core/src/bus/unit.rs"
CLIP = "core/src/bus/clip.rs"
CONTENTS = "core/src/bus/content.rs"
MEMBER = "core/src/bus/member.rs"
FILES = "core/src/bus/member/files.rs"
SEND = "core/src/bus/member/send.rs"
STATE = "core/src/bus/member/state.rs"
ASK = "core/src/mailbox/ask.rs"
CLIENT = "engine/src/mailbox.rs"
BOXES = "mailbox/src/boxes.rs"
SETTINGS = "mailbox/src/settings.rs"

PLANTED = [
    ("answers push out what the bus says once", [TROUBLES], [
        (NODE, "let taken = own.and_then(|_| self.transmit_fed());", "let taken = own.and_then(|_| self.transmit());"),
    ]),
    ("the number of units tells the length", [CORE], [
        (UNIT, "let n = if kept { filled(n, to.packets) } else {",
         "let _ = filled(n, to.packets);\n    let n = if kept { Some(n) } else {"),
    ]),
    ("the shares of two things of a device mix", [CORE], [
        (UNIT, "position(|h| h.from == from && h.thing == thing)", "position(|h| h.from == from)"),
    ]),
    ("whoever sends many halves pushes out the others", [CORE], [
        (UNIT, "position(|h| of(h.from) == most)", "position(|h| of(h.from) <= most)"),
    ]),
    ("a new copy is older than the one it replaces", [CORE], [
        (CLIP, "let time = group.max(self.last.time.saturating_add(1));", "let time = group;"),
    ]),
    ("a hidden text that is copied back is not hidden", [CORE], [
        (CLIP, "(c.hidden || self.was_hidden(&c.text))", "c.hidden"),
    ]),
    ("a copy from far ahead is taken", [CORE], [
        (CLIP, "g.saturating_add(AHEAD_MS)", "g.saturating_add(AHEAD_MS * 1000)"),
    ]),
    ("a late command is carried out", [COMMANDS, AWAY], [
        (MEMBER, "if age > COMMAND_MS {", "if age > COMMAND_MS * 1000 {"),
    ]),
    ("settings are taken from any device", [CORE, AWAY, TROUBLES, ["-p", "cbb-core", "--all-features", "--test", "bus"]], [
        (STATE, "s.kept.filter(|_| self.is_host(from) && s.settings", "s.kept.filter(|_| s.settings"),
        (STATE, "if s.number <= self.settings.number || !self.is_host(from) {", "if s.number <= self.settings.number {"),
    ]),
    ("files go over a server with a limit", [CONTENT], [
        (SEND, "self.most(to, false).is_none()", "self.most(to, false).is_none_or(|_| true)"),
    ]),
    ("a device has a built-in number of packets", [AWAY, CONTENT], [
        (SEND, "self.node.card(to).map(|c| c.packets)?", "self.node.card(to).map(|_| 64)?"),
    ]),
    ("lost packets are not named", [CONTENT], [
        (CONTENTS, "if *packet > next {", "if *packet > next && count == 0 {"),
        (CONTENTS, "if rest && next <= count {", "if rest && next <= count && count == 0 {"),
    ]),
    ("a file with another hash is taken", [CONTENT], [
        (CONTENTS, "if self.hash.finalize_reset()[..] != i.sha256 {",
         "if self.hash.finalize_reset()[..] != i.sha256 && i.size == 0 {"),
    ]),
    ("the last packet goes before the others are there", [CONTENT], [
        (CONTENTS, "if last { self.up_to.saturating_add(1) == next }", "if last { true }"),
    ]),
    ("a file is given to another device than it was offered to", [CONTENT], [
        (FILES, "find(|f| f.to == from && f.files.contains(o))", "find(|f| f.files.contains(o))"),
    ]),
    ("a putter has a built-in number of packets", [ENGINE], [
        (ASK, "packets: tier.packets }", "packets: crate::mailbox::tiers::Tier::NO_PASS.packets }"),
    ]),
    ("a device sends all and lets the server refuse", [ENGINE], [
        (CLIENT, "if n > most {", "if n > most && n == 0 {"),
    ]),
    ("a hub takes settings that do not read for empty ones", [SERVER], [
        (SETTINGS, '            Err(e) => Err(Error::with(cbb_core::en!("cannot read the settings {}", file.display()), e)),',
         "            Err(_) => Ok(Settings::hub()),"),
    ]),
    ("a mailbox takes more than its room", [SERVER], [
        (BOXES, "if b.used + bytes > b.tier.room {", "if b.used > b.tier.room {"),
    ]),
    ("the unit that was taken stays", [SERVER], [
        (BOXES, "partition_point(|u| u.number <= upto)", "partition_point(|u| u.number < upto)"),
    ]),
    ("a unit outlives its life", [SERVER], [
        (BOXES, "arrived.saturating_add(life.saturating_mul(1000))", "arrived.saturating_add(life.saturating_mul(1100))"),
    ]),
    ("a put cut short keeps its room", [SERVER], [
        (BOXES, "b.used -= self.left * UNIT as u64;", "b.used -= 0;"),
    ]),
    ("the connection before stays", [SERVER], [
        (BOXES, "                old.end(SUPERSEDED);", "                let _ = (&old, SUPERSEDED);"),
    ]),
    ("a connection hears nothing of what lies there", [SERVER], [
        (BOXES, "q.begin(b.units.back().map(|u| u.number));", "q.begin(None);"),
    ]),
    ("a put goes on into a mailbox opened anew", [SERVER], [
        (BOXES, "filter(|b| b.generation == self.generation && b.until > now)", "filter(|b| b.until > now)"),
    ]),
]
