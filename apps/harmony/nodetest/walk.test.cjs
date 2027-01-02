// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Walks the whole app as a person does (whole.cjs): every way into a group and
// out of it, its devices, the files, the settings, and the system's way back.
// What each step expects is a row of docs/scenario.md, named in the test.
'use strict';
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const { afterEach, describe, it } = require('node:test');

const kits = require('./kits.cjs');

// What the system gives a big screen: the keys of a keyboard, and what is
// dropped.
const KeyCode = Object.fromEntries(['KEYCODE_COMMA', 'KEYCODE_N', 'KEYCODE_DPAD_DOWN', 'KEYCODE_DPAD_UP', 'KEYCODE_DPAD_LEFT',
  'KEYCODE_DPAD_RIGHT', 'KEYCODE_ESCAPE'].map((name, i) => [name, 100 + i]));
Object.assign(KeyCode, { KEYCODE_1: 1, KEYCODE_9: 9 });
const unified = { PlainText: class {}, Image: class {}, File: class {} };
Object.assign(globalThis.cbbKits, {
  '@kit.InputKit': { KeyCode },
  '@kit.LocalizationKit': { i18n: { System: { getAppPreferredLanguage: () => 'en', getSystemLanguage: () => 'en', getDisplayLanguage: (l) => l }, isRTL: () => false } },
  '@kit.ArkData': { unifiedDataChannel: unified, uniformTypeDescriptor: { UniformDataType: { PLAIN_TEXT: 't', IMAGE: 'i', FILE: 'f' } } },
});

const { start, over, MAC, OFFICE } = require('./whole.cjs');

afterEach(over);

const home = (p) => p.has('home');
const member = (p) => fs.existsSync(path.join(p.dir, 'member.json'));

describe('the way into a group', () => {
  it('a group is made, its key shown once (ST3, CR1, CR3, CR4, CR6)', async () => {
    const p = await start('no_group');
    assert.ok(!home(p));
    await p.press('create');
    await p.until(() => p.has('CR.done'));
    assert.ok(p.sees("Save the group's recovery key"));
    assert.ok(!member(p), 'no group before the person kept its key');
    await p.press('CR.sheet');
    await p.press('CR.back');
    await p.press('CR.done');
    await p.press('CR.kept');
    await p.until(() => home(p));
    assert.ok(member(p) && p.app.isRoot());
    assert.ok(p.app.flows.highlightAdd, '"+" stands out');
    assert.ok(!p.has('CR.done'), 'the key is gone from the screen');
    await p.menu('add', 'Add a device');
    assert.ok(!p.app.flows.highlightAdd, 'until its first press');
  });

  it('a key that the person did not keep is warned about (CR5)', async () => {
    const p = await start('no_group');
    await p.press('create');
    await p.press('CR.done');
    assert.ok(p.sees('Leave without saving the recovery key?'));
    assert.ok(!member(p));
    await p.press('CR.unsaved');
    await p.until(() => home(p));
    assert.ok(p.names().includes('processAnswer'));
    assert.ok(p.asked.some(([op, a]) => op === 'processAnswer' && a.skip), 'made without a kept key');
  });

  it('a group that the person did not confirm is not made (CR2)', async () => {
    const p = await start('no_group');
    p.app.screens.confirming = async () => { throw new (p.from('core/ScreenLogic').Refusal)(new (p.from('core/Errors').Failure)('Not confirmed.', 'test')); };
    await p.press('create');
    await p.until(() => !p.app.flows.creates);
    assert.ok(!home(p) && !member(p));
    assert.ok(p.sees('Not confirmed.'), p.m.root.text);
  });

  it('the notice before joining, and its own code (ST4, JN1, JN2, JN4, JN5, JN9)', async () => {
    const p = await start('no_group');
    await p.press('join');
    assert.ok(p.sees('Before you join'));
    assert.ok(!p.names().includes('processOpen'), 'nothing begins before Continue');
    await p.press('notice.go');
    await p.until(() => p.sees('1234 5678'));
    await p.on(() => p.sees('Confirm on the main device'));
    await p.on(() => home(p));
    assert.ok(member(p) && !p.app.isAdmin());
    assert.ok(!p.has('joining.close'), 'the page over Home is gone');
  });

  it('the notice no more, and leaving the join (JN3, JN11)', async () => {
    const p = await start('no_group');
    await p.press('join');
    await p.m.does('notice.hide', 'onChange', true);
    await p.press('notice.go');
    await p.press('joining.close');
    assert.ok(!p.has('joining.close') && !home(p));
    await p.until(() => p.names().includes('processClose'));
    await p.press('join');
    await p.until(() => p.sees('1234 5678'), 'the code with no notice');
  });

  it('an invitation from a link (ST7, JI)', async () => {
    const p = await start('no_group');
    p.app.flows.open(' cbb://join#phone ');
    await p.until(() => p.has('notice.go'));
    await p.press('notice.go');
    await p.until(() => p.sees('You are invited to a group'));
    assert.ok(!p.names().includes('processOpen'), 'reading it joins nothing');
    await p.press('JI5');
    await p.on(() => p.sees('31415 92653 58979 32384 62643 38327'));
    await p.on(() => home(p));
    assert.ok(member(p));
  });

  it('a group comes back with its recovery key alone (ST9, MV9)', async () => {
    const p = await start('no_group');
    await p.press('MV');
    await p.until(() => p.has('MV.field'));
    await p.m.type('MV.field', 'ABCD EFGH');
    await p.press('MV1.sheet');
    await p.until(() => p.sees('Who stays in the group'));
    await p.press('MV5');
    await p.until(() => p.has('MV.done'));
    assert.ok(!home(p), 'the new key first');
    await p.press('MV.sheet');
    await p.press('MV.back');
    await p.press('MV.done');
    await p.press('MV.kept');
    await p.on(() => home(p));
    assert.ok(p.sees('The group is on this device again.') || p.app.message.length > 0, p.app.message);
    assert.ok(p.app.isRoot() && member(p));
  });
});

describe('the group from its main device', () => {
  const answers = (p, yes) => p.asked.filter(([op, a]) => op === 'processAnswer' && a.confirm === yes);

  it('a device joins once the person says yes (AD1, AD2, AD3)', async () => {
    const p = await start('root');
    await p.menu('add', 'Add a device');
    await p.until(() => p.has('AD.field'));
    await p.m.type('AD.field', '00000000');
    await p.press('AD2');
    await p.until(() => p.has('AD.problem'), 'wrong digits say so');
    await p.m.type('AD.field', '12345678');
    await p.press('AD2');
    await p.on(() => p.has('AD3'));
    assert.ok(p.sees('Pixel'));
    assert.strictEqual(answers(p, true).length, 0);
    await p.press('AD3');
    await p.on(() => !p.has('joining.close') && p.app.message.length > 0);
    assert.strictEqual(answers(p, true).length, 1, 'one yes, once');
    assert.strictEqual(p.app.message, 'Pixel joined the group.');
  });

  it('a device that waits hears no only when the person says so (AD4)', async () => {
    const p = await start('root');
    await p.menu('add', 'Add a device');
    await p.on(() => p.has('AD3'));
    assert.strictEqual(await p.back(), true, 'the system\'s way back is no answer');
    assert.ok(p.has('AD3'));
    assert.strictEqual(answers(p, false).length, 0);
    await p.press('AD4');
    await p.on(() => !p.has('AD3'));
    assert.deepStrictEqual([answers(p, true).length, answers(p, false).length], [0, 1]);
  });

  it('an invitation and its yes (IN1, IN5)', async () => {
    const p = await start('root');
    await p.menu('add', 'Send an invitation');
    await p.until(() => p.has('IN.share'));
    assert.strictEqual(await p.back(), true);
    assert.ok(p.has('IN.share'), 'the system\'s way back does not end it');
    await p.on(() => p.has('IN5'));
    await p.press('IN5');
    await p.on(() => !p.has('joining.close') && p.app.message.length > 0);
    assert.ok(!p.app.failed, p.app.message);
    assert.strictEqual(answers(p, true).length, 1);
  });

  it('the card of a device (DC1, DC6, DC7, DC12)', async () => {
    const p = await start('root');
    const made = (op) => p.names().filter((n) => n === op).length;
    await p.press(`d.${OFFICE}`);
    await p.press('DC6');
    assert.strictEqual(made('adminsMake'), 0, 'asked first');
    await p.press('DC6.yes');
    await p.until(() => p.can('DC7'));
    assert.strictEqual(made('adminsMake'), 1);
    await p.press('DC1');
    await p.m.type('DC.name', 'Work PC');
    await p.press('DC9.yes');
    await p.until(() => p.sees('Work PC'));
    await p.press('DC12');
    await p.press('DC12.yes');
    await p.until(() => p.app.member.devices.length === 2 && !p.has('DC12'), 'the page of a removed device goes');
    assert.ok(home(p));
  });

  it('a device is muted from its card and from its tile (DC2, HM11)', async () => {
    const p = await start('root');
    const mutes = () => p.asked.filter(([op, a]) => op === 'commandSend').length;
    await p.press(`d.${MAC}`);
    await p.press('DC2');
    await p.press('DC10.For an hour');
    await p.until(() => mutes() === 1);
    assert.strictEqual(await p.back(), false, 'the way back from the card is the stack\'s own');
    assert.ok(!p.has('DC1'));
    await p.press(`mute.${MAC}`);
    await p.until(() => mutes() === 2);
  });

  it('files go to a device, as the person chose them (DC8, FL10)', async () => {
    const p = await start('root');
    const from = path.join(p.dir, 'theirs.pdf');
    fs.writeFileSync(from, 'pdf');
    kits.picks.files = [`file://docs${from}`];
    await p.press(`d.${MAC}`);
    await p.press('DC8');
    globalThis.cbbUi.sheet.sheets[1].action();
    await p.until(() => p.names().includes('clipSendMedia'));
    const [, sent] = p.asked.find(([op]) => op === 'clipSendMedia');
    assert.deepStrictEqual(sent.parts.map((x) => x.path), ['theirs.pdf']);
    const outbox = p.from('model/Outbox').Outbox.of(p.dir);
    await p.until(() => fs.readdirSync(outbox).length === 0, 'the copy goes once it is sent');
  });

  it('pastes on a device (DC4, PS1)', async () => {
    const p = await start('root');
    await p.press(`d.${MAC}`);
    await p.press('DC4');
    await p.until(() => p.has('PS1'));
    await p.m.type('PS.text', 'hello');
    await p.press('PS1');
    await p.until(() => !p.has('PS1'), 'the page goes once it is pasted');
    assert.strictEqual(p.app.message, 'Pasted.');
    assert.strictEqual(p.asked.filter(([op]) => op === 'commandSend').length, 1);
  });

  it('the settings of the group (SE, AV, GC)', async () => {
    const p = await start('root');
    await p.menu('menu', 'Settings');
    assert.ok(!p.has('ttl'), 'the advanced ones stay away');
    await p.m.does('advanced', 'onChange', true);
    await p.until(() => p.has('ttl') && p.can('max-copy'));
    await p.menu('ttl', '1 min');
    await p.until(() => p.app.member.ttlMs === 60000);
    assert.ok(!p.app.failed, p.app.message);
    await p.m.does('key-level', 'onChange', true);
    await p.until(() => p.names().includes('groupKeyLevel'));
    const before = p.asked.filter(([op]) => op === 'settingsSet').length;
    await p.menu('max-copy', p.m.find('max-copy').attrs.bindMenu[0]()[0].value);
    await p.until(() => p.asked.filter(([op]) => op === 'settingsSet').length === before + 1);
    await p.press('GC');
    await p.press('GC.close');
    assert.ok(!p.has('GC.close') && p.has('ttl'), 'back in the settings');
    assert.strictEqual(p.prefs.values.get('advanced'), true);
  });

  it('closes the group, and only then leaves it (LV2, LV1)', async () => {
    const p = await start('root');
    await p.menu('menu', 'Settings');
    await p.press('LV.open');
    await p.until(() => p.sees('Mac and Office PC'));
    assert.ok(!p.names().includes('groupClose'), 'asked first');
    await p.press('LV2');
    await p.until(() => p.app.member.groupClosed());
    assert.ok(home(p) && member(p), 'it tells those that are off');
    await p.press('LV.open');
    globalThis.cbbScenario = 'no_group';
    await p.press('LV1');
    await p.until(() => p.has('create'));
    assert.ok(!member(p) && p.app.membership === undefined);
  });

  it('whose keys are gone may leave the group to the others (LV7)', async () => {
    const p = await start('root_key_lost');
    await p.menu('menu', 'Settings');
    await p.press('LV.open');
    await p.press('LV2');
    await p.until(() => p.has('LV7'));
    assert.ok(member(p));
    globalThis.cbbScenario = 'no_group';
    await p.press('LV7');
    await p.until(() => p.has('create'));
    assert.ok(!member(p));
  });
});

describe('a member of the group', () => {
  it('files that came, opened and saved in Downloads (FL1, FL2)', async () => {
    const p = await start('member');
    const downloads = path.join(p.dir, 'Download');
    fs.mkdirSync(downloads);
    kits.picks.saves = [`file://docs${downloads}`];
    p.answers = {
      // The fake engine writes no files: these are what it names.
      clipMedia: (q) => {
        fs.mkdirSync(path.join(q.into, 'Trip'), { recursive: true });
        fs.writeFileSync(path.join(q.into, 'Trip/beach.jpg'), 'sea');
        fs.writeFileSync(path.join(q.into, 'Trip/plan.pdf'), 'plan');
        return undefined;
      },
    };
    await p.press('FL1');
    await p.until(() => p.has('FL2'));
    assert.ok(p.sees('Trip/beach.jpg'));
    const opened = path.join(p.context.cacheDir, 'opened');
    await p.press('FL2');
    await p.until(() => !p.has('FL2'), 'the page goes once they are saved');
    assert.deepStrictEqual(kits.picks.asked[0][1].pickerMode, 1, 'the app\'s folder in Downloads');
    assert.strictEqual(fs.readFileSync(path.join(downloads, 'Trip/beach.jpg'), 'utf8'), 'sea');
    assert.strictEqual(fs.readFileSync(path.join(downloads, 'Trip/plan.pdf'), 'utf8'), 'plan');
    assert.deepStrictEqual(fs.readdirSync(opened), []);
    await p.until(() => !p.has('FL1'), 'nothing waits on Home');
  });

  it('files left open go as they close (FL6)', async () => {
    const p = await start('member');
    await p.press('FL1');
    await p.until(() => p.can('FL6'));
    const opened = path.join(p.context.cacheDir, 'opened');
    assert.strictEqual(fs.readdirSync(opened).length, 1);
    assert.strictEqual(await p.back(), true);
    await p.until(() => !p.has('FL6') && p.has('FL1'), 'they wait on Home again');
    assert.strictEqual(fs.readdirSync(opened).length, 0);
  });

  it('the group moves to this phone (MV1, MV4, MV5, MV6)', async () => {
    const p = await start('member');
    await p.menu('menu', 'Settings');
    await p.m.does('advanced', 'onChange', true);
    await p.press('MV');
    await p.until(() => p.has('MV.field'));
    await p.m.type('MV.field', 'ABCD EFGH');
    await p.press('MV1.sheet');
    await p.until(() => p.sees('Who stays in the group'));
    await p.m.does(`MV4.${OFFICE}`, 'onChange', false);
    await p.press('MV5');
    await p.until(() => p.has('MV.done'));
    assert.ok(!p.app.isRoot(), 'not before the new key is dealt with');
    await p.press('MV.done');
    await p.press('MV.unsaved');
    await p.until(() => p.app.isRoot() && !p.app.flows.moves);
    assert.ok(home(p) && !p.app.failed);
    assert.deepStrictEqual(p.app.member.devices.map((d) => d.id).includes(OFFICE), false);
  });

  it('leaves the move with the system\'s way back (MV7)', async () => {
    const p = await start('member');
    await p.menu('menu', 'Settings');
    await p.m.does('advanced', 'onChange', true);
    await p.press('MV');
    await p.until(() => p.can('MV7'));
    assert.strictEqual(await p.back(), true);
    assert.ok(!p.has('MV7') && p.has('advanced'), 'the settings are under it');
    assert.ok(!p.app.isRoot());
  });

  it('leaves the group (LV1)', async () => {
    const p = await start('member');
    await p.menu('menu', 'Settings');
    await p.press('LV.open');
    assert.ok(member(p) && !p.names().includes('groupLeave'));
    globalThis.cbbScenario = 'no_group';
    await p.press('LV1');
    await p.until(() => p.has('create'));
    assert.ok(!member(p));
    assert.ok(!p.has('advanced'), 'Start has no page over it');
  });
});

describe('a cbb:// link that the system opens', () => {
  const says = (p, name) => p.app.message === p.from('core/Text').t(name);

  it('the code of a device goes to "Add a device" of the main device (ST7)', async () => {
    const p = await start('root');
    p.app.flows.open('cbb://joiner?x');
    await p.until(() => p.asked.some(([op, a]) => op === 'processOpen' && a.addDevice?.joiner === 'cbb://joiner?x'), 'the code goes to the engine');
    assert.ok(p.has('joining.close'));
  });

  it('waits for the group of this phone when it starts the app', async () => {
    const p = await start('member', ({ app }) => app.linked('cbb://joiner?x'));
    assert.ok(says(p, 'join_on_main'), p.app.message);
    assert.ok(!p.app.flows.creates, 'no other group is made for it');
    assert.ok(!p.names().includes('processOpen'));
  });

  it('on a member, and in a group, it only says what to do', async () => {
    const p = await start('member');
    p.app.flows.open('cbb://joiner?x');
    assert.ok(says(p, 'join_on_main'), p.app.message);
    p.app.flows.open('cbb://join#x');
    assert.ok(says(p, 'invitation_has_group'), p.app.message);
    await p.m.settled();
    assert.ok(home(p) && !p.names().includes('processOpen'));
  });

  it('a server opens its page in a group only, and changes nothing by itself (SV6)', async () => {
    const p = await start('no_group');
    p.app.flows.open('cbb://server?x');
    assert.ok(says(p, 'link_server_open'), p.app.message);
    await over();
    const q = await start('root');
    const before = q.names().length;
    q.app.flows.open(' cbb://server?addr=relay.example%3A8443&path=winter-harbour-51 ');
    await q.until(() => q.can('SV4'));
    assert.ok(q.sees('relay.example:8443') && !q.sees('winter-harbour-51'), 'the address, not the secret');
    assert.ok(q.names().slice(before).every((op) => /Get|Status|^state|^host/.test(op)), q.names().slice(before).join());
    await q.back();
    await q.until(() => !q.has('SV.close'));
  });

  it('any other opens nothing', async () => {
    const p = await start('no_group');
    p.app.flows.open('cbb://else?secret');
    p.app.flows.open('https://cbb.tools');
    await p.m.settled();
    assert.ok(p.has('create') && p.app.message === '');
  });
});

describe('the entry into the app (ST8)', () => {
  it('shows no screen before the person confirmed, and a link waits for it', async () => {
    const p = await start('member', ({ app }) => {
      kits.person.answers = false;
      app.linked('cbb://joiner?x');
    });
    await p.until(() => kits.person.asked.length === 1);
    assert.ok(p.can('unlock') && p.app.message === '');
    assert.ok(!p.names().includes('hostEntered'));
    // The way back leaves the app.
    assert.strictEqual(await p.back(), false);
    // After a no the app asks only when the person presses Unlock.
    await p.m.settled();
    assert.strictEqual(kits.person.asked.length, 1);
    kits.person.answers = true;
    await p.press('unlock');
    await p.until(() => !p.has('unlock'));
    assert.deepStrictEqual(kits.person.asked, ['Unlock CBB', 'Unlock CBB']);
    await p.until(() => p.names().includes('hostEntered'), 'the engine hears that the person is here');
    const until = Number(p.asked.find(([op]) => op === 'hostEntered')[1].untilMs);
    assert.ok(until > Date.now() && until <= Date.now() + 30000, `until ${until}`);
    await p.until(() => p.app.message === p.from('core/Text').t('join_on_main'), 'the link');
  });

  it('comes back with the app, over what was open', async () => {
    const p = await start('root');
    await p.menu('add', 'Add a device');
    await p.until(() => p.has('joining.close'));
    p.app.hidden();
    kits.person.answers = false;
    p.app.front();
    await p.until(() => p.can('unlock'));
    kits.person.answers = true;
    await p.press('unlock');
    await p.until(() => !p.has('unlock'));
    assert.ok(p.has('joining.close'), 'as it was');
  });

  it('a phone with nothing to ask with opens at once', async () => {
    const p = await start('member', () => { kits.person.pin = false; });
    assert.ok(home(p) && !p.has('unlock'));
    assert.deepStrictEqual(kits.person.asked, []);
  });
});

describe('a big screen', () => {
  const wide = async (p, width) => p.m.does('home', 'onAreaChange', {}, { width });
  const key = async (p, name, ctrl = false) => {
    let took;
    const node = p.m.find('home');
    node.attrs.onKeyEvent[0]({ type: KeyType.Down, keyCode: KeyCode[name], getModifierKeyState: () => ctrl });
    await p.m.settled();
    return took;
  };
  const row = (p, name) => p.m.find(`side.${name}`);

  it('shows a device beside the devices, and as a page once it is narrow', async () => {
    const p = await start('root');
    p.app.setWideLayout('tiles');
    await p.press(`d.${MAC}`);
    assert.strictEqual(p.places.stack.size(), 1);
    await wide(p, 800);
    assert.strictEqual(p.places.stack.size(), 0, 'no page over the devices');
    assert.ok(p.has('sidebar'), 'the sidebar slides in');
    await p.press(`d.${MAC}`);
    await p.until(() => p.has('DC4'));
    assert.ok(p.has(`d.${OFFICE}`), 'the devices stay');
    await wide(p, 1100);
    assert.ok(!p.has('sidebar'), 'the sidebar stands');
    await p.press('side.s:about');
    assert.ok(p.has('version') && !p.has('DC4'));
    await wide(p, 500);
    assert.ok(!p.has('version') && !row(p, 'all') && p.has(`d.${MAC}`));
  });

  it('goes by the keyboard', async () => {
    const p = await start('root');
    p.app.setWideLayout('list');
    await key(p, 'KEYCODE_DPAD_DOWN');
    assert.ok(!p.has('DC4'), 'not on a narrow one');
    await wide(p, 1100);
    await key(p, 'KEYCODE_DPAD_DOWN');
    await p.until(() => p.app.screens.get('DC')?.device?.device?.self === true, 'this device, the first of them');
    assert.ok(!p.has('DC4'), 'nothing is sent to this device');
    await key(p, 'KEYCODE_DPAD_DOWN');
    await p.until(() => p.has('DC4'), 'the next device');
    await key(p, 'KEYCODE_ESCAPE');
    await p.until(() => !p.has('DC4'));
    await key(p, 'KEYCODE_COMMA', true);
    assert.ok(p.has('language'));
    await key(p, 'KEYCODE_1', true);
    assert.ok(p.has(`d.${MAC}`));
    await key(p, 'KEYCODE_N', true);
    await p.until(() => p.has('AD.field') || p.has('joining.close'));
  });

  it('pastes what is dropped on a device, and sends to the group what is dropped beside', async () => {
    const p = await start('root');
    p.app.setWideLayout('tiles');
    await wide(p, 800);
    const drops = () => p.m.nodes().filter((n) => n.attrs.onDrop);
    const text = (words) => ({ getData: () => ({ getRecords: () => [Object.assign(new unified.PlainText(), { textContent: words })] }) });
    const file = (uri) => ({ getData: () => ({ getRecords: () => [Object.assign(new unified.File(), { uri })] }) });
    const mac = drops().find((n) => [...n.all()].some((x) => x.id === `d.${MAC}`) && !n.attrs.layoutWeight);
    mac.attrs.onDrop[0](text('dropped'));
    await p.until(() => p.app.message === 'Pasted.');
    assert.strictEqual(p.asked.filter(([op]) => op === 'commandSend').length, 1);
    const beside = drops().find((n) => n.attrs.layoutWeight);
    beside.attrs.onDrop[0](text('to all'));
    await p.until(() => p.names().includes('clipSend'));
    beside.attrs.onDrop[0](file('file://docs/x'));
    assert.strictEqual(p.app.message, p.from('core/Text').t('error_media_one_device'));
    assert.ok(!p.names().includes('clipSendMedia'));
  });
});
