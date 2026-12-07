// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What the pages show and do: the phone's group, its member, joining,
// adding devices, invitations, the admin's changes, changing the root with
// the recovery key, the settings. One for the app, as
// the Aurora app's App.

import { common } from '@kit.AbilityKit';
import { preferences } from '@kit.ArkData';
import { deviceInfo } from '@kit.BasicServicesKit';
import { cbb } from '../api/cbb';
import { Result } from '../core/Core';
import { fromBase64 } from '../core/Bytes';
import { failureOf, hex, unhex } from '../core/Engine';
import { Errors, Failure } from '../core/Errors';
import { ensure, forget } from '../core/Keys';
import { cardFailure, withCard } from '../common/YubiKey';
import { Membership } from '../core/Membership';
import { OS, osVersion, phoneName } from '../core/Phone';
import { t } from '../core/Text';
import { Bugs } from './Bugs';
import { Events } from './Events';
import { Invite } from './Invite';
import { Join } from './Join';
import { Joiner, PairWindow } from './Pairing06';
import { Keyboard } from './Keyboard';
import { Device, levelOf, Member } from './Member';
import { dropShare, queuedShares } from './ShareQueue';

// The root's duties (the attestations, the next period of the server
// keys) are due days ahead, so a look every few hours, and one a minute
// after the member starts, once it reached its peers, is plenty.
const DUTIES_EVERY_MS: number = 6 * 3600 * 1000;
const DUTIES_FIRST_MS: number = 60 * 1000;

// A device in the "who stays" list of a change of root.
export interface ChangeRow {
  device: string;
  name: string;
  os: string;
  outcome: string;
  frozen: boolean;
}

export interface ChangePreview {
  rows: ChangeRow[];
  waiting: boolean;
}

// What an admin's change answers that the pages read: the key level's
// devices below it, how many attestations were recorded, the watch's
// device ID in hex.
export interface ManageAnswer {
  recorded?: number;
  below?: string[];
  device?: string;
}

// What the process of a new group showed: its recovery sheet, or why it
// failed.
class Created {
  sheet?: cbb.api.v1.ProcessState.IShowRecovery;
  failure?: Failure;

  take(st: cbb.api.v1.ProcessState): void {
    if (st.showRecovery !== null && st.showRecovery !== undefined) {
      this.sheet = st.showRecovery;
    } else if (st.failed !== null && st.failed !== undefined) {
      const e = st.failed.error;
      this.failure = e !== null && e !== undefined ? failureOf(e, 'group') : new Failure(t('error_broken'), 'group: failed');
    }
  }
}

// An item of the main page: a device, or a collection of devices.
export class Tile {
  kind: string = 'device'; // device or collection
  device?: Device;
  id: string = '';
  name: string = '';
  devices: Device[] = [];
}

@ObservedV2
export class AppModel {
  @Trace membership: Membership | undefined = undefined;
  @Trace busy: boolean = false;
  // The last error as shown (with its details when Errors.showDetails()).
  @Trace error: string = '';
  // The other devices the main device's leave removes first, as the engine
  // named them; the page asks about them (leave).
  @Trace leaveRemoves: string[] = [];
  // The recovery sheet of the group the phone just made, shown once.
  @Trace recoveryText: string = '';
  @Trace recoveryModules: string[] = [];
  // The sheet's QR code text, which sealing it onto a YubiKey takes.
  recoveryQr: string = '';
  // The admins and hubs the key level set last does not let in.
  @Trace belowLevel: string[] = [];
  // Bumped when the user's arrangement of the tiles changes.
  @Trace arrangement: number = 0;
  @Trace deviceList: boolean = false;
  // A big screen's devices: orbit, tiles or list.
  @Trace wideLayout: string = 'orbit';
  @Trace errorDetails: boolean = false;
  // The switch for the advanced settings, as on the other phones.
  @Trace advanced: boolean = false;

  readonly member: Member = new Member();
  readonly join: Join = new Join();
  // Pairing in a group of 0.6: the admin's window and the new phone's joiner.
  readonly window: PairWindow = new PairWindow();
  readonly joiner: Joiner = new Joiner();
  readonly invite: Invite = new Invite();
  readonly events: Events = new Events();
  // The bug report the app asks about in release mode (docs/core-api.md, "Bug reports").
  readonly bugs: Bugs = new Bugs();
  // The lab (docs/apps.md, "The lab"): the phone as a Bluetooth keyboard.
  readonly keyboard: Keyboard = new Keyboard();

  private dir: string = '';
  private prefs: preferences.Preferences | undefined = undefined;
  private dutiesTimer: number = -1;
  // The engine's process of the group this phone made, until the person
  // kept its recovery sheet; and of a change of root under way.
  private creating: string = '';
  private changing: string = '';
  private sendingQueued: boolean = false;

  init(dir: string, prefs: preferences.Preferences): void {
    this.dir = dir;
    this.prefs = prefs;
    this.events.init(prefs);
    this.bugs.init(this.member);
    this.deviceList = prefs.getSync('device_list', false) as boolean;
    this.wideLayout = prefs.getSync('wide_layout', 'orbit') as string;
    this.advanced = prefs.getSync('advanced', false) as boolean;
    this.errorDetails = Errors.showDetails();
    const m = Membership.load(dir);
    if (m instanceof Membership) {
      this.membership = m;
      Errors.log(m.isBefore06() ? 'group: from before 0.6, which needs a new group' : `group: ${m.groupTag()} as ${m.member.device}`);
    } else if (m !== undefined) {
      this.show(Errors.shown(m));
    }
    this.member.onDevices = (devices: Device[]) => {
      this.events.observe(devices);
    };
    // The engine starts what broke again by itself; the user sees what
    // broke, the details only in debug mode (Errors.shown).
    this.member.onPanic = (details: string) => {
      this.panicked(details);
    };
    // The engine runs a group, or this phone's role in it changed: the app
    // keeps where it stands in member.json, for the page it opens on.
    this.member.onGroup = () => {
      this.fromEngine();
    };
    this.member.onSaved = (folder: string, count: number) => {
      this.events.post(count === 1 ? t('notify_saved_one') : t('notify_saved', count));
    };
    // A phone that joined: the engine runs the group now.
    this.joiner.onJoined = (group: string, device: string) => {
      this.keep(Membership.of06(device, group, false));
      this.startDuties();
    };
    // Joined from afar: the engine reaches the hub through the invitation's
    // guest tunnel, kept with the group, until the hub's offer comes.
    this.join.onJoined = (group: string, device: string) => {
      this.keep(Membership.of06(device, group, false));
      this.startDuties();
    };
  }

  // The group as the engine runs it, kept in member.json when it changed.
  private fromEngine(): void {
    const m = this.member;
    if (!m.running || m.me.length === 0 || m.group.length === 0) {
      return;
    }
    const before = this.membership;
    const next = Membership.of06(m.me, m.group, m.role === 'root');
    next.member.admin06 = m.role === 'admin';
    if (before !== undefined && before.member.device === next.member.device && before.member.group06 === next.member.group06 &&
      before.isRoot() === next.isRoot() && (before.member.admin06 === true) === (next.member.admin06 === true)) {
      return;
    }
    if (this.keep(next)) {
      Errors.log(`group: ${next.groupTag()} as ${next.member.device}, ${m.role}`);
    }
  }

  isAdmin(): boolean {
    return this.membership !== undefined && this.membership.isAdmin();
  }

  // As an admin of a group of 0.6: opens the member's pairing window.
  openWindow(): void {
    if (this.membership === undefined || !this.membership.isAdmin()) {
      return;
    }
    this.window.open(this.member);
  }

  // Without a group: joins a group of 0.6 by text, the six digits a window
  // of the group shows (the window announced at home), or a window's QR code
  // text, scanned or pasted.
  joinByWindow(text: string): void {
    if (this.membership !== undefined) {
      return;
    }
    const digits = text.replace(/\s/g, '');
    if (/^[0-9]{6}$/.test(digits)) {
      this.joiner.start(this.member, '', digits, phoneName());
    } else {
      this.joiner.start(this.member, text, '', phoneName());
    }
  }

  isRoot(): boolean {
    return this.membership !== undefined && this.membership.isRoot();
  }

  show(error: string): void {
    this.error = error;
  }

  // A group from before 0.6, which this version no longer runs (D-126).
  isBefore06(): boolean {
    return this.membership !== undefined && this.membership.isBefore06();
  }

  // Shows the made-up group (apps/ios/CBB/App/Showcase.swift) for the
  // store's and Huawei's pictures (docs/maintainers/store-pictures.md):
  // this phone as its root, with its watch; no engine opens, nothing is
  // kept, and the group kept in the app's files is left as it is.
  showcase(): void {
    const me = '5e1f0c2a9d4b7e31';
    const group = 'b7fe60c5a3d2f9e8';
    const version = AppStorage.get<string>('version') ?? '';
    const self: Device = {
      id: me, name: 'ewok-phone', role: 'phone', os: 'harmonyos', online: true, listed: true, mode: 'shared',
      keys: 'hardware', self: true, admin: true, root: true, version: version
    };
    const mac: Device = {
      id: 'a41c9e07d25b6f83', name: 'studio-mac', role: 'member', os: 'macos', online: true, listed: true,
      mode: 'shared', keys: 'hardware', admin: true, hub: true, caps: ['admin', 'dials', 'hub'], os_version: '26.1',
      version: version
    };
    const thinkpad: Device = {
      id: '0d93b2f6e81c4a57', name: 'thinkpad', role: 'member', os: 'linux', online: true, listed: true,
      mode: 'shared', keys: 'hardware', admin: true, os_version: 'Ubuntu 26.04', version: version
    };
    const watch: Device = {
      id: '3b6e91c0f47a2d58', name: 'ewok-watch', role: 'watch', os: 'harmonyos', online: true, listed: true,
      keys: 'hardware'
    };
    const pi: Device = {
      id: '72d0c94be3a15f68', name: 'pi4', role: 'member', os: 'linux', online: true, listed: true, mode: 'shared',
      keys: 'file', os_version: 'Raspberry Pi OS 13', version: version
    };
    const win: Device = {
      id: 'c7e2058a1f9d3b64', name: 'win-desk', role: 'member', os: 'windows', online: false, listed: true,
      mode: 'shared', keys: 'hardware', os_version: '11'
    };
    const deck: Device = {
      id: 'e58b14c3a6f0d927', name: 'steamdeck', role: 'member', os: 'linux', online: false, listed: true,
      mode: 'shared', keys: 'file', os_version: 'SteamOS 3.8'
    };
    this.membership = Membership.of06(me, group, true);
    this.member.showcase(me, group, [self, mac, thinkpad, watch, pi, win, deck], 'studio-mac');
    this.events.recent = ['pi4 joined the group.', 'thinkpad is an admin now.'];
    Errors.log('showcase: the made-up group');
  }

  // Opens the engine on the app's folder, which runs the group kept there,
  // with the timer of the root's duties. A group from before 0.6 stays as
  // it is until the person leaves it.
  async startMember(): Promise<void> {
    if (this.isBefore06() || this.member.isShowcase()) {
      return;
    }
    const opening = !this.member.isOpen();
    await this.member.open(this.dir, phoneName());
    if (opening && this.member.isOpen()) {
      // Reports that waited for the network go now.
      this.bugs.resend();
    }
    if (this.member.running) {
      this.startDuties();
      await this.sendQueued();
    }
  }

  // Sends what the Share menu kept for the app (ShareQueue.ets), oldest
  // first; what does not go now waits for the next time.
  private async sendQueued(): Promise<void> {
    if (this.sendingQueued) {
      return;
    }
    this.sendingQueued = true;
    try {
      for (const q of queuedShares(this.dir)) {
        if (!(await this.member.sendDropped(q.shared.text, q.shared.files, q.shared.types, q.shared.secret))) {
          break;
        }
        dropShare(q);
        Errors.log('share: sent what the Share menu kept');
      }
    } finally {
      this.sendingQueued = false;
    }
  }

  private startDuties(): void {
    if (this.dutiesTimer >= 0) {
      return;
    }
    this.dutiesTimer = setInterval(() => {
      this.duties();
    }, DUTIES_EVERY_MS);
    setTimeout(() => {
      this.duties();
    }, DUTIES_FIRST_MS);
  }

  async stopMember(): Promise<void> {
    clearInterval(this.dutiesTimer);
    this.dutiesTimer = -1;
    await this.member.stop();
  }

  // Makes a group of the phone's own, its root key the admin key in HUKS
  // (docs/protocol.md, section 3); the group runs at once.
  async makeGroup(): Promise<boolean> {
    if (this.busy || this.membership !== undefined) {
      return false;
    }
    this.busy = true;
    const failure = await this.newGroup();
    this.busy = false;
    if (failure !== undefined) {
      this.show(Errors.shown(failure));
      return false;
    }
    this.show('');
    this.startDuties();
    return true;
  }

  // A group of 0.6 (the engine's process create_group): the engine keeps it
  // in the app's files and runs it, and its recovery sheet is shown once
  // (pages/Recovery); the process ends once the person kept the sheet.
  private async newGroup(): Promise<Failure | undefined> {
    await this.member.open(this.dir, phoneName());
    if (!this.member.isOpen()) {
      return new Failure(this.member.error.length > 0 ? this.member.error : t('error_not_running'), 'group: no engine');
    }
    const root = await ensure('admin');
    if (root.ok === undefined) {
      return root.failure;
    }
    const keyed = await this.member.setGroupKey(new Uint8Array(fromBase64(root.ok.public)));
    if (keyed !== undefined) {
      return keyed;
    }
    const got = new Created();
    const opened = await this.member.openProcess({ createGroup: { name: phoneName() } }, 'group',
      (st: cbb.api.v1.ProcessState) => {
        got.take(st);
      });
    if (opened.ok === undefined) {
      return opened.failure;
    }
    const shown = got.sheet;
    if (got.failure !== undefined || shown === undefined) {
      this.member.closeProcess(opened.ok);
      return got.failure ?? new Failure(t('error_broken'), 'group: no recovery sheet');
    }
    this.creating = opened.ok;
    await this.member.checkGroup();
    if (this.membership === undefined) {
      return new Failure(t('error_broken'), 'group: the engine runs no group');
    }
    Errors.log(`group: made ${this.membership.groupTag()} as its root`);
    this.recoveryText = (shown.text ?? []).join('\n');
    this.recoveryModules = shown.modules ?? [];
    this.recoveryQr = shown.qr ?? '';
    return undefined;
  }

  startJoinByInvite(text: string): void {
    this.join.startInvite(this.member, text, phoneName());
  }

  startInvite(seconds: number): void {
    if (this.membership !== undefined) {
      this.invite.open(this.member, seconds);
    }
  }

  // An admin's change to a device (remove, rename, freeze, thaw,
  // make_admin) or command for it (mute, unmute, sync_on, sync_off; hub:
  // an admin computer a hub through the project's forwarder), signed with
  // the group's key; forMinutes: how long a mute or a sync off lasts, 0 for
  // until undone. True once the change is in the records or the device took
  // the command.
  async manage(action: string, device: string, name?: string, forMinutes?: number): Promise<boolean> {
    const id = unhex(device);
    const forMs = (forMinutes ?? 0) * 60000;
    let request: cbb.api.v1.IRequest;
    switch (action) {
      case 'remove':
        request = { membersRemove: { device: id } };
        break;
      case 'rename':
        request = { devicesDisplayName: { device: id, name: name ?? '' } };
        break;
      case 'freeze':
        request = { adminsFreeze: { device: id } };
        break;
      case 'thaw':
        request = { adminsThaw: { device: id } };
        break;
      case 'make_admin':
        request = { adminsMake: { device: id } };
        break;
      case 'hub':
        request = { awayServe: { device: id, on: true } };
        break;
      case 'hub_off':
        // The person saw whether the group keeps another hub.
        request = { awayServe: { device: id, on: false, force: true } };
        break;
      case 'mute':
        request = { commandSend: { device: id, mute: { forMs: forMs } } };
        break;
      case 'unmute':
        request = { commandSend: { device: id, unmute: {} } };
        break;
      case 'sync_off':
        request = { commandSend: { device: id, syncOff: { forMs: forMs } } };
        break;
      case 'sync_on':
        request = { commandSend: { device: id, syncOn: {} } };
        break;
      default:
        this.show(Errors.shown(new Failure(t('error_broken'), `manage: no action ${action}`)));
        return false;
    }
    return await this.runManage(request, `manage: ${action} ${device}`) !== undefined;
  }

  // Puts text where a computer's focus is (docs/design.md, "Remote paste"),
  // pasted or typed key by key, with Enter after it if asked; a secret
  // leaves no trace there. Signed with the group's key; true once the
  // computer took it.
  async pasteOn(device: string, text: string, method: string, enter: boolean, secret: boolean): Promise<boolean> {
    const a = await this.runManage({
      commandSend: { device: unhex(device), paste: { text: text, secret: secret, type: method === 'type', enter: enter } }
    }, `paste: on ${device}`);
    return a !== undefined;
  }

  // Pastes images or files where a computer's focus is (docs/protocol.md,
  // section 15): they go to the group as a copy, then a paste command names
  // it; the computer fetches it, puts it in its clipboard and presses the
  // paste keys. True once it took them.
  async pasteMedia(device: string, files: string[], types: string[], enter: boolean): Promise<boolean> {
    if (this.busy) {
      return false;
    }
    const made = await this.member.copyForPaste(files, types);
    if (made.ok === undefined) {
      this.show(Errors.shown(made.failure as Failure));
      return false;
    }
    const a = await this.runManage({
      commandSend: { device: unhex(device), paste: { copy: unhex(made.ok), enter: enter } }
    }, `paste: media on ${device}`);
    return a !== undefined;
  }

  async setGroupKeyLevel(level: string): Promise<void> {
    if (!this.isRoot()) {
      return;
    }
    const a = await this.runManage({ groupKeyLevel: { level: levelOf(level) } }, `key level: ${level}`);
    if (a !== undefined) {
      this.belowLevel = (a.groupKeyLevel?.below ?? []).map((d: cbb.api.v1.IDeviceRef) => {
        const n = d.name ?? '';
        return n.length > 0 ? n : this.member.nameOf(hex(d.id));
      });
    }
  }

  // Sets how long a copy or a secret lives for the whole group (D-129);
  // the other is left as it is.
  async setGroupTtl(ttlMs: number | undefined, secretTtlMs: number | undefined): Promise<void> {
    const l: cbb.api.v1.IGroupLifetimes = {};
    if (ttlMs !== undefined) {
      l.copyMs = ttlMs;
    }
    if (secretTtlMs !== undefined) {
      l.secretMs = secretTtlMs;
    }
    await this.runManage({ groupLifetimes: l }, 'lifetimes');
  }

  // The sheet is shown once; nothing of the key stays in the app. The
  // creation of the group ends with it.
  forgetRecovery(): void {
    this.recoveryText = '';
    this.recoveryModules = [];
    this.recoveryQr = '';
    const p = this.creating;
    this.creating = '';
    if (p.length > 0) {
      this.member.answer({ process: p, saved: true }, 'group: sheet kept').then((f: Failure | undefined) => {
        if (f !== undefined) {
          Errors.log(`group: ending the creation: ${f.details}`);
        }
        this.member.closeProcess(p);
      });
    }
  }

  // Waits for a YubiKey plugged in or held to the phone, with nothing done
  // on it, before its PIN is asked: true when it is on USB, false over NFC,
  // undefined with the failure shown.
  async findCard(context: common.UIAbilityContext): Promise<boolean | undefined> {
    if (this.busy) {
      return undefined;
    }
    const run = await withCard(context, async (transport: string) => transport);
    if (run.failure !== undefined) {
      this.show(Errors.shown(run.failure));
      return undefined;
    }
    this.show('');
    return run.answer === 'ccid_bulk';
  }

  // Answers the process p with the YubiKey held to the phone or plugged in
  // and its PIN: the engine speaks PIV with it (host.transmit). Answers the
  // failure to show, undefined when the card did it.
  private async answerCard(context: common.UIAbilityContext, p: string, pin: string, what: string,
    plugged: () => void): Promise<Failure | undefined> {
    let failure: Failure | undefined = undefined;
    const run = await withCard(context, async (transport: string) => {
      failure = await this.member.answer({ process: p, card: { pin: pin, transport: transport } }, what);
      return '';
    }, plugged);
    if (run.failure !== undefined) {
      return run.failure;
    }
    const f = failure as Failure | undefined;
    return f !== undefined ? cardFailure(f) : undefined;
  }

  // Seals the sheet's recovery key onto a YubiKey held to the phone or
  // plugged in, after its PIN, into its first empty retired slot, named for
  // this group (docs/protocol.md, "The recovery key on a YubiKey (0.6)").
  // The creation of the group ends with it. Answers what to tell the
  // person, empty with the failure shown.
  async sealOnCard(context: common.UIAbilityContext, pin: string,
    plugged: () => void = () => {}): Promise<string> {
    const p = this.creating;
    if (p.length === 0 || this.busy) {
      return '';
    }
    this.busy = true;
    const failure = await this.answerCard(context, p, pin, 'yubikey: seal', plugged);
    this.busy = false;
    if (failure !== undefined) {
      this.show(Errors.shown(failure));
      return '';
    }
    Errors.log('yubikey: sealed the recovery key');
    this.creating = '';
    this.member.closeProcess(p);
    this.show('');
    return t('yubikey_sealed');
  }

  // Starts moving the group's root to this phone with the recovery key on a
  // YubiKey held to the phone, after its PIN and a touch: the engine opens
  // it for this change only. True once the card gave it, else the failure
  // shows.
  async openCard(context: common.UIAbilityContext, pin: string, plugged: () => void = () => {}): Promise<boolean> {
    if (this.busy) {
      return false;
    }
    this.busy = true;
    const p = await this.openChange();
    if (p === undefined) {
      this.busy = false;
      return false;
    }
    const failure = await this.answerCard(context, p, pin, 'yubikey: open', plugged);
    this.busy = false;
    if (failure !== undefined) {
      this.cancelChangeRoot();
      this.show(Errors.shown(failure));
      return false;
    }
    this.show('');
    return true;
  }

  // A new change of root (the engine's process change_root), an earlier
  // one ended; undefined with the failure shown.
  private async openChange(): Promise<string | undefined> {
    this.cancelChangeRoot();
    if (!this.member.running) {
      return undefined;
    }
    const opened = await this.member.openProcess({ changeRoot: {} }, 'change root', () => {});
    if (opened.ok === undefined) {
      this.show(Errors.shown(opened.failure as Failure));
      return undefined;
    }
    this.changing = opened.ok;
    return opened.ok;
  }

  // The state the change of root shows now.
  private async changeState(): Promise<cbb.api.v1.IProcessState | Failure> {
    const r = await this.member.req({ processNext: { process: this.changing, version: 0, timeoutMs: 0 } },
      'change root: state');
    if (r.ok === undefined) {
      return r.failure as Failure;
    }
    const st = r.ok.processState;
    if (st === null || st === undefined) {
      return new Failure(t('error_broken'), 'change root: no state');
    }
    const f = st.failed;
    if (f !== null && f !== undefined) {
      const e = f.error;
      return e !== null && e !== undefined ? failureOf(e, 'change root') : new Failure(t('error_broken'), 'change root: failed');
    }
    return st;
  }

  // Who stays after this phone becomes the root with the recovery key,
  // leaveOut unticked: the sheet's QR code text ({qr}) or its lines
  // ({text}), or the card that gave it ({card}, openCard); undefined with
  // the failure shown. Nothing is signed.
  async changePreview(recovery: Record<string, Object>, leaveOut: string[]): Promise<ChangePreview | undefined> {
    if (!this.member.running) {
      return undefined;
    }
    // The sheet opens a new change once; the list asked again, with other
    // devices left out, goes to the change under way, past its sheet.
    if (this.changing.length === 0) {
      const p = await this.openChange();
      if (p === undefined) {
        return undefined;
      }
      const sheet: cbb.api.v1.ProcessAnswer.ISheet = recovery['qr'] !== undefined ? { qr: recovery['qr'] as string } :
        { text: (recovery['text'] ?? '') as string };
      const f = await this.member.answer({ process: p, sheet: sheet }, 'change root: sheet');
      if (f !== undefined) {
        this.cancelChangeRoot();
        this.show(Errors.shown(f));
        return undefined;
      }
    }
    const left = await this.member.answer({ process: this.changing, leaveOut: { devices: leaveOut.map((d: string) => unhex(d)) } },
      'change root: leave out');
    if (left !== undefined) {
      this.show(Errors.shown(left));
      return undefined;
    }
    const st = await this.changeState();
    if (st instanceof Failure) {
      this.show(Errors.shown(st));
      return undefined;
    }
    const preview = st.preview;
    if (preview === null || preview === undefined) {
      this.show(Errors.shown(new Failure(t('error_broken'), 'change root: no preview')));
      return undefined;
    }
    this.show('');
    return {
      rows: (preview.rows ?? []).map((r: cbb.api.v1.ProcessState.Preview.IRow): ChangeRow => {
        const id = hex(r.device?.id);
        const n = r.device?.name ?? '';
        return {
          device: id, name: n.length > 0 ? n : this.member.nameOf(id), os: r.os ?? '', outcome: r.outcome ?? '',
          frozen: r.outcome === 'frozen'
        };
      }),
      waiting: preview.waiting === true
    };
  }

  // Makes this phone the group's root as the last preview showed it (rule
  // 33): the admin key in HUKS, behind the fingerprint, the face or the
  // PIN, becomes the root key, and the engine signs the change with the
  // recovery key and the new root's first records with that key. The
  // person's yes covers an earlier change whose records never came, which
  // the page asks about first (overWaiting).
  async changeRoot(recovery: Record<string, Object>, leaveOut: string[], overWaiting: boolean): Promise<boolean> {
    const m = this.membership;
    const p = this.changing;
    if (m === undefined || m.isRoot() || this.busy || !this.member.running || p.length === 0) {
      return false;
    }
    this.busy = true;
    const key = await ensure('admin');
    if (key.ok === undefined) {
      this.busy = false;
      this.show(Errors.shown(key.failure as Failure));
      return false;
    }
    let failure = await this.member.setGroupKey(new Uint8Array(fromBase64(key.ok.public)));
    if (failure === undefined) {
      failure = await this.member.answer({ process: p, confirm: true }, 'change root: confirm');
    }
    if (failure === undefined) {
      const st = await this.changeState();
      if (st instanceof Failure) {
        failure = st;
      }
    }
    this.busy = false;
    if (failure !== undefined) {
      await this.member.setGroupKey(m.isAdmin() ? new Uint8Array(fromBase64(key.ok.public)) : new Uint8Array(0));
      this.show(Errors.shown(failure));
      return false;
    }
    this.changing = '';
    await this.member.closeProcess(p);
    await this.member.checkGroup();
    Errors.log(`change root: this phone is the group's root now, by the recovery key${overWaiting ? ', over an earlier change' : ''}`);
    this.show('');
    return true;
  }

  // Ends a change of root the person left.
  cancelChangeRoot(): void {
    const p = this.changing;
    this.changing = '';
    if (p.length > 0) {
      this.member.closeProcess(p);
    }
  }

  // Makes the watch an admin as the root (devices.add_watch) with the admin
  // key it made, key its SubjectPublicKeyInfo in base64: the watch's device
  // ID in hex.
  async addWatch(key: string, name: string): Promise<ManageAnswer | undefined> {
    if (!this.isRoot()) {
      return undefined;
    }
    const a = await this.runManage({ devicesAddWatch: { key: new Uint8Array(fromBase64(key)), name: name, os: OS } },
      'watch: add');
    return a !== undefined ? { device: hex(a.devicesAddWatch?.device?.id) } : undefined;
  }

  // Sends an admin's request, which the group's key signs after the user's
  // consent. Shows a failure (quiet: only logs it) and answers undefined.
  private async runManage(request: cbb.api.v1.IRequest, what: string,
    quiet?: boolean): Promise<cbb.api.v1.Response | undefined> {
    const m = this.membership;
    if (m === undefined || !m.isAdmin() || !this.member.running) {
      this.show(Errors.shown(new Failure(t('error_not_admin'), `${what}: not an admin or no group`)));
      return undefined;
    }
    if (this.busy) {
      return undefined;
    }
    this.busy = true;
    const a: Result<cbb.api.v1.Response> = await this.member.manage(request, what);
    this.busy = false;
    let failure = a.failure;
    // A command the device refused answers with its status and reason.
    const sent = a.ok?.commandSend;
    const target = request.commandSend?.device ?? request.awayServe?.device;
    const name = target !== null && target !== undefined ? this.member.nameOf(hex(target)) : '';
    if (failure === undefined && sent !== null && sent !== undefined && sent.status !== cbb.api.v1.CommandStatus.DONE) {
      const status = cbb.api.v1.CommandStatus[sent.status ?? 0] ?? String(sent.status ?? 0);
      if (sent.status === cbb.api.v1.CommandStatus.REFUSED_BY_TARGET) {
        failure = new Failure(refusal(sent.why ?? '', name), `${what}: ${status}: ${sent.why ?? ''}: ${sent.reason ?? ''}`);
      } else {
        failure = new Failure(t('error_command_refused'), `${what}: ${status}: ${sent.reason ?? ''}`);
      }
    }
    // A hub command the computer refused: the engine's code command/<word>.
    if (failure !== undefined && failure.code.startsWith('command/')) {
      const word = failure.code.substring('command/'.length);
      failure = new Failure(refusal(word === 'refused' ? '' : word, name), `${what}: ${failure.code}: ${failure.engineDetails}`,
        failure.code, failure.engineDetails);
    }
    if (failure !== undefined) {
      if (quiet === true) {
        Errors.log(`${what}: ${failure.message} (${failure.details})`);
      } else {
        this.show(Errors.shown(failure));
      }
      return undefined;
    }
    Errors.log(what);
    if (quiet !== true) {
      this.show('');
    }
    return a.ok;
  }

  // The root's duties, quietly: only the log says. It records what the
  // Android phones' attestations show (docs/protocol.md, section 17), with
  // the revocation list, and signs the next period of the server keys.
  private async duties(): Promise<void> {
    if (this.busy || !this.isRoot() || !this.member.running) {
      return;
    }
    if (await this.member.attestPending() > 0) {
      const r = await this.runManage({ hostAttestVerify: {} }, 'attest', true);
      const recorded = r?.hostAttestVerify?.recorded ?? 0;
      if (recorded > 0) {
        Errors.log(`attest: recorded what ${recorded} attestations show`);
      }
    }
    // The root key signs the next period of the group's server keys
    // (docs/protocol.md, section 18) when it is due.
    if (this.member.periodDue) {
      if (await this.runManage({ hostPeriod: {} }, 'servers: period', true) !== undefined) {
        Errors.log('servers: signed the next period of the server keys');
        this.member.periodDue = false;
      }
    }
  }

  // The root sets the group's relay, where every device meets the others:
  // the address with its key's pin, the project's with the key 'default',
  // or none with both empty. Shows why not.
  async setRelay(relay: string, key: string): Promise<boolean> {
    if (!this.isRoot()) {
      this.show(Errors.shown(new Failure(t('relay_by_root'), 'relay: only the root sets the group\'s relay')));
      return false;
    }
    const relays: string[] = relay.length === 0 ? [] : key === 'default' ? ['default'] : [`${relay} ${key}`];
    const a = await this.runManage({ awayRelays: { relays: relays, consent: true } }, 'relay');
    if (a === undefined) {
      return false;
    }
    Errors.log(relays.length > 0 ? `relay: the group meets at ${relay}` : 'relay: the group meets at no relay');
    this.show('');
    return true;
  }

  // Keeps next as the membership, or shows why it could not.
  private keep(next: Membership): boolean {
    const failure = next.save(this.dir);
    if (failure !== undefined) {
      this.show(Errors.shown(failure));
      return false;
    }
    this.membership = next;
    return true;
  }

  // Leaves the group on this phone: the engine deletes the group's files
  // (the main device removes the others first, see below), and the app
  // the membership and the keys (D-83); for a group from before 0.6, its old
  // files too, which only this choice deletes (D-126). The group still
  // lists the phone until an admin removes it.
  //
  // The main device of a group with other devices leaves only removingAll:
  // a leave without it fills leaveRemoves with the devices the engine named,
  // which the page asks about.
  async leave(removingAll: boolean = false): Promise<boolean> {
    if (this.busy) {
      return false;
    }
    this.leaveRemoves = [];
    const left = await this.member.leave(removingAll);
    if (left.others.length > 0) {
      this.leaveRemoves = left.others;
      return false;
    }
    if (left.failure !== undefined) {
      this.show(Errors.shown(left.failure));
      return false;
    }
    await this.stopMember();
    const failure = Membership.remove(this.dir);
    if (failure !== undefined) {
      this.show(Errors.shown(failure));
      return false;
    }
    Errors.log(`group: left ${this.membership?.groupTag() ?? ''}`);
    this.membership = undefined;
    this.events.forget();
    this.show('');
    // A phone that joined again with its old member key would share it with
    // its old device record, and removing that record revokes the key; the
    // next key is made at the next join.
    this.busy = true;
    const gone = await forget();
    this.busy = false;
    if (gone.ok === undefined) {
      this.show(Errors.shown(gone.failure as Failure));
      return false;
    }
    Errors.log('key: deleted the member and admin keys');
    // The engine opens again with the next member key, for the next join.
    await this.startMember();
    if (left.missed.length > 0) {
      this.show(t('left_removing_missed', left.missed.join(', ')));
    }
    return true;
  }

  setErrorDetails(on: boolean): void {
    Errors.setShowDetails(on);
    this.errorDetails = Errors.showDetails();
  }

  setAdvanced(on: boolean): void {
    this.advanced = on;
    this.prefs?.putSync('advanced', on);
    this.prefs?.flush();
  }

  // The engine broke and started what broke again (docs/api.md, "Errors and
  // logs"): the app files it with the engine; in release mode the app asks
  // to send the report, in debug mode the error shows whole and nothing is
  // asked.
  private panicked(details: string): void {
    this.show(Errors.shown(new Failure(t('bug_broke_restarted'), details)));
    this.bugs.file({
      kind: 'panic', error: { code: 'panic', message: 'Something in CBB broke, and it started again.', details: details },
      model: deviceInfo.productModel, arch: deviceInfo.abiList,
      names: this.member.devices.map((d: Device) => d.name)
    }, !Errors.showDetails());
  }

  setDeviceList(on: boolean): void {
    this.deviceList = on;
    this.prefs?.putSync('device_list', on);
    this.prefs?.flush();
  }

  setWideLayout(layout: string): void {
    this.wideLayout = layout;
    this.prefs?.putSync('wide_layout', layout);
    this.prefs?.flush();
  }

  // Whether the user closed a tip shown until closed once, and closing it.
  tipClosed(name: string): boolean {
    return this.prefs !== undefined && this.prefs.getSync(name, false) as boolean;
  }

  closeTip(name: string): void {
    this.prefs?.putSync(name, true);
    this.prefs?.flush();
  }

  // Whether the user changed the tiles' order (the member's view).
  hasArrangement(): boolean {
    return this.member.view.custom === true;
  }

  // The member's devices in the user's order and collections as the member
  // keeps them (docs/apps.md, "What the member shows"); this phone first
  // until the user moves it. Each device as the member's devices list it,
  // or as the view gives it.
  arranged(devices: Device[]): Tile[] {
    const byId = new Map<string, Device>();
    devices.forEach((d: Device) => {
      byId.set(d.id, d);
    });
    if (!this.member.viewed) {
      // The group's order, so the devices still show.
      return devices.map((d: Device) => {
        const tile = new Tile();
        tile.device = d;
        return tile;
      });
    }
    const device = (d: Device): Device => byId.get(d.id) ?? d;
    const view: Tile[] = [];
    for (const item of this.member.view.tiles) {
      const tile = new Tile();
      if (item.device !== undefined) {
        tile.device = device(item.device);
      } else if (item.collection !== undefined) {
        tile.kind = 'collection';
        tile.id = item.collection.id;
        tile.name = item.collection.name;
        tile.devices = item.collection.devices.map(device);
      } else {
        continue;
      }
      view.push(tile);
    }
    return view;
  }

  // Sends a change of the arrangement to the member, which keeps it
  // ("move", "into", "out", "new", "rename", "ungroup", "reset").
  async arrange(op: Record<string, Object>): Promise<boolean> {
    const f = await this.member.arrange(op);
    if (f !== undefined) {
      this.show(Errors.shown(f));
    }
    this.arrangement++;
    return f === undefined;
  }
}

// The app's one model.
export const app: AppModel = new AppModel();

// What to do about a command a device refused, by the catalogue's word
// (docs/reference/errors.md, "Refused commands"), with the device by name;
// the device's own text goes to the log and the details.
export function refusal(why: string, device: string): string {
  const d = device.length > 0 ? device : t('refused_device');
  const known = ['paste_off', 'enter_off', 'console_off', 'app_closed', 'no_target', 'locked', 'busy', 'too_many',
    'secrets_stopped', 'copy_missing', 'action_off', 'action_missing', 'action_not_for_you', 'action_key_in_file',
    'hub_off', 'not_a_hub', 'no_command'];
  return t(known.includes(why) ? `refused_${why}` : 'refused_other', d);
}
