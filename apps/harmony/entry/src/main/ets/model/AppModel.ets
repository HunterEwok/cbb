// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The app's one model: the phone's group and its member, the screens of the
// shared logic with what opens them (Flows.ets), the files that come and go,
// the person's confirmations, the group's settings and the app's own.

import { common } from '@kit.AbilityKit';
import { preferences } from '@kit.ArkData';
import { deviceInfo } from '@kit.BasicServicesKit';
import { fileIo } from '@kit.CoreFileKit';
import BuildProfile from 'BuildProfile';
import { cbb } from '../api/cbb';
import { deviceWords } from '../common/DeviceTexts';
import { saveToDownloads, saveToGallery, shareFiles } from '../common/Files';
import { Result } from '../core/Core';
import { failureOf, hex, unhex } from '../core/Engine';
import { Errors, Failure } from '../core/Errors';
import { forget, hasScreenLock, setOwnerConsent } from '../core/Keys';
import { Membership } from '../core/Membership';
import { osVersion, phoneName } from '../core/Phone';
import { Refusal, ScreenLogic } from '../core/ScreenLogic';
import { FL, HM, NT, PS } from '../core/Screens';
import { t } from '../core/Text';
import { Bugs } from './Bugs';
import { asksHere, Consent, KEEP_MS } from './Consent';
import { entry, uptime } from './Entry';
import { Events } from './Events';
import { FileDesk, OpenedFiles } from './FileDesk';
import { Flows } from './Flows';
import { Keyboard } from './Keyboard';
import { Device, levelOf, Member } from './Member';
import { Lot, Outbox, Source } from './Outbox';
import { Push } from './Push';
import { ScreenStore } from './ScreenStore';
import { dropShare, queuedShares } from './ShareQueue';

// What the person said once, which the screens of the shared logic open with.
const AGREED: string = 'internet_agreed';
const CLOSED: string = 'closed_notices';
// After so many defects of the logic the screens that are always open stay
// closed.
const MAX_DEFECTS: number = 10;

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
  // One line about the last action, and whether it failed: then with its
  // details when Errors.showDetails().
  @Trace message: string = '';
  @Trace failed: boolean = false;
  // Bumped when the user's arrangement of the tiles changes.
  @Trace arrangement: number = 0;
  @Trace deviceList: boolean = false;
  // A big screen's devices: orbit, tiles or list.
  @Trace wideLayout: string = 'orbit';
  @Trace errorDetails: boolean = false;
  // The switch for the advanced settings, as on the other phones.
  @Trace advanced: boolean = false;

  readonly member: Member = new Member();
  readonly consent: Consent = new Consent(asksHere(BuildProfile.DEBUG, () => this.isRoot(), () => this.isAdmin()));
  // The screens of the shared logic (docs/screens.md), whose requests go to the
  // engine.
  readonly logic: ScreenLogic = new ScreenLogic((request: cbb.api.v1.IRequest) => this.member.send(request));
  readonly screens: ScreenStore = new ScreenStore(this.logic,
    (button: string, work: () => Promise<void>) => this.consent.confirming(button, work));
  readonly flows: Flows = new Flows(this.screens, {
    inGroup: () => this.member.running,
    admin: () => this.isAdmin(),
    joined: () => this.member.joined(),
    refresh: () => this.member.refresh(),
    left: () => this.forgetGroup(),
    say: (text: string) => this.say(text),
    fail: (why: Failure) => this.fail(why)
  });
  // The files that came and those that go; there once init ran.
  @Trace files: FileDesk | undefined = undefined;
  readonly events: Events = new Events();
  // How the other devices wake this phone while the app is closed.
  readonly push: Push = new Push();
  // The bug report the app asks about in release mode (docs/core-api.md, "Bug reports").
  readonly bugs: Bugs = new Bugs();
  // The lab (docs/apps.md, "The lab"): the phone as a Bluetooth keyboard.
  readonly keyboard: Keyboard = new Keyboard();

  private dir: string = '';
  private prefs: preferences.Preferences | undefined = undefined;
  private sendingQueued: boolean = false;
  // The keys of an erased group are still in the key store.
  private oldKeys: boolean = false;
  // How sync over the internet stood at the first state after the message
  // came, which already shows what its action changed: once it stands
  // otherwise, the message goes off the screen.
  private messageIn: string = '';
  // The link that opened the app, until the person entered and the engine runs
  // the group of this phone: what it opens depends on that.
  private link: string = '';

  init(context: common.Context, prefs: preferences.Preferences): void {
    const dir = context.filesDir;
    this.dir = dir;
    this.prefs = prefs;
    this.events.init(prefs);
    this.bugs.init(this.member);
    this.push.init(prefs, async (token: cbb.api.v1.IHostPush) =>
      (await this.member.req({ hostPush: token }, 'engine: push')).failure);
    this.deviceList = prefs.getSync('device_list', false) as boolean;
    this.wideLayout = prefs.getSync('wide_layout', 'orbit') as string;
    this.advanced = prefs.getSync('advanced', false) as boolean;
    this.errorDetails = Errors.showDetails();
    const erased = Membership.eraseOld(dir);
    if (erased instanceof Failure) {
      this.fail(erased);
    } else if (erased) {
      this.oldKeys = true;
      Errors.log('group: the group of CBB 0.6 is erased');
    }
    const m = Membership.load(dir);
    if (m instanceof Membership) {
      this.membership = m;
      Errors.log(`group: ${m.groupTag()} as ${m.member.device}`);
    } else if (m !== undefined) {
      this.fail(m);
    }
    this.flows.home = this.membership !== undefined;
    setOwnerConsent(() => this.consent.owner());
    entry.init({ asks: hasScreenLock, ask: () => this.consent.enter(), entered: () => this.entered(), now: uptime });
    const files = new FileDesk(this.screens, new Outbox(Outbox.of(dir), context.applicationInfo.name), `${context.cacheDir}/opened`);
    files.failed = (why: Failure) => this.fail(why);
    files.waits = (ids: string[]) => {
      this.events.filesWait(ids);
    };
    this.files = files;
    this.screens.changed = (screen: cbb.api.v1.Screen) => this.changed(screen);
    this.screens.broke = (why: Failure) => this.broke(why);
    this.screens.refused = (screen: string, why: Failure) => this.flows.refused(screen, why);
    this.hear();
  }

  // What the member tells the app.
  private hear(): void {
    const m = this.member;
    m.onEvent = (e: cbb.api.v1.IEvent) => this.logic.event(e);
    m.onGone = () => this.logic.engineGone();
    m.onBack = () => this.logic.engineBack();
    m.onDevices = (devices: Device[]) => this.events.observe(devices);
    m.onFiles = (files: cbb.api.v1.IFiles) => {
      this.events.filesArrived(hex(files.id), files.origin?.name ?? '');
    };
    // The engine starts what broke again by itself; the user sees what
    // broke, the details only in debug mode.
    m.onPanic = (details: string) => this.panicked(details);
    // The engine runs a group, or this phone's role in it changed: the app
    // keeps where it stands in member.json, for the page it opens on.
    m.onGroup = () => this.fromEngine();
    m.onState = () => this.stateCame();
    m.onJoined = () => {
      this.push.opened();
    };
    m.notifies = () => this.push.allowed();
    m.onOver = () => this.over();
    m.onSaved = (count: number) => {
      if (!this.member.isForeground()) {
        this.events.post(count === 1 ? t('notify_saved_one') : t('notify_saved', count));
      }
    };
  }

  // The group as the engine runs it, kept in member.json when it changed.
  private fromEngine(): void {
    const m = this.member;
    if (!m.running || m.me.length === 0 || m.group.length === 0) {
      return;
    }
    const before = this.membership;
    const next = Membership.of(m.me, m.group, m.role === 'root');
    next.member.admin = m.role === 'admin';
    if (before !== undefined && before.member.device === next.member.device && before.member.group === next.member.group &&
      before.isRoot() === next.isRoot() && (before.member.admin === true) === (next.member.admin === true)) {
      return;
    }
    const failure = next.save(this.dir);
    if (failure !== undefined) {
      this.fail(failure);
      return;
    }
    this.membership = next;
    Errors.log(`group: ${next.groupTag()} as ${next.member.device}, ${m.role}`);
  }

  isAdmin(): boolean {
    return this.membership !== undefined && this.membership.isAdmin();
  }

  isRoot(): boolean {
    return this.membership !== undefined && this.membership.isRoot();
  }

  // Leaving means closing the group: this phone is the main device of a group
  // with other devices.
  closes(): boolean {
    return this.isRoot() && !this.member.groupClosed() && this.member.devices.some((d: Device) => d.self !== true);
  }

  // The message at the top of the page.

  say(text: string): void {
    this.message = text;
    this.failed = false;
    this.messageIn = '';
  }

  // logged: the failure is in the log already.
  fail(why: Failure, logged: boolean = false): void {
    this.say(logged ? Errors.said(why) : Errors.shown(why));
    this.failed = true;
  }

  private stateCame(): void {
    const now = `${this.member.awayOn}|${this.member.awayStatus}`;
    if (this.message.length > 0) {
      if (this.messageIn.length === 0) {
        this.messageIn = now;
      } else if (this.messageIn !== now) {
        this.say('');
      }
    }
    this.stay();
  }

  // The engine.

  // Opens the engine on the app's folder, which runs the group kept there.
  async startMember(): Promise<void> {
    if (this.oldKeys) {
      this.oldKeys = false;
      const gone = await forget();
      Errors.log(gone.ok === undefined ? `key: ${gone.failure?.details ?? ''}` : 'key: deleted the keys of the erased group');
    }
    const opening = !this.member.isOpen();
    await this.member.open(this.dir, phoneName());
    if (!this.member.isOpen()) {
      return;
    }
    if (opening) {
      // Reports that waited for the network go now.
      this.bugs.resend();
      if (this.membership !== undefined && this.member.over.length > 0) {
        // It was over while the app was not here.
        await this.over();
      }
    }
    if (this.member.running) {
      await this.sendQueued();
    }
  }

  async stopMember(): Promise<void> {
    await this.member.stop();
  }

  // The app comes to the front, behind the lock until the person enters.
  async front(): Promise<void> {
    entry.comes();
    const shown = this.shown();
    this.member.setForeground(true, entry.locked);
    entry.asksFirst();
    await shown;
  }

  // The app is no longer in front.
  hidden(): void {
    entry.left();
    this.consent.forget();
    this.member.setForeground(false);
  }

  private entered(): void {
    this.member.entered(Date.now() + KEEP_MS);
    this.follow();
  }

  // The app came to the screen: what the files' screen shows is fresh, and the
  // group too.
  async shown(): Promise<void> {
    await this.startMember();
    this.push.shown();
    await this.files?.start(this.member.running);
    await this.stay();
    this.follow();
  }

  // The system opened the app with a cbb:// link.
  linked(link: string): void {
    this.link = link;
    this.follow();
  }

  private follow(): void {
    if (this.link.length === 0 || entry.locked || !this.member.isOpen() || this.member.running !== (this.membership !== undefined)) {
      return;
    }
    const link = this.link;
    this.link = '';
    this.flows.open(link);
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
        if (!(await this.member.sendDropped(q.shared.text, q.shared.secret))) {
          break;
        }
        dropShare(q);
        Errors.log('share: sent what the Share menu kept');
      }
    } finally {
      this.sendingQueued = false;
    }
  }

  // The group is over for this phone: Start says why.
  private async over(): Promise<void> {
    Errors.log(`group: over for this phone (${this.member.over})`);
    await this.forgetGroup();
    this.flows.home = false;
    this.say('');
  }

  // Forgets the membership and the keys of a group that the engine has erased.
  // The engine opens again with the next member key, for the next group: a
  // phone that joined again with its old member key would share it with its old
  // device record, and removing that record revokes the key.
  private async forgetGroup(): Promise<void> {
    const over = this.member.over;
    await this.stopMember();
    const failure = Membership.remove(this.dir);
    if (failure !== undefined) {
      this.fail(failure);
      return;
    }
    Errors.log(`group: left ${this.membership?.groupTag() ?? ''}`);
    this.membership = undefined;
    this.events.forget();
    this.push.left();
    await this.stay();
    const gone = await forget();
    if (gone.ok === undefined) {
      this.fail(gone.failure as Failure);
      return;
    }
    Errors.log('key: deleted the keys of this phone');
    await this.startMember();
    if (!this.member.running) {
      this.member.over = over;
    }
  }

  // The screens of the shared logic.

  private changed(screen: cbb.api.v1.Screen): void {
    this.flows.changed(screen);
    if (screen.home?.agreed === true) {
      this.prefs?.putSync(AGREED, true);
      this.prefs?.flush();
    }
    if (screen.notices) {
      this.prefs?.putSync(CLOSED, (screen.notices.closed ?? []).join('\n'));
      this.prefs?.flush();
    }
    this.files?.changed(screen);
  }

  // A defect of the shared logic closed its screens: what shows them goes, and
  // the person reads why.
  private async broke(why: Failure): Promise<void> {
    this.flows.broke(why);
    this.files?.broke();
    this.fail(new Failure(t('something_cbb_broke'), why.details), true);
    await this.files?.start(this.member.running);
    await this.stay();
  }

  // HM and NT are open for as long as this phone is in a group. What the person
  // said in them once the app keeps, since the logic has no disk.
  async stay(): Promise<void> {
    for (const name of [HM.screen, NT.screen]) {
      const open = this.screens.get(name) !== undefined;
      if (!this.member.running) {
        if (open) {
          await this.screens.close(name);
        }
      } else if (!open && !this.screens.opens(name) && this.screens.defects < MAX_DEFECTS) {
        const closed = this.prefs?.getSync(CLOSED, '') as string | undefined ?? '';
        await this.screens.open({
          screen: name, agreed: this.prefs?.getSync(AGREED, false) === true,
          closed: closed.split('\n').filter((id: string) => id.length > 0)
        });
      }
    }
  }

  // Why the last step of a screen did not work, '' when it did. The cause is in
  // the log already.
  problem(screen: cbb.api.v1.IScreen | undefined): string {
    const unconfirmed = this.screens.unconfirmed(screen?.name ?? '');
    if (unconfirmed !== undefined) {
      return Errors.said(unconfirmed);
    }
    const e = screen?.problem;
    if (!screen || !e) {
      return '';
    }
    const f = failureOf(e, screen.name ?? '');
    const own = deviceWords(screen);
    const words = own.length > 0 ? own : screen.name === FL.screen && e.code === 'clip/files' ? t('files_not_saved') : f.message;
    return Errors.said(new Failure(words, f.details, f.code));
  }

  // Why files did not go to the device with this name.
  filesWhy(e: cbb.api.v1.IError, device: string): string {
    return Errors.said(failureOf(e, FL.screen, device));
  }

  // Mutes the device from its tile for forMs milliseconds, 0 for until it is
  // unmuted, or unmutes it (HM11).
  async mute(device: string, on: boolean, forMs: number = 0): Promise<void> {
    this.say('');
    await this.screens.press(HM.mute, HM.screen, { mute: { device: unhex(device), on: on, forMs: forMs } });
  }

  // Files.

  private caught(e: Object, text: string = 'error_generic'): void {
    this.fail(e instanceof Refusal ? e.failure : Errors.unexpected(t(text), e));
  }

  // Sends the files at these URIs to the device (FL10).
  async sendFiles(to: string, uris: string[]): Promise<void> {
    this.say('');
    try {
      await this.files?.send(to, uris.map((uri: string) => new Source(uri)));
    } catch (e) {
      this.caught(e as Object);
    }
  }

  // Pastes the chosen files on the device of PS.
  async pasteFiles(uris: string[], enter: boolean): Promise<boolean> {
    if (this.files === undefined) {
      return false;
    }
    this.say('');
    this.busy = true;
    try {
      const lot: Lot = await this.files.copy(uris.map((uri: string) => new Source(uri)));
      try {
        await this.screens.press(PS.files, PS.screen, { paste: { parts: lot.parts, enter: enter } });
      } finally {
        this.files.remove(lot);
      }
      return true;
    } catch (e) {
      this.caught(e as Object);
      return false;
    } finally {
      this.busy = false;
    }
  }

  // Pastes what was dropped on the tile of a device, with no screen of its own.
  async drop(device: string, text: string, uris: string[]): Promise<void> {
    this.say('');
    await this.screens.open({ screen: PS.screen, device: unhex(device) });
    let read = true;
    if (uris.length > 0) {
      read = await this.pasteFiles(uris, false);
    } else {
      await this.screens.press(PS.paste, PS.screen, { paste: { text: text } });
    }
    const screen = this.screens.get(PS.screen);
    const problem = this.problem(screen);
    if (read && screen?.paste?.done === true) {
      this.say(t('pasted'));
    } else if (read && problem.length > 0) {
      this.say(problem);
      this.failed = true;
    }
    await this.screens.close(PS.screen);
  }

  // The person's choice about the open files: to have them somewhere, or to
  // erase them. What did not work stays open, and the page says why.
  async filesDone(context: common.UIAbilityContext, open: OpenedFiles, button: string): Promise<void> {
    if (this.files === undefined || this.busy) {
      return;
    }
    this.busy = true;
    this.say('');
    try {
      const files = open.files();
      let done = true;
      if (button === FL.photos) {
        done = await entry.errand(() => saveToGallery(context, files));
      } else if (button === FL.saved) {
        done = await entry.errand(() => saveToDownloads(context, files));
      } else if (button === FL.share) {
        await entry.errand(() => shareFiles(context, files));
      }
      if (done) {
        await this.files.done(button);
      }
    } catch (e) {
      this.caught(e as Object, 'files_not_saved');
    } finally {
      this.busy = false;
    }
  }

  // Saves the files of the last copy of the group where the person picks.
  async saveReceived(context: common.Context): Promise<void> {
    const folder = this.member.received;
    this.say('');
    this.busy = true;
    try {
      const files = fileIo.listFileSync(folder, { recursion: false }).map((name: string) => {
        const part: cbb.api.v1.IMediaPart = { path: name, file: `${folder}/${name}` };
        return part;
      });
      if (files.length > 0 && await entry.errand(() => saveToDownloads(context, files))) {
        Errors.log(`files: saved ${files.length} of the group's copy`);
      }
    } catch (e) {
      this.caught(e as Object, 'files_not_saved');
    } finally {
      this.busy = false;
    }
  }

  // The settings of the group and of this phone that no screen has.

  // A change of the group's settings, which the person confirms.
  private async manage(reason: string, signs: boolean, request: cbb.api.v1.IRequest): Promise<boolean> {
    if (this.busy) {
      return false;
    }
    this.busy = true;
    this.say('');
    try {
      await this.consent.manage(reason, true, signs, async () => {
        const r = await this.member.req(request, 'settings');
        if (r.failure !== undefined) {
          throw new Refusal(r.failure);
        }
      });
      return true;
    } catch (e) {
      this.caught(e as Object);
      return false;
    } finally {
      this.busy = false;
      await this.member.refresh();
    }
  }

  async setKeyLevel(level: string): Promise<void> {
    if (await this.manage('reason_key_level', true, { groupKeyLevel: { level: levelOf(level) } })) {
      this.say(t('key_level_saved'));
    }
  }

  // Sets how long a copy or a secret lives for the whole group; the other is
  // left as it is.
  async setTtl(copyMs: number | undefined, secretMs: number | undefined): Promise<void> {
    const l: cbb.api.v1.IGroupLifetimes = {};
    if (copyMs !== undefined) {
      l.copyMs = copyMs;
    }
    if (secretMs !== undefined) {
      l.secretMs = secretMs;
    }
    if (await this.manage('reason_ttl', true, { groupLifetimes: l })) {
      this.say(t('key_level_saved'));
    }
  }

  // Whether the devices that admins bring come in without a question here.
  async setAdminsAlone(on: boolean): Promise<void> {
    await this.manage('change_whether_admins', true, { adminsAlone: { on: on } });
  }

  // How large the files may be that this phone sends or takes at once, after
  // the change if there is one.
  async limits(change?: cbb.api.v1.ISettingsSet): Promise<Result<cbb.api.v1.ISettings>> {
    const r = await this.member.req(change === undefined ? { settingsGet: {} } : { settingsSet: change }, 'settings');
    if (!r.ok?.settings) {
      return Result.failed<cbb.api.v1.ISettings>(r.failure ?? new Failure(t('error_broken'), 'settings: no answer'));
    }
    return Result.of<cbb.api.v1.ISettings>(r.ok.settings);
  }

  // The app's own settings.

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
    this.fail(new Failure(t('bug_broke_restarted'), details));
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
      this.fail(f);
    }
    this.arrangement++;
    return f === undefined;
  }
}

// The app's one model.
export const app: AppModel = new AppModel();
