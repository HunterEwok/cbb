// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The questions of the screen LV (docs/scenario.md): this device leaves the
// group, or ends it for every device as its main one. The shared logic says
// which question it is (docs/screens.md).

import { cbb } from '../api/cbb';
import { can } from '../core/ScreenLogic';
import { LV } from '../core/Screens';
import { t } from '../core/Text';
import { Asked, listed, Problem, Question, WideButton } from './ScreenParts';

const Step = cbb.api.v1.LeaveScreen.Step;

// What leaving without closing means, by paragraph. The recovery key comes
// first, unless nobody kept one.
function behind(leave: cbb.api.v1.ILeaveScreen): string {
  const said: string[] = [t('leave_behind_key')];
  if (leave.recovery) {
    said.push(t('leave_behind_recovery'));
  }
  said.push(t('leave_behind_text', listed(leave.others ?? [])));
  return said.join('\n\n');
}

// The button that says yes; '' where nothing is asked.
export function leaveButton(screen: cbb.api.v1.IScreen | undefined): string {
  return screen?.buttons?.[0]?.name ?? '';
}

export function leaveQuestion(screen: cbb.api.v1.IScreen): Question {
  const leave: cbb.api.v1.ILeaveScreen = screen.leave ?? {};
  const q = new Question();
  q.tag = leaveButton(screen);
  switch (leave.step) {
    case Step.CLOSE:
      q.title = t('close_group_question');
      q.body = t('close_group_text', listed(leave.others ?? []));
      q.yes = t('close_group');
      break;
    case Step.BEHIND:
      q.title = t('leave_behind_title');
      q.body = behind(leave);
      q.yes = t('leave_behind');
      break;
    default:
      q.title = t('leave_question');
      q.body = t(leave.closed ? 'leave_closed_text' : 'leave_text');
      q.yes = t(leave.step === Step.LEAVE && !leave.closed ? 'leave' : 'settings_leave');
  }
  return q;
}

// What covers every other screen while the engine does it; '' else.
export function leaveCovers(screen: cbb.api.v1.IScreen | undefined): string {
  switch (screen?.wait?.what) {
    case cbb.api.v1.Screen.Wait.What.LEAVES:
      return t('leaving_now');
    case cbb.api.v1.Screen.Wait.What.CLOSES:
      return t('closing_now');
    default:
      return '';
  }
}

// The sheet that asks the question, or says why the group is as it was.
@ComponentV2
export struct LeaveSheet {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  // It was tried, and did not work.
  @Param failed: boolean = false;
  @Param problem: string = '';
  @Event press: (button: string) => void = () => {};
  @Event dismiss: () => void = () => {};

  build() {
    if (this.failed) {
      Scroll() {
        Column({ space: 16 }) {
          Text(t(this.screen.leave?.step === Step.CLOSE ? 'group_not_closed_yet' : 'device_did_not_leave'))
            .fontSize(20).fontWeight(FontWeight.Bold).fontColor($r('app.color.text')).width('100%')
          Problem({ screen: LV.screen, text: this.problem })
          WideButton({
            label: t('root_changed_ok'), tag: 'LV.seen', press: () => {
              this.dismiss();
            }
          })
        }
        .padding(24)
        .width('100%')
      }
      .backgroundColor($r('app.color.background'))
    } else if (leaveButton(this.screen).length > 0) {
      Asked({
        question: leaveQuestion(this.screen), able: can(this.screen, leaveButton(this.screen)),
        confirm: () => {
          this.press(leaveButton(this.screen));
        },
        refuse: () => {
          this.dismiss();
        }
      })
    }
  }
}
