// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What stands in for the phone when the app's ArkTS runs under Node, as
// build.cjs built it into CBB_TEST_OUT (run.sh): Hypium's describe, it and
// expect; ArkUI's decorators; the kits, as objects that do nothing, except
// @kit.ArkTS's util, which Node's own Buffer and TextEncoder play; and
// libcbb_napi.so's abi and call, which go to the real core through
// core-call (CBB_CORE_CALL), its engine, which runs the core's fake engine
// there, and the shared logic of the screens; and its keys, made in memory. Anything else of the native module
// throws. A test puts its own stand-in for a kit in globalThis.cbbKits;
// what the stand-in leaves out does nothing.
'use strict';
const assert = require('node:assert');
const { execFileSync, spawn } = require('node:child_process');
const crypto = require('node:crypto');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const Module = require('node:module');
const test = require('node:test');

// ArkUI, for the pages and components (arkui.cjs).
require('./arkui.cjs').install(globalThis);
globalThis.Trace = () => {};
globalThis.ObservedV2 = (c) => c;
// ArkUI's AppStorage, the app's values by name.
const stored = new Map();
globalThis.AppStorage = {
  get: (k) => stored.get(k),
  set: (k, v) => { stored.set(k, v); return true; },
  setOrCreate: (k, v) => { stored.set(k, v); },
  has: (k) => stored.has(k),
  delete: (k) => stored.delete(k),
};

function nothing() {
  const p = new Proxy(function () {}, {
    get: (_, k) => (k === 'then' ? undefined : k === Symbol.toPrimitive ? () => '' : p),
    apply: () => p,
    construct: () => p,
  });
  return p;
}

const util = {
  Base64Helper: class {
    encodeToStringSync(data) { return Buffer.from(data).toString('base64'); }
    decodeSync(text) { return new Uint8Array(Buffer.from(text, 'base64')); }
  },
  TextEncoder: class { encodeInto(s) { return new TextEncoder().encode(s); } },
  generateRandomUUID: () => crypto.randomUUID(),
  TextDecoder: { create: () => ({ decodeToString: (d) => new TextDecoder().decode(d) }) },
};

const core = process.env.CBB_CORE_CALL;

// The phone's keys in HUKS: a P-256 key for each of member and admin, made
// once, and the folder's key.
const keys = new Map();
function keyOf(which) {
  if (!keys.has(which)) {
    const k = crypto.createECDH('prime256v1');
    k.generateKeys();
    keys.set(which, k);
  }
  return keys.get(which);
}
const ok = (o) => Promise.resolve(JSON.stringify({ ok: o }));

// The app API's engine: core-call engine (CBB_CORE_CALL), one process for
// each engine, on the fake engine of the scenario globalThis.cbbScenario
// (member unless a test names another), as the phone runs the real one.
function engineOpen(config, onEvent, onLog) {
  const { cbb } = require(path.join(process.env.CBB_TEST_OUT, 'entry/src/main/ets/api/cbb.js'));
  const cfg = cbb.api.v1.EngineConfig.decode(new Uint8Array(config));
  engineOpen.config = cbb.api.v1.EngineConfig.decode(new Uint8Array(config));
  cfg.fake = { scenario: globalThis.cbbScenario || 'member', stepMs: 0 };
  const child = spawn(core, ['engine'], { stdio: ['pipe', 'pipe', 'inherit'] });
  const e = { child, seq: 0, waiting: new Map(), closed: new Promise((r) => child.on('exit', r)) };
  let buf = Buffer.alloc(0);
  let opened;
  const done = new Promise((r) => { opened = r; });
  child.stdout.on('data', (d) => {
    buf = Buffer.concat([buf, d]);
    while (buf.length >= 9 && buf.length >= 9 + buf.readUInt32LE(5)) {
      const [type, seq, len] = [String.fromCharCode(buf[0]), buf.readUInt32LE(1), buf.readUInt32LE(5)];
      const body = buf.subarray(9, 9 + len);
      buf = buf.subarray(9 + len);
      const ab = () => body.buffer.slice(body.byteOffset, body.byteOffset + body.length);
      if (type === 'O') {
        const answer = body.subarray(1);
        opened({ handle: body[0] === 1 ? e : null, answer: answer.buffer.slice(answer.byteOffset, answer.byteOffset + answer.length) });
      } else if (type === 'A') {
        const w = e.waiting.get(seq);
        e.waiting.delete(seq);
        if (w) w(ab());
      } else if (type === 'E') {
        onEvent(ab());
      } else if (type === 'L') {
        onLog(body.toString('utf8'));
      }
    }
  });
  send(e, 0, cbb.api.v1.EngineConfig.encode(cfg).finish());
  return done;
}

function send(e, seq, bytes) {
  const head = Buffer.alloc(8);
  head.writeUInt32LE(seq, 0);
  head.writeUInt32LE(bytes.length, 4);
  e.child.stdin.write(Buffer.concat([head, Buffer.from(bytes)]));
}

function engineCall(e, request) {
  e.seq++;
  const seq = e.seq;
  return new Promise((resolve) => {
    e.waiting.set(seq, resolve);
    send(e, seq, new Uint8Array(request));
  });
}

async function engineClose(e) {
  send(e, 0, new Uint8Array(0));
  e.child.stdin.end();
  await e.closed;
}

// The shared logic of the screens (docs/screens.md), which answers at once:
// core-call screens, one for the whole run, over two named pipes. Empty bytes
// close every screen, for the next test.
let screens;
function screensTake(input) {
  if (screens === undefined) {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'cbb-screens-'));
    const [to, from] = [path.join(dir, 'in'), path.join(dir, 'out')];
    execFileSync('mkfifo', [to, from]);
    const child = spawn(core, ['screens', to, from], { stdio: ['ignore', 'ignore', 'inherit'] });
    screens = { to: fs.openSync(to, 'w'), from: fs.openSync(from, 'r') };
    child.unref();
    fs.rmSync(dir, { recursive: true });
  }
  const head = Buffer.alloc(4);
  head.writeUInt32LE(input.byteLength, 0);
  fs.writeSync(screens.to, Buffer.concat([head, Buffer.from(input)]));
  const read = (n) => {
    const b = Buffer.alloc(n);
    for (let at = 0; at < n;) {
      const got = fs.readSync(screens.from, b, at, n - at);
      if (got === 0) throw new Error('core-call screens ended');
      at += got;
    }
    return b;
  };
  return new Uint8Array(read(read(4).readUInt32LE(0))).buffer;
}

const napi = new Proxy({
  screensTake,
  abi: () => Number(execFileSync(core, ['abi'], { encoding: 'utf8' })),
  call: (request) => execFileSync(core, { input: request, encoding: 'utf8' }),
  setAuth: () => {},
  setCard: () => {},
  keyEnsure: () => ok({ public: keyOf('member').getPublicKey().toString('base64'), created: true }),
  keyForget: () => { keys.clear(); return ok({}); },
  keyDropAdmin: () => { keys.delete('admin'); return ok({}); },
  folderKey: () => ok({ key: Buffer.alloc(32, 7).toString('base64') }),
  engineOpen,
  engineCall,
  engineClose,
}, {
  get: (t, k) => {
    if (k in t) return t[k];
    if (k === '__esModule' || k === 'then') return undefined;
    if (k === 'default') return napi;
    return () => { throw new Error(`libcbb_napi.so's ${String(k)} runs only on a phone`); };
  },
});

const hypium = {
  describe: (name, fn) => test.describe(name, fn),
  it: (name, _level, fn) => test.it(name, fn),
  expect: (got) => ({
    assertEqual: (want) => assert.strictEqual(got, want),
    assertTrue: () => assert.strictEqual(got, true),
    assertFalse: () => assert.strictEqual(got, false),
    assertUndefined: () => assert.strictEqual(got, undefined),
  }),
};

// The app's own protobuf.js as on the phone, where Node's Buffer is not there:
// bytes are written to and read from a plain Uint8Array.
const nodeBuffer = globalThis.Buffer;
delete globalThis.Buffer;
require(path.join(process.env.CBB_TEST_OUT, 'entry/src/main/ets/third_party/protobufjs/minimal.js'));
globalThis.Buffer = nodeBuffer;

// BuildProfile: a debug build, unless a test makes it a release one.
const buildProfile = { DEBUG: true };

const load = Module._load;
Module._load = function (request, ...rest) {
  // A test's own stand-in for a kit, set before the code that imports it loads.
  // What it does not stand in for does nothing, as any other kit.
  if (globalThis.cbbKits !== undefined && request in globalThis.cbbKits) {
    const kit = globalThis.cbbKits[request];
    return new Proxy(kit, { get: (t, k) => (k in t ? t[k] : k === '__esModule' ? false : nothing()) });
  }
  if (request === '@ohos/hypium') return hypium;
  if (request === 'BuildProfile') return { __esModule: true, default: buildProfile };
  if (request === 'libcbb_napi.so') return napi;
  if (request === '@kit.ArkTS') return { util, buffer: { byteLength: (text) => Buffer.byteLength(text) } };
  if (request.startsWith('@kit.') || request.startsWith('@ohos.')) return new Proxy({}, { get: (_, k) => (k === '__esModule' ? false : nothing()) });
  return load.call(this, request, ...rest);
};

module.exports = { out: process.env.CBB_TEST_OUT, buildProfile, napi };
