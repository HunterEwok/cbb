// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone and its group through the app API's engine inside the app
// (docs/api.md, "The engine inside the app"; core/Engine.ets), with the
// member key in HUKS. The engine dials the members it finds; the phone puts
// what they send into the pasteboard, and sends what the user copied when
// the user taps the paste button: HarmonyOS lets an app read the pasteboard
// only then, without the restricted READ_PASTEBOARD permission. Pairing,
// joining, invitations, a new group and a change of root are the engine's
// processes, whose states come as its events.

import { pasteboard } from '@kit.BasicServicesKit';
import { http } from '@kit.NetworkKit';
import { cryptoFramework } from '@kit.CryptoArchitectureKit';
import { fileIo } from '@kit.CoreFileKit';
import { image } from '@kit.ImageKit';
import { util } from '@kit.ArkTS';
import { cbb } from '../api/cbb';
import { Result } from '../core/Core';
import { fromBase64, shortLine } from '../core/Bytes';
import { Engine, failureOf, hex, unhex } from '../core/Engine';
import { Errors, Failure } from '../core/Errors';
import { OS, osVersion } from '../core/Phone';
import { t } from '../core/Text';
import { drop, ensure, folderKey } from '../core/Keys';

// The most bytes the phone fetches of a copy, or sends of shared files.
const MAX_FETCH_BYTES: number = 200 * 1024 * 1024;
export const MAX_SEND_BYTES: number = 50 * 1024 * 1024;
// How often what the engine sends no event for is read again: how sync away
// from home stands.
const POLL_MS: number = 3000;
export const IMAGE_TYPES: string[] = ['image/png', 'image/jpeg', 'image/gif'];

// The most pixels of a received image that the app decodes for the
// pasteboard, as the computers bound it: 8 bytes a pixel make 384 MiB.
export const MAX_IMAGE_PIXELS: number = 48 * 1024 * 1024;

// Whether an image of width by height, as its header gives them, may be
// decoded: a small file of very many pixels stays a file.
export function imageFits(width: number, height: number): boolean {
  return Number.isInteger(width) && Number.isInteger(height) && width > 0 && height > 0 &&
    width * height <= MAX_IMAGE_PIXELS;
}
// The member port, the computers' (docs/protocol.md, "Ports").
const MEMBER_PORT: number = 8764;

// A device of the group, as the pages read it.
export interface Device {
  id: string;
  name: string;
  // phone, watch, or member for a computer or a small device.
  role?: string;
  os?: string;
  admin?: boolean;
  root?: boolean;
  frozen?: boolean;
  online?: boolean;
  // Online through a connected computer that reaches it, not connected here.
  through?: boolean;
  self?: boolean;
  listed?: boolean;
  caps?: string[];
  // "shared" or "own" for a device whose sync an admin turns, else "".
  mode?: string;
  version?: string;
  os_version?: string;
  mac?: string;
  // An admin muted it, as its standing says.
  muted?: boolean;
  // Where its keys are, as the group's records say: "file", "hardware" or
  // "proven"; "" when unknown.
  keys?: string;
  // A hub of the group, as this phone knows.
  hub?: boolean;
  // What this phone may do to it now, as the engine says (Device.actions):
  // "make_hub", "stop_hub" and the rest.
  may?: string[];
}

// Why the phone does not sync (docs/apps.md "Why it does not sync"), the
// reason that stops the most first; the devices by their names.
export interface Why {
  code: string;
  level?: string; // stop, warn or info
  until_ms?: number;
  device?: string;
  devices?: string[];
  value?: string;
  detail?: string;
}

// A notice about the group (docs/apps.md, "Notices"): its kind, its
// arguments, and whether the person may hide it.
export interface Notice {
  id: string;
  kind: string;
  args?: Record<string, string>;
  dismissable?: boolean;
}

// A tile of the engine's view (docs/apps.md, "What the member shows").
export interface ViewCollection {
  id: string;
  name: string;
  devices: Device[];
}

export interface ViewTile {
  device?: Device;
  collection?: ViewCollection;
}

// The device tiles as the engine keeps them: in the user's order with this
// device among them, how many of the others are online, and whether the
// user changed the order.
export interface View {
  tiles: ViewTile[];
  online?: number;
  others?: number;
  custom?: boolean;
}

// The mirror of Google's revocation list of Android attestations, signed
// with the project's release keys (docs/protocol.md, section 17).
const ATTEST_MIRROR: string = 'https://cbb.tools/attest/';
const ATTEST_EVERY_MS: number = 24 * 3600 * 1000;
// A signed file of the mirror is far smaller.
const ATTEST_MAX: number = 2 * 1024 * 1024;

// How long a copy and a secret live when the group does not say (D-129).
const DEFAULT_TTL_MS = 300000;
const DEFAULT_SECRET_TTL_MS = 60000;

// What a process's states go to, until it ends.
type ProcessFollower = (s: cbb.api.v1.ProcessState) => void;

function has<T>(x: T | null | undefined): boolean {
  return x !== null && x !== undefined;
}

// A device of the engine as the pages read it.
export function deviceOf(d: cbb.api.v1.IDevice): Device {
  const kind = d.kind ?? cbb.api.v1.DeviceKind.DEVICE_KIND_UNSPECIFIED;
  const display = d.displayName ?? '';
  return {
    id: hex(d.id), name: display.length > 0 ? display : d.name ?? '',
    role: kind === cbb.api.v1.DeviceKind.PHONE ? 'phone' : kind === cbb.api.v1.DeviceKind.WATCH ? 'watch' : 'member',
    os: d.os ?? '', admin: d.admin === true, root: d.root === true, frozen: d.frozen === true,
    online: d.online === true, through: d.throughHub === true, self: d.self === true, listed: d.unlisted !== true, caps: d.caps ?? [],
    mode: d.mode ?? '', version: d.version ?? '', os_version: d.osVersion ?? '', mac: d.mac ?? '',
    muted: d.standing?.muted === true, keys: keysOf(d.key), hub: (d.hubRank ?? 0) > 0, may: d.actions ?? []
  };
}

// Where a device's keys are, as Device.keys names it.
function keysOf(k: cbb.api.v1.KeyLevel | null | undefined): string {
  switch (k) {
    case cbb.api.v1.KeyLevel.KEY_FILES:
      return 'file';
    case cbb.api.v1.KeyLevel.KEY_HARDWARE:
      return 'hardware';
    case cbb.api.v1.KeyLevel.KEY_PROVEN:
      return 'proven';
    default:
      return '';
  }
}

// The key level as the pages name it.
export function levelName(l: cbb.api.v1.KeyLevel | null | undefined): string {
  if (l === cbb.api.v1.KeyLevel.KEY_PROVEN) {
    return 'proven';
  }
  return l === cbb.api.v1.KeyLevel.KEY_FILES ? 'files' : 'hardware';
}

export function levelOf(name: string): cbb.api.v1.KeyLevel {
  if (name === 'proven') {
    return cbb.api.v1.KeyLevel.KEY_PROVEN;
  }
  return name === 'files' ? cbb.api.v1.KeyLevel.KEY_FILES : cbb.api.v1.KeyLevel.KEY_HARDWARE;
}

// What a leave did: why it failed, the other devices the main device's
// leave removes first (when it was refused for them), and the devices it
// removed that were not connected.
export class Left {
  failure: Failure | undefined = undefined;
  others: string[] = [];
  missed: string[] = [];
}

@ObservedV2
export class Member {
  // The engine runs a group.
  @Trace running: boolean = false;
  // The names of the devices connected now.
  @Trace peers: string[] = [];
  // The connected devices an admin muted.
  @Trace mutedPeers: string[] = [];
  @Trace devices: Device[] = [];
  @Trace why: Why[] = [];
  // The notices about the group, on Home.
  @Trace notices: Notice[] = [];
  // The change of root the engine told of last, by the devices' names,
  // until the person saw it; empty when there is none.
  @Trace rootChangedFrom: string = '';
  @Trace rootChangedTo: string = '';
  // The group removed this phone: its records, once it has some, no
  // longer list it. The app then leaves the group by itself (D-141); Home
  // offers Leave only when that failed.
  @Trace removed: boolean = false;
  // Two reads in a row saw this phone removed: one is not enough to delete
  // its keys, as a list read in the middle of a change could lack it for a
  // moment. Main leaves the group when it turns true.
  @Trace leaveDue: boolean = false;
  private removedReads: number = 0;
  // The group's key level (proven, hardware or files), as its records set it.
  @Trace keyLevel: string = 'hardware';
  // The devices that offered this phone an admin key at pairing and are no
  // admins yet: the root may make them admins.
  @Trace offersAdmin: string[] = [];
  // How long a copy and a secret live, in milliseconds (D-129).
  @Trace ttlMs: number = DEFAULT_TTL_MS;
  @Trace secretTtlMs: number = DEFAULT_SECRET_TTL_MS;
  // The tiles; viewed is false until the engine gave them.
  @Trace view: View = { tiles: [] };
  @Trace viewed: boolean = false;
  // What the pasteboard got or sent last, shortened, for the main page.
  @Trace last: string = '';
  // The last copy that came from another device (D-128): its ID, the
  // device's name and its text, empty for a secret, for the main page's
  // line with Copy; lastId is empty when there is none to show.
  @Trace lastId: string = '';
  @Trace lastFrom: string = '';
  @Trace lastText: string = '';
  @Trace error: string = '';
  // Sync turned off (design.md, "Sync on and off"), until pausedUntil
  // (ms since the epoch) or, when 0, until the user turns it on.
  @Trace paused: boolean = false;
  @Trace pausedUntil: number = 0;
  // An admin muted the phone, until mutedUntil or, when 0, until unmuted.
  @Trace muted: boolean = false;
  @Trace mutedUntil: number = 0;
  // Images or files of the group's copy are coming to the phone.
  @Trace fetching: boolean = false;
  // The folder the last received files are in, for the main page's Save.
  @Trace received: string = '';
  // Sync over the internet: on, where it stands ("off", "waiting", "home",
  // "connecting", "connected"), the hub's name and what went wrong last.
  @Trace awayOn: boolean = false;
  @Trace awayStatus: string = 'off';
  @Trace awayHub: string = '';
  @Trace awayError: string = '';
  // The blind relay the phone meets the group at, "" for none, and whether
  // the link is up.
  @Trace relayAt: string = '';
  // On the root phone, the group's server credentials expired: its relay
  // and its hubs' forwarders take nobody until the root key renews them.
  @Trace periodOverdue: boolean = false;
  @Trace relayConnected: boolean = false;
  @Trace relayOnline: number = 0;
  @Trace relayError: string = '';
  // The root's next period of the server credentials waits for the user.
  @Trace periodDue: boolean = false;
  // This phone's device ID in hex, the group's ID and its role (root,
  // admin or member), once the engine runs a group.
  @Trace me: string = '';
  @Trace group: string = '';
  @Trace role: string = '';

  // The images or files of a copy are in folder.
  onSaved: (folder: string, count: number) => void = () => {};
  // The devices changed, for the notifications.
  onDevices: (devices: Device[]) => void = () => {};
  // The engine runs a group now (made, joined or kept from before), or its
  // role in it changed.
  onGroup: () => void = () => {};
  // Something in the engine broke (docs/api.md, "Errors and logs"): details
  // say what and where. The engine starts its member again by itself; the
  // app shows it.
  onPanic: (details: string) => void = () => {};

  private engine: Engine | null = null;
  private opening: boolean = false;
  private deviceKey: Uint8Array = new Uint8Array(0);
  private groupKey: Uint8Array = new Uint8Array(0);
  private processes: Map<string, ProcessFollower> = new Map<string, ProcessFollower>();
  // The last state of a process nobody follows yet: its events may come
  // before the answer that opened it.
  private early: Map<string, cbb.api.v1.ProcessState> = new Map<string, cbb.api.v1.ProcessState>();
  // The member port is open (listen), for a pairing window.
  private listening: boolean = false;
  private timer: number = -1;
  private dir: string = '';
  private awayFailure: string = '';
  private periodDueAway: boolean = false;
  // Bumped by every change of the pasteboard, so that a secret leaves it
  // only when nothing replaced it.
  private boardChanges: number = 0;
  private watching: boolean = false;
  // Whether the app is on the screen: only then does the phone write the
  // group's copies (D-128).
  private foreground: boolean = false;
  // boardChanges as the app last saw the pasteboard, -1 when it does not
  // know; and the key of what it held then.
  private seenChanges: number = -1;
  private seenKey: string = '';
  // A refresh asked while one runs runs once more after it.
  private refreshing: boolean = false;
  private refreshAgain: boolean = false;
  // A made-up group shows (showcase): no engine opens, and the switches
  // turn only what shows.
  private showing: boolean = false;

  // Whether the engine is open, with or without a group.
  isOpen(): boolean {
    return this.engine !== null;
  }

  // Opens the engine on the app's folder dir as the phone named name; a
  // second call while it is open or opening does nothing. The engine runs
  // the group kept there, if any.
  async open(dir: string, name: string): Promise<void> {
    if (this.engine !== null || this.opening || this.showing) {
      return;
    }
    this.opening = true;
    try {
      await this.begin(dir, name);
    } finally {
      this.opening = false;
    }
  }

  // The key that wraps the folder's local key, kept in the folder sealed by
  // HUKS (the file folder-key), so the files alone open nothing. Empty
  // when HUKS cannot open it now: the engine then opens nothing a key wrapped,
  // and a key is never made over one that did not open.
  private async folderKey(dir: string): Promise<Uint8Array> {
    const kept = await folderKey(`${dir}/folder-key`);
    if (kept.ok === undefined) {
      Errors.log(`the folder's key: ${(kept.failure as Failure).message} | ${(kept.failure as Failure).details}`);
      return new Uint8Array(0);
    }
    return new Uint8Array(fromBase64(kept.ok.key));
  }

  private async begin(dir: string, name: string): Promise<void> {
    this.dir = dir;
    // Nothing reaches the files received before the app started: they go.
    this.dropReceived();
    const key = await ensure('member');
    if (key.ok === undefined) {
      this.error = Errors.shown(key.failure as Failure);
      return;
    }
    this.deviceKey = new Uint8Array(fromBase64(key.ok.public));
    const config: cbb.api.v1.IEngineConfig = {
      dir: dir, name: name, os: OS, osVersion: osVersion(), version: AppStorage.get<string>('version') ?? '',
      errors: Errors.showDetails() ? cbb.api.v1.ErrorMode.DEBUG : cbb.api.v1.ErrorMode.RELEASE,
      deviceKey: this.deviceKey, host: ['recovery.card'], noMdns: false, folderKey: await this.folderKey(dir)
    };
    const opened = await Engine.open(config, this.deviceKey, new Uint8Array(0), {
      event: (e: cbb.api.v1.Event) => this.event(e),
      log: (line: string) => this.logged(line)
    });
    if (opened.ok === undefined) {
      this.error = Errors.shown(opened.failure as Failure);
      return;
    }
    this.engine = opened.ok;
    this.error = '';
    this.watchBoard();
    const hello = await this.req({ engineHello: { app: OS, appVersion: AppStorage.get<string>('version') ?? '' } },
      'engine: hello');
    if (hello.ok === undefined) {
      this.error = Errors.shown(hello.failure as Failure);
      return;
    }
    Errors.log(`engine: open, in a group: ${hello.ok.engineHello?.inGroup === true}`);
    if (hello.ok.engineHello?.inGroup === true) {
      await this.joined();
    }
  }

  // The engine runs a group now: the phone reads it, hands the engine the
  // group's key it holds, and keeps the group's state up to date.
  private async joined(): Promise<void> {
    this.running = true;
    await this.refresh();
    await this.handGroupKey();
    if (this.timer < 0) {
      this.timer = setInterval(() => {
        this.poll();
      }, POLL_MS);
    }
    await this.pollAway();
    this.onGroup();
  }

  // Stops the engine: its group stays in the app's files for the next open.
  async stop(): Promise<void> {
    const e = this.engine;
    if (e === null) {
      return;
    }
    this.engine = null;
    this.listening = false;
    clearInterval(this.timer);
    this.timer = -1;
    this.processes.clear();
    this.early.clear();
    await e.close();
    this.clear();
    Errors.log('engine: stopped');
  }

  private clear(): void {
    this.running = false;
    this.peers = [];
    this.mutedPeers = [];
    this.notices = [];
    this.removed = false;
    this.leaveDue = false;
    this.removedReads = 0;
    this.devices = [];
    this.why = [];
    this.view = { tiles: [] };
    this.viewed = false;
    this.paused = false;
    this.muted = false;
    this.fetching = false;
    this.me = '';
    this.group = '';
    this.role = '';
    this.readAway(undefined);
    this.periodDue = false;
  }

  // Takes this phone out of its group (D-83): the engine stops and deletes
  // the group's files. The main device leaves alone, or with removingAll by
  // removing every other device first, a watch too, signed with the group's
  // key; the engine refuses it otherwise and names the others (others).
  // missed: the devices removed that were not connected.
  async leave(removingAll: boolean): Promise<Left> {
    const out = new Left();
    if (!this.running) {
      return out;
    }
    const r = await this.req({ groupLeave: { removeAll: removingAll } }, 'group: leave');
    if (r.failure !== undefined) {
      if (r.failure.code === 'group/root_leaves' && !removingAll) {
        out.others = r.failure.engineDetails.split('\n').filter((n: string) => n.length > 0);
      }
      out.failure = r.failure;
      return out;
    }
    const left = r.ok?.groupLeave;
    const reached = left?.reached ?? [];
    out.missed = (left?.removed ?? []).filter((n: string) => !reached.includes(n));
    await this.stop();
    return out;
  }

  // Sends request to the engine for what: the answer, or the failure.
  async req(request: cbb.api.v1.IRequest, what: string): Promise<Result<cbb.api.v1.Response>> {
    const e = this.engine;
    if (e === null) {
      return Result.failed<cbb.api.v1.Response>(new Failure(t('error_not_running'), `${what}: no engine`));
    }
    return e.call(request, what);
  }

  // An admin's change for what, which the group's key signs after the
  // user's consent; the group's state is read again after it.
  async manage(request: cbb.api.v1.IRequest, what: string): Promise<Result<cbb.api.v1.Response>> {
    const r = await this.req(request, what);
    await this.refresh();
    return r;
  }

  // Opens the member port at home, which a pairing window needs: the
  // computers' port when it is free, else any.
  async listen(): Promise<Failure | undefined> {
    if (this.listening) {
      return undefined;
    }
    let r = await this.req({ hostListen: { port: MEMBER_PORT } }, 'listen');
    if (r.ok === undefined) {
      Errors.log(`listen: port ${MEMBER_PORT}: ${(r.failure as Failure).details}`);
      r = await this.req({ hostListen: { port: 0 } }, 'listen');
    }
    if (r.ok === undefined) {
      return r.failure;
    }
    this.listening = true;
    return undefined;
  }

  // Opens a process (docs/api.md, "Processes"); its states go to follow,
  // the first one too, until it ends or close(). Answers its name.
  async openProcess(open: cbb.api.v1.IProcessOpen, what: string, follow: ProcessFollower): Promise<Result<string>> {
    const r = await this.req({ processOpen: open }, what);
    if (r.ok === undefined) {
      return Result.failed<string>(r.failure as Failure);
    }
    const o = r.ok.processOpen;
    const name = o?.process ?? '';
    if (o === null || o === undefined || name.length === 0) {
      return Result.failed<string>(new Failure(t('error_broken'), `${what}: no process`));
    }
    this.processes.set(name, follow);
    let first = o.state as cbb.api.v1.ProcessState | null | undefined;
    const came = this.early.get(name);
    this.early.delete(name);
    if (came !== undefined && (!has(first) || (came.version ?? 0) > (first?.version ?? 0))) {
      first = came;
    }
    if (first !== null && first !== undefined) {
      this.deliver(name, first);
    }
    return Result.of<string>(name);
  }

  // The person's answer to a process's state.
  async answer(p: cbb.api.v1.IProcessAnswer, what: string): Promise<Failure | undefined> {
    return (await this.req({ processAnswer: p }, what)).failure;
  }

  // Lets go of a process: it is cancelled if it still runs.
  async closeProcess(name: string): Promise<void> {
    if (name.length === 0) {
      return;
    }
    this.processes.delete(name);
    await this.req({ processClose: { process: name } }, 'process: close');
  }

  private deliver(name: string, s: cbb.api.v1.ProcessState): void {
    const f = this.processes.get(name);
    if (f === undefined) {
      this.early.set(name, s);
      // Only the last few of processes nobody follows are kept.
      if (this.early.size > 8) {
        const oldest = this.early.keys().next().value as string;
        this.early.delete(oldest);
      }
      return;
    }
    if (has(s.done) || has(s.closed) || (has(s.failed) && s.failed?.retry !== true)) {
      this.processes.delete(name);
    }
    if (has(s.done)) {
      // A join or a new group that ended: the engine runs the group now.
      this.checkGroup();
    }
    f(s);
  }

  // After a process: a group the engine runs now starts here, or is read
  // again.
  async checkGroup(): Promise<void> {
    if (this.running) {
      await this.refresh();
      return;
    }
    const s = await this.req({ engineStatus: {} }, 'engine: status');
    if (s.ok !== undefined && (s.ok.engineStatus?.group ?? '').length > 0) {
      await this.joined();
    }
  }

  // Hands the engine the group's key this phone holds by its role: the
  // admin key in HUKS on the root, an admin and a member, whose key the
  // engine offers to the root so that the root can make the phone an admin
  // (D-141). The offer's proof is signed once a key, behind the user's
  // face, fingerprint or PIN; a key the root took back gives way to a new
  // one.
  private async handGroupKey(renewed: boolean = false): Promise<void> {
    let key = new Uint8Array(0);
    if (this.role.length > 0) {
      const k = await ensure('admin');
      if (k.ok === undefined) {
        Errors.log(`engine: the group's key: ${(k.failure as Failure).details}`);
        return;
      }
      key = new Uint8Array(fromBase64(k.ok.public));
    }
    const f = await this.setGroupKey(key, this.role === 'member');
    if (f?.code === 'admin/taken_back' && !renewed) {
      Errors.log('engine: the group\'s root took the admin key back: making a new one');
      const d = await drop('admin');
      if (d.failure !== undefined) {
        Errors.log(`engine: the group's key: ${(d.failure as Failure).details}`);
        return;
      }
      await this.handGroupKey(true);
    } else if (f !== undefined && f.code !== 'admin/locked') {
      Errors.log(`engine: the group's key: ${f.details}`);
    }
  }

  // The key the engine signs the group's changes with from now on, a new
  // root key for a new group or a change of root; empty for none. With
  // offer, the engine offers it to the root as this phone's admin key.
  async setGroupKey(key: Uint8Array, offer: boolean = false): Promise<Failure | undefined> {
    const e = this.engine;
    if (e === null) {
      return new Failure(t('error_not_running'), 'engine: the group\'s key: no engine');
    }
    this.groupKey = key;
    e.keys(this.deviceKey, key);
    return (await this.req({ hostGroupKey: { key: key, offer: offer } }, 'engine: the group\'s key')).failure;
  }

  // The one button (docs/design.md, "The one button", D-128): reads the
  // pasteboard and swaps it with the group's copy. What it holds goes to the
  // group, unless it is the group's copy or what this phone sent or took
  // last, and the group's copy comes into the pasteboard; an empty
  // pasteboard only takes. Called from the paste button's tap, the one
  // moment HarmonyOS lets the app read it, and from a quick sync (quiet: a
  // pasteboard the app may not read is no error then). The text goes as a
  // secret when the copying app kept it on this device, or with secret
  // (the shortcut Send as a secret). Answers whether it sent.
  async sendPasteboard(quiet?: boolean, secret?: boolean): Promise<boolean> {
    if (!this.running || this.muted) {
      return false;
    }
    let png: ArrayBuffer | undefined = undefined;
    let key = '';
    // The copying app kept the copy on this device (a share option other
    // than cross-device, as password managers set): it goes as a secret.
    let concealed = false;
    // What the app itself wrote is still there: not read back, and it
    // never goes out again (docs/design.md, "The one button").
    const own = this.watching && this.seenChanges === this.boardChanges && this.seenKey.length > 0;
    if (own) {
      key = this.seenKey;
    } else {
      let data: pasteboard.PasteData;
      try {
        data = await pasteboard.getSystemPasteboard().getData();
      } catch (e) {
        const f = Errors.unexpected(t('error_pasteboard'), e as Object);
        if (quiet === true) {
          Errors.log(`clip: the pasteboard: ${f.details}`);
        } else {
          this.error = Errors.shown(f);
        }
        return false;
      }
      concealed = data.getProperty().shareOption !== pasteboard.ShareOption.CROSSDEVICE;
      let pixels: image.PixelMap | undefined = undefined;
      const types: string[] = [];
      for (let i = 0; i < data.getRecordCount(); i++) {
        const record = data.getRecord(i);
        types.push(record.mimeType);
        if (pixels === undefined && record.mimeType === pasteboard.MIMETYPE_PIXELMAP && record.pixelMap !== undefined) {
          pixels = record.pixelMap;
        }
      }
      if (pixels !== undefined) {
        png = await this.packed(pixels);
        if (png === undefined) {
          return false;
        }
        key = Member.imageKey(png);
      } else {
        key = data.getPrimaryText() ?? '';
      }
      // Something the button does not send (files, or another type) stays
      // as it is, rather than the group's copy going over it.
      if (key.length === 0 && types.length > 0) {
        const f = new Failure(t('error_clipboard_unreadable'), `clip: the pasteboard holds ${types.join(', ')}`);
        if (quiet === true) {
          Errors.log(f.details);
        } else {
          this.error = Errors.shown(f);
        }
        return false;
      }
    }
    this.seen(this.boardChanges, key);
    const swap = await this.req({ clipButton: { board: key } }, 'clip: button');
    if (swap.ok === undefined) {
      this.error = Errors.shown(swap.failure as Failure);
      return false;
    }
    const s = swap.ok.clipButton;
    let sent = false;
    if (s?.sends === true && !own) {
      sent = png !== undefined ? await this.sendImage(png) : await this.sendText(key, secret === true || concealed);
    }
    if (s !== null && s !== undefined && has(s.copy)) {
      await this.takeCopy(s.copy as cbb.api.v1.ICopy);
    }
    return sent;
  }

  // Sends a text the pasteboard held to the group, as a secret or not.
  private async sendText(text: string, secret: boolean): Promise<boolean> {
    const sent = await this.req({ clipSend: { text: text, secret: secret } }, 'clip: send');
    if (sent.ok === undefined) {
      this.error = Errors.shown(sent.failure as Failure);
      return false;
    }
    this.error = '';
    this.setLast(text, secret);
    return true;
  }

  // The app came to the screen (on) or left it. Coming to it is an opening
  // (D-128), which swaps nothing: the phone takes the group's copy when the
  // pasteboard is as the app last saw it. HarmonyOS lets the app read the
  // pasteboard only on the paste button's tap, so one changed since stays
  // as it is, for the button to send.
  setForeground(on: boolean): void {
    const opening = on && !this.foreground;
    this.foreground = on;
    if (this.engine !== null) {
      this.req(on ? { hostResume: {} } : { hostPause: {} }, on ? 'engine: resume' : 'engine: pause');
    }
    if (opening) {
      this.opened();
    }
  }

  private async opened(): Promise<void> {
    if (!this.running || this.paused || !this.watching || this.seenChanges !== this.boardChanges) {
      return;
    }
    const a = await this.req({ clipOpened: { board: this.seenKey, changed: false } }, 'clip: opened');
    if (a.ok === undefined) {
      Errors.log(`clip: opening: ${(a.failure as Failure).details}`);
      return;
    }
    const c = a.ok.clipButton?.copy;
    if (c !== null && c !== undefined) {
      await this.takeCopy(c);
    }
  }

  // Puts a copy of the group into the pasteboard, as the button or the
  // opening took it: a text, or images and files fetched; then the engine
  // knows the phone took it.
  private async takeCopy(copy: cbb.api.v1.ICopy): Promise<void> {
    const kind = copy.kind ?? cbb.api.v1.CopyKind.COPY_KIND_UNSPECIFIED;
    if (kind === cbb.api.v1.CopyKind.MEDIA || kind === cbb.api.v1.CopyKind.FILES) {
      await this.take(copy);
      return;
    }
    const text = copy.text ?? '';
    if (text.length === 0) {
      return;
    }
    const secret = kind === cbb.api.v1.CopyKind.SECRET;
    this.write(text, secret, secret ? ttlOf(copy, this.secretTtlMs) : 0);
    await this.took(copy);
    this.dismissReceived();
  }

  private async took(copy: cbb.api.v1.ICopy): Promise<void> {
    const r = await this.req({ clipTook: { copy: copy.id } }, 'clip: took');
    if (r.failure !== undefined) {
      Errors.log(`clip: took: ${r.failure.details}`);
    }
  }

  // Notes the pasteboard as the app saw it: its change count and key.
  private seen(changes: number, key: string): void {
    this.seenChanges = changes;
    this.seenKey = key;
  }

  // A copy from another device, for the main page's last received line.
  private cameIn(copy: cbb.api.v1.ICopy): void {
    const origin = hex(copy.origin?.id);
    if (origin.length === 0 || origin === this.me) {
      return;
    }
    const kind = copy.kind ?? cbb.api.v1.CopyKind.COPY_KIND_UNSPECIFIED;
    const id = hex(copy.id);
    const named = copy.origin?.name ?? '';
    this.lastId = id;
    this.lastFrom = named.length > 0 ? named : this.nameOf(origin);
    this.lastText = kind === cbb.api.v1.CopyKind.TEXT ? copy.text ?? '' : '';
    // The line goes when the copy's lifetime runs out (D-129).
    const secret = kind === cbb.api.v1.CopyKind.SECRET || kind === cbb.api.v1.CopyKind.SECRET_HIDDEN;
    const ttl = ttlOf(copy, secret ? this.secretTtlMs : this.ttlMs);
    setTimeout(() => {
      if (this.lastId === id) {
        this.dismissReceived();
      }
    }, Math.min(ttl, 24 * 3600 * 1000));
  }

  // Copy on the last received line: the group's copy into the pasteboard,
  // if it is still the group's latest.
  async copyReceived(): Promise<void> {
    const id = this.lastId;
    this.dismissReceived();
    const a = await this.req({ clipOpened: { board: '', changed: false } }, 'clip: opened');
    if (a.ok === undefined) {
      this.error = Errors.shown(a.failure as Failure);
      return;
    }
    const c = a.ok.clipButton?.copy;
    if (c !== null && c !== undefined && hex(c.id) === id) {
      await this.takeCopy(c);
    }
  }

  private dismissReceived(): void {
    this.lastId = '';
    this.lastFrom = '';
    this.lastText = '';
  }

  // Makes the group's copy of files (paths in the app's sandbox), up to
  // MAX_SEND_BYTES together; a lone image goes as clipboard data. It
  // answers the copy's ID in hex, or the failure to show.
  private async copyFiles(files: string[], types: string[]): Promise<Result<string>> {
    const parts = partsOf(files, types);
    if (parts instanceof Failure) {
      return Result.failed<string>(parts);
    }
    const sent = await this.req({ clipSendMedia: { parts: parts } }, 'clip: send media');
    if (sent.ok === undefined) {
      return Result.failed<string>(sent.failure as Failure);
    }
    return Result.of<string>(hex(sent.ok.clipSendMedia?.copy?.id));
  }

  // Sends to the group what was dropped beside a big screen's tiles, or
  // what Share left for the app (Share.ets), as the Share menu would: files
  // from the app's cache, or a text, as a secret when the user chose Send as
  // a secret. Answers whether it sent.
  async sendDropped(text: string, files: string[], types: string[], secret?: boolean): Promise<boolean> {
    if (!this.running || this.muted) {
      return false;
    }
    if (files.length > 0) {
      const made = await this.copyFiles(files, types);
      if (made.ok === undefined) {
        this.error = Errors.shown(made.failure as Failure);
        return false;
      }
      Errors.log(`clip: sent ${files.length} files`);
      this.error = '';
      return true;
    }
    if (text.length === 0) {
      return false;
    }
    if (!(await this.sendText(text, secret === true))) {
      return false;
    }
    Errors.log(secret === true ? 'clip: sent a text as a secret' : 'clip: sent a text');
    return true;
  }

  // The group's copy of the files the user picked to paste on another
  // device, which the paste command names: its ID in hex.
  async copyForPaste(files: string[], types: string[]): Promise<Result<string>> {
    if (!this.running) {
      return Result.failed<string>(new Failure(t('error_not_running'), 'paste: no group'));
    }
    return this.copyFiles(files, types);
  }

  // Keeps the group's copies out of the pasteboard for minutes (0 for
  // until resume), or takes them again; the phone's own still go out.
  async pause(minutes: number): Promise<void> {
    if (this.showing) {
      this.paused = true;
      return;
    }
    const a = await this.req({ clipSync: { on: false, forMs: minutes * 60000 } }, 'clip: sync off');
    if (a.ok === undefined) {
      this.error = Errors.shown(a.failure as Failure);
      return;
    }
    Errors.log(minutes > 0 ? `clip: sync is off for ${minutes} min` : 'clip: sync is off until turned on');
    this.readStanding(a.ok.standing);
  }

  async resume(): Promise<void> {
    if (this.showing) {
      this.paused = false;
      return;
    }
    const a = await this.req({ clipSync: { on: true } }, 'clip: sync on');
    if (a.ok === undefined) {
      this.error = Errors.shown(a.failure as Failure);
      return;
    }
    Errors.log('clip: sync is on');
    this.readStanding(a.ok.standing);
  }

  // Turns sync over the internet on, with new tunnel keys that the hellos offer
  // the group's hubs, or off, forgetting them; on is the person's consent to
  // reach a server outside home.
  async setAway(on: boolean): Promise<void> {
    if (this.showing) {
      this.awayOn = on;
      this.awayStatus = on ? 'home' : 'off';
      return;
    }
    const a = await this.req({ awaySet: { on: on, consent: on } }, 'away: set');
    if (a.ok === undefined) {
      this.error = Errors.shown(a.failure as Failure);
      await this.pollAway();
      return;
    }
    Errors.log(on ? 'away: sync over the internet is on' : 'away: sync over the internet is off');
    this.readAway(a.ok.away);
  }

  // Shows a made-up group as this phone's, the group's root: me and group
  // in hex, the devices this phone first, each its own tile; the hub, the
  // device that syncs this phone over the internet, is at home.
  showcase(me: string, group: string, devices: Device[], hub: string): void {
    this.showing = true;
    this.running = true;
    this.me = me;
    this.group = group;
    this.role = 'root';
    this.devices = devices;
    this.peers = devices.filter((d: Device) => d.online === true && d.self !== true).map((d: Device) => d.name);
    this.view = {
      tiles: devices.map((d: Device): ViewTile => ({ device: d })),
      online: this.peers.length, others: devices.length - 1, custom: false
    };
    this.viewed = true;
    this.awayOn = true;
    this.awayStatus = 'home';
    this.awayHub = hub;
  }

  // Whether a made-up group shows.
  isShowcase(): boolean {
    return this.showing;
  }

  // Reads the group's devices, state, tiles and notices again.
  async pollDevices(): Promise<void> {
    await this.refresh();
  }

  private async refresh(): Promise<void> {
    if (this.engine === null) {
      return;
    }
    if (this.refreshing) {
      this.refreshAgain = true;
      return;
    }
    this.refreshing = true;
    try {
      do {
        this.refreshAgain = false;
        await this.readAll();
      } while (this.refreshAgain && this.engine !== null);
    } finally {
      this.refreshing = false;
    }
  }

  private async readAll(): Promise<void> {
    const st = await this.req({ engineStatus: {} }, 'engine: status');
    if (st.ok !== undefined) {
      const s = st.ok.engineStatus;
      this.me = hex(s?.device?.id);
      this.group = s?.group ?? '';
      this.readStanding(s?.standing);
    }
    const d = await this.req({ devicesList: { offline: true } }, 'devices');
    if (d.ok === undefined) {
      const f = d.failure as Failure;
      Errors.log(`devices: ${f.message} (${f.details})`);
      return;
    }
    const devices = (d.ok.devicesList?.devices ?? []).map((x: cbb.api.v1.IDevice) => deviceOf(x));
    const w = await this.req({ devicesWhy: {} }, 'why');
    const why = w.ok !== undefined ? (w.ok.devicesWhy?.why ?? []).map((r: cbb.api.v1.IWhy) => this.whyOf(r, devices)) :
      this.why;
    const g = await this.req({ groupSnapshot: {} }, 'group');
    if (g.ok !== undefined) {
      this.readSnapshot(g.ok.groupSnapshot);
    }
    const removed = devices.length > 0 && !devices.some((x: Device) => x.self === true);
    if (removed !== this.removed) {
      this.removed = removed;
    }
    this.removedReads = removed ? this.removedReads + 1 : 0;
    if ((this.removedReads >= 2) !== this.leaveDue) {
      this.leaveDue = this.removedReads >= 2;
    }
    const offers = (d.ok.devicesList?.devices ?? []).filter((x: cbb.api.v1.IDevice) => x.offersAdmin === true)
      .map((x: cbb.api.v1.IDevice) => hex(x.id));
    if (JSON.stringify(offers) !== JSON.stringify(this.offersAdmin)) {
      this.offersAdmin = offers;
    }
    this.readView(await this.req({ devicesView: {} }, 'view'), devices);
    const n = await this.req({ groupNotices: {} }, 'notices');
    if (n.ok !== undefined) {
      const notices = (n.ok.groupNotices?.notices ?? []).map((x: cbb.api.v1.INotice): Notice => {
        const args: Record<string, string> = {};
        const m = x.args ?? {};
        Object.keys(m).forEach((k: string) => {
          args[k] = m[k];
        });
        return { id: x.id ?? '', kind: x.kind ?? '', args: args, dismissable: x.dismissable === true };
      });
      if (JSON.stringify(notices) !== JSON.stringify(this.notices)) {
        this.notices = notices;
      }
    }
    if (JSON.stringify(why) !== JSON.stringify(this.why)) {
      this.why = why;
    }
    const peers = devices.filter((x: Device) => x.online === true && x.self !== true);
    const names = peers.map((x: Device) => x.name.length > 0 ? x.name : x.id.substring(0, 8));
    if (names.join('\n') !== this.peers.join('\n')) {
      this.peers = names;
    }
    const muted = peers.filter((x: Device) => x.muted === true).map((x: Device) => x.id);
    if (muted.join('\n') !== this.mutedPeers.join('\n')) {
      this.mutedPeers = muted;
    }
    if (JSON.stringify(devices) !== JSON.stringify(this.devices)) {
      this.devices = devices;
      this.onDevices(devices);
    }
  }

  private readSnapshot(s: cbb.api.v1.IGroupSnapshotResult | null | undefined): void {
    if (s === null || s === undefined) {
      return;
    }
    const level = levelName(s.keyLevel);
    if (level !== this.keyLevel) {
      this.keyLevel = level;
    }
    const ttl = (s.copyTtlMs ?? 0) > 0 ? s.copyTtlMs as number : DEFAULT_TTL_MS;
    const secretTtl = (s.secretTtlMs ?? 0) > 0 ? s.secretTtlMs as number : DEFAULT_SECRET_TTL_MS;
    if (ttl !== this.ttlMs) {
      this.ttlMs = ttl;
    }
    if (secretTtl !== this.secretTtlMs) {
      this.secretTtlMs = secretTtl;
    }
    const r = s.role ?? cbb.api.v1.EngineHelloResult.Role.ROLE_UNSPECIFIED;
    const role = r === cbb.api.v1.EngineHelloResult.Role.ROOT ? 'root' :
      r === cbb.api.v1.EngineHelloResult.Role.ADMIN ? 'admin' : 'member';
    if ((s.group ?? '').length > 0 && s.group !== this.group) {
      this.group = s.group as string;
    }
    if (role !== this.role) {
      const before = this.role;
      this.role = role;
      if (before.length > 0) {
        this.handGroupKey();
        this.onGroup();
      }
    }
  }

  private whyOf(r: cbb.api.v1.IWhy, devices: Device[]): Why {
    const name = (ref: cbb.api.v1.IDeviceRef | null | undefined): string => {
      const n = ref?.name ?? '';
      if (n.length > 0) {
        return n;
      }
      const id = hex(ref?.id);
      const d = devices.find((x: Device) => x.id === id);
      return d !== undefined && d.name.length > 0 ? d.name : id;
    };
    const l = r.level ?? cbb.api.v1.Why.Level.LEVEL_UNSPECIFIED;
    const out: Why = {
      code: r.code ?? '',
      level: l === cbb.api.v1.Why.Level.STOP ? 'stop' : l === cbb.api.v1.Why.Level.WARN ? 'warn' : 'info'
    };
    if ((r.untilMs ?? 0) > 0) {
      out.until_ms = r.untilMs as number;
    }
    if (has(r.device)) {
      out.device = name(r.device);
    }
    if ((r.devices ?? []).length > 0) {
      out.devices = (r.devices ?? []).map((x: cbb.api.v1.IDeviceRef) => name(x));
    }
    if ((r.value ?? '').length > 0) {
      out.value = r.value as string;
    }
    if ((r.detail ?? '').length > 0) {
      out.detail = r.detail as string;
    }
    return out;
  }

  // Sends the user's change of the tiles' order (docs/apps.md, "What the
  // member shows": move, into, out, new, rename, ungroup or reset), which
  // the engine keeps; a change that does not fit is refused, in failure.
  async arrange(op: Record<string, Object>): Promise<Failure | undefined> {
    if (!this.running) {
      return new Failure(t('error_not_running'), 'arrange: no group');
    }
    const a = await this.req({ devicesArrange: arrangeOf(op) }, 'arrange');
    if (a.failure !== undefined) {
      Errors.log(`arrange: ${a.failure.message} (${a.failure.details})`);
      return a.failure;
    }
    this.readView(await this.req({ devicesView: {} }, 'view'), this.devices);
    return undefined;
  }

  private readView(a: Result<cbb.api.v1.Response>, devices: Device[]): void {
    const v = a.ok?.devicesView;
    if (v === null || v === undefined) {
      if (a.failure !== undefined) {
        Errors.log(`view: ${a.failure.message} (${a.failure.details})`);
      }
      return;
    }
    const byId = (id: Uint8Array | null | undefined): Device => {
      const h = hex(id);
      return devices.find((x: Device) => x.id === h) ?? { id: h, name: '' };
    };
    const tiles: ViewTile[] = [];
    for (const tile of v.tiles ?? []) {
      if (has(tile.device)) {
        tiles.push({ device: byId(tile.device) });
      } else if (has(tile.collection)) {
        const c = tile.collection as cbb.api.v1.ICollection;
        tiles.push({
          collection: {
            id: c.id ?? '', name: c.name ?? '',
            devices: (c.devices ?? []).map((id: Uint8Array) => byId(id))
          }
        });
      }
    }
    const view: View = { tiles: tiles, online: v.online ?? 0, others: v.others ?? 0, custom: v.custom === true };
    if (!this.viewed || JSON.stringify(view) !== JSON.stringify(this.view)) {
      this.view = view;
      this.viewed = true;
    }
  }

  private async poll(): Promise<void> {
    if (!this.running) {
      return;
    }
    // A pause or a mute that ran out ends on its own; the engine tells of
    // it, and of the devices, as they change.
    await this.pollAway();
    if (this.periodDueAway !== this.periodDue) {
      this.periodDue = this.periodDueAway;
    }
  }

  private attestFetched: number = 0;

  // On the root: fetches the revocation list of Android attestations from
  // the mirror at most once a day and hands it to the engine, which checks
  // it with the release keys; then answers how many Android peers'
  // evidence waits for the root key (member/src/phone_attest.rs).
  async attestPending(): Promise<number> {
    if (Date.now() - this.attestFetched >= ATTEST_EVERY_MS) {
      this.attestFetched = Date.now();
      const keys = await this.fetchText('keys.json');
      const status = keys !== undefined ? await this.fetchText('attest-status.json') : undefined;
      if (keys !== undefined && status !== undefined) {
        const enc = new util.TextEncoder();
        const a = await this.req({ hostAttestStatus: { keys: enc.encodeInto(keys), status: enc.encodeInto(status) } },
          'attest: status');
        if (a.ok === undefined) {
          Errors.log(`attest: the revocation list was not taken: ${(a.failure as Failure).details}`);
        }
      }
    }
    const a = await this.req({ hostAttestStatus: {} }, 'attest');
    return a.ok?.hostAttestStatus?.pending ?? 0;
  }

  private async fetchText(name: string): Promise<string | undefined> {
    const req = http.createHttp();
    try {
      const r = await req.request(ATTEST_MIRROR + name, {
        method: http.RequestMethod.GET,
        expectDataType: http.HttpDataType.STRING,
        connectTimeout: 15000,
        readTimeout: 15000
      });
      const body = r.result as string;
      if (r.responseCode !== 200 || body.length > ATTEST_MAX) {
        Errors.log(`attest: ${name} from the mirror: HTTP ${r.responseCode}`);
        return undefined;
      }
      return body;
    } catch (e) {
      Errors.log(`attest: ${name} from the mirror: ${(e as Error).message}`);
      return undefined;
    } finally {
      req.destroy();
    }
  }

  private readStanding(s: cbb.api.v1.IStanding | null | undefined): void {
    if (s === null || s === undefined) {
      return;
    }
    const paused = s.syncOff === true;
    const muted = s.muted === true;
    const pausedUntil = paused ? s.syncOffUntilMs ?? 0 : 0;
    const mutedUntil = muted ? s.mutedUntilMs ?? 0 : 0;
    if (paused === this.paused && muted === this.muted && pausedUntil === this.pausedUntil &&
      mutedUntil === this.mutedUntil) {
      return;
    }
    this.paused = paused;
    this.muted = muted;
    this.pausedUntil = pausedUntil;
    this.mutedUntil = mutedUntil;
  }

  private async pollAway(): Promise<void> {
    const a = await this.req({ awayStatus: {} }, 'away');
    if (a.ok === undefined) {
      const f = a.failure as Failure;
      Errors.log(`away: ${f.message} (${f.details})`);
      return;
    }
    this.periodDueAway = a.ok.away?.periodDue === true;
    if (this.periodOverdue !== (a.ok.away?.periodOverdue === true)) {
      this.periodOverdue = a.ok.away?.periodOverdue === true;
    }
    this.readAway(a.ok.away);
  }

  private readAway(away: cbb.api.v1.IAway | null | undefined): void {
    const on = away !== null && away !== undefined && away.on === true;
    const hub = hex(away?.hub?.id);
    let status = 'off';
    let hubName = '';
    if (on) {
      let online = false;
      for (const d of this.devices) {
        if (d.id === hub) {
          hubName = d.name;
          // At home: connected here, not through another computer.
          online = d.online === true && d.through !== true;
        }
      }
      if (hubName.length === 0) {
        hubName = away?.hub?.name ?? '';
      }
      if (hub.length === 0) {
        status = 'waiting';
      } else if (has(away?.through)) {
        status = 'connected';
      } else if (online) {
        status = 'home';
      } else {
        status = 'connecting';
      }
    }
    // The error of a state that could not be read shows even while off.
    const message = away?.error ?? '';
    if (message !== this.awayFailure) {
      this.awayFailure = message;
      this.awayError = message.length > 0 ? Errors.shown(new Failure(message, away?.detail ?? '')) : '';
    }
    if (on !== this.awayOn) {
      this.awayOn = on;
    }
    if (status !== this.awayStatus) {
      this.awayStatus = status;
    }
    if (hubName !== this.awayHub) {
      this.awayHub = hubName;
    }
    const r = away?.relay;
    const relayAt = r?.endpoint ?? '';
    const relayConnected = r?.connected === true;
    const relayOnline = r?.online ?? 0;
    const relayError = (r?.error ?? '').length > 0 ? Errors.shown(new Failure(r?.error ?? '', r?.detail ?? '')) : '';
    if (relayAt !== this.relayAt || relayConnected !== this.relayConnected || relayOnline !== this.relayOnline ||
      relayError !== this.relayError) {
      this.relayAt = relayAt;
      this.relayConnected = relayConnected;
      this.relayOnline = relayOnline;
      this.relayError = relayError;
    }
  }

  // Hides a notice that may be hidden, until something about it changes.
  async dismissNotice(id: string): Promise<void> {
    const a = await this.req({ groupDismiss: { id: id } }, 'notices: dismiss');
    if (a.ok === undefined) {
      this.error = Errors.shown(a.failure as Failure);
    }
    await this.refresh();
  }

  // The person saw the change of root: the engine does not tell it again,
  // not even after a restart.
  async rootChangeSeen(): Promise<void> {
    this.rootChangedFrom = '';
    this.rootChangedTo = '';
    await this.req({ groupRootChangeSeen: {} }, 'group: root change seen');
  }

  // A device's name as the group's devices show it, else its ID.
  nameOf(id: string): string {
    const d = this.devices.find((x: Device) => x.id === id);
    return d !== undefined && d.name.length > 0 ? d.name : id;
  }

  private logged(line: string): void {
    Errors.log(`engine: ${line}`);
  }

  // The engine's event, on the main thread (the module's threadsafe function).
  private event(e: cbb.api.v1.Event): void {
    if (has(e.process)) {
      const s = e.process as cbb.api.v1.ProcessState;
      this.deliver(s.process ?? '', s);
    } else if (has(e.clipArrived)) {
      this.arrived(e.clipArrived as cbb.api.v1.ICopy);
    } else if (has(e.clipStanding)) {
      this.readStanding(e.clipStanding);
    } else if (has(e.groupChanged)) {
      this.readSnapshot(e.groupChanged);
      this.refresh();
    } else if (has(e.groupNotice)) {
      Errors.log(`group: a notice: ${e.groupNotice?.kind ?? ''}`);
      this.refresh();
    } else if (has(e.groupRootChanged)) {
      // Every device shows it until the person saw it, and nobody turns it off.
      const r = e.groupRootChanged as cbb.api.v1.Event.IRootChanged;
      Errors.log(`group: the root changed (step ${r.rootGeneration ?? 0})`);
      const from = r.from?.name ?? '';
      const to = r.to?.name ?? '';
      this.rootChangedFrom = from.length > 0 ? from : this.nameOf(hex(r.from?.id));
      this.rootChangedTo = to.length > 0 ? to : this.nameOf(hex(r.to?.id));
      this.refresh();
    } else if (has(e.groupHalted)) {
      Errors.log(`group: halted: ${e.groupHalted?.advice ?? ''}`);
      this.refresh();
    } else if (has(e.engineBug)) {
      // The engine starts its member again by itself.
      const b = e.engineBug as cbb.api.v1.IError;
      Errors.log(`engine: broke: ${b.code ?? ''}: ${b.details ?? ''}`);
      this.onPanic(failureOf(b, 'engine').details);
    }
  }

  // A copy that came: the main page's last received line, and while the app
  // is on the screen and sync is on, into the pasteboard (D-128): a text at
  // once, images or files fetched.
  private arrived(c: cbb.api.v1.ICopy): void {
    this.cameIn(c);
    const origin = hex(c.origin?.id);
    if (c.unread === true || origin === this.me || !this.foreground || this.paused) {
      return;
    }
    const kind = c.kind ?? cbb.api.v1.CopyKind.COPY_KIND_UNSPECIFIED;
    if (kind === cbb.api.v1.CopyKind.MEDIA || kind === cbb.api.v1.CopyKind.FILES) {
      this.take(c);
      return;
    }
    const text = c.text ?? '';
    if (text.length === 0 || kind === cbb.api.v1.CopyKind.SECRET_HIDDEN) {
      return;
    }
    const secret = kind === cbb.api.v1.CopyKind.SECRET;
    this.write(text, secret, secret ? ttlOf(c, this.secretTtlMs) : 0);
    this.took(c);
  }

  // Puts the group's text into the pasteboard. A secret stays on this
  // device (no cross-device pasteboard) and leaves the pasteboard when its
  // time is up, unless something replaced it meanwhile.
  private write(text: string, secret: boolean, ttlMs: number): void {
    const data = pasteboard.createData(pasteboard.MIMETYPE_TEXT_PLAIN, text);
    if (secret) {
      const props = data.getProperty();
      props.shareOption = pasteboard.ShareOption.LOCALDEVICE;
      data.setProperty(props);
    }
    const board = pasteboard.getSystemPasteboard();
    // The count before the write: its change event may come before or
    // after the write answers.
    const mark = this.boardChanges;
    board.setData(data).then(() => {
      // The app's own write is no copy: neither the next opening nor the
      // button reads it back.
      this.seen(mark + 1, text);
      if (secret && ttlMs > 0) {
        setTimeout(() => {
          if (this.boardChanges === mark + 1) {
            board.clearData().catch(() => {});
          }
        }, Math.min(ttlMs, 24 * 3600 * 1000));
      }
    }).catch((e: Error) => {
      this.error = Errors.shown(Errors.unexpected(t('error_pasteboard'), e));
    });
    this.setLast(text, secret);
  }

  // Counts the pasteboard's changes, for the secrets' clearing.
  private watchBoard(): void {
    if (this.watching) {
      return;
    }
    this.watching = true;
    pasteboard.getSystemPasteboard().on('update', () => {
      this.boardChanges++;
    });
  }

  // The key the engine's rule compares an image by: its PNG's SHA-256.
  private static imageKey(png: ArrayBuffer): string {
    const md = cryptoFramework.createMd('SHA256');
    md.updateSync({ data: new Uint8Array(png) });
    return `\u0000image:${hex(md.digestSync().data)}`;
  }

  // The bytes of the file at path.
  private static fileBytes(path: string): ArrayBuffer {
    const f = fileIo.openSync(path, fileIo.OpenMode.READ_ONLY);
    try {
      const buf = new ArrayBuffer(fileIo.statSync(path).size);
      fileIo.readSync(f.fd, buf);
      return buf;
    } finally {
      fileIo.closeSync(f);
    }
  }

  // A pasteboard image as PNG, undefined when it does not pack.
  private async packed(pixels: image.PixelMap): Promise<ArrayBuffer | undefined> {
    const packer = image.createImagePacker();
    try {
      return await packer.packToData(pixels, { format: 'image/png', quality: 100 });
    } catch (e) {
      this.error = Errors.shown(Errors.unexpected(t('error_image'), e as Object));
      return undefined;
    } finally {
      packer.release();
    }
  }

  // Sends an image the pasteboard held to the group, unless it is too large.
  private async sendImage(png: ArrayBuffer): Promise<boolean> {
    if (png.byteLength > MAX_SEND_BYTES) {
      return false;
    }
    const sent = await this.req({ clipSendMedia: { parts: [{ type: 'image/png', data: new Uint8Array(png) }] } },
      'clip: send image');
    if (sent.ok === undefined) {
      this.error = Errors.shown(sent.failure as Failure);
      return false;
    }
    this.error = '';
    this.last = t('last_image');
    return true;
  }

  // Takes the group's images or files: fetched into the app's folder of
  // received copies (the main page saves them where the user picks), one
  // image into the pasteboard too; then tells the engine it took them.
  private async take(copy: cbb.api.v1.ICopy): Promise<void> {
    if (this.fetching) {
      return;
    }
    // The group's copy before it is replaced: only the latest is kept, so
    // that the folder holds at most one copy (MAX_FETCH_BYTES).
    this.dropReceived();
    const d = new Date();
    const pad = (n: number): string => n.toString().padStart(2, '0');
    const folder = `${this.dir}/received/${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ` +
      `${pad(d.getHours())}.${pad(d.getMinutes())}.${pad(d.getSeconds())}`;
    this.fetching = true;
    const got = await this.req({ clipMedia: { copy: copy.id, into: folder, max: MAX_FETCH_BYTES } }, 'clip: fetch');
    this.fetching = false;
    if (got.ok === undefined) {
      this.error = Errors.shown(got.failure as Failure);
      return;
    }
    await this.took(copy);
    let files = 0;
    let picture = '';
    for (const p of got.ok.clipMedia?.parts ?? []) {
      if (p.dir === true) {
        continue;
      }
      files++;
      if (IMAGE_TYPES.includes(p.type ?? '') && (p.file ?? '').length > 0) {
        picture = p.file as string;
      }
    }
    if (files === 1 && picture.length > 0) {
      await this.putImage(picture);
    }
    this.error = '';
    this.received = folder;
    this.last = files === 1 && picture.length > 0 ? t('last_image') : t('last_files', files);
    Errors.log(`clip: saved ${files} files of the group's copy`);
    this.onSaved(folder, files);
  }

  // One image of the group into the pasteboard. The app's own write is no
  // copy: it notes the change and the image's key as the core compares it,
  // the hash of the file the group sent, so the button does not read it back.
  private async putImage(path: string): Promise<void> {
    try {
      const source = image.createImageSource(path);
      const info = await source.getImageInfo();
      if (!imageFits(info.size.width, info.size.height)) {
        source.release();
        Errors.log(`clip: the image stays a file: ${info.size.width} by ${info.size.height} pixels`);
        return;
      }
      const pixels = await source.createPixelMap();
      source.release();
      const key = Member.imageKey(Member.fileBytes(path));
      // The count before the write: its change event may come before or
      // after the write answers.
      const mark = this.boardChanges;
      await pasteboard.getSystemPasteboard().setData(pasteboard.createData(pasteboard.MIMETYPE_PIXELMAP, pixels));
      this.seen(mark + 1, key);
    } catch (e) {
      Errors.log(`clip: the image stays a file: ${String(e)}`);
    }
  }

  // Deletes the folder of received copies, which the main page's Save no
  // longer reaches then.
  private dropReceived(): void {
    this.received = '';
    const path = `${this.dir}/received`;
    try {
      if (fileIo.accessSync(path)) {
        fileIo.rmdirSync(path);
      }
    } catch (e) {
      Errors.log(`clip: the received files stay: ${Errors.unexpected('', e as Object).details}`);
    }
  }

  private setLast(text: string, secret: boolean): void {
    this.last = secret ? t('last_secret') : shortLine(text, 60);
  }
}

// How long a copy lives: as it says, else the group's lifetime fallback.
function ttlOf(c: cbb.api.v1.ICopy, fallback: number): number {
  return (c.ttlMs ?? 0) > 0 ? c.ttlMs as number : fallback;
}

// The parts of a media copy of files in the app's sandbox, up to
// MAX_SEND_BYTES together, a lone image as clipboard data; a failure when
// none is readable or they are too large together.
export function partsOf(files: string[], types: string[]): cbb.api.v1.IMediaPart[] | Failure {
  const parts: cbb.api.v1.IMediaPart[] = [];
  let total = 0;
  for (let i = 0; i < files.length; i++) {
    try {
      total += fileIo.statSync(files[i]).size;
    } catch (e) {
      continue;
    }
    const name = files[i].substring(files[i].lastIndexOf('/') + 1);
    if (files.length === 1 && IMAGE_TYPES.includes(types[i])) {
      parts.push({ type: types[i], file: files[i] });
    } else {
      parts.push({ path: name, file: files[i] });
    }
  }
  if (parts.length === 0) {
    return new Failure(t('error_share_nothing'), 'share: no readable file');
  }
  if (total > MAX_SEND_BYTES) {
    return new Failure(t('error_share_too_large'), `share: ${total} bytes`);
  }
  return parts;
}

// How an arrangement's operation names a tile: a device by its ID in hex,
// or a collection by its ID.
function tileOf(r: Object | undefined): cbb.api.v1.ITile | null {
  if (r === undefined) {
    return null;
  }
  const ref = r as Record<string, Object>;
  const device = ref['device'];
  if (device !== undefined) {
    return { device: unhex(device as string) };
  }
  return { collection: { id: (ref['collection'] ?? '') as string } };
}

// A change of the tiles' arrangement as the pages make it ({"op": "move",
// ...}, common/Arrange.ets) as the engine takes it.
export function arrangeOf(op: Record<string, Object>): cbb.api.v1.IDevicesArrange {
  const str = (k: string): string => (op[k] ?? '') as string;
  switch (str('op')) {
    case 'move': {
      const m: cbb.api.v1.DevicesArrange.IMove = { item: tileOf(op['item']) };
      const before = tileOf(op['before']);
      if (before !== null) {
        m.before = before;
      }
      return { move: m };
    }
    case 'into':
      return { into: { device: unhex(str('device')), collection: str('collection') } };
    case 'out':
      return { out: { device: unhex(str('device')) } };
    case 'new':
      return { new: { name: str('name'), devices: ((op['devices'] ?? []) as string[]).map((d: string) => unhex(d)) } };
    case 'rename':
      return { rename: { collection: str('collection'), name: str('name') } };
    case 'ungroup':
      return { ungroup: { collection: str('collection') } };
    default:
      return { reset: {} };
  }
}
