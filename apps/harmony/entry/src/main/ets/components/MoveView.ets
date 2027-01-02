// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The screen MV: the group moves to this device, or comes back on it
// (docs/scenario.md), and the screen CR until the recovery key is there. The
// new recovery key has a view of its own (RecoveryView).

import { cbb } from '../api/cbb';
import { hex } from '../core/Engine';
import { can, has } from '../core/ScreenLogic';
import { CR, MV } from '../core/Screens';
import { t } from '../core/Text';
import { canReachCard } from '../common/YubiKey';
import { KeyGuardNote } from './Common';
import { Card, CodeScan, dayAndTime, Hint, LogicButton, Look, Press, Problem, Remark, Waits, WideButton } from './ScreenParts';

// May the keys of the group lie in a file? CR and MV ask it.
@ComponentV2
struct KeysInFile {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param @Require name: string = '';
  @Event press: () => void = () => {};

  build() {
    Column({ space: 16 }) {
      Text(t('keep_groups_keys')).fontSize(18).fontWeight(FontWeight.Medium).fontColor($r('app.color.text')).width('100%')
      Hint({ text: t('device_hardware_keeps') })
      LogicButton({
        screen: this.screen, name: this.name, label: t('join_notice_go'), look: Look.ACCENT, press: () => {
          this.press();
        }
      })
    }
    .width('100%')
  }
}

@ComponentV2
export struct CreateView {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param problem: string = '';
  @Event press: Press = () => {};

  build() {
    Column({ space: 16 }) {
      Problem({ screen: CR.screen, text: this.problem })
      Waits({ screen: this.screen })
      if (this.screen.create?.step === cbb.api.v1.CreateScreen.Step.BEGIN) {
        KeyGuardNote({ hint: true })
        LogicButton({
          screen: this.screen, name: CR.create, label: t('start_new_group'), look: Look.ACCENT, press: () => {
            this.press(CR.create);
          }
        })
      } else if (this.screen.create?.step === cbb.api.v1.CreateScreen.Step.KEYS_IN_FILE) {
        KeysInFile({
          screen: this.screen, name: CR.keysInFile, press: () => {
            this.press(CR.keysInFile);
          }
        })
      }
    }
    .alignItems(HorizontalAlign.Start)
    .width('100%')
  }
}

// The recovery key: the sheet's QR code, its text, or a YubiKey. Nothing of
// it stays in the fields once the logic has it, or the person leaves.
@ComponentV2
struct RecoveryKeyForm {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param @Require sheet: string = '';
  @Param @Require card: string = '';
  @Event press: Press = () => {};
  @Local typed: string = '';
  @Local pin: string = '';
  @Local byCard: boolean = false;

  aboutToDisappear(): void {
    this.typed = '';
    this.pin = '';
  }

  // Six to eight characters, not only digits.
  pinFits(): boolean {
    return this.pin.length >= 6 && this.pin.length <= 8;
  }

  giveCard(): void {
    const given = this.pin;
    this.pin = '';
    this.press(this.card, { card: { pin: given } });
  }

  giveText(): void {
    const given = this.typed;
    this.typed = '';
    this.press(this.sheet, { sheet: { text: given } });
  }

  build() {
    Column({ space: 16 }) {
      if (this.byCard) {
        TextInput({ placeholder: t('yubikey_pin'), text: this.pin })
          .id('MV.pin')
          .type(InputType.Password)
          .maxLength(8)
          .enabled(can(this.screen, this.card))
          .onChange((v: string) => {
            this.pin = v;
          })
        LogicButton({
          screen: this.screen, name: this.card, label: t('use_yubikey'), look: Look.ACCENT, fits: this.pinFits(), press: () => {
            this.giveCard();
          }
        })
        Hint({ text: t('yubikey_insert_or_hold') })
      } else {
        CodeScan({
          able: can(this.screen, this.sheet), tag: 'MV.scan', look: Look.QUIET, found: (text: string) => {
            this.press(this.sheet, { sheet: { qr: text } });
          }
        })
        TextArea({ placeholder: t('change_root_key_text'), text: this.typed })
          .id('MV.field')
          .fontFamily('monospace')
          .height(120)
          .enabled(can(this.screen, this.sheet))
          .onChange((v: string) => {
            this.typed = v;
          })
        LogicButton({
          screen: this.screen, name: this.sheet, label: t('join_notice_go'), look: Look.ACCENT, fits: this.typed.trim().length > 0, press: () => {
            this.giveText();
          }
        })
        Hint({ text: t('change_root_key_hint') })
      }
      if (canReachCard() || this.byCard) {
        WideButton({
          label: t(this.byCard ? 'use_sheet_instead' : 'yubikey_open'), able: can(this.screen, this.sheet), tag: 'MV.other', press: () => {
            this.typed = '';
            this.pin = '';
            this.byCard = !this.byCard;
          }
        })
      }
    }
    .width('100%')
  }
}

@ComponentV2
export struct MoveView {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param problem: string = '';
  @Event press: Press = () => {};
  // The person adds the key of an earlier move, on the step of this version.
  @Local addsEarlier: boolean = false;

  // One key more was given, or another step came.
  @Monitor('screen.move.step', 'screen.move.again')
  stepChanged(): void {
    this.addsEarlier = false;
  }

  move(): cbb.api.v1.IMoveScreen {
    return this.screen.move ?? {};
  }

  // The device that had the copy, and when the main device made it.
  copyOf(): string {
    const of: string[] = [];
    if ((this.move().from ?? '').length > 0) {
      of.push(this.move().from ?? '');
    }
    if ((this.move().madeMs ?? 0) > 0) {
      of.push(dayAndTime(Number(this.move().madeMs)));
    }
    return of.join(', ');
  }

  nameOf(row: cbb.api.v1.MoveScreen.IRow): string {
    const name = row.device?.name ?? '';
    return name.length > 0 ? name : hex(row.device?.id);
  }

  // Who stays. This device is there without a choice.
  @Builder
  devices() {
    if (this.move().older) {
      Remark({ text: t('group_changed_since'), sign: '⚠️', tag: 'MV.older' })
    }
    if (this.move().alone) {
      Remark({ text: t('other_device_group'), sign: '⚠️', tag: 'MV.alone' })
    }
    if (this.move().again) {
      Remark({ text: t('devices_lost_main'), sign: 'ℹ️', tag: 'MV.again' })
    }
    Card({ title: t('change_root_who_stays') }) {
      ForEach(this.move().devices ?? [], (row: cbb.api.v1.MoveScreen.IRow) => {
        Row({ space: 12 }) {
          Column({ space: 2 }) {
            Text(this.nameOf(row)).fontSize(16).fontColor($r('app.color.text'))
            if (row.main) {
              Hint({ text: t('main_device_until') })
            }
            Hint({ text: t(row.me ? 'device' : row.stays ? 'change_root_stays' : 'change_root_out') })
          }
          .alignItems(HorizontalAlign.Start)
          .layoutWeight(1)
          Toggle({ type: ToggleType.Checkbox, isOn: row.stays === true })
            .id(`${MV.device}.${hex(row.device?.id)}`)
            .selectedColor($r('app.color.accent'))
            .enabled(row.me !== true && can(this.screen, MV.device))
            .accessibilityText(this.nameOf(row))
            .onChange((on: boolean) => {
              // The system calls it too when the app ticks the box.
              if (on !== (row.stays === true)) {
                this.press(MV.device, { device: { device: row.device?.id, stays: on } });
              }
            })
        }
        .width('100%')
      }, (row: cbb.api.v1.MoveScreen.IRow) => `${hex(row.device?.id)}:${this.nameOf(row)}:${row.stays}:${row.main}:${row.me}`)
    }
    if (this.copyOf().length > 0) {
      Hint({ text: t('copy_group_2', this.copyOf()), tag: 'MV.copy' })
    }
    Hint({ text: t('unticked_device_removed') })
    if (has(this.screen, MV.moveAgain)) {
      LogicButton({
        screen: this.screen, name: MV.moveAgain, label: t('change_root_confirm'), look: Look.ACCENT, press: () => {
          this.press(MV.moveAgain);
        }
      })
    } else {
      LogicButton({
        screen: this.screen, name: MV.devicesNext, label: t('join_notice_go'), look: Look.ACCENT, press: () => {
          this.press(MV.devicesNext);
        }
      })
    }
    if (has(this.screen, MV.earlierSheet)) {
      WideButton({
        label: t('add_earlier_key'), able: can(this.screen, MV.earlierSheet), tag: 'MV.earlier', press: () => {
          this.addsEarlier = true;
        }
      })
    }
  }

  build() {
    Column({ space: 16 }) {
      Problem({ screen: MV.screen, text: this.problem })
      Waits({ screen: this.screen })
      if (this.move().step === cbb.api.v1.MoveScreen.Step.KEYS_IN_FILE) {
        KeysInFile({
          screen: this.screen, name: MV.keysInFile, press: () => {
            this.press(MV.keysInFile);
          }
        })
      } else if (this.move().step === cbb.api.v1.MoveScreen.Step.KEY) {
        KeyGuardNote()
        RecoveryKeyForm({
          screen: this.screen, sheet: MV.keySheet, card: MV.keyCard, press: (button: string, given?: cbb.api.v1.IScreenPress) => {
            this.press(button, given);
          }
        })
      } else if (this.move().step === cbb.api.v1.MoveScreen.Step.DEVICES) {
        if (this.addsEarlier && has(this.screen, MV.earlierSheet)) {
          Text(t('if_group_moved')).fontSize(16).fontColor($r('app.color.text'))
          RecoveryKeyForm({
            screen: this.screen, sheet: MV.earlierSheet, card: MV.earlierCard, press: (button: string, given?: cbb.api.v1.IScreenPress) => {
              this.press(button, given);
            }
          })
          WideButton({
            label: t('back'), tag: 'MV.back', press: () => {
              this.addsEarlier = false;
            }
          })
        } else {
          this.devices()
        }
      } else if (can(this.screen, MV.retry)) {
        LogicButton({
          screen: this.screen, name: MV.retry, label: t('try_again'), look: Look.ACCENT, press: () => {
            this.press(MV.retry);
          }
        })
      }
    }
    .alignItems(HorizontalAlign.Start)
    .width('100%')
  }
}
