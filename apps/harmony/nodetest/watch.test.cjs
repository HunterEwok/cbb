// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The watch's link to its phone (wearable/src/main/ets/model/Link.ets) under
// Node, with shim.cjs standing in for the watch (run.sh): a fake Wear keeps
// what the watch sends, fake preferences what it keeps.
'use strict';
const assert = require('node:assert');
const path = require('node:path');
const { describe, it } = require('node:test');
const { out } = require('./shim.cjs');

const model = path.join(out, 'wearable/src/main/ets/model');
const { Link } = require(path.join(model, 'Link.js'));

const json = (o) => new Uint8Array(Buffer.from(JSON.stringify(o)));

function prefs(kept = {}) {
  const m = new Map(Object.entries(kept));
  return {
    m,
    getSync: (k, d) => (m.has(k) ? m.get(k) : d),
    putSync: (k, v) => m.set(k, v),
    flush: () => {},
  };
}

// A link with a fake wear; sent holds what the watch sent, decoded.
function linked(kept) {
  const link = new Link();
  const sent = [];
  const wear = {
    up: true,
    send: async (d) => {
      sent.push(JSON.parse(Buffer.from(d).toString('utf8')));
      return wear.up;
    },
    close: () => {},
  };
  link.wear = wear;
  const p = prefs(kept);
  link.init(p);
  return { link, sent, wear, p, got: (o) => link.got(json(o)) };
}

describe('watch link', () => {
  it('keeps the phone\'s state and shows it after a restart', () => {
    const l = linked();
    const state = { type: 'state', group: true, devices: [], more: 0, online: 1, total: 2, sync: true, away: 'off', events: [] };
    l.got(state);
    assert.deepStrictEqual(l.link.state, state);
    assert.strictEqual(l.link.fresh, true);
    const again = linked(Object.fromEntries(l.p.m));
    assert.deepStrictEqual(again.link.state, state);
    assert.strictEqual(linked({ watch_state: '{' }).link.state, undefined);
  });

  it('asks the phone to turn sync on and tells when it cannot', async () => {
    const l = linked();
    await l.link.ask('sync', true);
    assert.strictEqual(l.link.asking, true);
    assert.deepStrictEqual(l.sent, [{ type: 'sync', on: true }]);
    l.wear.up = false;
    await l.link.ask('away', false);
    assert.strictEqual(l.link.failed, true);
    assert.strictEqual(l.link.asking, false);
  });
});
