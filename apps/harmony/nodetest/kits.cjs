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
  read: async (fd, buf) => fs.readSync(fd, new Uint8Array(buf)),
  write: async (fd, data) => fs.writeSync(fd, typeof data === 'string' ? data : new Uint8Array(data)),
  copyFile: async (a, b) => (typeof a === 'number' ? fs.writeSync(b, readAll(a)) : fs.copyFileSync(a, b)),
};

function readAll(fd) {
  const parts = [];
  const buf = Buffer.alloc(65536);
  let n;
  while ((n = fs.readSync(fd, buf)) > 0) parts.push(Buffer.from(buf.subarray(0, n)));
  return Buffer.concat(parts);
}

// A file of another app has a URI of its own, file://other/PATH; the app's own
// files have file://tools.cbb.ark/PATH.
const pathOf = (uri) => (uri.startsWith('file://') ? uri.replace(/^file:\/\/[^/]*/, '') : uri);
for (const name of ['openSync', 'statSync', 'accessSync']) {
  const plain = fileIo[name];
  fileIo[name] = (p, ...a) => plain(typeof p === 'string' ? pathOf(p) : p, ...a);
}
const fileUri = {
  getUriFromPath: (p) => `file://tools.cbb.ark${p}`,
  FileUri: class { constructor(uri) { this.path = pathOf(uri); this.name = this.path.split('/').pop(); } },
};
// The system's choice of files: what the person picks, where they save, and
// what each picker was asked.
const picks = { files: [], photos: [], saves: [], asked: [] };
const picker = {
  DocumentPickerMode: { DEFAULT: 0, DOWNLOAD: 1 },
  DocumentSaveOptions: class {},
  DocumentSelectOptions: class {},
  DocumentViewPicker: class {
    async select(o) { picks.asked.push(['select', o]); return picks.files; }
    async save(o) { picks.asked.push(['save', o]); return picks.saves; }
  },
};
// The gallery: where each picture may be written, [] when the person says no.
const photoAccessHelper = {
  PhotoType: { IMAGE: 1, VIDEO: 2 },
  PhotoViewMIMETypes: { IMAGE_VIDEO_TYPE: '*/*' },
  PhotoViewPicker: class { async select(o) { picks.asked.push(['photos', o]); return { photoUris: picks.photos }; } },
  getPhotoAccessHelper: () => ({
    showAssetsCreationDialog: async (from, configs) => { picks.asked.push(['gallery', configs]); return picks.saves; },
  }),
};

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
const notes = { posted: [], fails: null, allowed: true, says: true, asked: 0, cancelled: [] };
const notificationManager = {
  ContentType: { NOTIFICATION_CONTENT_BASIC_TEXT: 0 },
  isNotificationEnabled: async () => notes.allowed,
  // The system asks the person once; a refusal holds.
  requestEnableNotification: async () => {
    notes.asked++;
    if (!notes.says) throw Object.assign(new Error('Notification disabled.'), { code: 1600004 });
    notes.allowed = true;
  },
  cancel: async (id) => { notes.cancelled.push(id); },
  publish: async (r) => { if (notes.fails) throw notes.fails; notes.posted.push(r.content.normal.text); },
};

// Huawei's Push Kit: the token it gives, or why it does not, and why it keeps one.
// going: what the deletion of a token waits for.
const pushKit = { token: 'a-token', fails: null, keeps: null, going: null, asked: 0, deleting: 0, deleted: 0 };
const pushService = {
  getToken: async () => { pushKit.asked++; if (pushKit.fails) throw pushKit.fails; return pushKit.token; },
  deleteToken: async () => { pushKit.deleting++; await pushKit.going; if (pushKit.keeps) throw pushKit.keeps; pushKit.deleted++; },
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

// The question for the person's face, finger or PIN: whether the phone has a
// PIN and a sensor, what the person answers, and the lines they were asked.
const person = { pin: true, sensor: true, answers: true, asked: [] };
// The phone's clock since its start, which tests put on.
const uptime = { now: 0 };
const UserAuthResultCode = { SUCCESS: 12500000, FAIL: 12500001, CANCELED: 12500003, TIMEOUT: 12500004, LOCKED: 12500009,
  NOT_ENROLLED: 12500010, CANCELED_FROM_WIDGET: 12500011 };
const userAuth = {
  UserAuthResultCode,
  UserAuthType: { PIN: 1, FACE: 2, FINGERPRINT: 4 },
  AuthTrustLevel: { ATL3: 30000 },
  getAvailableStatus: (type) => {
    if (type === 1 ? !person.pin : !person.sensor) throw Object.assign(new Error('no such credential'), { code: type === 1 ? 12500010 : 12500005 });
  },
  getUserAuthInstance: (_param, widget) => {
    let answer;
    return {
      on: (_event, c) => { answer = c; },
      start: () => {
        person.asked.push(widget.title);
        setImmediate(() => answer.onResult(person.answers ? { result: UserAuthResultCode.SUCCESS, token: new Uint8Array([1]) } :
          { result: UserAuthResultCode.CANCELED }));
      },
    };
  },
};

globalThis.cbbKits = {
  ...(globalThis.cbbKits || {}),
  '@kit.BasicServicesKit': { systemDateTime: { TimeType: { STARTUP: 0 }, getUptime: () => uptime.now }, pasteboard, deviceInfo: { osFullName: 'HarmonyOS 6.0', marketName: 'Mate', productModel: 'ALN-AL00', sdkApiVersion: 20, abiList: 'arm64-v8a' } },
  '@kit.ImageKit': { image },
  '@kit.CoreFileKit': { fileIo, fileUri, picker },
  '@kit.MediaLibraryKit': { photoAccessHelper },
  '@kit.CryptoArchitectureKit': { cryptoFramework },
  '@kit.NetworkKit': { http, connection },
  '@kit.NotificationKit': { notificationManager },
  '@kit.PushKit': { pushService },
  '@kit.UserAuthenticationKit': { userAuth },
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
  Object.assign(notes, { posted: [], fails: null, allowed: true, says: true, asked: 0, cancelled: [] });
  Object.assign(pushKit, { token: 'a-token', fails: null, keeps: null, going: null, asked: 0, deleting: 0, deleted: 0 });
  net.at = { netId: 0 };
  net.properties = {};
  net.heard = {};
  net.fails = null;
  Object.assign(picks, { files: [], photos: [], saves: [], asked: [] });
  uptime.now = 0;
  Object.assign(person, { pin: true, sensor: true, answers: true, asked: [] });
}

// Waits until cond holds: the model reads the group again on the engine's
// events too, and a read asked while one runs comes after it.
async function until(cond) {
  for (let i = 0; !await cond(); i++) {
    if (i === 800) throw new Error(`never came: ${cond}`);
    await new Promise((r) => later(r, 5));
  }
}

module.exports = { later, pasteData, board, pasteboard, images, fileIo, web, net, notes, person, picks, prefs, pushKit, reset, until, uptime };
