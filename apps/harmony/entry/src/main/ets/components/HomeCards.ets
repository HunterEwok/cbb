// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What Home says beside the devices: that the group is closed and the notices
// of NT, the files that came and go (FL), the advice for a lost phone, and how
// the exchange stands, at its foot.

import { common } from '@kit.AbilityKit';
import { cbb } from '../api/cbb';
import { openSite, sitePage } from '../common/Site';
import { AD, FL, HM, NT } from '../core/Screens';
import { t } from '../core/Text';
import { app } from '../model/AppModel';
import { Joins } from '../model/Flows';
import { Device } from '../model/Member';
import { Places, places } from '../model/Places';
import { FilesCards } from './FilesViews';
import { ConnectionMark, markTitle } from './HomeViews';
import { NoticesCard, NoticeWay } from './NoticesCard';
import { Card, Hint, Waiting, WideButton } from './ScreenParts';

const Mark = cbb.api.v1.HomeScreen.Mark;
const LOST_PHONE_TIP: string = 'tip_lost_phone';

// Closes the group, or leaves it, after the questions of LV.
@ComponentV2
export struct LeaveButton {
  build() {
    WideButton({
      label: t(app.closes() ? 'close_group' : 'settings_leave'), tag: 'LV.open', able: !app.flows.busy, press: () => {
        app.flows.askToLeave();
      }
    })
  }
}

@ComponentV2
export struct Alerts {
  // Opens the page of a device.
  @Event select: (device: string) => void = () => {};

  names(): Map<string, string> {
    const names = new Map<string, string>();
    app.member.devices.forEach((d: Device) => {
      names.set(d.id, d.name);
    });
    return names;
  }

  go(way: NoticeWay): void {
    switch (way.to) {
      case 'answer':
        app.flows.join(new Joins(AD.screen, '', way.id));
        break;
      case 'leave':
        app.flows.leaveAtOnce();
        break;
      case 'move':
        app.flows.openMove();
        break;
      default:
        this.select(way.id);
    }
  }

  build() {
    Column({ space: 16 }) {
      if (app.member.groupClosed()) {
        Card({ title: t('why_group_closed_t') }) {
          Hint({ text: t('why_group_closed_d') })
          LeaveButton()
        }
      }
      if (app.screens.get(NT.screen) !== undefined) {
        NoticesCard({
          screen: app.screens.get(NT.screen) as cbb.api.v1.IScreen, problem: app.problem(app.screens.get(NT.screen)), names: this.names(),
          go: (way: NoticeWay) => {
            this.go(way);
          },
          press: (name: string, given?: cbb.api.v1.IScreenPress) => {
            app.screens.pressing(name, NT.screen, given);
          }
        })
      }
    }
    .width('100%')
  }
}

// The files that came, those on their way, and those being read. Start shows
// them too: some may have come before the phone left its group.
@ComponentV2
export struct HomeFiles {
  build() {
    Column({ space: 16 }) {
      if ((app.files?.copying ?? 0) > 0) {
        Waiting({ text: t('reading_files') })
      }
      if (app.screens.get(FL.screen) !== undefined) {
        FilesCards({
          screen: app.screens.get(FL.screen) as cbb.api.v1.IScreen, problem: app.problem(app.screens.get(FL.screen)),
          why: (e: cbb.api.v1.IError, device: string) => app.filesWhy(e, device),
          open: (id: Uint8Array) => {
            app.files?.open(id);
          },
          press: (name: string, given?: cbb.api.v1.IScreenPress) => {
            app.screens.pressing(name, FL.screen, given);
          }
        })
      }
    }
    .width('100%')
  }
}

// "Lost a phone?" on the main device: only the recovery key moves the group to
// another one. Closed once, it stays closed.
@ComponentV2
export struct LostPhoneCard {
  @Local closed: boolean = false;

  aboutToAppear(): void {
    this.closed = app.tipClosed(LOST_PHONE_TIP);
  }

  async guide(): Promise<void> {
    const why = await openSite(this.getUIContext().getHostContext() as common.UIAbilityContext, sitePage('docs/guide/lost-device.html'));
    if (why !== undefined) {
      app.fail(why);
    }
  }

  build() {
    Column() {
      if (!this.closed && app.isRoot()) {
        Card() {
          Row() {
            Text(t('lost_phone')).fontSize(17).fontWeight(FontWeight.Medium).fontColor($r('app.color.text')).layoutWeight(1)
            Text('✕')
              .id('lost.close')
              .fontSize(16)
              .fontColor($r('app.color.secondary'))
              .padding(8)
              .accessibilityText(t('close'))
              .accessibilityRole(AccessibilityRoleType.BUTTON)
              .onClick(() => {
                app.closeTip(LOST_PHONE_TIP);
                this.closed = true;
              })
          }
          .width('100%')
          Hint({ text: t('lost_phone_note') })
          // The guide on cbb.tools, in the app's language (NT7).
          Text(t('if_device_lost_stolen'))
            .id('lost.guide')
            .fontSize(16)
            .fontWeight(FontWeight.Medium)
            .fontColor($r('app.color.accent'))
            .constraintSize({ minHeight: 48 })
            .accessibilityRole(AccessibilityRoleType.BUTTON)
            .onClick(() => {
              this.guide();
            })
        }
      }
    }
    .width('100%')
  }
}

// How this phone's exchange stands, always at the foot of Home. While CBB is
// off or something is wrong, a tap opens why, with what to do.
@ComponentV2
export struct HomeFooter {
  mark(): cbb.api.v1.HomeScreen.Mark {
    return app.screens.get(HM.screen)?.home?.mark ?? Mark.MARK_UNSPECIFIED;
  }

  explained(): boolean {
    return this.mark() === Mark.OFF || this.mark() === Mark.TROUBLE;
  }

  build() {
    Row({ space: 8 }) {
      if (app.screens.get(HM.screen) !== undefined) {
        ConnectionMark({ mark: this.mark() })
        Text(markTitle(this.mark())).fontSize(13).fontColor($r('app.color.secondary')).layoutWeight(1)
        if (this.explained()) {
          Text('›').fontSize(18).fontColor($r('app.color.secondary'))
        }
      }
    }
    .id(this.explained() ? 'why' : 'connection')
    .constraintSize({ minHeight: 48 })
    .width('100%')
    .accessibilityGroup(true)
    .accessibilityText(markTitle(this.mark()))
    .onClick(() => {
      if (this.explained()) {
        places.open(Places.WHY);
      }
    })
  }
}
