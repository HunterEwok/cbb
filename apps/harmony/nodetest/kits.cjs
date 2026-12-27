// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Stand-ins for the kits the phone's model uses, for the tests under Node
// (member.test.cjs, app.test.cjs): the pasteboard, the files (Node's own),
// images, hashes and random bytes (Node's crypto), HTTP, the networks, notifications and
// preferences. Each
// keeps what the code did in it and does what the test set, and goes into
// globalThis.cbbKits before shim.cjs loads the app's code. Requiring it also
// lets the tests' process end without the model's long timers.
'use strict';
const assert = require('node:assert');
const crypto = require('node:crypto');
const fs = require('node:fs');

// A copy's line goes when the copy's lifetime runs out, minutes later, and
// the root's duties come every few hours: the test process does not wait
// for such timers.
const later = globalThis.setTimeout;
globalThis.setTimeout = (f, ms, ...a) => {
  const t = later(f, ms, ...a);
  if (ms > 1000 && t.unref) t.unref();
  return t;
};
const every = globalThis.setInterval;
globalThis.setInterval = (f, ms, ...a) => {
  const t = every(f, ms, ...a);
  if (t.unref) t.unref();
  return t;
};

// The pasteboard: one record list, a share option, change listeners.
function pasteData(mime, value) {
  const records = [];
  if (mime !== undefined) records.push(mime === 'pixelMap' ? { mimeType: mime, pixelMap: value } : { mimeType: mime, plainText: value });
  let prop = { shareOption: 2 };
  return {
    records,
    getProperty: () => ({ ...prop }),
    setProperty: (p) => { prop = p; },
    getRecordCount: () => records.length,
    getRecord: (i) => records[i],
    getPrimaryText: () => (records.find((r) => r.mimeType === 'text/plain') || {}).plainText,
  };
}
const board = { data: pasteData(), listeners: [], readFails: null, writeFails: null, writes: [], clears: 0 };
const system = {
  getData: async () => { if (board.readFails) throw board.readFails; return board.data; },
  setData: async (d) => {
    if (board.writeFails) throw board.writeFails;
    board.data = d;
    board.writes.push(d);
    board.listeners.forEach((f) => f());
  },
  clearData: async () => { board.clears++; board.data = pasteData(); },
  on: (_event, f) => { board.listeners.push(f); },
};
const pasteboard = {
  ShareOption: { INAPP: 0, LOCALDEVICE: 1, CROSSDEVICE: 2 },
  MIMETYPE_TEXT_PLAIN: 'text/plain',
  MIMETYPE_PIXELMAP: 'pixelMap',
  createData: pasteData,
  getSystemPasteboard: () => system,
};

// Images: what packing gives and what a file's image measures.
const PNG = new Uint8Array([137, 80, 78, 71, 1, 2, 3]).buffer;
const images = { png: PNG, packFails: null, size: { width: 10, height: 10 }, sourceFails: null };
const image = {
  createImagePacker: () => ({
    packToData: async () => { if (images.packFails) throw images.packFails; return images.png; },
    release: () => {},
  }),
  createImageSource: (p) => {
    if (images.sourceFails) throw images.sourceFails;
    return {
      path: p,
      getImageInfo: async () => ({ size: images.size }),
      createPixelMap: async () => ({ pixels: p }),
      release: () => {},
    };
  },
};

// The files: Node's own, with HarmonyOS's open modes.
const O = fs.constants;
const fileIo = {
  OpenMode: { READ_ONLY: 0, WRITE_ONLY: 1, READ_WRITE: 2, CREATE: 0o100, TRUNC: 0o1000 },
  openSync: (p, mode = 0) => ({
    fd: fs.openSync(p, (mode & 1 ? O.O_WRONLY : 0) | (mode & 2 ? O.O_RDWR : 0) | (mode & 0o100 ? O.O_CREAT : 0) |
      (mode & 0o1000 ? O.O_TRUNC : 0), 0o600),
  }),
  statSync: (p) => fs.statSync(p),
  readSync: (fd, buf) => fs.readSync(fd, new Uint8Array(buf)),
  writeSync: (fd, data) => fs.writeSync(fd, typeof data === 'string' ? data : new Uint8Array(data)),
  readTextSync: (p) => fs.readFileSync(p, 'utf8'),
  closeSync: (f) => fs.closeSync(typeof f === 'number' ? f : f.fd),
  fsyncSync: (fd) => fs.fsyncSync(fd),
  accessSync: (p) => fs.existsSync(p),
  mkdirSync: (p, recursive) => fs.mkdirSync(p, { recursive: recursive === true }),
  rmdirSync: (p) => fs.rmSync(p, { recursive: true }),
  unlinkSync: (p) => fs.unlinkSync(p),
  renameSync: (a, b) => fs.renameSync(a, b),
  moveFileSync: (a, b) => fs.renameSync(a, b),
  // From a path, or from an open file's descriptor, as HarmonyOS takes.
  copyFileSync: (a, b) => (typeof a === 'number' ? fs.writeFileSync(b, readAll(a)) : fs.copyFileSync(a, b)),
  listFileSync: (p) => fs.readdirSync(p),
};

function readAll(fd) {
  const parts = [];
  const buf = Buffer.alloc(65536);
  let n;
  while ((n = fs.readSync(fd, buf)) > 0) parts.push(Buffer.from(buf.subarray(0, n)));
  return Buffer.concat(parts);
}

// Hashes and random bytes: Node's crypto.
const cryptoFramework = {
  createRandom: () => ({ generateRandomSync: (n) => ({ data: new Uint8Array(crypto.randomBytes(n)) }) }),
  createMd: (alg) => {
    assert.strictEqual(alg, 'SHA256');
    const h = crypto.createHash('sha256');
    return { updateSync: (b) => h.update(b.data), digestSync: () => ({ data: new Uint8Array(h.digest()) }) };
  },
};

// HTTP: each request answers what the test set for its URL's last part.
const web = { answers: {}, asked: [] };
const http = {
  RequestMethod: { GET: 'GET', POST: 'POST' },
  HttpDataType: { STRING: 0 },
  createHttp: () => ({
    request: async (url, options) => {
      web.asked.push({ url, options });
      const a = web.answers[url.substring(url.lastIndexOf('/') + 1)];
      if (a === undefined) throw new Error('no network');
      return a;
    },
    destroy: () => {},
  }),
};

// Notifications: what was published, or the failure to publish.
const notes = { posted: [], fails: null };
const notificationManager = {
  ContentType: { NOTIFICATION_CONTENT_BASIC_TEXT: 0 },
  publish: async (r) => { if (notes.fails) throw notes.fails; notes.posted.push(r.content.normal.text); },
};

// Preferences: a store in memory.
function prefs() {
  const m = new Map();
  return {
    values: m,
    flushes: 0,
    getSync: (k, d) => (m.has(k) ? m.get(k) : d),
    putSync: (k, v) => { m.set(k, v); },
    deleteSync: (k) => { m.delete(k); },
    flush: async function () { this.flushes++; },
    flushSync: function () { this.flushes++; },
  };
}

// The networks: where the phone is, what the app listens to, or why the
// system refuses it.
const net = { at: { netId: 0 }, properties: {}, heard: {}, fails: null };
const connection = {
  getDefaultNetSync: () => net.at,
  getConnectionPropertiesSync: () => net.properties,
  createNetConnection: () => ({
    register: (f) => f(net.fails === null ? undefined : net.fails),
    on: (event, f) => { net.heard[event] = f; },
  }),
};

globalThis.cbbKits = {
  ...(globalThis.cbbKits || {}),
  '@kit.BasicServicesKit': { pasteboard, deviceInfo: { osFullName: 'HarmonyOS 6.0', marketName: 'Mate', productModel: 'ALN-AL00', sdkApiVersion: 20, abiList: 'arm64-v8a' } },
  '@kit.ImageKit': { image },
  '@kit.CoreFileKit': { fileIo },
  '@kit.CryptoArchitectureKit': { cryptoFramework },
  '@kit.NetworkKit': { http, connection },
  '@kit.NotificationKit': { notificationManager },
};

// Puts every stand-in back as a test found it.
function reset() {
  board.data = pasteData();
  board.readFails = board.writeFails = null;
  board.writes = [];
  board.clears = 0;
  images.png = PNG;
  images.packFails = images.sourceFails = null;
  images.size = { width: 10, height: 10 };
  web.answers = {};
  web.asked = [];
  notes.posted = [];
  notes.fails = null;
  net.at = { netId: 0 };
  net.properties = {};
  net.heard = {};
  net.fails = null;
}

// Waits until cond holds: the model reads the group again on the engine's
// events too, and a read asked while one runs comes after it.
async function until(cond) {
  while (!cond()) await new Promise((r) => later(r, 5));
}

module.exports = { later, pasteData, board, pasteboard, images, fileIo, web, net, notes, prefs, reset, until };
