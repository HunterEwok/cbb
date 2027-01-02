// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The app's plumbing under Node with shim.cjs (run.sh): bug reports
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
const { web, until } = kits;

const logged = [];
globalThis.cbbKits['@kit.PerformanceAnalysisKit'] = { hilog: { info: (_d, _t, _f, line) => logged.push(line) } };
const logs = () => logged.join('\n');

const { out, napi } = require('./shim.cjs');
const ets = path.join(out, 'entry/src/main/ets');
const { Bugs } = require(path.join(ets, 'model/Bugs.js'));
const { ScreenLogic } = require(path.join(ets, 'core/ScreenLogic.js'));
const { FL } = require(path.join(ets, 'core/Screens.js'));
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
  kits.reset();
});

// Why files did not go stands beside them, and each time in the log.
it('why files did not go is in the log', async () => {
  const no = { code: 'clip/disk', kind: V1.Error.Kind.FAILED, message: 'full', details: 'no room' };
  const s = new ScreenLogic(async () => new V1.Response({ error: no }));
  s.event(new V1.Event({ stateChanged: { group: { role: V1.EngineHelloResult.Role.MEMBER } } }));
  await s.open({ screen: FL.screen });
  const lines = () => logged.filter((l) => l.includes('clip/disk') && l.includes('no room')).length;
  const before = lines();
  const part = { path: 'a.txt', file: '/a.txt', size: 1 };
  await s.press(FL.send, FL.screen, { files: { device: new Uint8Array([7]), parts: [part] } });
  const [going] = s.screen(FL.screen).files.going;
  assert.deepStrictEqual([going.problem.code, lines() - before], ['clip/disk', 1]);
  await s.press(FL.sendAgain, FL.screen, { going: going.number });
  assert.strictEqual(lines() - before, 2);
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
      return r instanceof Failure ? Result.failed(r) : Result.of(new V1.Response(r));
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
  const err = (o) => ab(V1.Response.encode(new V1.Response({ error: o })).finish());
  function swap(name, f) {
    const kept = napi[name];
    napi[name] = f;
    return () => { napi[name] = kept; };
  }

  it('says an error in the app\'s words by its code, with its code, kind and English under it', () => {
    const f = E.failureOf({ code: 'group/refused', kind: V1.Error.Kind.REFUSED, message: 'No.', details: 'why' }, 'manage');
    assert.deepStrictEqual([f.message, f.details, f.code, f.engineDetails], ['error_group_refused', 'manage: group/refused (REFUSED)\nNo.\nwhy', 'group/refused', 'why']);
    const words = (code, kind, message) => E.failureOf({ code, kind, message }, 'x').message;
    assert.strictEqual(words('commands/not_done', V1.Error.Kind.FAILED, 'no'), 'error_device_not_connected');
    assert.strictEqual(words('join/not_invite', V1.Error.Kind.REFUSED, 'no'), 'error_invite_not');
    assert.strictEqual(words('rights/not_root', V1.Error.Kind.REFUSED, 'no'), 'error_not_root');
    assert.strictEqual(words('rights/admin', V1.Error.Kind.REFUSED, 'no'), 'error_not_admin');
    assert.strictEqual(words('bus/not_built', V1.Error.Kind.REFUSED, 'no'), 'error_not_yet');
    assert.strictEqual(words('engine/not_written', V1.Error.Kind.REFUSED, 'no'), 'error_not_yet');
    assert.strictEqual(words('clip/too_long', V1.Error.Kind.REFUSED, 'no'), 'error_too_long');
    assert.strictEqual(words('records/newer', V1.Error.Kind.REFUSED, 'no'), 'error_saved_newer');
    assert.strictEqual(words('records/older', V1.Error.Kind.REFUSED, 'no'), 'why_group_older_t');
    assert.strictEqual(words('group/settings_full', V1.Error.Kind.REFUSED, 'no'), 'error_group_full');
    assert.strictEqual(words('rights/admins', V1.Error.Kind.REFUSED, 'no'), 'error_admins_full');
    assert.strictEqual(words('records/key_lost', V1.Error.Kind.REFUSED, 'no'), 'why_key_lost_t');
    assert.strictEqual(words('records/damaged', V1.Error.Kind.FAILED, 'no'), 'error_saved_damaged');
    assert.strictEqual(words('bus/broken_record', V1.Error.Kind.BUG, 'no'), 'error_saved_damaged');
    assert.strictEqual(words('records/full', V1.Error.Kind.FAILED, 'no'), 'error_storage_full');
    assert.strictEqual(words('group/already', V1.Error.Kind.REFUSED, 'no'), 'error_in_group');
    assert.strictEqual(words('group/closed', V1.Error.Kind.REFUSED, 'no'), 'error_group_closed');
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
    let restore = swap('engineOpen', async (_c, onEvent, onLog) => {
      onEvent(ab(V1.Event.encode(new V1.Event({ id: 7 })).finish()));
      onEvent(new Uint8Array([0xff, 0xff, 0xff]).buffer);
      onLog('opened');
      return { handle: { h: 1 }, answer: new ArrayBuffer(0) };
    });
    try {
      const r = await E.Engine.open({}, host(events, lines));
      assert.ok(r.ok !== undefined);
      assert.strictEqual(events.length, 1);
      assert.deepStrictEqual(lines, ['opened']);
      assert.match(logs(), /engine: an event does not read/);
    } finally {
      restore();
    }
    restore = swap('engineOpen', async () => ({ handle: null, answer: err({ code: 'engine/locked', kind: 2, message: 'Locked.' }) }));
    try {
      const f = (await E.Engine.open({}, host([], []))).failure;
      assert.deepStrictEqual([f.message, f.details], ['error_generic', 'engine: open: engine/locked (FAILED)\nLocked.']);
    } finally {
      restore();
    }
    restore = swap('engineOpen', async () => ({ handle: null, answer: new ArrayBuffer(0) }));
    try {
      assert.strictEqual((await E.Engine.open({}, host([], []))).failure.details, 'engine: open: no answer');
    } finally {
      restore();
    }
    restore = swap('engineOpen', async () => { throw new TypeError('no such function'); });
    try {
      const f = (await E.Engine.open({}, host([], []))).failure;
      assert.deepStrictEqual([f.message, f.details], [BROKEN, 'TypeError: no such function']);
    } finally {
      restore();
    }
  });

  it('asks it, and takes only the answer to that request', async () => {
    const restores = [swap('engineOpen', async () => ({ handle: { h: 2 }, answer: new ArrayBuffer(0) }))];
    let answer = (req) => ab(V1.Response.encode(new V1.Response({ id: req.id })).finish());
    let closed = 0;
    restores.push(swap('engineCall', async (_h, bytes) => answer(V1.Request.decode(new Uint8Array(bytes)))));
    restores.push(swap('engineClose', async () => { closed++; }));
    try {
      const e = (await E.Engine.open({}, host([], []))).ok;
      const first = await e.call({ engineHello: {} }, 'hello');
      assert.strictEqual(first.ok.id, 1);
      assert.strictEqual((await e.call({ engineHello: {} }, 'hello')).ok.id, 2, 'each request its own id');
      answer = () => ab(V1.Response.encode(new V1.Response({ id: 99 })).finish());
      assert.strictEqual((await e.call({}, 'x')).failure.details, 'x: the answer is to another request');
      answer = () => new Uint8Array([0xff, 0xff]).buffer;
      assert.match((await e.call({}, 'x')).failure.details, /^x: the answer does not read/);
      answer = () => err({ code: 'clip/muted', kind: 1, message: 'Muted.' });
      assert.strictEqual((await e.call({}, 'clip')).failure.message, 'why_muted_t');
      answer = () => { throw new Error('gone'); };
      assert.strictEqual((await e.call({}, 'x')).failure.details, 'Error: gone');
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
