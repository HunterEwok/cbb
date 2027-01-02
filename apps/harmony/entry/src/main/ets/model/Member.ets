// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone and its group through the app API's engine inside the app
// (docs/api.md, "The engine inside the app"; core/Engine.ets), with the
// member key in HUKS. The engine dials the members it finds; the phone puts
// what they send into the pasteboard, and sends what the user copied when
// the user taps the paste button: HarmonyOS lets an app read the pasteboard
// only then, without the restricted READ_PASTEBOARD permission. How the group
// stands comes in the app's state, a revision at a time (docs/api.md, "The
// app's state"); the screens of the shared logic get the same states and the
// engine's other events, and send their requests through here.

import { common } from '@kit.AbilityKit';
import { pasteboard } from '@kit.BasicServicesKit';
import { cryptoFramework } from '@kit.CryptoArchitectureKit';
import { fileIo } from '@kit.CoreFileKit';
import { image } from '@kit.ImageKit';
import { cbb } from '../api/cbb';
import { Result } from '../core/Core';
import { fromBase64, shortLine } from '../core/Bytes';
import { Engine, failureOf, hex, unhex } from '../core/Engine';
import { Errors, Failure } from '../core/Errors';
import { cameraHere } from '../common/Scan';
import { withCard } from '../common/YubiKey';
import { NetworkChanges } from '../core/Network';
import { OS, osVersion } from '../core/Phone';
import { t } from '../core/Text';
import { dropAdmin, ensure, folderKey } from '../core/Keys';
import { BoardOrder } from './BoardOrder';

// The most bytes the phone fetches of a copy.
const MAX_FETCH_BYTES: number = 200 * 1024 * 1024;
const IMAGE_TYPES: string[] = ['image/png', 'image/jpeg', 'image/gif'];

// The most pixels of a received image that the app decodes for the
// pasteboard, as the computers bound it: 8 bytes a pixel make 384 MiB.
export const MAX_IMAGE_PIXELS: number = 48 * 1024 * 1024;

// Whether an image of width by height, as its header gives them, may be
// decoded: a small file of very many pixels stays a file.
export function imageFits(width: number, height: number): boolean {
  return Number.isInteger(width) && Number.isInteger(height) && width > 0 && height > 0 &&
    width * height <= MAX_IMAGE_PIXELS;
}

// A device of the group, as the pages read it.
export interface Device {
  id: string;
  name: string;
  // phone, watch, or member for a computer or a small device.
  role?: string;
  os?: string;
  admin?: boolean;
  root?: boolean;
  online?: boolean;
  self?: boolean;
  listed?: boolean;
  // "shared" or "own" for a device whose sync an admin turns, else "".
  mode?: string;
  version?: string;
  os_version?: string;
  mac?: string;
  // It is muted, as its standing says, and until when in milliseconds, 0 for
  // until it is unmuted.
  muted?: boolean;
  muted_until?: number;
  // Whether its copy of the group is the present one; undefined when it keeps
  // none.
  group_copy?: boolean;
  // Where its keys are, as it said when it joined: "file", "hardware" or
  // "proven"; "" when unknown.
  keys?: string;
  // What this phone may do to it now, as the engine says (Device.actions):
  // "rename", "remove" and the rest.
  may?: string[];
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

// How long a copy and a secret live when the group does not say.
const DEFAULT_TTL_MS = 300000;
const DEFAULT_SECRET_TTL_MS = 60000;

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
    os: d.os ?? '', admin: d.admin === true, root: d.root === true,
    online: d.online === true, self: d.self === true, listed: d.unlisted !== true,
    mode: d.mode ?? '', version: d.version ?? '', os_version: d.osVersion ?? '', mac: d.mac ?? '',
    muted: d.standing?.muted === true, muted_until: Number(d.standing?.mutedUntilMs ?? 0), group_copy: d.groupCopy ?? undefined,
    keys: keysOf(d.key), may: d.actions ?? []
  };
}

// Where a device's keys are, as Device.keys names it.
export function keysOf(k: cbb.api.v1.KeyLevel | null | undefined): string {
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
  return 'hardware';
}

export function levelOf(name: string): cbb.api.v1.KeyLevel {
  if (name === 'proven') {
    return cbb.api.v1.KeyLevel.KEY_PROVEN;
  }
  return cbb.api.v1.KeyLevel.KEY_HARDWARE;
}

@ObservedV2
export class Member {
  // The engine runs a group.
  @Trace running: boolean = false;
  // Every device of the group, this phone included.
  @Trace devices: Device[] = [];
  // Why the last group is over for this phone, once the engine erased it
  // (docs/bus-group.md, "When the group is over"): the reason's code, removed
  // or group_closed; empty in a group, and when the phone left by itself.
  @Trace over: string = '';
  // The group's key level (proven, hardware or files), as its records set it.
  @Trace keyLevel: string = 'hardware';
  // How long a copy and a secret live, in milliseconds.
  @Trace ttlMs: number = DEFAULT_TTL_MS;
  @Trace secretTtlMs: number = DEFAULT_SECRET_TTL_MS;
  // Whether the devices that admins bring come in without a question here, and
  // where the keys of the group owner are: "chip" when the main device's chip
  // holds them itself. Both on the main device only.
  @Trace adminsAlone: boolean = false;
  @Trace ownerKey: string = '';
  // The group is closed and this phone still in it, so that the devices that
  // were off learn it.
  @Trace closed: boolean = false;
  // The server of the group; undefined in no group.
  @Trace server: cbb.api.v1.IEndpoint | undefined = undefined;
  // The tiles; viewed is false until the engine gave them.
  @Trace view: View = { tiles: [] };
  @Trace viewed: boolean = false;
  // What the pasteboard got or sent last, shortened, for the main page.
  @Trace last: string = '';
  // The last copy that came from another device: its ID, the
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
  // The phone is muted, until mutedUntil or, when 0, until unmuted.
  @Trace muted: boolean = false;
  @Trace mutedUntil: number = 0;
  // Images or files of the group's copy are coming to the phone.
  @Trace fetching: boolean = false;
  // The folder the last received files are in, for the main page's Save.
  @Trace received: string = '';
  // Sync over the internet: on, and how the phone stands with the group's
  // server ("off", "connecting", "connected").
  @Trace awayOn: boolean = false;
  @Trace awayStatus: string = 'off';
  // This phone's device ID in hex, the group's ID and its role (root,
  // admin or member), once the engine runs a group.
  @Trace me: string = '';
  @Trace group: string = '';
  @Trace role: string = '';

  // The images or files of a copy are in received.
  onSaved: (count: number) => void = () => {};
  // The devices changed, for the notifications.
  onDevices: (devices: Device[]) => void = () => {};
  // Which group this phone is in, or its role in it, changed.
  onGroup: () => void = () => {};
  // The engine runs a group and knows how this phone stands.
  onJoined: () => void = () => {};
  // Whether the system shows the app's notifications.
  notifies: () => Promise<boolean> = async () => false;
  // The group is over for this phone, as over says.
  onOver: () => void = () => {};
  // A revision of the app's state came.
  onState: () => void = () => {};
  // Files came for this phone while the app was not on the screen.
  onFiles: (files: cbb.api.v1.IFiles) => void = () => {};
  // Something in the engine broke (docs/api.md, "Errors and logs"): details
  // say what and where. The engine starts its member again by itself; the
  // app shows it.
  onPanic: (details: string) => void = () => {};
  // An event that the shared logic of the screens wants, in the order they
  // came; the engine stopped, and it runs again.
  onEvent: (e: cbb.api.v1.IEvent) => void = () => {};
  onGone: () => void = () => {};
  onBack: () => void = () => {};
  // The ability of the app, over whose window the system asks for a YubiKey.
  context: common.UIAbilityContext | undefined = undefined;

  private engine: Engine | null = null;
  private opening: boolean = false;
  // The newest revision of the app's state that the phone took.
  private revision: number = 0;
  private epoch: number = 0;
  // The logic knows that the engine stopped, and not yet that it runs again.
  private gone: boolean = false;
  private dir: string = '';
  // Bumped by every change of the pasteboard, so that a secret leaves it
  // only when nothing replaced it.
  private boardChanges: number = 0;
  // Which copy of the group the pasteboard has.
  private order: BoardOrder = new BoardOrder();
  private watching: boolean = false;
  // Whether the app is on the screen: only then does the phone write the
  // group's copies.
  private foreground: boolean = false;
  // The opening of the app waits for the person to enter it.
  private opens: boolean = false;
  // The engine did not open the last time: it tries again when the app comes
  // to the screen, with the name it was given then.
  private openFailed: boolean = false;
  private network: NetworkChanges | null = null;
  private name: string = '';
  // boardChanges as the app last saw the pasteboard, -1 when it does not
  // know; and the key of what it held then.
  private seenChanges: number = -1;
  private seenKey: string = '';
  // Whether the engine is open, with or without a group.
  isOpen(): boolean {
    return this.engine !== null;
  }

  // Opens the engine on the app's folder dir as the phone named name; a
  // second call while it is open or opening does nothing. The engine runs
  // the group kept there, if any.
  async open(dir: string, name: string): Promise<void> {
    if (this.engine !== null || this.opening) {
      return;
    }
    this.opening = true;
    this.name = name;
    try {
      await this.begin(dir, name);
    } finally {
      this.opening = false;
      this.openFailed = this.engine === null;
    }
    if (this.network === null) {
      this.network = new NetworkChanges(() => this.tellNetwork());
      this.network.follow();
    }
  }

  // The key that wraps the folder's local key, kept in the folder sealed by
  // HUKS (the file folder-key), so the files alone open nothing. Empty
  // when HUKS cannot open it now: the engine then opens nothing a key wrapped,
  // and a key is made only over one that HUKS has lost: the engine then says
  // so (records/key_lost).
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
    const old = await dropAdmin();
    if (old.failure !== undefined) {
      Errors.log(`the key of an admin: ${(old.failure as Failure).message} | ${(old.failure as Failure).details}`);
    }
    const key = await ensure();
    if (key.ok === undefined) {
      this.error = Errors.shown(key.failure as Failure);
      return;
    }
    const config: cbb.api.v1.IEngineConfig = {
      dir: dir, name: name, os: OS, osVersion: osVersion(), version: AppStorage.get<string>('version') ?? '',
      errors: Errors.showDetails() ? cbb.api.v1.ErrorMode.DEBUG : cbb.api.v1.ErrorMode.RELEASE,
      host: ['push', 'recovery.card', 'media.receive'], noMdns: false, folderKey: await this.folderKey(dir)
    };
    const opened = await Engine.open(config, {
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
    } else {
      this.over = await this.readOver();
    }
    if (this.gone) {
      this.gone = false;
      this.onBack();
    }
  }

  // Why the last group is over, as the engine says it in no group; empty
  // otherwise.
  private async readOver(): Promise<string> {
    const r = await this.req({ engineStatus: {} }, 'engine: status');
    const s = r.ok?.engineStatus;
    if (s === undefined || s === null || (s.group ?? '').length > 0) {
      return '';
    }
    return (s.why ?? [])[0]?.code ?? '';
  }

  // The engine runs a group now, made, joined, moved here or kept from before:
  // the phone reads it, and tells the engine how it stands itself.
  async joined(): Promise<void> {
    this.running = true;
    this.over = '';
    this.tellScreen();
    await this.refresh();
    // The state may have come before the phone knew that it is in the group.
    this.onGroup();
    this.onState();
    await this.tellAbilities();
    this.onJoined();
  }

  // Tells the engine what this phone can do, for the app's state. Again when
  // the app comes back, since the person may have changed it in the system's
  // settings.
  private async tellAbilities(): Promise<void> {
    const r = await this.req({ hostAbilities: { camera: cameraHere(), push: true, pushAllowed: await this.notifies() } }, 'engine: abilities');
    if (r.failure !== undefined) {
      Errors.log(r.failure.details);
    }
  }

  // Stops the engine: its group stays in the app's files for the next open.
  async stop(): Promise<void> {
    const e = this.engine;
    if (e === null) {
      return;
    }
    this.engine = null;
    this.gone = true;
    this.onGone();
    await e.close();
    this.clear();
    Errors.log('engine: stopped');
  }

  private clear(): void {
    this.running = false;
    this.revision = 0;
    this.epoch = 0;
    this.devices = [];
    this.view = { tiles: [] };
    this.viewed = false;
    this.paused = false;
    this.pausedUntil = 0;
    this.muted = false;
    this.mutedUntil = 0;
    this.fetching = false;
    this.closed = false;
    this.adminsAlone = false;
    this.ownerKey = '';
    this.me = '';
    this.group = '';
    this.role = '';
    this.readAway(undefined);
  }

  // The group is closed and this phone still in it.
  groupClosed(): boolean {
    return this.running && this.closed;
  }

  // Sends request to the engine for what: the answer, or the failure.
  async req(request: cbb.api.v1.IRequest, what: string): Promise<Result<cbb.api.v1.Response>> {
    const e = this.engine;
    if (e === null) {
      return Result.failed<cbb.api.v1.Response>(new Failure(t('error_not_running'), `${what}: no engine`));
    }
    return e.call(request, what);
  }

  // The way of the shared logic's requests to the engine. An answer that is an
  // error goes to the logic as it is; a failure of the way is thrown.
  async send(request: cbb.api.v1.IRequest): Promise<cbb.api.v1.Response> {
    const answer = request.processAnswer;
    const erase = request.recoveryErase;
    const card = answer?.card ?? erase?.card;
    if (card) {
      return this.onCard(request, card);
    }
    if (request.clipSendMedia && this.muted) {
      return refused('clip/muted', 'This device is muted.', '');
    }
    const r = await this.sent(request);
    if (request.clipSync) {
      this.readStanding(r.standing);
    }
    return r;
  }

  private async sent(request: cbb.api.v1.IRequest): Promise<cbb.api.v1.Response> {
    const e = this.engine;
    if (e === null) {
      throw new Error('no engine');
    }
    const r = await e.send(request, 'the screens');
    if (r.ok === undefined) {
      throw new Error((r.failure as Failure).details);
    }
    return r.ok;
  }

  // Sends a request with a YubiKey's PIN, for the way that reaches the YubiKey
  // held to the phone or plugged in, which the engine uses meanwhile.
  private async onCard(request: cbb.api.v1.IRequest, card: cbb.api.v1.ProcessAnswer.ICard): Promise<cbb.api.v1.Response> {
    let answer: cbb.api.v1.Response | undefined = undefined;
    if (this.context === undefined) {
      throw new Error('no window to ask for the YubiKey over');
    }
    const run = await withCard(this.context, async (transport: string) => {
      card.transport = transport;
      answer = await this.sent(request);
      return '';
    });
    if (run.failure !== undefined) {
      // The phone's reader, before the engine had the key.
      return refused(run.failure.code, 'The YubiKey was not read.', run.failure.details);
    }
    return answer as cbb.api.v1.Response | undefined ?? refused('recovery/card', 'The YubiKey was not read.', 'no answer');
  }

  // The one button (docs/design.md, "The one button"): reads the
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
    const before = this.order.writes;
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
    let over = s?.copy?.place ?? 0;
    let sent = false;
    if (s?.sends === true && !own) {
      // An image goes to one device, from its page: it stays in the pasteboard.
      if (png !== undefined) {
        const f = new Failure(t('error_media_one_device'), 'clip: the pasteboard holds an image');
        if (quiet === true) {
          Errors.log(f.details);
        } else {
          this.error = Errors.shown(f);
        }
        return false;
      }
      const own = await this.sendText(key, secret === true || concealed, before);
      sent = own !== undefined;
      // The group's copy goes in after the phone's own went, though that is the newer one.
      over = Math.max(over, own ?? 0);
    }
    if (s !== null && s !== undefined && has(s.copy)) {
      await this.takeCopy(s.copy as cbb.api.v1.ICopy, over);
    }
    return sent;
  }

  // Sends a text to the group, as a secret or not. The pasteboard held it when
  // order.writes was before, and holds it again when an older copy went over
  // it meanwhile; never without before. Answers the place of its copy,
  // undefined when it did not go.
  private async sendText(text: string, secret: boolean, before?: number): Promise<number | undefined> {
    const sent = await this.req({ clipSend: { text: text, secret: secret } }, 'clip: send');
    if (sent.ok === undefined) {
      this.error = Errors.shown(sent.failure as Failure);
      return undefined;
    }
    this.error = '';
    this.setLast(text, secret);
    const copy = sent.ok.clipSend?.copy ?? {};
    const place = copy.place ?? 0;
    if (this.order.sent(place, before ?? this.order.writes)) {
      const hidden = copy.kind === cbb.api.v1.CopyKind.SECRET;
      this.write(text, hidden, hidden ? ttlOf(copy, this.secretTtlMs) : 0);
    }
    return place;
  }

  // Whether the app is on the screen.
  isForeground(): boolean {
    return this.foreground;
  }

  // The app came to the screen (on) or left it. Coming to it is an
  // opening, which swaps nothing: the phone takes the group's copy when
  // the pasteboard is as the app last saw it. HarmonyOS lets the app read
  // the pasteboard only on the paste button's tap, so one changed since
  // stays as it is, for the button to send.
  // locked: nobody entered the app yet, and the clipboard waits for entered().
  setForeground(on: boolean, locked: boolean = false): void {
    const opening = on && !this.foreground;
    this.foreground = on;
    this.opens = false;
    if (opening && this.openFailed) {
      // The key store may answer now, when it did not at the start.
      this.open(this.dir, this.name);
      return;
    }
    this.tellScreen();
    if (opening && this.running) {
      this.tellAbilities();
      if (locked) {
        this.opens = true;
      } else {
        this.opened();
      }
    }
  }

  // The person entered the app, which the engine takes as their confirmation
  // until the time until.
  entered(until: number): void {
    if (this.engine !== null && this.running) {
      this.req({ hostEntered: { untilMs: until } }, 'engine: entered');
    }
    if (this.opens) {
      this.opens = false;
      this.opened();
    }
  }

  // Tells the engine whether the app is on the screen, the only time it is on
  // the local network.
  private tellScreen(): void {
    if (this.engine !== null && this.running) {
      const on = this.foreground;
      this.req(on ? { hostResume: {} } : { hostPause: {} }, on ? 'engine: resume' : 'engine: pause');
    }
  }

  // Tells the engine that the phone is on another network, in a group or while
  // it joins one.
  private tellNetwork(): void {
    if (this.engine !== null) {
      this.req({ hostNetwork: {} }, 'engine: another network');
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
  // knows the phone took it. It goes in over the copy at the place over, its
  // own without one, and not over a newer.
  private async takeCopy(copy: cbb.api.v1.ICopy, over: number = copy.place ?? 0): Promise<void> {
    const kind = copy.kind ?? cbb.api.v1.CopyKind.COPY_KIND_UNSPECIFIED;
    if (kind === cbb.api.v1.CopyKind.MEDIA || kind === cbb.api.v1.CopyKind.FILES) {
      await this.take(copy, over);
      return;
    }
    const text = copy.text ?? '';
    if (text.length === 0) {
      return;
    }
    const secret = kind === cbb.api.v1.CopyKind.SECRET;
    if (this.order.put(over)) {
      this.write(text, secret, secret ? ttlOf(copy, this.secretTtlMs) : 0);
    }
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
    // The line goes when the copy's lifetime runs out.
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

  // Sends to the group the text that was dropped beside a big screen's tiles,
  // or that Share left for the app (ShareQueue.ets), as a secret when the user
  // chose Send as a secret. Answers whether it sent.
  async sendDropped(text: string, secret?: boolean): Promise<boolean> {
    if (!this.running || this.muted || text.length === 0) {
      return false;
    }
    if ((await this.sendText(text, secret === true)) === undefined) {
      return false;
    }
    Errors.log(secret === true ? 'clip: sent a text as a secret' : 'clip: sent a text');
    return true;
  }

  // Keeps the group's copies out of the pasteboard for minutes (0 for
  // until resume), or takes them again; the phone's own still go out.
  async pause(minutes: number): Promise<void> {
    const a = await this.req({ clipSync: { on: false, forMs: minutes * 60000 } }, 'clip: sync off');
    if (a.ok === undefined) {
      this.error = Errors.shown(a.failure as Failure);
      return;
    }
    Errors.log(minutes > 0 ? `clip: sync is off for ${minutes} min` : 'clip: sync is off until turned on');
    this.readStanding(a.ok.standing);
  }

  async resume(): Promise<void> {
    const a = await this.req({ clipSync: { on: true } }, 'clip: sync on');
    if (a.ok === undefined) {
      this.error = Errors.shown(a.failure as Failure);
      return;
    }
    Errors.log('clip: sync is on');
    this.readStanding(a.ok.standing);
  }

  // Turns sync over the internet on or off; on is the person's consent to
  // reach a server on the internet.
  async setAway(on: boolean): Promise<void> {
    const a = await this.req({ awaySet: { on: on, consent: on } }, 'away: set');
    if (a.ok === undefined) {
      this.error = Errors.shown(a.failure as Failure);
      return;
    }
    Errors.log(on ? 'away: sync over the internet is on' : 'away: sync over the internet is off');
    this.readAway(a.ok.away);
  }

  // Reads the app's state from the engine now, for a moment that cannot wait
  // for the next revision, which comes as an event: the start, the end of an
  // action.
  async refresh(): Promise<void> {
    if (!this.running) {
      return;
    }
    const r = await this.req({ stateGet: {} }, 'state');
    if (r.ok === undefined) {
      Errors.log((r.failure as Failure).details);
      return;
    }
    if (r.ok.state) {
      await this.takeState(r.ok.state);
    }
  }

  // Takes a revision of the app's state, unless the phone has a newer one. The
  // shared logic of the screens gets it first.
  private async takeState(s: cbb.api.v1.IAppState): Promise<void> {
    const epoch = Number(s.epoch ?? 0);
    const revision = Number(s.revision ?? 0);
    if (this.revision > 0 && epoch === this.epoch && revision <= this.revision) {
      return;
    }
    this.epoch = epoch;
    this.revision = revision;
    this.onEvent({ stateChanged: s });
    if (this.running && !s.group) {
      // A state from before this group came may still arrive in it.
      const over = await this.readOver();
      if (over.length > 0 && this.running) {
        this.running = false;
        this.over = over;
        this.onOver();
      }
      return;
    }
    const devices = (s.devices ?? []).map((d: cbb.api.v1.IDevice) => deviceOf(d));
    const before = `${this.me} ${this.group} ${this.role}`;
    this.me = devices.find((d: Device) => d.self === true)?.id ?? this.me;
    this.readSnapshot(s.group);
    this.readStanding(s.standing);
    this.readAway(s.internet);
    this.readView(s.view, devices);
    const closed = (s.why ?? []).some((w: cbb.api.v1.IWhy) => w.code === 'group_closed');
    if (closed !== this.closed) {
      this.closed = closed;
    }
    if (JSON.stringify(devices) !== JSON.stringify(this.devices)) {
      this.devices = devices;
      this.onDevices(devices);
    }
    if (`${this.me} ${this.group} ${this.role}` !== before) {
      this.onGroup();
    }
    this.onState();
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
      this.role = role;
    }
    const alone = s.adminsAlone === true;
    if (alone !== this.adminsAlone) {
      this.adminsAlone = alone;
    }
    const owner = s.ownerKey ?? '';
    if (owner !== this.ownerKey) {
      this.ownerKey = owner;
    }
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
    await this.refresh();
    return undefined;
  }

  private readView(v: cbb.api.v1.IDevicesViewResult | null | undefined, devices: Device[]): void {
    if (v === null || v === undefined) {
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

  private readAway(away: cbb.api.v1.IAway | null | undefined): void {
    const on = away?.on === true;
    const status = !on ? 'off' : away?.server?.connected === true ? 'connected' : 'connecting';
    this.server = away?.server ?? undefined;
    if (on !== this.awayOn) {
      this.awayOn = on;
    }
    if (status !== this.awayStatus) {
      this.awayStatus = status;
    }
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
    if (e.stateChanged) {
      this.takeState(e.stateChanged);
    } else if (e.process || e.clipFilesMoving) {
      this.onEvent(e);
    } else if (e.clipFilesArrived) {
      this.onEvent(e);
      // In front the app shows them itself.
      if (!this.foreground) {
        this.onFiles(e.clipFilesArrived);
      }
    } else if (e.clipArrived) {
      this.arrived(e.clipArrived);
    } else if (e.clipStanding) {
      this.readStanding(e.clipStanding);
    } else if (e.groupNotice) {
      Errors.log(`group: a notice: ${e.groupNotice.kind ?? ''}`);
    } else if (e.groupRootChanged) {
      Errors.log(`group: the root changed (step ${e.groupRootChanged.rootGeneration ?? 0})`);
    } else if (e.groupHalted) {
      Errors.log(`group: halted: ${e.groupHalted.advice ?? ''}`);
    } else if (e.engineBug) {
      // The engine starts its member again by itself.
      const b = e.engineBug;
      Errors.log(`engine: broke: ${b.code ?? ''}: ${b.details ?? ''}`);
      this.onPanic(failureOf(b, 'engine').details);
    }
  }

  // A copy that came: the main page's last received line, and while the app
  // is on the screen and sync is on, into the pasteboard: a text at
  // once, an image fetched. Files wait for the button.
  private arrived(c: cbb.api.v1.ICopy): void {
    if (c.kind === cbb.api.v1.CopyKind.FILES) {
      return;
    }
    this.cameIn(c);
    const origin = hex(c.origin?.id);
    if (c.unread === true || origin === this.me || !this.foreground || this.paused) {
      return;
    }
    const kind = c.kind ?? cbb.api.v1.CopyKind.COPY_KIND_UNSPECIFIED;
    if (kind === cbb.api.v1.CopyKind.MEDIA) {
      this.take(c, c.place ?? 0);
      return;
    }
    const text = c.text ?? '';
    if (text.length === 0 || kind === cbb.api.v1.CopyKind.SECRET_HIDDEN) {
      return;
    }
    const secret = kind === cbb.api.v1.CopyKind.SECRET;
    if (this.order.put(c.place ?? 0)) {
      this.write(text, secret, secret ? ttlOf(c, this.secretTtlMs) : 0);
    }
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

  // Takes the group's images or files: fetched into the app's folder of
  // received copies (the main page saves them where the user picks), one
  // image into the pasteboard too, unless a copy newer than the one at the
  // place over is there; then tells the engine it took them.
  private async take(copy: cbb.api.v1.ICopy, over: number): Promise<void> {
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
      await this.putImage(picture, over);
    }
    this.error = '';
    this.received = folder;
    this.last = files === 1 && picture.length > 0 ? t('last_image') : t('last_files', files);
    Errors.log(`clip: saved ${files} files of the group's copy`);
    this.onSaved(files);
  }

  // One image of the group into the pasteboard. The app's own write is no
  // copy: it notes the change and the image's key as the core compares it,
  // the hash of the file the group sent, so the button does not read it back.
  private async putImage(path: string, over: number): Promise<void> {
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
      if (!this.order.put(over)) {
        return;
      }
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

// An answer that this phone gives to the shared logic instead of the engine.
function refused(code: string, message: string, details: string): cbb.api.v1.Response {
  return new cbb.api.v1.Response({
    error: { code: code, kind: cbb.api.v1.Error.Kind.REFUSED, message: message, details: details }
  });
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
