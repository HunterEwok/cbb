// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone's side of its HarmonyOS watch (model/Watch.ets), under Node
// with shim.cjs (run.sh): the app's one model on a scripted engine, and a
// stand-in link to the watch. What each test expects comes from the
// model's comments and docs/apps.md, "HarmonyOS watches": the phone tells
// the watch the group when it changes, and turns sync and sync over the
// internet on or off when the watch asks.
'use strict';
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { describe, it, afterEach } = require('node:test');

const kits = require('./kits.cjs');
const { until } = kits;

const { out } = require('./shim.cjs');
const ets = path.join(out, 'entry/src/main/ets');
const W = require(path.join(ets, 'model/Watch.js'));
const { app } = require(path.join(ets, 'model/AppModel.js'));
const { Membership } = require(path.join(ets, 'core/Membership.js'));
const { Failure } = require(path.join(ets, 'core/Errors.js'));
const { Result } = require(path.join(ets, 'core/Core.js'));
const { cbb } = require(path.join(ets, 'api/cbb.js'));

const ME = '01'.repeat(16);
const MAC = '02'.repeat(16);
const WATCH = '0a'.repeat(16);
const bytes = (o) => new Uint8Array(Buffer.from(JSON.stringify(o)));
const json = (d) => JSON.parse(Buffer.from(d).toString());

// The app's model on a scripted engine: answers by operation.
function script(answers) {
  const calls = [];
  app.member.engine = {
    call: async (request, what) => {
      const op = Object.keys(request).find((k) => request[k] !== undefined && k !== 'api' && k !== 'id');
      calls.push([op, request[op]]);
      const f = answers[op];
      if (f === undefined) return Result.failed(new Failure('unavailable', `${what}: engine/unavailable`, 'engine/unavailable'));
      const r = await f(request[op]);
      return r instanceof Failure ? Result.failed(r) : Result.of(cbb.api.v1.Response.create(r));
    },
    keys: () => {},
    close: async () => {},
  };
  app.member.running = true;
  return calls;
}

// A watch with a stand-in link: linked or not, what it was sent.
function watch(linked = true) {
  const w = new W.Watch();
  const link = { linked, sent: [], sends: true, closed: 0, onData: null };
  w.wear = {
    connect: async (_c, _w, onData) => { link.onData = onData; return link.linked; },
    send: async (d) => { if (link.sends) link.sent.push(json(d)); return link.sends; },
    close: async () => { link.closed++; },
  };
  return { w, link };
}

afterEach(() => {
  app.membership = undefined;
  app.member.engine = null;
  app.member.running = false;
  app.member.devices = [];
  app.member.viewed = false;
  app.member.paused = false;
  app.member.awayOn = false;
  app.events.recent = [];
  app.busy = false;
  kits.reset();
});

const devices = [
  { id: ME, name: 'Phone', self: true, role: 'phone', os: 'harmonyos' },
  { id: MAC, name: 'Mac', online: true, role: 'member', os: 'macos', admin: true },
  { id: WATCH, name: 'Watch', role: 'watch', os: 'harmonyos', admin: true },
];

describe('the phone and its HarmonyOS watch', () => {
  it('the state the watch shows, from the app', () => {
    app.membership = Membership.of(ME, 'g', true);
    app.member.devices = devices;
    app.member.paused = true;
    app.member.awayOn = true;
    app.member.awayStatus = 'connected';
    app.events.recent = ['a', 'b', 'c', 'd', 'e', 'f'];
    const s = W.stateOf();
    assert.strictEqual(s.type, 'state');
    assert.strictEqual(s.group, true);
    assert.strictEqual(s.sync, false);
    assert.strictEqual(s.away, 'connected');
    assert.deepStrictEqual(s.events, ['a', 'b', 'c', 'd', 'e']);
    // This phone counts as online.
    assert.strictEqual(s.online, 2);
    assert.strictEqual(s.total, 3);
    assert.deepStrictEqual(s.devices.map((d) => [d.name, d.phone, d.online]), [
      ['Phone', true, true], ['Mac', false, true], ['Watch', false, false],
    ]);
    // A collection's devices one after another, under its name.
    app.member.viewed = true;
    app.member.view = { tiles: [{ collection: { id: 'c', name: 'Home', devices: [{ id: MAC, name: 'Mac' }] } }] };
    const c = W.stateOf();
    assert.deepStrictEqual(c.devices.map((d) => [d.name, d.collection]), [['Mac', 'Home']]);
    app.member.awayOn = false;
    app.membership = undefined;
    const off = W.stateOf();
    assert.strictEqual(off.away, 'off');
    assert.strictEqual(off.group, false);
  });

  it('tells a linked watch the group when it changes, once', async () => {
    app.membership = Membership.of(ME, 'g', false);
    app.member.devices = devices;
    const { w, link } = watch();
    w.start({});
    await until(() => link.sent.length === 1);
    assert.strictEqual(link.sent[0].type, 'state');
    assert.strictEqual(link.sent[0].total, 3);
    // Nothing changed: nothing sent.
    await w.tell();
    assert.strictEqual(link.sent.length, 1);
    app.member.paused = true;
    await w.tell();
    assert.strictEqual(link.sent.length, 2);
    assert.strictEqual(link.sent[1].sync, false);
    // A send that fails is tried again at the next look.
    link.sends = false;
    app.member.paused = false;
    await w.tell();
    link.sends = true;
    await w.tell();
    assert.strictEqual(link.sent.length, 3);
    // The watch went away: no more looks for changes.
    link.linked = false;
    await w.look();
    assert.strictEqual(w.watching, -1);
    w.stop();
    assert.strictEqual(link.closed, 1);
  });

  it('does what the watch asks', async () => {
    const calls = script({
      clipSync: () => ({ standing: {} }),
      awaySet: () => ({ away: {} }),
      awayStatus: () => ({ away: {} }),
    });
    app.membership = Membership.of(ME, 'g', false);
    const { w, link } = watch();
    w.start({});
    await until(() => link.onData !== null);
    link.onData(bytes({ type: 'sync', on: false }));
    link.onData(bytes({ type: 'sync', on: true }));
    link.onData(bytes({ type: 'away', on: true }));
    await until(() => calls.length >= 3);
    assert.deepStrictEqual(calls.slice(0, 3).map((c) => [c[0], c[1].on]), [['clipSync', false], ['clipSync', true], ['awaySet', true]]);
    // Hello: the state again.
    const before = link.sent.filter((n) => n.type === 'state').length;
    link.onData(bytes({ type: 'hello' }));
    await until(() => link.sent.filter((n) => n.type === 'state').length === before + 1);
    // What does not read, and an ask the phone does not know, change nothing.
    const asked = calls.length;
    link.onData(new Uint8Array(Buffer.from('{')));
    link.onData(bytes({ type: 'act', device: MAC, action: 'mute' }));
    assert.strictEqual(calls.length, asked);
    w.stop();
  });
});
