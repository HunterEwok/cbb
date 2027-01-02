// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The screen GC (docs/scenario.md), on the main device: which other devices
// keep a copy of the group, from which the recovery key brings it back.

import { cbb } from '../api/cbb';
import { hex } from '../core/Engine';
import { can } from '../core/ScreenLogic';
import { GC } from '../core/Screens';
import { t } from '../core/Text';
import { Card, EngineAway, Hint, listed, Press, Problem } from './ScreenParts';

const State = cbb.api.v1.CopiesScreen.State;

function state(r: cbb.api.v1.CopiesScreen.IRow): string {
  if (r.state === State.PRESENT) {
    return t('present_copy');
  }
  if (r.state === State.OLD) {
    return t('old_copy');
  }
  return t(r.keeps ? 'no_copy_yet' : 'keeps_copy');
}

// What the line of the settings that opens GC says: the devices with the
// present copy of the group, by their names.
export function copiesText(names: string[]): string {
  return names.length === 0 ? t('only_device') : listed(names);
}

@ComponentV2
struct CopyRow {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param @Require row: cbb.api.v1.CopiesScreen.IRow = {};
  @Event press: Press = () => {};

  button(): string {
    return this.row.keeps ? GC.drop : GC.keep;
  }

  build() {
    Row({ space: 12 }) {
      Column({ space: 2 }) {
        Text(this.row.device?.name ?? '').fontSize(16).fontColor($r('app.color.text')).width('100%')
        Hint({ text: state(this.row) })
      }
      .layoutWeight(1)
      // The switch shows what the group says, which follows a press.
      Toggle({ type: ToggleType.Switch, isOn: this.row.keeps === true })
        .id(this.button())
        .accessibilityText(this.row.device?.name ?? '')
        .selectedColor($r('app.color.accent'))
        .enabled(this.row.can === true && can(this.screen, this.button()))
        .onChange((on: boolean) => {
          if (on !== (this.row.keeps === true)) {
            this.press(this.button(), { device: { device: this.row.device?.id } });
          }
        })
    }
    .constraintSize({ minHeight: 48 })
    .width('100%')
  }
}

@ComponentV2
export struct CopiesForm {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param problem: string = '';
  @Event press: Press = () => {};

  build() {
    Column({ space: 16 }) {
      EngineAway({ screen: this.screen })
      Card() {
        if ((this.screen.copies?.devices ?? []).length === 0) {
          Hint({ text: t('other_computer_phone') })
        }
        // The key has the problem too: a press that did not go through turns
        // the switch back.
        ForEach(this.screen.copies?.devices ?? [], (row: cbb.api.v1.CopiesScreen.IRow) => {
          CopyRow({
            screen: this.screen, row: row, press: (name: string, given?: cbb.api.v1.IScreenPress) => {
              this.press(name, given);
            }
          })
        }, (row: cbb.api.v1.CopiesScreen.IRow) => `${hex(row.device?.id)}:${row.device?.name}:${row.state}:${row.keeps}:${row.can}:${this.problem}`)
      }
      Hint({ text: t('if_device_lost') })
      if (this.screen.copies && !this.screen.copies.recovery) {
        Text(t('group_recovery_key')).id('GC.recovery').fontSize(16).fontColor($r('app.color.error')).width('100%')
      } else if (this.screen.copies?.alone) {
        Text(t('other_device_present')).id('GC.alone').fontSize(16).fontColor($r('app.color.error')).width('100%')
      }
      Problem({ screen: GC.screen, text: this.problem })
    }
    .width('100%')
  }
}
