// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What opens the screens of the shared logic that lie over Start and Home, and
// what follows once each of them is over (docs/scenario.md): a device joins
// (AD, IN, JN, JI), a group is made (CR), it moves here (MV), this phone
// leaves it (LV), and its server (SV). What may be done on them and when is
// the shared logic's (docs/screens.md).

import { cbb } from '../api/cbb';
import { failureOf } from '../core/Engine';
import { Errors, Failure } from '../core/Errors';
import { AD, CR, IN, JI, JN, LV, MV } from '../core/Screens';
import { can } from '../core/ScreenLogic';
import { t } from '../core/Text';
import { cameraHere } from '../common/Scan';
import { codeButton, joiningScreen } from '../components/JoiningView';
import { leaveButton, leaveCovers } from '../components/LeaveQuestion';
import { isServerLink } from '../components/ServerForm';
import { ScreenStore } from './ScreenStore';

// What the flows need of the app.
export interface FlowsHost {
  // This phone is in a group, and may change it.
  inGroup: () => boolean;
  admin: () => boolean;
  // The engine runs a group that this phone made or joined, or that came back
  // on it.
  joined: () => Promise<void>;
  // Reads how the group stands.
  refresh: () => Promise<void>;
  // The engine erased the group that this phone left: the rest of it goes.
  left: () => Promise<void>;
  // One line about the last action, '' for none; and why one failed.
  say: (text: string) => void;
  fail: (why: Failure) => void;
}

// A screen of a device that joins, as the app opens it: with the code of a
// link, or about the new device that a notice names.
export class Joins {
  readonly screen: string;
  readonly code: string;
  readonly request: string;

  constructor(screen: string, code: string = '', request: string = '') {
    this.screen = screen;
    this.code = code;
    this.request = request;
  }
}

// What SV opens with: a link opens it, or what WH advises.
export class ServerOpens {
  readonly link: string;

  constructor(link: string = '') {
    this.link = link;
  }
}

// What the sheet of LV shows: nothing, the next question, or why the last yes
// did nothing.
export enum Leaves {
  NO,
  ASKS,
  FAILED
}

const Joining = cbb.api.v1.JoiningScreen.Step;
const Create = cbb.api.v1.CreateScreen.Step;
const Move = cbb.api.v1.MoveScreen.Step;
const Leave = cbb.api.v1.LeaveScreen.Step;

@ObservedV2
export class Flows {
  // Home shows, and not Start.
  @Trace home: boolean = false;
  @Trace busy: boolean = false;
  // The screen of a device that joins that is open.
  @Trace joins: Joins | undefined = undefined;
  // The one that a link opens; Start shows its notice first.
  @Trace linked: Joins | undefined = undefined;
  @Trace server: ServerOpens | undefined = undefined;
  // The group was just made here: "+" is highlighted until its first press or
  // until the app closes, and never again (CR6).
  @Trace highlightAdd: boolean = false;
  // CR is open, and the recovery key of the group being made, shown once until
  // the person is done with it.
  @Trace creates: boolean = false;
  @Trace newKey: cbb.api.v1.ProcessState.IShowRecovery | undefined = undefined;
  // MV is open, and the new recovery key that the move made.
  @Trace moves: boolean = false;
  @Trace movedKey: cbb.api.v1.ProcessState.IShowRecovery | undefined = undefined;
  // What runs while the phone leaves or closes the group, as "Leaving the
  // group…": it covers every other screen. '' for nothing.
  @Trace covering: string = '';
  @Trace leaves: Leaves = Leaves.NO;

  private readonly screens: ScreenStore;
  private readonly host: FlowsHost;
  // What waits until CR is over, with the group made or not.
  private made: ((made: boolean) => void) | undefined = undefined;
  // The key goes to a YubiKey: its sheet stays to be printed too.
  private seals: boolean = false;
  private joiningEnds: boolean = false;
  // How many devices this phone let in since the app started.
  added: number = 0;
  // What follows once the group is here, and once it is left or closed.
  private moving: Promise<void> | undefined = undefined;
  private leaving: Promise<void> | undefined = undefined;

  constructor(screens: ScreenStore, host: FlowsHost) {
    this.screens = screens;
    this.host = host;
  }

  // A device that joins.

  // Opens such a screen. A phone without a group that adds a device makes the
  // group first.
  async join(it: Joins): Promise<void> {
    const open = this.joins;
    this.joins = it;
    if (it.screen === AD.screen || it.screen === IN.screen) {
      this.highlightAdd = false;
    }
    if (open?.screen === it.screen && this.screens.get(it.screen) !== undefined) {
      // A link, while the screen is open.
      await this.giveCode(it);
    } else if (!(await this.openJoining(it))) {
      this.joins = undefined;
    }
  }

  // False when the group was not made.
  private async openJoining(it: Joins): Promise<boolean> {
    this.host.say('');
    if (it.screen === AD.screen && !this.host.inGroup() && !(await this.makeGroup())) {
      return false;
    }
    await this.screens.open({
      screen: it.screen, request: it.request,
      camera: cameraHere() ? cbb.api.v1.ScreenOpen.Camera.FIRST : cbb.api.v1.ScreenOpen.Camera.CAMERA_UNSPECIFIED
    });
    await this.giveCode(it);
    return true;
  }

  // Hands the code of a link to the open screen.
  private async giveCode(it: Joins): Promise<void> {
    if (it.code.length > 0) {
      await this.screens.press(codeButton(it.screen), it.screen, { code: it.code });
    }
  }

  // The device is in the group: this phone, or one that it let in.
  private async joiningDone(screen: cbb.api.v1.Screen): Promise<void> {
    const name = screen.joining?.name ?? '';
    const here = screen.name === JN.screen || screen.name === JI.screen;
    if (here) {
      await this.host.joined();
    } else {
      this.added++;
      await this.host.refresh();
    }
    this.joins = undefined;
    await this.screens.close(screen.name);
    if (here) {
      this.home = true;
    }
    if (screen.name === JI.screen) {
      this.host.say(t('invitation_joined'));
    } else if (!here) {
      this.host.say(screen.name === AD.screen && name.length > 0 ? t('event_added', name) : t('invite_admitted'));
    }
  }

  // The person left the screen. A phone that made its group for a new device
  // goes Home now.
  async leaveJoining(): Promise<void> {
    const it = this.joins;
    if (it === undefined) {
      return;
    }
    this.joins = undefined;
    await this.screens.close(it.screen);
    if (this.host.inGroup()) {
      this.home = true;
    }
  }

  // A cbb:// link that the system opened in the app (docs/scenario.md, ST7 and
  // SV6).
  open(link: string): void {
    const text = link.trim();
    if (isServerLink(text)) {
      if (this.host.inGroup()) {
        this.server = new ServerOpens(text);
      } else {
        this.host.say(t('link_server_open'));
      }
      return;
    }
    const screen = joiningScreen(text);
    if (screen.length === 0) {
      Errors.log(`a link this app does not open: ${text.split('?')[0].split('#')[0]}`);
      return;
    }
    if (screen === AD.screen) {
      if (this.host.inGroup() && !this.host.admin()) {
        this.host.say(t('join_on_main'));
        return;
      }
    } else if (this.home) {
      this.host.say(t('invitation_has_group'));
      return;
    }
    const joins = new Joins(screen, text);
    if (this.home || screen === AD.screen || this.joins !== undefined) {
      // There is nothing to read first.
      this.join(joins);
    } else {
      this.linked = joins;
    }
  }

  // Making a group.

  // Start's Create a group: makes the group and shows its recovery key; the
  // phone goes Home once the person is done with it, and Add a device is a
  // button there.
  async createGroup(): Promise<void> {
    if (this.host.inGroup() || this.creates || this.busy) {
      return;
    }
    this.host.say('');
    if (await this.makeGroup()) {
      this.home = true;
      this.highlightAdd = true;
    }
  }

  // Opens CR, and returns once the phone is in the group that it made and the
  // person is done with the recovery key, or once there is no group.
  private async makeGroup(): Promise<boolean> {
    const over = new Promise<boolean>((resolve) => {
      this.made = resolve;
    });
    this.creates = true;
    await this.screens.open({ screen: CR.screen });
    const made = await over;
    if (made) {
      await this.host.refresh();
    }
    return made;
  }

  private changedCreate(screen: cbb.api.v1.Screen): void {
    const create = screen.create;
    if (!create) {
      return;
    }
    if (create.key) {
      this.newKey = create.key;
    }
    if (create.step === Create.DONE && this.made !== undefined) {
      const stays = this.seals;
      this.host.joined().then(() => {
        if (!stays) {
          this.createEnded(true);
        }
      });
    } else if (create.step === Create.OVER) {
      this.createEnded(false, screen.problem ? failureOf(screen.problem, CR.screen) :
        new Failure(t('error_broken'), 'create: the group was not made'));
    }
  }

  // The screen goes, and with it the recovery key. why says what kept the group
  // from being made; nothing when the person left.
  createEnded(made: boolean, why?: Failure): void {
    const waits = this.made;
    if (waits === undefined) {
      return;
    }
    this.made = undefined;
    this.creates = false;
    this.newKey = undefined;
    this.screens.close(CR.screen).then(() => {
      if (why !== undefined) {
        this.host.fail(why);
      }
      waits(made);
    });
  }

  // The person kept the recovery key of the group being made, or with kept
  // false goes on without it, and the group is made. The sheet stays after an
  // error, since no group was made and the answer can be given again.
  async newKeyDone(kept: boolean): Promise<void> {
    if (this.busy) {
      return;
    }
    if (this.screens.get(CR.screen)?.create?.step === Create.DONE) {
      this.createEnded(true);
      return;
    }
    await this.pressing(kept ? CR.keySaved : CR.keySkip, CR.screen);
  }

  // Writes the recovery key of the group being made to a YubiKey; true once it
  // is there, and the group with it.
  async sealNewKey(pin: string): Promise<boolean> {
    if (this.busy) {
      return false;
    }
    this.seals = true;
    try {
      await this.pressing(CR.keyCard, CR.screen, { card: { pin: pin } });
    } finally {
      this.seals = false;
    }
    return this.sealed(this.screens.get(CR.screen)?.create?.step === Create.DONE);
  }

  private sealed(done: boolean): boolean {
    if (done) {
      this.host.say(t('yubikey_sealed'));
    }
    return done;
  }

  private async pressing(button: string, on: string, given: cbb.api.v1.IScreenPress = {}): Promise<void> {
    this.busy = true;
    this.host.say('');
    try {
      await this.screens.press(button, on, given);
    } finally {
      this.busy = false;
    }
  }

  // Moving the group here.

  async openMove(): Promise<void> {
    if (this.moves) {
      return;
    }
    this.host.say('');
    this.movedKey = undefined;
    this.moves = true;
    await this.screens.open({ screen: MV.screen });
  }

  private changedMove(screen: cbb.api.v1.Screen): void {
    const move = screen.move;
    if (!move) {
      return;
    }
    if (move.key) {
      this.movedKey = move.key;
    }
    if (move.step === Move.DONE) {
      this.moving = this.moved(move.restores === true);
    } else if (move.step !== Move.NEW_KEY) {
      this.movedKey = undefined;
    }
  }

  private async moved(restores: boolean): Promise<void> {
    await (restores ? this.host.joined() : this.host.refresh());
    // Written to a YubiKey, and the person may print the sheet yet.
    if (this.movedKey === undefined) {
      await this.moveEnded(restores);
    }
  }

  // The person is done with the new key: the group moves, unless a YubiKey that
  // took the key moved it already.
  async movedKeyDone(kept: boolean): Promise<void> {
    if (this.busy) {
      return;
    }
    if (this.screens.get(MV.screen)?.move?.step === Move.NEW_KEY) {
      await this.pressing(kept ? MV.newKeySaved : MV.newKeySkip, MV.screen);
    }
    const now = this.screens.get(MV.screen)?.move;
    if (now?.step !== Move.DONE) {
      return;
    }
    await this.moving;
    this.movedKey = undefined;
    await this.moveEnded(now.restores === true);
  }

  // Writes the new recovery key to a YubiKey, which moves the group; true once
  // it did.
  async sealMovedKey(pin: string): Promise<boolean> {
    if (this.busy) {
      return false;
    }
    await this.pressing(MV.newKeyCard, MV.screen, { card: { pin: pin } });
    return this.sealed(this.screens.get(MV.screen)?.move?.step === Move.DONE);
  }

  // The group is on this phone, and the person is done with the new key.
  private async moveEnded(restored: boolean): Promise<void> {
    if (!this.moves) {
      return;
    }
    this.moves = false;
    await this.host.refresh();
    this.home = true;
    this.host.say(t(restored ? 'group_restored_device' : 'device_groups_main'));
    await this.screens.close(MV.screen);
  }

  // The person left the move.
  async leaveMove(): Promise<void> {
    this.moves = false;
    this.movedKey = undefined;
    await this.screens.close(MV.screen);
  }

  // Leaving the group.

  // Opens LV, whose questions the sheet asks over every screen.
  async askToLeave(): Promise<void> {
    this.host.say('');
    await this.screens.open({ screen: LV.screen });
    // A defect of the logic leaves no screen, and the app says so.
    if (leaveButton(this.screens.get(LV.screen)).length > 0) {
      this.leaves = Leaves.ASKS;
    }
  }

  // The person said yes to a question of LV. The phone is on Start when it left;
  // the main device that closed the group stays in it.
  async leave(button: string): Promise<void> {
    if (this.busy) {
      return;
    }
    this.leaves = Leaves.NO;
    this.busy = true;
    try {
      await this.screens.press(button, LV.screen);
      await this.leaving;
    } finally {
      this.leaving = undefined;
      this.busy = false;
    }
    const now = this.screens.get(LV.screen);
    if (now === undefined) {
      return;
    }
    if (now.problem || this.screens.unconfirmed(LV.screen) !== undefined) {
      this.leaves = Leaves.FAILED;
    } else if (can(now, leaveButton(now))) {
      this.leaves = Leaves.ASKS;
    }
  }

  // Leaves with no more questions, as the person said yes to one already: the
  // change of the main device was not theirs (NT2).
  async leaveAtOnce(): Promise<void> {
    this.host.say('');
    await this.screens.open({ screen: LV.screen });
    await this.leave(LV.leave);
  }

  // The person leaves the question.
  async leaveAsked(): Promise<void> {
    this.leaves = Leaves.NO;
    await this.screens.close(LV.screen);
  }

  private changedLeave(screen: cbb.api.v1.Screen): void {
    switch (screen.leave?.step) {
      case Leave.LEFT:
        this.leaving = this.leaving ?? this.left();
        break;
      case Leave.CLOSED:
        this.leaving = this.leaving ?? this.closed();
        break;
      default:
        this.covering = screen.wait ? leaveCovers(screen) || this.covering : '';
    }
  }

  // The engine erased the group here.
  private async left(): Promise<void> {
    await this.host.left();
    this.home = false;
    this.covering = '';
    await this.screens.close(LV.screen);
  }

  private async closed(): Promise<void> {
    await this.host.refresh();
    this.host.say(t('group_closed_done'));
    this.covering = '';
    await this.screens.close(LV.screen);
  }

  // The screens of the shared logic.

  changed(screen: cbb.api.v1.Screen): void {
    switch (screen.name) {
      case MV.screen:
        this.changedMove(screen);
        break;
      case CR.screen:
        this.changedCreate(screen);
        break;
      case LV.screen:
        this.changedLeave(screen);
        break;
      default:
        this.changedJoining(screen);
    }
  }

  private changedJoining(screen: cbb.api.v1.Screen): void {
    if (this.joins?.screen !== screen.name) {
      return;
    }
    if (screen.joining?.step === Joining.DONE && !this.joiningEnds) {
      this.joiningEnds = true;
      this.joiningDone(screen).finally(() => {
        this.joiningEnds = false;
      });
    } else if (screen.joining?.step === Joining.CLOSED) {
      this.leaveJoining();
    }
  }

  // The person did not confirm a button of this screen.
  refused(screen: string, why: Failure): void {
    if (screen === CR.screen) {
      this.createEnded(false, why);
    }
  }

  // A defect of the shared logic closed the screens: what shows them goes.
  broke(why: Failure): void {
    this.joins = undefined;
    this.server = undefined;
    this.covering = '';
    this.leaves = Leaves.NO;
    this.moves = false;
    this.movedKey = undefined;
    this.createEnded(false, why);
  }
}
