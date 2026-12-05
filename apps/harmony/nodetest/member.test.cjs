// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone's model of its group (model/Member.ets), under Node with
// shim.cjs (run.sh): on the core's fake engine (docs/api.md, "The fake
// engine": no_group, member, root), and on a scripted engine for the
// answers the fake never gives; with stand-ins for the pasteboard, the
// files, images, hashes and HTTP. What each test expects comes from the
// fake engine's scenarios as docs/api.md describes them and from the
// model's own comments, which say what the pages rely on.
'use strict';
const assert = require('node:assert');
const crypto = require('node:crypto');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { describe, it, afterEach } = require('node:test');

// A copy's line goes when the copy's lifetime runs out, minutes later: the
// test process does not wait for such timers.
const later = globalThis.setTimeout;
globalThis.setTimeout = (f, ms, ...a) => {
  const t = later(f, ms, ...a);
  if (ms > 1000 && t.unref) t.unref();
  return t;
};
const every = globalThis.setInterval;
globalThis.setInterval = (f, ms, ...a) => {
  const t = every(f, ms, ...a);
  if (t.unref) t.unref();
  return t;
};

// The pasteboard: one record list, a share option, change listeners.
function pasteData(mime, value) {
  const records = [];
  if (mime !== undefined) records.push(mime === 'pixelMap' ? { mimeType: mime, pixelMap: value } : { mimeType: mime, plainText: value });
  let prop = { shareOption: 2 };
  return {
    records,
    getProperty: () => ({ ...prop }),
    setProperty: (p) => { prop = p; },
    getRecordCount: () => records.length,
    getRecord: (i) => records[i],
    getPrimaryText: () => (records.find((r) => r.mimeType === 'text/plain') || {}).plainText,
  };
}
const board = { data: pasteData(), listeners: [], readFails: null, writeFails: null, writes: [], clears: 0 };
const system = {
  getData: async () => { if (board.readFails) throw board.readFails; return board.data; },
  setData: async (d) => {
    if (board.writeFails) throw board.writeFails;
    board.data = d;
    board.writes.push(d);
    board.listeners.forEach((f) => f());
  },
  clearData: async () => { board.clears++; board.data = pasteData(); },
  on: (_event, f) => { board.listeners.push(f); },
};
const pasteboard = {
  ShareOption: { INAPP: 0, LOCALDEVICE: 1, CROSSDEVICE: 2 },
  MIMETYPE_TEXT_PLAIN: 'text/plain',
  MIMETYPE_PIXELMAP: 'pixelMap',
  createData: pasteData,
  getSystemPasteboard: () => system,
};

// Images: what packing gives and what a file's image measures.
const images = { png: new Uint8Array([137, 80, 78, 71, 1, 2, 3]).buffer, packFails: null, size: { width: 10, height: 10 }, sourceFails: null };
const image = {
  createImagePacker: () => ({
    packToData: async () => { if (images.packFails) throw images.packFails; return images.png; },
    release: () => {},
  }),
  createImageSource: (p) => {
    if (images.sourceFails) throw images.sourceFails;
    return {
      path: p,
      getImageInfo: async () => ({ size: images.size }),
      createPixelMap: async () => ({ pixels: p }),
      release: () => {},
    };
  },
};

// The files: Node's own.
const fileIo = {
  OpenMode: { READ_ONLY: 0 },
  openSync: (p) => ({ fd: fs.openSync(p, 'r') }),
  statSync: (p) => fs.statSync(p),
  readSync: (fd, buf) => fs.readSync(fd, new Uint8Array(buf)),
  closeSync: (f) => fs.closeSync(f.fd),
  accessSync: (p) => fs.existsSync(p),
  rmdirSync: (p) => fs.rmSync(p, { recursive: true }),
};

// Hashes: Node's crypto.
const cryptoFramework = {
  createMd: (alg) => {
    assert.strictEqual(alg, 'SHA256');
    const h = crypto.createHash('sha256');
    return { updateSync: (b) => h.update(b.data), digestSync: () => ({ data: new Uint8Array(h.digest()) }) };
  },
};

// HTTP: each request answers what the test set for its URL's file.
const web = { answers: {}, asked: [] };
const http = {
  RequestMethod: { GET: 'GET' },
  HttpDataType: { STRING: 0 },
  createHttp: () => ({
    request: async (url) => {
      web.asked.push(url);
      const a = web.answers[url.substring(url.lastIndexOf('/') + 1)];
      if (a === undefined) throw new Error('no network');
      return a;
    },
    destroy: () => {},
  }),
};

globalThis.cbbKits = {
  '@kit.BasicServicesKit': { pasteboard },
  '@kit.ImageKit': { image },
  '@kit.CoreFileKit': { fileIo },
  '@kit.CryptoArchitectureKit': { cryptoFramework },
  '@kit.NetworkKit': { http },
};

const { out } = require('./shim.cjs');
const ets = path.join(out, 'entry/src/main/ets');
const M = require(path.join(ets, 'model/Member.js'));
const { Member, Left } = M;
const { cbb } = require(path.join(ets, 'api/cbb.js'));
const { Result } = require(path.join(ets, 'core/Core.js'));
const { Failure } = require(path.join(ets, 'core/Errors.js'));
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
  board.data = pasteData();
  board.readFails = board.writeFails = null;
  board.writes = [];
  images.packFails = images.sourceFails = null;
  images.size = { width: 10, height: 10 };
});

// An engine that answers each operation as the test says: answers maps an
// operation's name to a function of its request giving a Response's fields
// or a Failure, or a promise of either; anything else is unavailable. calls lists what was asked.
function scripted(answers) {
  const calls = [];
  const e = {
    calls,
    keysSet: [],
    call: async (request, what) => {
      const op = Object.keys(request).find((k) => request[k] !== undefined && k !== 'api' && k !== 'id');
      calls.push(op);
      const a = answers[op];
      if (a === undefined) return Result.failed(new Failure('unavailable', `${what}: engine/unavailable`, 'engine/unavailable'));
      const r = await a(request[op]);
      if (r instanceof Failure) return Result.failed(r);
      return Result.of(V1.Response.create(r));
    },
    keys: (d, g) => { e.keysSet.push([d, g]); },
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

// Waits until cond holds: the model reads the group again on the engine's
// events too, and a read asked while one runs comes after it.
async function until(cond) {
  while (!cond()) await new Promise((r) => later(r, 5));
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
    assert.strictEqual(mac.hub, false);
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
    // A member may only mute itself.
    assert.deepStrictEqual(m.devices.find((d) => d.self).may, ['mute']);
    await m.open(folder(), 'Again');
    assert.strictEqual(m.devices[0].name, 'Phone');
  });

  it('opens a new phone in no group, which runs nothing', async () => {
    const m = await opened('no_group');
    assert.strictEqual(m.isOpen(), true);
    assert.strictEqual(m.running, false);
    assert.deepStrictEqual(m.devices, []);
    assert.strictEqual(await m.sendPasteboard(), false);
    assert.strictEqual(await m.sendDropped('text', [], []), false);
    const left = await m.leave(false);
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

  it('the root leaves only by removing every other device first', async () => {
    const m = await opened('root');
    const alone = await m.leave(false);
    assert.strictEqual(alone.failure.code, 'group/root_leaves');
    assert.deepStrictEqual(alone.others, ['Mac', 'Office PC']);
    assert.strictEqual(m.running, true);
    const all = await m.leave(true);
    assert.strictEqual(all.failure, undefined);
    // The fake's devices are always connected: none is missed.
    assert.deepStrictEqual(all.missed, []);
    assert.strictEqual(m.isOpen(), false);
    assert.strictEqual(m.running, false);
    assert.deepStrictEqual(m.devices, []);
  });

  it('a member leaves alone', async () => {
    const m = await opened('member');
    const left = await m.leave(false);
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

  it('sends a dropped text, a secret and files', async () => {
    const m = await opened('member');
    assert.strictEqual(await m.sendDropped('dropped text', [], []), true);
    assert.strictEqual(m.last, 'dropped text');
    assert.strictEqual(await m.sendDropped('hush', [], [], true), true);
    assert.strictEqual(m.last, 'last_secret');
    assert.strictEqual(await m.sendDropped('', [], []), false);
    const dir = folder();
    const a = path.join(dir, 'a.txt');
    fs.writeFileSync(a, 'abc');
    assert.strictEqual(await m.sendDropped('', [a], ['text/plain']), true);
    assert.strictEqual(m.error, '');
    // A file that is not there: nothing readable to send.
    assert.strictEqual(await m.sendDropped('', [path.join(dir, 'gone')], ['text/plain']), false);
    assert.ok(m.error.startsWith('error_share_nothing'));
    const paste = await m.copyForPaste([a], ['text/plain']);
    assert.match(paste.ok, /^[0-9a-f]{64}$/);
  });

  it('turns sync off and on, and away from home', async () => {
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
    // On, with no hub yet: waiting.
    assert.strictEqual(m.awayStatus, 'waiting');
    await m.setAway(false);
    assert.strictEqual(m.awayOn, false);
    assert.strictEqual(m.awayStatus, 'off');
  });

  it('arranges the tiles and listens for a pairing window', async () => {
    const m = await opened('member');
    // The fake keeps no arrangement: unavailable.
    const f = await m.arrange({ op: 'move', item: { device: MAC } });
    assert.strictEqual(f.code, 'engine/unavailable');
    assert.strictEqual(await m.listen(), undefined);
    assert.strictEqual(await m.listen(), undefined);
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
    while (!m.running) await new Promise((r) => later(r, 5));
    assert.strictEqual(m.role, 'root');
    assert.strictEqual(group, 1);
  });

  it('refuses a process the fake does not have', async () => {
    const m = await opened('member');
    const r = await m.openProcess({ admitRequest: {} }, 'admit', () => {});
    assert.strictEqual(r.failure.code, 'engine/unavailable');
  });

  it('stops, and a stopped engine answers no request', async () => {
    const m = await opened('member');
    await m.stop();
    await m.stop();
    const r = await m.req({ engineStatus: {} }, 'status');
    assert.strictEqual(r.failure.message, 'error_not_running');
    assert.strictEqual((await m.setGroupKey(new Uint8Array(0))).message, 'error_not_running');
    m.setForeground(true);
    m.setForeground(false);
  });
});

const id = (h) => Buffer.from(h, 'hex');
const done = () => ({ done: {} });

describe('the phone on a scripted engine', () => {
  it('reads the group: removal, offers, notices, mutes and why', async () => {
    let listed = [
      { id: id(ME), name: 'Phone', self: true, online: true, kind: V1.DeviceKind.PHONE },
      { id: id(MAC), name: 'Mac', displayName: 'Desk', online: true, standing: { muted: true }, hubRank: 1, key: V1.KeyLevel.KEY_PROVEN },
      { id: id(OFFICE), name: '', online: true, offersAdmin: true, kind: V1.DeviceKind.WATCH, key: V1.KeyLevel.KEY_FILES },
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
    assert.deepStrictEqual(m.mutedPeers, [MAC]);
    assert.deepStrictEqual(m.offersAdmin, [OFFICE]);
    assert.strictEqual(m.devices[1].name, 'Desk');
    assert.strictEqual(m.devices[1].hub, true);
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
    assert.strictEqual(m.removed, false);
    assert.strictEqual(changed, 1);
    // The same list again changes nothing.
    await m.pollDevices();
    assert.strictEqual(changed, 1);
    // A list without this phone: removed, and two reads in a row make the leave due.
    listed = listed.slice(1);
    await m.pollDevices();
    assert.strictEqual(m.removed, true);
    assert.strictEqual(m.leaveDue, false);
    await m.pollDevices();
    assert.strictEqual(m.leaveDue, true);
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

  it('hands the group key by role, and a new one when the root took it back', async () => {
    const offers = [];
    let answer = refused('admin/taken_back');
    const { m, e } = onScript({
      hostGroupKey: (r) => { offers.push(r.offer); const a = answer; answer = done(); return a; },
    }, { role: 'member' });
    await m.handGroupKey();
    // The first offer was refused as taken back: a second with a new key.
    assert.deepStrictEqual(offers, [true, true]);
    assert.strictEqual(e.keysSet.length, 2);
    // Locked and other refusals only log.
    answer = refused('admin/locked');
    await m.handGroupKey();
    answer = refused('admin/not_offered');
    await m.handGroupKey();
    // In no role: no key at all.
    m.role = '';
    await m.handGroupKey();
    assert.strictEqual(e.keysSet.at(-1)[1].length, 0);
    // The root hands its key and offers nothing.
    m.role = 'root';
    await m.handGroupKey();
    assert.strictEqual(offers.at(-1), false);
  });

  it('a role that changes hands the key again and tells the pages', async () => {
    const { m, e } = onScript({ hostGroupKey: () => done() }, { role: 'member' });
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
    await new Promise((r) => later(r, 5));
    assert.ok(e.calls.includes('hostGroupKey'));
  });

  it('listens on the member port, else on any', async () => {
    const ports = [];
    const { m } = onScript({ hostListen: (r) => { ports.push(r.port); return r.port === 8764 ? refused('host/port') : { hostListen: { port: 7000 } }; } });
    assert.strictEqual(await m.listen(), undefined);
    assert.deepStrictEqual(ports, [8764, 0]);
    const none = onScript({ hostListen: () => refused('host/listen') });
    assert.strictEqual((await none.m.listen()).code, 'host/listen');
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
      hostGroupKey: () => done(),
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
    m.event(V1.Event.create({ groupChanged: { keyLevel: V1.KeyLevel.KEY_FILES } }));
    assert.strictEqual(m.keyLevel, 'files');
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
    // The log keeps the last 300 lines.
    for (let i = 0; i < 305; i++) m.logged(`line ${i}`);
    assert.strictEqual(m.recentLog.length, 300);
    assert.strictEqual(m.recentLog[0], 'line 5');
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
    // An image goes as a PNG.
    board.data = pasteData('pixelMap', { pixels: 1 });
    board.listeners.forEach((f) => f());
    assert.strictEqual(await m.sendPasteboard(), true);
    assert.deepStrictEqual(sent.at(-1), ['image', 'image/png']);
    assert.strictEqual(m.last, 'last_image');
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
    const i = onScript({ clipButton: () => ({ clipButton: { sends: true } }), clipSendMedia: () => refused('clip/big') });
    board.data = pasteData('pixelMap', {});
    assert.strictEqual(await i.m.sendPasteboard(), false);
    assert.match(i.m.error, /^refused clip\/big/);
    // An image over the limit never goes.
    images.png = new ArrayBuffer(M.MAX_SEND_BYTES + 1);
    assert.strictEqual(await i.m.sendPasteboard(), false);
    images.png = new Uint8Array([137, 80, 78, 71, 1, 2, 3]).buffer;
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
    assert.ok(web.asked[0].startsWith('https://cbb.tools/attest/'));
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

  it('away from home: waiting, at home, connecting, connected, relay and errors', () => {
    const m = new Member();
    m.devices = [{ id: MAC, name: 'Mac', online: true }, { id: OFFICE, name: 'Office', online: true, through: true }];
    m.readAway({ on: true });
    assert.strictEqual(m.awayStatus, 'waiting');
    m.readAway({ on: true, hub: { id: id(MAC) } });
    assert.strictEqual(m.awayStatus, 'home');
    assert.strictEqual(m.awayHub, 'Mac');
    m.readAway({ on: true, hub: { id: id(OFFICE) } });
    assert.strictEqual(m.awayStatus, 'connecting');
    m.readAway({ on: true, hub: { id: id('0b'.repeat(16)), name: 'Far' }, through: {} });
    assert.strictEqual(m.awayStatus, 'connected');
    assert.strictEqual(m.awayHub, 'Far');
    m.readAway({ on: false, error: 'away broke', detail: 'why', relay: { endpoint: 'relay:1', connected: true, online: 3, error: 'r', detail: 'rd' } });
    assert.strictEqual(m.awayStatus, 'off');
    assert.strictEqual(m.awayError, 'away broke\n\nwhy');
    assert.strictEqual(m.relayAt, 'relay:1');
    assert.strictEqual(m.relayConnected, true);
    assert.strictEqual(m.relayOnline, 3);
    assert.strictEqual(m.relayError, 'r\n\nrd');
    m.readAway(undefined);
    assert.strictEqual(m.awayError, '');
    assert.strictEqual(m.relayAt, '');
  });

  it('polls the server credentials\' period and shows what fails', async () => {
    const { m } = onScript({ awayStatus: () => ({ away: { periodDue: true, periodOverdue: true } }) });
    await m.poll();
    assert.strictEqual(m.periodDue, true);
    assert.strictEqual(m.periodOverdue, true);
    m.running = false;
    await m.poll();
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

  it('a group key the engine refuses is said', async () => {
    const { m } = onScript({ hostGroupKey: () => refused('host/key') });
    assert.strictEqual((await m.setGroupKey(new Uint8Array([1]), true)).code, 'host/key');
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
    assert.strictEqual(M.levelName(V1.KeyLevel.KEY_FILES), 'files');
    assert.strictEqual(M.levelName(undefined), 'hardware');
    assert.strictEqual(M.levelOf('proven'), V1.KeyLevel.KEY_PROVEN);
    assert.strictEqual(M.levelOf('files'), V1.KeyLevel.KEY_FILES);
    assert.strictEqual(M.levelOf('x'), V1.KeyLevel.KEY_HARDWARE);
  });

  it('a device as the pages read it', () => {
    const d = M.deviceOf({ id: id(MAC), name: 'Mac', unlisted: true, mac: 'aa', mode: 'leaf', version: '0.6', osVersion: '15' });
    assert.strictEqual(d.listed, false);
    assert.strictEqual(d.role, 'member');
    assert.strictEqual(d.keys, '');
    assert.strictEqual(d.mac, 'aa');
    assert.strictEqual(d.mode, 'leaf');
    assert.deepStrictEqual(d.caps, []);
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
