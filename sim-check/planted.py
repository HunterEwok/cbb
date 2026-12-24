# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""Bugs to plant in core/src/bus, one at a time: 01 to 20 take back a fix or a
care of the core, R1 to R7 one of the removal of a device, P1 to P3 are new
ones. Each is a name, a file, and the text to replace."""

N, M, C, K, L = "node.rs", "member.rs", "clip.rs", "memory.rs", "local.rs"
FAIL='''                    if !begins && !self.failed.contains(&name) {
                        self.unwritten = true;
                        self.failed.push(name);
                    }
                    self.core.confirm_store(id, Status::StorageFailed.value(), e.code)'''
PLANTED = [
('01 stalled message',N,[('''        let older = self.incoming.iter();
        let older = older.filter(|o| o.from == i.from && o.id.transfer_number < i.id.transfer_number);
        older.map(|o| o.heard).fold(i.heard, u64::max).saturating_add(STALLED_MS)''','        i.heard.saturating_add(STALLED_MS)'),
 ('position(|i| self.stalls(i) <= now)','position(|i| self.stalls(i) <= now && !self.incoming.iter().any(|o| o.from == i.from && o.id.transfer_number < i.id.transfer_number && self.stalls(o) > now))')]),
('02 session not begun: record',N,[('self.unbegun |= begins;','let _ = begins;')]),
('03 session not begun: signature',N,[('=> self.unbegun = true,','=> {}')]),
('04 told 64 epochs',K,[('if room.host { TOLD_EPOCHS }','if room.host { KEPT_EPOCHS }')]),
('05 start of a stopped device',N,[('            Err(Status::Stopped) => Ok(()),\n','')]),
('06 behind while ready',M,[('_ if standing.behind =>','_ if !standing.ready && standing.behind =>')]),
('07 full disk busy loop',M,[('self.local_again.or_else(|| self.local.deadline().into_iter().chain(self.note_at).min())','[self.local.deadline(), self.local_again, self.note_at].into_iter().flatten().min()')]),
('08 later epoch',N,[('Err(Status::Discarded) => self.happened.extend(self.later(&message).map(Happened::Later)),','Err(Status::Discarded) => { let _ = self.later(&message); }')]),
('09 copy whose place is taken',M,[('''        let held = self.clip.held().filter(|h| h.id == c.copy);
''','''        let held = self.clip.held();
        if held.is_none_or(|h| h.id != c.copy) { return false; }
''')]),
('10 hello without certificate',M,[('            None if !self.node.standing().ready => return Ok(()),\n','')]),
('11 number not written',M,[('                self.clip.untake_number();\n','')]),
('12 announcement sent back',N,[('if of.is_some() && of != self.standing().me {','if false && of.is_some() {')]),
('13 closed host repeats',M,[('stopped && self.node.standing().role != Role::HostAfterClosure','stopped')]),
('14 kept 17 messages',N,[('KEPT_EPOCHS as usize + 4','(KEPT_EPOCHS as usize * 0) + 8')]),
('15 kept over a new line',N,[('if self.announced.as_ref().is_none_or(|(of, _)| *of != session) {','if self.announced.as_ref().is_none_or(|(of, _)| *of != session) || true {')]),
('16 old hello',M,[('if place < o.said {','if false && place < o.said {')]),
('17 late signature',N,[('                    late = true;','                    late = true;\n                    return Err(Error::bus("give a signature", Status::InvalidArgument, None));')]),
('18 answer not signed',N,[('=> self.unanswered = true,','=> {}')]),
('19 stopped before it begins again',N,[('if self.standing().role == Role::Stopped {','if self.standing().role == Role::Stopped && false {')]),
('20 session ended while the key refuses',N,[('if says.unwrap_or(self.signed) {','if says.unwrap_or(self.signed) || true {')]),
('R1 connection to a removed device kept',M,[('            self.node.end(*device);\n','')]),
('R2 records of a change not written again',N,[('self.left.records |= done.is_err();','{}')]),
('R3 certificate of the group not made again',N,[('self.left.certificate = done.is_err();','{}')]),
('R7 certificate of the group not signed',N,[('self.certifying == Some(request) => self.left.certificate = true,','self.certifying == Some(request) => {}')]),
('R4 removed device not met again',L,[('.wait_for(devices.chain(gone).map(','.wait_for(devices.chain(gone.take(0)).map(')]),
('R5 message of a failed record not taken again',N,[('            if self.unwritten\n','            if self.unwritten && false\n')]),
('R6 one message waits for its record',N,[('const MAX_AGAIN: usize = 8;','const MAX_AGAIN: usize = 1;')]),
('P1 a session begins before its number is saved',N,[(FAIL,FAIL.replace('Status::StorageFailed.value(), e.code','if begins { Status::Ok } else { Status::StorageFailed }.value(), 0'))]),
('P2 a record is lost',N,[('StoreOperation::Write => self.parts.records.write(name, secret, &whole),','StoreOperation::Write if p.record_kind == RecordKind::GroupState => Ok(()),\n                StoreOperation::Write => self.parts.records.write(name, secret, &whole),')]),
('P3 an event is skipped',N,[('BusEvent::Ready => self.happened.push_back(Happened::Ready),','BusEvent::Ready => {}')]),
]
