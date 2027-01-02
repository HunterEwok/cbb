// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// How the phone is woken while the app is closed (model/Push.ets): the switch in
// the settings, Push Kit's token on its way to the engine, and the end of both.
// Push Kit is a stand-in (kits.cjs).
'use strict';
const assert = require('node:assert');
const { afterEach, describe, it } = require('node:test');

const kits = require('./kits.cjs');
const { start, over } = require('./whole.cjs');

const { notes, pushKit } = kits;

afterEach(over);

// What the engine was told of the push: the token and the language, or null.
const told = (p) => p.asked.filter(([op]) => op === 'hostPush').map(([, q]) => (q.huawei ? [q.huawei.token, q.huawei.language] : null));
const TOKEN = ['a-token', 'en'];
const PROBLEM = 'Notifications while the app is closed could not be set up.';

// A phone in a group whose settings are open; on says that the person turned the
// push on before.
async function settings(on, before) {
  const p = await start('member', (phone) => {
    phone.answers = { hostPush: () => ({}) };
    if (on) phone.prefs.putSync('push_on', true);
    before?.(phone);
  });
  await p.until(() => told(p).length === 1, 'the engine hears of the push as it starts');
  await p.menu('menu', 'Settings');
  await p.until(() => p.can('push'));
  return p;
}

describe('the push', () => {
  it('is off until the person turns it on, and then the engine has the token', async () => {
    const p = await settings(false);
    assert.deepStrictEqual([told(p), pushKit.asked, p.app.push.on], [[null], 0, false]);
    assert.deepStrictEqual(p.asked.find(([op]) => op === 'hostAbilities')[1].pushAllowed, true);
    await p.m.does('push', 'onChange', true);
    await p.until(() => p.app.push.on && !p.app.push.busy);
    assert.deepStrictEqual([told(p), notes.asked, p.app.push.problem], [[null, TOKEN], 0, '']);
    await p.m.does('push', 'onChange', false);
    await p.until(() => told(p).length === 3);
    assert.deepStrictEqual([told(p)[2], p.app.push.on, p.prefs.values.get('push_on')], [null, false, false]);
  });

  it('tells the token again at each start', async () => {
    const p = await settings(true);
    assert.deepStrictEqual([told(p), p.app.push.on], [[TOKEN], true]);
    // The app comes back: nothing changed, and what a push was for it takes by itself.
    p.app.hidden();
    await p.app.front();
    await p.until(() => notes.cancelled.length === 2);
    assert.deepStrictEqual([told(p).length, notes.cancelled], [1, [1000000, 1000000]]);
  });

  it('asks whether the app may notify, and stays off after a no', async () => {
    const p = await settings(false, () => { Object.assign(notes, { allowed: false, says: false }); });
    await p.m.does('push', 'onChange', true);
    await p.until(() => p.app.push.problem.length > 0);
    assert.match(p.app.push.problem, /^Notifications of CBB are turned off in the phone's settings\. Turn them on there first\.\n\nError 1600004: /);
    assert.ok(p.sees('Notifications of CBB are turned off'));
    assert.deepStrictEqual([p.app.push.on, told(p), p.prefs.values.get('push_on')], [false, [null], undefined]);
    notes.says = true;
    await p.m.does('push', 'onChange', true);
    await p.until(() => p.app.push.on);
    assert.deepStrictEqual([told(p), notes.asked, p.app.push.problem], [[null, TOKEN], 2, '']);
    // The person takes the word back in the system's settings, and comes back.
    notes.allowed = false;
    p.app.hidden();
    await p.app.front();
    await p.until(() => told(p).length === 3);
    assert.deepStrictEqual([told(p)[2], p.app.push.on], [null, false]);
  });

  it('says why Push Kit gives none or the service takes none, and tries again', async () => {
    const p = await settings(false);
    pushKit.fails = Object.assign(new Error('Cross-location application is not allowed.'), { code: 1000900013 });
    await p.m.does('push', 'onChange', true);
    await p.until(() => p.app.push.problem.length > 0);
    assert.strictEqual(p.app.push.problem, `${PROBLEM}\n\nError 1000900013: Cross-location application is not allowed.`);
    assert.deepStrictEqual(told(p), [null, null], 'nobody may wake this phone');
    pushKit.fails = null;
    p.answers.hostPush = () => ({ error: { code: 'wake/no_way', kind: 3, message: 'No way.', details: 'Huawei has no key' } });
    p.app.hidden();
    await p.app.front();
    await p.until(() => p.app.push.problem.includes('wake/no_way'));
    assert.ok(p.app.push.problem.startsWith(PROBLEM) && p.app.push.problem.includes('Huawei has no key'), p.app.push.problem);
    p.answers.hostPush = () => ({});
    p.app.hidden();
    await p.app.front();
    await p.until(() => p.app.push.problem === '');
    assert.deepStrictEqual(told(p).at(-1), TOKEN);
  });

  it('leaves with the group: the next group is told a token only after the old one went', async () => {
    const p = await settings(true);
    let gone;
    pushKit.going = new Promise((r) => { gone = r; });
    const left = p.app.push.left();
    const opened = p.app.push.opened();
    await p.until(() => pushKit.deleting === 1);
    assert.deepStrictEqual([p.app.push.on, p.prefs.values.get('push_owed'), told(p)], [false, true, [TOKEN]]);
    gone();
    await left;
    assert.deepStrictEqual([pushKit.deleted, p.prefs.values.get('push_owed')], [1, false]);
    await opened;
    assert.deepStrictEqual([told(p), pushKit.deleted], [[TOKEN, TOKEN], 1]);
  });

  it('leaves with the group: Push Kit forgets the token, at the next start if not now', async () => {
    const p = await settings(true);
    pushKit.keeps = new Error('no network');
    await p.app.push.left();
    assert.deepStrictEqual([p.app.push.on, p.app.push.problem, p.prefs.values.get('push_owed')], [false, '', true]);
    const { Push } = p.from('model/Push');
    pushKit.keeps = null;
    new Push().init(p.prefs, async () => undefined);
    await p.until(() => pushKit.deleted === 1);
    assert.strictEqual(p.prefs.values.get('push_owed'), false);
    // The person's word holds for the next group.
    await p.app.push.opened();
    assert.deepStrictEqual([told(p), p.app.push.on], [[TOKEN, TOKEN], true]);
  });
});
