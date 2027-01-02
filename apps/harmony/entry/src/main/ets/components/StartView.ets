// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Start (docs/scenario.md, ST): no group yet. The language and the settings at
// the top, "Create a group", "Join a group", "Join with an invitation", and
// small the way back with the recovery key. Before either way into a group a
// notice says what the phone allows once it joins, until the person wants it
// no more.

import { JI, JN, MV } from '../core/Screens';
import { t } from '../core/Text';
import { app } from '../model/AppModel';
import { Flows, Joins } from '../model/Flows';
import { Member } from '../model/Member';
import { Places, places } from '../model/Places';
import { KeyGuardNote, NoteLine } from './Common';
import { HomeFiles } from './HomeCards';
import { Asked, Look, Question, WideButton } from './ScreenParts';
import { languageMenu } from './SettingsBody';

// The tip's name under which "Don't show again" is kept.
const JOIN_NOTICE: string = 'join_notice';

@ComponentV2
export struct StartView {
  @Local member: Member = app.member;
  @Local flows: Flows = app.flows;
  // The way in that the notice waits to open.
  @Local next: Joins = new Joins('');
  @Local notice: boolean = false;
  @Local hide: boolean = false;

  aboutToAppear(): void {
    this.linked();
  }

  // A link opened in the app asks to join.
  @Monitor('flows.linked')
  linked(): void {
    const link = this.flows.linked;
    if (link !== undefined) {
      this.flows.linked = undefined;
      this.join(link);
    }
  }

  join(way: Joins): void {
    if (app.tipClosed(JOIN_NOTICE)) {
      app.flows.join(way);
      return;
    }
    this.next = way;
    this.hide = false;
    this.notice = true;
  }

  question(): Question {
    const q = new Question();
    q.title = t('join_notice_title');
    q.body = t('join_notice');
    q.yes = t('join_notice_go');
    q.danger = false;
    q.tag = 'notice.go';
    return q;
  }

  @Builder
  asked() {
    Asked({
      question: this.question(),
      confirm: () => {
        if (this.hide) {
          app.closeTip(JOIN_NOTICE);
        }
        this.notice = false;
        app.flows.join(this.next);
      },
      refuse: () => {
        this.notice = false;
      }
    }) {
      Row({ space: 8 }) {
        Checkbox().id('notice.hide').select(this.hide).selectedColor($r('app.color.accent')).onChange((on: boolean) => {
          this.hide = on;
        })
        Text(t('dont_show_again')).fontSize(16).fontColor($r('app.color.text'))
      }
      .width('100%')
    }
  }

  build() {
    Scroll() {
      Column({ space: 16 }) {
        Row() {
          Button({ type: ButtonType.Circle }) {
            Text('\u{1F310}').fontSize(20)
          }
          .id('language')
          .width(44)
          .height(44)
          .backgroundColor($r('app.color.surface'))
          .accessibilityText(t('settings_language'))
          .bindMenu(languageMenu())
          Blank()
          Button({ type: ButtonType.Circle }) {
            Text('⚙').fontSize(20).fontColor($r('app.color.text'))
          }
          .id('settings')
          .width(44)
          .height(44)
          .backgroundColor($r('app.color.surface'))
          .accessibilityText(t('settings_title'))
          .onClick(() => {
            places.open(Places.SETTINGS);
          })
        }
        .width('100%')
        Text(t('app_name')).fontSize(34).fontWeight(FontWeight.Bold).fontFamily('monospace').fontColor($r('app.color.accent')).margin({ top: 16 })
        Text(t('full_name')).fontSize(16).fontFamily('monospace').fontColor($r('app.color.accent')).textAlign(TextAlign.Center)
        Text(t('tagline')).fontSize(16).fontColor($r('app.color.secondary')).textAlign(TextAlign.Center)
        // Why the phone is here again.
        if (this.member.over === 'removed' || this.member.over === 'group_closed') {
          Text(t(this.member.over === 'removed' ? 'start_removed' : 'start_group_closed'))
            .id('over')
            .fontSize(16)
            .fontColor($r('app.color.secondary'))
            .textAlign(TextAlign.Center)
        }
        HomeFiles()
        Column({ space: 16 }) {
          WideButton({
            label: t('start_new_group'), look: Look.ACCENT, able: !this.flows.busy && !this.flows.creates, tag: 'create', press: () => {
              app.flows.createGroup();
            }
          })
          KeyGuardNote({ hint: true })
          WideButton({
            label: t('start_join'), tag: 'join', press: () => {
              this.join(new Joins(JN.screen));
            }
          })
          WideButton({
            label: t('start_invitation'), tag: 'invitation', press: () => {
              this.join(new Joins(JI.screen));
            }
          })
          // The group comes back on this phone without joining it first (ST9).
          Text(t('restore_group'))
            .id(MV.screen)
            .fontSize(16)
            .fontColor($r('app.color.secondary'))
            .textAlign(TextAlign.Center)
            .padding(12)
            .enabled(!this.flows.busy)
            .accessibilityRole(AccessibilityRoleType.BUTTON)
            .onClick(() => {
              app.flows.openMove();
            })
          NoteLine({ text: app.message, failed: app.failed })
          NoteLine({ text: app.member.error, failed: true })
        }
        .constraintSize({ maxWidth: 480 })
        .margin({ top: 16 })
        .width('100%')
      }
      .padding(24)
      .width('100%')
    }
    .align(Alignment.Top)
    .width('100%')
    .height('100%')
    .backgroundColor($r('app.color.background'))
    .bindSheet(this.notice!!, this.asked(), { height: SheetSize.FIT_CONTENT, showClose: false, dragBar: false })
  }
}
