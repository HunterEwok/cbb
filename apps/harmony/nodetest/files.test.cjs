// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The files that go and come on this phone (model/Outbox.ets,
// model/FileDesk.ets; docs/apps.md, "Files on phones and tablets"): what the
// person chose waits whole or not at all, and nothing stays longer than it is
// needed. The person's confirmation (model/Consent.ets) is here too.
'use strict';
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { afterEach, describe, it } = require('node:test');

const kits = require('./kits.cjs');
const { start, over, MAC } = require('./whole.cjs');
const { out } = require('./shim.cjs');
const ets = path.join(out, 'entry/src/main/ets');
const { Outbox, Source } = require(path.join(ets, 'model/Outbox.js'));
const { Consent, KEEP_MS } = require(path.join(ets, 'model/Consent.js'));
const { AD, CR, DC, LV } = require(path.join(ets, 'core/Screens.js'));

const OWN = 'tools.cbb.ark';
const HOUR = 3600000;

afterEach(over);

describe('the outbox', () => {
  // An outbox in a new folder, which reads the time from clock.now; theirs
  // makes a file of another app and answers its URI.
  function box(most) {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'cbb-outbox-'));
    const clock = { now: 1800000000000 };
    const outbox = new Outbox(Outbox.of(dir), OWN, most, () => clock.now);
    const theirs = (name, text) => {
      fs.writeFileSync(path.join(dir, name), text);
      return new Source(`file://docs${dir}/${encodeURIComponent(name)}`.replace(/%2520/g, '%20'));
    };
    const there = () => (fs.existsSync(Outbox.of(dir)) ? fs.readdirSync(Outbox.of(dir)) : []);
    return { dir, clock, outbox, theirs, there };
  }

  it('keeps a choice whole, under names that every system takes', async () => {
    const { outbox, theirs } = box();
    const lot = await outbox.copy(outbox.newId(), [theirs('a.txt', 'one'), theirs('A.txt', 'second'), theirs('con.txt', '')]);
    assert.deepStrictEqual(lot.parts.map((p) => [p.path, Number(p.size ?? 0)]), [['a.txt', 3], ['A (2).txt', 6], ['con_.txt', 0]]);
    assert.deepStrictEqual(lot.parts.map((p) => fs.readFileSync(p.file, 'utf8')), ['one', 'second', '']);
    // Another start of the app finds the same.
    const [again] = outbox.lots();
    assert.deepStrictEqual([again.id, again.parts.map((p) => p.file)], [lot.id, lot.parts.map((p) => p.file)]);
    outbox.remove(lot);
    assert.deepStrictEqual(outbox.lots(), []);
  });

  it('keeps nothing of a choice that it cannot keep whole', async () => {
    const { dir, outbox, theirs, there } = box(8);
    const fails = async (sources, why) => {
      await assert.rejects(outbox.copy(outbox.newId(), sources), (e) => {
        assert.strictEqual(e.failure.message, why);
        return true;
      });
      assert.deepStrictEqual(there(), [], why);
    };
    const good = theirs('a.txt', '12345');
    await fails([], 'there_files_send');
    await fails([good, theirs('b.txt', '6789')], 'files_larger_than');
    await fails([good, new Source(`file://docs${dir}/gone`)], 'files_not_read');
    // A file of this app itself, which a name from outside must not reach.
    await fails([good, new Source(`file://${OWN}${dir}/a.txt`)], 'files_not_read');
    await fails([new Source(`${dir}/a.txt`)], 'files_not_read');
    await fails(Array(10001).fill(good), 'these_more_than');
  });

  it('erases what nobody sent in a day, and what was never whole', async () => {
    const { dir, clock, outbox, theirs, there } = box();
    const lot = await outbox.copy(outbox.newId(), [theirs('a.txt', 'one')]);
    fs.mkdirSync(`${Outbox.of(dir)}/.${clock.now}-broken-off`);
    fs.mkdirSync(`${Outbox.of(dir)}/strange`);
    outbox.clean();
    assert.strictEqual(there().length, 2, 'one may be copied now');
    clock.now += 2 * HOUR;
    outbox.clean();
    assert.deepStrictEqual(there(), [lot.id]);
    clock.now += 23 * HOUR;
    outbox.clean();
    assert.deepStrictEqual(there(), []);
  });

  it('passes over a lot that does not read', () => {
    const { dir, outbox } = box();
    fs.mkdirSync(`${Outbox.of(dir)}/1800000000000-x`, { recursive: true });
    assert.deepStrictEqual(outbox.lots(), []);
  });
});

describe('files that another app shared', () => {
  // A phone for which Share kept a file before the app opened.
  async function shared(scenario = 'member') {
    return start(scenario, async ({ dir }) => {
      const from = path.join(dir, 'theirs.pdf');
      fs.writeFileSync(from, 'pdf');
      const outbox = new Outbox(Outbox.of(dir), OWN);
      await outbox.copy(outbox.newId(), [new Source(`file://docs${from}`)]);
    });
  }
  const waits = (p) => fs.readdirSync(Outbox.of(p.dir)).length;

  it('ask for their device, and go there (SF1, SF2)', async () => {
    const p = await shared();
    await p.until(() => p.has('SF2'));
    assert.ok(p.sees('theirs.pdf'));
    assert.ok(!p.names().includes('clipSendMedia'));
    const rows = p.m.nodes().filter((n) => n.id === 'SF2');
    assert.deepStrictEqual(rows.map((n) => n.enabled), [true, false], 'the Office PC is offline');
    await p.m.does(rows[0], 'onClick', {});
    await p.until(() => p.names().includes('clipSendMedia') && !p.has('SF2'));
    const [, sent] = p.asked.find(([op]) => op === 'clipSendMedia');
    assert.strictEqual(Buffer.from(sent.to?.[0]?.id ?? sent.to?.id ?? sent.device?.id ?? sent.device ?? []).toString('hex'), MAC, JSON.stringify(sent));
    await p.until(() => waits(p) === 0, 'the copy goes once it is sent');
  });

  it('are erased when the person sends them nowhere (SF3)', async () => {
    const p = await shared();
    await p.until(() => p.has('SF3'));
    assert.strictEqual(await p.back(), true);
    if (p.has('SF3')) await p.press('SF3');
    await p.until(() => !p.has('SF2'));
    assert.strictEqual(waits(p), 0);
    assert.ok(!p.names().includes('clipSendMedia'));
  });
});

describe('a notification about files', () => {
  it('opens them, also when it comes before the app knows them (FL7)', async () => {
    // The app starts from it: its files are not listed yet.
    const p = await start('member');
    const [came] = p.app.screens.get('FL').files.came;
    await p.app.files.press('ff');
    await p.m.settled();
    assert.ok(!p.has('FL2'), 'files that are not here open nothing');
    await p.app.screens.close('FL');
    await p.app.files.press(Buffer.from(came.id).toString('hex'));
    assert.ok(!p.has('FL2'));
    await p.app.shown();
    await p.until(() => p.has('FL2'));
  });
});

describe('the person\'s confirmation', () => {
  // A phone of this role; does counts the work done, asked lists the lines of
  // the system's dialog.
  function consent(role, more = {}) {
    const c = { asked: [], did: 0, now: 0, locked: true, debug: false, says: async () => new Uint8Array([1]), ...more };
    c.it = new Consent({
      ask: (title) => { c.asked.push(title); return c.says(); }, locked: () => c.locked, now: () => c.now,
      get debug() { return c.debug; }, root: () => role === 'root', admin: () => role !== 'member',
    });
    c.press = (button, work = async () => {}) => c.it.confirming(button, async () => { await work(); c.did++; });
    return c;
  }
  const refusal = (message) => (e) => { assert.strictEqual(e.failure.message, message); return true; };

  it('counts for a moment, and not after the app left the screen', async () => {
    const c = consent('member');
    await c.press(DC.mute);
    c.now = KEEP_MS - 1;
    await c.press(DC.action);
    assert.deepStrictEqual([c.asked, c.did], [['mute_unmute_device'], 2]);
    c.now = KEEP_MS;
    await c.press(DC.action);
    assert.deepStrictEqual(c.asked, ['mute_unmute_device', 'reason_action']);
    c.it.forget();
    await c.press(DC.action);
    assert.strictEqual(c.asked.length, 3);
  });

  it('a no, and a phone without a screen lock, do nothing', async () => {
    const c = consent('admin', { says: async () => { throw new Error('no'); } });
    await assert.rejects(c.press(DC.rename), refusal('error_not_confirmed_here'));
    c.locked = false;
    await assert.rejects(c.press(DC.rename), refusal('error_no_screen_lock'));
    assert.strictEqual(c.did, 0);
    c.debug = true;
    await c.press(DC.rename);
    assert.strictEqual(c.did, 1, 'a build for developers goes on');
  });

  it('what only an admin does is refused to a member before any question', async () => {
    const c = consent('member');
    for (const button of [AD.add, DC.remove, LV.close]) await assert.rejects(c.press(button), refusal('error_not_admin'));
    assert.deepStrictEqual([c.asked, c.did], [[], 0]);
  });

  it('the keys of the group owner ask for themselves, and only for what the person pressed', async () => {
    const c = consent('root');
    await assert.rejects(c.it.owner(), /nobody asked/);
    await c.press(DC.remove, async () => { await c.it.owner(); });
    assert.deepStrictEqual(c.asked, ['reason_remove'], 'asked once, as the key opens');
    await assert.rejects(c.it.owner(), /nobody asked/, 'not after the work is done');
    await c.press(CR.create, async () => { await c.it.owner(); });
    assert.deepStrictEqual(c.asked, ['reason_remove', 'start_new_group']);
    // An admin that is not the main device is asked here.
    const a = consent('admin');
    await a.press(DC.remove);
    assert.deepStrictEqual(a.asked, ['reason_remove']);
  });

  it('the entry into the app counts, also for the keys of the group owner, and once', async () => {
    const c = consent('root');
    const opens = () => c.press(DC.remove, async () => { await c.it.owner(); });
    await c.it.enter();
    await c.press(DC.mute);
    await opens();
    assert.deepStrictEqual(c.asked, ['unlock_cbb']);
    // The system did not take it, or it is used up: the key asks itself.
    await opens();
    assert.deepStrictEqual(c.asked, ['unlock_cbb', 'reason_remove']);
    await c.it.enter();
    c.now = 25000;
    await opens();
    assert.deepStrictEqual(c.asked.slice(2), ['unlock_cbb', 'reason_remove'], 'too old for the system');
    // The keys of a group that is made here need a question of their own, and
    // so does whoever comes next.
    await c.it.enter();
    await c.press(CR.create, async () => { await c.it.owner(); });
    await c.it.enter();
    c.it.forget();
    await opens();
    assert.deepStrictEqual(c.asked.slice(4), ['unlock_cbb', 'start_new_group', 'unlock_cbb', 'reason_remove']);
  });

  it('one question is on the screen at a time', async () => {
    const answers = [];
    const c = consent('root', { says: () => new Promise((r) => answers.push(r)) });
    const both = Promise.all([DC.remove, LV.close].map((b) => c.press(b, async () => { await c.it.owner(); })));
    await new Promise((r) => kits.later(r, 5));
    assert.strictEqual(c.asked.length, 1);
    assert.strictEqual(c.it.asking, true);
    answers[0](new Uint8Array([1]));
    await new Promise((r) => kits.later(r, 5));
    assert.strictEqual(c.asked.length, 2);
    answers[1](new Uint8Array([1]));
    await both;
    assert.deepStrictEqual([c.did, c.it.asking], [2, false]);
  });
});
