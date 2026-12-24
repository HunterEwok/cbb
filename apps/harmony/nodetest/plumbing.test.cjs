// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The app's plumbing under Node with shim.cjs (run.sh): the local network
// and the connections the app dials (model/Net.ets), bug reports
// (model/Bugs.ets, docs/api.md, "Bug reports"), the group's file
// (core/Membership.ets) and the engine's handle (core/Engine.ets, docs/api.md,
// "The engine inside the app"), on stand-ins that fail where the real
// system can. What each test expects comes from those docs, the API's
// schema (api/proto) and the code's comments.
'use strict';
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { describe, it, afterEach } = require('node:test');

const kits = require('./kits.cjs');
const { nets, web, until } = kits;

// The phone's TCP sockets: what each did, and what the test makes fail.
const sockets = { made: [], connectFails: null, sendFails: null };
globalThis.cbbKits['@kit.NetworkKit'].socket = {
  constructTCPSocketInstance: () => {
    const s = { bound: null, connected: null, sent: [], closes: 0, on: {} };
    s.bind = async (a) => { s.bound = a; };
    s.connect = async (o) => { if (sockets.connectFails) throw sockets.connectFails; s.connected = o; };
    s.send = (o) => (sockets.sendFails ? Promise.reject(sockets.sendFails) : (s.sent.push(o.data), Promise.resolve()));
    s.close = () => { s.closes++; return Promise.reject(new Error('closed already')); };
    s.on = (e, f) => { s.on[e] = f; };
    sockets.made.push(s);
    return s;
  },
};

const logged = [];
globalThis.cbbKits['@kit.PerformanceAnalysisKit'] = { hilog: { info: (_d, _t, _f, line) => logged.push(line) } };
const logs = () => logged.join('\n');

const { out, napi } = require('./shim.cjs');
const ets = path.join(out, 'entry/src/main/ets');
const N = require(path.join(ets, 'model/Net.js'));
const { Bugs } = require(path.join(ets, 'model/Bugs.js'));
const { Membership, leaveFiles } = require(path.join(ets, 'core/Membership.js'));
const E = require(path.join(ets, 'core/Engine.js'));
const { Result } = require(path.join(ets, 'core/Core.js'));
const { Failure } = require(path.join(ets, 'core/Errors.js'));
const { cbb } = require(path.join(ets, 'api/cbb.js'));
const V1 = cbb.api.v1;

const BROKEN = 'This build of CBB is broken.';
const folder = () => fs.mkdtempSync(path.join(os.tmpdir(), 'cbb-plumbing-'));
const ab = (u8) => u8.buffer.slice(u8.byteOffset, u8.byteOffset + u8.byteLength);

afterEach(() => {
  logged.length = 0;
  Object.assign(sockets, { made: [], connectFails: null, sendFails: null });
  kits.reset();
});

describe('the local network', () => {
  it('takes private IPv4, unique-local and link-local addresses as home', () => {
    for (const a of ['10.0.0.1', '172.16.0.1', '172.31.255.1', '192.168.1.20', '169.254.3.4', 'fd00::1', 'FC12::1', 'fe80::1', 'feb0::1', '::ffff:192.168.1.2']) {
      assert.strictEqual(N.isHome(a), true, a);
    }
    for (const a of ['8.8.8.8', '172.15.0.1', '172.32.0.1', '192.169.0.1', '2001:db8::1', '::ffff:8.8.8.8', '1.2.3', 'a.b.c.d', '::ffff:fd00::1']) {
      assert.strictEqual(N.isHome(a), false, a);
    }
  });

  it('puts this phone\'s home IPv4 addresses in the QR code, at most four, with the member port', () => {
    nets.addresses = ['192.168.1.20', '8.8.8.8', 'fd00::5', '169.254.1.1', '192.168.1.20', '10.0.0.2', '10.0.0.3', '10.0.0.4', '10.0.0.5'];
    assert.deepStrictEqual(N.qrAddresses(), ['192.168.1.20:8764', '10.0.0.2:8764', '10.0.0.3:8764', '10.0.0.4:8764']);
    nets.addresses = ['10.1.1.1'];
    assert.deepStrictEqual(N.qrAddresses(), ['10.1.1.1:8764']);
    nets.fails = new Error('no permission');
    assert.deepStrictEqual(N.qrAddresses(), []);
    assert.match(logs(), /net: the phone's addresses: Error: no permission/);
  });

  it('reads "ip:port" and "[ip6]:port", and nothing else', () => {
    assert.deepStrictEqual(N.netAddress('192.168.1.20:8764'), { address: '192.168.1.20', port: 8764, family: 1 });
    assert.deepStrictEqual(N.netAddress('[fd00::1]:443'), { address: 'fd00::1', port: 443, family: 2 });
    for (const bad of ['[fd00::1', 'host', ':80', 'h:0', 'h:65536', 'h:x']) assert.strictEqual(N.netAddress(bad), undefined, bad);
  });

  it('dials, passes on what comes and ends once', async () => {
    const d = new N.Dialed();
    const got = [];
    const ends = [];
    d.onData = (b) => got.push(b);
    d.onClose = (why) => ends.push(why);
    await d.dial({ address: 'fd00::1', port: 8764, family: 2 }, 5000);
    const s = sockets.made[0];
    assert.deepStrictEqual(s.bound, { address: '::', port: 0, family: 2 });
    assert.deepStrictEqual(s.connected, { address: { address: 'fd00::1', port: 8764, family: 2 }, timeout: 5000 });
    s.on.message({ message: new Uint8Array([1, 2]).buffer });
    assert.deepStrictEqual(got.map((b) => [...new Uint8Array(b)]), [[1, 2]]);
    d.send(new ArrayBuffer(0));
    d.send(new Uint8Array([3]).buffer);
    assert.strictEqual(s.sent.length, 1, 'nothing sent for no bytes');
    s.on.error(new Error('reset'));
    s.on.close();
    assert.deepStrictEqual(ends, ['reset'], 'once');
    d.send(new Uint8Array([4]).buffer);
    assert.strictEqual(s.sent.length, 1, 'nothing after the end');
    d.close();
    assert.strictEqual(s.closes, 1);
  });

  it('ends with why a send failed, and closes quietly when the app closes it', async () => {
    const d = new N.Dialed();
    const ends = [];
    d.onClose = (why) => ends.push(why);
    await d.dial({ address: '10.0.0.1', port: 1, family: 1 }, 1);
    assert.deepStrictEqual(sockets.made[0].bound, { address: '0.0.0.0', port: 0, family: 1 });
    sockets.sendFails = new Error('broken pipe');
    d.send(new Uint8Array([1]).buffer);
    await until(() => ends.length === 1);
    assert.deepStrictEqual(ends, ['send: broken pipe']);
    const q = new N.Dialed();
    q.onClose = () => assert.fail('the app closed it');
    await q.dial({ address: '10.0.0.1', port: 1, family: 1 }, 1);
    q.close();
    q.close();
    sockets.made[1].on.close();
    assert.strictEqual(sockets.made[1].closes, 1);
    sockets.connectFails = new Error('refused');
    await assert.rejects(new N.Dialed().dial({ address: '10.0.0.1', port: 1, family: 1 }, 1), /refused/);
  });
});

describe('bug reports', () => {
  // A member whose engine answers each operation as the test says.
  function member(answers) {
    const m = { calls: [] };
    m.req = async (request, what) => {
      const op = Object.keys(request)[0];
      m.calls.push([op, request[op]]);
      const f = answers[op];
      if (f === undefined) return Result.failed(new Failure('unavailable', `${what}: engine/unavailable`));
      const r = await f(request[op]);
      return r instanceof Failure ? Result.failed(r) : Result.of(V1.Response.create(r));
    };
    return m;
  }
  const ask = { report: '{"kind":"panic"}', action: 'ask', offerAlways: true, fixedIn: '0.7.1' };
  const outbox = (posts) => () => ({ hostBugOutbox: { posts } });
  const post = { url: 'https://bug.cbb.tools/v1/report', body: new Uint8Array([123, 125]), fingerprint: 'f1' };

  it('files a break, asks the user about it and posts what they allowed', async () => {
    const b = new Bugs();
    assert.strictEqual(await b.file({ kind: 'panic' }, true), '', 'no member yet');
    await b.resend();
    await b.allow(false);
    await b.cancel();
    const posts = [];
    const m = member({
      engineBugReport: () => ({ engineBug: ask }),
      engineBugAnswer: () => ({}),
      hostBugOutbox: () => ({ hostBugOutbox: { posts: posts.splice(0) } }),
      hostBugSent: () => ({}),
    });
    b.init(m);
    assert.strictEqual(await b.file({ kind: 'panic' }, true), 'ask');
    assert.deepStrictEqual([b.asking, b.offerAlways, b.fixedIn, b.report], [true, true, '0.7.1', ask.report]);
    web.answers.report = { responseCode: 200, result: '{"fixed_in":"0.7.2"}' };
    posts.push(post);
    await b.allow(true);
    assert.deepStrictEqual([b.asking, b.report], [false, '']);
    assert.deepStrictEqual(m.calls.find((c) => c[0] === 'engineBugAnswer')[1], { allow: true, always: true });
    const asked = web.asked[0];
    assert.strictEqual(asked.url, post.url);
    assert.strictEqual(asked.options.method, 'POST');
    assert.deepStrictEqual(asked.options.header, { 'Content-Type': 'application/json' });
    assert.deepStrictEqual([...new Uint8Array(asked.options.extraData)], [123, 125]);
    assert.deepStrictEqual(m.calls.find((c) => c[0] === 'hostBugSent')[1], { fingerprint: 'f1', ok: true, fixedIn: '0.7.2' });
    // Cancelled: nothing goes.
    await b.file({ kind: 'panic' }, true);
    await b.cancel();
    assert.deepStrictEqual(m.calls.filter((c) => c[0] === 'engineBugAnswer').at(-1)[1], { allow: false, always: false });
    // Not asked: the engine's action alone.
    const quiet = new Bugs();
    quiet.init(member({ engineBugReport: () => ({ engineBug: { action: 'send', report: 'r' } }), hostBugOutbox: outbox([]) }));
    assert.strictEqual(await quiet.file({ kind: 'error' }, false), 'send');
    assert.strictEqual(quiet.asking, false);
  });

  it('a report the server did not take waits, and the engine hears so', async () => {
    const b = new Bugs();
    const m = member({ hostBugOutbox: outbox([post, { fingerprint: 'f2' }, post]), hostBugSent: () => ({}) });
    b.init(m);
    web.answers.report = { responseCode: 503, result: '' };
    // The second post has no URL: the stand-in has no answer, as no network.
    await b.resend();
    const sent = m.calls.filter((c) => c[0] === 'hostBugSent').map((c) => c[1]);
    assert.deepStrictEqual(sent, [
      { fingerprint: 'f1', ok: false, fixedIn: '' }, { fingerprint: 'f2', ok: false, fixedIn: '' }, { fingerprint: 'f1', ok: false, fixedIn: '' },
    ]);
    assert.match(logs(), /bug: the report did not go, it waits: HTTP 503/);
    assert.match(logs(), /bug: the report did not go, it waits: no network/);
    // A server's answer that does not read is taken, with no fix named.
    web.answers.report = { responseCode: 200, result: 'not json' };
    m.calls.length = 0;
    b.init(member({ hostBugOutbox: outbox([post]), hostBugSent: (r) => { m.calls.push(['sent', r]); return {}; } }));
    await b.resend();
    assert.deepStrictEqual(m.calls[0][1], { fingerprint: 'f1', ok: true, fixedIn: '' });
  });

  it('logs what the engine refused, and asks about a waiting report only in release mode', async () => {
    const b = new Bugs();
    const refused = () => new Failure('No.', 'bug: refused');
    b.init(member({ engineBugReport: refused, engineBugAnswer: refused, hostBugOutbox: refused, engineBug: () => ({ engineBug: ask }) }));
    assert.strictEqual(await b.file({ kind: 'panic' }, true), '');
    assert.match(logs(), /bug: no report: No\. bug: refused/);
    await b.allow(false);
    assert.match(logs(), /bug: no answer: bug: refused/);
    assert.match(logs(), /bug: no outbox: bug: refused/);
    // A debug build shows breaks whole: nothing waits to be asked about.
    await b.resend();
    assert.strictEqual(b.asking, false);
  });
});

describe('the group\'s file', () => {
  it('keeps the group and reads it back', () => {
    const dir = folder();
    assert.strictEqual(Membership.load(dir), undefined, 'no group');
    const m = Membership.of('01'.repeat(16), 'ab'.repeat(16), true);
    assert.strictEqual(m.save(dir), undefined);
    const back = Membership.load(dir);
    assert.deepStrictEqual(back.member, { device: '01'.repeat(16), root: true, group: 'ab'.repeat(16) });
    assert.deepStrictEqual([back.isRoot(), back.isAdmin(), back.groupTag()], [true, true, 'ab'.repeat(8)]);
    const copy = back.copy();
    assert.notStrictEqual(copy.member, back.member);
    assert.strictEqual(JSON.stringify(copy.member), JSON.stringify(back.member));
  });

  it('says what it could not read or write, never a group it does not know', () => {
    const dir = folder();
    fs.writeFileSync(path.join(dir, 'member.json'), JSON.stringify({ v: 9, member: { device: 'x' } }));
    const f = Membership.load(dir);
    assert.deepStrictEqual([f.message, f.details], ['The phone could not read its group.', 'membership: member.json is version 9']);
    fs.writeFileSync(path.join(dir, 'member.json'), '{');
    assert.match(Membership.load(dir).details, /^membership: member\.json: SyntaxError/);
    // The erasing leaves such a file to its reader.
    assert.strictEqual(Membership.eraseOld(dir), false);
    const gone = path.join(dir, 'gone');
    const w = Membership.of('d', 'g', false).save(gone);
    assert.match(w.details, /^membership: member\.json: Error: ENOENT/);
  });

  it('leaves: every file of the group goes, folders too', () => {
    const dir = folder();
    const files = leaveFiles();
    assert.ok(files.includes('member.json'));
    assert.strictEqual(files.at(-1), 'member.json', 'member.json last');
    fs.writeFileSync(path.join(dir, files[0]), 'x');
    fs.mkdirSync(path.join(dir, files[1]));
    fs.writeFileSync(path.join(dir, 'member.json'), '{}');
    fs.writeFileSync(path.join(dir, 'other'), 'kept');
    assert.strictEqual(Membership.remove(dir), undefined);
    assert.deepStrictEqual(fs.readdirSync(dir), ['other']);
    // A file that does not go.
    fs.writeFileSync(path.join(dir, 'member.json'), '{}');
    const unlink = kits.fileIo.unlinkSync;
    kits.fileIo.unlinkSync = () => { throw new Error('EBUSY'); };
    try {
      const f = Membership.remove(dir);
      assert.deepStrictEqual([f.message, f.details], ['The phone could not leave the group.', 'membership: Error: EBUSY']);
    } finally {
      kits.fileIo.unlinkSync = unlink;
    }
  });
});

describe('the engine\'s handle', () => {
  const host = (events, lines) => ({ event: (e) => events.push(e), log: (l) => lines.push(l) });
  const err = (o) => ab(V1.Response.encode(V1.Response.create({ error: o })).finish());
  function swap(name, f) {
    const kept = napi[name];
    napi[name] = f;
    return () => { napi[name] = kept; };
  }

  it('says an error in the app\'s words by its code, with its code, kind and English under it', () => {
    const f = E.failureOf({ code: 'group/refused', kind: V1.Error.Kind.REFUSED, message: 'No.', details: 'why' }, 'manage');
    assert.deepStrictEqual([f.message, f.details, f.code, f.engineDetails], ['error_group_refused', 'manage: group/refused (REFUSED)\nNo.\nwhy', 'group/refused', 'why']);
    const words = (code, kind, message) => E.failureOf({ code, kind, message }, 'x').message;
    assert.strictEqual(words('core/failed', V1.Error.Kind.FAILED, 'Desk: the device is not connected'), 'error_device_not_connected');
    assert.strictEqual(words('join/not_invite', V1.Error.Kind.REFUSED, 'no'), 'error_invite_not');
    assert.strictEqual(words('rights/admin', V1.Error.Kind.REFUSED, 'no'), 'error_only_admin');
    assert.strictEqual(words('bus/not_built', V1.Error.Kind.REFUSED, 'no'), 'error_not_yet');
    assert.strictEqual(words('engine/not_written', V1.Error.Kind.REFUSED, 'no'), 'error_not_yet');
    assert.strictEqual(words('clip/too_long', V1.Error.Kind.REFUSED, 'no'), 'error_too_long');
    assert.strictEqual(words('records/newer', V1.Error.Kind.REFUSED, 'no'), 'error_saved_newer');
    assert.strictEqual(words('records/key_lost', V1.Error.Kind.REFUSED, 'no'), 'why_key_lost_t');
    assert.strictEqual(words('group/already', V1.Error.Kind.REFUSED, 'no'), 'error_in_group');
    assert.strictEqual(words('group/unfinished', V1.Error.Kind.FAILED, 'no'), 'error_unfinished');
    assert.strictEqual(words('group/none', V1.Error.Kind.REFUSED, 'no'), 'why_not_in_group_t');
    assert.strictEqual(words('away/consent', V1.Error.Kind.REFUSED, 'no'), 'error_consent');
    assert.strictEqual(words('engine/unavailable', V1.Error.Kind.UNAVAILABLE, 'no'), 'error_unavailable_here');
    assert.strictEqual(words('engine/bug', V1.Error.Kind.BUG, 'no'), 'error_broken');
    assert.strictEqual(words('core/failed', V1.Error.Kind.FAILED, 'no'), 'error_generic');
    const bare = E.failureOf({ kind: 9 }, 'x');
    assert.deepStrictEqual([bare.message, bare.details, bare.code], [BROKEN, 'x:  (9)', '']);
  });

  it('opens, passes on the events and says why it did not open', async () => {
    const events = [];
    const lines = [];
    let restore = swap('engineOpen', async (_c, _d, _g, onEvent, onLog) => {
      onEvent(ab(V1.Event.encode(V1.Event.create({ id: 7 })).finish()));
      onEvent(new Uint8Array([0xff, 0xff, 0xff]).buffer);
      onLog('opened');
      return { handle: { h: 1 }, answer: new ArrayBuffer(0) };
    });
    try {
      const r = await E.Engine.open({}, new Uint8Array(65), new Uint8Array(0), host(events, lines));
      assert.ok(r.ok !== undefined);
      assert.strictEqual(events.length, 1);
      assert.deepStrictEqual(lines, ['opened']);
      assert.match(logs(), /engine: an event does not read/);
    } finally {
      restore();
    }
    restore = swap('engineOpen', async () => ({ handle: null, answer: err({ code: 'engine/locked', kind: 2, message: 'Locked.' }) }));
    try {
      const f = (await E.Engine.open({}, new Uint8Array(0), new Uint8Array(0), host([], []))).failure;
      assert.deepStrictEqual([f.message, f.details], ['error_generic', 'engine: open: engine/locked (FAILED)\nLocked.']);
    } finally {
      restore();
    }
    restore = swap('engineOpen', async () => ({ handle: null, answer: new ArrayBuffer(0) }));
    try {
      assert.strictEqual((await E.Engine.open({}, new Uint8Array(0), new Uint8Array(0), host([], []))).failure.details, 'engine: open: no answer');
    } finally {
      restore();
    }
    restore = swap('engineOpen', async () => { throw new TypeError('no such function'); });
    try {
      const f = (await E.Engine.open({}, new Uint8Array(0), new Uint8Array(0), host([], []))).failure;
      assert.deepStrictEqual([f.message, f.details], [BROKEN, 'TypeError: no such function']);
    } finally {
      restore();
    }
  });

  it('asks it, and takes only the answer to that request', async () => {
    const restores = [swap('engineOpen', async () => ({ handle: { h: 2 }, answer: new ArrayBuffer(0) }))];
    let answer = (req) => ab(V1.Response.encode(V1.Response.create({ id: req.id })).finish());
    const keys = [];
    let closed = 0;
    restores.push(swap('engineCall', async (_h, bytes) => answer(V1.Request.decode(new Uint8Array(bytes)))));
    restores.push(swap('engineKeys', (_h, d, g) => keys.push([d.byteLength, g.byteLength])));
    restores.push(swap('engineClose', async () => { closed++; }));
    try {
      const e = (await E.Engine.open({}, new Uint8Array(0), new Uint8Array(0), host([], []))).ok;
      const first = await e.call({ engineHello: {} }, 'hello');
      assert.strictEqual(first.ok.id, 1);
      assert.strictEqual((await e.call({ engineHello: {} }, 'hello')).ok.id, 2, 'each request its own id');
      answer = () => ab(V1.Response.encode(V1.Response.create({ id: 99 })).finish());
      assert.strictEqual((await e.call({}, 'x')).failure.details, 'x: the answer is to another request');
      answer = () => new Uint8Array([0xff, 0xff]).buffer;
      assert.match((await e.call({}, 'x')).failure.details, /^x: the answer does not read/);
      answer = () => err({ code: 'clip/muted', kind: 1, message: 'Muted.' });
      assert.strictEqual((await e.call({}, 'clip')).failure.message, 'error_generic');
      answer = () => { throw new Error('gone'); };
      assert.strictEqual((await e.call({}, 'x')).failure.details, 'Error: gone');
      e.keys(new Uint8Array(65), new Uint8Array(65));
      assert.deepStrictEqual(keys, [[65, 65]]);
      await e.close();
      assert.strictEqual(closed, 1);
    } finally {
      restores.forEach((r) => r());
    }
  });

  it('bytes as hex and back', () => {
    assert.strictEqual(E.hex(new Uint8Array([0, 10, 255])), '000aff');
    assert.strictEqual(E.hex(undefined), '');
    assert.strictEqual(E.hex(null), '');
    assert.deepStrictEqual([...E.unhex('000aff')], [0, 10, 255]);
    assert.deepStrictEqual([...E.unhex('0a0')], [10], 'an odd digit ends it');
    assert.deepStrictEqual([...E.unhex('0azz0b')], [10], 'a bad one too');
  });
});
