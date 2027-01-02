// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What this device may do to the one of the screen DC (docs/scenario.md): its
// mute, the row of icons, the actions a row each with the dangerous ones last
// and red, what waits and what came of the last one. What the device is, the
// app shows around it.

import { cbb } from '../api/cbb';
import { can, has } from '../core/ScreenLogic';
import { DC } from '../core/Screens';
import { t } from '../core/Text';
import { about, actionTitle } from '../common/DeviceTexts';
import { MuteTime, muteTimes, untilText } from '../common/MuteTime';
import { Asked, EngineAway, Hint, Look, Press, Problem, Question, WideButton } from './ScreenParts';

// What the sheet over the card shows: a choice, or a question before a press.
enum Shows {
  MUTE,
  ACTIONS,
  RENAME,
  MAKE_ADMIN,
  TAKE_ADMIN,
  ASK_AGAIN,
  ACTIONS_OFF,
  ACTION,
  REMOVE
}

// The icon and the name of a button of the card's row.
class Face {
  name: string = '';
  symbol: string = '';
  title: string = '';
}

function faces(screen: cbb.api.v1.IScreen): Face[] {
  const all: Face[] = [
    { name: DC.paste, symbol: '⌨', title: t('paste') },
    { name: DC.sendFiles, symbol: '📎', title: t('send_files') },
    { name: DC.mute, symbol: '🔇', title: t('device_mute') },
    { name: DC.action, symbol: '⚡', title: t('quick_actions_2') }
  ];
  return all.filter((f: Face) => has(screen, f.name));
}

@ComponentV2
struct Icon {
  @Param @Require face: Face = new Face();
  @Param @Require able: boolean = false;
  @Event press: () => void = () => {};

  build() {
    Button({ type: ButtonType.Normal, buttonStyle: ButtonStyleMode.NORMAL }) {
      Column({ space: 4 }) {
        Text(this.face.symbol).fontSize(22).fontColor($r('app.color.accent'))
        Text(this.face.title).fontSize(12).fontWeight(FontWeight.Medium).fontColor($r('app.color.accent')).textAlign(TextAlign.Center)
      }
      .justifyContent(FlexAlign.Center)
    }
    .id(this.face.name)
    .accessibilityText(this.face.title)
    .enabled(this.able)
    .opacity(this.able ? 1 : 0.5)
    .backgroundColor($r('app.color.surface'))
    .borderRadius(14)
    .padding({ left: 4, right: 4, top: 8, bottom: 8 })
    .constraintSize({ minHeight: 72 })
    .layoutWeight(1)
    .onClick(() => {
      this.press();
    })
  }
}

@ComponentV2
export struct DeviceCard {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param problem: string = '';
  // Opens PS, and the choice of files (DC8).
  @Event paste: () => void = () => {};
  @Event files: () => void = () => {};
  @Event press: Press = () => {};
  @Local shows: Shows = Shows.MUTE;
  @Local open: boolean = false;
  @Local action: string = '';
  @Local typed: string = '';

  card(): cbb.api.v1.IDeviceScreen {
    return this.screen.device ?? {};
  }

  name(): string {
    return about(this.screen);
  }

  show(what: Shows): void {
    this.shows = what;
    this.open = true;
  }

  done(): string {
    switch (this.card().done) {
      case DC.paste:
        return t('pasted');
      case DC.action:
        return t('action_done');
      case DC.actionsOff:
        return t('actions_off_done');
      default:
        return '';
    }
  }

  // Why some buttons cannot be pressed now; what waits says so itself.
  why(): string {
    const grey = this.card().grey ?? [];
    const said: string[] = [];
    if (grey.some((g: cbb.api.v1.DeviceScreen.IGrey) => g.why === 'offline')) {
      said.push(t('offline_some_needs'));
    }
    if (grey.some((g: cbb.api.v1.DeviceScreen.IGrey) => g.why === 'file_key')) {
      said.push(t('cannot_admin_keys'));
    }
    return said.join(' ');
  }

  rows(): string[] {
    return [DC.rename, DC.makeAdmin, DC.askAgain, DC.takeAdmin, DC.remove].filter((b: string) => has(this.screen, b));
  }

  rowTitle(name: string): string {
    switch (name) {
      case DC.rename:
        return t('device_rename');
      case DC.makeAdmin:
        return t('device_make_admin');
      case DC.askAgain:
        return t('ask_me_again');
      case DC.takeAdmin:
        return t('device_take_admin');
      default:
        return t('device_remove');
    }
  }

  pressIcon(name: string): void {
    if (name === DC.paste) {
      this.paste();
    } else if (name === DC.sendFiles) {
      this.files();
    } else {
      this.show(name === DC.mute ? Shows.MUTE : Shows.ACTIONS);
    }
  }

  pressRow(name: string): void {
    if (name === DC.rename) {
      this.typed = this.name();
      this.show(Shows.RENAME);
    } else if (name === DC.makeAdmin) {
      this.show(Shows.MAKE_ADMIN);
    } else if (name === DC.askAgain) {
      this.show(Shows.ASK_AGAIN);
    } else if (name === DC.takeAdmin) {
      this.show(Shows.TAKE_ADMIN);
    } else {
      this.show(Shows.REMOVE);
    }
  }

  question(): Question {
    const q = new Question();
    const name = this.name();
    switch (this.shows) {
      case Shows.RENAME:
        q.title = t('rename_title', name);
        q.body = t('rename_body');
        q.yes = t('device_rename');
        q.danger = false;
        q.tag = 'DC9.yes';
        break;
      case Shows.MAKE_ADMIN:
        q.title = t('make_admin_title', name);
        q.body = t('device_make_admin_phone_confirm');
        q.yes = t('device_make_admin');
        q.danger = false;
        q.tag = 'DC6.yes';
        break;
      case Shows.TAKE_ADMIN:
        q.title = t('take_admin_title', name);
        q.body = t('device_take_admin_confirm');
        q.yes = t('device_take_admin');
        q.tag = 'DC7.yes';
        break;
      case Shows.ASK_AGAIN:
        q.title = t('ask_again_about', name);
        q.body = t('you_then_confirm');
        q.yes = t('ask_again');
        q.danger = false;
        q.tag = 'DC22.yes';
        break;
      case Shows.ACTIONS_OFF:
        q.title = t('actions_off_title', name);
        q.body = t('actions_off_body');
        q.yes = t('actions_off');
        q.tag = 'DC5.off.yes';
        break;
      case Shows.ACTION:
        q.title = t('action_confirm_title', actionTitle(this.action), name);
        q.body = t('action_confirm_body');
        q.yes = actionTitle(this.action);
        q.tag = 'DC5.yes';
        break;
      default:
        q.title = t('remove_title', name);
        q.body = t('will_no_longer_sync');
        q.yes = t('device_remove');
        q.tag = 'DC12.yes';
    }
    return q;
  }

  confirmed(): void {
    this.open = false;
    switch (this.shows) {
      case Shows.RENAME:
        this.press(DC.rename, { name: this.typed });
        break;
      case Shows.MAKE_ADMIN:
        this.press(DC.makeAdmin);
        break;
      case Shows.TAKE_ADMIN:
        this.press(DC.takeAdmin);
        break;
      case Shows.ASK_AGAIN:
        this.press(DC.askAgain);
        break;
      case Shows.ACTIONS_OFF:
        this.press(DC.actionsOff);
        break;
      case Shows.ACTION:
        this.press(DC.action, { action: this.action });
        break;
      default:
        this.press(DC.remove);
    }
  }

  // How long the mute lasts, or which action runs.
  @Builder
  choices() {
    Scroll() {
      Column({ space: 12 }) {
        Text(t(this.shows === Shows.MUTE ? 'device_mute' : 'quick_actions_2'))
          .fontSize(20).fontWeight(FontWeight.Bold).fontColor($r('app.color.text')).width('100%')
        Hint({ text: t(this.shows === Shows.MUTE ? 'device_mute_note' : 'computer_runs_only') })
        if (this.shows === Shows.MUTE) {
          ForEach(muteTimes(), (m: MuteTime) => {
            WideButton({
              label: m.title, tag: `DC10.${m.title}`, press: () => {
                this.open = false;
                this.press(DC.mute, { forMs: m.ms });
              }
            })
          }, (m: MuteTime) => m.title)
        } else {
          ForEach(this.card().actions ?? [], (a: cbb.api.v1.DeviceScreen.IAction) => {
            WideButton({
              label: actionTitle(a.id ?? ''), tag: `DC5.${a.id}`, press: () => {
                this.action = a.id ?? '';
                if (a.twice) {
                  this.show(Shows.ACTION);
                } else {
                  this.open = false;
                  this.press(DC.action, { action: a.id });
                }
              }
            })
          }, (a: cbb.api.v1.DeviceScreen.IAction) => `${a.id}:${a.twice}`)
          if (has(this.screen, DC.actionsOff)) {
            WideButton({
              label: t('actions_off'), look: Look.DANGER, able: can(this.screen, DC.actionsOff), tag: DC.actionsOff, press: () => {
                this.show(Shows.ACTIONS_OFF);
              }
            })
          }
        }
        WideButton({
          label: t('cancel'), tag: 'DC.close', press: () => {
            this.open = false;
          }
        })
      }
      .padding(24)
      .width('100%')
    }
    .backgroundColor($r('app.color.background'))
  }

  @Builder
  over() {
    if (this.shows === Shows.MUTE || this.shows === Shows.ACTIONS) {
      this.choices()
    } else {
      Asked({
        question: this.question(), able: this.shows !== Shows.RENAME || this.typed.trim().length > 0,
        confirm: () => {
          this.confirmed();
        },
        refuse: () => {
          this.open = false;
        }
      }) {
        if (this.shows === Shows.RENAME) {
          TextInput({ placeholder: t('device_name'), text: this.typed })
            .id('DC.name')
            .maxLength(64)
            .onChange((v: string) => {
              this.typed = v;
            })
        }
      }
    }
  }

  // A muted device: until when, and the way back.
  @Builder
  muted() {
    Row({ space: 8 }) {
      Text(`🔇 ${untilText(Number(this.card().device?.standing?.mutedUntilMs ?? 0)).length > 0 ?
        t('muted_until', untilText(Number(this.card().device?.standing?.mutedUntilMs ?? 0))) : t('muted')}`)
        .id('DC.muted')
        .fontSize(16)
        .fontColor($r('app.color.error'))
        .layoutWeight(1)
      if (has(this.screen, DC.unmute)) {
        Button(t('device_unmute'), { type: ButtonType.Capsule, buttonStyle: ButtonStyleMode.NORMAL })
          .id(DC.unmute)
          .fontColor($r('app.color.accent'))
          .backgroundColor($r('app.color.background'))
          .enabled(can(this.screen, DC.unmute))
          .onClick(() => {
            this.press(DC.unmute);
          })
      }
    }
    .padding(16)
    .borderRadius(14)
    .backgroundColor($r('app.color.surface'))
    .width('100%')
  }

  // Whom the action waits for, and Cancel where it has a way back.
  @Builder
  waits() {
    Row({ space: 8 }) {
      LoadingProgress().width(20).height(20).color($r('app.color.accent'))
      Text(this.card().waits?.stage === cbb.api.v1.Pending.Stage.CANCELLING ? t('cancelling') : t('waiting_confirm', this.name()))
        .id('DC.wait')
        .fontSize(14)
        .fontColor($r('app.color.secondary'))
        .layoutWeight(1)
      if (has(this.screen, DC.cancel)) {
        Button(t('cancel'), { type: ButtonType.Capsule, buttonStyle: ButtonStyleMode.NORMAL })
          .id(DC.cancel)
          .fontColor($r('app.color.accent'))
          .backgroundColor($r('app.color.surface'))
          .enabled(can(this.screen, DC.cancel))
          .onClick(() => {
            this.press(DC.cancel);
          })
      }
    }
    .width('100%')
  }

  build() {
    Column({ space: 16 }) {
      if (this.screen.device) {
        EngineAway({ screen: this.screen })
        if (this.card().device?.standing?.muted || has(this.screen, DC.unmute)) {
          this.muted()
        }
        if (this.card().waits) {
          this.waits()
        }
        if (this.problem.length > 0) {
          Problem({ screen: DC.screen, text: this.problem })
        } else if (this.done().length > 0) {
          Text(`✓ ${this.done()}`).id('DC.done').fontSize(16).fontColor($r('app.color.accent')).width('100%')
        }
        if (faces(this.screen).length > 0) {
          Row({ space: 8 }) {
            ForEach(faces(this.screen), (f: Face) => {
              Icon({
                face: f, able: can(this.screen, f.name), press: () => {
                  this.pressIcon(f.name);
                }
              })
            }, (f: Face) => `${f.name}:${f.title}`)
          }
          .alignItems(VerticalAlign.Top)
          .width('100%')
        }
        if (this.rows().length > 0) {
          Column() {
            ForEach(this.rows(), (name: string, i: number) => {
              if (i > 0) {
                Divider().color($r('app.color.grid'))
              }
              Button({ type: ButtonType.Normal, buttonStyle: ButtonStyleMode.TEXTUAL }) {
                Text(this.rowTitle(name))
                  .fontSize(16)
                  .fontWeight(FontWeight.Medium)
                  .fontColor(name === DC.takeAdmin || name === DC.remove ? $r('app.color.error') : $r('app.color.accent'))
                  .width('100%')
              }
              .id(name)
              .enabled(can(this.screen, name))
              .opacity(can(this.screen, name) ? 1 : 0.5)
              .padding(16)
              .constraintSize({ minHeight: 48 })
              .width('100%')
              .onClick(() => {
                this.pressRow(name);
              })
            }, (name: string, i: number) => `${i}:${name}`)
          }
          .borderRadius(14)
          .clip(true)
          .backgroundColor($r('app.color.surface'))
          .width('100%')
        }
        if (this.why().length > 0) {
          Hint({ text: this.why(), tag: 'DC.why' })
        }
        if (!this.card().manages && this.card().device?.self !== true) {
          Hint({ text: t('device_admin_group') })
        }
      }
    }
    .width('100%')
    .bindSheet(this.open!!, this.over(), { height: SheetSize.FIT_CONTENT, showClose: false, dragBar: false })
  }
}
