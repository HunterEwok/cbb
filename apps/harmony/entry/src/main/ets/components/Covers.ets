// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The pages over the whole app, each while its state says so (model/Flows.ets,
// model/FileDesk.ets): a device that joins (AD, IN, JN and JI), a group being
// made (CR) or moved (MV), its server (SV), the files that are open (FL) and
// those that ask for their device (SF), the questions of leaving (LV), and a
// bug report.

import { common } from '@kit.AbilityKit';
import { cbb } from '../api/cbb';
import { keepPrivate } from '../common/Private';
import { hex } from '../core/Engine';
import { AD, CR, FL, IN, LV, MV, SF, SV } from '../core/Screens';
import { can } from '../core/ScreenLogic';
import { t } from '../core/Text';
import { app } from '../model/AppModel';
import { entry } from '../model/Entry';
import { OpenedFiles } from '../model/FileDesk';
import { Joins, Leaves } from '../model/Flows';
import { BugCard } from './BugCard';
import { Cover, NoteLine } from './Common';
import { OpenedFilesView, SendFilesView } from './FilesViews';
import { joiningLeaves, joiningTitle, JoiningView } from './JoiningView';
import { LeaveSheet } from './LeaveQuestion';
import { CreateView, MoveView } from './MoveView';
import { RecoveryView } from './RecoveryView';
import { OverPage, Problem, Waiting, waitText } from './ScreenParts';
import { ServerForm } from './ServerForm';

const MOMENT = cbb.api.v1.Screen.Wait.What.MOMENT;
const Step = cbb.api.v1.JoiningScreen.Step;

// The screen with this name, empty until it is there.
function screenOf(name: string): cbb.api.v1.IScreen {
  return app.screens.get(name) ?? { name: name };
}

// Whoever sees the code or the digits of a device that joins can join by them,
// so this page stays out of screenshots and the recent apps.
@ComponentV2
struct JoiningPage {
  @Param @Require joins: Joins = new Joins(AD.screen);

  aboutToAppear(): void {
    keepPrivate(this.getUIContext().getHostContext() as common.Context, true);
  }

  aboutToDisappear(): void {
    keepPrivate(this.getUIContext().getHostContext() as common.Context, false);
  }

  screen(): cbb.api.v1.IScreen {
    return screenOf(this.joins.screen);
  }

  build() {
    OverPage({
      title: joiningTitle(this.joins.screen), leave: joiningLeaves(this.screen()), tag: 'joining.close', left: () => {
        app.flows.leaveJoining();
      }
    }) {
      if (!this.screen().joining) {
        Waiting({ text: waitText(MOMENT) })
      }
      JoiningView({
        screen: this.screen(), problem: app.problem(this.screen()), press: (name: string, given?: cbb.api.v1.IScreenPress) => {
          app.screens.pressing(name, this.joins.screen, given);
        }
      })
    }
  }
}

@ComponentV2
struct CreatePage {
  screen(): cbb.api.v1.IScreen {
    return screenOf(CR.screen);
  }

  build() {
    OverPage({
      title: t('start_new_group'), leave: t('cancel'), tag: CR.cancel, able: can(this.screen(), CR.cancel), left: () => {
        app.flows.createEnded(false);
      }
    }) {
      CreateView({
        screen: this.screen(), problem: app.problem(this.screen()), press: (name: string, given?: cbb.api.v1.IScreenPress) => {
          app.screens.pressing(name, CR.screen, given);
        }
      })
    }
  }
}

// The recovery key may be typed here, and the new one is shown.
@ComponentV2
struct MovePage {
  aboutToAppear(): void {
    keepPrivate(this.getUIContext().getHostContext() as common.Context, true);
  }

  aboutToDisappear(): void {
    keepPrivate(this.getUIContext().getHostContext() as common.Context, false);
  }

  screen(): cbb.api.v1.IScreen {
    return screenOf(MV.screen);
  }

  build() {
    OverPage({
      title: t(this.screen().move?.restores === true ? 'restore_group' : 'change_root'), leave: t('cancel'), tag: MV.cancel,
      able: can(this.screen(), MV.cancel), left: () => {
        app.flows.leaveMove();
      }
    }) {
      MoveView({
        screen: this.screen(), problem: app.problem(this.screen()), press: (name: string, given?: cbb.api.v1.IScreenPress) => {
          app.screens.pressing(name, MV.screen, given);
        }
      })
    }
  }
}

// The recovery key of a new group, or the one that a move made.
@ComponentV2
struct RecoveryPage {
  @Param @Require recovery: cbb.api.v1.ProcessState.IShowRecovery = {};
  @Param @Require name: string = '';

  aboutToAppear(): void {
    keepPrivate(this.getUIContext().getHostContext() as common.Context, true);
  }

  aboutToDisappear(): void {
    keepPrivate(this.getUIContext().getHostContext() as common.Context, false);
  }

  screen(): cbb.api.v1.IScreen {
    return screenOf(this.name);
  }

  build() {
    Column() {
      RecoveryView({
        screen: this.screen(), recovery: this.recovery, problem: app.problem(this.screen()), moves: this.name === MV.screen,
        seal: (pin: string) => this.name === MV.screen ? app.flows.sealMovedKey(pin) : app.flows.sealNewKey(pin),
        done: (kept: boolean) => this.name === MV.screen ? app.flows.movedKeyDone(kept) : app.flows.newKeyDone(kept),
        cancel: () => {
          app.flows.leaveMove();
        }
      })
    }
    .width('100%')
    .height('100%')
    .backgroundColor($r('app.color.background'))
  }
}

// The link of a server of one's own may hold its secret path.
@ComponentV2
struct ServerPage {
  @Param @Require link: string = '';
  private readonly view: Object = new Object();

  aboutToAppear(): void {
    keepPrivate(this.getUIContext().getHostContext() as common.Context, true);
    this.opens();
  }

  // Another link, while the page is open.
  @Monitor('link')
  opens(): void {
    app.screens.came({ screen: SV.screen, link: this.link }, this.view);
  }

  aboutToDisappear(): void {
    keepPrivate(this.getUIContext().getHostContext() as common.Context, false);
    app.screens.went(SV.screen, this.view);
  }

  screen(): cbb.api.v1.IScreen | undefined {
    return app.screens.get(SV.screen);
  }

  build() {
    OverPage({
      title: t('kind_server'), leave: t('close'), tag: 'SV.close', left: () => {
        app.flows.server = undefined;
      }
    }) {
      if (this.screen() === undefined) {
        Waiting({ text: waitText(MOMENT) })
      } else {
        ServerForm({
          screen: this.screen() as cbb.api.v1.IScreen, problem: app.problem(this.screen()),
          press: (name: string, given?: cbb.api.v1.IScreenPress) => {
            app.screens.pressing(name, SV.screen, given);
          }
        })
      }
    }
  }
}

// Files that another app shared, which ask for their device.
@ComponentV2
struct SendPage {
  build() {
    OverPage({
      title: t('send_files'), leave: t('do_send'), tag: 'SF3', danger: true, left: () => {
        app.files?.leave();
      }
    }) {
      Problem({ screen: SF.screen, text: app.problem(screenOf(SF.screen)) })
      SendFilesView({
        screen: screenOf(SF.screen), press: (name: string, given?: cbb.api.v1.IScreenPress) => {
          app.screens.pressing(name, SF.screen, given);
        }
      })
    }
  }
}

@ComponentV2
struct OpenedPage {
  @Param @Require open: OpenedFiles | undefined = undefined;

  screen(): cbb.api.v1.IScreen {
    return screenOf(FL.screen);
  }

  // The device that sent them.
  from(): string {
    const id = hex(this.screen().files?.opened?.id);
    return (this.screen().files?.came ?? []).find((c: cbb.api.v1.FilesScreen.ICame) => hex(c.id) === id)?.origin?.name ?? '';
  }

  press(name: string): void {
    if (this.open !== undefined) {
      app.filesDone(this.getUIContext().getHostContext() as common.UIAbilityContext, this.open, name);
    }
  }

  build() {
    OverPage({
      title: t('files', this.from()), leave: t('close'), tag: FL.close, able: can(this.screen(), FL.close) && !app.busy, left: () => {
        this.press(FL.close);
      }
    }) {
      NoteLine({ text: app.message, failed: app.failed })
      OpenedFilesView({
        screen: this.screen(), problem: app.problem(this.screen()), busy: app.busy, press: (name: string) => {
          this.press(name);
        }
      })
    }
  }
}

// A way back for the button and the gesture of the system: it leaves the page
// that lies over the app, when that page may be left so. Answers whether one
// lies there.
export function coverBack(): boolean {
  const flows = app.flows;
  if (flows.covering.length > 0) {
    return true;
  }
  if (app.files?.opened !== undefined) {
    if (can(app.screens.get(FL.screen), FL.close) && !app.busy) {
      app.files.done(FL.close);
    }
    return true;
  }
  if (sends()) {
    // It would erase the files unasked.
    return true;
  }
  if (flows.server !== undefined) {
    flows.server = undefined;
    return true;
  }
  if (flows.moves) {
    if (can(app.screens.get(MV.screen), MV.cancel)) {
      flows.leaveMove();
    }
    return true;
  }
  if (flows.creates) {
    return true;
  }
  if (flows.joins !== undefined) {
    const step = app.screens.get(flows.joins.screen)?.joining?.step;
    // It is no answer to a question, and ends no invitation.
    if (step !== Step.ASKS && !(flows.joins.screen === IN.screen && step === Step.SHOW)) {
      flows.leaveJoining();
    }
    return true;
  }
  return false;
}

function sends(): boolean {
  return app.screens.get(SF.screen)?.send?.step === cbb.api.v1.SendScreen.Step.CHOOSE;
}

@ComponentV2
export struct Covers {
  @Builder
  leaves() {
    LeaveSheet({
      screen: screenOf(LV.screen), failed: app.flows.leaves === Leaves.FAILED, problem: app.problem(screenOf(LV.screen)),
      press: (name: string) => {
        app.flows.leave(name);
      },
      dismiss: () => {
        app.flows.leaveAsked();
      }
    })
  }

  @Builder
  bug() {
    Scroll() {
      BugCard({ bugs: app.bugs })
    }
    .padding(24)
    .backgroundColor($r('app.color.background'))
  }

  build() {
    Stack() {
      if (app.flows.joins !== undefined) {
        JoiningPage({ joins: app.flows.joins })
      }
      // Over it, as a device that joins a phone without a group makes the group
      // first.
      if (app.flows.newKey !== undefined) {
        RecoveryPage({ recovery: app.flows.newKey, name: CR.screen })
      } else if (app.flows.creates) {
        CreatePage()
      }
      if (app.flows.movedKey !== undefined) {
        RecoveryPage({ recovery: app.flows.movedKey, name: MV.screen })
      } else if (app.flows.moves) {
        MovePage()
      }
      if (app.flows.server !== undefined) {
        ServerPage({ link: app.flows.server.link })
      }
      if (sends()) {
        SendPage()
      }
      if (app.files?.opened !== undefined) {
        OpenedPage({ open: app.files.opened })
      }
      Cover({ text: app.flows.covering })
    }
    .width('100%')
    .height('100%')
    .hitTestBehavior(HitTestMode.Transparent)
    .bindSheet(app.flows.leaves !== Leaves.NO, this.leaves(), {
      height: SheetSize.FIT_CONTENT, showClose: false, dragBar: false, onWillDismiss: (action: DismissSheetAction) => {
        app.flows.leaveAsked();
        action.dismiss();
      }
    })
    .bindContentCover(app.bugs.asking && !entry.locked, this.bug(), {
      modalTransition: ModalTransition.NONE, onWillDismiss: () => {
      }
    })
  }
}
