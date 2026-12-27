// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The recovery key on a YubiKey (common/YubiKey.ets) and the app's steps
// that use it (model/AppModel.ets: findCard, sealOnCard, openCard), under
// Node with shim.cjs (run.sh): stand-ins for NFC reader mode and the USB
// host, and the native module's setCard caught to drive the bytes. The
// values come from CCID over USB (the smart card class 0x0B, bulk
// endpoints), the model's comments and the core's PIV messages.
'use strict';
const assert = require('node:assert');
const path = require('node:path');
const { describe, it, afterEach } = require('node:test');

const { later, prefs, until } = require('./kits.cjs');

// What the phone has: its system capabilities, NFC, and the USB devices.
const phone = { caps: new Set(['SystemCapability.USB.USBManager', 'SystemCapability.Communication.NFC.Tag']), nfc: true, nfcOn: true };
globalThis.canIUse = (cap) => phone.caps.has(cap);
const tagOn = { handler: null, onFails: null, offFails: null, isoFails: null, transmitted: [], resetFails: null };
const connectivity = {
  nfcController: { NfcState: { STATE_ON: 3 }, isNfcAvailable: () => phone.nfc, getNfcState: () => (phone.nfcOn ? 3 : 1) },
  tag: {
    NFC_A: 1, NFC_B: 2,
    on: (_ev, _el, _techs, f) => { if (tagOn.onFails) throw tagOn.onFails; tagOn.handler = f; },
    off: () => { if (tagOn.offFails) throw tagOn.offFails; tagOn.handler = null; },
    getIsoDep: () => {
      if (tagOn.isoFails) throw tagOn.isoFails;
      return {
        connect: () => {}, setTimeout: () => {},
        transmit: async (apdu) => { tagOn.transmitted.push(apdu); return [0x90, 0x00]; },
        resetConnection: () => { if (tagOn.resetFails) throw tagOn.resetFails; },
      };
    },
  },
};
const usb = { devices: [], listFails: null, right: true, granted: true, claim: 0, releaseFails: null, written: [], reads: [], wrote: null };
const ccid = (endpoints) => ({ name: 'yk', configs: [{ interfaces: [{ clazz: 3 }, { clazz: 0x0b, endpoints }] }] });
const BULK = [{ type: 2, direction: 0x80 }, { type: 2, direction: 0 }, { type: 3, direction: 0x80 }];
const usbManager = {
  USBRequestDirection: { USB_REQUEST_DIR_FROM_DEVICE: 0x80 },
  getDevices: () => { if (usb.listFails) throw usb.listFails; return usb.devices; },
  hasRight: () => usb.right,
  requestRight: async () => usb.granted,
  connectDevice: () => ({ pipe: 1 }),
  claimInterface: () => usb.claim,
  bulkTransfer: async (_pipe, ep, buf) => {
    if (ep.direction === 0) {
      usb.written.push(Buffer.from(buf).toString('hex'));
      return usb.wrote ?? buf.length;
    }
    const r = usb.reads.shift();
    if (r instanceof Error) throw r;
    if (r === undefined) return -1;
    buf.set(r);
    return r.length;
  },
  releaseInterface: () => { if (usb.releaseFails) throw usb.releaseFails; },
  closePipe: () => {},
};
globalThis.cbbKits = {
  ...globalThis.cbbKits,
  '@kit.ConnectivityKit': connectivity,
  '@kit.BasicServicesKit': { ...globalThis.cbbKits['@kit.BasicServicesKit'], usbManager },
};

const { out } = require('./shim.cjs');
const native = require('libcbb_napi.so');
let card = null;
native.setCard = (f, onUsb) => { card = { f, onUsb }; };
const ets = path.join(out, 'entry/src/main/ets');
const Y = require(path.join(ets, 'common/YubiKey.js'));
const { AppModel } = require(path.join(ets, 'model/AppModel.js'));
const { Membership } = require(path.join(ets, 'core/Membership.js'));
const { Failure } = require(path.join(ets, 'core/Errors.js'));
const { Result } = require(path.join(ets, 'core/Core.js'));
const { cbb } = require(path.join(ets, 'api/cbb.js'));

const context = { abilityInfo: { bundleName: 'tools.cbb', name: 'EntryAbility', moduleName: 'entry' } };

afterEach(() => {
  phone.caps = new Set(['SystemCapability.USB.USBManager', 'SystemCapability.Communication.NFC.Tag']);
  phone.nfc = phone.nfcOn = true;
  Object.assign(tagOn, { handler: null, onFails: null, offFails: null, isoFails: null, transmitted: [], resetFails: null });
  Object.assign(usb, { devices: [], listFails: null, right: true, granted: true, claim: 0, releaseFails: null, written: [], reads: [], wrote: null });
  card = null;
});

describe('the recovery key on a YubiKey', () => {
  it('a failure of the core\'s PIV in the person\'s words', () => {
    const cases = [
      ['the PIN is blocked', 'error_yubikey_blocked'],
      ['wrong PIN, 2 tries left', 'error_yubikey_wrong_pin'],
      ['a PIN has 6 to 8 digits', 'error_yubikey_wrong_pin'],
      ['needs firmware 5.3', 'error_yubikey_old'],
      ['the YubiKey holds no recovery key', 'error_yubikey_no_key'],
      ['the YubiKey already holds this group\'s recovery key', 'error_yubikey_holds_one'],
      ['no retired PIV slot is free', 'error_yubikey_no_free_slot'],
      ['two recovery keys of the group', 'error_yubikey_two_slots'],
      ['this YubiKey holds several recovery keys, in the slots 82, 83', 'error_yubikey_two_slots'],
      ['the management key is not the default', 'error_yubikey_management_key'],
      ['something else', 'error_yubikey'],
    ];
    for (const [details, shown] of cases) {
      const f = Y.cardFailure(new Failure('Refused.', details));
      assert.strictEqual(f.message, shown, details);
      assert.strictEqual(f.details, `${details} (Refused.)`);
    }
  });

  it('the phone reaches a card over NFC or USB', () => {
    assert.strictEqual(Y.canReachCard(), true);
    phone.caps = new Set();
    assert.strictEqual(Y.canReachCard(), false);
    phone.caps = new Set(['SystemCapability.Communication.NFC.Tag']);
    phone.nfc = false;
    assert.strictEqual(Y.canReachCard(), false);
  });

  it('a phone with neither NFC nor USB host, or NFC off', async () => {
    phone.caps = new Set();
    let r = await Y.withCard(context, async () => 'x');
    assert.strictEqual(r.failure.message, 'error_no_nfc');
    phone.caps = new Set(['SystemCapability.Communication.NFC.Tag']);
    phone.nfcOn = false;
    r = await Y.withCard(context, async () => 'x');
    assert.strictEqual(r.failure.message, 'error_nfc_off');
  });

  it('a YubiKey plugged in: its CCID interface, its bulk endpoints, the bytes', async () => {
    usb.devices = [{ name: 'mouse', configs: [{ interfaces: [{ clazz: 3 }] }] }, ccid(BULK)];
    let plugged = 0;
    const r = await Y.withCard(context, async (transport) => {
      assert.strictEqual(card.onUsb, true);
      // A write goes out whole and answers one byte; a read answers a byte
      // and what came.
      assert.deepStrictEqual([...new Uint8Array(await card.f(new Uint8Array([1, 2, 3]).buffer))], [0]);
      usb.reads.push(new Uint8Array([0x80, 0x90]));
      assert.deepStrictEqual([...new Uint8Array(await card.f(new ArrayBuffer(0)))], [0, 0x80, 0x90]);
      // A read that times out while the YubiKey stays answers nothing.
      assert.deepStrictEqual([...new Uint8Array(await card.f(new ArrayBuffer(0)))], [0]);
      usb.reads.push(new Error('io'));
      assert.deepStrictEqual([...new Uint8Array(await card.f(new ArrayBuffer(0)))], [0]);
      // One that left ends the step.
      usb.devices = [];
      await assert.rejects(card.f(new ArrayBuffer(0)), /left the USB port/);
      usb.wrote = 1;
      await assert.rejects(card.f(new Uint8Array([1, 2]).buffer), /took 1 of 2 bytes/);
      return transport;
    }, () => plugged++);
    assert.strictEqual(r.failure, undefined);
    assert.strictEqual(r.answer, 'ccid_bulk');
    assert.strictEqual(plugged, 1);
    assert.deepStrictEqual(usb.written, ['010203', '0102']);
  });

  it('a YubiKey on USB that may not be used, or is not a usable reader', async () => {
    usb.devices = [ccid(BULK)];
    usb.right = false;
    usb.granted = false;
    let r = await Y.withCard(context, async () => 'x');
    assert.strictEqual(r.failure.message, 'error_yubikey_usb_denied');
    usb.granted = true;
    usb.devices = [ccid([{ type: 2, direction: 0x80 }])];
    r = await Y.withCard(context, async () => 'x');
    assert.match(r.failure.details, /no bulk endpoints/);
    usb.devices = [ccid(BULK)];
    usb.claim = -1;
    r = await Y.withCard(context, async () => 'x');
    assert.match(r.failure.details, /claiming the smart card interface: -1/);
    usb.claim = 0;
    usb.releaseFails = new Error('busy');
    r = await Y.withCard(context, async () => { throw new Failure('PIV refused', 'x'); });
    assert.strictEqual(r.failure.message, 'PIV refused');
    r = await Y.withCard(context, async () => { throw new Error('boom'); });
    assert.match(r.failure.details, /Error: boom/);
  });

  it('a YubiKey held to the phone: reader mode, IsoDep, the APDUs', async () => {
    const running = Y.withCard(context, async (transport) => {
      assert.strictEqual(card.onUsb, false);
      assert.deepStrictEqual([...new Uint8Array(await card.f(new Uint8Array([0, 0xa4]).buffer))], [0x90, 0x00]);
      return transport;
    });
    await until(() => tagOn.handler !== null);
    tagOn.handler(undefined, { uid: [1] });
    const r = await running;
    assert.strictEqual(r.answer, 'apdu');
    assert.deepStrictEqual(tagOn.transmitted, [[0, 0xa4]]);
    assert.strictEqual(tagOn.handler, null);
  });

  it('reader mode that fails, a tag without IsoDep, a closing that fails', async () => {
    let running = Y.withCard(context, async () => 'x');
    await until(() => tagOn.handler !== null);
    tagOn.handler({ code: 3100201, message: 'off' }, undefined);
    let r = await running;
    assert.match(r.failure.details, /reader mode: 3100201 off/);
    tagOn.isoFails = new Error('not IsoDep');
    running = Y.withCard(context, async () => 'x');
    await until(() => tagOn.handler !== null);
    tagOn.handler(undefined, {});
    r = await running;
    assert.match(r.failure.details, /no IsoDep/);
    tagOn.isoFails = null;
    tagOn.resetFails = new Error('gone');
    tagOn.offFails = new Error('gone');
    running = Y.withCard(context, async () => { throw new Error('mid-way'); });
    await until(() => tagOn.handler !== null);
    tagOn.handler(undefined, {});
    r = await running;
    assert.match(r.failure.details, /mid-way/);
  });

  it('reader mode the system refuses: USB alone, or nothing', async () => {
    tagOn.onFails = new Error('refused');
    phone.caps = new Set(['SystemCapability.Communication.NFC.Tag']);
    let r = await Y.withCard(context, async () => 'x');
    assert.match(r.failure.details, /Error: refused/);
    // With USB it waits for one plugged in.
    phone.caps = new Set(['SystemCapability.USB.USBManager', 'SystemCapability.Communication.NFC.Tag']);
    // The poll's timer keeps no process alive: the test waits on its own.
    r = undefined;
    Y.withCard(context, async (t) => t).then((x) => { r = x; });
    await new Promise((res) => later(res, 50));
    usb.devices = [ccid(BULK)];
    await until(() => r !== undefined);
    assert.strictEqual(r.answer, 'ccid_bulk');
    usb.listFails = new Error('no usb');
    assert.strictEqual(Y.canReachCard(), true);
  });
});

// An app on a scripted engine whose member runs a group, in the role
// membership gives.
function onScript(answers, membership) {
  const a = new AppModel();
  a.init(require('node:fs').mkdtempSync(path.join(require('node:os').tmpdir(), 'cbb-yk-')), prefs());
  a.membership = membership;
  a.member.engine = {
    call: async (request, what) => {
      const op = Object.keys(request).find((k) => request[k] !== undefined && k !== 'api' && k !== 'id');
      const f = answers[op];
      if (f === undefined) return Result.failed(new Failure('unavailable', `${what}: engine/unavailable`, 'engine/unavailable'));
      const r = await f(request[op]);
      return r instanceof Failure ? Result.failed(r) : Result.of(cbb.api.v1.Response.create(r));
    },
    keys: () => {},
    close: async () => {},
  };
  a.member.running = true;
  return a;
}

describe('the app\'s steps with a YubiKey', () => {
  it('finds a card: on USB true, none shows the failure', async () => {
    const a = onScript({}, undefined);
    usb.devices = [ccid(BULK)];
    assert.strictEqual(await a.findCard(context), true);
    usb.devices = [];
    phone.caps = new Set();
    assert.strictEqual(await a.findCard(context), undefined);
    assert.match(a.error, /^error_no_nfc/);
    a.busy = true;
    assert.strictEqual(await a.findCard(context), undefined);
  });

  it('seals the new group\'s recovery key on the card, which ends the creation', async () => {
    const answered = [];
    let answer = () => ({ done: {} });
    const a = onScript({ processAnswer: (r) => { answered.push(r.card); return answer(); }, processClose: () => ({ done: {} }) }, Membership.of('01', 'g', true));
    assert.strictEqual(await a.sealOnCard(context, '123456'), '');
    a.creating = 'p1';
    usb.devices = [ccid(BULK)];
    assert.strictEqual(await a.sealOnCard(context, '123456'), 'yubikey_sealed');
    assert.deepStrictEqual(answered.map((c) => [c.pin, c.transport]), [['123456', 'ccid_bulk']]);
    assert.strictEqual(a.creating, '');
    a.creating = 'p2';
    answer = () => new Failure('Refused.', 'wrong PIN', 'core/refused');
    assert.strictEqual(await a.sealOnCard(context, '000000'), '');
    assert.match(a.error, /^error_yubikey_wrong_pin/);
    usb.devices = [];
    phone.caps = new Set();
    assert.strictEqual(await a.sealOnCard(context, '000000'), '');
    assert.match(a.error, /^error_no_nfc/);
  });

  it('opens a change of root with the card, and ends it when the card fails', async () => {
    let answer = () => ({ done: {} });
    const closed = [];
    const a = onScript({
      processOpen: () => ({ processOpen: { process: 'c1', state: { process: 'c1', needKey: {} } } }),
      processAnswer: () => answer(),
      processClose: (r) => { closed.push(r.process); return { done: {} }; },
    }, Membership.of('01', 'g', false));
    usb.devices = [ccid(BULK)];
    assert.strictEqual(await a.openCard(context, '123456'), true);
    assert.strictEqual(a.changing, 'c1');
    answer = () => new Failure('Refused.', 'the YubiKey holds no recovery key', 'core/refused');
    assert.strictEqual(await a.openCard(context, '123456'), false);
    assert.match(a.error, /^error_yubikey_no_key/);
    assert.strictEqual(a.changing, '');
    assert.deepStrictEqual(closed, ['c1', 'c1']);
    a.member.running = false;
    assert.strictEqual(await a.openCard(context, '1'), false);
    a.busy = true;
    assert.strictEqual(await a.openCard(context, '1'), false);
  });
});
