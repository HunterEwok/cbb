# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""Mistakes to put into the code one at a time: the tests named with each must
catch it. Every one is a name, the tests, their environment, and the changes: a
file, the text that is there once, and what takes its place."""

CORE = [
    "-p", "cbb-core", "--all-features", "--lib", "--test", "moving", "--test", "bus", "--test", "copies",
    "--test", "carried", "--test", "joining",
]
ENGINE = [
    "-p", "cbb-engine", "--features", "cpb,faults", "--lib", "--test", "moving", "--test", "lan", "--test",
    "joining",
]
YUBIKEY = ["-p", "cbb-member", "--lib", "recovery"]
NEARBY = ["-p", "cbb-member", "--lib", "a_large_group_is_no_flood"]
SEARCH = ["-p", "cbb-member", "--lib", "an_own_copy_ends_no_search"]
KNOWN = ["-p", "cbb-member", "--lib", "it_asks_whom_the_group_knows_and_not_itself"]
ORDER = ["-p", "cbb-member", "--lib", "older_copy"]
COVERED = ["-p", "cbb-member", "--lib", "a_write_on_its_way"]
DEAD = ["-p", "cbb-engine", "--features", "cpb,faults", "--lib", "a_line_that_went_dead"]
BUS = ["-p", "cbb-core", "--all-features", "--lib", "bus"]
AWAY = ["-p", "cbb-core", "--all-features", "--test", "away"]
CONTENT = ["-p", "cbb-core", "--all-features", "--test", "content"]
COMMANDS = ["-p", "cbb-core", "--all-features", "--test", "commands"]
TROUBLES = ["-p", "cbb-core", "--all-features", "--test", "troubles"]
SERVER = ["-p", "cbb-mailbox", "--lib"]
CLIENT = ["-p", "cbb-engine", "--all-features", "--test", "mailbox"]
GROUP = ["-p", "cbb-core", "--all-features", "--test", "bus"]
INVITE = ["-p", "cbb-core", "--all-features", "--test", "invite"]
OWNER_CHIP = ["-p", "cbb-core", "--all-features", "--test", "owner_chip"]
JOINING = ["-p", "cbb-core", "--all-features", "--test", "joining"]
MOVING = ["-p", "cbb-core", "--all-features", "--test", "moving"]
ENGINE_JOINING = ["-p", "cbb-engine", "--features", "cpb,faults", "--test", "joining"]
ENGINE_APP = ["-p", "cbb-engine", "--features", "cpb,faults", "--lib", "mailbox::app"]

PLANTED = [
    ("copy 1: the time of the former secret starts anew", [CORE], {}, [
        ("core/src/bus/local.rs", "if is_new { None } else { self.stays(t) }", "None::<Before>"),
    ]),
    ("copy 2: the former secret goes early", [CORE], {}, [
        ("core/src/bus/local.rs", "left: left.max(BEFORE_MS)", "left"),
    ]),
    ("copy 3: the move is not noted", [CORE], {}, [
        ("core/src/bus/local.rs", "m.extend(b.moved.then_some((10, Value::Uint(1))));", ""),
    ]),
    ("copy 4: any device near counts as the host", [CORE], {}, [
        ("core/src/bus/member.rs",
         "host.is_some_and(|o| o.near && o.proven);",
         "self.others.values().any(|o| o.near && o.proven);"),
    ]),
    ("copy 5: settings that the owner did not sign", [CORE], {}, [
        ("core/src/bus/member/state.rs", "let signed = s.hash() == self.node.settings_hash();", "let signed = true;"),
    ]),
    ("copy 6: the next settings without their hash", [CORE], {}, [
        ("core/src/bus/member.rs",
         "self.next.as_ref().filter(|next| next.hash() == hash)",
         "self.next.as_ref().filter(|_| hash != [0; 32])"),
    ]),
    ("copy 7: every key is a used one", [CORE], {}, [
        ("core/src/bus/group_copy.rs",
         "ct_eq(&used(&self.mark, exported), answer).then_some(Answered::Used)",
         "Some(Answered::Used)"),
    ]),
    ("copy 8: any key asks for the copy", [CORE], {}, [
        ("core/src/bus/group_copy.rs", "filter(|k| sha256(k) == *name) else {", "filter(|_| true) else {"),
    ]),
    ("copy 9: an answer that fits any connection", [CORE], {}, [
        ("core/src/bus/group_copy.rs", "[ANSWER, exported].concat()", "[ANSWER, &[0; 32]].concat()"),
    ]),
    ("copy 10: used keys without a limit", [CORE], {}, [
        ("core/src/bus/group_copy.rs", "used.drain(..used.len().saturating_sub(MAX_USED));", ""),
    ]),
    ("copy 11: a copy of another edition counts", [CORE], {}, [
        ("core/src/bus/keeping.rs",
         "h.edition == edition && h.settings.hash() == signed && dated(h)",
         "h.edition.epoch == edition.epoch && h.settings.hash() == signed && dated(h)"),
    ]),
    ("copy 12: the copy stays when it may not", [CORE], {}, [
        ("core/src/bus/keeping.rs", "return self.drop_copy(now);", "return;"),
    ]),
    ("move 1: a used key moves the group", [ENGINE], {}, [
        ("engine/src/cpb/moving.rs", "(!held.is_used(&opens.name())).then_some(held)", "Some(held)"),
    ]),
    ("move 2: the oldest copy first", [ENGINE], {}, [
        ("engine/src/cpb/moving.rs", "Reverse((offer.state(), *made_ms))", "(offer.state(), *made_ms)"),
    ]),
    ("move 3: nobody hears of a newer copy", [ENGINE], {}, [
        ("engine/src/cpb/moving.rs", "offer.older() || known.is_some_and(|k| k > offer.state())", "offer.older()"),
    ]),
    ("move 4: a device that is not there is left out", [ENGINE], {}, [
        ("engine/src/cpb/moving.rs", "without.retain(|d| others.contains(d));", ""),
    ]),
    ("move 5: the local secret stays behind", [ENGINE], {}, [
        ("engine/src/cpb/moving.rs", "offer.with_local(local)", "offer.with_local(local.filter(|_| false))"),
    ]),
    ("move 6: the copy goes to any key", [ENGINE], {}, [
        ("engine/src/cpb/lan/copies.rs", "gives.filter(|g| g.copy.knows(&name))", "gives.filter(|_| true)"),
    ]),
    ("move 7: copies without a limit", [ENGINE], {}, [
        ("engine/src/cpb/lan/copies.rs",
         "!lock(&self.0.given).begins(Instant::now(), Times::default().copies)",
         "false"),
    ]),
    ("move 8: two askers at once", [ENGINE], {}, [
        ("engine/src/cpb/lan/copies.rs", "!self.busy && ", ""),
    ]),
    ("move 9: the word of a missing main device comes late", [ENGINE], {}, [
        ("engine/src/cpb/show.rs", "const UNMET_DAYS: u64 = 3;", "const UNMET_DAYS: u64 = 4;"),
    ]),
    ("repeat 1: the same key twice", [CORE], {}, [
        ("core/src/bus/moving.rs",
         "if keys.iter().enumerate().any(|(at, key)| keys.iter().take(at).any(|k| k == key)) {",
         "if false {"),
    ]),
    ("repeat 2: only the first of the given keys finds devices", [CORE], {}, [
        ("core/src/bus/moving.rs", "given.iter().map(|k| &**k.seed)", "given.iter().take(1).map(|k| &**k.seed)"),
    ]),
    ("repeat 3: the used keys are not told", [CORE], {}, [
        ("core/src/bus/group_copy.rs",
         "former.push(Former { name: by.name(), place: at.or(known) });",
         "let _ = at.or(known);"),
    ]),
    ("return 1: every host has the same return secret", [CORE], {}, [
        ("core/src/bus/recognition.rs",
         "derived(recovery, &[b\"cbb local return secret v1\"])",
         "derived(&[0; 32], &[b\"cbb\", &recovery[..0]])"),
    ]),
    ("return 2: the former return secrets stay for good", [CORE], {}, [
        ("core/src/bus/local.rs",
         "let had = !core::mem::take(&mut self.returns.former).is_empty();\n            ",
         "let had = false;\n            "),
    ]),
    ("yubikey 1: any card", [YUBIKEY], {}, [
        ("member/src/piv/recovery.rs", "if serial(c)? != place.serial {", "if serial(c)? == 0 {"),
    ]),
    ("yubikey 2: any container in the slot", [YUBIKEY], {}, [
        ("member/src/piv/recovery.rs",
         "Some(container.filter(|c| noted(&c.point)).ok_or_else(other)?)",
         "Some(container.ok_or_else(other)?)"),
    ]),
    ("yubikey 3: any key in the slot", [YUBIKEY], {}, [
        ("member/src/piv/recovery.rs",
         "Some(m) if !ours(m) || !m.point.as_deref().is_some_and(noted) => return Err(other()),",
         "Some(m) if !ours(m) => return Err(other()),"),
    ]),
    ("yubikey 4: what the slot holds is not looked at", [YUBIKEY], {}, [
        ("member/src/piv/recovery.rs",
         "&& !is(&*opened(c, slot, container)?)",
         "&& opened(c, slot, container)?.len() == is(&[0; 32]) as usize"),
    ]),
    ("code 1: an admin's code is never over", [CORE], {}, [
        ("core/src/bus/carried.rs", "now < given.saturating_add(2 * LIVES_MS);", "now >= given || now < given;"),
    ]),
    ("code 2: an admin's code is over too early", [CORE], {}, [
        ("core/src/bus/carried.rs", "given.saturating_add(2 * LIVES_MS)", "given.saturating_add(LIVES_MS)"),
    ]),
    ("door 1: a guest goes when the new device knows the host", [CORE], {}, [
        ("core/src/bus/transport.rs", "(self.at_door(a, b) || stays)", "(self.at_door(a, b) || stays && a == b)"),
    ]),
    ("door 2: a guest at a closed door", [CORE], {}, [
        ("core/src/bus/transport.rs",
         "let waits = self.ports.get(a).is_some_and(|p| p.door != Door::Closed);",
         "let waits = self.ports.get(a).is_some();"),
    ]),
    ("door 3: wrong digits go on being tried", [CORE], {}, [
        ("core/src/bus/node/joining.rs",
         "h.word = None;\n            self.parts.transport.door(Door::Closed);\n            self.step(Step::Wrong);",
         "self.step(Step::Wrong);"),
    ]),
    ("door 4: a host does not wait for the other new devices", [CORE], {}, [
        ("core/src/bus/link.rs",
         "latest.min(self.door_at).saturating_add(GATHER_MS)", "latest.min(self.door_at)"),
    ]),
    ("place 1: only the first address of a place is ever tried", [CORE], {}, [
        ("core/src/bus/link.rs", "same && failed.is_some_and(|at| f.addrs.fails(at));", "same && false;"),
    ]),
    ("removal 1: a removed device is told once", [TROUBLES], {}, [
        ("core/src/bus/node.rs", "self.notice.keep(a, message);", "let _ = (a, message);"),
    ]),
    ("removal 2: a removed device is told again only by the same bytes", [TROUBLES], {}, [
        ("core/src/bus/node/notice.rs", "own || device.is_some() && a.device == device", "own"),
    ]),
    ("removal 3: a question is forgotten when the host announces itself", [CORE], {}, [
        ("core/src/bus/node.rs", "(k.answer, k.rest) = (None, VecDeque::new()));",
         "(k.answer, k.rest) = (None, VecDeque::new()));\n                    self.notice = notice::Notice::default();"),
    ]),
    ("removal 4: an answer goes again so many times and never more", [BUS], {}, [
        ("core/src/bus/node/notice.rs", "if now >= a.times.0.saturating_add(EACH_MS) {", "if false {"),
    ]),
    ("removal 5: the answer to one device takes that of another", [BUS], {}, [
        ("core/src/bus/node/notice.rs",
         "o.device != a.device || o.message != a.message", "o.message != a.message"),
    ]),
    ("order 1: an older copy goes over a newer one", [ORDER], {}, [
        ("member/src/service/clipboard.rs", "let takes = c.place >= self.place;", "let takes = true;"),
    ]),
    ("order 2: a write on its way covers the newer copy", [COVERED], {}, [
        ("member/src/service/engine.rs", "Put::There => covered,", "Put::There => false,"),
    ]),
    ("quiet 1: a silent device counts as reached", [BUS], {}, [
        ("core/src/bus/link.rs", "l.leaves.is_none() && !l.quiet", "l.leaves.is_none()"),
    ]),
    ("quiet 2: a silent device is not dialed anew", [BUS], {}, [
        ("core/src/bus/link.rs", "f.conn.is_none_or(silent)", "f.conn.is_none()"),
    ]),
    ("quiet 3: nobody is told that a device fell silent", [DEAD], {}, [
        ("engine/src/cpb/lan.rs", "if s.links.turned() || gone {", "if gone {"),
    ]),
    ("bus rc.3 1: a change that the bus holds is told as not done", [TROUBLES], {}, [
        ("core/src/bus/group.rs", "if self.node.holds_change() =>", "if false =>"),
    ]),
    ("bus rc.3 2: a change is asked of a group that just closed", [OWNER_CHIP], {}, [
        ("core/src/bus/group.rs",
         "let mut late = self.node.finish_change(now).err();\n        self.node.check_host()?;",
         "let mut late = self.node.finish_change(now).err();"),
    ]),
    ("bus rc.3 3: a joining outlives its group", [JOINING], {}, [
        ("core/src/bus/node.rs", "                self.nobody_joins();\n", ""),
    ]),
    ("bus rc.3 4: the device that asked hears nothing of the end", [JOINING], {}, [
        ("core/src/bus/node/joining.rs",
         "            self.send_away(r.device);\n        }\n        self.over(Step::Over(Over::Ended));",
         "            let _ = r;\n        }\n        self.over(Step::Over(Over::Ended));"),
    ]),
    ("bus rc.3 5: records are not asked for again", [TROUBLES], {}, [
        ("core/src/bus/node.rs",
         "        if self.finish.is_some_and(|t| t <= now) {\n            self.finish_left(now)?;",
         "        if self.finish.is_some_and(|t| t <= now) {\n            self.finish = None;"),
    ]),
    ("bus rc.3 6: a device waits for the name of another", [TROUBLES], {}, [
        ("core/src/bus/node.rs", "self.happened.extend(device.map(Happened::Session));", "let _ = device;"),
        ("core/src/bus/node.rs",
         "self.happened.extend(id(&device).map(|d| Happened::Name(d, name)));",
         "self.happened.extend(id(&device).map(Happened::Session));\n"
         "                self.happened.extend(id(&device).map(|d| Happened::Name(d, name)));"),
    ]),
    ("bus rc.3 7: a closure that is there is an error", [OWNER_CHIP], {}, [
        ("core/src/bus/group.rs",
         "        if self.node.standing().role == Role::HostAfterClosure {\n"
         "            return Ok(());\n        }\n        match self.node.take",
         "        match self.node.take"),
    ]),
    ("bus rc.3 8: no number counts as one", [JOINING], {}, [
        ("core/src/bus/memory.rs", "number.map_or(0, Number::get)", "number.map_or(1, Number::get)"),
    ]),
    ("bus rc.3 9: what the bus left is asked for again after days", [TROUBLES], {}, [
        ("core/src/bus/node.rs",
         "self.finish_wait = self.finish_wait.saturating_mul(2).clamp(BEGIN_AGAIN_MS, UNBEGUN_MS);",
         "self.finish_wait = UNBEGUN_MS.saturating_mul(1000);"),
    ]),
    ("bus rc.3 10: a closure that waits for its record is told as failed", [TROUBLES], {}, [
        ("core/src/bus/group.rs",
         "Err(e @ Error::Record { .. }) => Err(Error::Unfinished(Box::new(e))),",
         "Err(e @ Error::Record { .. }) => Err(e),"),
    ]),
    ("bus rc.3 11: another change is told as unfinished while an earlier one waits", [TROUBLES], {}, [
        ("core/src/bus/group.rs", "if self.signed.as_ref() != Some(&what) => {", "if false => {"),
    ]),
    ("bus rc.3 12: a code is made while a request waits for the disk", [JOINING], {}, [
        ("core/src/bus/node/joining.rs",
         'if self.unsaved { Err(self.record_error.take().unwrap_or(Error::Broken("join/request"))) } else { Ok(()) }',
         "Ok(())"),
    ]),
    ("bus rc.3 13: a request that the disk did not take is forgotten", [JOINING], {}, [
        ("core/src/bus/node.rs",
         "self.unsaved = done.is_err() && operation == StoreOperation::Write;",
         "self.unsaved = false;"),
    ]),
    ("bus rc.3 14: a refused change is said to go on", [MOVING], {}, [
        ("core/src/bus/group.rs", "Err(e @ Error::Record { .. }) if self.node.holds_change() =>", "Err(e @ Error::Record { .. }) =>"),
    ]),
    ("bus rc.3 15: any record counts as the certificate", [MOVING], {}, [
        ("core/src/bus/node.rs", "self.left.certificate &= !(certifies && operation == StoreOperation::Write);",
         "let _ = certifies;\n                self.left.certificate = false;"),
    ]),
    ("bus rc.3 16: a certificate is made twice", [MOVING], {}, [
        ("core/src/bus/node.rs", "self.left.certificate &= !(certifies && operation == StoreOperation::Write);",
         "let _ = certifies;"),
    ]),
    ("bus rc.3 17: the end of a former host is an error", [MOVING], {}, [
        ("core/src/bus/node.rs", "            Err(Status::Stopped) => Ok(()),\n            // The session goes",
         "            // The session goes"),
    ]),
    ("bus rc.3 18: a disk that works again waits as before", [TROUBLES], {}, [
        ("core/src/bus/node.rs", "                self.finish_wait = 0;\n", ""),
    ]),
    ("bus rc.3 19: a closure hides why it has to wait", [TROUBLES], {}, [
        ("core/src/bus/group.rs", "Err(e) => Err(late.unwrap_or(e)),",
         "Err(e) => {\n                let _ = late;\n                Err(e)\n            }"),
    ]),
    ("bus rc.3 20: the app does not hear that its group closed", [TROUBLES], {}, [
        ("core/src/bus/node.rs",
         "                self.nobody_joins();\n                self.happened.push_back(Happened::Group);\n",
         "                self.nobody_joins();\n"),
    ]),
    ("internet off 1: new things go to a server while the last words are said", [AWAY], {}, [
        ("core/src/bus/node/ways.rs", "self.ways.internet == Internet::On", "self.ways.internet != Internet::Off"),
    ]),
    ("internet off 2: what waited goes to a server after the internet is off", [AWAY], {}, [
        ("core/src/bus/node/ways.rs",
         "        if self.ways.internet == Internet::Off {\n            return;\n        }\n", ""),
    ]),
    ("internet off 3: turning the internet off changes nothing", [AWAY], {}, [
        ("core/src/bus/member.rs", "Internet::Ends(now.saturating_add(LAST_WORDS_MS))",
         "{ let _ = LAST_WORDS_MS; Internet::On }"),
    ]),
    ("internet off 4: a device that starts with the internet off uses the server", [AWAY], {}, [
        ("core/src/bus/member.rs", "if member.away.on() { Internet::On } else { Internet::Off }", "Internet::On"),
    ]),
    ("watch 1: an answer is taken from a server that nobody looked at", [ENGINE_APP], {}, [
        ("engine/src/mailbox/app.rs", "if !lock(&self.state).proven.contains(link.address()) {", "if false {"),
    ]),
    ("watch 2: another server counts as the right one", [ENGINE_APP], {}, [
        ("engine/src/mailbox/app.rs", ".map_err(|e| Failure::another(&e.for_log()));",
         ".map_err(|e| Failure::another(&e.for_log())).or(Ok::<(), Failure>(()));"),
    ]),
    ("watch 3: every device comes in without the question", [ENGINE_JOINING], {}, [
        ("engine/src/cpb/joining.rs", "c.agreed = l.agreed(device);", "c.agreed = true;"),
    ]),
    ("rights 1: the question for a code outlives the rights", [ENGINE_JOINING], {}, [
        ("engine/src/cpb/carried.rs",
         "            self.tells(|p| matches!(p.doing, Doing::Carries) && !p.ended(), |_| Some(no_admin()));\n",
         "            let _ = no_admin;\n"),
    ]),
    ("early 1: an announcement that came too early is lost", [GROUP], {}, [
        ("core/src/bus/node.rs", "self.keep_early(from, &message);", "let _ = &from;"),
    ]),
    ("search 1: the own copy of the group ends the search", [SEARCH], {}, [
        ("member/src/nearby.rs", "found.iter().all(|f| f.own)", "found.is_empty()"),
    ]),
    ("search 2: the devices that the group knows are not asked", [KNOWN], {}, [
        ("member/src/nearby.rs", "lan.map(Lan::places).unwrap_or_default()", "Vec::<Vec<SocketAddr>>::new()"),
    ]),
    ("search 3: a device asks itself", [KNOWN], {}, [
        ("member/src/nearby.rs", "!self.is_me(*a, port) && asked.len()", "(true || self.is_me(*a, port)) && asked.len()"),
    ]),
    ("silence 1: a device that never answers is asked each minute", [TROUBLES], {}, [
        ("core/src/bus/member/state.rs",
         "if m.tries < SILENT_TRIES { STATE_MOST_MS } else { SILENT_MOST_MS }",
         "if m.tries < SILENT_TRIES { STATE_MOST_MS } else { STATE_MOST_MS.min(SILENT_MOST_MS) }"),
    ]),
    ("flood 1: a large group is a flood", [NEARBY], {}, [
        ("member/src/discovery/own.rs", "(timers > MAX_TIMERS)", "(timers > MAX_RECORDS)"),
    ]),
    ("lock 1: also without the owner's word", [CORE], {}, [
        ("core/src/bus/locks.rs", "self.settings().alone && self.may_bring(admin)", "self.may_bring(admin)"),
    ]),
    ("lock 2: also with a key in a file", [CORE], {}, [
        ("core/src/bus/locks.rs", "&& !self.is_copied(admin) && hardware",
         "&& !self.is_copied(admin) && (hardware || true)"),
    ]),
    ("lock 3: also for a member that is no admin", [CORE], {}, [
        ("core/src/bus/locks.rs", "&& self.may_bring(admin) &&", "&&"),
    ]),
    ("lock 4: the secret stays after it was taken", [CORE], {}, [
        ("core/src/bus/carried.rs", "b.secret.take()", "b.secret.clone()"),
    ]),
    ("lock 5: the secret stays when the code is over", [CORE], {}, [
        ("core/src/bus/carried.rs", "(b.stands, b.secret) = (stands, None);", "b.stands = stands;"),
        ("core/src/bus/carried.rs",
         "(b.stands, b.secret) = (Stands::Closed(Why::Late), None);",
         "b.stands = Stands::Closed(Why::Late);"),
    ]),
    ("lock 6: a lock outlives the trust", [CORE], {}, [
        ("core/src/bus/locks.rs", "if left.len() < self.locks.host.len() {", "if false {"),
    ]),
    ("lock 7: the secret of a former admin stays", [CORE], {}, [
        ("core/src/bus/locks.rs", "if self.locks.secret.is_some() && !self.is_trusted() {", "if false {"),
    ]),
    ("lock 8: a lock that any secret opens", [ENGINE], {}, [
        ("engine/src/cpb/locks.rs",
         "let inner = store_key(secret)?.seal(",
         "let _ = secret;\n        let inner = store_key(&AdminSecret::from_bytes(&[0; 32]).unwrap())?.seal("),
        ("engine/src/cpb/locks.rs",
         "let inner = store_key(secret)?.open(",
         "let _ = secret;\n        let inner = store_key(&AdminSecret::from_bytes(&[0; 32]).unwrap())?.open("),
    ]),
    ("lock 9: a lock with the key of its safe in the open", [ENGINE], {}, [
        ("engine/src/cpb/locks.rs",
         "let sealed = key.seal(LOCK, &inner).map_err(|e| bus_error(&e))?;",
         "let mut sealed = key.seal(LOCK, &inner).map_err(|e| bus_error(&e))?;\n        sealed.extend(open);"),
        ("engine/src/cpb/locks.rs",
         "let inner = store_key(secret)?.seal(LOCK, inner.as_bytes())",
         "let open = inner.as_bytes().to_vec();\n        let inner = store_key(secret)?.seal(LOCK, inner.as_bytes())"),
    ]),
    ("lock 10: an admin with its key in a file sends a secret", [ENGINE], {}, [
        ("engine/src/cpb/locks.rs", "if !matches!(kept.secret, How::Wrapped(_)) {", "if false {"),
    ]),
    ("answers push out what the bus says once", [TROUBLES], {}, [
        ("core/src/bus/node.rs",
         "let taken = own.and_then(|_| self.transmit_fed());",
         "let taken = own.and_then(|_| self.transmit());"),
    ]),
    ("the number of units tells the length", [BUS], {}, [
        ("core/src/bus/unit.rs",
         "let n = if kept { filled(n, to.packets) } else {",
         "let _ = filled(n, to.packets);\n    let n = if kept { Some(n) } else {"),
    ]),
    ("the shares of two things of a device mix", [BUS], {}, [
        ("core/src/bus/unit.rs", "position(|h| h.from == from && h.thing == thing)", "position(|h| h.from == from)"),
    ]),
    ("whoever sends many halves pushes out the others", [BUS], {}, [
        ("core/src/bus/unit.rs", "position(|h| of(h.from) == most)", "position(|h| of(h.from) <= most)"),
    ]),
    ("a new copy is older than the one it replaces", [BUS], {}, [
        ("core/src/bus/clip.rs", "let time = group.max(self.last.time.saturating_add(1));", "let time = group;"),
    ]),
    ("a hidden text that is copied back is not hidden", [BUS], {}, [
        ("core/src/bus/clip.rs", "(c.hidden || self.was_hidden(&c.text))", "c.hidden"),
    ]),
    ("a copy from far ahead is taken", [BUS], {}, [
        ("core/src/bus/clip.rs", "g.saturating_add(AHEAD_MS)", "g.saturating_add(AHEAD_MS * 1000)"),
    ]),
    ("a late command is carried out", [COMMANDS, AWAY], {}, [
        ("core/src/bus/member.rs", "&& age > COMMAND_MS {", "&& age > COMMAND_MS * 1000 {"),
    ]),
    ("settings are taken from any device", [BUS, AWAY, TROUBLES, GROUP], {}, [
        ("core/src/bus/member/state.rs", "s.kept.filter(|_| newer && self.is_host(from))", "s.kept.filter(|_| newer)"),
        ("core/src/bus/member/state.rs",
         "if !self.is_host(from) || s.number <= self.settings.number && self.has_signed() {",
         "if s.number <= self.settings.number && self.has_signed() {"),
    ]),
    ("files go over a server with a limit", [CONTENT], {}, [
        ("core/src/bus/member/send.rs", "self.most(to, false).is_none()", "self.most(to, false).is_none_or(|_| true)"),
    ]),
    ("a device has a built-in number of packets", [AWAY, CONTENT], {}, [
        ("core/src/bus/member/send.rs", "self.node.way_to(to).map(|c| c.packets)?", "self.node.way_to(to).map(|_| 64)?"),
    ]),
    ("lost packets are not named", [CONTENT], {}, [
        ("core/src/bus/content.rs", "if *packet > next {", "if *packet > next && count == 0 {"),
        ("core/src/bus/content.rs", "if rest && next <= count {", "if rest && next <= count && count == 0 {"),
    ]),
    ("a file with another hash is taken", [CONTENT], {}, [
        ("core/src/bus/content.rs",
         "if self.hash.finalize_reset()[..] != i.sha256 {",
         "if self.hash.finalize_reset()[..] != i.sha256 && i.size == 0 {"),
    ]),
    ("the last packet goes before the others are there", [CONTENT], {}, [
        ("core/src/bus/content.rs", "if last { self.up_to.saturating_add(1) == next }", "if last { true }"),
    ]),
    ("a file is given to another device than it was offered to", [CONTENT], {}, [
        ("core/src/bus/member/files.rs",
         "find(|f| f.to == from && f.files.contains_key(o))",
         "find(|f| f.files.contains_key(o))"),
    ]),
    ("a putter has a built-in number of packets", [CLIENT], {}, [
        ("core/src/mailbox/ask.rs",
         "packets: tier.packets }",
         "packets: crate::mailbox::tiers::Tier::NO_PASS.packets }"),
    ]),
    ("a device sends all and lets the server refuse", [CLIENT], {}, [
        ("engine/src/mailbox.rs", "if n > most {", "if n > most && n == 0 {"),
    ]),
    ("a server takes settings that do not read for empty ones", [SERVER], {}, [
        ("mailbox/src/settings.rs",
         "Err(e) if e.kind() == std::io::ErrorKind::NotFound && !must => return Ok(Settings::own()),",
         "Err(_) if !must => return Ok(Settings::own()),"),
    ]),
    ("a mailbox takes more than its room", [SERVER], {}, [
        ("mailbox/src/boxes.rs", "if b.used + bytes > b.tier.room {", "if b.used > b.tier.room {"),
    ]),
    ("the unit that was taken stays", [SERVER], {}, [
        ("mailbox/src/boxes.rs", "partition_point(|u| u.number <= upto)", "partition_point(|u| u.number < upto)"),
    ]),
    ("a unit outlives its life", [SERVER], {}, [
        ("mailbox/src/boxes.rs",
         "arrived.saturating_add(life.saturating_mul(1000))",
         "arrived.saturating_add(life.saturating_mul(1100))"),
    ]),
    ("a put cut short keeps its room", [SERVER], {}, [
        ("mailbox/src/boxes.rs", "b.used -= self.left * UNIT as u64;", "b.used -= 0;"),
    ]),
    ("the connection before stays", [SERVER], {}, [
        ("mailbox/src/boxes.rs", "                old.end(SUPERSEDED);", "                let _ = (&old, SUPERSEDED);"),
    ]),
    ("a connection hears nothing of what lies there", [SERVER], {}, [
        ("mailbox/src/boxes.rs", "q.begin(b.units.back().map(|u| u.number));", "q.begin(None);"),
    ]),
    ("a put goes on into a mailbox opened anew", [SERVER], {}, [
        ("mailbox/src/boxes.rs",
         "filter(|b| b.generation == self.generation && b.until > now)",
         "filter(|b| b.until > now)"),
    ]),
    ("invitation 1: a guest from another server", [BUS], {}, [
        ("core/src/bus/node/far.rs",
         "if card.address != *server || card.changes != *changes {",
         "if card.changes != *changes {"),
    ]),
    ("invitation 2: a stranger says whatever it likes", [BUS], {}, [
        ("core/src/bus/node/far.rs", "if end.said > MESSAGES || all > IN_A_MINUTE", "if all > IN_A_MINUTE"),
    ]),
    ("invitation 3: the host names its own mailbox at the door", [INVITE], {}, [
        ("core/src/bus/node/far.rs",
         "let mine = self.ways.my_card().filter(|_| far.is_new());",
         "let mine = self.ways.my_card();"),
    ]),
    ("invitation 4: a closed door goes unnoticed", [INVITE], {}, [
        ("core/src/bus/node/far.rs",
         "gone.get_or_insert(if known { now.saturating_add(GONE_MS) } else { now });",
         "let _ = (known, gone);"),
    ]),
    ("network 1: a dead line at home stays as long as before", [BUS], {}, [
        ("core/src/bus/link.rs",
         "let unheard = l.changed.filter(|c| *c >= l.heard)",
         "let unheard = l.changed.filter(|_| false)"),
    ]),
    ("network 2: anything that comes counts as the answer", [CLIENT], {}, [
        ("engine/src/mailbox/wire.rs",
         "(self.alive, self.heard) = (Alive::now(), now);",
         "(self.alive, self.heard, self.ping) = (Alive::now(), now, None);"),
    ]),
    ("network 3: a text waits behind a slow line", [CLIENT], {}, [
        ("engine/src/mailbox/wire.rs",
         "if !late || self.held.is_empty() || !self.is_busy() {",
         "if !late || self.held.is_empty() || self.is_busy() {"),
    ]),
    ("network 4: who waits to connect waits on", [ENGINE], {}, [
        ("engine/src/mailbox/keeper.rs",
         "                    end = changes.filter(|_| !named).map_or(end, |c| c.end());\n", ""),
    ]),
]
