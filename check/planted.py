# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""Bugs planted into the code one at a time: the tests named with each must
notice it."""

LOCAL = "core/src/bus/local.rs"
MEMBER = "core/src/bus/member.rs"
COPY = "core/src/bus/group_copy.rs"
KEEPING = "core/src/bus/keeping.rs"
CARRIED = "core/src/bus/carried.rs"
LOCKS = "core/src/bus/locks.rs"
CORE_MOVE = "core/src/bus/moving.rs"
MEMORY = "core/src/bus/transport.rs"
MOVE = "engine/src/cpb/moving.rs"
GIVES = "engine/src/cpb/lan/copies.rs"
SHOW = "engine/src/cpb/show.rs"
OPENS = "engine/src/cpb/locks.rs"
CARD = "member/src/piv/recovery.rs"

CORE = ["-p", "cbb-core", "--all-features", "--lib", "--test", "moving", "--test", "bus", "--test", "copies",
        "--test", "carried", "--test", "joining"]
ENGINE = ["-p", "cbb-engine", "--features", "cpb,faults", "--lib", "--test", "moving", "--test", "lan",
          "--test", "joining"]
YUBIKEY = ["-p", "cbb-member", "--lib", "recovery"]
SIMULATION = ["--release", "-p", "cbb-core", "--test", "simulation", "devices_that"]

# Name, tests, environment of the tests, file, (text, what takes its place)...
PLANTED = [
    ("copy 1: the time of the former secret starts anew", CORE, {}, LOCAL,
     ("if is_new { None } else { self.stays(t) }", "None::<Before>")),
    ("copy 2: the former secret goes early", CORE, {}, LOCAL, ("left: left.max(BEFORE_MS)", "left")),
    ("copy 3: the move is not noted", CORE, {}, LOCAL,
     ("m.extend(b.moved.then_some((10, Value::Uint(1))));", "")),
    ("copy 4: any device near counts as the host", CORE, {}, MEMBER,
     ("host.is_some_and(|o| o.near && o.proven);", "self.others.values().any(|o| o.near && o.proven);")),
    ("copy 5: settings that the owner did not sign", CORE, {}, MEMBER,
     ("if s.hash() != self.node.settings_hash() {", "if false {")),
    ("copy 6: the next settings without their hash", CORE, {}, MEMBER,
     ("self.next.as_ref().filter(|next| next.hash() == hash)", "self.next.as_ref().filter(|_| hash != [0; 32])")),
    ("copy 7: every key is a used one", CORE, {}, COPY,
     ("ct_eq(&used(&self.mark, exported), answer).then_some(Answered::Used)", "Some(Answered::Used)")),
    ("copy 8: any key asks for the copy", CORE, {}, COPY,
     ("filter(|k| sha256(k) == *name) else {", "filter(|_| true) else {")),
    ("copy 9: an answer that fits any connection", CORE, {}, COPY,
     ("[ANSWER, exported].concat()", "[ANSWER, &[0; 32]].concat()")),
    ("copy 10: used keys without a limit", CORE, {}, COPY,
     ("used.drain(..used.len().saturating_sub(MAX_USED));", "")),
    ("copy 11: a copy of another edition counts", CORE, {}, KEEPING,
     ("h.edition == Edition { epoch, state } && h.settings.hash() == signed && dated(h)",
      "h.edition.epoch == epoch && h.settings.hash() == signed && dated(h)")),
    ("copy 12: the copy stays when it may not", CORE, {}, KEEPING, ("return self.drop_copy(now);", "return;")),
    ("move 1: a used key moves the group", ENGINE, {}, MOVE,
     ("(!held.is_used(&opens.name())).then_some(held)", "Some(held)")),
    ("move 2: the oldest copy first", ENGINE, {}, MOVE,
     ("Reverse((offer.state(), *made_ms))", "(offer.state(), *made_ms)")),
    ("move 3: nobody hears of a newer copy", ENGINE, {}, MOVE,
     ("offer.older() || known.is_some_and(|k| k > offer.state())", "offer.older()")),
    ("move 4: a device that is not there is left out", ENGINE, {}, MOVE,
     ("without.retain(|d| others.contains(d));", "")),
    ("move 5: the local secret stays behind", ENGINE, {}, MOVE,
     ("offer.with_local(local)", "offer.with_local(local.filter(|_| false))")),
    ("move 6: the copy goes to any key", ENGINE, {}, GIVES,
     ("gives.filter(|g| g.copy.knows(&name))", "gives.filter(|_| true)")),
    ("move 7: copies without a limit", ENGINE, {}, GIVES,
     ("!lock(&self.0.given).begins(Instant::now(), Times::default().copies)", "false")),
    ("move 8: two askers at once", ENGINE, {}, GIVES, ("!self.busy && ", "")),
    ("move 9: the word of a missing main device comes late", ENGINE, {}, SHOW,
     ("const UNMET_DAYS: u64 = 3;", "const UNMET_DAYS: u64 = 4;")),
    ("repeat 1: the same key twice", CORE, {}, CORE_MOVE,
     ("if keys.iter().enumerate().any(|(at, key)| keys.iter().take(at).any(|k| k == key)) {", "if false {")),
    ("repeat 2: only the first of the given keys finds devices", CORE, {}, CORE_MOVE,
     ("given.iter().map(|k| &**k.seed)", "given.iter().take(1).map(|k| &**k.seed)")),
    ("repeat 3: the used keys are not told", CORE, {}, COPY,
     ("former.push(Former { name: by.name(), place: at.or(known) });", "let _ = at.or(known);")),
    ("return 1: every host has the same return secret", CORE, {}, "core/src/bus/recognition.rs",
     ('derived(recovery, &[b"cbb local return secret v1"])', 'derived(&[0; 32], &[b"cbb", &recovery[..0]])')),
    ("return 2: the former return secrets stay for good", CORE, {}, LOCAL,
     ("let had = !core::mem::take(&mut self.returns.former).is_empty();\n            ",
      "let had = false;\n            ")),
    ("yubikey 1: any card", YUBIKEY, {}, CARD, ("if serial(c)? != place.serial {", "if serial(c)? == 0 {")),
    ("yubikey 2: any container in the slot", YUBIKEY, {}, CARD,
     ("Some(container.filter(|c| noted(&c.point)).ok_or_else(other)?)", "Some(container.ok_or_else(other)?)")),
    ("yubikey 3: any key in the slot", YUBIKEY, {}, CARD,
     ("Some(m) if !ours(m) || !m.point.as_deref().is_some_and(noted) => return Err(other()),",
      "Some(m) if !ours(m) => return Err(other()),")),
    ("yubikey 4: what the slot holds is not looked at", YUBIKEY, {}, CARD,
     ("&& !is(&*opened(c, slot, container)?)", "&& opened(c, slot, container)?.len() == is(&[0; 32]) as usize")),
    ("code 1: an admin's code is never over", CORE, {}, CARRIED,
     ("now < given.saturating_add(2 * LIVES_MS);", "now >= given || now < given;")),
    ("code 2: an admin's code is over too early", CORE, {}, CARRIED,
     ("given.saturating_add(2 * LIVES_MS)", "given.saturating_add(LIVES_MS)")),
    ("door 1: a guest goes when the new device knows the host", CORE, {}, MEMORY,
     ("(self.at_door(a, b) || stays)", "(self.at_door(a, b) || stays && a == b)")),
    ("door 2: a guest at a closed door", CORE, {}, MEMORY,
     ("let waits = self.ports.get(a).is_some_and(|p| p.door != Door::Closed);", "let waits = self.ports.get(a).is_some();")),
    ("door 3: the meeting that waits for the bus", SIMULATION, {"CBB_SIM_JOINED": "83001"}, "core/tests/sim/joined.rs",
     ("self.watch.missed(&a, &b, in_b) || self.watch.missed(&b, &a, in_a)",
      "false && (self.watch.missed(&a, &b, in_b) || self.watch.missed(&b, &a, in_a))")),
    ("lock 1: also without the owner's word", CORE, {}, LOCKS,
     ("self.settings().alone && self.may_bring(admin)", "self.may_bring(admin)")),
    ("lock 2: also with a key in a file", CORE, {}, LOCKS, ("&& one && hardware", "&& one && (hardware || one)")),
    ("lock 3: also for a member that is no admin", CORE, {}, LOCKS, ("&& self.may_bring(admin) &&", "&&")),
    ("lock 4: the secret stays after it was taken", CORE, {}, CARRIED, ("b.secret.take()", "b.secret.clone()")),
    ("lock 5: the secret stays when the code is over", CORE, {}, CARRIED,
     ("(b.stands, b.secret) = (stands, None);", "b.stands = stands;"),
     ("(b.stands, b.secret) = (Stands::Closed(Why::Late), None);", "b.stands = Stands::Closed(Why::Late);")),
    ("lock 6: a lock outlives the trust", CORE, {}, LOCKS, ("if left.len() < self.locks.host.len() {", "if false {")),
    ("lock 7: the secret of a former admin stays", CORE, {}, LOCKS,
     ("if self.locks.secret.is_some() && !self.is_trusted() {", "if false {")),
    ("lock 8: a lock that any secret opens", ENGINE, {}, OPENS,
     ("let inner = store_key(secret)?.seal(", "let _ = secret;\n        let inner = store_key(&AdminSecret::from_bytes(&[0; 32]).unwrap())?.seal("),
     ("let safe = store_key(secret)?.open(", "let _ = secret;\n        let safe = store_key(&AdminSecret::from_bytes(&[0; 32]).unwrap())?.open(")),
    ("lock 9: a lock with the key of its safe in the open", ENGINE, {}, OPENS,
     ("let sealed = key.seal(LOCK, &inner).map_err(|e| bus_error(&e))?;",
      "let mut sealed = key.seal(LOCK, &inner).map_err(|e| bus_error(&e))?;\n        sealed.extend(safe.as_bytes());")),
    ("lock 10: an admin with its key in a file sends a secret", ENGINE, {}, OPENS,
     ("if !matches!(kept.secret, How::Wrapped(_)) {", "if false {")),
]

# The same tests with nothing planted.
UNPLANTED = [(f"no bug: {name}", tests, env, None) for name, tests, env in [
    ("the core", CORE, {}), ("the engine", ENGINE, {}), ("the YubiKey", YUBIKEY, {}),
    ("the simulation", SIMULATION, {"CBB_SIM_JOINED": "83001"})]]
