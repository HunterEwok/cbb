// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Draws every example of the shared screens (screens/examples,
// docs/screens.md) with the app's own views, in English and Russian: exactly
// the buttons that the logic names are there, and those can be pressed that it
// says can. arkui.cjs draws them.
'use strict';
const assert = require('node:assert');
const path = require('node:path');
const { describe, it } = require('node:test');

const arkui = require('./arkui.cjs');
const { out } = require('./shim.cjs');
const { examples } = require('./examples.cjs');
const ets = path.join(out, 'entry/src/main/ets');
const from = (file) => require(path.join(ets, `${file}.js`));
const { setResources } = from('core/Text');
const { wordsOf } = from('core/Words');
const { can, has } = from('core/ScreenLogic');
const { hex } = from('core/Engine');
const { cbb } = from('api/cbb');
const { deviceWords, about } = from('common/DeviceTexts');
const S = from('core/Screens');
const { MV, CR, AD, JN, JI, FL, SF, DC, PS, GC, NT, HM, WH, SV } = S;
const V1 = cbb.api.v1;
const Wait = V1.Screen.Wait.What;

setResources(arkui.manager);
// A phone that hosts USB, to which a YubiKey can be plugged in.
globalThis.canIUse = (what) => what === 'SystemCapability.USB.USBManager';

const FILES = { mv: 20, ad: 20, jn: 5, ji: 5, in: 5, cr: 8, lv: 8, fl: 5, sf: 5, dc: 9, ps: 9, gc: 9, nt: 12, hm: 12, wh: 12, sv: 12 };
// Buttons that stand elsewhere: in the bar of the page, in a sheet, on the
// tiles and the cards of the devices.
const ELSEWHERE = new Set([MV.cancel, CR.cancel, FL.close, FL.send, DC.actionsOff, HM.mute]);
// A notice, a device that keeps a copy and a quick action have a button each.
const MANY = new Set([GC.keep, GC.drop, NT.notMe, NT.close, NT.answer, NT.erase, NT.gone, NT.move, NT.device, DC.action, WH.trust]);
// Buttons that go on with what a person types, and nothing is typed here.
const TYPED = new Set([MV.keySheet, MV.earlierSheet, AD.code, JN.code, JI.code, SV.link, PS.paste]);

// What the problem of a screen says in the app's words.
function problemOf(screen) {
  if (!screen.problem) return '';
  const own = deviceWords(screen);
  return own.length > 0 ? own : wordsOf(screen.problem, about(screen));
}

// The screen as the app draws it, without the page around it.
function shown(example) {
  const { screen, key } = example;
  const problem = problemOf(screen);
  const all = { screen, problem };
  if (key) return arkui.mount(from('components/RecoveryView').RecoveryView, { ...all, recovery: key, moves: !!screen.move });
  const { leaveCovers, LeaveSheet } = from('components/LeaveQuestion');
  const views = {
    move: () => [from('components/MoveView').MoveView, all],
    joining: () => [from('components/JoiningView').JoiningView, all],
    create: () => [from('components/MoveView').CreateView, all],
    files: () => [from('components/FilesViews')[screen.files.opened ? 'OpenedFilesView' : 'FilesCards'], { ...all, ...(screen.files.opened ? {} : { why: wordsOf }) }],
    send: () => [from('components/FilesViews').SendFilesView, all],
    paste: () => [from('components/PasteForm').PasteForm, all],
    device: () => [from('components/DeviceCard').DeviceCard, all],
    copies: () => [from('components/CopiesForm').CopiesForm, all],
    notices: () => [from('components/NoticesCard').NoticesCard, all],
    why: () => [from('components/WhyForm').WhyForm, { ...all, updates: true }],
    server: () => [from('components/ServerForm').ServerForm, all],
    home: () => [from('components/HomeViews').HomeTop, all],
    leave: () => (leaveCovers(screen) ? [from('components/Common').Cover, { text: leaveCovers(screen) }] : [LeaveSheet, { ...all, failed: problem !== '' }]),
  };
  const [view, params] = views[Object.keys(views).find((k) => screen[k])]();
  return arkui.mount(view, params);
}

// What does not agree with the logic.
async function looked(example, names) {
  const { screen, key } = example;
  const m = shown(example);
  const wrong = [];
  const nodes = (id) => m.nodes().filter((n) => n.id === id);
  // A control is there, as many times as count says, and one of them can be
  // pressed just when able says.
  const check = (id, count, able) => {
    const there = nodes(id);
    if (there.length !== count) wrong.push(`${id} is there ${there.length} times, not ${count}`);
    if (there.some((n) => n.enabled) !== (able && count > 0)) wrong.push(`${id} can be pressed: ${!able}`);
  };
  const button = (name, able = can(screen, name)) => check(name, has(screen, name) ? 1 : 0, able);
  const words = m.root.text;
  for (const bad of words.match(/A\.\w+|undefined|\bnull\b|NaN|\[object/g) ?? []) wrong.push(`it says ${bad}`);
  // A paste on its way says what it waits for in its place.
  const problem = !!screen.problem && !(screen.name === PS.screen && screen.wait);
  if ((nodes(`${screen.name}.problem`).length > 0) !== problem) wrong.push(`the problem is there: ${!problem}`);
  // The new key's view has its own buttons for its answers.
  if (key) {
    for (const part of ['yubikey', 'done']) check(`${screen.name}.${part}`, 1, !screen.wait);
    return wrong;
  }
  // What leaving covers the whole screen with has no buttons, nor has the
  // sheet that says why it failed.
  if (screen.leave && (problem || from('components/LeaveQuestion').leaveCovers(screen))) return wrong;
  for (const row of screen.move?.devices ?? []) check(`${MV.device}.${hex(row.device.id)}`, 1, can(screen, MV.device) && !row.me);
  const files = screen.files;
  for (const name of names) {
    if (ELSEWHERE.has(name) || [MV.device, MV.keyCard, MV.earlierSheet, MV.earlierCard].includes(name)) continue;
    if (name === MV.retry) {
      // Trying again is offered only where it can be done.
      check(name, can(screen, name) ? 1 : 0, true);
    } else if ([AD.code, JN.code, JI.code].includes(name)) {
      // Before a code is sent only a link may bring another.
      check(name, has(screen, name) && screen.joining?.step !== V1.JoiningScreen.Step.SEND ? 1 : 0, false);
    } else if (name === FL.open) {
      // A card stands for each of the files, also while none can be pressed.
      check(name, files?.opened ? 0 : files?.came?.length ?? 0, can(screen, name));
    } else if (name === FL.sendAgain || name === FL.drop) {
      check(name, files?.opened ? 0 : (files?.going ?? []).filter((g) => g.problem).length, can(screen, name));
    } else if (name === SF.device) {
      check(name, screen.send?.devices?.length ?? 0, can(screen, name));
    } else if (TYPED.has(name)) {
      button(name, false);
    } else if (MANY.has(name)) {
      if ((nodes(name).length > 0) !== has(screen, name) || nodes(name).some((n) => n.enabled) !== can(screen, name)) {
        wrong.push(`${name} is there ${nodes(name).length} times`);
      }
    } else {
      button(name);
    }
  }
  if (screen.move) await ways(screen, m, nodes, wrong);
  m.gone();
  return wrong;
}

// The ways to give a recovery key, and the one to add an earlier key, each
// behind a button of its own.
async function ways(screen, m, nodes, wrong) {
  const able = (id) => nodes(id).map((n) => n.enabled);
  const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  const both = async (sheet, card) => {
    if (!same(able('MV.other'), [can(screen, card)])) wrong.push(`the other way can be chosen: ${!can(screen, card)}`);
    if (!can(screen, card)) return;
    await m.press('MV.other');
    if (!same(able(card), [false])) wrong.push(`${card} is not there, or goes on with nothing typed`);
    if (nodes(sheet).length > 0) wrong.push(`${sheet} is there beside the other way`);
  };
  if (has(screen, MV.keyCard)) await both(MV.keySheet, MV.keyCard);
  const earlier = able('MV.earlier');
  if (!same(earlier, has(screen, MV.earlierSheet) ? [can(screen, MV.earlierSheet)] : [])) wrong.push(`an earlier key can be added: ${earlier}`);
  if (same(earlier, [true])) {
    await m.press('MV.earlier');
    if (!same(able(MV.earlierSheet), [false])) wrong.push(`${MV.earlierSheet} is not there, or goes on with nothing typed`);
    await both(MV.earlierSheet, MV.earlierCard);
  }
}

describe('the examples of the shared screens', () => {
  for (const [file, least] of Object.entries(FILES)) {
    for (const language of ['base', 'ru']) {
      it(`${file} in ${language === 'base' ? 'English' : 'Russian'}`, async () => {
        arkui.load(language);
        const all = examples(file, V1);
        assert.ok(all.length >= least, `${file} has ${all.length} screens`);
        const names = new Set(all.flatMap((e) => e.screen.buttons.map((b) => b.name)));
        const wrong = [];
        for (const [i, example] of all.entries()) {
          for (const w of await looked(example, names)) wrong.push(`${file}-${String(i + 1).padStart(2, '0')}: ${w}`);
        }
        assert.deepStrictEqual(wrong, []);
      });
    }
  }
});
