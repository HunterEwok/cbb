// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone's side of its HarmonyOS watch (model/Watch.ets), under Node
// with shim.cjs (run.sh): the app's one model on a scripted engine, and a
// stand-in link to the watch. What each test expects comes from the
// model's comments and docs/apps.md, "HarmonyOS watches": the phone tells
// the watch the group when it changes, turns sync and sync over the internet
// on or off when the watch asks, and the root makes the watch an admin
// with the key the watch makes.
'use strict';
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { describe, it, afterEach } = require('node:test');

const kits = require('./kits.cjs');
const { prefs, until } = kits;

const settings = prefs();
globalThis.cbbKits['@kit.ArkData'] = { preferences: { getPreferencesSync: () => settings } };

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
  settings.values.clear();
  kits.reset();
});

const devices = [
  { id: ME, name: 'Phone', self: true, role: 'phone', os: 'harmonyos' },
  { id: MAC, name: 'Mac', online: true, role: 'member', os: 'macos', admin: true },
  { id: WATCH, name: 'Watch', role: 'watch', os: 'harmonyos', admin: true },
];

describe('the phone and its HarmonyOS watch', () => {
  it('the state the watch shows, from the app', () => {
    app.membership = Membership.of06(ME, 'g', true);
    app.member.devices = devices;
    app.member.paused = true;
    app.member.awayOn = true;
    app.member.awayStatus = 'home';
    app.events.recent = ['a', 'b', 'c', 'd', 'e', 'f'];
    const s = W.stateOf(new Map([[MAC, ['mute']]]), true);
    assert.strictEqual(s.type, 'state');
    assert.strictEqual(s.group, true);
    assert.strictEqual(s.sync, false);
    assert.strictEqual(s.away, 'home');
    assert.deepStrictEqual(s.events, ['a', 'b', 'c', 'd', 'e']);
    assert.strictEqual(s.admin, true);
    assert.strictEqual(s.signs, false);
    // This phone counts as online.
    assert.strictEqual(s.online, 2);
    assert.strictEqual(s.total, 3);
    assert.deepStrictEqual(s.devices.map((d) => [d.name, d.phone, d.online, d.actions]), [
      ['Phone', true, true, []], ['Mac', false, true, ['mute']], ['Watch', false, false, []],
    ]);
    // A collection's devices one after another, under its name.
    app.member.viewed = true;
    app.member.view = { tiles: [{ collection: { id: 'c', name: 'Home', devices: [{ id: MAC, name: 'Mac' }] } }] };
    const c = W.stateOf(new Map(), false);
    assert.deepStrictEqual(c.devices.map((d) => [d.name, d.collection]), [['Mac', 'Home']]);
    app.member.awayOn = false;
    app.membership = undefined;
    const off = W.stateOf(new Map(), false);
    assert.strictEqual(off.away, 'off');
    assert.strictEqual(off.group, false);
  });

  it('tells a linked watch the group when it changes, once', async () => {
    app.membership = Membership.of06(ME, 'g', false);
    app.member.devices = devices;
    const { w, link } = watch();
    w.start({});
    await until(() => link.sent.length === 1);
    assert.strictEqual(w.linked, true);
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
    assert.strictEqual(w.linked, false);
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
    app.membership = Membership.of06(ME, 'g', false);
    const { w, link } = watch();
    w.start({});
    await until(() => link.onData !== null);
    link.onData(bytes({ type: 'sync', on: false }));
    link.onData(bytes({ type: 'sync', on: true }));
    link.onData(bytes({ type: 'away', on: true }));
    await until(() => calls.length >= 3);
    assert.deepStrictEqual(calls.slice(0, 3).map((c) => [c[0], c[1].on]), [['clipSync', false], ['clipSync', true], ['awaySet', true]]);
    // A watch's action: it signs nothing yet.
    link.onData(bytes({ type: 'act', device: MAC, action: 'mute' }));
    await until(() => link.sent.some((n) => n.type === 'done'));
    assert.deepStrictEqual(link.sent.find((n) => n.type === 'done'), { type: 'done', ok: false, message: 'watch_later' });
    // Hello: the state again.
    const before = link.sent.filter((n) => n.type === 'state').length;
    link.onData(bytes({ type: 'hello' }));
    await until(() => link.sent.filter((n) => n.type === 'state').length === before + 1);
    // What does not read, and a key nobody asked for, change nothing.
    link.onData(new Uint8Array(Buffer.from('{')));
    link.onData(bytes({ type: 'key', key: 'x' }));
    w.stop();
  });

  it('the root makes the watch an admin with the key it made', async () => {
    const added = [];
    script({
      devicesAddWatch: (r) => { added.push([r.name, r.os, Buffer.from(r.key).length]); return { devicesAddWatch: { device: { id: Buffer.from(WATCH, 'hex') } } }; },
    });
    app.membership = Membership.of06(ME, 'ab'.repeat(16), true);
    const { w, link } = watch();
    w.start({});
    await until(() => w.linked);
    // A P-256 key's SubjectPublicKeyInfo: a header, then 04 and the point.
    const spki = Buffer.concat([Buffer.alloc(26, 0x30), Buffer.from([4]), Buffer.alloc(64, 7)]);
    const making = w.makeAdmin();
    await until(() => link.sent.some((n) => n.type === 'make_key'));
    assert.strictEqual(w.making, true);
    // A second press while it waits does nothing.
    await w.makeAdmin();
    link.onData(bytes({ type: 'key', key: spki.toString('base64') }));
    await making;
    assert.strictEqual(w.made, true);
    assert.strictEqual(w.making, false);
    assert.deepStrictEqual(added, [['device_kind_watch', 'harmonyos', 91]]);
    const admitted = link.sent.find((n) => n.type === 'admitted');
    assert.deepStrictEqual(admitted, { type: 'admitted', device: WATCH, group: 'ab'.repeat(8), signer: '' });
    const kept = JSON.parse(settings.values.get('watch_admin'));
    assert.strictEqual(kept.device, WATCH);
    assert.strictEqual(kept.public, Buffer.concat([Buffer.from([4]), Buffer.alloc(64, 7)]).toString('base64'));
    // The records list it as an admin now: a hello tells it again, and a
    // second watch would replace it.
    app.member.devices = devices;
    await w.tell();
    assert.strictEqual(w.admin, true);
    link.onData(bytes({ type: 'hello' }));
    await until(() => link.sent.filter((n) => n.type === 'admitted').length === 2);
    await w.makeAdmin();
    assert.strictEqual(app.error, 'watch_replace');
    w.stop();
    // Kept across a start.
    const again = watch();
    again.w.start({});
    assert.strictEqual(again.w.kept.device, WATCH);
    again.w.stop();
    settings.values.set('watch_admin', '{');
    const broken = watch();
    broken.w.start({});
    assert.strictEqual(broken.w.kept, undefined);
    broken.w.stop();
  });

  it('says why the watch did not become an admin', async () => {
    script({ devicesAddWatch: () => new Failure('Refused.', 'watch: refused', 'group/refused') });
    app.membership = Membership.of06(ME, 'g', true);
    // Not linked: not reachable.
    const off = watch(false);
    off.w.start({});
    await off.w.makeAdmin();
    assert.match(app.error, /^watch_not_reachable/);
    off.w.stop();
    const { w, link } = watch();
    w.start({});
    await until(() => w.linked);
    // The watch made no key: its wearer has no screen lock.
    let making = w.makeAdmin();
    await until(() => link.sent.some((n) => n.type === 'make_key'));
    link.onData(bytes({ type: 'key', key: '' }));
    await making;
    assert.match(app.error, /^watch_not_protected/);
    // The engine refused: runManage shows why.
    making = w.makeAdmin();
    await until(() => link.sent.filter((n) => n.type === 'make_key').length === 2);
    link.onData(bytes({ type: 'key', key: Buffer.alloc(10).toString('base64') }));
    await making;
    assert.match(app.error, /^Refused\./);
    assert.strictEqual(w.made, false);
    // The watch is stopped while the root waits: no key in time.
    making = w.makeAdmin();
    await until(() => w.making);
    w.stop();
    await making;
    assert.match(app.error, /no key in time/);
    // Not the root: nothing.
    app.membership = Membership.of06(ME, 'g', false);
    app.error = '';
    await w.makeAdmin();
    assert.strictEqual(app.error, '');
  });
});
