// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The pieces that the screens of the shared logic (docs/screens.md) are made
// of. Each button carries its name of docs/scenario.md as its id, which the
// tests press it by.

import { common } from '@kit.AbilityKit';
import { cbb } from '../api/cbb';
import { can } from '../core/ScreenLogic';
import { t } from '../core/Text';
import { scanQr } from '../common/Scan';
import { entry } from '../model/Entry';
import { EMPHASIZED_BUTTON, ErrorText, NORMAL_BUTTON } from './Common';

// The press of a button, with what the person gave.
export type Press = (button: string, given?: cbb.api.v1.IScreenPress) => void;

// How a button looks: what the person most likely wants, one of several, or
// one with consequences.
export enum Look {
  ACCENT,
  QUIET,
  DANGER
}

// A button under another, the whole width of its page.
@ComponentV2
export struct WideButton {
  @Param @Require label: string = '';
  @Param look: Look = Look.QUIET;
  @Param able: boolean = true;
  @Param tag: string = '';
  @Event press: () => void = () => {};

  build() {
    Button({ type: ButtonType.Capsule, buttonStyle: this.look === Look.ACCENT ? ButtonStyleMode.EMPHASIZED : ButtonStyleMode.NORMAL }) {
      Text(this.label)
        .fontSize(16)
        .fontWeight(FontWeight.Medium)
        .textAlign(TextAlign.Center)
        .fontColor(this.look === Look.ACCENT ? $r('app.color.on_accent') :
          this.look === Look.DANGER ? $r('app.color.error') : $r('app.color.accent'))
    }
    .attributeModifier(this.look === Look.ACCENT ? EMPHASIZED_BUTTON : NORMAL_BUTTON)
    .id(this.tag)
    .enabled(this.able)
    .opacity(this.able ? 1 : 0.5)
    .padding({ left: 16, right: 16, top: 10, bottom: 10 })
    .constraintSize({ minHeight: 44 })
    .width('100%')
    .onClick(() => {
      this.press();
    })
  }
}

// A button of the logic. fits: what the person typed has the form.
@ComponentV2
export struct LogicButton {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param @Require name: string = '';
  @Param @Require label: string = '';
  @Param look: Look = Look.QUIET;
  @Param fits: boolean = true;
  @Event press: () => void = () => {};

  build() {
    WideButton({
      label: this.label, look: this.look, able: this.fits && can(this.screen, this.name), tag: this.name,
      press: () => {
        this.press();
      }
    })
  }
}

// Small text under a control.
@ComponentV2
export struct Hint {
  @Param @Require text: string = '';
  @Param tag: string = '';
  @Param middle: boolean = false;

  build() {
    Text(this.text)
      .id(this.tag)
      .fontSize(14)
      .fontColor($r('app.color.secondary'))
      .textAlign(this.middle ? TextAlign.Center : TextAlign.Start)
      .width('100%')
  }
}

// What a person should know before they go on, with a sign.
@ComponentV2
export struct Remark {
  @Param @Require text: string = '';
  @Param @Require sign: string = '';
  @Param tag: string = '';

  build() {
    Row({ space: 8 }) {
      Text(this.sign).fontSize(16)
      Text(this.text).fontSize(16).fontColor($r('app.color.text')).layoutWeight(1)
    }
    .id(this.tag)
    .alignItems(VerticalAlign.Top)
    .accessibilityGroup(true)
    .width('100%')
  }
}

// A name and what it is, in one line.
@ComponentV2
export struct Fact {
  @Param @Require name: string = '';
  @Param @Require value: string = '';
  @Param bad: boolean = false;

  build() {
    Row({ space: 16 }) {
      Text(this.name).fontSize(16).fontColor($r('app.color.text'))
      Text(this.value)
        .fontSize(16)
        .fontColor(this.bad ? $r('app.color.error') : $r('app.color.secondary'))
        .textAlign(TextAlign.End)
        .layoutWeight(1)
    }
    .accessibilityGroup(true)
    .width('100%')
  }
}

// A text beside a turning circle.
@ComponentV2
export struct Waiting {
  @Param @Require text: string = '';
  @Param tag: string = '';

  build() {
    Row({ space: 16 }) {
      LoadingProgress().width(24).height(24).color($r('app.color.accent'))
      Text(this.text).fontSize(16).fontColor($r('app.color.text')).layoutWeight(1)
    }
    .id(this.tag)
    .accessibilityGroup(true)
    .width('100%')
  }
}

// What a screen waits for, in words that fit every screen.
export function waitText(what: cbb.api.v1.Screen.Wait.What | null | undefined): string {
  switch (what) {
    case cbb.api.v1.Screen.Wait.What.COPY:
      return t('looking_copy_group');
    case cbb.api.v1.Screen.Wait.What.CARD:
      return t('keep_yubikey_plugged');
    case cbb.api.v1.Screen.Wait.What.ENGINE:
      return t('cbb_does_not_answer');
    case cbb.api.v1.Screen.Wait.What.MOVE:
      return t('making_device_main');
    default:
      return t('busy');
  }
}

// What the screen waits for, if it does.
export function waits(screen: cbb.api.v1.IScreen | undefined): cbb.api.v1.Screen.Wait.What | undefined {
  return screen?.wait ? screen.wait.what ?? undefined : undefined;
}

@ComponentV2
export struct Waits {
  @Param @Require screen: cbb.api.v1.IScreen = {};

  build() {
    if (this.screen.wait) {
      Waiting({ text: waitText(this.screen.wait.what), tag: `${this.screen.name}.wait` })
    }
  }
}

// Why nothing can be pressed while the engine is out of reach.
@ComponentV2
export struct EngineAway {
  @Param @Require screen: cbb.api.v1.IScreen = {};

  build() {
    if (waits(this.screen) === cbb.api.v1.Screen.Wait.What.ENGINE) {
      Hint({ text: waitText(cbb.api.v1.Screen.Wait.What.ENGINE), tag: `${this.screen.name}.away` })
    }
  }
}

// Why the last step of the screen did not work.
@ComponentV2
export struct Problem {
  @Param @Require screen: string = '';
  @Param @Require text: string = '';

  build() {
    if (this.text.length > 0) {
      Column() {
        ErrorText({ text: this.text })
      }
      .id(`${this.screen}.problem`)
      .width('100%')
    }
  }
}

// A card of a screen, under its title if it has one: its parts under one
// another.
@ComponentV2
export struct Card {
  @Param title: string = '';
  @Param tag: string = '';
  @BuilderParam content: () => void = this.nothing;

  @Builder
  nothing() {
  }

  build() {
    Column({ space: 8 }) {
      if (this.title.length > 0) {
        Text(this.title)
          .fontSize(14)
          .fontWeight(FontWeight.Medium)
          .fontColor($r('app.color.secondary'))
          .width('100%')
      }
      Column({ space: 14 }) {
        this.content()
      }
      .id(this.tag)
      .alignItems(HorizontalAlign.Start)
      .padding(16)
      .borderRadius(14)
      .backgroundColor($r('app.color.surface'))
      .width('100%')
    }
    .width('100%')
  }
}

// A page over the whole app: the button that leaves it, its title, and what
// it shows.
@ComponentV2
export struct OverPage {
  @Param @Require title: string = '';
  @Param @Require leave: string = '';
  @Param tag: string = '';
  @Param able: boolean = true;
  @Param danger: boolean = false;
  @Event left: () => void = () => {};
  @BuilderParam content: () => void = this.nothing;

  @Builder
  nothing() {
  }

  build() {
    Scroll() {
      Column() {
        Column({ space: 16 }) {
          // The title below the button: both are long in some languages.
          Text(this.leave)
            .id(this.tag)
            .fontSize(16)
            .fontColor(this.danger ? $r('app.color.error') : $r('app.color.accent'))
            .enabled(this.able)
            .opacity(this.able ? 1 : 0.4)
            .padding({ top: 12, bottom: 12, right: 24 })
            .accessibilityRole(AccessibilityRoleType.BUTTON)
            .onClick(() => {
              this.left();
            })
          Text(this.title).fontSize(24).fontWeight(FontWeight.Bold).fontColor($r('app.color.text')).width('100%')
          this.content()
        }
        .alignItems(HorizontalAlign.Start)
        .constraintSize({ maxWidth: 640 })
        .width('100%')
      }
      .padding(24)
      .width('100%')
    }
    .align(Alignment.Top)
    .width('100%')
    .height('100%')
    .backgroundColor($r('app.color.background'))
  }
}

// The button that opens the system's scanner, which needs no right to the
// camera of this app: found gets the text of the code. With first it opens by
// itself as the page comes, as a camera that is on at once.
@ComponentV2
export struct CodeScan {
  @Param able: boolean = true;
  @Param first: boolean = false;
  @Param tag: string = '';
  @Param look: Look = Look.ACCENT;
  @Event found: (text: string) => void = () => {};
  @Local problem: string = '';

  aboutToAppear(): void {
    if (this.first && this.able) {
      this.scan();
    }
  }

  async scan(): Promise<void> {
    this.problem = '';
    const read = await entry.errand(() => scanQr(this.getUIContext().getHostContext() as common.Context));
    if (read.failure !== undefined) {
      this.problem = `${read.failure.message}\n\n${read.failure.details}`;
    }
    if (read.text !== undefined && read.text.length > 0) {
      this.found(read.text);
    }
  }

  build() {
    Column({ space: 8 }) {
      WideButton({
        label: t('scan_qr'), look: this.look, able: this.able, tag: this.tag, press: () => {
          this.scan();
        }
      })
      ErrorText({ text: this.problem })
    }
    .width('100%')
  }
}

// A question over the whole app, with a yes; the system draws it.
export class Question {
  title: string = '';
  body: string = '';
  yes: string = '';
  no: string = t('cancel');
  danger: boolean = true;
  // The name of its yes, and of its no, for the tests.
  tag: string = '';
  noTag: string = '';
}

// The sheet of a question: its field comes between the words and the
// buttons. The person leaves it with its no, or by closing it.
@ComponentV2
export struct Asked {
  @Param @Require question: Question = new Question();
  @Param able: boolean = true;
  @Event confirm: () => void = () => {};
  @Event refuse: () => void = () => {};
  @BuilderParam field: () => void = this.nothing;

  @Builder
  nothing() {
  }

  build() {
    Scroll() {
      Column({ space: 16 }) {
        Text(this.question.title).fontSize(20).fontWeight(FontWeight.Bold).fontColor($r('app.color.text')).width('100%')
        Text(this.question.body).fontSize(16).fontColor($r('app.color.secondary')).width('100%')
        this.field()
        WideButton({
          label: this.question.yes, look: this.question.danger ? Look.DANGER : Look.ACCENT, able: this.able, tag: this.question.tag,
          press: () => {
            this.confirm();
          }
        })
        WideButton({
          label: this.question.no, tag: this.question.noTag, press: () => {
            this.refuse();
          }
        })
      }
      .padding(24)
      .width('100%')
    }
    .backgroundColor($r('app.color.background'))
  }
}

// A day and time as the phone writes them, short.
export function dayAndTime(ms: number): string {
  return new Date(ms).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });
}

// The names, as a list in the words of the language.
export function listed(names: string[]): string {
  return new Intl.ListFormat(undefined, { type: 'conjunction' }).format(names);
}

// How much it is, as the phone writes it.
export function sizeText(bytes: number): string {
  const units = ['byte', 'kilobyte', 'megabyte', 'gigabyte', 'terabyte'];
  let n = bytes;
  let i = 0;
  while (n >= 1000 && i < units.length - 1) {
    n /= 1000;
    i++;
  }
  return new Intl.NumberFormat(undefined, {
    style: 'unit', unit: units[i], unitDisplay: 'short', maximumFractionDigits: n < 10 && i > 0 ? 1 : 0
  }).format(n);
}
