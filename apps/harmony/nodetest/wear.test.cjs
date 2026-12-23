// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The watch's own pieces below its link (wearable/src/main/ets), under Node
// with shim.cjs (run.sh): Wear Engine's P2P link with a stand-in Wear
// Engine, the admin key with a stand-in HUKS, the watch's messages, how it
// shows a failure and its words.
'use strict';
const assert = require('node:assert');
const path = require('node:path');
const { describe, it } = require('node:test');

// The stand-ins, before the code that imports them loads.
const OK = { ok: true };
const wearKit = {
  wearEngine: {
    DeviceCategory: { WATCH: 'watch' },
    P2pResultCode: { COMMUNICATION_SUCCESS: OK },
    getP2pClient: () => { throw new Error('the test gives the client'); },
    getDeviceClient: () => { throw new Error('the test gives the devices'); },
  },
};
const huksCalls = [];
let huksOut = new Uint8Array([1, 2, 3]);
let huksHas = true;
const huks = new Proxy({
  isKeyItemExist: async (alias) => { huksCalls.push(['exists', alias]); return huksHas; },
  deleteKeyItem: async (alias) => { huksCalls.push(['delete', alias]); },
  generateKeyItem: async (alias, o) => { huksCalls.push(['generate', alias, o.properties.length]); },
  exportKeyItem: async () => ({ outData: huksOut }),
  initSession: async (alias, o) => { huksCalls.push(['init', alias, o.properties.length]); return { handle: 7 }; },
  finishSession: async (handle, o) => { huksCalls.push(['finish', handle, Buffer.from(o.inData).toString()]); return { outData: huksOut }; },
}, { get: (t, k) => (k in t ? t[k] : new Proxy({}, { get: (_, n) => String(n) })) });
globalThis.cbbKits = { '@kit.WearEngine': wearKit, '@kit.UniversalKeystoreKit': { huks } };

const { out } = require('./shim.cjs');
const bytes = (o) => new Uint8Array(Buffer.from(typeof o === 'string' ? o : JSON.stringify(o)));

// The phone's app keeps the same Wear, WatchState, Errors and Text as the
// watch's (entry/src/main/ets/common, core): both copies are tested alike.
for (const where of ['wearable', 'entry']) {
const ets = path.join(out, `${where}/src/main/ets`);
const { Wear } = require(path.join(ets, 'common/Wear.js'));
const ws = require(path.join(ets, 'common/WatchState.js'));
const { Errors, Failure } = require(path.join(ets, 'core/Errors.js'));
const text = require(path.join(ets, 'core/Text.js'));
const adminKey = where === 'wearable' ? require(path.join(ets, 'model/AdminKey.js')) : undefined;

// A Wear with a stand-in client and devices; log holds their calls.
function wear(found, installed = true) {
  const w = new Wear();
  const log = [];
  w.devices = { getConnectedDevices: async () => found };
  w.client = {
    isRemoteAppInstalled: async (id) => { log.push(['installed', id]); return installed; },
    registerMessageReceiver: async (id, _p, r) => { log.push(['register', id]); w.got = r; },
    unregisterMessageReceiver: async (id) => { log.push(['unregister', id]); },
    sendMessage: async (id, _p, m) => { log.push(['send', id, Buffer.from(m.content).toString()]); return { code: w.code }; },
  };
  w.code = OK;
  return { w, log };
}

describe(`watch pieces (${where})`, () => {
  it('links with the first watch that has CBB, once', async () => {
    const got = [];
    const { w, log } = wear([{ randomId: 'p1', category: 'phone' }, { randomId: 'w1', category: 'watch', model: 'Watch 5' }]);
    assert.strictEqual(await w.connect({}, true, (d) => got.push(Buffer.from(d).toString())), true);
    assert.strictEqual(w.reachable, true);
    w.got({ content: bytes('hi') });
    assert.deepStrictEqual(got, ['hi']);
    assert.strictEqual(await w.connect({}, true, () => {}), true);
    assert.deepStrictEqual(log, [['installed', 'w1'], ['register', 'w1']]);
    assert.strictEqual(await w.send(bytes('x')), true);
    w.code = { ok: false };
    assert.strictEqual(await w.send(bytes('y')), false);
    await w.close();
    assert.strictEqual(w.reachable, false);
    assert.strictEqual(await w.send(bytes('z')), false, 'sent after close');
    assert.deepStrictEqual(log.slice(2), [['send', 'w1', 'x'], ['send', 'w1', 'y'], ['unregister', 'w1']]);
  });

  it('takes a smart watch of another category, the phone from the watch, and none without CBB', async () => {
    assert.strictEqual(await wear([{ randomId: 'w2', category: 'other', isSmartWatch: true }]).w.connect({}, true, () => {}), true);
    assert.strictEqual(await wear([{ randomId: 'p1', category: 'phone' }]).w.connect({}, false, () => {}), true);
    assert.strictEqual(await wear([{ randomId: 'p1', category: 'phone' }]).w.connect({}, true, () => {}), false);
    assert.strictEqual(await wear([]).w.connect({}, false, () => {}), false);
    const { w, log } = wear([{ randomId: 'w3', category: 'watch' }], false);
    assert.strictEqual(await w.connect({}, true, () => {}), false);
    assert.deepStrictEqual(log, [['installed', 'w3']]);
  });

  it('is unreachable after Wear Engine fails', async () => {
    const { w } = wear([{ randomId: 'w1', category: 'watch' }]);
    w.devices.getConnectedDevices = async () => { throw Object.assign(new Error('no permission'), { code: 1008500001 }); };
    assert.strictEqual(await w.connect({}, true, () => {}), false);
    assert.strictEqual(w.reachable, false);
    const fresh = new Wear();
    assert.strictEqual(await fresh.connect({}, true, () => {}), false, 'connected without a client');
    const s = wear([{ randomId: 'w1', category: 'watch' }]);
    await s.w.connect({}, true, () => {});
    s.w.client.sendMessage = async () => { throw new Error('gone'); };
    assert.strictEqual(await s.w.send(bytes('x')), false);
    assert.strictEqual(s.w.reachable, false);
    s.w.client.unregisterMessageReceiver = async () => { throw new Error('gone'); };
    await s.w.close();
    assert.strictEqual(s.w.peer, '');
  });

  it('reads only the messages it knows, in parts that fit', () => {
    assert.strictEqual(ws.decodeAsk(bytes({ type: 'act', on: true })).type, 'act');
    assert.strictEqual(ws.decodeAsk(bytes({ type: 'later' })), undefined);
    assert.strictEqual(ws.decodeAsk(bytes('{')), undefined);
    assert.strictEqual(ws.decodeNote(bytes('{')), undefined);
    assert.strictEqual(ws.decodeState(bytes('{')), undefined);
    const body = new Uint8Array(ws.PART_BYTES * 2 + 1).fill(65);
    const notes = ws.signNotes(body);
    assert.deepStrictEqual(notes.map((n) => [n.part, n.parts]), [[0, 3], [1, 3], [2, 3]]);
    assert.strictEqual(Buffer.concat(notes.map((n) => Buffer.from(n.data, 'base64'))).length, body.length);
    assert.deepStrictEqual(ws.signNotes(new Uint8Array(0)).map((n) => [n.part, n.parts, n.data]), [[0, 1, '']]);
  });

  it('fits the state in one message, the events first, then devices from the end', () => {
    const dev = (i) => ({ id: `d${i}`, name: `device ${i}`, form: 'computer', online: true, collection: '', phone: false, actions: [] });
    const s = {
      type: 'state', group: true, devices: Array.from({ length: 12 }, (_, i) => dev(i)), more: 0, online: 12, total: 12,
      sync: true, away: 'off', events: Array.from({ length: 10 }, (_, i) => `event ${i} `.repeat(4)), admin: false, signs: true,
    };
    const fitted = JSON.parse(Buffer.from(ws.fit(s)).toString());
    assert.ok(Buffer.byteLength(JSON.stringify(fitted)) <= ws.MAX_MESSAGE);
    assert.deepStrictEqual(fitted.events, []);
    assert.strictEqual(fitted.more, 12 - fitted.devices.length);
    assert.deepStrictEqual(fitted.devices, s.devices.slice(0, fitted.devices.length));
    const small = { ...s, devices: [dev(1)], events: ['e'] };
    assert.deepStrictEqual(JSON.parse(Buffer.from(ws.fit(small)).toString()), small);
  });

  it('a watch is online to itself', () => {
    const s = { online: 1, devices: [{ id: 'mac', online: true }, { id: 'watch', online: false }, { id: 'pi', online: false }] };
    assert.deepStrictEqual(ws.shownOn(s, 'watch').devices.map((d) => d.online), [true, true, false]);
    assert.strictEqual(s.online, 2);
    assert.strictEqual(ws.shownOn(s, 'watch').online, 2);
    assert.strictEqual(ws.shownOn(s, '').online, 2);
  });

  it('shows a failure with its details in a debug build, and names an unexpected one', async () => {
    assert.strictEqual(Errors.shown(new Failure('Not sent.', 'wear: gone')), 'Not sent.\n\nwear: gone');
    assert.strictEqual(Errors.shown(new Failure('Not sent.', '')), 'Not sent.');
    const f = new Failure('m', 'd', 'group/refused', 'e');
    assert.deepStrictEqual([f.code, f.engineDetails], ['group/refused', 'e']);
    assert.strictEqual(Errors.unexpected('x', Object.assign(new TypeError('bad'), { code: 401 })).details, 'TypeError 401: bad');
    assert.strictEqual(Errors.unexpected('x', 'plain').details, 'Error: plain');
    await Errors.setShowDetails(true);
    const kept = new Map();
    Errors.init({ getSync: (k, d) => (kept.has(k) ? kept.get(k) : d), putSync: (k, v) => kept.set(k, v), flush: async () => {} });
    await Errors.setShowDetails(true);
    assert.strictEqual(kept.get('show_details'), true);
    assert.strictEqual(Errors.showDetails(), true);
  });

  it('says its words from the resources, or their names', () => {
    assert.strictEqual(text.t('watch_none'), 'watch_none');
    text.setResources({ getStringByNameSync: (n, ...a) => `${n}:${a.join(',')}` });
    assert.strictEqual(text.t('watch_left', 2), 'watch_left:2');
    text.setResources({ getStringByNameSync: () => { throw new Error('no such string'); } });
    assert.strictEqual(text.t('watch_gone'), 'watch_gone');
  });

  // The admin key is the watch's own (model/AdminKey.ets).
  (adminKey !== undefined ? it : () => {})('makes its admin key in HUKS, needing a screen lock, and signs with it', async () => {
    huksCalls.length = 0;
    assert.strictEqual(await adminKey.makeKey(), 'AQID');
    assert.deepStrictEqual(huksCalls, [['exists', 'cbb_watch_admin'], ['delete', 'cbb_watch_admin'], ['generate', 'cbb_watch_admin', 5]]);
    huksHas = false;
    huksCalls.length = 0;
    await adminKey.makeKey();
    assert.deepStrictEqual(huksCalls.map((c) => c[0]), ['exists', 'generate']);
    assert.strictEqual(await adminKey.sign(bytes('body')), 'AQID');
    assert.deepStrictEqual(huksCalls.slice(2), [['init', 'cbb_watch_admin', 4], ['finish', 7, 'body']]);
    huksOut = new Uint8Array(0);
    await assert.rejects(adminKey.makeKey(), /exported no public key/);
    await assert.rejects(adminKey.sign(bytes('body')), /made no signature/);
  });
});
}
