// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What the pages show and do (model/AppModel.ets) and the processes beside
// it (joining, adding, inviting, the notifications of the
// group's changes, bug reports, what the Share menu kept), under Node with
// shim.cjs (run.sh): on the core's fake engine (docs/api.md, "The fake
// engine") and on a scripted engine for the answers the fake never gives,
// with the stand-in kits of kits.cjs. What each test expects comes from
// the fake engine's scenarios as docs/api.md describes them and from the
// model's comments.
'use strict';
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { describe, it, afterEach } = require('node:test');

const kits = require('./kits.cjs');
const { web, notes, prefs, reset, until } = kits;

const { napi, out } = require('./shim.cjs');
const ets = path.join(out, 'entry/src/main/ets');
const { AppModel, Tile, refusal } = require(path.join(ets, 'model/AppModel.js'));
const { Membership } = require(path.join(ets, 'core/Membership.js'));
const { Leaving } = require(path.join(ets, 'model/Member.js'));
const { cbb } = require(path.join(ets, 'api/cbb.js'));
const { Result } = require(path.join(ets, 'core/Core.js'));
const { Failure } = require(path.join(ets, 'core/Errors.js'));
const { shownDigits } = require(path.join(ets, 'model/Joining.js'));
const { Shared } = require(path.join(ets, 'common/Share.js'));
const { queueShared, queuedShares, dropShare } = require(path.join(ets, 'model/ShareQueue.js'));
const { Events, seenOf, between } = require(path.join(ets, 'model/Events.js'));
const { isInvitation, readInvitation } = require(path.join(ets, 'model/Invite.js'));

const V1 = cbb.api.v1;
const ME = '01'.repeat(16);
const MAC = '02'.repeat(16);
const OFFICE = '03'.repeat(16);
const GROUP = '7f3a 91c2 0b44 e8d1';

function folder() {
  return fs.mkdtempSync(path.join(os.tmpdir(), 'cbb-app-'));
}

const apps = [];
// An app on the fake engine of scenario: its folder holds membership, if
// given; the engine is opened.
async function started(scenario, membership) {
  globalThis.cbbScenario = scenario;
  const a = new AppModel();
  apps.push(a);
  const dir = folder();
  if (membership !== undefined) assert.strictEqual(membership.save(dir), undefined);
  const p = prefs();
  a.init(dir, p);
  a.prefsUsed = p;
  a.dirUsed = dir;
  await a.startMember();
  return a;
}

afterEach(async () => {
  while (apps.length > 0) await apps.pop().stopMember();
  reset();
});

// Moves the engine's process name on until it ends, as the steps that
// need nobody go.
async function steps(member, name) {
  for (let v = 0; v < 10; v++) {
    const r = await member.req({ processNext: { process: name, version: 100 } }, 'next');
    if (r.ok === undefined) return;
    const s = r.ok.processState;
    if (s.done || s.failed || s.closed) return;
  }
}

// An engine that answers each operation as the test says (a Response's
// fields, a Failure, or a promise of either); anything else is
// unavailable.
function scripted(answers) {
  const e = {
    calls: [],
    call: async (request, what) => {
      const op = Object.keys(request).find((k) => request[k] !== undefined && k !== 'api' && k !== 'id');
      e.calls.push([op, request[op]]);
      const a = answers[op];
      if (a === undefined) return Result.failed(new Failure('unavailable', `${what}: engine/unavailable`, 'engine/unavailable'));
      const r = await a(request[op]);
      if (r instanceof Failure) return Result.failed(r);
      return Result.of(V1.Response.create(r));
    },
    keys: () => {},
    close: async () => {},
  };
  return e;
}

// An app on a scripted engine whose member runs a group as the device ME,
// in the role membership says.
function onScript(answers, membership = Membership.of(ME, GROUP, true)) {
  const a = new AppModel();
  const dir = folder();
  a.init(dir, prefs());
  a.membership = membership;
  const e = scripted(answers);
  a.member.engine = e;
  a.member.running = true;
  return { a, e, dir };
}

const refused = (code, details = '') => new Failure(`refused ${code}`, `x: ${code}`, code, details);
const done = () => ({ done: {} });

describe('the app on the fake engine', () => {
  it('starts with no group: the engine is open and runs nothing', async () => {
    const a = await started('no_group');
    assert.strictEqual(a.membership, undefined);
    assert.strictEqual(a.member.isOpen(), true);
    assert.strictEqual(a.member.running, false);
    assert.strictEqual(a.isAdmin(), false);
    assert.strictEqual(a.isRoot(), false);
    // In no group there is nothing to change.
    assert.strictEqual(await a.manage('remove', MAC), false);
    assert.match(a.error, /^why_not_in_group_t/);
    a.startInvite(60);
    assert.strictEqual(a.invite.state, 'idle');
  });

  it('mutes another device as a member, and changes nothing of the group', async () => {
    const a = await started('member');
    assert.strictEqual(a.isAdmin(), false);
    assert.strictEqual(await a.manage('mute', MAC, '', 60), true, a.error);
    assert.strictEqual(await a.manage('remove', MAC), false);
    assert.match(a.error, /^error_not_admin/);
  });

  it('joins by its own code and digits', async () => {
    const a = await started('no_group');
    const j = a.joining;
    assert.strictEqual(a.beginJoining(), false);
    assert.strictEqual(j.step, 'idle');
    await j.show();
    assert.deepStrictEqual([j.step, j.qr, j.digits], ['shows', 'cbb://joiner?fake', '12345678']);
    assert.strictEqual(shownDigits(j.digits), '1234 5678');
    await steps(a.member, j.process);
    await until(() => j.step === 'done');
    await until(() => a.membership !== undefined && a.member.running);
    assert.strictEqual(a.membership.member.device, ME);
    assert.strictEqual(a.membership.member.group, GROUP);
    assert.strictEqual(a.isRoot(), false);
    // member.json keeps it.
    const kept = Membership.load(a.dirUsed);
    assert.strictEqual(kept.member.device, ME);
    // In the group it adds others.
    assert.strictEqual(a.beginJoining(), true);
  });

  it('joins by the code of the main device, and stops', async () => {
    const a = await started('no_group');
    const j = a.joining;
    a.beginJoining();
    for (const [code, why] of [['cbb://joiner?x', 'join_own_code'], ['https://cbb.tools', 'join_not_code']]) {
      await j.scanned(code);
      assert.strictEqual(j.step, 'idle', 'the camera reads on');
      assert.ok(j.error.startsWith(why), j.error);
    }
    await j.scanned(' cbb://pair?fake ');
    assert.deepStrictEqual([j.step, j.error], ['looks', '']);
    const name = j.process;
    assert.ok(name.length > 0);
    // Another code takes the place of the process.
    await j.show();
    assert.strictEqual(j.step, 'shows');
    assert.notStrictEqual(j.process, name);
    assert.match((await a.member.req({ processClose: { process: name } }, 'close')).failure.code, /^process\/unknown$/);
    await j.stop();
    assert.deepStrictEqual([j.step, j.process, j.qr, j.digits], ['idle', '', '', '']);
  });

  it('joins by an invitation from afar', async () => {
    const a = await started('no_group');
    assert.strictEqual(isInvitation(' cbb://join#phone '), true);
    assert.strictEqual(isInvitation('https://cbb.tools'), false);
    const read = await readInvitation(a.member, ' cbb://join#phone ');
    assert.strictEqual(read.text, 'cbb://join#phone');
    assert.strictEqual(read.error, '');
    // An invitation names no kind of device: any of them reads.
    const any = await readInvitation(a.member, 'cbb://join#x');
    assert.strictEqual(any.error, '');
    const not = await readInvitation(a.member, 'hello');
    assert.match(not.error, /This is not an invitation of CBB/);
    a.startJoinByInvite('cbb://join#phone');
    await until(() => a.join.process.length > 0);
    assert.strictEqual(a.join.state, 'dialing');
    await steps(a.member, a.join.process);
    await until(() => a.join.state === 'joined');
    assert.strictEqual(a.join.fingerprint, '31415 92653 58979 32384 62643 38327');
    await until(() => a.membership !== undefined);
    assert.strictEqual(a.membership.member.group, GROUP);
  });

  it('the group of 0.6 is erased at the first start', () => {
    const a = new AppModel();
    const dir = folder();
    const file = path.join(dir, 'member.json');
    fs.writeFileSync(file, JSON.stringify({ v: 1, member: { device: ME, group06: GROUP } }));
    fs.mkdirSync(path.join(dir, 'received'));
    fs.writeFileSync(path.join(dir, 'seal.key'), 'x');
    a.init(dir, prefs());
    assert.strictEqual(a.membership, undefined);
    assert.strictEqual(a.error, '');
    assert.deepStrictEqual(fs.readdirSync(dir), []);
  });

  it('a member.json that does not read shows it', () => {
    const a = new AppModel();
    const dir = folder();
    fs.writeFileSync(path.join(dir, 'member.json'), JSON.stringify({ v: 99, member: { device: ME } }));
    a.init(dir, prefs());
    assert.strictEqual(a.membership, undefined);
    assert.match(a.error, /^The phone could not read its group/);
    fs.writeFileSync(path.join(dir, 'member.json'), '{');
    a.init(dir, prefs());
    assert.match(a.error, /member\.json: SyntaxError/);
  });

  it('the root of the fake group manages its devices', async () => {
    const a = await started('root', Membership.of(ME, GROUP, true));
    assert.strictEqual(a.member.running, true);
    assert.strictEqual(a.isRoot(), true);
    assert.strictEqual(a.isAdmin(), true);
    assert.strictEqual(await a.manage('rename', OFFICE, 'Work PC'), true);
    await until(() => a.member.nameOf(OFFICE) === 'Work PC');
    assert.strictEqual(await a.manage('make_admin', OFFICE), true);
    assert.strictEqual(a.error, '');
    const office = () => a.member.devices.find((d) => d.id === OFFICE);
    await until(() => office().admin === true);
    assert.strictEqual(await a.manage('take_admin', OFFICE), true);
    await until(() => office().admin === false && office().may.includes('make_admin'));
    // A command reaches the Mac, which is online.
    for (const action of ['mute', 'unmute', 'sync_off', 'sync_on']) {
      assert.strictEqual(await a.manage(action, MAC, undefined, 5), true, action);
    }
    // The Office PC is offline: the command did not reach it.
    assert.strictEqual(await a.manage('mute', OFFICE), false);
    assert.match(a.error, /^error_device_not_connected/);
    assert.match(a.error, /the device is offline/);
    assert.strictEqual(await a.manage('nope', MAC), false);
    assert.match(a.error, /^error_broken/);
    assert.strictEqual(await a.manage('remove', OFFICE), true);
    await until(() => a.member.devices.length === 2);
    assert.strictEqual(await a.pasteOn(MAC, 'hello', 'type', true, false), true);
    const file = path.join(a.dirUsed, 'a.txt');
    fs.writeFileSync(file, 'abc');
    assert.strictEqual(await a.pasteMedia(MAC, [file], ['text/plain'], false), true);
    assert.strictEqual(await a.pasteMedia(MAC, [path.join(a.dirUsed, 'gone')], ['text/plain'], false), false);
    assert.match(a.error, /^error_share_nothing/);
    await a.setGroupKeyLevel('proven');
    assert.strictEqual(a.error, '');
    await a.setGroupTtl(120000, undefined);
    assert.strictEqual(a.error, '');
    await until(() => a.member.ttlMs === 120000);
    await a.setGroupTtl(undefined, 1000);
    assert.match(a.error, /A secret lives from 5 seconds to 1 minute/);
  });

  it('the root closes the group for the others, stays in it and leaves later', async () => {
    const a = await started('root', Membership.of(ME, GROUP, true));
    assert.deepStrictEqual(a.closeNames(), ['Mac', 'Office PC']);
    assert.strictEqual(await a.leave(), false);
    assert.deepStrictEqual(a.closesFor, ['Mac', 'Office PC']);
    // Closed: the phone is still in the group and tells those that were off.
    assert.strictEqual(await a.leave(Leaving.CLOSE), false);
    assert.strictEqual(a.error, '');
    assert.strictEqual(a.covering, '');
    assert.ok(a.membership !== undefined);
    await until(() => a.member.groupClosed());
    assert.deepStrictEqual(a.closeNames(), []);
    // From now on it only leaves, with nobody to name.
    globalThis.cbbScenario = 'no_group';
    assert.strictEqual(await a.leave(), true);
    assert.deepStrictEqual(a.closesFor, []);
    assert.strictEqual(a.membership, undefined);
    assert.strictEqual(fs.existsSync(path.join(a.dirUsed, 'member.json')), false);
    assert.strictEqual(a.error, '');
    // The engine opens again for the next join.
    assert.strictEqual(a.member.isOpen(), true);
    assert.strictEqual(a.member.running, false);
  });

  it('the root whose key for closing is gone is asked, and then leaves the group to the others', async () => {
    const a = await started('root_key_lost', Membership.of(ME, GROUP, true));
    assert.strictEqual(await a.leave(Leaving.CLOSE), false);
    assert.strictEqual(a.keysGone, true);
    assert.match(a.error, /key_lost/);
    assert.ok(a.membership !== undefined);
    globalThis.cbbScenario = 'no_group';
    assert.strictEqual(await a.leave(Leaving.WITHOUT_CLOSING), true);
    assert.strictEqual(a.keysGone, false);
    assert.strictEqual(a.membership, undefined);
    assert.strictEqual(a.error, '');
  });

  it('a member sees who stays, and is not the root before the new recovery key', async () => {
    const a = await started('member', Membership.of(ME, GROUP, false));
    const preview = await a.changePreview({ text: 'ABCD EFGH' }, []);
    assert.ok(preview !== undefined, a.error);
    assert.deepStrictEqual(preview.rows.map((r) => [r.name, r.outcome]), [['Mate', 'stays'], ['Mac', 'stays'], ['Office PC', 'stays']]);
    // Leaving the Office PC out marks it so.
    const again = await a.changePreview({ text: 'ABCD EFGH' }, [OFFICE]);
    assert.strictEqual(again.rows[2].outcome, 'out');
    // The engine shows the group's new recovery key next, which the app has
    // no page for yet: it says so and never that the group moved.
    assert.strictEqual(await a.changeRoot({ text: 'ABCD EFGH' }, [OFFICE]), false);
    assert.match(a.error, /^error_not_yet/);
    assert.strictEqual(a.changing, '');
    assert.strictEqual(a.isRoot(), false);
    // The change is over: nothing is left to confirm.
    assert.strictEqual(await a.changeRoot({}, []), false);
  });

  it('a change of root the person left ends', async () => {
    const a = await started('member', Membership.of(ME, GROUP, false));
    assert.ok(await a.changePreview({ qr: 'cbb://recovery#x' }, []));
    const p = a.changing;
    a.cancelChangeRoot();
    assert.strictEqual(a.changing, '');
    await until(async () => true);
    const r = await a.member.req({ processNext: { process: p, version: 0 } }, 'next');
    await until(() => true);
    assert.ok(r.failure === undefined || r.failure.code === 'process/unknown');
  });

  it('the root may not change the root', async () => {
    const a = await started('root', Membership.of(ME, GROUP, true));
    assert.strictEqual(await a.changePreview({ text: 'x' }, []), undefined);
    assert.match(a.error, /This device is the group's main device already/);
  });

  it('invites a phone from afar, which joins once the person says yes', async () => {
    const a = await started('root', Membership.of(ME, GROUP, true));
    a.startInvite(3600);
    await until(() => a.invite.state === 'open');
    assert.strictEqual(a.invite.text, 'cbb://join#fake');
    assert.strictEqual(a.invite.expiresMs, 1800000000000 + 3600000);
    await a.member.req({ processNext: { process: a.invite.process, version: 1 } }, 'next');
    await a.member.req({ processNext: { process: a.invite.process, version: 2 } }, 'next');
    await until(() => a.invite.state === 'joining');
    assert.strictEqual(a.invite.joiningName, 'Pixel');
    assert.strictEqual(a.invite.joiningKind, 2, 'a phone');
    a.invite.answer(true);
    await until(() => a.invite.state === 'done');
    assert.strictEqual(a.invite.joined, 'Pixel');
    assert.strictEqual(a.invite.text, '');
    await a.invite.cancel();
    assert.strictEqual(a.invite.state, 'idle');
    // A declined one fails.
    a.startInvite(60);
    await until(() => a.invite.state === 'open');
    await a.member.req({ processNext: { process: a.invite.process, version: 1 } }, 'next');
    await a.member.req({ processNext: { process: a.invite.process, version: 2 } }, 'next');
    await until(() => a.invite.state === 'joining');
    a.invite.answer(false);
    await until(() => a.invite.state === 'failed');
    assert.match(a.invite.error, /^join_invite_refused/);
  });

  it('adds a device after the person said yes', async () => {
    const a = await started('root', Membership.of(ME, GROUP, true));
    const j = a.joining;
    assert.strictEqual(a.beginJoining(), true);
    await j.scanned('cbb://pair?x');
    assert.match(j.error, /^join_group_code/);
    await j.typed('0000 0000');
    assert.strictEqual(j.step, 'failed', 'the person types them once more');
    assert.match(j.error, /^join_wrong_digits/);
    await j.typed('12345678');
    assert.deepStrictEqual([j.step, j.error], ['looks', '']);
    await a.member.req({ processNext: { process: j.process, version: 1 } }, 'next');
    await until(() => j.step === 'asks');
    assert.strictEqual(j.name, 'Pixel');
    assert.deepStrictEqual([j.kind, j.keys], [V1.DeviceKind.PHONE, 'hardware'], 'what it says of itself');
    // The person does not confirm it to the system, then does.
    const answer = a.member.answer;
    a.member.answer = async () => new Failure('error_not_confirmed_here', 'x', 'owner/declined', '');
    await j.confirm();
    assert.strictEqual(j.step, 'asks');
    assert.match(j.error, /^error_not_confirmed_here/);
    a.member.answer = answer;
    await j.confirm();
    assert.deepStrictEqual([j.step, j.error], ['adds', '']);
    assert.ok(j.runs());
    await a.member.req({ processNext: { process: j.process, version: 3 } }, 'next');
    await until(() => j.step === 'done');
    assert.strictEqual(j.name, 'Pixel');
    assert.ok(!j.runs());
    await j.stop();
  });

  it('a device that waits for a yes hears no when the person leaves', async () => {
    const a = await started('root', Membership.of(ME, GROUP, true));
    const j = a.joining;
    a.beginJoining();
    await j.show();
    assert.deepStrictEqual([j.step, j.qr, j.digits], ['shows', 'cbb://pair?fake', '']);
    await a.member.req({ processNext: { process: j.process, version: 1 } }, 'next');
    await until(() => j.step === 'asks');
    const said = [];
    const answer = a.member.answer.bind(a.member);
    a.member.answer = async (p, what) => { said.push([p.confirm, p.version]); return answer(p, what); };
    await j.stop();
    assert.deepStrictEqual(said, [[false, 2]]);
    assert.strictEqual(j.step, 'idle');
  });

  it('new digits, an end and an engine that does not run', async () => {
    const a = await started('no_group');
    const j = a.joining;
    a.beginJoining();
    let follow;
    const asked = [];
    a.member.openProcess = async (open, what, f) => {
      asked.push(open.replaces);
      if (open.replaces === 'p1') return Result.failed(new Failure('x', 'x', 'process/unknown', ''));
      follow = f;
      const n = `p${asked.length}`;
      f({ process: n, version: 1, showCode: { qr: 'q', digits: '87654321', modules: ['1'] } });
      return Result.of(n);
    };
    a.member.answer = async (p) => { asked.push(p); return undefined; };
    await j.show();
    const late = { code: 'join/digits_late', kind: 1, message: 'over' };
    follow({ process: 'p1', version: 2, showCode: { qr: 'q', digits: '87654321', digitsError: late } });
    assert.match(j.error, /^join_digits_late/);
    await j.newDigits();
    assert.deepStrictEqual(asked.pop(), { digits: true, process: 'p1', version: 2 });
    follow({ process: 'p1', version: 1, sentToRoot: {} });
    assert.strictEqual(j.step, 'shows', 'an old state is nothing');
    follow({ process: 'p1', version: 3, sentToRoot: {} });
    assert.deepStrictEqual([j.step, j.error], ['waits', '']);
    const before = follow;
    // The process before is gone already.
    await j.show();
    assert.deepStrictEqual(asked, ['', 'p1', '']);
    before({ process: 'p1', version: 9, sentToRoot: {} });
    assert.strictEqual(j.step, 'shows', 'the one left behind says nothing');
    follow({ process: 'p3', version: 2, closed: { reason: 'replaced' } });
    assert.deepStrictEqual([j.step, j.process], ['over', '']);
    assert.ok(j.error.length > 0);
    // One that takes the place of another and does not open ends that too.
    await j.show();
    const closed = [];
    a.member.closeProcess = async (n) => { closed.push(n); };
    a.member.openProcess = async () => Result.failed(new Failure('no lan', 'x', 'engine/lan', ''));
    const name = j.process;
    await j.show();
    assert.deepStrictEqual([j.step, j.process], ['over', '']);
    assert.match(j.error, /^no lan/);
    assert.deepStrictEqual(closed, [name]);
  });

  it('a new group shows its recovery sheet and runs once it is kept', async () => {
    const a = await started('no_group');
    assert.strictEqual(await a.makeGroup(), true, a.error);
    assert.strictEqual(a.recoveryText.split('\n').length, 4);
    assert.strictEqual(a.recoveryQr, 'cbb://recovery#fake');
    assert.strictEqual(await a.finishGroup(true), true, a.error);
    assert.strictEqual(a.isRoot(), true);
    // In a group: no second one.
    a.membership = Membership.of(ME, GROUP, true);
    assert.strictEqual(await a.makeGroup(), false);
  });

  it('a break of the engine shows and is filed', async () => {
    const a = await started('member', Membership.of(ME, GROUP, false));
    a.member.onPanic('at core.rs:1');
    assert.match(a.error, /^bug_broke_restarted\n\nat core\.rs:1/);
    // In debug mode the app asks nothing.
    await until(() => true);
    assert.strictEqual(a.bugs.asking, false);
  });

  it('sends what the Share menu kept once the group runs', async () => {
    globalThis.cbbScenario = 'member';
    const a = new AppModel();
    apps.push(a);
    const dir = folder();
    // No group yet: nothing is kept.
    const s = new Shared();
    s.text = 'shared text';
    assert.match(queueShared(dir, s).message, /^share_no_group/);
    Membership.of(ME, GROUP, false).save(dir);
    assert.strictEqual(queueShared(dir, s), undefined);
    const file = path.join(folder(), 'f.txt');
    fs.writeFileSync(file, 'abc');
    const f = new Shared();
    f.files = [file];
    f.types = ['text/plain'];
    // Files go to one device, from its page: Share keeps none.
    assert.match(queueShared(dir, f).message, /^error_media_one_device/);
    assert.strictEqual(queuedShares(dir).length, 1);
    a.init(dir, prefs());
    await a.startMember();
    assert.strictEqual(queuedShares(dir).length, 0);
    assert.strictEqual(a.member.last, 'shared text');
  });

  it('the settings the app keeps', async () => {
    const a = await started('member', Membership.of(ME, GROUP, false));
    const p = a.prefsUsed;
    a.setAdvanced(true);
    assert.strictEqual(p.values.get('advanced'), true);
    a.setDeviceList(true);
    assert.strictEqual(p.values.get('device_list'), true);
    a.setWideLayout('list');
    assert.strictEqual(p.values.get('wide_layout'), 'list');
    assert.strictEqual(a.tipClosed('tip_x'), false);
    a.closeTip('tip_x');
    assert.strictEqual(a.tipClosed('tip_x'), true);
    a.setErrorDetails(false);
    // A debug build shows the details whatever the setting.
    assert.strictEqual(a.errorDetails, true);
    const b = new AppModel();
    b.init(folder(), p);
    assert.strictEqual(b.advanced, true);
    assert.strictEqual(b.deviceList, true);
    assert.strictEqual(b.wideLayout, 'list');
    assert.strictEqual(b.tipClosed('tip_y'), false);
  });

  it('the tiles in the member\'s order, and an arrangement the fake refuses', async () => {
    const a = await started('member', Membership.of(ME, GROUP, false));
    const tiles = a.arranged(a.member.devices);
    assert.deepStrictEqual(tiles.map((t) => t.device.name), ['Mac', 'Office PC']);
    assert.strictEqual(a.hasArrangement(), false);
    a.member.view = { tiles: [{ collection: { id: 'c', name: 'Home', devices: [{ id: MAC, name: '' }] } }, {}], custom: true };
    const c = a.arranged(a.member.devices);
    assert.strictEqual(c.length, 1);
    assert.strictEqual(c[0].kind, 'collection');
    assert.strictEqual(c[0].devices[0].name, 'Mac');
    assert.strictEqual(a.hasArrangement(), true);
    a.member.viewed = false;
    assert.strictEqual(a.arranged(a.member.devices).length, 3);
    const before = a.arrangement;
    assert.strictEqual(await a.arrange({ op: 'reset' }), false);
    assert.strictEqual(a.arrangement, before + 1);
    assert.ok(new Tile().kind === 'device');
  });

  it('notifies of the group\'s changes it saw', async () => {
    const a = await started('root', Membership.of(ME, GROUP, true));
    // The first look only remembers.
    assert.deepStrictEqual(a.events.recent, []);
    await a.manage('make_admin', OFFICE);
    await until(() => a.events.recent.length === 1);
    assert.deepStrictEqual(a.events.recent, ['event_admin']);
    await until(() => notes.posted.length === 1);
    a.events.setOn('devices', false);
    await a.manage('remove', OFFICE);
    await until(() => a.events.recent.length === 2);
    assert.strictEqual(notes.posted.length, 1);
    // Received files are told of too.
    a.member.onSaved('/x', 1);
    a.member.onSaved('/x', 3);
    await until(() => notes.posted.length === 3);
    assert.deepStrictEqual(notes.posted.slice(1), ['notify_saved_one', 'notify_saved']);
  });
});

describe('the app on a scripted engine', () => {
  it('a command a device refused says why, by its word', async () => {
    let answer = refused('command/paste_off', 'off');
    const { a } = onScript({ commandSend: () => answer, engineStatus: () => ({ engineStatus: {} }), devicesList: () => ({ devicesList: { devices: [{ id: Buffer.from(MAC, 'hex'), name: 'Mac' }] } }) });
    await a.member.pollDevices();
    assert.strictEqual(await a.pasteOn(MAC, 'x', 'paste', false, true), false);
    assert.match(a.error, /^refused_paste_off\n\npaste: on 0202.*command\/paste_off: off/);
    answer = refused('command/locked', 'nobody is at it');
    assert.strictEqual(await a.manage('mute', MAC), false);
    assert.match(a.error, /^refused_locked/);
    answer = refused('command/refused');
    assert.strictEqual(await a.manage('mute', MAC), false);
    assert.match(a.error, /^refused_other/);
  });

  it('the refusals by their words', () => {
    assert.strictEqual(refusal('locked', 'Mac'), 'refused_locked');
    assert.strictEqual(refusal('something new', ''), 'refused_other');
  });

  it('a busy app sends no second change', async () => {
    let release;
    const { a } = onScript({ adminsMake: () => new Promise((r) => { release = () => r(done()); }) });
    const first = a.manage('make_admin', MAC);
    assert.strictEqual(await a.manage('make_admin', MAC), false);
    assert.strictEqual(await a.pasteMedia(MAC, [], [], false), false);
    assert.strictEqual(await a.leave(), false);
    release();
    assert.strictEqual(await first, true);
  });

  it('requires attestation or not, only on the root', async () => {
    const asked = [];
    const { a } = onScript({ groupKeyLevel: (r) => { asked.push(r.level); return { groupKeyLevel: {} }; } });
    await a.setGroupKeyLevel('proven');
    await a.setGroupKeyLevel('hardware');
    assert.deepStrictEqual(asked, [V1.KeyLevel.KEY_PROVEN, V1.KeyLevel.KEY_HARDWARE]);
    a.membership = Membership.of(ME, GROUP, false);
    await a.setGroupKeyLevel('proven');
    assert.strictEqual(asked.length, 2, 'a member sets no level');
  });

  it('the root\'s duty: what the attestations show', async () => {
    const asked = [];
    const { a } = onScript({
      hostAttestStatus: () => ({ hostAttestStatus: { pending: 1 } }),
      hostAttestVerify: () => { asked.push('verify'); return { hostAttestVerify: { recorded: 1 } }; },
    });
    a.member.attestFetched = Date.now();
    await a.duties();
    assert.deepStrictEqual(asked, ['verify']);
    // Quiet: a duty that fails only logs.
    const no = onScript({ hostAttestStatus: () => ({ hostAttestStatus: { pending: 1 } }), hostAttestVerify: () => refused('attest/x') });
    no.a.member.attestFetched = Date.now();
    await no.a.duties();
    assert.strictEqual(no.a.error, '');
    // Not the root: no duties.
    no.a.membership = Membership.of(ME, GROUP, false);
    await no.a.duties();
  });

  it('a leave or a closing that fails says why and keeps the group', async () => {
    const no = onScript({ groupLeave: () => refused('group/x') });
    assert.strictEqual(await no.a.leave(), false);
    assert.match(no.a.error, /^refused group\/x/);
    assert.strictEqual(await no.a.leave(Leaving.CLOSE), false);
    assert.match(no.a.error, /^refused group\/x/);
    assert.ok(no.a.membership !== undefined);
  });

  it('a group that is over takes its keys and the membership with it, and asks nothing of the engine', async () => {
    globalThis.cbbScenario = 'no_group';
    const asked = [];
    const { a, dir } = onScript({ groupLeave: () => { asked.push('leave'); return refused('group/x'); } });
    apps.push(a);
    a.member.over = 'removed';
    assert.strictEqual(await a.groupOver(), true);
    assert.strictEqual(a.membership, undefined);
    assert.strictEqual(fs.existsSync(path.join(dir, 'member.json')), false);
    assert.deepStrictEqual(asked, []);
    assert.strictEqual(a.error, '');
    // Again, as when the page and the event both saw it: nothing is left to do.
    assert.strictEqual(await a.groupOver(), true);
  });

  // A phone on a script that makes a group: status says whether it runs one,
  // answer what the engine does with the person's answer.
  async function making(answer) {
    globalThis.cbbScenario = 'no_group';
    const a = new AppModel();
    apps.push(a);
    a.init(folder(), prefs());
    await a.member.open(a.dir, 'Phone');
    const said = [];
    let group = '';
    const real = a.member.engine;
    a.member.engine = scripted({
      processOpen: () => ({ processOpen: { process: 'p1', state: { process: 'p1', version: 1, showRecovery: { text: ['ONE', 'TWO'], modules: ['10'], qr: 'cbb://recovery#q' } } } }),
      engineStatus: () => ({ engineStatus: { device: { id: Buffer.from(ME, 'hex') }, group } }),
      devicesList: () => ({ devicesList: { devices: [{ id: Buffer.from(ME, 'hex'), self: true }] } }),
      groupSnapshot: () => ({ groupSnapshot: { group: GROUP, role: V1.EngineHelloResult.Role.ROOT } }),
      awayStatus: () => ({ away: {} }),
      processAnswer: (r) => {
        said.push(r.saved ? 'saved' : r.skip ? 'skip' : 'other');
        const no = answer();
        if (no === undefined) group = GROUP;
        return no ?? done();
      },
      processClose: () => { said.push('close'); return done(); },
    });
    assert.strictEqual(await a.makeGroup(), true, a.error);
    assert.strictEqual(a.recoveryText, 'ONE\nTWO');
    assert.deepStrictEqual(a.recoveryModules, ['10']);
    assert.strictEqual(a.recoveryQr, 'cbb://recovery#q');
    assert.strictEqual(a.membership, undefined, 'no group before the person kept its key');
    return { a, said, end: () => { a.member.engine = real; } };
  }

  it('a new group stands once its key is kept, or the person goes without', async () => {
    for (const kept of [true, false]) {
      const { a, said, end } = await making(() => undefined);
      assert.strictEqual(await a.finishGroup(kept), true, a.error);
      assert.strictEqual(a.isRoot(), true);
      assert.strictEqual(a.recoveryText, '');
      assert.deepStrictEqual(said, [kept ? 'saved' : 'skip', 'close']);
      a.dropRecovery();
      assert.strictEqual(said.length, 2);
      end();
    }
  });

  it('a new group that the disk did not take keeps its key on the screen', async () => {
    let no = refused('records/files');
    const { a, end } = await making(() => no);
    assert.strictEqual(await a.finishGroup(true), false);
    assert.strictEqual(a.membership, undefined);
    assert.strictEqual(a.recoveryText, 'ONE\nTWO');
    assert.match(a.error, /^refused records\/files/);
    no = undefined;
    assert.strictEqual(await a.finishGroup(true), true, a.error);
    assert.strictEqual(a.error, '');
    assert.strictEqual(a.isRoot(), true);
    end();
  });

  it('a key of no group leaves the screen', async () => {
    // The engine started again: there is nothing left to make.
    const gone = await making(() => refused('process/unknown'));
    assert.strictEqual(await gone.a.finishGroup(true), false);
    assert.strictEqual(gone.a.recoveryText, '');
    assert.notStrictEqual(gone.a.error, '');
    assert.strictEqual(gone.a.membership, undefined);
    gone.end();
    // The page went away without an answer: the engine drops the group.
    const left = await making(() => undefined);
    left.a.dropRecovery();
    assert.strictEqual(left.a.recoveryText, '');
    await until(() => left.said.length === 1);
    assert.deepStrictEqual(left.said, ['close']);
    assert.strictEqual(left.a.membership, undefined);
    left.end();
  });

  it('a new group that fails says why', async () => {
    globalThis.cbbScenario = 'no_group';
    const a = new AppModel();
    apps.push(a);
    a.init(folder(), prefs());
    await a.member.open(a.dir, 'Phone');
    const real = a.member.engine;
    let open = () => ({ processOpen: { process: 'p1', state: { process: 'p1', failed: { error: { code: 'group/x', message: 'No group.' } } } } });
    a.member.engine = scripted({ processOpen: () => open(), processClose: () => done() });
    assert.strictEqual(await a.makeGroup(), false);
    // The app's own words, the engine's English in the details.
    assert.match(a.error, /^error_generic\n/);
    assert.match(a.error, /\nNo group\.$/);
    open = () => ({ processOpen: { process: 'p1', state: { process: 'p1', failed: {} } } });
    assert.strictEqual(await a.makeGroup(), false);
    assert.match(a.error, /^error_broken/);
    open = () => refused('process/x');
    assert.strictEqual(await a.makeGroup(), false);
    assert.match(a.error, /^refused process\/x/);
    a.member.engine = real;
  });

  it('a change of root that fails says why', async () => {
    let confirm = () => refused('change/x');
    const { a } = onScript({
      processOpen: () => ({ processOpen: { process: 'c1', state: { process: 'c1', needKey: {} } } }),
      processAnswer: (r) => (r.confirm ? confirm() : done()),
      processNext: () => ({ processState: { process: 'c1', preview: { rows: [{ device: { id: Buffer.from(MAC, 'hex') }, outcome: 'stays' }] } } }),
      processClose: () => done(),
    }, Membership.of(ME, GROUP, false));
    a.member.devices = [{ id: MAC, name: 'Mac' }];
    const p = await a.changePreview({ text: 'x' }, []);
    assert.deepStrictEqual(p.rows, [{ device: MAC, name: 'Mac', os: '', outcome: 'stays' }]);
    assert.strictEqual(await a.changeRoot({ text: 'x' }, []), false);
    assert.match(a.error, /^refused change\/x/);
    // A failed state of the process fails it too.
    confirm = () => done();
    a.member.engine.call = ((orig) => async (r, w) => (r.processNext ? Result.of(V1.Response.create({ processState: { failed: { error: { code: 'root/x', message: 'Root failed.' } } } })) : orig(r, w)))(a.member.engine.call);
    a.membership = Membership.of(ME, GROUP, false);
    a.membership.member.admin = true;
    assert.strictEqual(await a.changeRoot({ text: 'x' }, []), false);
    assert.match(a.error, /^error_generic\n/);
    assert.match(a.error, /\nRoot failed\.$/);
  });

  it('a preview that does not come says why', async () => {
    let next = () => ({ processState: { process: 'c1' } });
    let answer = () => done();
    const { a } = onScript({
      processOpen: () => ({ processOpen: { process: 'c1', state: { process: 'c1', needKey: {} } } }),
      processAnswer: (r) => answer(r),
      processNext: () => next(),
      processClose: () => done(),
    }, Membership.of(ME, GROUP, false));
    assert.strictEqual(await a.changePreview({ text: 'x' }, []), undefined);
    assert.match(a.error, /change root: no preview/);
    next = () => ({});
    assert.strictEqual(await a.changePreview({ card: true }, []), undefined);
    assert.match(a.error, /change root: no state/);
    next = () => ({ processState: { failed: {} } });
    assert.strictEqual(await a.changePreview({ card: true }, []), undefined);
    assert.match(a.error, /change root: failed/);
    next = () => refused('process/next');
    assert.strictEqual(await a.changePreview({ card: true }, []), undefined);
    answer = (r) => (r.leaveOut ? refused('leave/x') : done());
    assert.strictEqual(await a.changePreview({ card: true }, []), undefined);
    assert.match(a.error, /^refused leave\/x/);
    answer = (r) => (r.sheet ? refused('sheet/x') : done());
    a.changing = '';
    assert.strictEqual(await a.changePreview({ text: 'x' }, []), undefined);
    assert.match(a.error, /^refused sheet\/x/);
    assert.strictEqual(a.changing, '');
    const no = onScript({ processOpen: () => refused('open/x') }, Membership.of(ME, GROUP, false));
    assert.strictEqual(await no.a.changePreview({ text: 'x' }, []), undefined);
    assert.match(no.a.error, /^refused open\/x/);
    no.a.member.running = false;
    assert.strictEqual(await no.a.changePreview({ text: 'x' }, []), undefined);
  });
});

describe('the pieces beside the app', () => {
  it('the events between two looks', () => {
    const seen = seenOf([{ id: ME, name: 'Phone', self: true }, { id: 'a', name: 'B' }, { id: 'a', name: 'dup' }, { id: '', name: 'none' }, { id: 'c', name: 'A', admin: true }]);
    assert.deepStrictEqual([...seen.keys()], ['a', 'c']);
    const old = new Map([['a', { name: 'B', admin: false, root: false }], ['c', { name: 'A', admin: false, root: false }], ['d', { name: 'D', admin: false, root: false }]]);
    const now = new Map([['a', { name: 'B', admin: false, root: true }], ['c', { name: 'A', admin: true, root: false }], ['e', { name: 'C', admin: false, root: false }]]);
    assert.deepStrictEqual(between(old, now).map((e) => [e.kind, e.text]), [
      ['admins', 'event_admin'],
      ['takeover', 'event_takeover'],
      ['devices', 'event_joined'],
      ['devices', 'event_removed'],
    ]);
  });

  it('the notifications\' switches and what they keep', async () => {
    const e = new Events();
    assert.strictEqual(e.isOn('devices'), true);
    e.observe([{ id: 'a', name: 'A' }]);
    e.setOn('devices', false);
    e.forget();
    const p = prefs();
    e.init(p);
    e.observe([]);
    e.observe([{ id: 'a', name: 'A' }]);
    assert.deepStrictEqual(e.recent, []);
    // The same devices again tell nothing; a stored list that does not read
    // is only remembered anew.
    e.observe([{ id: 'a', name: 'A' }]);
    p.putSync('events_seen', '{');
    e.observe([{ id: 'a', name: 'A' }, { id: 'b', name: 'B' }]);
    assert.deepStrictEqual(e.recent, []);
    e.observe([{ id: 'a', name: 'A' }]);
    assert.deepStrictEqual(e.recent, ['event_removed']);
    notes.fails = new Error('off');
    e.post('x');
    await until(() => true);
    e.forget();
    assert.strictEqual(p.values.has('events_seen'), false);
  });

  it('what the Share menu keeps, and what it refuses', () => {
    const dir = folder();
    Membership.of(ME, GROUP, false).save(dir);
    assert.match(queueShared(dir, new Shared()).message, /^error_share_nothing/);
    // Files, with a text beside them or without: they go to one device.
    const b = new Shared();
    b.files = [path.join(dir, 'a')];
    b.types = ['x'];
    b.text = 'beside';
    assert.match(queueShared(dir, b).message, /^error_media_one_device/);
    // A text that cannot be written: nothing kept.
    const g = new Shared();
    g.text = 'x';
    fs.writeFileSync(path.join(dir, 'share-queue'), '');
    assert.match(queueShared(dir, g).message, /^share_failed/);
    fs.rmSync(path.join(dir, 'share-queue'));
    assert.strictEqual(queuedShares(dir).length, 0);
    // One cut short, one that does not read: both go.
    fs.mkdirSync(path.join(dir, 'share-queue', '1-cut'), { recursive: true });
    fs.mkdirSync(path.join(dir, 'share-queue', '2-bad'), { recursive: true });
    fs.writeFileSync(path.join(dir, 'share-queue', '2-bad', 'item.json'), '{');
    assert.strictEqual(queuedShares(dir).length, 0);
    assert.deepStrictEqual(fs.readdirSync(path.join(dir, 'share-queue')), []);
    // The group of 0.6 is none; one that does not read says so.
    const old = folder();
    fs.writeFileSync(path.join(old, 'member.json'), JSON.stringify({ v: 1, member: { device: ME } }));
    const t = new Shared();
    t.text = 'x';
    assert.match(queueShared(old, t).message, /^share_no_group/);
    fs.writeFileSync(path.join(old, 'member.json'), '{');
    assert.match(queueShared(old, t).message, /^The phone could not read its group/);
    dropShare({ dir: path.join(dir, 'nothing') });
  });
});
