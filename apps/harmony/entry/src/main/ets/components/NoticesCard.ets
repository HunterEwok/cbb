// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The notices of the screen NT (docs/scenario.md), over the devices on Home:
// each in a sentence, with what it leads to.

import { LengthMetrics } from '@kit.ArkUI';
import { cbb } from '../api/cbb';
import { can } from '../core/ScreenLogic';
import { NT } from '../core/Screens';
import { t } from '../core/Text';
import { refusedWords } from '../core/Words';
import { Asked, Press, Problem, Question, Waits, waits } from './ScreenParts';

// Where a button of a notice leads.
export class NoticeWay {
  // 'answer', 'leave', 'move' or 'device'.
  to: string = '';
  // The request that AD answers, or the ID of the device in hex.
  id: string = '';
}

function buttonTitle(name: string, n: cbb.api.v1.INotice): string {
  switch (name) {
    case NT.notMe:
      return t('root_changed_not_me');
    case NT.answer:
      return t('answer');
    case NT.erase:
      return t('erase_yubikey');
    case NT.gone:
      return t(n.args?.['yubikey'] !== undefined ? 'yubikey_gone' : 'sheet_destroyed');
    case NT.move:
      return t('move_group');
    default:
      return t('open_device');
  }
}

// What to do with a recovery key that the person used; '' for another notice.
function usedKeyText(n: cbb.api.v1.INotice): string {
  if (n.kind === 'last_recovery_key') {
    return t('keep_recovery_key');
  }
  if (n.kind !== 'former_recovery_key') {
    return '';
  }
  const name = n.args?.['name'];
  const card = n.args?.['yubikey'];
  const has = name !== undefined ? `${t('new_copy_group', name)} ` : '';
  return has + (card === undefined ? t('recovery_key_you') : t('recovery_key_you_used', card));
}

// Of an action on a device whose card is closed now.
function refusedText(n: cbb.api.v1.INotice, device: string): string {
  const code = n.args?.['code'] ?? '';
  let why = 'late';
  if (n.kind === 'cancel_refused') {
    why = 'stays';
  } else if (code.startsWith('command/')) {
    why = code.substring('command/'.length);
  } else if (n.kind === 'action_refused') {
    why = '';
  }
  return refusedWords(why, device);
}

// A notice in a sentence. names has the devices' names by their IDs in hex.
export function noticeText(row: cbb.api.v1.NoticesScreen.IRow, names: Map<string, string>): string {
  const n: cbb.api.v1.INotice = row.notice ?? {};
  const device = row.device ?? '';
  switch (n.kind) {
    case 'change_arriving':
      return t('notice_change_arriving');
    case 'asks_to_join':
      return t('asks_join_group', device, n.args?.['by'] ?? '');
    case 'device_left':
      return t('notice_device_left', device);
    case 'action_refused':
    case 'action_no_answer':
    case 'cancel_refused':
      return refusedText(n, device);
    case 'admins_chip_key':
      // The group moved here, and its admins added devices alone before.
      return t('error_admins_chip_key');
    case 'recovery_not_saved':
      return t('groups_recovery_key');
    case 'root_changed':
      return t('root_changed_body', n.args?.['name'] ?? '', n.args?.['from'] ?? '');
    case 'group_conflict':
      return t('there_two_different');
    case 'device_key_copied':
      return t('key_copied_another', device);
    case 'refused':
      return t('device_refused_command', names.get(n.args?.['by'] ?? '') ?? n.args?.['by'] ?? '');
    default: {
      const used = usedKeyText(n);
      return used.length > 0 ? used : n.kind ?? '';
    }
  }
}

@ComponentV2
struct NoticeRow {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param @Require row: cbb.api.v1.NoticesScreen.IRow = {};
  @Param @Require text: string = '';
  @Event press: (button: string) => void = () => {};

  buttons(): string[] {
    return (this.row.buttons ?? []).filter((b: string) => b !== NT.close);
  }

  build() {
    Column({ space: 8 }) {
      Row({ space: 8 }) {
        Text(this.text).fontSize(14).fontColor($r('app.color.text')).layoutWeight(1)
        if ((this.row.buttons ?? []).includes(NT.close)) {
          // A target a finger hits: 48 vp square.
          Button({ type: ButtonType.Circle }) {
            Text('✕').fontSize(14).fontColor($r('app.color.secondary'))
          }
          .id(NT.close)
          .width(48)
          .height(48)
          .backgroundColor(Color.Transparent)
          .accessibilityText(t('close'))
          .enabled(can(this.screen, NT.close))
          .onClick(() => {
            this.press(NT.close);
          })
        }
      }
      .alignItems(VerticalAlign.Top)
      .width('100%')
      if (this.buttons().length > 0) {
        // Under one another where a line is too short for them.
        Flex({ wrap: FlexWrap.Wrap, space: { main: LengthMetrics.vp(8), cross: LengthMetrics.vp(8) } }) {
          ForEach(this.buttons(), (name: string) => {
            Button(buttonTitle(name, this.row.notice ?? {}), { type: ButtonType.Capsule, buttonStyle: ButtonStyleMode.NORMAL })
              .id(name)
              .fontColor($r('app.color.accent'))
              .backgroundColor($r('app.color.background'))
              .enabled(can(this.screen, name))
              .onClick(() => {
                this.press(name);
              })
          }, (name: string) => name)
        }
      }
    }
    .alignItems(HorizontalAlign.Start)
    .width('100%')
  }
}

@ComponentV2
export struct NoticesCard {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param problem: string = '';
  @Param names: Map<string, string> = new Map();
  // Opens the screen that a notice leads to.
  @Event go: (way: NoticeWay) => void = () => {};
  @Event press: Press = () => {};
  // What is asked before a button of this notice does it.
  @Local asks: string = '';
  @Local of: cbb.api.v1.INotice = {};
  @Local asking: boolean = false;
  @Local pin: string = '';

  rows(): cbb.api.v1.NoticesScreen.IRow[] {
    return (this.screen.notices?.notices ?? []).filter((r: cbb.api.v1.NoticesScreen.IRow) => (r.notice ?? undefined) !== undefined);
  }

  lead(to: string, id: string): void {
    this.go({ to: to, id: id });
  }

  pressed(name: string, n: cbb.api.v1.INotice): void {
    switch (name) {
      case NT.close:
        this.press(NT.close, { notice: { id: n.id } });
        break;
      case NT.answer:
        this.lead('answer', n.args?.['request'] ?? '');
        break;
      case NT.move:
        this.lead('move', '');
        break;
      case NT.notMe:
      case NT.erase:
      case NT.gone:
        this.of = n;
        this.asks = name;
        this.asking = true;
        break;
      default:
        this.lead('device', n.args?.['device'] ?? '');
    }
  }

  question(): Question {
    const q = new Question();
    q.tag = `${this.asks}.yes`;
    if (this.asks === NT.erase) {
      q.title = t('erase_recovery_key');
      q.body = t('recovery_key_you_used_goes', this.of.args?.['yubikey'] ?? '');
      q.yes = t('erase');
    } else if (this.asks === NT.gone) {
      q.title = t('recovery_key_you_used_gone');
      q.body = t('cbb_asks_about');
      q.yes = buttonTitle(NT.gone, this.of);
    } else {
      q.title = t('root_changed_not_me_title');
      q.body = t('root_changed_not_me_body');
      q.yes = t('settings_leave');
    }
    return q;
  }

  confirmed(): void {
    const pin = this.pin;
    this.pin = '';
    this.asking = false;
    if (this.asks === NT.erase) {
      this.press(NT.erase, { notice: { id: this.of.id, card: { pin: pin } } });
    } else if (this.asks === NT.gone) {
      this.press(NT.gone, { notice: { id: this.of.id } });
    } else {
      this.lead('leave', '');
    }
  }

  @Builder
  asked() {
    Asked({
      question: this.question(), able: this.asks !== NT.erase || this.pin.length > 0,
      confirm: () => {
        this.confirmed();
      },
      refuse: () => {
        this.pin = '';
        this.asking = false;
      }
    }) {
      if (this.asks === NT.erase) {
        TextInput({ placeholder: t('yubikey_pin'), text: this.pin })
          .id('NT.pin')
          .type(InputType.Password)
          .maxLength(8)
          .onChange((v: string) => {
            this.pin = v;
          })
      }
    }
  }

  build() {
    Column() {
      if (this.rows().length > 0 || this.problem.length > 0) {
        Column({ space: 14 }) {
          ForEach(this.rows(), (row: cbb.api.v1.NoticesScreen.IRow) => {
            NoticeRow({
              screen: this.screen, row: row, text: noticeText(row, this.names), press: (name: string) => {
                this.pressed(name, row.notice ?? {});
              }
            })
          }, (row: cbb.api.v1.NoticesScreen.IRow) => `${noticeText(row, this.names)}:${JSON.stringify(row)}`)
          if (waits(this.screen) === cbb.api.v1.Screen.Wait.What.CARD) {
            Waits({ screen: this.screen })
          }
          Problem({ screen: NT.screen, text: this.problem })
        }
        .id('NT')
        .padding(16)
        .borderRadius(14)
        .backgroundColor($r('app.color.surface'))
        .width('100%')
      }
    }
    .width('100%')
    .bindSheet(this.asking!!, this.asked(), { height: SheetSize.FIT_CONTENT, showClose: false, dragBar: false })
  }
}
