// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The app's smaller pieces under Node with shim.cjs (run.sh): the words for
// a device and for why it does not sync, the tiles' moves, the widget's
// store, the Live Views and what the app shows outside its window, the
// intents, the Share menu and its sheet, the keys' prompt, the scanner,
// the pasteboard's text, the private window, the errors in debug and
// release builds, the core's answers, base64 and this phone's name, with
// stand-ins for their kits. What each test expects comes from the code's
// comments and the docs they name (docs/apps.md, docs/core-api.md).
'use strict';
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { describe, it, afterEach } = require('node:test');

const kits = require('./kits.cjs');
const { board, pasteData, prefs, until } = kits;

// The system log: each line with how it was marked.
const logged = [];
const hilog = { info: (_domain, _tag, format, line) => { logged.push([format, line]); } };
const logs = () => logged.map((l) => l[1]).join('\n');

// Preferences by store name.
const stores = new Map();
const storeOf = (name) => {
  if (!stores.has(name)) stores.set(name, prefs());
  return stores.get(name);
};
const arkData = {
  preferences: {
    getPreferencesSync: (_c, o) => storeOf(o.name),
    removePreferencesFromCacheSync: () => {},
  },
  uniformTypeDescriptor: {
    UniformDataType: { PLAIN_TEXT: 'general.plain-text', TEXT: 'general.text', HYPERLINK: 'general.hyperlink', FILE: 'general.file' },
  },
};

// The widgets: what each update showed, or the failure set for an ID.
const forms = { updates: [], failing: new Set() };
const formKit = {
  formBindingData: { createFormBindingData: (d) => ({ data: d }) },
  formProvider: {
    updateForm: (id, data) => {
      if (forms.failing.has(id)) return Promise.reject(new Error('no such form'));
      forms.updates.push([id, data.data]);
      return Promise.resolve();
    },
  },
};

// Live View: enabled or not, what started, changed and stopped.
const lives = { enabled: true, enabledFails: null, calls: [], startFails: null, stopFails: null };
const liveViewKit = {
  liveViewManager: {
    isLiveViewEnabled: async () => { if (lives.enabledFails) throw lives.enabledFails; return lives.enabled; },
    startLiveView: async (v) => { if (lives.startFails) throw lives.startFails; lives.calls.push(['start', v]); },
    updateLiveView: async (v) => { lives.calls.push(['update', v]); },
    stopLiveView: async (v) => { if (lives.stopFails) throw lives.stopFails; lives.calls.push(['stop', v]); },
  },
};

const abilityKit = {
  wantAgent: {
    getWantAgent: async (info) => ({ agent: info }),
    OperationType: { START_ABILITY: 2 },
    WantAgentFlags: { UPDATE_PRESENT_FLAG: 3 },
  },
  ShareExtensionAbility: class {},
  InsightIntentExecutor: class {},
};

// What the share sheet hands the app.
const shares = { records: [], fails: null };
const shareKit = {
  systemShare: { getSharedData: async () => { if (shares.fails) throw shares.fails; return { getRecords: () => shares.records }; } },
};

// User Authentication: the result the dialog gives, the sensors there.
const auths = { result: 0, token: new Uint8Array([9, 8, 7]), fails: null, asked: [], sensors: {} };
const userAuth = {
  UserAuthType: { PIN: 1, FACE: 2, FINGERPRINT: 4 },
  AuthTrustLevel: { ATL3: 30000 },
  UserAuthResultCode: { SUCCESS: 12500000, FAIL: 12500001, NOT_ENROLLED: 12500010 },
  getUserAuthInstance: (param, widget) => {
    if (auths.fails) throw auths.fails;
    auths.asked.push([param, widget]);
    let callback;
    return {
      on: (_e, c) => { callback = c; },
      start: () => callback.onResult({ result: auths.result, token: auths.result === 12500000 ? auths.token : undefined }),
    };
  },
  getAvailableStatus: (type) => {
    const s = auths.sensors[type];
    if (s !== 'there') throw Object.assign(new Error('no sensor'), { code: s === 'not enrolled' ? 12500010 : 12500002 });
  },
};

const scans = { result: { originalValue: '  cbb:invite  ' }, fails: null };
const scanKit = {
  scanBarcode: { startScanForResult: async () => { if (scans.fails) throw scans.fails; return scans.result; } },
  scanCore: { ScanType: { QR_CODE: 1 } },
};

const windows = { privacy: [], fails: null };
const arkUI = {
  window: {
    getLastWindow: async () => {
      if (windows.fails) throw windows.fails;
      return { setWindowPrivacyMode: async (on) => { windows.privacy.push(on); } };
    },
  },
};

Object.assign(globalThis.cbbKits, {
  '@kit.PerformanceAnalysisKit': { hilog },
  '@kit.ArkData': arkData,
  '@kit.FormKit': formKit,
  '@kit.LiveViewKit': liveViewKit,
  '@kit.AbilityKit': abilityKit,
  '@kit.ShareKit': shareKit,
  '@kit.UserAuthenticationKit': { userAuth },
  '@kit.ScanKit': scanKit,
  '@kit.ArkUI': arkUI,
});

const { out, buildProfile, napi } = require('./shim.cjs');
const ets = path.join(out, 'entry/src/main/ets');
const D = require(path.join(ets, 'common/Devices.js'));
const { whyTitle, whyAction, whyDetail } = require(path.join(ets, 'common/Why.js'));
const { ref, move, tilesOf } = require(path.join(ets, 'common/Arrange.js'));
const W = require(path.join(ets, 'common/Widgets.js'));
const { Live } = require(path.join(ets, 'model/Live.js'));
const { glance } = require(path.join(ets, 'model/Glance.js'));
const SyncIntent = require(path.join(ets, 'insightintents/SyncIntent.js')).default;
const S = require(path.join(ets, 'common/Share.js'));
const ShareExtAbility = require(path.join(ets, 'shareextability/ShareExtAbility.js')).default;
const { sheet } = require(path.join(ets, 'model/Sheet.js'));
const K = require(path.join(ets, 'core/Keys.js'));
const { scanQr } = require(path.join(ets, 'common/Scan.js'));
const { clipboardText } = require(path.join(ets, 'common/Clipboard.js'));
const { keepPrivate } = require(path.join(ets, 'common/Private.js'));
const { Errors, Failure } = require(path.join(ets, 'core/Errors.js'));
const C = require(path.join(ets, 'core/Core.js'));
const B = require(path.join(ets, 'core/Bytes.js'));
const P = require(path.join(ets, 'core/Phone.js'));
const { setResources, t } = require(path.join(ets, 'core/Text.js'));
const { Tile, app } = require(path.join(ets, 'model/AppModel.js'));
const { Membership } = require(path.join(ets, 'core/Membership.js'));
const { Result } = require(path.join(ets, 'core/Core.js'));
const { cbb } = require(path.join(ets, 'api/cbb.js'));

const ME = '01'.repeat(16);
const folder = () => fs.mkdtempSync(path.join(os.tmpdir(), 'cbb-pieces-'));
// Strings that show their name and what filled them, as the resources'
// %s and %d would.
const named = { getStringByNameSync: (name, ...args) => (args.length > 0 ? `${name}|${args.join(',')}` : name) };

afterEach(() => {
  logged.length = 0;
  stores.clear();
  forms.updates = [];
  forms.failing.clear();
  Object.assign(lives, { enabled: true, enabledFails: null, calls: [], startFails: null, stopFails: null });
  Object.assign(shares, { records: [], fails: null });
  Object.assign(auths, { result: 0, fails: null, asked: [], sensors: {} });
  Object.assign(scans, { result: { originalValue: '  cbb:invite  ' }, fails: null });
  Object.assign(windows, { privacy: [], fails: null });
  buildProfile.DEBUG = true;
  Errors.prefs = undefined;
  setResources(undefined);
  kits.reset();
});

describe('the words for a device', () => {
  const dev = (o) => ({ id: 'ab'.repeat(16), name: 'Mac', role: 'member', ...o });

  it('names its system as its maker does', () => {
    const names = {
      linux: 'Linux', windows: 'Windows', macos: 'macOS', ios: 'iOS', android: 'Android', aurora: 'Aurora OS',
      sailfish: 'Sailfish OS', harmonyos: 'HarmonyOS', watchos: 'watchOS', wearos: 'Wear OS', '': '',
    };
    for (const [os_, name] of Object.entries(names)) assert.strictEqual(D.system(dev({ os: os_ })), name, os_);
    assert.strictEqual(D.system(dev({})), '');
    assert.strictEqual(D.system(dev({ os: 'plan9' })), 'device_system_other');
  });

  it('its kind, form, glyph, capabilities and keys', () => {
    assert.deepStrictEqual(
      [dev({ role: 'phone' }), dev({ role: 'watch' }), dev({ os: 'none' }), dev({ os: 'linux' })].map((d) => [D.kind(d), D.form(d), D.glyph(d)]),
      [['device_kind_phone', 'phone', '\u{1F4F1}'], ['device_kind_watch', 'watch', '⌚'],
        ['device_kind_board', 'board', '\u{1F50C}'], ['device_kind_computer', 'computer', '\u{1F4BB}']]);
    assert.strictEqual(D.can(dev({ caps: ['hub', 'dials'] }), 'hub'), true);
    assert.strictEqual(D.can(dev({ caps: ['hub'] }), 'admin'), false);
    assert.strictEqual(D.can(dev({}), 'hub'), false);
    assert.strictEqual(D.can(dev({ role: 'phone', caps: ['hub'] }), 'hub'), false, 'only a member');
    assert.deepStrictEqual(['file', 'hardware', 'proven', undefined].map((k) => D.keys(dev({ keys: k }))),
      ['device_keys_file', 'device_keys_hardware', 'device_keys_proven', 'device_keys_unknown']);
  });

  it('its mark, role and status, the first that holds', () => {
    assert.strictEqual(D.mark(dev({ self: true, root: true })), 'device_mark_self');
    assert.strictEqual(D.mark(dev({ root: true, admin: true })), 'device_mark_root');
    assert.strictEqual(D.mark(dev({ admin: true })), 'device_mark_admin');
    assert.strictEqual(D.mark(dev({})), '');
    assert.strictEqual(D.role(dev({ root: true, admin: true })), 'device_role_root_admin');
    assert.strictEqual(D.role(dev({ root: true })), 'device_role_root');
    assert.strictEqual(D.role(dev({ admin: true })), 'device_role_admin');
    assert.strictEqual(D.role(dev({})), 'device_role_unlisted');
    assert.strictEqual(D.role(dev({ listed: true })), 'device_role_member');
    assert.strictEqual(D.status(dev({ self: true, online: false })), 'device_status_self');
    assert.strictEqual(D.status(dev({ online: true })), 'device_status_online');
    assert.strictEqual(D.status(dev({})), 'device_status_offline');
  });

  it('its line and its name', () => {
    assert.strictEqual(D.line(dev({ os: 'macos', version: '0.6.3' })), 'macOS · CBB 0.6.3');
    assert.strictEqual(D.line(dev({ os: 'macos', version: '' })), 'macOS');
    assert.strictEqual(D.line(dev({ version: '0.6.3' })), 'CBB 0.6.3');
    assert.strictEqual(D.nameOf(dev({})), 'Mac');
    assert.strictEqual(D.nameOf(dev({ name: '' })), 'abababab', 'the start of its ID');
  });

  it('claims no more about a device than it said', () => {
    const K = cbb.api.v1.DeviceKind;
    assert.deepStrictEqual([K.COMPUTER, K.PHONE, K.WATCH, K.SMALL, K.DEVICE_KIND_UNSPECIFIED, 99].map((k) => D.saidKind(k)),
      ['device_kind_computer', 'device_kind_phone', 'device_kind_watch', 'device_kind_board', 'kind_unknown', 'kind_unknown']);
    assert.deepStrictEqual(['file', 'hardware', 'proven', '', undefined].map((k) => D.keyPlace(k)),
      ['device_keys_file', 'device_keys_hardware', 'device_keys_proven', 'device_keys_unknown', 'device_keys_unknown']);
    assert.strictEqual(D.adminAsk(dev({ role: 'phone', keys: 'file' })), 'device_make_admin_phone_confirm device_make_admin_file_confirm');
    assert.strictEqual(D.adminAsk(dev({ role: 'phone', keys: 'hardware' })), 'device_make_admin_phone_confirm');
    assert.strictEqual(D.adminAsk(dev({ role: 'member', keys: '' })), 'device_make_admin_confirm');
  });
});

describe('why it does not sync', () => {
  it('says each code in the app\'s words, with what fills them', () => {
    setResources(named);
    assert.strictEqual(whyTitle({ code: 'later_code' }), 'later_code', 'a code the app does not know shows as it is');
    assert.strictEqual(whyAction({ code: 'later_code' }), '');
    assert.strictEqual(whyTitle({ code: 'host_silent', device: 'Mac' }), 'why_host_silent_t|Mac');
    assert.strictEqual(whyTitle({ code: 'host_silent' }), 'why_host_silent_unknown_t');
    assert.strictEqual(whyTitle({ code: 'behind' }), 'why_behind_t');
    assert.strictEqual(whyAction({ code: 'behind' }), 'why_behind_d');
    assert.strictEqual(whyTitle({ code: 'group_older' }), 'why_group_older_t');
    assert.strictEqual(whyAction({ code: 'group_older' }), 'why_group_older_d');
    assert.strictEqual(whyTitle({ code: 'damaged' }), 'why_damaged_t');
    assert.strictEqual(whyAction({ code: 'damaged' }), 'why_key_lost_d');
    assert.strictEqual(whyTitle({ code: 'disk_full' }), 'why_disk_full_t');
    assert.strictEqual(whyAction({ code: 'disk_full' }), 'why_disk_full_d');
    assert.strictEqual(whyTitle({ code: 'sync_off' }), 'why_sync_off_t');
    const until = 1800000000000;
    assert.strictEqual(whyTitle({ code: 'muted', until_ms: until }), `why_muted_until_t|${new Date(until).toLocaleString()}`);
    assert.strictEqual(whyTitle({ code: 'devices_offline', devices: ['Mac', 'PC'] }), 'why_devices_offline_t|Mac, PC');
    assert.strictEqual(whyTitle({ code: 'devices_offline' }), 'why_devices_offline_t|');
    assert.strictEqual(whyTitle({ code: 'update', value: '0.7.0' }), 'why_update_t|0.7.0');
    assert.strictEqual(whyTitle({ code: 'update' }), 'why_update_t|');
    assert.strictEqual(whyTitle({ code: 'removed' }), 'why_removed_t');
    assert.strictEqual(whyAction({ code: 'removed' }), 'why_not_in_group_d');
    assert.strictEqual(whyTitle({ code: 'group_closed' }), 'why_group_closed_t');
    assert.strictEqual(whyAction({ code: 'group_closed' }), 'why_group_closed_d');
    for (const code of ['devices_offline', 'devices_sync_off', 'devices_muted', 'update']) {
      assert.strictEqual(whyAction({ code }), '', `${code} has nothing to do`);
    }
    assert.strictEqual(whyDetail({ code: 'no_hub', detail: 'no hub record' }), 'no_hub: no hub record');
    assert.strictEqual(whyDetail({ code: 'no_hub' }), 'no_hub');
  });
});

describe('the tiles\' moves', () => {
  const tile = (id, kind = 'device') => {
    const x = new Tile();
    x.kind = kind;
    x.id = id;
    if (kind === 'device') x.device = { id: `dev-${id}`, name: id };
    return x;
  };
  const level = [tile('a'), tile('b', 'collection'), tile('c'), tile('d')];
  const r = (x) => ref(x);

  it('names a device by its ID and a collection by its own', () => {
    assert.deepStrictEqual(r(level[0]), { device: 'dev-a' });
    assert.deepStrictEqual(r(level[1]), { collection: 'b' });
  });

  it('moves a tile before the one it goes in front of, or to the end without one', () => {
    assert.strictEqual(move(level, 0, 'start'), undefined, 'at the start already');
    assert.deepStrictEqual(move(level, 2, 'start'), { op: 'move', item: { device: 'dev-c' }, before: { device: 'dev-a' } });
    assert.strictEqual(move(level, 0, 'earlier'), undefined);
    assert.deepStrictEqual(move(level, 2, 'earlier'), { op: 'move', item: { device: 'dev-c' }, before: { collection: 'b' } });
    assert.deepStrictEqual(move(level, 0, 'later'), { op: 'move', item: { device: 'dev-a' }, before: { device: 'dev-c' } });
    assert.deepStrictEqual(move(level, 2, 'later'), { op: 'move', item: { device: 'dev-c' } }, 'to the end');
    assert.strictEqual(move(level, 3, 'later'), undefined, 'at the end already');
    assert.deepStrictEqual(move(level, 1, 'end'), { op: 'move', item: { collection: 'b' } });
    assert.strictEqual(move(level, 3, 'end'), undefined);
  });

  it('a collection\'s devices as its tiles', () => {
    const c = tile('home', 'collection');
    c.devices = [{ id: 'x', name: 'X' }, { id: 'y', name: 'Y' }];
    assert.deepStrictEqual(tilesOf(c).map((x) => [x.kind, x.device.id]), [['device', 'x'], ['device', 'y']]);
  });
});

describe('the home-screen widget', () => {
  const ctx = {};

  it('keeps the widgets\' IDs once each', () => {
    assert.deepStrictEqual(W.widgetIds(ctx), []);
    W.addWidget(ctx, '7');
    W.addWidget(ctx, '7');
    W.addWidget(ctx, '8');
    assert.deepStrictEqual(W.widgetIds(ctx), ['7', '8']);
    W.removeWidget(ctx, '7');
    assert.deepStrictEqual(W.widgetIds(ctx), ['8']);
  });

  it('takes a tap only with the token its own widgets carry', () => {
    assert.strictEqual(W.fromWidget(ctx, ''), false, 'none kept, none matches');
    assert.strictEqual(W.sameToken('', ''), false);
    const data = W.widgetData(ctx).data;
    assert.match(data.token, /^[0-9a-f]{32}$/, '16 random bytes in hex');
    assert.deepStrictEqual([data.group, data.syncOn, data.online], [false, true, 0], 'before any state: sync on');
    assert.strictEqual(W.widgetData(ctx).data.token, data.token, 'made once');
    assert.strictEqual(W.fromWidget(ctx, data.token), true);
    assert.strictEqual(W.fromWidget(ctx, 'f'.repeat(32)), false);
  });

  it('shows the state on every widget, and logs one that did not take it', async () => {
    W.addWidget(ctx, '1');
    W.addWidget(ctx, '2');
    forms.failing.add('2');
    W.showOnWidgets(ctx, { group: true, syncOn: false, online: 3 });
    await until(() => logs().includes('widget: 2 not updated: no such form'));
    assert.strictEqual(forms.updates.length, 1);
    const [id, d] = forms.updates[0];
    assert.strictEqual(id, '1');
    assert.deepStrictEqual([d.group, d.syncOn, d.online], [true, false, 3]);
    assert.strictEqual(W.fromWidget(ctx, d.token), true);
  });
});

describe('the Live Views', () => {
  const context = { abilityInfo: { bundleName: 'tools.cbb', name: 'EntryAbility' } };
  const views = (kind) => lives.calls.filter((c) => c[0] === kind).map((c) => c[1]);

  it('show what runs, with its timer, and its result for a moment', async () => {
    const live = new Live();
    await live.init(context);
    assert.match(logs(), /live: Live View on/);
    const since = Date.now() - 3000;
    live.adding(since);
    await until(() => views('start').length === 1);
    const v = views('start')[0];
    assert.strictEqual(v.id, 1);
    assert.strictEqual(v.event, 'SCHEDULE');
    assert.strictEqual(v.isMute, true);
    assert.strictEqual(v.liveViewData.primary.title, 'admit_title');
    assert.deepStrictEqual(v.liveViewData.primary.content, [{ text: 'live_adding · ${placeholder.timer}' }]);
    assert.strictEqual(v.timer.isCountdown, false);
    assert.ok(v.timer.time >= 3000, 'the time since it started');
    assert.deepStrictEqual(v.liveViewData.primary.clickAction.agent.wants, [{ bundleName: 'tools.cbb', abilityName: 'EntryAbility' }]);
    // Again: the running one changes.
    live.adding(since);
    await until(() => views('update').length === 1);
    live.added(true, '');
    await until(() => views('stop').length === 1);
    const end = views('stop')[0];
    assert.deepStrictEqual([end.id, end.liveViewData.primary.content[0].text, end.liveViewData.primary.keepTime], [1, 'live_added', 5]);
    assert.ok(end.sequence > v.sequence, 'each change comes after the one before');
    // Ended already: nothing more.
    live.added(false, 'why');
    // Away through the hub, with the hub's name and its timer alone.
    live.away(true, '', since);
    await until(() => views('start').length === 2);
    assert.deepStrictEqual(views('start')[1].liveViewData.primary.content, [{ text: '${placeholder.timer}' }]);
    live.away(false, '', 0);
    await until(() => views('stop').length === 2);
    assert.strictEqual(views('stop')[1].id, 2);
    // A quick sync's result: shown and ended, staying 5 seconds.
    await live.synced('live_sent');
    assert.deepStrictEqual(views('start')[2].liveViewData.primary, { title: 'widget_name', content: [{ text: 'live_sent' }], keepTime: 5, clickAction: views('start')[2].liveViewData.primary.clickAction });
    assert.strictEqual(views('stop')[2].id, 3);
    assert.strictEqual(views('start')[2].timer, undefined, 'no timer');
  });

  it('log what the system refused, and show nothing until Live View is granted', async () => {
    const live = new Live();
    await live.init(context);
    lives.startFails = new Error('no permission');
    await live.synced('x');
    assert.match(logs(), /live: 3 not shown: Error: no permission/);
    lives.startFails = null;
    live.adding(1);
    await until(() => views('start').length === 1);
    lives.stopFails = new Error('gone');
    live.added(false, 'why');
    await until(() => logs().includes('live: 1 not ended: Error: gone'));

    lives.enabledFails = new Error('no kit');
    const off = new Live();
    await off.init(context);
    assert.match(logs(), /live: no Live View: Error: no kit/);
    assert.match(logs(), /live: Live View off/);
    lives.calls = [];
    await off.synced('x');
    off.away(true, 'Mac', 1);
    off.away(false, '', 0);
    assert.deepStrictEqual(lives.calls, []);
  });
});

describe('what the app shows outside its window', () => {
  function scripted(answers) {
    const calls = [];
    app.member.engine = {
      call: async (request, what) => {
        const op = Object.keys(request).find((k) => request[k] !== undefined && k !== 'api' && k !== 'id');
        calls.push([op, request[op]]);
        const f = answers[op];
        if (f === undefined) return Result.failed(new Failure('unavailable', `${what}: engine/unavailable`, 'engine/unavailable'));
        return Result.of(cbb.api.v1.Response.create(await f(request[op])));
      },
      keys: () => {},
      close: async () => {},
    };
    app.member.running = true;
    return calls;
  }
  const context = { abilityInfo: { bundleName: 'tools.cbb', name: 'EntryAbility' } };

  afterEach(() => {
    glance.stop();
    app.membership = undefined;
    app.member.engine = null;
    app.member.running = false;
    app.member.paused = false;
    app.member.devices = [];
    app.member.awayOn = false;
    app.joining.step = 'idle';
    app.joining.error = '';
  });

  it('the widget\'s state, a device being added and sync over the internet', async () => {
    W.addWidget({}, '5');
    app.membership = Membership.of(ME, 'g', true);
    app.member.devices = [{ id: ME, name: 'Phone', self: true }, { id: 'b', name: 'Mac', online: true }, { id: 'c', name: 'PC' }];
    glance.start(context);
    await until(() => forms.updates.length === 1);
    assert.deepStrictEqual([forms.updates[0][1].group, forms.updates[0][1].syncOn, forms.updates[0][1].online], [true, true, 2],
      'this phone and the Mac online');
    await until(() => logs().includes('live: Live View on'));
    // The same state again: no update.
    glance.look();
    assert.strictEqual(forms.updates.length, 1);
    // A device being added, then added.
    app.joining.adds = true;
    app.joining.step = 'shows';
    glance.look();
    await until(() => lives.calls.some((c) => c[0] === 'start' && c[1].id === 1));
    app.joining.step = 'over';
    app.joining.error = 'The code did not match.\n\ndetails';
    glance.look();
    await until(() => lives.calls.some((c) => c[0] === 'stop' && c[1].id === 1));
    assert.strictEqual(lives.calls.find((c) => c[0] === 'stop')[1].liveViewData.primary.content[0].text, 'The code did not match.',
      'the error\'s first line');
    // Over the internet through the hub, then not.
    app.member.awayOn = true;
    app.member.awayStatus = 'connected';
    app.member.awayHub = 'Mac';
    glance.look();
    await until(() => lives.calls.some((c) => c[0] === 'start' && c[1].id === 2));
    app.member.awayStatus = 'home';
    glance.look();
    await until(() => lives.calls.some((c) => c[0] === 'stop' && c[1].id === 2));
  });

  it('the quick actions: sync, as a secret, and sync on or off', async () => {
    // No group: nothing.
    await glance.quick('sync');
    const calls = scripted({
      clipSync: (r) => ({ standing: { syncOff: !r.on } }),
      clipButton: () => ({ clipButton: { sends: true } }),
      clipSend: () => ({}),
    });
    app.membership = Membership.of(ME, 'g', false);
    app.dir = folder();
    glance.start(context);
    await until(() => logs().includes('live: Live View on'));
    await glance.quick('sync_toggle');
    assert.deepStrictEqual(calls.find((c) => c[0] === 'clipSync')[1].on, false, 'turned off');
    app.member.paused = true;
    await glance.quick('sync_toggle');
    assert.deepStrictEqual(calls.filter((c) => c[0] === 'clipSync')[1][1].on, true, 'and on again');
    board.data = pasteData('text/plain', 'a password');
    await glance.quick('secret');
    assert.deepStrictEqual(calls.find((c) => c[0] === 'clipSend')[1], { text: 'a password', secret: true });
    await until(() => lives.calls.some((c) => c[0] === 'stop' && c[1].id === 3));
    assert.strictEqual(lives.calls.find((c) => c[0] === 'start' && c[1].id === 3)[1].liveViewData.primary.content[0].text, 'live_sent');
    // Not running: nothing.
    app.member.running = false;
    app.member.engine = { call: async () => Result.failed(new Failure('x', 'x')), keys: () => {}, close: async () => {} };
    const before = calls.length;
    await glance.quick('sync');
    assert.strictEqual(calls.length, before);
  });

  it('the intents open the app and sync, or turn sync on or off', () => {
    const loaded = [];
    const stage = { loadContent: (page, done) => { loaded.push(page); done({ code: 9, message: 'no page' }); } };
    const r = new SyncIntent().onExecuteInUIAbilityForegroundMode('ToggleSync', {}, stage);
    assert.deepStrictEqual(r, { code: 0, result: {} });
    assert.deepStrictEqual(loaded, ['pages/Start'], 'no group: the start page');
    assert.match(logs(), /intent: pages\/Start did not load: 9 no page/);
    assert.match(logs(), /intent: ToggleSync/);
    app.membership = Membership.of(ME, 'g', false);
    // An engine open already, which runs no group: the sync does nothing.
    app.member.engine = { call: async () => Result.failed(new Failure('x', 'x')), keys: () => {}, close: async () => {} };
    new SyncIntent().onExecuteInUIAbilityForegroundMode('SyncClipboard', {}, { loadContent: (page, done) => { loaded.push(page); done({ code: 0 }); } });
    assert.deepStrictEqual(loaded, ['pages/Start', 'pages/Main']);
  });
});

describe('the Share menu', () => {
  it('names a shared file by its last part, never as a path', () => {
    assert.strictEqual(S.nameOf('file://media/Photo/12/IMG%201.jpg', []), 'IMG 1.jpg');
    assert.strictEqual(S.nameOf('file://docs/a%5C..%5Cb.txt', []), 'b.txt', 'a backslash inside the name');
    assert.strictEqual(S.nameOf('file://docs/%2E%2E', []), 'file-1');
    assert.strictEqual(S.nameOf('file://docs/.', ['x']), 'file-2');
    assert.strictEqual(S.nameOf('file://docs/', []), 'file-1');
    assert.strictEqual(S.nameOf('file://docs/bad%0Aname', []), 'file-1', 'a control character');
    assert.strictEqual(S.nameOf('file://docs/%E0%A4%A', []), 'file-1', 'what does not decode');
    assert.strictEqual(S.nameOf('file://docs/a.txt', ['a.txt', 'file-2']), 'file-3', 'taken, and file-2 too');
  });

  it('copies the files in, and logs one it cannot read', () => {
    const src = folder();
    fs.writeFileSync(path.join(src, 'a.png'), 'png');
    fs.writeFileSync(path.join(src, 'b.JPG'), 'jpg');
    fs.writeFileSync(path.join(src, 'c.gif'), 'gif');
    fs.writeFileSync(path.join(src, 'd.pdf'), 'pdf');
    const dir = path.join(folder(), 'in');
    const got = new S.Shared();
    S.copyIn(['a.png', 'b.JPG', 'c.gif', 'd.pdf', 'gone.txt'].map((n) => path.join(src, n)), dir, got);
    assert.deepStrictEqual(got.files.map((f) => path.basename(f)), ['a.png', 'b.JPG', 'c.gif', 'd.pdf']);
    assert.deepStrictEqual(got.types, ['image/png', 'image/jpeg', 'image/gif', 'application/octet-stream']);
    assert.strictEqual(fs.readFileSync(path.join(dir, 'b.JPG'), 'utf8'), 'jpg');
    assert.match(logs(), /share: could not read gone\.txt/);
    // Nothing to copy: no folder.
    const none = path.join(folder(), 'none');
    S.copyIn([], none, new S.Shared());
    assert.strictEqual(fs.existsSync(none), false);
  });

  it('reads the texts, links and files shared, and nothing from another action', async () => {
    assert.strictEqual(await S.sharedOf({ action: 'ohos.want.action.viewData' }, folder()), undefined);
    const src = folder();
    fs.writeFileSync(path.join(src, 'f.txt'), 'file');
    shares.records = [
      { utd: 'general.plain-text', content: 'one' },
      { utd: 'general.hyperlink', content: 'https://cbb.tools' },
      { utd: 'general.text', content: '' },
      { utd: 'general.file', uri: path.join(src, 'f.txt') },
      { utd: 'general.file', uri: '' },
    ];
    const got = await S.sharedOf({ action: 'ohos.want.action.sendData' }, folder());
    assert.strictEqual(got.text, 'one\nhttps://cbb.tools');
    assert.deepStrictEqual(got.files.map((f) => path.basename(f)), ['f.txt']);
  });

  describe('its sheet', () => {
    // The ability as the system makes it, with its folders.
    function ability() {
      const a = new ShareExtAbility();
      a.context = { cacheDir: folder(), filesDir: folder(), resourceManager: undefined };
      const session = { loaded: [], closed: 0, closeFails: null };
      session.loadContent = (p) => session.loaded.push(p);
      session.terminateSelf = async () => { session.closed++; if (session.closeFails) throw session.closeFails; };
      return { a, session };
    }
    const send = { action: 'ohos.want.action.sendData' };

    it('asks how a text goes, keeps it for the app and closes', async () => {
      const { a, session } = ability();
      assert.strictEqual(Membership.of(ME, 'g', false).save(a.context.filesDir), undefined);
      shares.records = [{ utd: 'general.plain-text', content: 'hello' }];
      a.onSessionCreate(send, session);
      assert.deepStrictEqual(session.loaded, ['pages/ShareSheet']);
      await until(() => sheet.phase === 'choosing');
      assert.strictEqual(sheet.message, 'share_secret_note');
      sheet.choose(true);
      assert.strictEqual(sheet.phase, 'sent');
      assert.strictEqual(sheet.message, 'share_queued');
      await until(() => session.closed === 1);
      const kept = fs.readdirSync(path.join(a.context.filesDir, fs.readdirSync(a.context.filesDir).find((d) => d !== 'member.json')));
      assert.strictEqual(kept.length, 1, 'one share kept');
      // A close that fails goes to the log.
      session.closeFails = new Error('already closed');
      sheet.close();
      await until(() => logs().includes('share: closing: already closed'));
    });

    it('keeps files at once, and says why it kept nothing', async () => {
      const { a, session } = ability();
      const src = folder();
      fs.writeFileSync(path.join(src, 'p.png'), 'png');
      shares.records = [{ utd: 'general.file', uri: path.join(src, 'p.png') }];
      a.onSessionCreate(send, session);
      await until(() => sheet.phase === 'failed');
      assert.strictEqual(sheet.message, 'share_no_group\n\nshare: no member.json', 'no group: nothing kept, with the details in debug');
      // Nothing shared by another action.
      const other = ability();
      other.a.onSessionCreate({ action: 'ohos.want.action.viewData' }, other.session);
      await until(() => sheet.message === 'error_share_nothing');
      assert.strictEqual(sheet.phase, 'failed');
      // The share sheet's data does not read.
      const broken = ability();
      shares.fails = Object.assign(new Error('denied'), { name: 'BusinessError', code: 201 });
      broken.a.onSessionCreate(send, broken.session);
      await until(() => sheet.message.startsWith('share_failed'));
      assert.strictEqual(sheet.message, 'share_failed\n\nBusinessError 201: denied');
    });
  });
});

describe('the keys', () => {
  it('asks the user before the admin key signs, and says what they chose', async () => {
    let auth;
    const kept = napi.setAuth;
    napi.setAuth = (f) => { auth = f; };
    try {
      K.setPrompt('Confirm it is you');
      auths.result = userAuth.UserAuthResultCode.SUCCESS;
      const token = await auth(new Uint8Array([1, 2, 3]).buffer);
      assert.deepStrictEqual([...new Uint8Array(token)], [9, 8, 7]);
      const [param, widget] = auths.asked[0];
      assert.deepStrictEqual([...param.challenge], [1, 2, 3]);
      assert.deepStrictEqual(param.authType, [2, 4, 1], 'face, fingerprint or PIN');
      assert.strictEqual(param.authTrustLevel, 30000);
      assert.deepStrictEqual(widget, { title: 'Confirm it is you' });
      auths.result = userAuth.UserAuthResultCode.FAIL;
      await assert.rejects(auth(new ArrayBuffer(1)), (e) => e === 'auth: the user did not confirm (12500001)');
      auths.fails = new Error('busy');
      await assert.rejects(auth(new ArrayBuffer(1)), (e) => e === 'auth: Error: busy');
      assert.match(logs(), /auth: could not ask the user: Error: busy/);
    } finally {
      napi.setAuth = kept;
    }
  });

  it('guards like a phone with a strong fingerprint or face sensor, enrolled or not', () => {
    assert.strictEqual(K.guardsLikeAPhone(), false, 'neither');
    auths.sensors[userAuth.UserAuthType.FACE] = 'there';
    assert.strictEqual(K.guardsLikeAPhone(), true);
    auths.sensors = { [userAuth.UserAuthType.FINGERPRINT]: 'not enrolled' };
    assert.strictEqual(K.guardsLikeAPhone(), true);
  });

  it('makes, drops and forgets the keys in the phone', async () => {
    const m = await K.ensure();
    assert.strictEqual(Buffer.from(m.ok.public, 'base64').length, 65);
    assert.ok((await K.dropAdmin()).ok !== undefined);
    assert.ok((await K.forget()).ok !== undefined);
    assert.strictEqual(Buffer.from((await K.folderKey('/x')).ok.key, 'base64').length, 32);
  });
});

describe('the scanner, the pasteboard and the private window', () => {
  it('reads a QR code, and says why it read none in debug mode only', async () => {
    assert.deepStrictEqual(await scanQr({}), Object.assign(new (require(path.join(ets, 'common/Scan.js')).Scanned)(), { text: 'cbb:invite' }));
    scans.fails = Object.assign(new Error('closed'), { code: 1000500001 });
    const f = await scanQr({});
    assert.strictEqual(f.text, undefined);
    assert.deepStrictEqual([f.failure.message, f.failure.details], ['error_scan', 'Error 1000500001: closed']);
    buildProfile.DEBUG = false;
    const r = await scanQr({});
    assert.strictEqual(r.failure, undefined, 'a release build keeps it in the log');
    assert.match(logs(), /scan: Error 1000500001: closed/);
  });

  it('the text the user copied, or none', async () => {
    board.data = pasteData('text/plain', 'copied');
    assert.strictEqual(await clipboardText(), 'copied');
    board.data = pasteData();
    assert.strictEqual(await clipboardText(), '');
    board.readFails = new Error('denied');
    assert.strictEqual(await clipboardText(), '');
    assert.match(logs(), /clipboard: Error: denied/);
  });

  it('keeps the window out of screenshots, and logs when it cannot', async () => {
    await keepPrivate({}, true);
    await keepPrivate({}, false);
    assert.deepStrictEqual(windows.privacy, [true, false]);
    windows.fails = Object.assign(new Error('no window'), { code: 1300002 });
    await keepPrivate({}, true);
    assert.match(logs(), /private window true: Error 1300002: no window/);
  });
});

describe('the errors in debug and release builds', () => {
  it('shows the details under the message in a debug build, and logs them in public', () => {
    const f = new Failure('Could not send.', 'clip: send: refused');
    assert.strictEqual(Errors.shown(f), 'Could not send.\n\nclip: send: refused');
    assert.strictEqual(Errors.shown(new Failure('Only words.', '')), 'Only words.');
    assert.deepStrictEqual(logged[0], ['%{public}s', 'shown: Could not send. | clip: send: refused']);
  });

  it('keeps them in the log, private there, in a release build, unless the user turned them on', async () => {
    buildProfile.DEBUG = false;
    const f = new Failure('Could not send.', 'clip: send: refused');
    assert.strictEqual(Errors.showDetails(), false, 'no setting read yet');
    await Errors.setShowDetails(true);
    assert.strictEqual(Errors.showDetails(), false, 'nowhere to keep it');
    const p = prefs();
    Errors.init(p);
    assert.strictEqual(Errors.shown(f), 'Could not send.');
    assert.deepStrictEqual(logged[0], ['%{private}s', 'shown: Could not send. | clip: send: refused']);
    await Errors.setShowDetails(true);
    assert.strictEqual(p.values.get('show_details'), true);
    assert.strictEqual(p.flushes, 1);
    assert.strictEqual(Errors.shown(f), 'Could not send.\n\nclip: send: refused');
    assert.strictEqual(logged[1][0], '%{public}s');
  });

  it('names an unexpected error by its type, its code and its words', () => {
    const e = Object.assign(new Error('bad'), { name: 'BusinessError', code: 401 });
    assert.strictEqual(Errors.unexpected('Failed.', e).details, 'BusinessError 401: bad');
    assert.strictEqual(Errors.unexpected('Failed.', new TypeError('x')).details, 'TypeError: x');
    assert.strictEqual(Errors.unexpected('Failed.', 'just words').details, 'Error: just words');
  });
});

describe('the core\'s answers', () => {
  const BROKEN = 'This build of CBB is broken.';

  it('reads ok, the core\'s error and what is broken', () => {
    assert.deepStrictEqual(C.read('{"abi":1,"ok":{"a":1}}', 'x').ok, { a: 1 });
    const no = C.read('', 'x').failure;
    assert.deepStrictEqual([no.message, no.details], [BROKEN, 'x: no answer']);
    assert.match(C.read('{', 'x').failure.details, /^x: the answer does not read: SyntaxError/);
    const err = C.read('{"abi":1,"error":{"code":3,"name":"bad_args","message":"Not now.","details":"why"}}', 'core: op').failure;
    assert.deepStrictEqual([err.message, err.details], ['Not now.', 'core: op: bad_args (code 3)\nwhy']);
    const bare = C.read('{"abi":1,"error":{"code":3,"name":"bad_args","message":""}}', 'x').failure;
    assert.deepStrictEqual([bare.message, bare.details], [BROKEN, 'x: bad_args (code 3)']);
    assert.strictEqual(C.read('{"abi":1}', 'x').failure.details, 'x: the answer has neither ok nor error');
  });

  it('asks the core, after checking that it speaks this ABI', () => {
    assert.match(C.versionLine(), /^core \d+\.\d+\.\d+.*, abi 1, source \S+$/);
    const abi = napi.abi;
    napi.abi = () => 2;
    try {
      const f = C.call('version').failure;
      assert.deepStrictEqual([f.message, f.details], [BROKEN, 'core: the linked core speaks ABI 2, not 1']);
      assert.strictEqual(C.versionLine(), `${BROKEN}\n\ncore: the linked core speaks ABI 2, not 1`);
    } finally {
      napi.abi = abi;
    }
    const call = napi.call;
    napi.call = () => JSON.stringify({ abi: 1, ok: { core: '0.6.4', abi: 1, source: '' } });
    try {
      assert.strictEqual(C.versionLine(), 'core 0.6.4, abi 1, source unknown');
    } finally {
      napi.call = call;
    }
  });
});

describe('base64, a short line, this phone and the words', () => {
  it('base64 to bytes and back', () => {
    assert.strictEqual(B.fromBase64(undefined).byteLength, 0);
    assert.strictEqual(B.fromBase64('').byteLength, 0);
    assert.deepStrictEqual([...new Uint8Array(B.fromBase64('AQID'))], [1, 2, 3]);
  });

  it('a line for the main page', () => {
    assert.strictEqual(B.shortLine('  a\n\tb  c ', 10), 'a b c');
    assert.strictEqual(B.shortLine('abcdefghij', 5), 'abcd…');
  });

  it('this phone\'s name and system, as the user and the system name them', () => {
    const info = globalThis.cbbKits['@kit.BasicServicesKit'].deviceInfo;
    const kept = { ...info };
    try {
      assert.strictEqual(P.phoneName(), 'Mate');
      info.marketName = '';
      assert.strictEqual(P.phoneName(), 'ALN-AL00', 'the model when the user named none');
      info.marketName = 'M'.repeat(70);
      assert.strictEqual(P.phoneName(), 'M'.repeat(64), 'at most 64 characters');
      assert.strictEqual(P.osVersion(), 'HarmonyOS 6.0');
      info.osFullName = '';
      assert.strictEqual(P.osVersion(), 'HarmonyOS 20');
      assert.deepStrictEqual([P.OS, P.STORE], ['harmonyos', 'hardware']);
    } finally {
      Object.assign(info, kept);
    }
  });

  it('the app\'s words: its strings, or the name when there are none', () => {
    assert.strictEqual(t('admit_title'), 'admit_title');
    setResources(named);
    assert.strictEqual(t('why_update_t', '0.7'), 'why_update_t|0.7');
    setResources({ getStringByNameSync: () => { throw new Error('no such string'); } });
    assert.strictEqual(t('missing'), 'missing');
  });
});
