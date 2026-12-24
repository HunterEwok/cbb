// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What the pages show and do (model/AppModel.ets) and the processes beside
// it (joining, inviting, a pairing window, the notifications of the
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
const { web, nets, notes, prefs, reset, until } = kits;

const { napi, out } = require('./shim.cjs');
const ets = path.join(out, 'entry/src/main/ets');
const { AppModel, Tile, refusal } = require(path.join(ets, 'model/AppModel.js'));
const { Membership } = require(path.join(ets, 'core/Membership.js'));
const { Leaving } = require(path.join(ets, 'model/Member.js'));
const { cbb } = require(path.join(ets, 'api/cbb.js'));
const { Result } = require(path.join(ets, 'core/Core.js'));
const { Failure } = require(path.join(ets, 'core/Errors.js'));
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
    // Not an admin: an admin's change is refused at once.
    assert.strictEqual(await a.manage('remove', MAC), false);
    assert.match(a.error, /^error_not_admin/);
    a.openWindow();
    assert.strictEqual(a.window.state, 'idle');
    a.startInvite(60);
    assert.strictEqual(a.invite.state, 'idle');
  });

  it('joins by the six digits of a window on the local network', async () => {
    const a = await started('no_group');
    a.joinByWindow('123 456');
    await until(() => a.joiner.state === 'dialing' && a.joiner.process.length > 0);
    await steps(a.member, a.joiner.process);
    await until(() => a.joiner.state === 'done');
    assert.strictEqual(a.joiner.memberName, 'Mac');
    await until(() => a.membership !== undefined && a.member.running);
    assert.strictEqual(a.membership.member.device, ME);
    assert.strictEqual(a.membership.member.group, GROUP);
    assert.strictEqual(a.isRoot(), false);
    // member.json keeps it.
    const kept = Membership.load(a.dirUsed);
    assert.strictEqual(kept.member.device, ME);
    // In a group: a window's code joins nothing more.
    a.joinByWindow('654321');
    assert.strictEqual(a.joiner.state, 'done');
  });

  it('joins by a window\'s QR code, and stops', async () => {
    const a = await started('no_group');
    a.joinByWindow('cbb://pair?fake');
    await until(() => a.joiner.process.length > 0);
    await a.joiner.stop();
    assert.strictEqual(a.joiner.state, 'idle');
    assert.strictEqual(a.joiner.process, '');
  });

  it('joins by an invitation from afar', async () => {
    const a = await started('no_group');
    assert.strictEqual(isInvitation(' cbb://join#phone '), true);
    assert.strictEqual(isInvitation('https://cbb.tools'), false);
    const read = await readInvitation(a.member, ' cbb://join#phone ');
    assert.strictEqual(read.text, 'cbb://join#phone');
    assert.strictEqual(read.error, '');
    // An invitation names no kind of device (D-148): any of them reads.
    const any = await readInvitation(a.member, 'cbb://join#x');
    assert.strictEqual(any.error, '');
    const not = await readInvitation(a.member, 'hello');
    assert.match(not.error, /This is not an invitation of CBB/);
    a.startJoinByInvite('cbb://join#phone');
    await until(() => a.join.process.length > 0);
    assert.strictEqual(a.join.state, 'dialing');
    await steps(a.member, a.join.process);
    await until(() => a.join.state === 'joined');
    assert.strictEqual(a.join.fingerprint, '31415 92653 58979 32384');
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
    assert.strictEqual(await a.manage('freeze', OFFICE), true);
    assert.strictEqual(await a.manage('thaw', OFFICE), true);
    // A command reaches the Mac, which is online.
    for (const action of ['mute', 'unmute', 'sync_off', 'sync_on']) {
      assert.strictEqual(await a.manage(action, MAC, undefined, 5), true, action);
    }
    // The Office PC is offline: the command did not reach it.
    assert.strictEqual(await a.manage('mute', OFFICE), false);
    assert.match(a.error, /^error_device_not_connected/);
    assert.match(a.error, /the device is offline/);
    // The fake takes the hub order; the Mac is a hub already.
    assert.strictEqual(await a.manage('hub', MAC), true);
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

  it('a member becomes the root with the recovery key', async () => {
    const a = await started('member', Membership.of(ME, GROUP, false));
    const preview = await a.changePreview({ text: 'ABCD EFGH' }, []);
    assert.ok(preview !== undefined, a.error);
    assert.deepStrictEqual(preview.rows.map((r) => [r.name, r.outcome]), [['Mate', 'stays'], ['Mac', 'stays'], ['Office PC', 'stays']]);
    assert.strictEqual(preview.waiting, false);
    // Leaving the Office PC out marks it so.
    const again = await a.changePreview({ text: 'ABCD EFGH' }, [OFFICE]);
    assert.strictEqual(again.rows[2].outcome, 'out');
    assert.strictEqual(await a.changeRoot({ text: 'ABCD EFGH' }, [OFFICE], false), true, a.error);
    await until(() => a.isRoot());
    assert.strictEqual(a.member.role, 'root');
    // Already the root: no second change.
    assert.strictEqual(await a.changeRoot({}, [], false), false);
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
    assert.match(a.error, /This device is already the main device/);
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
    assert.strictEqual(a.invite.joiningOs, 'android');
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
    assert.match(a.invite.error, /^error_invite_failed/);
  });

  it('opens a pairing window on the local network', async () => {
    const a = await started('root', Membership.of(ME, GROUP, true));
    a.openWindow();
    await until(() => a.window.state === 'open');
    assert.strictEqual(a.window.qr, 'cbb://pair?fake');
    assert.strictEqual(a.window.digits, '123456');
    await a.member.req({ processNext: { process: a.window.process, version: 1 } }, 'next');
    await until(() => a.window.state === 'joining');
    await a.member.req({ processNext: { process: a.window.process, version: 2 } }, 'next');
    await a.member.answer({ process: a.window.process, confirm: true, version: 3 }, 'confirm');
    await until(() => a.window.state === 'done');
    assert.strictEqual(a.window.joined, 'Pixel');
    assert.strictEqual(a.window.qr, '');
    await a.window.close();
    assert.strictEqual(a.window.state, 'idle');
    // No private address: no window.
    nets.addresses = ['8.8.8.8', '169.254.1.1', 'fd00::1'];
    a.openWindow();
    await until(() => a.window.state === 'failed');
    assert.match(a.window.error, /^error_window_wifi/);
    nets.fails = new Error('no nets');
    a.openWindow();
    await until(() => a.window.state === 'failed');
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
    assert.strictEqual(queueShared(dir, f), undefined);
    assert.strictEqual(queuedShares(dir).length, 2);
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
    const { a } = onScript({ commandSend: () => answer, awayServe: () => answer, engineStatus: () => ({ engineStatus: {} }), devicesList: () => ({ devicesList: { devices: [{ id: Buffer.from(MAC, 'hex'), name: 'Mac' }] } }) });
    await a.member.pollDevices();
    assert.strictEqual(await a.pasteOn(MAC, 'x', 'paste', false, true), false);
    assert.match(a.error, /^refused_paste_off\n\npaste: on 0202.*command\/paste_off: off/);
    answer = refused('command/hub_off', 'the hub is off');
    assert.strictEqual(await a.manage('hub', MAC), false);
    assert.match(a.error, /^refused_hub_off/);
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

  it('requires attestation or not, only on the root (D-151)', async () => {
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

  it('a change of root that fails leaves the group\'s key as it was', async () => {
    const keys = [];
    let confirm = () => refused('change/x');
    const { a } = onScript({
      hostGroupKey: (r) => { keys.push(r.key.length); return done(); },
      processOpen: () => ({ processOpen: { process: 'c1', state: { process: 'c1', needKey: {} } } }),
      processAnswer: (r) => (r.confirm ? confirm() : done()),
      processNext: () => ({ processState: { process: 'c1', preview: { rows: [{ device: { id: Buffer.from(MAC, 'hex') }, outcome: 'frozen' }], waiting: true } } }),
      processClose: () => done(),
    }, Membership.of(ME, GROUP, false));
    a.member.devices = [{ id: MAC, name: 'Mac' }];
    const p = await a.changePreview({ text: 'x' }, []);
    assert.deepStrictEqual(p.rows, [{ device: MAC, name: 'Mac', os: '', outcome: 'frozen', frozen: true }]);
    assert.strictEqual(p.waiting, true);
    assert.strictEqual(await a.changeRoot({ text: 'x' }, [], true), false);
    assert.match(a.error, /^refused change\/x/);
    // A failed state of the process fails it too.
    confirm = () => done();
    a.member.engine.call = ((orig) => async (r, w) => (r.processNext ? Result.of(V1.Response.create({ processState: { failed: { error: { code: 'root/x', message: 'Root failed.' } } } })) : orig(r, w)))(a.member.engine.call);
    a.membership = Membership.of(ME, GROUP, false);
    a.membership.member.admin = true;
    assert.strictEqual(await a.changeRoot({ text: 'x' }, [], false), false);
    assert.match(a.error, /^error_generic\n/);
    assert.match(a.error, /\nRoot failed\.$/);
    assert.deepStrictEqual(keys, []);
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
    const old = new Map([['a', { name: 'B', admin: false, frozen: false, root: false }], ['c', { name: 'A', admin: false, frozen: true, root: false }], ['d', { name: 'D', admin: false, frozen: false, root: false }]]);
    const now = new Map([['a', { name: 'B', admin: false, frozen: true, root: true }], ['c', { name: 'A', admin: true, frozen: false, root: false }], ['e', { name: 'C', admin: false, frozen: false, root: false }]]);
    assert.deepStrictEqual(between(old, now).map((e) => [e.kind, e.text]), [
      ['admins', 'event_admin'], ['frozen', 'event_unfrozen'],
      ['takeover', 'event_takeover'], ['frozen', 'event_frozen'],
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
    const big = path.join(folder(), 'big');
    fs.writeFileSync(big, '');
    fs.truncateSync(big, 50 * 1024 * 1024 + 1);
    const b = new Shared();
    b.files = [big, path.join(dir, 'gone')];
    b.types = ['x', 'y'];
    assert.match(queueShared(dir, b).message, /^error_share_too_large/);
    // A file that cannot be moved: nothing kept.
    const g = new Shared();
    g.files = [path.join(dir, 'gone')];
    g.types = ['x'];
    assert.match(queueShared(dir, g).message, /^share_failed/);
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
