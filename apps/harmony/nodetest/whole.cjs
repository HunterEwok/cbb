// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The whole app under Node (run.sh), for the tests that walk it as a person
// does: its one page (pages/Main.ets) as arkui.cjs draws it, its model, the
// real logic of the screens, and the core's fake engine (docs/api.md, "The
// fake engine"). Each start() is a phone of its own.
'use strict';
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const kits = require('./kits.cjs');
const arkui = require('./arkui.cjs');
const { napi, out } = require('./shim.cjs');

const ets = path.join(out, 'entry/src/main/ets');
const kept = [path.join(ets, 'api') + path.sep, path.join(ets, 'third_party') + path.sep];

const ME = '01'.repeat(16);
const MAC = '02'.repeat(16);
const OFFICE = '03'.repeat(16);
const GROUP = '7f3a 91c2 0b44 e8d1';

// The app's code loaded again, so that its one model is a new one.
function loaded() {
  for (const k of Object.keys(require.cache)) {
    if (k.startsWith(ets) && !kept.some((d) => k.startsWith(d))) delete require.cache[k];
  }
  return (file) => require(path.join(ets, `${file}.js`));
}

const started = [];

// A phone with the app on its screen. scenario is the fake engine's; the phone
// is in its group already unless that is no_group. before(phone) runs when the
// model is there and nothing began yet.
async function start(scenario, before) {
  globalThis.cbbScenario = scenario;
  napi.screensTake(new ArrayBuffer(0));
  const from = loaded();
  arkui.load('base');
  from('core/Text').setResources(arkui.manager);
  const { app } = from('model/AppModel');
  const { places } = from('model/Places');
  const { Membership } = from('core/Membership');
  const V1 = from('api/cbb').cbb.api.v1;
  from('pages/Main');
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'cbb-whole-'));
  const context = {
    resourceManager: arkui.manager, filesDir: dir, cacheDir: path.join(dir, 'cache'), tempDir: path.join(dir, 'temp'),
    applicationInfo: { name: 'tools.cbb.ark' }, abilityInfo: { bundleName: 'tools.cbb.ark', name: 'EntryAbility' },
    opened: [], openLink: async (url) => { context.opened.push(url); },
  };
  fs.mkdirSync(context.cacheDir);
  globalThis.cbbUi.context = context;
  globalThis.cbbUi.sheet = undefined;
  if (scenario !== 'no_group') Membership.of(ME, GROUP, scenario.startsWith('root')).save(dir);
  const prefs = kits.prefs();
  const phone = { app, places, from, V1, dir, context, prefs, asked: [], processes: new Map() };
  started.push(phone);
  // What goes to the engine, and the processes that run there.
  const call = napi.engineCall;
  phone.engineCall = call;
  napi.engineCall = async (e, request) => {
    const q = V1.Request.decode(new Uint8Array(request));
    const op = Object.keys(q).find((k) => !['api', 'id'].includes(k) && q[k] !== null && q[k] !== undefined);
    phone.asked.push([op, q[op]]);
    const own = phone.answers?.[op]?.(q[op]);
    if (own !== undefined) return V1.Response.encode({ id: q.id, ...await own }).finish().slice().buffer;
    const answer = await call(e, request);
    const r = V1.Response.decode(new Uint8Array(answer));
    if (r.processOpen) phone.processes.set(r.processOpen.process, true);
    return answer;
  };
  await before?.(phone);
  app.init(context, prefs);
  app.events.opens(context);
  await app.front();
  // The entry (ST8), which the person confirmed unless the test says no.
  if (!from('model/Entry').entry.locked) kits.person.asked.length = 0;
  const m = arkui.mount('Main');
  phone.m = m;
  // A step of the running process that waits for nobody.
  phone.moves = async () => {
    for (const p of phone.processes.keys()) await app.member.req({ processNext: { process: p, version: 1000, timeoutMs: 1 } }, 'the test');
    await m.settled();
  };
  // Moves the process until the drawn page has what cond says.
  phone.on = (cond, what) => phone.until(cond, what, phone.moves);
  // What the person sees, and the controls that they can press.
  phone.sees = (text) => m.root.text.includes(text);
  // Waits until the drawn page has what cond says.
  phone.until = async (cond, what, meanwhile = async () => {}) => {
    for (let i = 0; i < 200; i++) {
      await m.settled();
      if (cond()) return;
      await meanwhile();
      await new Promise((r) => kits.later(r, 5));
    }
    throw new Error(`${what ?? cond} never came; on the page: ${m.ids().join(' ')}\n${m.root.text}`);
  };
  phone.has = (id) => m.find(id) !== undefined;
  phone.can = (id) => m.find(id)?.enabled === true;
  // Presses what is there, or waits for it.
  phone.press = async (id) => {
    await phone.until(() => phone.can(id), `the button ${id}`);
    await m.press(id);
  };
  // The system's way back, as ArkUI gives it to the page on top: whether the
  // app took it.
  phone.back = async () => {
    const top = m.nodes().filter((n) => n.attrs.onBackPressed).at(-1);
    const took = top === undefined ? m.root.children[0].it.onBackPress() : top.attrs.onBackPressed[0]();
    if (!took && top !== undefined) places.stack.pop();
    await m.settled();
    return took;
  };
  // The element of the menu on the node with this id that says text.
  phone.menu = async (id, text) => {
    const items = m.find(id).attrs.bindMenu[0]();
    const item = items.find((x) => x.value === text);
    if (item === undefined) throw new Error(`${id} has no ${text}: ${items.map((x) => x.value).join(', ')}`);
    item.action();
    await m.settled();
  };
  phone.names = () => phone.asked.map((a) => a[0]);
  await m.settled();
  return phone;
}

// Ends every phone that a test started, and puts the kits back.
async function over() {
  while (started.length > 0) {
    const p = started.pop();
    p.m?.gone();
    await p.app.stopMember();
    napi.engineCall = p.engineCall;
    fs.rmSync(p.dir, { recursive: true, force: true });
  }
  kits.reset();
}

module.exports = { start, over, ME, MAC, OFFICE, GROUP };
