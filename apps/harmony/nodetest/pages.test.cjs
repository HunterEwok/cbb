// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Walks the pages around the shared screens (whole.cjs): the order of the
// devices and their collections, the orbits of a big screen, the keyboard, the
// bug report, the sheet of a recovery key, an invitation as a file, the page
// of Share, the questions of the notices, and the page of the watch.
'use strict';
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const { afterEach, describe, it } = require('node:test');

const kits = require('./kits.cjs');

// What the app gives to the system: the files it prints and shares.
const gives = { printed: [], printFails: null, shared: [] };
const shareKit = {
  systemShare: {
    SharedData: class { constructor(r) { this.records = [r]; } addRecord(r) { this.records.push(r); } },
    ShareController: class { constructor(d) { this.data = d; } async show() { gives.shared.push(...this.data.records); } },
    SharePreviewMode: {}, SelectionMode: {},
  },
};
const types = { PLAIN_TEXT: 't', IMAGE: 'i', VIDEO: 'v', FILE: 'f' };
Object.assign(globalThis.cbbKits, {
  '@kit.LocalizationKit': { i18n: { System: { getAppPreferredLanguage: () => 'en', getSystemLanguage: () => 'en', getDisplayLanguage: (l) => l }, isRTL: () => false } },
  '@kit.ArkData': { unifiedDataChannel: {}, uniformTypeDescriptor: { UniformDataType: types } },
  '@kit.ShareKit': shareKit,
});
Object.assign(globalThis.cbbKits['@kit.BasicServicesKit'], {
  print: { print: async (files) => { if (gives.printFails) throw gives.printFails; gives.printed.push(...files); } },
});

const arkui = require('./arkui.cjs');
const { out } = require('./shim.cjs');
const { start, over, ME, MAC, OFFICE } = require('./whole.cjs');

afterEach(async () => {
  await over();
  Object.assign(gives, { printed: [], printFails: null, shared: [] });
});

const bytes = (hex) => Uint8Array.from(Buffer.from(hex, 'hex'));
const word = (name, ...args) => arkui.words({ resource: `app.string.${name}`, args });
// What the person presses by its words: the innermost of what carries them.
const named = (p, words) => p.m.nodes().filter((n) => n.attrs.onClick && n.text === words).at(-1);
const choose = async (p, words) => {
  await p.until(() => named(p, words) !== undefined, `"${words}"`);
  await p.m.does(named(p, words), 'onClick', {});
};
const top = (p) => p.places.stack.getAllPathName().at(-1);

// The engine as it keeps the order of the devices, which the fake one does
// not: what the app asked, and the view that it reads after that.
async function arranged(scenario, tiles) {
  const engine = { asked: [], tiles };
  const p = await start(scenario, (phone) => {
    const m = phone.app.member;
    const read = m.readView.bind(m);
    m.readView = (_, devices) => read({ tiles: engine.tiles, online: 1, others: 2, custom: true }, devices);
    phone.answers = { devicesArrange: (q) => { engine.asked.push(q); return { done: {} }; } };
  });
  return { p, engine };
}
const device = (id) => ({ device: bytes(id) });
const collection = (...ids) => ({ collection: { id: 'c1', name: 'Work', devices: ids.map(bytes) } });
const hex = (b) => Buffer.from(b).toString('hex');

describe('the order of the devices', () => {
  it('a device moves among the others, or into a collection', async () => {
    const { p, engine } = await arranged('member', [device(MAC), device(OFFICE), collection()]);
    await p.m.does(p.m.nodes().find((n) => n.id === `d.${MAC}`), 'onClick', {});
    p.places.clear();
    p.places.device(p.places.constructor.ARRANGE, MAC);
    await p.m.settled();
    const choices = () => p.m.nodes().filter((n) => n.what === 'ListItem').map((n) => n.text);
    assert.deepStrictEqual(choices(), ['Move later', 'Move to end', 'Move into Work', 'New collection…'], 'the first goes no further');
    await choose(p, 'Move to end');
    await p.until(() => engine.asked.length === 1);
    assert.strictEqual(hex(engine.asked[0].move.item.device), MAC);
    assert.ok(!engine.asked[0].move.before, 'behind all');
    assert.ok(!top(p), 'the page goes');
    p.places.device(p.places.constructor.ARRANGE, OFFICE);
    await choose(p, 'Move earlier');
    await p.until(() => engine.asked.length === 2);
    assert.strictEqual(hex(engine.asked[1].move.before.device), MAC);
    p.places.device(p.places.constructor.ARRANGE, OFFICE);
    await choose(p, 'Move into Work');
    await p.until(() => engine.asked.length === 3);
    assert.deepStrictEqual([hex(engine.asked[2].into.device), engine.asked[2].into.collection], [OFFICE, 'c1']);
  });

  it('this phone stays first, and no device moves before it', async () => {
    const { p, engine } = await arranged('member', [device(ME), device(MAC), device(OFFICE)]);
    const tile = (id) => p.m.nodes().find((n) => n.id === `d.${id}`);
    tile(ME).attrs.gesture[0].fn();
    await p.m.settled();
    assert.ok(!top(p), 'nothing to arrange');
    tile(OFFICE).attrs.gesture[0].fn();
    await choose(p, 'Move to start');
    await p.until(() => engine.asked.length === 1);
    assert.strictEqual(hex(engine.asked[0].move.before.device), MAC);
  });

  it('a new collection takes the device that asked for it, once it has a name', async () => {
    const { p, engine } = await arranged('member', [device(MAC), device(OFFICE)]);
    p.places.device(p.places.constructor.ARRANGE, MAC);
    await choose(p, 'New collection…');
    assert.strictEqual(top(p), 'name');
    const field = () => p.m.nodes().find((n) => n.what === 'TextInput' && n.attrs.maxLength?.[0] === 64);
    assert.strictEqual(named(p, 'Done').enabled, false, 'no name yet');
    field().attrs.onSubmit[0]();
    await p.m.settled();
    assert.strictEqual(engine.asked.length, 0);
    await p.m.does(field(), 'onChange', '  Home  ');
    await choose(p, 'Done');
    await p.until(() => !top(p));
    assert.deepStrictEqual([engine.asked[0].new.name, engine.asked[0].new.devices.map(hex)], ['Home', [MAC]]);
  });

  it('a name that the engine refuses stays on the page, with why', async () => {
    const { p } = await arranged('member', [device(MAC), collection(OFFICE)]);
    p.answers.devicesArrange = () => ({ error: { code: 'api/args', kind: 1, message: 'no', details: 'x' } });
    p.places.collection(p.places.constructor.ARRANGE, 'c1');
    await choose(p, 'Rename the collection');
    const field = p.m.nodes().find((n) => n.what === 'TextInput' && n.attrs.maxLength?.[0] === 64);
    assert.strictEqual(field.args[0].text, 'Work');
    await choose(p, 'Done');
    await p.until(() => p.app.failed);
    assert.strictEqual(top(p), 'name');
  });

  it('a collection shows its devices, and comes apart', async () => {
    const { p, engine } = await arranged('member', [collection(MAC, OFFICE)]);
    await choose(p, p.m.nodes().filter((n) => n.attrs.onClick && n.text.includes('Work')).at(-1).text);
    assert.strictEqual(top(p), 'collection');
    const rows = () => p.m.nodes().filter((n) => n.what === 'ListItem' && n.attrs.gesture);
    assert.deepStrictEqual(rows().map((n) => /Mac|Office PC/.exec(n.text)?.[0]), ['Mac', 'Office PC']);
    rows()[1].attrs.gesture[0].fn();
    await p.m.settled();
    assert.strictEqual(top(p), 'arrange');
    await choose(p, 'Take out of the collection');
    await p.until(() => engine.asked.length === 1);
    assert.strictEqual(hex(engine.asked[0].out.device), OFFICE);
    await p.m.does(rows()[0], 'onClick', {});
    assert.strictEqual(top(p), 'device');
    p.places.back();
    await choose(p, 'Ungroup');
    await p.until(() => engine.asked.length === 2);
    assert.strictEqual(engine.asked[1].ungroup.collection, 'c1');
    assert.ok(!top(p));
    // Another device took it apart while its page was open.
    p.places.collection(p.places.constructor.COLLECTION, 'c1');
    await p.m.settled();
    engine.tiles = [device(MAC), device(OFFICE)];
    p.app.member.revision = 0;
    await p.app.member.refresh();
    await p.m.settled();
    assert.ok(p.sees('The collection is gone.'), p.m.root.text);
  });

  it('the menu makes a collection, resets the order and shows the devices another way', async () => {
    const { p, engine } = await arranged('member', [device(OFFICE), device(MAC)]);
    await p.menu('menu', 'New collection…');
    assert.strictEqual(top(p), 'name');
    p.places.clear();
    const items = p.m.find('menu').attrs.bindMenu[0]().map((x) => x.value);
    const list = p.app.deviceList;
    await p.menu('menu', items[0]);
    assert.strictEqual(p.app.deviceList, !list);
    await p.menu('menu', items[2]);
    await p.until(() => engine.asked.length === 1);
    assert.ok(engine.asked[0].reset);
  });
});

describe('the orbits of a big screen', () => {
  const opened = async (n) => {
    const p = await start('member', (phone) => phone.app.setWideLayout?.('orbit'));
    p.app.setWideLayout('orbit');
    if (n > 0) {
      const mac = p.app.member.devices.find((d) => d.id === MAC);
      p.app.member.devices = p.app.member.devices.concat(Array.from({ length: n }, (_, i) =>
        ({ ...mac, id: String(40 + i).repeat(16), name: `More ${i}`, displayName: '', online: i % 2 === 0 })));
    }
    await p.m.does('home', 'onAreaChange', {}, { width: 1000 });
    const orbit = p.m.nodes().find((x) => x.what === 'Orbit').children[0];
    await p.m.does(orbit, 'onAreaChange', {}, { width: 700, height: 500 });
    return p;
  };
  const spots = (p) => p.m.nodes().filter((n) => n.attrs.position && n.attrs.accessibilityText && n.attrs.onClick);

  it('this phone in the middle, the others around it, none over another', async () => {
    const p = await opened(8);
    const all = spots(p);
    assert.strictEqual(all.length, 11);
    const centres = all.map((n) => ({ x: n.attrs.position[0].x + n.attrs.width[0] / 2, y: n.attrs.position[0].y + n.attrs.height[0] / 2 }));
    assert.deepStrictEqual(centres[0], { x: 350, y: 250 });
    for (const [i, a] of centres.entries()) {
      assert.ok(a.x > 0 && a.x < 700 && a.y > 0 && a.y < 500, `${i} on the page`);
      for (const b of centres.slice(i + 1)) assert.ok(Math.hypot(a.x - b.x, a.y - b.y) > 60, `${i} apart`);
    }
    const lines = p.m.nodes().filter((n) => n.what === 'Line' && n.attrs.strokeDashArray).length;
    assert.strictEqual(lines, p.app.member.devices.filter((d) => !d.self && d.online).length, 'a line to each that is online');
  });

  it('a press shows the device beside them', async () => {
    const p = await opened(0);
    await p.m.does(spots(p).find((n) => n.text.includes('Mac')), 'onClick', {});
    await p.until(() => p.has('DC8'));
    await p.m.does(spots(p)[0], 'onClick', {});
    await p.until(() => !p.has('DC8'), 'this phone sends no files to itself');
  });
});

describe('the phone as a keyboard', () => {
  it('its page follows the keyboard', async () => {
    const p = await start('member');
    const k = p.app.keyboard;
    const calls = [];
    for (const name of ['setOn', 'retry', 'setLayout', 'setRate', 'type']) k[name] = (...a) => calls.push([name, ...a]);
    p.places.open(p.places.constructor.KEYBOARD);
    await p.m.settled();
    const toggle = () => p.m.nodes().filter((n) => n.what === 'Toggle').at(-1);
    await p.m.does(toggle(), 'onChange', true);
    assert.ok(!p.m.nodes().some((n) => n.what === 'PasteButton' && n.id === undefined), 'nothing to type while off');
    k.on = true;
    for (const [state, name, words] of [['starting', '', word('keyboard_starting')], ['ready', '', word('keyboard_no_host')],
      ['connected', '', word('keyboard_device_connected')], ['connected', 'TV', word('keyboard_connected', 'TV')]]) {
      k.state = state;
      k.host = () => name;
      await p.m.settled();
      assert.ok(p.sees(words), `${state}: ${p.m.root.text}`);
    }
    const [layout, rate] = p.m.nodes().filter((n) => n.what === 'Select');
    await p.m.does(layout, 'onSelect', 1);
    await p.m.does(rate, 'onSelect', 2);
    kits.board.data = kits.pasteData('text/plain', 'typed there');
    const paste = () => p.m.nodes().filter((n) => n.what === 'PasteButton').at(-1);
    await p.m.does(paste(), 'onClick', {}, 'PasteButtonOnClickResult.TEMPORARY_AUTHORIZATION_FAILED');
    await p.m.does(paste(), 'onClick', {}, 'PasteButtonOnClickResult.SUCCESS');
    k.typing = true;
    await p.m.settled();
    assert.strictEqual(paste().enabled, false, 'one text after another');
    k.typing = false;
    k.typed = 'no key for it';
    k.state = 'failed';
    k.error = 'Bluetooth is off.';
    await p.m.settled();
    assert.ok(p.sees('no key for it') && p.sees('Bluetooth is off.'));
    await choose(p, word('keyboard_retry'));
    assert.deepStrictEqual(calls, [['setOn', true], ['setLayout', 'ru'], ['setRate', 40], ['type', 'typed there'], ['retry']]);
  });
});

describe('the report of a bug', () => {
  const asked = async () => {
    const p = await start('member');
    Object.assign(p.app.bugs, { asking: true, offerAlways: true, fixedIn: '9.9.9', report: '{"details"}' });
    await p.m.settled();
    return p;
  };

  it('is shown whole before the person allows it', async () => {
    const p = await asked();
    assert.ok(p.sees('9.9.9') && !p.sees('{"details"}'));
    await choose(p, 'Technical details');
    assert.ok(p.sees('{"details"}'));
    await p.m.does(p.m.nodes().find((n) => n.what === 'Toggle' && n.args[0].type === 'ToggleType.Checkbox'), 'onChange', true);
    await choose(p, word('bug_allow'));
    await p.until(() => p.names().includes('engineBugAnswer'));
    const [, a] = p.asked.find(([op]) => op === 'engineBugAnswer');
    assert.deepStrictEqual([a.allow, a.always], [true, true]);
    assert.ok(!p.sees('{"details"}'));
  });

  it('goes nowhere after a no', async () => {
    const p = await asked();
    await choose(p, 'Cancel');
    await p.until(() => p.names().includes('engineBugAnswer'));
    const [, a] = p.asked.find(([op]) => op === 'engineBugAnswer');
    assert.deepStrictEqual([a.allow, a.always], [false, false]);
  });
});

describe('the sheet of a recovery key', () => {
  const opened = async () => {
    const p = await start('no_group');
    fs.mkdirSync(p.context.tempDir);
    globalThis.cbbUi.getComponentSnapshot = () => ({ get: async (id) => { assert.strictEqual(p.m.find(id)?.what, 'Column'); return {}; } });
    await p.press('create');
    await p.press('CR.sheet');
    return p;
  };
  const left = (p) => fs.readdirSync(p.context.tempDir);

  it('is printed, and then the person goes on without a question', async () => {
    const p = await opened();
    gives.printFails = new Error('no printer');
    await p.press('CR.print');
    assert.ok(p.sees('no printer'), p.m.root.text);
    gives.printFails = null;
    await p.press('CR.print');
    assert.strictEqual(gives.printed.length, 1);
    assert.ok(!p.sees('no printer'));
    // The system reads the picture while it prints.
    assert.strictEqual(left(p).length, 1);
    await p.press('CR.back');
    await p.press('CR.done');
    await p.until(() => p.has('home'));
    assert.deepStrictEqual(left(p), [], 'the key\'s picture goes with the page');
  });

  it('is saved where the person says, and its picture goes at once', async () => {
    const p = await opened();
    await p.press('CR.file');
    assert.deepStrictEqual(left(p), [], 'the person chose no place');
    const to = path.join(p.dir, 'sheet.png');
    fs.writeFileSync(to, '');
    kits.picks.saves = [`file://docs${to}`];
    await p.press('CR.file');
    assert.deepStrictEqual(fs.readFileSync(to), Buffer.from(kits.images.png));
    assert.deepStrictEqual(left(p), []);
    kits.picks.saves = ['file://docs/nowhere/sheet.png'];
    await p.press('CR.file');
    assert.ok(p.sees('ENOENT'), 'why it was not saved');
    await p.press('CR.back');
    await p.press('CR.done');
    await p.until(() => p.has('home'), 'it was saved once');
  });
});

describe('an invitation as a file', () => {
  it('goes to another app as a file of the invitation alone', async () => {
    const p = await start('root');
    await p.menu('add', 'Send an invitation');
    await p.press('IN.share');
    await p.until(() => gives.shared.length === 1);
    const [r] = gives.shared;
    const file = r.uri.replace(/^file:\/\/[^/]*/, '');
    assert.deepStrictEqual([r.utd, r.title], ['f', 'cbb.cbbinvite']);
    assert.match(fs.readFileSync(file, 'utf8'), /^\S+\n$/);
  });

  it('is read on the new device, unless it is too long for one', async () => {
    const p = await start('no_group');
    const { readInvitation, removeInvitation } = p.from('common/Invitation');
    const file = path.join(p.dir, 'x.cbbinvite');
    fs.writeFileSync(file, '  cbb:invite\n');
    assert.strictEqual(readInvitation(file), 'cbb:invite');
    fs.writeFileSync(file, 'x'.repeat(4097));
    assert.throws(() => readInvitation(file), /more than 4096 bytes/);
    fs.mkdirSync(path.join(p.context.cacheDir, 'invites'));
    removeInvitation(p.context);
    removeInvitation(p.context);
    assert.deepStrictEqual(fs.readdirSync(p.context.cacheDir), []);
  });
});

describe('the page of Share', () => {
  it('offers what each phase allows', async () => {
    const p = await start('member');
    p.from('pages/ShareSheet');
    const { sheet } = p.from('model/Sheet');
    const did = [];
    sheet.choose = (secret) => did.push(secret);
    sheet.close = () => did.push('close');
    sheet.message = 'what came';
    sheet.phase = 'choosing';
    const m = arkui.mount('ShareSheet');
    const buttons = () => m.nodes().filter((n) => n.what === 'Button').map((n) => n.text);
    assert.deepStrictEqual(buttons(), ['Send', 'Send as a secret', 'Cancel']);
    assert.ok(m.root.text.includes('what came'));
    for (const b of m.nodes().filter((n) => n.what === 'Button')) await m.does(b, 'onClick', {});
    sheet.phase = 'sending';
    m.draw();
    assert.deepStrictEqual(buttons(), []);
    sheet.phase = 'sent';
    m.draw();
    await m.does(m.nodes().find((n) => n.what === 'Button'), 'onClick', {});
    assert.deepStrictEqual(did, [false, true, 'close', 'close']);
  });
});

describe('the notices', () => {
  const { examples } = require('./examples.cjs');

  // The card of the first example with this button, and what it did.
  const shown = (p, name) => {
    const V1 = p.V1;
    const { screen } = examples('nt', V1).find((e) => e.screen.buttons.some((b) => b.name === name && b.can));
    const did = [];
    const m = arkui.mount(p.from('components/NoticesCard').NoticesCard, {
      screen, go: (way) => did.push([way.to, way.id]), press: (button, given) => did.push([button, given?.notice?.card?.pin]),
    });
    return { m, did };
  };

  it('ask before what cannot be taken back (NT)', async () => {
    const p = await start('root');
    const { NT } = p.from('core/Screens');
    for (const [name, then] of [[NT.erase, [NT.erase, '123456']], [NT.gone, [NT.gone, undefined]], [NT.notMe, ['leave', '']]]) {
      const { m, did } = shown(p, name);
      await m.press(name);
      assert.deepStrictEqual(did, [], `${name} asks first`);
      await m.does(m.nodes().filter((n) => n.attrs.onClick && n.text === 'Cancel').at(-1), 'onClick', {});
      assert.ok(m.find(`${name}.yes`) === undefined && did.length === 0, `${name}: a no does nothing`);
      await m.press(name);
      if (name === NT.erase) {
        assert.strictEqual(m.find(`${name}.yes`).enabled, false, 'no PIN yet');
        await m.type('NT.pin', '123456');
      }
      await m.press(`${name}.yes`);
      assert.deepStrictEqual(did, [then]);
      assert.ok(m.find(`${name}.yes`) === undefined, 'once');
    }
  });

  it('lead to where the person answers', async () => {
    const p = await start('root');
    const { NT } = p.from('core/Screens');
    for (const [name, to] of [[NT.answer, 'answer'], [NT.move, 'move'], [NT.device, 'device'], [NT.close, NT.close]]) {
      const { m, did } = shown(p, name);
      await m.press(name);
      assert.strictEqual(did.length, 1);
      assert.strictEqual(did[0][0], to);
      if (to === 'answer' || to === 'device') assert.ok(did[0][1].length > 0, `${to} of which`);
    }
  });
});

describe('why it does not sync', () => {
  it('each reason has words of its own', async () => {
    const p = await start('member');
    const { whyTitle, whyAction } = p.from('components/WhyForm');
    // The codes as docs/apps.md lists them.
    const docs = fs.readFileSync(path.join(__dirname, '../../../docs/apps.md'), 'utf8');
    const codes = [...docs.matchAll(/^\| `([a-z_]+)` \| `(?:stop|warn|info)`/gm)].map((x) => x[1]);
    assert.ok(codes.length > 20, `the codes: ${codes}`);
    for (const code of codes) {
      for (const more of [{}, { untilMs: Date.now() + 1e6, value: 'relay.example', device: { name: 'Mac' }, devices: [{ name: 'Mac' }] }]) {
        const title = whyTitle({ code, ...more });
        assert.ok(title !== code && title.length > 0, `${code} has no words`);
        assert.ok(!/undefined|NaN/.test(title + whyAction({ code })), title);
      }
    }
  });
});

describe('the page of the watch', () => {
  it('shows what the phone said, and asks it to switch', async () => {
    const watch = (file) => require(path.join(out, 'wearable/src/main/ets', `${file}.js`));
    const { link } = watch('model/Link');
    arkui.load('base', 'wearable');
    watch('core/Text').setResources(arkui.manager);
    watch('pages/Watch');
    const m = arkui.mount('Watch');
    const sees = (text) => m.root.text.includes(text);
    const asked = [];
    link.ask = (what, on) => asked.push([what, on]);
    assert.ok(!m.nodes().some((n) => n.what === 'Toggle'), 'nothing to switch before the phone spoke');
    const row = (name, form, more) => ({ id: name, name, form, online: false, phone: false, collection: '', ...more });
    const state = { type: 'state', group: false, devices: [], more: 0, online: 1, total: 4, sync: true, away: 'off', events: [] };
    link.state = state;
    m.draw();
    assert.ok(!m.nodes().some((n) => n.what === 'Toggle'), 'nor without a group');
    link.reachable = true;
    for (const [away, line] of [['off', word('away_off')], ['connecting', word('away_connecting')], ['connected', word('away_connected')]]) {
      link.state = { ...state, group: true, away, events: ['Mac joined'], devices: [row('Mate', 'phone', { phone: true, online: true }),
        row('Mac', 'computer', { collection: 'Work' }), row('Pi', 'board', { collection: 'Work' }), row('Band', 'watch')] };
      m.draw();
      assert.ok(sees(line), m.root.text);
    }
    assert.ok(sees(`Mate · ${word('watch_phone')}`) && sees('Mac joined') && sees(word('online_count', 1, 4)));
    assert.strictEqual(m.root.text.split('\n').filter((l) => l === 'Work').length, 1, 'the collection once, over its devices');
    const [sync, away] = m.nodes().filter((n) => n.what === 'Toggle');
    await m.does(sync, 'onChange', false);
    await m.does(away, 'onChange', true);
    assert.deepStrictEqual(asked, [['sync', false], ['away', true]]);
    link.asking = true;
    m.draw();
    assert.ok(m.nodes().filter((n) => n.what === 'Toggle').every((n) => !n.enabled), 'one ask at a time');
  });
});
