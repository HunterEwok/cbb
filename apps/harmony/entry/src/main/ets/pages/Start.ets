// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Start, the same on every phone (docs/apps.md, "Start"): no group yet. It
// makes a new group, joins one by a group's window, or joins by a remote
// invitation. Before either way in, a notice says what the phone allows
// once it joins (D-152), until Don't show again is ticked.

import { router } from '@kit.ArkUI';
import { app } from '../model/AppModel';
import { Member } from '../model/Member';
import { BusyLine, EMPHASIZED_BUTTON, ErrorText, KeyGuardNote, NORMAL_BUTTON } from '../components/Common';

// The tip's name under which Don't show again is kept.
const JOIN_NOTICE: string = 'join_notice';

@Entry
@ComponentV2
struct Start {
  // The model's member, a field so that the page sees its changes.
  @Local member: Member = app.member;
  // The page the notice waits to open, '' while none is shown.
  @Local noticeFor: string = '';
  @Local hide: boolean = false;

  join(url: string): void {
    if (app.tipClosed(JOIN_NOTICE)) {
      router.pushUrl({ url: url });
    } else {
      this.hide = false;
      this.noticeFor = url;
    }
  }

  @Builder
  notice() {
    Column({ space: 12 }) {
      Text($r('app.string.join_notice_title')).fontSize(20).fontWeight(FontWeight.Medium).fontColor($r('app.color.text'))
      Text($r('app.string.join_notice')).fontSize(15).fontColor($r('app.color.secondary'))
      Row({ space: 8 }) {
        Checkbox().select(this.hide).onChange((on: boolean) => {
          this.hide = on;
        })
        Text($r('app.string.dont_show_again')).fontSize(15).fontColor($r('app.color.text'))
      }
      Row({ space: 12 }) {
        Button($r('app.string.cancel'), { type: ButtonType.Capsule, buttonStyle: ButtonStyleMode.NORMAL })
          .attributeModifier(NORMAL_BUTTON)
          .layoutWeight(1)
          .onClick(() => {
            this.noticeFor = '';
          })
        Button($r('app.string.join_notice_go'), { type: ButtonType.Capsule, buttonStyle: ButtonStyleMode.EMPHASIZED })
          .attributeModifier(EMPHASIZED_BUTTON)
          .layoutWeight(1)
          .onClick(() => {
            if (this.hide) {
              app.closeTip(JOIN_NOTICE);
            }
            const url = this.noticeFor;
            this.noticeFor = '';
            router.pushUrl({ url: url });
          })
      }
      .width('100%')
    }
    .padding(16)
    .borderRadius(16)
    .backgroundColor($r('app.color.surface'))
    .alignItems(HorizontalAlign.Start)
    .width('100%')
  }
  async makeGroup(): Promise<void> {
    if (await app.makeGroup()) {
      router.replaceUrl({ url: 'pages/Main' });
      // A group of 0.6 shows its recovery sheet once.
      if (app.recoveryText.length > 0) {
        router.pushUrl({ url: 'pages/Recovery' });
      }
    }
  }

  @Builder
  choice(label: ResourceStr, note: ResourceStr, primary: boolean, act: () => void) {
    Column({ space: 4 }) {
      Button(label, { type: ButtonType.Capsule, buttonStyle: primary ? ButtonStyleMode.EMPHASIZED : ButtonStyleMode.NORMAL })
        .attributeModifier(primary ? EMPHASIZED_BUTTON : NORMAL_BUTTON)
        .width('100%')
        .enabled(!app.busy)
        .onClick(act)
      Text(note).fontSize(13).fontColor($r('app.color.secondary'))
    }
    .alignItems(HorizontalAlign.Start)
    .width('100%')
  }

  build() {
    Scroll() {
      Column({ space: 16 }) {
        Text($r('app.string.start_title')).fontSize(34).fontWeight(FontWeight.Bold).fontColor($r('app.color.text'))
        Text($r('app.string.start_lead')).fontSize(17).fontColor($r('app.color.secondary'))
        // Why the phone is here again.
        if (this.member.over === 'removed') {
          Text($r('app.string.start_removed')).fontSize(15).fontColor($r('app.color.secondary'))
        } else if (this.member.over === 'group_closed') {
          Text($r('app.string.start_group_closed')).fontSize(15).fontColor($r('app.color.secondary'))
        }
        Blank().height(16)
        this.choice($r('app.string.start_new_group'), $r('app.string.start_new_group_note'), true, () => {
          this.makeGroup();
        })
        KeyGuardNote({ hint: true })
        if (this.noticeFor.length > 0) {
          this.notice()
        } else {
          this.choice($r('app.string.start_join'), $r('app.string.start_join_note'), false, () => {
            this.join('pages/JoinWindow');
          })
          this.choice($r('app.string.start_invitation'), $r('app.string.start_invitation_note'), false, () => {
            this.join('pages/Invitation');
          })
        }
        BusyLine({ busy: app.busy })
        ErrorText({ text: app.error })
      }
      .padding(24)
      .alignItems(HorizontalAlign.Start)
      .width('100%')
    }
    .width('100%')
    .height('100%')
    .backgroundColor($r('app.color.background'))
  }
}
