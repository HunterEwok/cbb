// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What the app's model (model/AppModel.ets) keeps and does beside the screens
// of the shared logic, and the pieces beside it: the start with what an
// earlier version or another moment left, the group's settings, the tiles, the
// notifications, a break of the engine and what Share kept. The whole app runs
// on the fake engine (whole.cjs); the walks over its screens are in
// walk.test.cjs.
'use strict';
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { afterEach, describe, it } = require('node:test');

const kits = require('./kits.cjs');
const { start, over, ME, MAC, OFFICE, GROUP } = require('./whole.cjs');
const { napi, out } = require('./shim.cjs');
const ets = path.join(out, 'entry/src/main/ets');
const { Membership } = require(path.join(ets, 'core/Membership.js'));
const { Shared } = require(path.join(ets, 'common/Share.js'));
const { queueShared, queuedShares, dropShare } = require(path.join(ets, 'model/ShareQueue.js'));
const { Events, seenOf, between } = require(path.join(ets, 'model/Events.js'));

const folder = () => fs.mkdtempSync(path.join(os.tmpdir(), 'cbb-app-'));
const asked = (p, op) => p.asked.filter((a) => a[0] === op).map((a) => a[1]);

afterEach(over);

describe('the app starts', () => {
  it('with no group: the engine is open and runs nothing', async () => {
    const p = await start('no_group');
    const a = p.app;
    assert.strictEqual(a.membership, undefined);
    assert.strictEqual(a.member.isOpen(), true);
    assert.strictEqual(a.member.running, false);
    assert.deepStrictEqual([a.isAdmin(), a.isRoot(), a.closes()], [false, false, false]);
    // There is nothing to change, and the engine is not asked.
    await a.setTtl(60000, undefined);
    assert.ok(a.failed);
    assert.deepStrictEqual(asked(p, 'groupLifetimes'), []);
  });

  it('tells the engine what the phone has: pushes, a reader for a YubiKey, and a screen for files', async () => {
    await start('no_group');
    // Without the second no device could send files here.
    assert.deepStrictEqual(napi.engineOpen.config.host, ['push', 'recovery.card', 'media.receive']);
    assert.deepStrictEqual([napi.engineOpen.config.os, napi.engineOpen.config.folderKey.length], ['harmonyos', 32]);
  });

  it('where the group of 0.6 was, and erases it', async () => {
    const p = await start('no_group', ({ dir }) => {
      fs.writeFileSync(path.join(dir, 'member.json'), JSON.stringify({ v: 1, member: { device: ME, group06: GROUP } }));
      fs.mkdirSync(path.join(dir, 'received'));
      fs.writeFileSync(path.join(dir, 'seal.key'), 'x');
    });
    assert.strictEqual(p.app.membership, undefined);
    assert.strictEqual(p.app.message, '');
    for (const gone of ['member.json', 'received', 'seal.key']) assert.ok(!fs.existsSync(path.join(p.dir, gone)), gone);
  });

  it('with a member.json that does not read, and says so', async () => {
    for (const [text, why] of [[JSON.stringify({ v: 99, member: { device: ME } }), /./], ['{', /member\.json: SyntaxError/]]) {
      const p = await start('no_group', ({ dir }) => fs.writeFileSync(path.join(dir, 'member.json'), text));
      assert.strictEqual(p.app.membership, undefined);
      assert.ok(p.app.failed);
      assert.match(p.app.message, /^The phone could not read its group/);
      assert.match(p.app.message, why);
      await over();
    }
  });

  it('in the group as the engine runs it, which member.json keeps', async () => {
    // The phone became the main device while the app was not here.
    const p = await start('root', ({ dir }) => Membership.of(ME, GROUP, false).save(dir));
    await p.until(() => p.app.isRoot());
    const kept = Membership.load(p.dir);
    assert.deepStrictEqual([kept.member.device, kept.member.group, kept.isRoot()], [ME, GROUP, true]);
    assert.strictEqual(p.app.closes(), true, 'leaving would close it for the others');
  });

  it('after the group was over for this phone, and says why', async () => {
    const p = await start('no_group', (phone) => {
      Membership.of(ME, GROUP, false).save(phone.dir);
      phone.answers = { engineStatus: () => ({ engineStatus: { group: '', why: [{ code: 'removed' }] } }) };
    });
    await p.until(() => p.has('create'));
    assert.strictEqual(p.app.membership, undefined);
    assert.ok(!fs.existsSync(path.join(p.dir, 'member.json')));
    assert.ok(!p.names().includes('groupLeave'), 'the engine erased it already');
    assert.strictEqual(p.app.member.over, 'removed');
    assert.ok(p.sees(p.from('core/Text').t('start_removed')));
    assert.ok(!p.app.failed, p.app.message);
  });
});

describe('the app in its group', () => {
  it('goes to Start once another device removes this one', async () => {
    const p = await start('member');
    assert.ok(p.has('home'));
    p.answers = { engineStatus: () => ({ engineStatus: { group: '', why: [{ code: 'group_closed' }] } }) };
    globalThis.cbbScenario = 'no_group';
    p.app.member.event(new p.V1.Event({ stateChanged: { epoch: 9, revision: 1 } }));
    await p.until(() => p.has('create'));
    assert.strictEqual(p.app.member.over, 'group_closed');
    assert.ok(!fs.existsSync(path.join(p.dir, 'member.json')));
    assert.ok(p.app.member.isOpen(), 'ready for the next group');
  });

  it('changes the settings of the group on the main device, asking once', async () => {
    const p = await start('root');
    const a = p.app;
    await a.setKeyLevel('proven');
    await a.setKeyLevel('hardware');
    assert.deepStrictEqual(asked(p, 'groupKeyLevel').map((r) => r.level), [p.V1.KeyLevel.KEY_PROVEN, p.V1.KeyLevel.KEY_HARDWARE]);
    await a.setAdminsAlone(true);
    assert.deepStrictEqual(asked(p, 'adminsAlone').map((r) => r.on), [true]);
    await a.setTtl(120000, undefined);
    await p.until(() => a.member.ttlMs === 120000);
    assert.ok(!a.failed, a.message);
    // The keys of the owner ask as they sign; the app does not ask before.
    assert.deepStrictEqual(kits.person.asked, []);
    await a.setTtl(undefined, 1000);
    assert.ok(a.failed);
    assert.match(a.message, /A secret lives from 5 seconds to 1 minute/);
  });

  it('leaves them alone on a member', async () => {
    const p = await start('member');
    await p.app.setKeyLevel('proven');
    assert.match(p.app.message, new RegExp(p.from('core/Text').t('error_not_admin')));
    assert.deepStrictEqual(asked(p, 'groupKeyLevel'), []);
  });

  it('sends no second change while one runs', async () => {
    const p = await start('root');
    let release;
    p.answers = { groupKeyLevel: () => new Promise((r) => { release = () => r({ groupKeyLevel: {} }); }) };
    const first = p.app.setKeyLevel('proven');
    await p.until(() => release !== undefined);
    await p.app.setTtl(60000, undefined);
    await p.app.filesDone(p.context, {}, 'FL2');
    assert.deepStrictEqual(asked(p, 'groupLifetimes'), []);
    release();
    await first;
    assert.strictEqual(p.app.busy, false);
  });

  it('how large files may be', async () => {
    const p = await start('member');
    const now = (await p.app.limits()).ok;
    assert.ok(now.maxReceive > 0 || now.maxCopy > 0, JSON.stringify(now));
    p.answers = { settingsGet: () => ({ error: { code: 'settings/x', message: 'No.' } }) };
    assert.strictEqual((await p.app.limits()).failure.code, 'settings/x');
  });

  it('a message goes once sync over the internet stands otherwise', async () => {
    const p = await start('member');
    const { member } = p.app;
    p.app.say('Copied.');
    member.onState();
    member.onState();
    assert.strictEqual(p.app.message, 'Copied.');
    member.awayOn = true;
    member.onState();
    assert.strictEqual(p.app.message, '');
  });

  it('a break of the engine shows and is filed', async () => {
    const p = await start('member');
    p.app.member.onPanic('at core.rs:1');
    assert.ok(p.app.failed);
    assert.match(p.app.message, /\n\nat core\.rs:1/);
    await p.until(() => p.names().includes('engineBugReport'));
    const [report] = asked(p, 'engineBugReport');
    assert.strictEqual(report.kind, 'panic');
    assert.deepStrictEqual(report.names, p.app.member.devices.map((d) => d.name), 'for the engine to take out of the report');
    // In debug mode the app asks nothing.
    assert.strictEqual(p.app.bugs.asking, false);
  });

  it('a defect of the logic closes its screens, is said, and Home is there again', async () => {
    const p = await start('member');
    await p.app.broke(new (p.from('core/Errors').Failure)('x', 'page.rs:1'));
    await p.until(() => p.app.screens.get('HM') !== undefined);
    assert.ok(p.app.failed);
    assert.match(p.app.message, /page\.rs:1/);
    assert.ok(p.has('home') && p.has('FL1'));
  });

  it('notifies of the group\'s changes that it saw, and of files', async () => {
    const p = await start('root');
    const { events, member } = p.app;
    // The first look only remembers.
    assert.deepStrictEqual(events.recent, []);
    await member.req({ adminsMake: { device: Buffer.from(OFFICE, 'hex') } }, 'the test');
    await p.until(() => events.recent.length === 1);
    assert.match(events.recent[0], /Office PC/);
    await p.until(() => kits.notes.posted.length === 1);
    events.setOn('devices', false);
    await member.req({ membersRemove: { device: Buffer.from(OFFICE, 'hex') } }, 'the test');
    await p.until(() => events.recent.length === 2);
    assert.strictEqual(kits.notes.posted.length, 1);
    // What came is told of only while the app is away.
    member.onSaved(1);
    member.setForeground(false);
    member.onSaved(1);
    member.onSaved(3);
    await p.until(() => kits.notes.posted.length === 3);
    assert.match(kits.notes.posted[2], /3/);
  });

  it('saves the images of the group\'s copy where the person picks', async () => {
    const p = await start('member');
    const downloads = path.join(p.dir, 'Download');
    const came = path.join(p.dir, 'received', '1');
    fs.mkdirSync(downloads);
    fs.mkdirSync(came, { recursive: true });
    fs.writeFileSync(path.join(came, 'sea.png'), 'sea');
    p.app.member.received = came;
    await p.press('save');
    await p.until(() => kits.picks.asked.length === 1 && !p.app.busy);
    assert.deepStrictEqual(fs.readdirSync(downloads), [], 'the person picked nothing');
    kits.picks.saves = [`file://docs${downloads}`];
    await p.press('save');
    await p.until(() => fs.existsSync(path.join(downloads, 'sea.png')));
    assert.ok(!p.app.failed, p.app.message);
  });

  it('the tiles in the member\'s order, and an arrangement that the engine refuses', async () => {
    const p = await start('member');
    const a = p.app;
    assert.deepStrictEqual(a.arranged(a.member.devices).map((t) => t.device.name), ['Mate', 'Mac', 'Office PC']);
    assert.strictEqual(a.hasArrangement(), false);
    a.member.view = { tiles: [{ collection: { id: 'c', name: 'Home', devices: [{ id: MAC, name: '' }] } }, {}], custom: true };
    const c = a.arranged(a.member.devices);
    assert.deepStrictEqual([c.length, c[0].kind, c[0].devices[0].name], [1, 'collection', 'Mac']);
    assert.strictEqual(a.hasArrangement(), true);
    a.member.viewed = false;
    assert.strictEqual(a.arranged(a.member.devices).length, 3, 'the group\'s order, so the devices still show');
    const before = a.arrangement;
    assert.strictEqual(await a.arrange({ op: 'reset' }), false);
    assert.ok(a.failed);
    assert.strictEqual(a.arrangement, before + 1);
  });

  it('the settings that the app keeps', async () => {
    const p = await start('member');
    const a = p.app;
    a.setAdvanced(true);
    a.setDeviceList(true);
    a.setWideLayout('list');
    assert.strictEqual(a.tipClosed('tip_x'), false);
    a.closeTip('tip_x');
    a.setErrorDetails(false);
    assert.strictEqual(a.errorDetails, true, 'a debug build shows the details whatever the setting');
    const { values } = p.prefs;
    await over();
    const again = await start('member', (phone) => values.forEach((v, k) => phone.prefs.values.set(k, v)));
    const b = again.app;
    assert.notStrictEqual(a, b);
    assert.deepStrictEqual([b.advanced, b.deviceList, b.wideLayout, b.tipClosed('tip_x'), b.tipClosed('tip_y')], [true, true, 'list', true, false]);
  });
});

describe('what Share kept', () => {
  const text = (words) => Object.assign(new Shared(), { text: words });

  it('goes to the group once it runs', async () => {
    const p = await start('member', ({ dir }) => {
      assert.strictEqual(queueShared(dir, text('shared text')), undefined);
      assert.strictEqual(queuedShares(dir).length, 1);
    });
    assert.deepStrictEqual(asked(p, 'clipSend').map((r) => [r.text, r.secret === true]), [['shared text', false]]);
    assert.strictEqual(queuedShares(p.dir).length, 0);
  });

  it('waits when it does not go', async () => {
    const p = await start('member', (phone) => {
      queueShared(phone.dir, text('later'));
      phone.answers = { clipSend: () => ({ error: { code: 'clip/x', message: 'No.' } }) };
    });
    assert.strictEqual(queuedShares(p.dir).length, 1);
    p.answers = {};
    await p.app.shown();
    assert.strictEqual(queuedShares(p.dir).length, 0);
  });

  it('is nothing without a group or a text, and one cut short goes', () => {
    const dir = folder();
    assert.match(queueShared(dir, text('x')).message, /^share_no_group/);
    Membership.of(ME, GROUP, false).save(dir);
    assert.match(queueShared(dir, new Shared()).message, /^error_share_nothing/);
    // A text that cannot be written: nothing kept.
    fs.writeFileSync(path.join(dir, 'share-queue'), '');
    assert.match(queueShared(dir, text('x')).message, /^share_failed/);
    fs.rmSync(path.join(dir, 'share-queue'));
    assert.strictEqual(queuedShares(dir).length, 0);
    fs.mkdirSync(path.join(dir, 'share-queue', '1-cut'), { recursive: true });
    fs.mkdirSync(path.join(dir, 'share-queue', '2-bad'), { recursive: true });
    fs.writeFileSync(path.join(dir, 'share-queue', '2-bad', 'item.json'), '{');
    assert.strictEqual(queuedShares(dir).length, 0);
    assert.deepStrictEqual(fs.readdirSync(path.join(dir, 'share-queue')), []);
    // The group of 0.6 is none; one that does not read says so.
    const old = folder();
    fs.writeFileSync(path.join(old, 'member.json'), JSON.stringify({ v: 1, member: { device: ME } }));
    assert.match(queueShared(old, text('x')).message, /^share_no_group/);
    fs.writeFileSync(path.join(old, 'member.json'), '{');
    assert.match(queueShared(old, text('x')).message, /^The phone could not read its group/);
    dropShare({ dir: path.join(dir, 'nothing') });
  });
});

describe('the notifications of the group', () => {
  it('the events between two looks', () => {
    const seen = seenOf([{ id: ME, name: 'Phone', self: true }, { id: 'a', name: 'B' }, { id: 'a', name: 'dup' }, { id: '', name: 'none' }, { id: 'c', name: 'A', admin: true }]);
    assert.deepStrictEqual([...seen.keys()], ['a', 'c']);
    const old = new Map([['a', { name: 'B', admin: false, root: false }], ['c', { name: 'A', admin: false, root: false }], ['d', { name: 'D', admin: false, root: false }]]);
    const now = new Map([['a', { name: 'B', admin: false, root: true }], ['c', { name: 'A', admin: true, root: false }], ['e', { name: 'C', admin: false, root: false }]]);
    assert.deepStrictEqual(between(old, now).map((e) => [e.kind, e.text]), [
      ['admins', 'event_admin'],
      ['takeover', 'event_takeover'],
      ['devices', 'event_joined'],
      ['devices', 'event_removed'],
    ]);
  });

  it('their switches and what they keep', async () => {
    const e = new Events();
    assert.strictEqual(e.isOn('devices'), true);
    e.observe([{ id: 'a', name: 'A' }]);
    e.setOn('devices', false);
    e.forget();
    const p = kits.prefs();
    e.init(p);
    e.observe([]);
    e.observe([{ id: 'a', name: 'A' }]);
    assert.deepStrictEqual(e.recent, []);
    // The same devices again tell nothing; a stored list that does not read
    // is only remembered anew.
    e.observe([{ id: 'a', name: 'A' }]);
    p.putSync('events_seen', '{');
    e.observe([{ id: 'a', name: 'A' }, { id: 'b', name: 'B' }]);
    assert.deepStrictEqual(e.recent, []);
    e.observe([{ id: 'a', name: 'A' }]);
    assert.deepStrictEqual(e.recent, ['event_removed']);
    kits.notes.fails = new Error('off');
    e.post('x');
    await new Promise((r) => kits.later(r, 5));
    e.forget();
    assert.strictEqual(p.values.has('events_seen'), false);
  });
});
