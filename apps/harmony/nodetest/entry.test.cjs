// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The entry to the app (model/Entry.ets, ST8): when it asks the person, and
// when the lock goes, as Android's EntryTest has it. walk.test.cjs tries it
// on the whole app.
'use strict';
const assert = require('node:assert');
const path = require('node:path');
const { afterEach, beforeEach, describe, it } = require('node:test');

const kits = require('./kits.cjs');
const { out } = require('./shim.cjs');
const { Entry, uptime } = require(path.join(out, 'entry/src/main/ets/model/Entry.js'));

describe('the entry into the app (ST8)', () => {
  let entry, asks, questions, person, entered;
  beforeEach(() => {
    [asks, questions, entered] = [true, 0, 0];
    entry = new Entry();
    entry.init({
      asks: () => asks, now: uptime, entered: () => { entered++; },
      ask: () => { questions++; return new Promise((yes, no) => { person = { yes, no }; }); },
    });
  });
  afterEach(() => kits.reset());

  const at = (now, what) => { kits.uptime.now = now; return what(); };
  const comes = (now) => at(now, () => { entry.comes(); entry.asksFirst(); });
  const left = (now) => at(now, () => entry.left());
  const rest = () => new Promise((r) => kits.later(r, 1));
  const confirms = () => { person.yes(); return rest(); };
  const cancels = () => { person.no(new Error('no')); return rest(); };

  it('the lock goes once the person confirmed, and comes back with the app', async () => {
    comes(0);
    assert.deepStrictEqual([entry.locked, questions, entered], [true, 1, 0]);
    // The system's question may cover the app.
    left(1);
    at(2, () => entry.comes());
    await confirms();
    assert.deepStrictEqual([entry.locked, entered], [false, 1]);
    left(10);
    comes(20);
    assert.deepStrictEqual([entry.locked, questions, entered], [true, 2, 1]);
  });

  it('after a cancel only Unlock asks again', async () => {
    comes(0);
    await cancels();
    assert.ok(entry.locked);
    entry.asksFirst();
    assert.deepStrictEqual([questions, entered], [1, 0]);
    entry.enter();
    entry.enter();
    assert.strictEqual(questions, 2);
    await confirms();
    assert.ok(!entry.locked);
  });

  it('a phone with nothing to ask with opens at once', () => {
    asks = false;
    comes(0);
    assert.deepStrictEqual([entry.locked, questions], [false, 0]);
  });

  it('who chose files for the app entered already', async () => {
    comes(0);
    await confirms();
    let chosen;
    const choice = () => entry.errand(() => new Promise((r) => { chosen = r; }));
    // The files come before the app does, or after it.
    for (const late of [false, true]) {
      const c = choice();
      left(1000);
      if (!late) chosen('a');
      await rest();
      comes(60000);
      assert.ok(!entry.locked);
      if (late) chosen('a');
      assert.strictEqual(await c, 'a');
    }
    // Not for as long as they like.
    choice();
    left(70000);
    comes(300000);
    assert.ok(entry.locked);
    await confirms();
    // Nor after a choice that never covered the app, or that did not work.
    const c = choice();
    chosen('a');
    await c;
    await assert.rejects(entry.errand(async () => { throw new Error('no'); }));
    left(300100);
    comes(300200);
    assert.ok(entry.locked);
    await cancels();
    // Nor for one who never entered.
    choice();
    left(300300);
    comes(300400);
    assert.ok(entry.locked);
  });
});
