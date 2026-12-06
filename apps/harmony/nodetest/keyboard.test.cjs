// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone as a Bluetooth LE keyboard (model/Keyboard.ets), under Node
// with shim.cjs (run.sh): a stand-in Bluetooth stack and permission
// manager, and the real core's keyboard call. The values come from HID
// over GATT and the HID usage tables (a keyboard's 'a' is usage 0x04, Left
// Shift the modifier bit 0x02) and the model's comments.
'use strict';
const assert = require('node:assert');
const path = require('node:path');
const { describe, it, afterEach } = require('node:test');

const { later, prefs, until } = require('./kits.cjs');

// The Bluetooth stack: what the server served, what it answered and sent.
const bt = { state: 2, stateFails: null, createFails: null, advertiseFails: null, stopFails: null, closeFails: null, names: {}, notifyFails: null };
let server;
function newServer() {
  const s = {
    handlers: {}, services: [], responses: [], notified: [], removed: [], closed: false, respondFails: null,
    on: (ev, f) => { s.handlers[ev] = f; },
    off: (ev) => { delete s.handlers[ev]; },
    addService: (svc) => { s.services.push(svc); },
    removeService: (uuid) => { s.removed.push(uuid); },
    close: () => { if (bt.closeFails) throw bt.closeFails; s.closed = true; },
    sendResponse: (r) => { if (s.respondFails) throw s.respondFails; s.responses.push(r); },
    notifyCharacteristicChanged: async (id, c) => { if (bt.notifyFails) throw bt.notifyFails; s.notified.push([id, c.characteristicUuid, Buffer.from(c.characteristicValue).toString('hex')]); },
  };
  return s;
}
const advertised = [];
const connectivity = {
  access: { BluetoothState: { STATE_ON: 2 }, getState: () => { if (bt.stateFails) throw bt.stateFails; return bt.state; } },
  ble: {
    createGattServer: () => { if (bt.createFails) throw bt.createFails; server = newServer(); return server; },
    startAdvertising: (settings, data) => { if (bt.advertiseFails) throw bt.advertiseFails; advertised.push([settings, data]); },
    stopAdvertising: () => { if (bt.stopFails) throw bt.stopFails; },
  },
  connection: { getRemoteDeviceName: (id) => { if (!(id in bt.names)) throw new Error('unknown'); return bt.names[id]; } },
  constant: { ProfileConnectionState: { STATE_DISCONNECTED: 0, STATE_CONNECTED: 2 } },
};
// The permission: granted, or what the person answers when asked.
const perm = { granted: false, answer: -1, fails: null, asked: 0 };
const abilityKit = {
  abilityAccessCtrl: {
    GrantStatus: { PERMISSION_GRANTED: 0 },
    createAtManager: () => ({
      checkAccessTokenSync: () => { if (perm.fails) throw perm.fails; return perm.granted ? 0 : -1; },
      requestPermissionsFromUser: async () => { perm.asked++; return { authResults: [perm.answer] }; },
    }),
  },
};
globalThis.cbbKits = { ...globalThis.cbbKits, '@kit.ConnectivityKit': connectivity, '@kit.AbilityKit': abilityKit };

const { out } = require('./shim.cjs');
const K = require(path.join(out, 'entry/src/main/ets/model/Keyboard.js'));
const { Keyboard, sig } = K;

const context = { applicationInfo: { accessTokenId: 1 } };
const REPORT = sig('2a4d');
const BOOT_INPUT = sig('2a22');
const PROTOCOL = sig('2a4e');
const CCCD = sig('2902');
const REPORT_REF = sig('2908');

afterEach(() => {
  Object.assign(bt, { state: 2, stateFails: null, createFails: null, advertiseFails: null, stopFails: null, closeFails: null, names: {}, notifyFails: null });
  Object.assign(perm, { granted: false, answer: -1, fails: null, asked: 0 });
});

// A keyboard turned on, serving, its settings in p.
async function serving(p = prefs()) {
  perm.granted = true;
  const k = new Keyboard();
  k.init(p, context);
  k.setOn(true);
  await until(() => k.state !== 'starting');
  return k;
}

// A host that connects and listens to the input report.
function host(id) {
  server.handlers.connectionStateChange({ deviceId: id, state: 2 });
  server.handlers.descriptorWrite({ deviceId: id, transId: 1, characteristicUuid: REPORT, descriptorUuid: CCCD, value: new Uint8Array([1, 0]).buffer, needRsp: true });
}

describe('the phone as a Bluetooth keyboard', () => {
  it('a 16-bit UUID of the Bluetooth SIG', () => {
    assert.strictEqual(sig('1812'), '00001812-0000-1000-8000-00805F9B34FB');
  });

  it('keeps its settings within their bounds', () => {
    const p = prefs();
    const k = new Keyboard();
    k.init(p, context);
    assert.strictEqual(k.on, false);
    assert.strictEqual(k.layout, 'us');
    assert.strictEqual(k.rate, 20);
    k.setLayout('ru');
    assert.strictEqual(p.values.get('keyboard_layout'), 'ru');
    k.setLayout('de');
    assert.strictEqual(k.layout, 'us');
    k.setRate(1);
    assert.strictEqual(k.rate, K.MIN_RATE);
    k.setRate(1000);
    assert.strictEqual(k.rate, K.MAX_RATE);
    p.values.set('keyboard_layout', 'xx');
    p.values.set('keyboard_rate', 0);
    const again = new Keyboard();
    again.init(p, context);
    assert.strictEqual(again.layout, 'us');
    assert.strictEqual(again.rate, K.MIN_RATE);
    k.setOn(false);
    assert.strictEqual(k.state, 'off');
  });

  it('serves HID over GATT, the battery and the device information', async () => {
    const p = prefs();
    const k = await serving(p);
    assert.strictEqual(k.state, 'ready');
    assert.strictEqual(p.values.get('keyboard_on'), true);
    assert.deepStrictEqual(server.services.map((s) => s.serviceUuid), [sig('1812'), sig('180f'), sig('180a')]);
    const hid = server.services[0].characteristics;
    // The input report has its report reference (ID 0, input) and its CCCD.
    const report = hid.find((c) => c.characteristicUuid === REPORT);
    assert.deepStrictEqual(report.descriptors.map((d) => d.descriptorUuid), [REPORT_REF, CCCD]);
    assert.strictEqual(Buffer.from(report.descriptors[0].descriptorValue).toString('hex'), '0001');
    assert.strictEqual(report.permissions.readEncrypted, true);
    // HID information: HID 1.11, no country, normally connectable.
    assert.strictEqual(Buffer.from(hid.find((c) => c.characteristicUuid === sig('2a4a')).characteristicValue).toString('hex'), '11010002');
    // The report map comes from the core.
    assert.ok(hid.find((c) => c.characteristicUuid === sig('2a4b')).characteristicValue.byteLength > 20);
    const control = hid.find((c) => c.characteristicUuid === sig('2a4c'));
    assert.deepStrictEqual(control.permissions, { read: true, write: true });
    assert.strictEqual(advertised.at(-1)[0].connectable, true);
    assert.deepStrictEqual(advertised.at(-1)[1].serviceUuids, [sig('1812')]);
    // A second start while serving does nothing.
    await k.start(true);
    assert.strictEqual(server.services.length, 3);
    k.setOn(true);
    k.setOn(false);
    assert.strictEqual(k.state, 'off');
    assert.strictEqual(server.closed, true);
  });

  it('answers the host\'s reads and writes', async () => {
    const k = await serving();
    const read = (uuid, offset = 0) => {
      server.handlers.characteristicRead({ deviceId: 'h', transId: 7, offset, characteristicUuid: uuid });
      return Buffer.from(server.responses.at(-1).value).toString('hex');
    };
    assert.strictEqual(read(sig('2a4a')), '11010002');
    assert.strictEqual(read(sig('2a4a'), 2), '0002');
    assert.strictEqual(read(PROTOCOL), '01');
    assert.strictEqual(read(sig('2a19')), '64');
    assert.strictEqual(read(sig('2a50')), '026b1d46010001');
    assert.strictEqual(read(sig('2a32')), '00');
    assert.strictEqual(read(REPORT), '0000000000000000');
    assert.ok(read(sig('2a4b').toLowerCase()).length > 40);
    // The boot protocol, once a host asks for it.
    server.handlers.characteristicWrite({ deviceId: 'h', transId: 8, characteristicUuid: PROTOCOL, value: new Uint8Array([0]).buffer, needRsp: true });
    assert.strictEqual(read(PROTOCOL), '00');
    const answered = server.responses.length;
    server.handlers.characteristicWrite({ deviceId: 'h', transId: 9, characteristicUuid: sig('2a4c'), value: new ArrayBuffer(0), needRsp: false });
    assert.strictEqual(server.responses.length, answered);
    // The descriptors: the report reference and whether the host listens.
    server.handlers.descriptorRead({ deviceId: 'h', transId: 10, offset: 0, descriptorUuid: REPORT_REF });
    assert.strictEqual(Buffer.from(server.responses.at(-1).value).toString('hex'), '0001');
    server.handlers.descriptorRead({ deviceId: 'h', transId: 11, offset: 0, descriptorUuid: CCCD });
    assert.strictEqual(Buffer.from(server.responses.at(-1).value).toString('hex'), '0000');
    host('h');
    assert.strictEqual(k.state, 'connected');
    server.handlers.descriptorRead({ deviceId: 'h', transId: 12, offset: 0, descriptorUuid: CCCD });
    assert.strictEqual(Buffer.from(server.responses.at(-1).value).toString('hex'), '0100');
    server.handlers.descriptorRead({ deviceId: 'h', transId: 13, offset: 0, descriptorUuid: sig('2901') });
    assert.strictEqual(Buffer.from(server.responses.at(-1).value).toString('hex'), '0000');
    // The boot input's CCCD counts too; another descriptor does not.
    server.handlers.descriptorWrite({ deviceId: 'g', transId: 14, characteristicUuid: BOOT_INPUT, descriptorUuid: CCCD, value: new Uint8Array([1]).buffer, needRsp: false });
    server.handlers.descriptorWrite({ deviceId: 'x', transId: 15, characteristicUuid: sig('2a19'), descriptorUuid: CCCD, value: new Uint8Array([1]).buffer, needRsp: false });
    assert.strictEqual(k.listening.size, 2);
    // A host that goes away takes no more reports.
    server.handlers.connectionStateChange({ deviceId: 'h', state: 0 });
    server.handlers.connectionStateChange({ deviceId: 'g', state: 0 });
    server.handlers.connectionStateChange({ deviceId: 'g', state: 1 });
    assert.strictEqual(k.state, 'ready');
    // An answer the stack refuses is only logged.
    server.respondFails = new Error('gone');
    read(PROTOCOL);
  });

  it('types a text on the host, a key down and up for each character', async () => {
    const k = await serving();
    k.setRate(60);
    host('h');
    bt.names.h = 'Living room TV';
    assert.strictEqual(k.host(), 'Living room TV');
    k.type('aA');
    assert.strictEqual(k.typing, true);
    k.type('again');
    await until(() => !k.typing);
    assert.strictEqual(k.typed, 'typed');
    const reports = server.notified.map((n) => n[2]);
    // 'a' is usage 0x04; 'A' the same key with Left Shift.
    assert.deepStrictEqual(reports, [
      '0000040000000000', '0000000000000000',
      '0200040000000000', '0000000000000000',
    ]);
    assert.ok(server.notified.every((n) => n[0] === 'h' && n[1] === REPORT));
    // The boot protocol's reports go to the boot input.
    server.handlers.characteristicWrite({ deviceId: 'h', transId: 1, characteristicUuid: PROTOCOL, value: new Uint8Array([0]).buffer, needRsp: false });
    server.notified = [];
    k.type('a');
    await until(() => !k.typing);
    assert.strictEqual(server.notified[0][1], BOOT_INPUT);
    bt.names = {};
    assert.strictEqual(k.host(), '');
  });

  it('says why a text is not typed', async () => {
    const k = await serving();
    k.type('a');
    assert.strictEqual(k.typed, 'keyboard_no_host');
    host('h');
    k.type('');
    assert.strictEqual(k.typed, 'paste_clipboard_empty');
    k.type('x'.repeat(K.MAX_CHARS + 1));
    assert.strictEqual(k.typed, 'keyboard_too_long');
    // A character the US layout has no key for.
    k.type('a\u0436');
    assert.strictEqual(k.typed, 'keyboard_untypeable');
    // A host that stops answering mid-way.
    k.setRate(60);
    bt.notifyFails = new Error('gone');
    k.type('abc');
    await until(() => !k.typing);
    assert.strictEqual(k.typed, 'keyboard_went_away');
    assert.strictEqual(new Keyboard().host(), '');
  });

  it('types in the Russian layout', async () => {
    const k = await serving();
    k.setLayout('ru');
    k.setRate(60);
    host('h');
    // The Russian letter at the US 'f' key (usage 0x09).
    k.type('\u0430');
    await until(() => !k.typing);
    assert.strictEqual(k.typed, 'typed');
    assert.strictEqual(server.notified[0][2], '0000090000000000');
  });

  it('asks for Bluetooth, and says when it may not or is off', async () => {
    const k = new Keyboard();
    const p = prefs();
    k.init(p, context);
    perm.answer = -1;
    k.setOn(true);
    await until(() => k.state === 'failed');
    assert.strictEqual(perm.asked, 1);
    assert.strictEqual(k.denied, true);
    assert.match(k.error, /^keyboard_no_permission/);
    perm.answer = 0;
    k.retry();
    await until(() => k.state !== 'starting');
    assert.strictEqual(k.state, 'ready');
    k.setOn(false);
    // Started with the app, the system is not asked.
    p.values.set('keyboard_on', true);
    perm.answer = 0;
    const quiet = new Keyboard();
    quiet.init(p, context);
    await until(() => quiet.state !== 'starting');
    assert.strictEqual(quiet.state, 'failed');
    assert.strictEqual(perm.asked, 2);
    // Without a context, or when the check throws: not allowed.
    const none = new Keyboard();
    none.init(prefs(), undefined);
    none.setOn(true);
    await until(() => none.state === 'failed');
    perm.fails = new Error('no token');
    const thrown = new Keyboard();
    thrown.init(prefs(), context);
    thrown.setOn(true);
    await until(() => thrown.state === 'failed');
    perm.fails = null;
    perm.granted = true;
    bt.state = 0;
    const off = new Keyboard();
    off.init(prefs(), context);
    off.setOn(true);
    await until(() => off.state === 'failed');
    assert.match(off.error, /^keyboard_bluetooth_off/);
    bt.state = 2;
    bt.stateFails = new Error('no adapter');
    off.retry();
    await until(() => off.state === 'failed');
    assert.match(off.error, /^keyboard_refused/);
  });

  it('says when the stack refuses to serve or advertise, and closes what it opened', async () => {
    perm.granted = true;
    bt.createFails = new Error('no server');
    const k = new Keyboard();
    k.init(prefs(), context);
    k.setOn(true);
    await until(() => k.state === 'failed');
    assert.match(k.error, /^keyboard_refused/);
    bt.createFails = null;
    bt.advertiseFails = new Error('busy');
    k.retry();
    await until(() => k.state === 'failed');
    assert.match(k.error, /^keyboard_refused\n\nError: busy/);
    assert.strictEqual(server.closed, true);
    bt.advertiseFails = null;
    k.retry();
    await until(() => k.state === 'ready');
    bt.stopFails = new Error('stop');
    bt.closeFails = new Error('close');
    k.setOn(false);
    assert.strictEqual(k.state, 'off');
  });
});
