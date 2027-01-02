// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The recovery key on a YubiKey (common/YubiKey.ets) and the steps of the
// screens that use it (model/Member.ets: send), under
// Node with shim.cjs (run.sh): stand-ins for NFC reader mode and the USB
// host, and the native module's setCard caught to drive the bytes. The
// values come from CCID over USB (the smart card class 0x0B, bulk
// endpoints), the model's comments and the core's PIV messages.
'use strict';
const assert = require('node:assert');
const path = require('node:path');
const { describe, it, afterEach } = require('node:test');

const { later, until } = require('./kits.cjs');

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
const { Member } = require(path.join(ets, 'model/Member.js'));
const { wordsOf } = require(path.join(ets, 'core/Words.js'));
const { Failure } = require(path.join(ets, 'core/Errors.js'));
const { Result } = require(path.join(ets, 'core/Core.js'));
const V1 = require(path.join(ets, 'api/cbb.js')).cbb.api.v1;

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
    // The lines of member/src/piv.rs and member/src/piv/recovery.rs.
    const cases = [
      ['wrong PIN for the YubiKey; 2 attempts left before it is blocked', 'wrong_pin_tries'],
      ['the YubiKey\'s PIN is blocked: unblock it with its PUK (ykman piv access unblock-pin)', 'error_yubikey_blocked'],
      ['cbb keeps the recovery key on a YubiKey 5 with firmware 5.3 or later', 'error_yubikey_old'],
      ['this YubiKey holds no recovery key of cbb', 'error_yubikey_no_key'],
      ['this YubiKey already holds this group\'s recovery key: cbb opens it and never seals it again', 'error_yubikey_holds_one'],
      ['every retired PIV slot of this YubiKey is in use', 'error_yubikey_no_free_slot'],
      ['this YubiKey holds two recovery keys for this group: cbb does not choose between them', 'error_yubikey_two_slots'],
      ['this YubiKey holds several recovery keys, in the slots 95, 94: name the slot of the one you mean', 'error_yubikey_two_slots'],
      ['the YubiKey\'s management key is of an unknown kind', 'error_yubikey_management_key'],
      ['something else', 'yubikey_did_not_answer'],
    ];
    for (const [said, shown] of cases) assert.strictEqual(wordsOf({ code: 'recovery/card', message: said }), shown, said);
    // What the phone itself says of its reader.
    assert.strictEqual(wordsOf({ code: 'recovery/no_card', message: 'x' }), 'yubikey_held_phone');
    assert.strictEqual(wordsOf({ code: 'recovery/no_nfc', message: 'x' }), 'device_cannot_read');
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
    });
    assert.strictEqual(r.failure, undefined);
    assert.strictEqual(r.answer, 'ccid_bulk');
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

// A member on an engine that answers as the test says; asked lists what it got.
function onEngine(answer) {
  const m = new Member();
  const asked = [];
  m.context = context;
  m.engine = {
    send: async (request) => { asked.push(structuredClone(request)); return answer(request); },
    close: async () => {},
  };
  return { m, asked };
}

describe('the steps of a screen with a YubiKey', () => {
  const seal = () => ({ processAnswer: { process: 'p1', version: 3, card: { pin: '123456' } } });

  it('goes to the engine once the card is there, by the way that reaches it', async () => {
    const { m, asked } = onEngine(() => Result.of(new V1.Response({ done: {} })));
    usb.devices = [ccid(BULK)];
    assert.ok((await m.send(seal())).done);
    assert.deepStrictEqual(asked.map((q) => q.processAnswer.card), [{ pin: '123456', transport: 'ccid_bulk' }]);
    // Erasing the key that a YubiKey holds goes the same way, over NFC too.
    usb.devices = [];
    phone.caps = new Set(['SystemCapability.Communication.NFC.Tag']);
    const erases = m.send({ recoveryErase: { card: { pin: '123456' } } });
    await until(() => tagOn.handler !== null);
    assert.strictEqual(asked.length, 1, 'nothing before the card');
    tagOn.handler(undefined, { uid: [1] });
    assert.ok((await erases).done);
    assert.strictEqual(asked[1].recoveryErase.card.transport, 'apdu');
  });

  it('a refusal of the engine reaches the screen as it is', async () => {
    const error = { code: 'recovery/card', message: 'this YubiKey holds no recovery key of cbb' };
    const { m } = onEngine(() => Result.of(new V1.Response({ error })));
    usb.devices = [ccid(BULK)];
    const r = await m.send(seal());
    assert.strictEqual(wordsOf(r.error), 'error_yubikey_no_key');
  });

  it('a phone that reaches no card says so, and the engine gets no PIN', async () => {
    const { m, asked } = onEngine(() => Result.of(new V1.Response({ done: {} })));
    phone.caps = new Set();
    assert.strictEqual((await m.send(seal())).error.code, 'recovery/no_nfc');
    phone.caps = new Set(['SystemCapability.Communication.NFC.Tag']);
    const running = m.send(seal());
    await until(() => tagOn.handler !== null);
    tagOn.handler({ code: 3100201, message: 'off' }, undefined);
    const r = await running;
    assert.strictEqual(r.error.code, 'recovery/card');
    assert.match(r.error.details, /reader mode: 3100201 off/);
    assert.deepStrictEqual(asked, []);
  });
});
