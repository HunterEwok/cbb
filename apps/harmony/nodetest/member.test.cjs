// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone's model of its group (model/Member.ets), under Node with
// shim.cjs (run.sh): on the core's fake engine (docs/api.md, "The fake
// engine": no_group, member, root), and on a scripted engine for the
// answers the fake never gives; with stand-ins for the pasteboard, the
// files, images, hashes and HTTP (kits.cjs). What each test expects comes from the
// fake engine's scenarios as docs/api.md describes them and from the
// model's own comments, which say what the pages rely on.
'use strict';
const assert = require('node:assert');
const crypto = require('node:crypto');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { describe, it, afterEach } = require('node:test');

const { later, pasteData, board, pasteboard, images, fileIo, web, net, reset, until } = require('./kits.cjs');

const { out } = require('./shim.cjs');
const ets = path.join(out, 'entry/src/main/ets');
const M = require(path.join(ets, 'model/Member.js'));
const { Member, Leaving, Left } = M;
const { cbb } = require(path.join(ets, 'api/cbb.js'));
const { Result } = require(path.join(ets, 'core/Core.js'));
const { Errors, Failure } = require(path.join(ets, 'core/Errors.js'));
const { hex } = require(path.join(ets, 'core/Engine.js'));

const V1 = cbb.api.v1;
const MAC = '02'.repeat(16);
const OFFICE = '03'.repeat(16);
const ME = '01'.repeat(16);

function folder() {
  return fs.mkdtempSync(path.join(os.tmpdir(), 'cbb-member-'));
}

const open = [];
// A Member on the fake engine of scenario, opened as the phone "Phone".
async function opened(scenario) {
  globalThis.cbbScenario = scenario;
  const m = new Member();
  open.push(m);
  await m.open(folder(), 'Phone');
  return m;
}

afterEach(async () => {
  while (open.length > 0) await open.pop().stop();
  reset();
});

// An engine that answers each operation as the test says: answers maps an
// operation's name to a function of its request giving a Response's fields
// or a Failure, or a promise of either; anything else is unavailable. calls lists what was asked.
function scripted(answers) {
  const calls = [];
  const e = {
    calls,
    call: async (request, what) => {
      const op = Object.keys(request).find((k) => request[k] !== undefined && k !== 'api' && k !== 'id');
      calls.push(op);
      const a = answers[op];
      if (a === undefined) return Result.failed(new Failure('unavailable', `${what}: engine/unavailable`, 'engine/unavailable'));
      const r = await a(request[op]);
      if (r instanceof Failure) return Result.failed(r);
      return Result.of(V1.Response.create(r));
    },
    close: async () => {},
  };
  return e;
}

// A Member running a group on a scripted engine.
function onScript(answers, fields = {}) {
  const m = new Member();
  const e = scripted(answers);
  m.engine = e;
  m.running = true;
  Object.assign(m, fields);
  return { m, e };
}

const refused = (code, details = '') => new Failure(`refused ${code}`, `x: ${code}`, code, details);

describe('the phone in the fake group', () => {
  it('opens a member of a group the Mac holds, with the Office PC offline', async () => {
    const m = await opened('member');
    assert.strictEqual(m.isOpen(), true);
    assert.strictEqual(m.running, true);
    assert.strictEqual(m.error, '');
    assert.strictEqual(m.role, 'member');
    assert.strictEqual(m.group, '7f3a 91c2 0b44 e8d1');
    assert.strictEqual(m.me, ME);
    assert.deepStrictEqual(m.peers, ['Mac']);
    assert.deepStrictEqual(m.devices.map((d) => d.name), ['Phone', 'Mac', 'Office PC']);
    const mac = m.devices.find((d) => d.id === MAC);
    assert.strictEqual(mac.root, true);
    assert.strictEqual(mac.keys, 'hardware');
    assert.strictEqual(m.devices.find((d) => d.self).role, 'phone');
    assert.strictEqual(m.nameOf(MAC), 'Mac');
    assert.strictEqual(m.nameOf('ff'), 'ff');
    // Tiles: the other two devices, one online.
    assert.strictEqual(m.viewed, true);
    assert.deepStrictEqual(m.view.tiles.map((t) => t.device.name), ['Mac', 'Office PC']);
    assert.strictEqual(m.view.online, 1);
    assert.strictEqual(m.view.others, 2);
    // The group's lifetimes: 5 minutes, a secret 1 minute.
    assert.strictEqual(m.ttlMs, 300000);
    assert.strictEqual(m.secretTtlMs, 60000);
    assert.strictEqual(m.keyLevel, 'hardware');
    assert.strictEqual(m.awayOn, false);
    assert.strictEqual(m.awayStatus, 'off');
    // A member mutes another device that is online, and changes nothing of
    // the group.
    assert.deepStrictEqual(m.devices.find((d) => d.self).may, []);
    assert.deepStrictEqual(mac.may, ['mute', 'actions', 'send_files']);
    await m.open(folder(), 'Again');
    assert.strictEqual(m.devices[0].name, 'Phone');
  });

  it('opens a new phone in no group, which runs nothing', async () => {
    const m = await opened('no_group');
    assert.strictEqual(m.isOpen(), true);
    assert.strictEqual(m.running, false);
    assert.deepStrictEqual(m.devices, []);
    assert.strictEqual(await m.sendPasteboard(), false);
    assert.strictEqual(await m.sendDropped('text', 0), false);
    const left = await m.leave(Leaving.LEAVE);
    assert.ok(left instanceof Left);
    assert.strictEqual(left.failure, undefined);
    const paste = await m.copyForPaste(['a'], ['text/plain']);
    assert.strictEqual(paste.failure.message, 'error_not_running');
    assert.strictEqual((await m.arrange({ op: 'reset' })).message, 'error_not_running');
  });

  it('the root holds the group with an admin Mac', async () => {
    const m = await opened('root');
    assert.strictEqual(m.role, 'root');
    const mac = m.devices.find((d) => d.id === MAC);
    assert.strictEqual(mac.admin, true);
    // The root may take the Mac's admin rights back, never make it admin again.
    assert.ok(mac.may.includes('take_admin'));
    assert.ok(!mac.may.includes('make_admin'));
    const office = m.devices.find((d) => d.id === OFFICE);
    assert.ok(office.may.includes('make_admin'));
    assert.ok(office.may.includes('remove'));
  });

  it('an admin change is read again after it', async () => {
    const m = await opened('root');
    const changed = [];
    m.onDevices = (d) => changed.push(d.length);
    const r = await m.manage({ adminsMake: { device: Buffer.from(OFFICE, 'hex') } }, 'make admin');
    assert.strictEqual(r.failure, undefined);
    await until(() => m.devices.find((d) => d.id === OFFICE).admin === true);
    assert.ok(changed.length >= 1);
    const removed = await m.manage({ membersRemove: { device: Buffer.from(OFFICE, 'hex') } }, 'remove');
    assert.strictEqual(removed.failure, undefined);
    await until(() => m.devices.length === 2);
    assert.deepStrictEqual(m.devices.map((d) => d.name), ['Phone', 'Mac']);
    // The main device cannot remove itself.
    const self = await m.manage({ membersRemove: { device: Buffer.from(ME, 'hex') } }, 'remove');
    assert.strictEqual(self.failure.code, 'devices/self');
  });

  it('the root closes the group for the others, stays in it and leaves later', async () => {
    const m = await opened('root');
    const alone = await m.leave(Leaving.LEAVE);
    assert.strictEqual(alone.failure.code, 'group/root_leaves');
    assert.deepStrictEqual(alone.others, ['Mac', 'Office PC']);
    assert.strictEqual(m.running, true);
    assert.strictEqual(m.groupClosed(), false);
    const closed = await m.leave(Leaving.CLOSE);
    assert.strictEqual(closed.failure, undefined);
    assert.strictEqual(closed.closed, true);
    assert.strictEqual(m.running, true);
    await until(() => m.groupClosed());
    assert.strictEqual(m.devices.length, 3);
    const refused = await m.manage({ membersRemove: { device: Buffer.from(OFFICE, 'hex') } }, 'remove');
    assert.strictEqual(refused.failure.code, 'group/closed');
    const left = await m.leave(Leaving.LEAVE);
    assert.strictEqual(left.failure, undefined);
    assert.strictEqual(left.closed, false);
    assert.strictEqual(m.groupClosed(), false);
    assert.strictEqual(m.isOpen(), false);
    assert.strictEqual(m.running, false);
    assert.deepStrictEqual(m.devices, []);
  });

  it('the root whose key for closing is gone leaves the group to the others, and only it', async () => {
    const m = await opened('root_key_lost');
    const unclosed = await m.leave(Leaving.CLOSE);
    assert.strictEqual(unclosed.failure.code, 'records/key_lost');
    assert.strictEqual(unclosed.keysGone, true);
    const alone = await m.leave(Leaving.LEAVE);
    assert.strictEqual(alone.failure.code, 'group/root_leaves');
    assert.strictEqual(alone.keysGone, false);
    assert.strictEqual(m.running, true);
    const left = await m.leave(Leaving.WITHOUT_CLOSING);
    assert.strictEqual(left.failure, undefined);
    assert.strictEqual(left.closed, false);
    assert.strictEqual(m.running, false);
    const keyed = await opened('root');
    const refused = await keyed.leave(Leaving.WITHOUT_CLOSING);
    assert.strictEqual(refused.failure.code, 'group/root_leaves');
    assert.strictEqual(refused.keysGone, false);
    assert.strictEqual(keyed.running, true);
  });

  it('a member leaves alone', async () => {
    const m = await opened('member');
    const left = await m.leave(Leaving.LEAVE);
    assert.strictEqual(left.failure, undefined);
    assert.deepStrictEqual(left.others, []);
    assert.strictEqual(m.running, false);
  });

  it('the button takes the copy waiting, once', async () => {
    const m = await opened('member');
    m.setForeground(true);
    // An empty pasteboard only takes.
    assert.strictEqual(await m.sendPasteboard(), false);
    assert.strictEqual(board.data.getPrimaryText(), 'Hello from the Mac');
    assert.strictEqual(m.last, 'Hello from the Mac');
    // What the app wrote itself never goes out again.
    assert.strictEqual(await m.sendPasteboard(), false);
    m.setForeground(false);
  });

  it('the button sends what the pasteboard holds and the app did not write', async () => {
    const m = await opened('member');
    board.data = pasteData('text/plain', 'from the phone');
    board.listeners.forEach((f) => f());
    // The fake answers sends: false, so the button only takes the Mac's copy.
    assert.strictEqual(await m.sendPasteboard(), false);
    assert.strictEqual(board.data.getPrimaryText(), 'Hello from the Mac');
  });

  it('sends a dropped text and a secret, and no files', async () => {
    const m = await opened('member');
    assert.strictEqual(await m.sendDropped('dropped text', 0), true);
    assert.strictEqual(m.last, 'dropped text');
    assert.strictEqual(await m.sendDropped('hush', 0, true), true);
    assert.strictEqual(m.last, 'last_secret');
    assert.strictEqual(await m.sendDropped('', 0), false);
    const dir = folder();
    const a = path.join(dir, 'a.txt');
    fs.writeFileSync(a, 'abc');
    // Files go to one device, from its page: none goes to the group, and the
    // text beside them does not either.
    assert.strictEqual(m.error, '');
    assert.strictEqual(await m.sendDropped('beside a file', 1), false);
    assert.match(m.error, /^error_media_one_device/);
    assert.strictEqual(m.last, 'last_secret');
    const paste = await m.copyForPaste([a], ['text/plain']);
    assert.match(paste.ok, /^[0-9a-f]{64}$/);
  });

  it('turns sync off and on, and over the internet', async () => {
    const m = await opened('member');
    await m.pause(5);
    assert.strictEqual(m.paused, true);
    // The fake's clock stands at NOW_MS.
    assert.strictEqual(m.pausedUntil, 1800000000000 + 5 * 60000);
    await m.resume();
    assert.strictEqual(m.paused, false);
    assert.strictEqual(m.pausedUntil, 0);
    await m.pause(0);
    assert.strictEqual(m.paused, true);
    assert.strictEqual(m.pausedUntil, 0);
    await m.setAway(true);
    assert.strictEqual(m.awayOn, true);
    // The fake reaches its server at once.
    assert.strictEqual(m.awayStatus, 'connected');
    await m.setAway(false);
    assert.strictEqual(m.awayOn, false);
    assert.strictEqual(m.awayStatus, 'off');
  });

  it('arranges the tiles', async () => {
    const m = await opened('member');
    // The fake keeps no arrangement: unavailable.
    const f = await m.arrange({ op: 'move', item: { device: MAC } });
    assert.strictEqual(f.code, 'engine/unavailable');
    await m.dismissNotice('n1');
    assert.strictEqual(m.error, '');
    m.rootChangedFrom = 'Mac';
    await m.rootChangeSeen();
    assert.strictEqual(m.rootChangedFrom, '');
    await m.pollDevices();
    assert.deepStrictEqual(m.peers, ['Mac']);
  });

  it('follows an invitation to its end, and a declined one', async () => {
    const m = await opened('root');
    const states = [];
    const name = await m.openProcess({ invite: {} }, 'invite', (s) => states.push(s));
    assert.strictEqual(name.failure, undefined);
    assert.ok(states.length >= 1);
    // Code, connecting, then the person's confirm.
    let s = (await m.req({ processNext: { process: name.ok, version: states.at(-1).version } }, 'next')).ok.processState;
    s = (await m.req({ processNext: { process: name.ok, version: s.version } }, 'next')).ok.processState;
    while (states.at(-1).confirm === undefined || states.at(-1).confirm === null) await new Promise((r) => later(r, 5));
    assert.strictEqual(states.at(-1).confirm.name, 'Pixel');
    assert.strictEqual(await m.answer({ process: name.ok, version: states.at(-1).version, confirm: true }, 'confirm'), undefined);
    while (states.at(-1).done === undefined || states.at(-1).done === null) await new Promise((r) => later(r, 5));
    // The Pixel is in the group now.
    while (!m.devices.some((d) => d.name === 'Pixel')) await new Promise((r) => later(r, 5));
    const again = [];
    const other = await m.openProcess({ invite: {} }, 'invite', (st) => again.push(st));
    await m.closeProcess(other.ok);
    await m.closeProcess('');
    const stale = await m.answer({ process: other.ok, confirm: true }, 'confirm');
    assert.strictEqual(stale.code, 'process/unknown');
  });

  it('creates a group and runs it', async () => {
    const m = await opened('no_group');
    let group = 0;
    m.onGroup = () => group++;
    const states = [];
    const name = await m.openProcess({ createGroup: {} }, 'create', (s) => states.push(s));
    assert.strictEqual(name.failure, undefined);
    await m.req({ processNext: { process: name.ok, version: states.at(-1).version } }, 'next');
    while (states.at(-1).showRecovery === undefined || states.at(-1).showRecovery === null) await new Promise((r) => later(r, 5));
    await m.answer({ process: name.ok, saved: true }, 'saved');
    // onGroup comes last, once the phone has read its group.
    while (group === 0) await new Promise((r) => later(r, 5));
    assert.strictEqual(m.running, true);
    assert.strictEqual(m.role, 'root');
    assert.strictEqual(group, 1);
  });

  it('refuses a process the fake does not have', async () => {
    const m = await opened('member');
    const r = await m.openProcess({ admitRequest: {} }, 'admit', () => {});
    assert.strictEqual(r.failure.code, 'rights/not_root');
  });

  it('stops, and a stopped engine answers no request', async () => {
    const m = await opened('member');
    await m.stop();
    await m.stop();
    const r = await m.req({ engineStatus: {} }, 'status');
    assert.strictEqual(r.failure.message, 'error_not_running');
    m.setForeground(true);
    m.setForeground(false);
  });
});

const id = (h) => Buffer.from(h, 'hex');
const done = () => ({ done: {} });

describe('the phone on a scripted engine', () => {
  it('reads the group: offers, notices, mutes and why', async () => {
    const listed = [
      { id: id(ME), name: 'Phone', self: true, online: true, kind: V1.DeviceKind.PHONE },
      { id: id(MAC), name: 'Mac', displayName: 'Desk', online: true, standing: { muted: true }, key: V1.KeyLevel.KEY_PROVEN },
      { id: id(OFFICE), name: '', online: true, actions: ['make_admin'], kind: V1.DeviceKind.WATCH, key: V1.KeyLevel.KEY_FILES },
    ];
    const { m } = onScript({
      engineStatus: () => ({ engineStatus: { device: { id: id(ME) }, group: 'g', standing: { muted: true, mutedUntilMs: 9 } } }),
      devicesList: () => ({ devicesList: { devices: listed } }),
      devicesWhy: () => ({ devicesWhy: { why: [
        { code: 'muted', level: V1.Why.Level.STOP, untilMs: 5, device: { id: id(MAC) }, devices: [{ id: id(OFFICE) }, { name: 'Named' }], value: 'v', detail: 'd' },
        { code: 'w', level: V1.Why.Level.WARN, device: { id: id('09'.repeat(16)) } },
        { code: 'i' },
      ] } }),
      groupSnapshot: () => ({ groupSnapshot: { group: 'g2', role: V1.EngineHelloResult.Role.ADMIN, keyLevel: V1.KeyLevel.KEY_PROVEN, copyTtlMs: 120000, secretTtlMs: 30000 } }),
      devicesView: () => ({ devicesView: { tiles: [{ device: id(MAC) }, { collection: { id: 'c1', name: 'Home', devices: [id(OFFICE), id('0a'.repeat(16))] } }], online: 2, others: 2, custom: true } }),
      groupNotices: () => ({ groupNotices: { notices: [{ id: 'n', kind: 'k', args: { a: 'b' }, dismissable: true }] } }),
    });
    m.engine.keys = () => {};
    let changed = 0;
    m.onDevices = () => changed++;
    await m.pollDevices();
    assert.strictEqual(m.group, 'g2');
    assert.strictEqual(m.role, 'admin');
    assert.strictEqual(m.keyLevel, 'proven');
    assert.strictEqual(m.ttlMs, 120000);
    assert.strictEqual(m.secretTtlMs, 30000);
    assert.strictEqual(m.muted, true);
    assert.strictEqual(m.mutedUntil, 9);
    assert.deepStrictEqual(m.peers, ['Desk', '03030303']);
    assert.deepStrictEqual(m.devices.filter((d) => d.muted).map((d) => d.id), [MAC]);
    assert.deepStrictEqual(m.devices[2].may, ['make_admin']);
    assert.strictEqual(m.devices[1].name, 'Desk');
    assert.strictEqual(m.devices[1].keys, 'proven');
    assert.strictEqual(m.devices[2].role, 'watch');
    assert.strictEqual(m.devices[2].keys, 'file');
    assert.deepStrictEqual(m.notices, [{ id: 'n', kind: 'k', args: { a: 'b' }, dismissable: true }]);
    assert.deepStrictEqual(m.why[0], { code: 'muted', level: 'stop', until_ms: 5, device: 'Desk', devices: [OFFICE, 'Named'], value: 'v', detail: 'd' });
    assert.deepStrictEqual(m.why[1], { code: 'w', level: 'warn', device: '09'.repeat(16) });
    assert.deepStrictEqual(m.why[2], { code: 'i', level: 'info' });
    assert.strictEqual(m.view.custom, true);
    assert.strictEqual(m.view.tiles[1].collection.name, 'Home');
    assert.deepStrictEqual(m.view.tiles[1].collection.devices.map((d) => d.name), ['', '']);
    assert.strictEqual(changed, 1);
    // The same list again changes nothing.
    await m.pollDevices();
    assert.strictEqual(changed, 1);
  });

  it('says why its group is over once the engine erased it, never for a leave of its own', async () => {
    let status = { group: 'g' };
    const { m, e } = onScript({ engineStatus: () => ({ engineStatus: status }) });
    const gone = async () => {
      const asked = e.calls.length;
      m.event(V1.Event.create({ groupChanged: {} }));
      await until(() => e.calls.length > asked);
      await new Promise((r) => later(r, 5));
      return m.over;
    };
    // An event of the group before: the engine has a group now.
    assert.strictEqual(await gone(), '');
    // Left by itself: no group, and no reason but that.
    status = { group: '' };
    assert.strictEqual(await gone(), '');
    status = { group: '', why: [{ code: 'group_closed' }] };
    assert.strictEqual(await gone(), 'group_closed');
    status = { group: '', why: [{ code: 'removed' }] };
    assert.strictEqual(await gone(), 'removed');
  });

  it('keeps what it read when a read fails', async () => {
    const { m, e } = onScript({
      engineStatus: () => refused('x'),
      devicesList: () => refused('devices/x'),
    });
    m.why = [{ code: 'kept' }];
    await m.pollDevices();
    assert.deepStrictEqual(m.why, [{ code: 'kept' }]);
    assert.deepStrictEqual(e.calls, ['engineStatus', 'devicesList']);
    // Without devicesWhy, the why stays as it was.
    const s = onScript({ devicesList: () => ({ devicesList: { devices: [] } }) });
    s.m.why = [{ code: 'kept' }];
    await s.m.pollDevices();
    assert.deepStrictEqual(s.m.why, [{ code: 'kept' }]);
    assert.strictEqual(s.m.viewed, false);
  });

  it('a read asked while one runs runs once more after it', async () => {
    let reads = 0;
    let release;
    const gate = new Promise((r) => { release = r; });
    const { m } = onScript({
      engineStatus: () => ({ engineStatus: {} }),
      devicesList: () => { reads++; return reads === 1 ? gate.then(() => ({ devicesList: { devices: [] } })) : { devicesList: { devices: [] } }; },
    });
    const first = m.pollDevices();
    await new Promise((r) => later(r, 5));
    await m.pollDevices();
    await m.pollDevices();
    release();
    await first;
    assert.strictEqual(reads, 2);
  });

  it('a role that changes tells the pages', async () => {
    const { m } = onScript({}, { role: 'member' });
    let group = 0;
    m.onGroup = () => group++;
    m.readSnapshot({ role: V1.EngineHelloResult.Role.ROOT });
    assert.strictEqual(m.role, 'root');
    assert.strictEqual(group, 1);
    m.readSnapshot(undefined);
    m.readSnapshot(null);
    m.readSnapshot({ role: V1.EngineHelloResult.Role.ROOT, copyTtlMs: 0 });
    assert.strictEqual(m.ttlMs, 300000);
    assert.strictEqual(group, 1);
  });

  it('the engine hears whether the app is on the screen, in a group only', async () => {
    const heard = [];
    const { m } = onScript({ hostResume: () => { heard.push('on'); return done(); }, hostPause: () => { heard.push('off'); return done(); } });
    m.running = false;
    m.setForeground(true);
    m.running = true;
    m.tellScreen(); // as when the phone joins a group
    m.setForeground(false);
    m.setForeground(true);
    await until(() => heard.length === 3);
    assert.deepStrictEqual(heard, ['on', 'off', 'on']);
  });

  it('the engine hears of another network, and of nothing else the system says of one', async () => {
    const place = (netId, address, gateway) => ({
      netHandle: { netId },
      connectionProperties: {
        linkAddresses: [{ address: { address } }, { address: { address: 'fe80::1' } }],
        routes: [
          { interface: 'wlan0', isDefaultRoute: true, gateway: { address: gateway } },
          { interface: 'wlan0', isDefaultRoute: false, gateway: { address: '' } },
        ],
      },
    });
    const home = place(100, '192.0.2.5', '192.0.2.1');
    net.at = home.netHandle;
    net.properties = home.connectionProperties;
    const m = await opened('no_group');
    let told = 0;
    m.req = async (r) => { if (r.hostNetwork !== undefined) told++; return Result.failed(refused('x')); };
    const says = (event, value) => { const before = told; net.heard[event](value); return told - before; };
    const change = 'netConnectionPropertiesChange';
    assert.strictEqual(says(change, home), 0, 'where it was');
    assert.strictEqual(says(change, place(100, '192.0.2.6', '192.0.2.1')), 1, 'another address');
    assert.strictEqual(says(change, place(100, '192.0.2.6', '192.0.2.9')), 1, 'another gateway');
    assert.strictEqual(says(change, place(101, '192.0.2.6', '192.0.2.9')), 1, 'another network');
    assert.strictEqual(says('netLost', { netId: 100 }), 0, 'the next one is there');
    assert.strictEqual(says('netLost', { netId: 101 }), 1);
    assert.strictEqual(says(change, home), 1, 'it is back');
    assert.deepStrictEqual([true, true, false, false].map((blocked) => says('netBlockStatusChange', { blocked })), [0, 0, 1, 0]);
    // Without an engine nobody hears it.
    await m.stop();
    assert.strictEqual(says('netLost', { netId: 100 }), 0);
  });

  it('says once that the system keeps the network to itself', async () => {
    const lines = [];
    const log = Errors.log;
    Errors.log = (l) => { lines.push(l); };
    try {
      net.fails = { code: 201, message: 'Permission denied.' };
      const m = await opened('no_group');
      assert.strictEqual(m.isOpen(), true);
    } finally {
      Errors.log = log;
    }
    assert.deepStrictEqual(lines.filter((l) => l.startsWith('network:')), ['network: the system does not say when it changes: 201 Permission denied.']);
  });

  it('a process follows its states, early ones and the last kept', async () => {
    const { m } = onScript({
      processOpen: () => ({ processOpen: { process: 'p1', state: { process: 'p1', version: 1, starting: {} } } }),
      engineStatus: () => ({ engineStatus: { group: '' } }),
    });
    // A newer state came before the answer: it is the first one delivered.
    m.event(V1.Event.create({ process: { process: 'p1', version: 2, done: {} } }));
    const got = [];
    const r = await m.openProcess({ invite: {} }, 'invite', (s) => got.push(s));
    assert.strictEqual(r.ok, 'p1');
    assert.strictEqual(got.length, 1);
    assert.strictEqual(got[0].version, 2);
    // Ended: later states go nowhere and are kept for nobody beyond eight.
    for (let i = 0; i < 10; i++) m.event(V1.Event.create({ process: { process: `q${i}`, version: 1, starting: {} } }));
    assert.strictEqual(m.early.size, 8);
    assert.ok(!m.early.has('q0'));
    // A failure that may be retried keeps the follower.
    const kept = [];
    m.processes.set('r', (s) => kept.push(s));
    m.deliver('r', V1.ProcessState.create({ process: 'r', failed: { retry: true } }));
    assert.ok(m.processes.has('r'));
    m.deliver('r', V1.ProcessState.create({ process: 'r', closed: {} }));
    assert.ok(!m.processes.has('r'));
    assert.strictEqual(kept.length, 2);
  });

  it('refuses a process opened without a name, or refused', async () => {
    const empty = onScript({ processOpen: () => ({ processOpen: { process: '' } }) });
    assert.strictEqual((await empty.m.openProcess({ invite: {} }, 'invite', () => {})).failure.message, 'error_broken');
    const no = onScript({ processOpen: () => refused('process/x') });
    assert.strictEqual((await no.m.openProcess({ invite: {} }, 'invite', () => {})).failure.code, 'process/x');
  });

  it('after a process, a group the engine runs now starts', async () => {
    const { m } = onScript({
      engineStatus: () => ({ engineStatus: { group: 'g' } }),
      awayStatus: () => ({ away: {} }),
    });
    m.running = false;
    let group = 0;
    m.onGroup = () => group++;
    await m.checkGroup();
    assert.strictEqual(m.running, true);
    assert.strictEqual(group, 1);
    clearInterval(m.timer);
    m.timer = -1;
  });

  it('the engine\'s events', async () => {
    const { m } = onScript({
      engineStatus: () => ({ engineStatus: {} }),
      devicesList: () => ({ devicesList: { devices: [{ id: id(MAC), name: 'Mac' }, { id: id(ME), self: true }] } }),
    });
    const panics = [];
    m.onPanic = (d) => panics.push(d);
    m.event(V1.Event.create({ clipStanding: { syncOff: true, syncOffUntilMs: 7 } }));
    assert.strictEqual(m.paused, true);
    assert.strictEqual(m.pausedUntil, 7);
    m.event(V1.Event.create({ groupChanged: { keyLevel: V1.KeyLevel.KEY_PROVEN } }));
    assert.strictEqual(m.keyLevel, 'proven');
    await until(() => m.devices.length === 2);
    m.event(V1.Event.create({ groupNotice: { kind: 'k' } }));
    m.event(V1.Event.create({ groupRootChanged: { rootGeneration: 2, from: { id: id(MAC) }, to: { name: 'Phone' } } }));
    assert.strictEqual(m.rootChangedFrom, 'Mac');
    assert.strictEqual(m.rootChangedTo, 'Phone');
    m.event(V1.Event.create({ groupHalted: { advice: 'a' } }));
    m.event(V1.Event.create({ engineBug: { code: 'engine/panic', details: 'at x' } }));
    assert.strictEqual(panics.length, 1);
    assert.match(panics[0], /engine\/panic/);
    m.event(V1.Event.create({}));
    // The engine's lines go to the system log only, marked as the engine's:
    // the app keeps none of them.
    const lines = [];
    const log = Errors.log;
    Errors.log = (line) => lines.push(line);
    try {
      m.logged('line 1');
    } finally {
      Errors.log = log;
    }
    assert.deepStrictEqual(lines, ['engine: line 1']);
  });

  it('a copy that comes: the last line, and the pasteboard while on the screen', async () => {
    const { m } = onScript({ clipTook: () => done(), clipMedia: () => refused('clip/no_media') }, { me: ME, foreground: true, dir: folder() });
    m.watchBoard();
    m.devices = [{ id: MAC, name: 'Mac' }];
    // From this phone itself: no line.
    m.event(V1.Event.create({ clipArrived: { id: id('aa'), origin: { id: id(ME) }, kind: V1.CopyKind.TEXT, text: 'mine' } }));
    assert.strictEqual(m.lastId, '');
    m.event(V1.Event.create({ clipArrived: { id: id('bb'), origin: { id: id(MAC) }, kind: V1.CopyKind.TEXT, text: 'hi' } }));
    assert.strictEqual(m.lastId, 'bb');
    assert.strictEqual(m.lastFrom, 'Mac');
    assert.strictEqual(m.lastText, 'hi');
    await until(() => board.writes.length === 1);
    assert.strictEqual(board.data.getPrimaryText(), 'hi');
    // A secret: no text on the line, and it stays on this device.
    m.event(V1.Event.create({ clipArrived: { id: id('cc'), origin: { id: id(MAC), name: 'Named' }, kind: V1.CopyKind.SECRET, text: 's', ttlMs: 1 } }));
    assert.strictEqual(m.lastFrom, 'Named');
    assert.strictEqual(m.lastText, '');
    await until(() => board.writes.length === 2);
    assert.strictEqual(board.data.getProperty().shareOption, pasteboard.ShareOption.LOCALDEVICE);
    assert.strictEqual(m.last, 'last_secret');
    // Its time is up and nothing replaced it: it leaves the pasteboard.
    await until(() => board.clears === 1);
    // A hidden secret, an unread copy, an empty text: nothing written.
    m.event(V1.Event.create({ clipArrived: { id: id('dd'), origin: { id: id(MAC) }, kind: V1.CopyKind.SECRET_HIDDEN, text: 'x' } }));
    m.event(V1.Event.create({ clipArrived: { id: id('ee'), origin: { id: id(MAC) }, kind: V1.CopyKind.TEXT, text: 'x', unread: true } }));
    m.event(V1.Event.create({ clipArrived: { id: id('ff'), origin: { id: id(MAC) }, kind: V1.CopyKind.TEXT, text: '' } }));
    // Files are fetched: here the engine has none.
    m.event(V1.Event.create({ clipArrived: { id: id('11'), origin: { id: id(MAC) }, kind: V1.CopyKind.FILES } }));
    await until(() => m.error.startsWith('refused clip/no_media'));
    assert.strictEqual(board.writes.length, 2);
    // Off the screen, or paused: only the line.
    m.foreground = false;
    m.event(V1.Event.create({ clipArrived: { id: id('12'), origin: { id: id(MAC) }, kind: V1.CopyKind.TEXT, text: 'later' } }));
    assert.strictEqual(m.lastText, 'later');
    assert.strictEqual(board.writes.length, 2);
    // A copy with no origin: no line.
    m.dismissReceived();
    m.event(V1.Event.create({ clipArrived: { id: id('13'), kind: V1.CopyKind.TEXT, text: 'x' } }));
    assert.strictEqual(m.lastId, '');
  });

  it('an older copy never goes over a newer one, whichever the app hears of first', async () => {
    const came = (place, text) => V1.Event.create({
      clipArrived: { id: id(`a${place}`), origin: { id: id(MAC) }, kind: V1.CopyKind.TEXT, text, place },
    });
    let place = 2;
    let meanwhile = () => {};
    let copy;
    const { m } = onScript({
      clipButton: () => ({ clipButton: { sends: true, copy } }),
      clipSend: (r) => { meanwhile(); return { clipSend: { copy: { id: id('ff'), kind: V1.CopyKind.TEXT, text: r.text, place } } }; },
      clipTook: () => done(),
    }, { me: ME, foreground: true });
    m.watchBoard();
    const holds = () => board.data.getPrimaryText();
    const copies = async (text) => {
      board.data = pasteData('text/plain', text);
      board.listeners.forEach((f) => f());
      assert.strictEqual(await m.sendPasteboard(), true);
    };
    // The app hears of the other's older copy only after its own went.
    await copies('own');
    m.event(came(1, 'older'));
    assert.strictEqual(holds(), 'own');
    // It comes while the phone's own is on its way.
    place = 4;
    meanwhile = () => m.event(came(3, 'older'));
    await copies('own again');
    assert.strictEqual(holds(), 'own again');
    // A newer one stays.
    place = 5;
    meanwhile = () => m.event(came(6, 'newer'));
    await copies('own once more');
    assert.strictEqual(holds(), 'newer');
    // The button swaps: the group's copy goes in after the phone's own went.
    place = 7;
    meanwhile = () => {};
    copy = { id: id('a6'), kind: V1.CopyKind.TEXT, text: 'newer', place: 6 };
    await copies('swapped');
    assert.strictEqual(holds(), 'newer');
    // Unless one newer than both came meanwhile.
    place = 8;
    meanwhile = () => m.event(came(9, 'the newest'));
    await copies('swapped again');
    assert.strictEqual(holds(), 'the newest');
  });

  it('a pasteboard that refuses the write shows it', async () => {
    const { m } = onScript({ clipTook: () => done() }, { me: ME, foreground: true });
    board.writeFails = Object.assign(new Error('denied'), { code: 201 });
    m.event(V1.Event.create({ clipArrived: { id: id('bb'), origin: { id: id(MAC) }, kind: V1.CopyKind.TEXT, text: 'hi' } }));
    await until(() => m.error.length > 0);
    assert.strictEqual(m.error, 'error_pasteboard\n\nError 201: denied');
  });

  it('Copy on the last line takes the group\'s copy only while it is the latest', async () => {
    let copy = { id: id('bb'), kind: V1.CopyKind.TEXT, text: 'latest' };
    const { m } = onScript({ clipOpened: () => ({ clipButton: { copy } }), clipTook: () => done() });
    m.watchBoard();
    m.lastId = 'bb';
    await m.copyReceived();
    assert.strictEqual(board.data.getPrimaryText(), 'latest');
    assert.strictEqual(m.lastId, '');
    m.lastId = 'cc';
    copy = { id: id('dd'), kind: V1.CopyKind.TEXT, text: 'newer' };
    await m.copyReceived();
    assert.strictEqual(board.data.getPrimaryText(), 'latest');
    const no = onScript({ clipOpened: () => refused('clip/x') });
    await no.m.copyReceived();
    assert.match(no.m.error, /^refused clip\/x/);
  });

  it('coming to the screen takes the group\'s copy if the pasteboard is as the app saw it', async () => {
    const asked = [];
    const { m } = onScript({
      hostResume: () => done(), hostPause: () => done(),
      clipOpened: (r) => { asked.push(r.board); return { clipButton: { copy: { id: id('bb'), kind: V1.CopyKind.TEXT, text: 'taken' } } }; },
      clipTook: () => refused('clip/took'),
    });
    m.watchBoard();
    m.seen(m.boardChanges, 'seen key');
    m.setForeground(true);
    await until(() => board.writes.length === 1);
    assert.deepStrictEqual(asked, ['seen key']);
    // Already on the screen: no second opening.
    m.setForeground(true);
    m.setForeground(false);
    // The pasteboard changed since: nothing taken on opening.
    m.boardChanges++;
    m.setForeground(true);
    await new Promise((r) => later(r, 10));
    assert.strictEqual(asked.length, 1);
    const no = onScript({ clipOpened: () => refused('clip/x'), hostResume: () => done() });
    no.m.watchBoard();
    no.m.seen(no.m.boardChanges, '');
    await no.m.opened();
    assert.strictEqual(no.m.error, '');
  });

  it('the button: what it reads, sends and refuses', async () => {
    const sent = [];
    let sends = true;
    const { m } = onScript({
      clipButton: () => ({ clipButton: { sends } }),
      clipSend: (r) => { sent.push([r.text, r.secret]); return { clipSend: {} }; },
      clipSendMedia: (r) => { sent.push(['image', r.parts[0].type]); return { clipSendMedia: {} }; },
    });
    m.watchBoard();
    board.data = pasteData('text/plain', 'plain');
    assert.strictEqual(await m.sendPasteboard(), true);
    assert.deepStrictEqual(sent.at(-1), ['plain', false]);
    assert.strictEqual(m.last, 'plain');
    // Kept on this device by the copying app: a secret.
    board.data = pasteData('text/plain', 'password');
    board.data.setProperty({ shareOption: pasteboard.ShareOption.LOCALDEVICE });
    board.listeners.forEach((f) => f());
    assert.strictEqual(await m.sendPasteboard(), true);
    assert.deepStrictEqual(sent.at(-1), ['password', true]);
    // Send as a secret.
    board.data = pasteData('text/plain', 'asked');
    board.listeners.forEach((f) => f());
    assert.strictEqual(await m.sendPasteboard(false, true), true);
    assert.deepStrictEqual(sent.at(-1), ['asked', true]);
    // An image goes to one device, from its page: the button says so or,
    // quiet, only logs it, and nothing goes to the group.
    const before = sent.length;
    for (const quiet of [true, false]) {
      m.error = '';
      board.data = pasteData('pixelMap', { pixels: 1 });
      board.listeners.forEach((f) => f());
      assert.strictEqual(await m.sendPasteboard(quiet), false);
      assert.match(m.error, quiet ? /^$/ : /^error_media_one_device/);
    }
    assert.strictEqual(sent.length, before);
    // An image that does not pack: nothing sent, the failure shown.
    images.packFails = new Error('pack');
    board.listeners.forEach((f) => f());
    assert.strictEqual(await m.sendPasteboard(), false);
    assert.match(m.error, /^error_image/);
    images.packFails = null;
    // Files: unreadable for the button, shown or, quiet, only logged.
    board.data = pasteData('text/uri', 'file://x');
    board.listeners.forEach((f) => f());
    m.error = '';
    assert.strictEqual(await m.sendPasteboard(true), false);
    assert.strictEqual(m.error, '');
    assert.strictEqual(await m.sendPasteboard(), false);
    assert.match(m.error, /^error_clipboard_unreadable/);
    // A pasteboard the app may not read.
    board.readFails = new Error('no');
    m.error = '';
    assert.strictEqual(await m.sendPasteboard(true), false);
    assert.strictEqual(m.error, '');
    assert.strictEqual(await m.sendPasteboard(), false);
    assert.match(m.error, /^error_pasteboard/);
    board.readFails = null;
    // The engine says not to send: nothing goes.
    sends = false;
    board.data = pasteData('text/plain', 'kept');
    board.listeners.forEach((f) => f());
    assert.strictEqual(await m.sendPasteboard(), false);
    // Muted: the button does nothing.
    m.muted = true;
    assert.strictEqual(await m.sendPasteboard(), false);
  });

  it('the button shows a refusal of the engine', async () => {
    const { m } = onScript({ clipButton: () => refused('clip/b') });
    board.data = pasteData('text/plain', 'x');
    assert.strictEqual(await m.sendPasteboard(), false);
    assert.match(m.error, /^refused clip\/b/);
    const s = onScript({ clipButton: () => ({ clipButton: { sends: true } }), clipSend: () => refused('rights/publish') });
    board.data = pasteData('text/plain', 'y');
    assert.strictEqual(await s.m.sendPasteboard(), false);
    assert.match(s.m.error, /^refused rights\/publish/);
  });

  it('takes the group\'s files into the received folder, one image into the pasteboard', async () => {
    const dir = folder();
    let parts = [];
    const { m } = onScript({
      clipMedia: (r) => {
        for (const p of parts) if (p.file) { fs.mkdirSync(path.dirname(p.file), { recursive: true }); fs.writeFileSync(p.file, 'png'); }
        assert.ok(r.into.startsWith(`${dir}/received/`));
        return { clipMedia: { parts } };
      },
      clipTook: () => done(),
    }, { dir });
    m.watchBoard();
    const saved = [];
    m.onSaved = (f, n) => saved.push([f, n]);
    parts = [{ dir: true }, { type: 'image/png', file: `${dir}/received/x/a.png` }];
    await m.take({ id: id('aa') });
    assert.strictEqual(m.last, 'last_image');
    assert.strictEqual(board.data.records[0].mimeType, 'pixelMap');
    assert.strictEqual(saved.length, 1);
    assert.strictEqual(saved[0][1], 1);
    assert.strictEqual(m.received, saved[0][0]);
    // The button does not read the image back: its key is the file's hash.
    const key = `\u0000image:${crypto.createHash('sha256').update('png').digest('hex')}`;
    assert.strictEqual(m.seenKey, key);
    // Two files: no image into the pasteboard.
    parts = [{ type: 'image/png', file: `${dir}/received/y/a.png` }, { type: 'text/plain', file: `${dir}/received/y/b.txt` }];
    const writes = board.writes.length;
    await m.take({ id: id('bb') });
    assert.strictEqual(m.last, 'last_files');
    assert.strictEqual(board.writes.length, writes);
    // An image too large to decode stays a file.
    images.size = { width: 100000, height: 100000 };
    parts = [{ type: 'image/png', file: `${dir}/received/z/a.png` }];
    await m.take({ id: id('cc') });
    assert.strictEqual(board.writes.length, writes);
    images.size = { width: 10, height: 10 };
    images.sourceFails = new Error('bad image');
    await m.take({ id: id('dd') });
    assert.strictEqual(board.writes.length, writes);
    // Fetching already: a second take waits for nothing.
    m.fetching = true;
    await m.take({ id: id('ee') });
    m.fetching = false;
    // The button's copy of media is taken the same way.
    images.sourceFails = null;
    await m.takeCopy({ id: id('ff'), kind: V1.CopyKind.MEDIA });
    await m.takeCopy({ id: id('ff'), kind: V1.CopyKind.TEXT, text: '' });
  });

  it('a received folder that cannot go stays', () => {
    const m = new Member();
    m.dir = '/proc/1';
    const old = fileIo.rmdirSync;
    fileIo.accessSync = () => true;
    fileIo.rmdirSync = () => { throw new Error('busy'); };
    m.dropReceived();
    fileIo.rmdirSync = old;
    fileIo.accessSync = (p) => fs.existsSync(p);
    assert.strictEqual(m.received, '');
  });

  it('the root fetches the revocation list once a day', async () => {
    const taken = [];
    const { m } = onScript({ hostAttestStatus: (r) => { if (r.keys) taken.push(Buffer.from(r.keys).toString()); return { hostAttestStatus: { pending: 2 } }; } });
    web.answers = { 'keys.json': { responseCode: 200, result: 'K' }, 'attest-status.json': { responseCode: 200, result: 'S' } };
    assert.strictEqual(await m.attestPending(), 2);
    assert.deepStrictEqual(taken, ['K']);
    assert.ok(web.asked[0].url.startsWith('https://cbb.tools/attest/'));
    // Within the day: not fetched again.
    assert.strictEqual(await m.attestPending(), 2);
    assert.strictEqual(web.asked.length, 2);
    // A day later: the mirror fails, a bad status, too large.
    for (const a of [{}, { 'keys.json': { responseCode: 404, result: '' } }, { 'keys.json': { responseCode: 200, result: 'x'.repeat(2 * 1024 * 1024 + 1) } },
      { 'keys.json': { responseCode: 200, result: 'K' } }]) {
      web.answers = a;
      m.attestFetched = 0;
      assert.strictEqual(await m.attestPending(), 2);
    }
    assert.deepStrictEqual(taken, ['K']);
    // The engine refuses the list: it is only logged.
    const no = onScript({ hostAttestStatus: (r) => (r.keys ? refused('attest/x') : refused('attest/y')) });
    web.answers = { 'keys.json': { responseCode: 200, result: 'K' }, 'attest-status.json': { responseCode: 200, result: 'S' } };
    assert.strictEqual(await no.m.attestPending(), 0);
  });

  it('over the internet: off, connecting, connected and errors', () => {
    const m = new Member();
    m.readAway({ on: true });
    assert.strictEqual(m.awayStatus, 'connecting');
    m.readAway({ on: true, server: { connected: false, error: 'no way there', detail: 'why' } });
    assert.strictEqual(m.awayStatus, 'connecting');
    assert.strictEqual(m.awayError, 'no way there\n\nwhy');
    // Connected: what ended the last connection is over.
    m.readAway({ on: true, server: { connected: true, error: 'no way there', detail: 'why' } });
    assert.strictEqual(m.awayStatus, 'connected');
    assert.strictEqual(m.awayError, '');
    m.readAway({ on: false, server: { connected: false, error: 'no way there' } });
    assert.strictEqual(m.awayStatus, 'off');
    assert.strictEqual(m.awayError, '');
    m.readAway(undefined);
    assert.strictEqual(m.awayOn, false);
  });

  it('shows what fails over the internet', async () => {
    const no = onScript({ awayStatus: () => refused('away/x'), awaySet: () => refused('away/consent'), clipSync: () => refused('clip/sync'), groupDismiss: () => refused('group/x') });
    await no.m.setAway(true);
    assert.match(no.m.error, /^refused away\/consent/);
    await no.m.pause(1);
    assert.match(no.m.error, /^refused clip\/sync/);
    no.m.error = '';
    await no.m.resume();
    assert.match(no.m.error, /^refused clip\/sync/);
    await no.m.dismissNotice('n');
    assert.match(no.m.error, /^refused group\/x/);
  });

  it('arranges on a scripted engine and reads the view again', async () => {
    const asked = [];
    const { m } = onScript({ devicesArrange: (r) => { asked.push(r); return done(); }, devicesView: () => refused('view/x') });
    assert.strictEqual(await m.arrange({ op: 'out', device: MAC }), undefined);
    assert.deepStrictEqual(Buffer.from(asked[0].out.device).toString('hex'), MAC);
  });

});

describe('the model\'s pieces', () => {
  it('an image fits by its pixels', () => {
    assert.strictEqual(M.imageFits(10, 10), true);
    assert.strictEqual(M.imageFits(0, 10), false);
    assert.strictEqual(M.imageFits(1.5, 10), false);
    assert.strictEqual(M.imageFits(8192, 6144), true);
    assert.strictEqual(M.imageFits(8193, 6144), false);
  });

  it('the key levels by name', () => {
    assert.strictEqual(M.levelName(V1.KeyLevel.KEY_PROVEN), 'proven');
    assert.strictEqual(M.levelName(V1.KeyLevel.KEY_FILES), 'hardware', 'the level files is gone');
    assert.strictEqual(M.levelName(undefined), 'hardware');
    assert.strictEqual(M.levelOf('proven'), V1.KeyLevel.KEY_PROVEN);
    assert.strictEqual(M.levelOf('files'), V1.KeyLevel.KEY_HARDWARE);
    assert.strictEqual(M.levelOf('x'), V1.KeyLevel.KEY_HARDWARE);
  });

  it('a device as the pages read it', () => {
    const d = M.deviceOf({ id: id(MAC), name: 'Mac', unlisted: true, mac: 'aa', mode: 'leaf', version: '0.6', osVersion: '15' });
    assert.strictEqual(d.listed, false);
    assert.strictEqual(d.role, 'member');
    assert.strictEqual(d.keys, '');
    assert.strictEqual(d.mac, 'aa');
    assert.strictEqual(d.mode, 'leaf');
  });

  it('the parts of a copy of files', () => {
    const dir = folder();
    const img = path.join(dir, 'a.png');
    fs.writeFileSync(img, 'x');
    const doc = path.join(dir, 'b.txt');
    fs.writeFileSync(doc, 'y');
    // A lone image goes as clipboard data, by its type.
    assert.deepStrictEqual(M.partsOf([img], ['image/png']), [{ type: 'image/png', file: img }]);
    // Anything else by its name.
    assert.deepStrictEqual(M.partsOf([img, doc], ['image/png', 'text/plain']), [{ path: 'a.png', file: img }, { path: 'b.txt', file: doc }]);
    const big = path.join(dir, 'big');
    fs.writeFileSync(big, '');
    fs.truncateSync(big, M.MAX_SEND_BYTES + 1);
    assert.strictEqual(M.partsOf([big], ['x']).message, 'error_share_too_large');
  });

  it('the arrangement\'s operations as the engine takes them', () => {
    const b = (h) => Buffer.from(h).toString('hex');
    const move = M.arrangeOf({ op: 'move', item: { device: MAC }, before: { collection: 'c' } });
    assert.strictEqual(b(move.move.item.device), MAC);
    assert.strictEqual(move.move.before.collection.id, 'c');
    assert.strictEqual(M.arrangeOf({ op: 'move', item: { collection: 'c' } }).move.before, undefined);
    assert.strictEqual(M.arrangeOf({ op: 'move' }).move.item, null);
    const into = M.arrangeOf({ op: 'into', device: MAC, collection: 'c' });
    assert.strictEqual(into.into.collection, 'c');
    const nw = M.arrangeOf({ op: 'new', name: 'Home', devices: [MAC, OFFICE] });
    assert.deepStrictEqual(nw.new.devices.map(b), [MAC, OFFICE]);
    assert.strictEqual(M.arrangeOf({ op: 'new', name: 'Empty' }).new.devices.length, 0);
    assert.deepStrictEqual(M.arrangeOf({ op: 'rename', collection: 'c', name: 'N' }), { rename: { collection: 'c', name: 'N' } });
    assert.deepStrictEqual(M.arrangeOf({ op: 'ungroup', collection: 'c' }), { ungroup: { collection: 'c' } });
    assert.deepStrictEqual(M.arrangeOf({ op: 'nope' }), { reset: {} });
    assert.deepStrictEqual(M.arrangeOf({}), { reset: {} });
  });
});
