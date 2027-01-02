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
const { Member } = M;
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
      return Result.of(new V1.Response(r));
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
    assert.deepStrictEqual(m.devices.map((d) => d.name), ['Phone', 'Mac', 'Office PC']);
    const mac = m.devices.find((d) => d.id === MAC);
    assert.strictEqual(mac.root, true);
    assert.strictEqual(mac.keys, 'hardware');
    assert.strictEqual(m.devices.find((d) => d.self).role, 'phone');
    assert.strictEqual(m.nameOf(MAC), 'Mac');
    assert.strictEqual(m.nameOf('ff'), 'ff');
    // Tiles: this device and the other two, one of them online.
    assert.strictEqual(m.viewed, true);
    assert.deepStrictEqual(m.view.tiles.map((t) => t.device.name), ['Phone', 'Mac', 'Office PC']);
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
    assert.strictEqual(await m.sendDropped('text'), false);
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
    const r = await m.req({ adminsMake: { device: Buffer.from(OFFICE, 'hex') } }, 'make admin');
    assert.strictEqual(r.failure, undefined);
    await until(() => m.devices.find((d) => d.id === OFFICE).admin === true);
    assert.ok(changed.length >= 1);
    const removed = await m.req({ membersRemove: { device: Buffer.from(OFFICE, 'hex') } }, 'remove');
    assert.strictEqual(removed.failure, undefined);
    await until(() => m.devices.length === 2);
    assert.deepStrictEqual(m.devices.map((d) => d.name), ['Phone', 'Mac']);
    // The main device cannot remove itself.
    const self = await m.req({ membersRemove: { device: Buffer.from(ME, 'hex') } }, 'remove');
    assert.strictEqual(self.failure.code, 'devices/self');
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

  it('sends a dropped text and a secret', async () => {
    const m = await opened('member');
    assert.strictEqual(await m.sendDropped('dropped text'), true);
    assert.strictEqual(m.last, 'dropped text');
    assert.strictEqual(await m.sendDropped('hush', true), true);
    assert.strictEqual(m.last, 'last_secret');
    assert.strictEqual(await m.sendDropped(''), false);
    assert.strictEqual(m.error, '');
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
  it('reads the app\'s state: the group, its devices and tiles, a mute', async () => {
    const { m } = onScript({});
    const state = {
      epoch: 1, revision: 5,
      group: { group: 'g2', role: V1.EngineHelloResult.Role.ADMIN, keyLevel: V1.KeyLevel.KEY_PROVEN, copyTtlMs: 120000, secretTtlMs: 30000, adminsAlone: true, ownerKey: 'chip' },
      standing: { muted: true, mutedUntilMs: 9 },
      devices: [
        { id: id(ME), name: 'Phone', self: true, online: true, kind: V1.DeviceKind.PHONE },
        { id: id(MAC), name: 'Mac', displayName: 'Desk', online: true, standing: { muted: true }, key: V1.KeyLevel.KEY_PROVEN },
        { id: id(OFFICE), name: '', online: true, actions: ['make_admin'], kind: V1.DeviceKind.WATCH, key: V1.KeyLevel.KEY_FILES },
      ],
      view: { tiles: [{ device: id(MAC) }, { collection: { id: 'c1', name: 'Home', devices: [id(OFFICE), id('0a'.repeat(16))] } }], online: 2, others: 2, custom: true },
      why: [{ code: 'group_closed' }],
    };
    let changed = 0;
    let states = 0;
    let group = 0;
    m.onDevices = () => changed++;
    m.onState = () => states++;
    m.onGroup = () => group++;
    const comes = (more) => m.event(new V1.Event({ stateChanged: { ...state, ...more } }));
    comes({});
    assert.strictEqual(m.me, ME);
    assert.strictEqual(m.group, 'g2');
    assert.strictEqual(m.role, 'admin');
    assert.strictEqual(m.keyLevel, 'proven');
    assert.strictEqual(m.ttlMs, 120000);
    assert.strictEqual(m.secretTtlMs, 30000);
    assert.strictEqual(m.adminsAlone, true);
    assert.strictEqual(m.ownerKey, 'chip');
    assert.strictEqual(m.closed, true);
    assert.strictEqual(m.muted, true);
    assert.strictEqual(m.mutedUntil, 9);
    assert.deepStrictEqual(m.devices.filter((d) => d.muted).map((d) => d.id), [MAC]);
    assert.deepStrictEqual(m.devices[2].may, ['make_admin']);
    assert.strictEqual(m.devices[1].name, 'Desk');
    assert.strictEqual(m.devices[1].keys, 'proven');
    assert.strictEqual(m.devices[2].role, 'watch');
    assert.strictEqual(m.devices[2].keys, 'file');
    assert.strictEqual(m.view.custom, true);
    assert.strictEqual(m.view.tiles[1].collection.name, 'Home');
    assert.deepStrictEqual(m.view.tiles[1].collection.devices.map((d) => d.name), ['', '']);
    assert.deepStrictEqual([changed, states, group], [1, 1, 1]);
    // The same revision again, and an older one that comes late: nothing.
    comes({ devices: [] });
    comes({ revision: 4, devices: [] });
    assert.deepStrictEqual([changed, states, group], [1, 1, 1]);
    // A newer one with the same devices: only what it changes.
    comes({ revision: 6, standing: {}, why: [] });
    assert.strictEqual(m.muted, false);
    assert.strictEqual(m.closed, false);
    assert.deepStrictEqual([changed, states, group], [1, 2, 1]);
    // A new epoch counts anew, and a role that changes tells the app.
    comes({ epoch: 2, revision: 1, group: { role: V1.EngineHelloResult.Role.ROOT, copyTtlMs: 0 } });
    assert.strictEqual(m.role, 'root');
    assert.strictEqual(m.group, 'g2');
    assert.strictEqual(m.ttlMs, 300000);
    assert.deepStrictEqual([changed, states, group], [1, 3, 2]);
  });

  it('says why its group is over once the engine erased it, never for a leave of its own', async () => {
    let status = { group: 'g' };
    let revision = 0;
    const { m, e } = onScript({ engineStatus: () => ({ engineStatus: status }) });
    let overs = 0;
    m.onOver = () => overs++;
    const gone = async () => {
      m.running = true;
      m.over = '';
      const asked = e.calls.length;
      m.event(new V1.Event({ stateChanged: { epoch: 1, revision: ++revision } }));
      await until(() => e.calls.length > asked);
      await new Promise((r) => later(r, 5));
      return [m.over, m.running, overs];
    };
    // A state from before the group came: the engine has a group now.
    assert.deepStrictEqual(await gone(), ['', true, 0]);
    // Left by itself: no group, and no reason but that.
    status = { group: '' };
    assert.deepStrictEqual(await gone(), ['', true, 0]);
    status = { group: '', why: [{ code: 'group_closed' }] };
    assert.deepStrictEqual(await gone(), ['group_closed', false, 1]);
    status = { group: '', why: [{ code: 'removed' }] };
    assert.deepStrictEqual(await gone(), ['removed', false, 2]);
  });

  it('keeps what it read when a read fails', async () => {
    const { m, e } = onScript({ stateGet: () => refused('x') }, { devices: [{ id: MAC, name: 'Mac' }], role: 'admin' });
    await m.refresh();
    assert.deepStrictEqual(m.devices, [{ id: MAC, name: 'Mac' }]);
    assert.strictEqual(m.role, 'admin');
    assert.strictEqual(m.error, '');
    assert.deepStrictEqual(e.calls, ['stateGet']);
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

  it('a group that the engine runs now starts', async () => {
    const heard = [];
    const { m, e } = onScript({
      stateGet: () => ({ state: { epoch: 1, revision: 1, group: { group: 'g' } } }),
      hostPause: () => done(),
      hostAbilities: (r) => { heard.push(r.camera); return done(); },
    });
    m.running = false;
    m.over = 'removed';
    let group = 0;
    m.onGroup = () => group++;
    await m.joined();
    assert.strictEqual(m.running, true);
    assert.strictEqual(m.over, '');
    assert.strictEqual(m.group, 'g');
    assert.ok(group >= 1);
    assert.deepStrictEqual(e.calls, ['hostPause', 'stateGet', 'hostAbilities']);
    assert.strictEqual(heard.length, 1);
  });

  it('the engine\'s events', async () => {
    const { m } = onScript({});
    const logic = [];
    m.onEvent = (e) => logic.push(Object.keys(e).find((k) => e[k]));
    const panics = [];
    m.onPanic = (d) => panics.push(d);
    m.event(new V1.Event({ clipStanding: { syncOff: true, syncOffUntilMs: 7 } }));
    assert.strictEqual(m.paused, true);
    assert.strictEqual(m.pausedUntil, 7);
    // The logic of the screens gets a process and files on their way; files
    // that came while the app is away go to the notifications too.
    const files = [];
    m.onFiles = (f) => files.push(f);
    m.event(new V1.Event({ process: { process: 'p', version: 1 } }));
    m.event(new V1.Event({ clipFilesMoving: {} }));
    m.event(new V1.Event({ clipFilesArrived: {} }));
    m.foreground = true;
    m.event(new V1.Event({ clipFilesArrived: {} }));
    assert.deepStrictEqual(logic, ['process', 'clipFilesMoving', 'clipFilesArrived', 'clipFilesArrived']);
    assert.strictEqual(files.length, 1);
    m.event(new V1.Event({ groupNotice: { kind: 'k' } }));
    m.event(new V1.Event({ groupRootChanged: { rootGeneration: 2, from: { id: id(MAC) }, to: { name: 'Phone' } } }));
    m.event(new V1.Event({ groupHalted: { advice: 'a' } }));
    m.event(new V1.Event({ engineBug: { code: 'engine/panic', details: 'at x' } }));
    assert.strictEqual(panics.length, 1);
    assert.match(panics[0], /engine\/panic/);
    m.event(new V1.Event({}));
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
    m.event(new V1.Event({ clipArrived: { id: id('aa'), origin: { id: id(ME) }, kind: V1.CopyKind.TEXT, text: 'mine' } }));
    assert.strictEqual(m.lastId, '');
    m.event(new V1.Event({ clipArrived: { id: id('bb'), origin: { id: id(MAC) }, kind: V1.CopyKind.TEXT, text: 'hi' } }));
    assert.strictEqual(m.lastId, 'bb');
    assert.strictEqual(m.lastFrom, 'Mac');
    assert.strictEqual(m.lastText, 'hi');
    await until(() => board.writes.length === 1);
    assert.strictEqual(board.data.getPrimaryText(), 'hi');
    // A secret: no text on the line, and it stays on this device.
    m.event(new V1.Event({ clipArrived: { id: id('cc'), origin: { id: id(MAC), name: 'Named' }, kind: V1.CopyKind.SECRET, text: 's', ttlMs: 1 } }));
    assert.strictEqual(m.lastFrom, 'Named');
    assert.strictEqual(m.lastText, '');
    await until(() => board.writes.length === 2);
    assert.strictEqual(board.data.getProperty().shareOption, pasteboard.ShareOption.LOCALDEVICE);
    assert.strictEqual(m.last, 'last_secret');
    // Its time is up and nothing replaced it: it leaves the pasteboard.
    await until(() => board.clears === 1);
    // A hidden secret, an unread copy, an empty text: nothing written.
    m.event(new V1.Event({ clipArrived: { id: id('dd'), origin: { id: id(MAC) }, kind: V1.CopyKind.SECRET_HIDDEN, text: 'x' } }));
    m.event(new V1.Event({ clipArrived: { id: id('ee'), origin: { id: id(MAC) }, kind: V1.CopyKind.TEXT, text: 'x', unread: true } }));
    m.event(new V1.Event({ clipArrived: { id: id('ff'), origin: { id: id(MAC) }, kind: V1.CopyKind.TEXT, text: '' } }));
    // Files wait for the button; an image is fetched: here the engine has none.
    m.event(new V1.Event({ clipArrived: { id: id('11'), origin: { id: id(MAC) }, kind: V1.CopyKind.FILES } }));
    assert.strictEqual(m.lastId, 'ff');
    m.event(new V1.Event({ clipArrived: { id: id('11'), origin: { id: id(MAC) }, kind: V1.CopyKind.MEDIA } }));
    await until(() => m.error.startsWith('refused clip/no_media'));
    assert.strictEqual(board.writes.length, 2);
    // Off the screen, or paused: only the line.
    m.foreground = false;
    m.event(new V1.Event({ clipArrived: { id: id('12'), origin: { id: id(MAC) }, kind: V1.CopyKind.TEXT, text: 'later' } }));
    assert.strictEqual(m.lastText, 'later');
    assert.strictEqual(board.writes.length, 2);
    // A copy with no origin: no line.
    m.dismissReceived();
    m.event(new V1.Event({ clipArrived: { id: id('13'), kind: V1.CopyKind.TEXT, text: 'x' } }));
    assert.strictEqual(m.lastId, '');
  });

  it('an older copy never goes over a newer one, whichever the app hears of first', async () => {
    const came = (place, text) => new V1.Event({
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
    m.event(new V1.Event({ clipArrived: { id: id('bb'), origin: { id: id(MAC) }, kind: V1.CopyKind.TEXT, text: 'hi' } }));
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
    m.onSaved = (n) => saved.push(n);
    parts = [{ dir: true }, { type: 'image/png', file: `${dir}/received/x/a.png` }];
    await m.take({ id: id('aa') });
    assert.strictEqual(m.last, 'last_image');
    assert.strictEqual(board.data.records[0].mimeType, 'pixelMap');
    assert.deepStrictEqual(saved, [1]);
    assert.ok(m.received.startsWith(`${dir}/received/`));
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

  it('over the internet: off, connecting and connected', () => {
    const m = new Member();
    m.readAway({ on: true });
    assert.strictEqual(m.awayStatus, 'connecting');
    m.readAway({ on: true, server: { connected: false, error: 'no way there', detail: 'why' } });
    assert.strictEqual(m.awayStatus, 'connecting');
    // Connected: what ended the last connection is over.
    m.readAway({ on: true, server: { connected: true, error: 'no way there', detail: 'why' } });
    assert.strictEqual(m.awayStatus, 'connected');
    m.readAway({ on: false, server: { connected: false, error: 'no way there' } });
    assert.strictEqual(m.awayStatus, 'off');
    m.readAway(undefined);
    assert.strictEqual(m.awayOn, false);
  });

  it('shows what fails over the internet', async () => {
    const no = onScript({ awaySet: () => refused('away/consent'), clipSync: () => refused('clip/sync') });
    await no.m.setAway(true);
    assert.match(no.m.error, /^refused away\/consent/);
    await no.m.pause(1);
    assert.match(no.m.error, /^refused clip\/sync/);
    no.m.error = '';
    await no.m.resume();
    assert.match(no.m.error, /^refused clip\/sync/);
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
