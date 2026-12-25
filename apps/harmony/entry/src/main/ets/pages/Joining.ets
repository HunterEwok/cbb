// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Adding a device on the group's main device, and joining a group on a new
// one (docs/scenario.md, AD and JN): Scan Kit reads the other device's code,
// "Show QR Code" shows this phone's own, and the field takes what the other
// one shows. Before the person did one of them nobody finds this phone.
// Leaving the page leaves the joining.

import { common } from '@kit.AbilityKit';
import { router } from '@kit.ArkUI';
import { Errors } from '../core/Errors';
import { t } from '../core/Text';
import { keyPlace, saidKind } from '../common/Devices';
import { scanQr } from '../common/Scan';
import { app } from '../model/AppModel';
import { Joining, shownDigits, Step } from '../model/Joining';
import { BusyLine, ErrorText, NORMAL_BUTTON, PageTitle } from '../components/Common';
import { QrView } from '../components/QrView';
import { keepPrivate } from '../common/Private';

@Entry
@ComponentV2
struct JoiningPage {
  // The model's joining, a field so that the monitor sees its step.
  @Local joining: Joining = app.joining;
  @Local scanError: string = '';
  @Local typed: string = '';
  private adds: boolean = false;
  private opened: boolean = false;
  // The last thing begun was this phone's own code, which "Try again" shows.
  private own: boolean = false;

  aboutToAppear(): void {
    // The code and the digits let whoever sees them join.
    keepPrivate(getContext(this), true);
    this.adds = app.beginJoining();
  }

  // The camera opens with the page, once.
  onPageShow(): void {
    if (!this.opened) {
      this.opened = true;
      this.scan();
    }
  }

  aboutToDisappear(): void {
    this.joining.stop();
    keepPrivate(getContext(this), false);
  }

  @Monitor('joining.step')
  done(): void {
    if (this.joining.step !== Step.DONE) {
      return;
    }
    if (this.adds) {
      const name = this.joining.name;
      this.getUIContext().getPromptAction().showToast({ message: t('event_joined', name) });
      router.back();
    } else {
      router.clear();
      router.replaceUrl({ url: 'pages/Main' });
    }
  }

  async scan(): Promise<void> {
    this.scanError = '';
    this.own = false;
    await this.joining.stop();
    const s = await scanQr(getContext(this) as common.UIAbilityContext);
    if (s.text !== undefined) {
      this.joining.scanned(s.text);
    } else if (s.failure !== undefined) {
      this.scanError = Errors.shown(s.failure);
    }
  }

  show(): void {
    this.scanError = '';
    this.own = true;
    this.joining.show();
  }

  take(): void {
    this.scanError = '';
    this.own = false;
    this.joining.typed(this.typed);
    this.typed = '';
  }

  // The person may give a code now.
  gives(): boolean {
    const s = this.joining.step;
    return s === Step.IDLE || s === Step.SHOWS || s === Step.FAILED;
  }

  build() {
    Scroll() {
      Column({ space: 16 }) {
        PageTitle({ title: this.adds ? $r('app.string.admit_title') : $r('app.string.start_join'), back: () => {
          router.back();
        } })
        if (this.joining.step === Step.ASKS) {
          Text(t('join_add_name', this.joining.name)).fontSize(20).fontColor($r('app.color.text'))
          Text(t('join_says', saidKind(this.joining.kind), keyPlace(this.joining.keys))).fontColor($r('app.color.secondary'))
          Button($r('app.string.add'), { type: ButtonType.Capsule })
            .width('100%')
            .onClick(() => {
              this.joining.confirm();
            })
          Button($r('app.string.cancel'), { type: ButtonType.Capsule, buttonStyle: ButtonStyleMode.NORMAL }).attributeModifier(NORMAL_BUTTON)
            .width('100%')
            .onClick(() => {
              if (this.own) {
                this.joining.stop().then(() => this.show());
              } else {
                this.scan();
              }
            })
        }
        BusyLine({ busy: this.joining.step === Step.BEGINS })
        BusyLine({ busy: this.joining.step === Step.LOOKS, label: $r('app.string.join_looking') })
        BusyLine({ busy: this.joining.step === Step.ADDS, label: t('join_waiting', this.joining.name) })
        BusyLine({ busy: this.joining.step === Step.WAITS, label: $r('app.string.join_confirm') })
        if (this.joining.step === Step.SHOWS) {
          Column() {
            QrView({ modules: this.joining.modules, side: 260 })
          }
          .width('100%')
          .alignItems(HorizontalAlign.Center)
          if (this.joining.digits.length > 0 && this.joining.error.length === 0) {
            Text(shownDigits(this.joining.digits))
              .fontSize(34)
              .fontFamily('monospace')
              .fontWeight(FontWeight.Bold)
              .letterSpacing(4)
              .fontColor($r('app.color.text'))
              .width('100%')
              .textAlign(TextAlign.Center)
              .accessibilityText(this.joining.digits.split('').join(' '))
          }
        }
        ErrorText({ text: this.scanError })
        ErrorText({ text: this.joining.error })
        if (this.joining.step === Step.SHOWS && !this.adds && this.joining.error.length > 0) {
          Button($r('app.string.join_new_digits'), { type: ButtonType.Capsule })
            .width('100%')
            .onClick(() => {
              this.joining.newDigits();
            })
        }
        if (this.gives()) {
          Text(this.hint()).fontSize(14).fontColor($r('app.color.secondary'))
          Button($r('app.string.scan_qr'), { type: ButtonType.Capsule })
            .width('100%')
            .onClick(() => {
              this.scan();
            })
          if (this.joining.step !== Step.SHOWS) {
            Button($r('app.string.show_qr'), { type: ButtonType.Capsule, buttonStyle: ButtonStyleMode.NORMAL }).attributeModifier(NORMAL_BUTTON)
              .width('100%')
              .onClick(() => {
                this.show();
              })
          }
          TextInput({ placeholder: this.adds ? $r('app.string.add_code_field') : $r('app.string.join_code_field'), text: this.typed })
            .fontFamily('monospace')
            .onChange((v: string) => {
              this.typed = v;
            })
            .onSubmit(() => {
              if (this.typed.trim().length > 0) {
                this.take();
              }
            })
          Button(this.adds ? $r('app.string.add') : $r('app.string.start_join'),
            { type: ButtonType.Capsule, buttonStyle: ButtonStyleMode.NORMAL }).attributeModifier(NORMAL_BUTTON)
            .width('100%')
            .enabled(this.typed.trim().length > 0)
            .onClick(() => {
              this.take();
            })
        }
        if (this.joining.step === Step.OVER) {
          Button($r('app.string.try_again'), { type: ButtonType.Capsule })
            .width('100%')
            .onClick(() => {
              if (this.own) {
                this.show();
              } else {
                this.scan();
              }
            })
        }
      }
      .padding(24)
      .alignItems(HorizontalAlign.Start)
      .width('100%')
    }
    .width('100%')
    .height('100%')
    .backgroundColor($r('app.color.background'))
  }

  hint(): Resource {
    if (this.joining.step === Step.SHOWS) {
      return this.adds ? $r('app.string.add_code_hint') : $r('app.string.join_code_hint');
    }
    return this.adds ? $r('app.string.add_scan_hint') : $r('app.string.join_on_main');
  }
}
