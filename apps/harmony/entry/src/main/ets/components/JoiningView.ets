// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The screens of a device that joins (docs/scenario.md): AD and IN on the
// device that lets it in, JN and JI on the new one.

import { common } from '@kit.AbilityKit';
import { picker } from '@kit.CoreFileKit';
import { cbb } from '../api/cbb';
import { Errors } from '../core/Errors';
import { can, has } from '../core/ScreenLogic';
import { AD, IN, JI, JN } from '../core/Screens';
import { t } from '../core/Text';
import { saidKind } from '../common/Devices';
import { readInvitation, shareInvitation } from '../common/Invitation';
import { entry } from '../model/Entry';
import { ErrorText } from './Common';
import { QrView } from './QrView';
import { CodeScan, Hint, LogicButton, Look, Press, Problem, Waiting, waits, waitText, WideButton } from './ScreenParts';

const MINUTE_MS: number = 60000;

// The button that takes a code on a screen of a device that joins.
export function codeButton(screen: string): string {
  return screen === AD.screen ? AD.code : screen === JI.screen ? JI.code : JN.code;
}

// The title of such a screen.
export function joiningTitle(screen: string): string {
  switch (screen) {
    case AD.screen:
      return t('admit_title');
    case IN.screen:
      return t('main_invite');
    case JI.screen:
      return t('start_invitation');
    default:
      return t('start_join');
  }
}

// What the button that leaves a joining screen says: "Close" once the other
// side goes on without it, "Cancel" before.
export function joiningLeaves(screen: cbb.api.v1.IScreen): string {
  const done = screen.name === IN.screen || screen.joining?.admin === true || (screen.joining?.asks?.acceptedBy ?? undefined) !== undefined;
  return t(done ? 'close' : 'cancel');
}

// The screen that takes the code of a link that the system opens in the app
// (docs/scenario.md, ST7): that of a new device AD, that of a main device JN,
// an invitation JI; '' for another link.
export function joiningScreen(link: string): string {
  const text = link.toLowerCase();
  if (text.startsWith('cbb://joiner?') || text.startsWith('cbb://watch?')) {
    return AD.screen;
  }
  if (text.startsWith('cbb://pair?')) {
    return JN.screen;
  }
  return text.startsWith('cbb://join#') ? JI.screen : '';
}

// Eight digits in two groups.
function grouped(digits: string): string {
  return digits.length === 8 ? `${digits.substring(0, 4)} ${digits.substring(4)}` : digits;
}

function saidKey(key: cbb.api.v1.KeyLevel | null | undefined): string {
  switch (key) {
    case cbb.api.v1.KeyLevel.KEY_FILES:
      return t('device_keys_file');
    case cbb.api.v1.KeyLevel.KEY_HARDWARE:
      return t('device_keys_hardware');
    default:
      return t('device_keys_unknown');
  }
}

@ComponentV2
struct Heading {
  @Param @Require text: string = '';

  build() {
    Text(this.text).fontSize(22).fontWeight(FontWeight.Medium).fontColor($r('app.color.text')).textAlign(TextAlign.Center).width('100%')
  }
}

// What is said in the middle of the page.
@ComponentV2
struct Said {
  @Param @Require text: string = '';
  @Param tag: string = '';

  build() {
    Text(this.text).id(this.tag).fontSize(16).fontColor($r('app.color.text')).textAlign(TextAlign.Center).width('100%')
  }
}

// A fingerprint of a key, which two people compare.
@ComponentV2
struct Compared {
  @Param @Require screen: string = '';
  @Param @Require fingerprint: string = '';

  build() {
    Text(this.fingerprint)
      .id(`${this.screen}.fingerprint`)
      .fontFamily('monospace')
      .fontSize(20)
      .fontWeight(FontWeight.Bold)
      .fontColor($r('app.color.text'))
      .textAlign(TextAlign.Center)
      .copyOption(CopyOptions.LocalDevice)
      .width('100%')
  }
}

@ComponentV2
struct Code {
  @Param @Require screen: string = '';
  @Param @Require modules: string[] = [];
  @Param @Require label: string = '';

  build() {
    Column() {
      if (this.modules.length > 0) {
        QrView({ modules: this.modules, side: 260 })
          .id(`${this.screen}.qr`)
          .accessibilityText(this.label)
          .borderRadius(14)
          .clip(true)
      }
    }
    .alignItems(HorizontalAlign.Center)
    .width('100%')
  }
}

// How many minutes more a code is good for.
@ComponentV2
struct Minutes {
  @Param @Require ends: number = 0;
  @Local now: number = Date.now();
  private timer: number = -1;

  aboutToAppear(): void {
    this.timer = setInterval(() => {
      this.now = Date.now();
    }, 1000);
  }

  aboutToDisappear(): void {
    clearInterval(this.timer);
  }

  build() {
    Hint({ text: t('code_valid_more', Math.max(0, Math.ceil((this.ends - this.now) / MINUTE_MS))), middle: true })
  }
}

@ComponentV2
export struct JoiningView {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param problem: string = '';
  @Event press: Press = () => {};
  @Local typed: string = '';
  // Why a file with an invitation does not read.
  @Local unread: string = '';

  at(): cbb.api.v1.IJoiningScreen {
    return this.screen.joining ?? {};
  }

  name(): string {
    return this.screen.name ?? '';
  }

  code(): string {
    return codeButton(this.name());
  }

  give(text: string): void {
    this.unread = '';
    this.press(this.code(), { code: text });
  }

  takeHint(): string {
    switch (this.name()) {
      case JI.screen:
        return t('paste_invitations_text');
      case AD.screen:
        return t(this.at().camera ? 'add_scan_hint' : 'new_device_choose');
      default:
        return t('join_on_main');
    }
  }

  // What the screen waits for.
  waiting(): string {
    const at = this.at();
    const what = waits(this.screen);
    switch (what) {
      case cbb.api.v1.Screen.Wait.What.LOOKS:
        return t('join_looking');
      case cbb.api.v1.Screen.Wait.What.ADDS:
        return t('join_waiting_2', at.name ?? '');
      case cbb.api.v1.Screen.Wait.What.SERVER:
        return t('join_dialing');
      case cbb.api.v1.Screen.Wait.What.MAIN_AWAY:
        return t('open_cbb', at.main ?? '');
      case cbb.api.v1.Screen.Wait.What.MAIN_LOOKS:
        return t('looking_new_device', at.main ?? '');
      case cbb.api.v1.Screen.Wait.What.MAIN_ASKS:
        return at.admin && (at.name ?? '').length > 0 ? t('confirm_2', at.name ?? '', at.main ?? '') : t('join_confirm');
      default:
        return what === cbb.api.v1.Screen.Wait.What.MOMENT && this.name() === IN.screen && at.step === cbb.api.v1.JoiningScreen.Step.WAITS ?
          t('invite_opening') : waitText(what);
    }
  }

  // The button of a screen that is over, if it has one.
  again(): string {
    return [AD.again, IN.again, JN.again, JI.again].find((b: string) => has(this.screen, b)) ?? '';
  }

  async openFile(): Promise<void> {
    this.unread = '';
    try {
      const context = this.getUIContext().getHostContext() as common.Context;
      const uris = await entry.errand(() => new picker.DocumentViewPicker(context).select({ maxSelectNumber: 1 }));
      if (uris.length > 0) {
        this.give(readInvitation(uris[0]));
      }
    } catch (e) {
      this.unread = Errors.shown(Errors.unexpected(t('cbb_could_not_read'), e as Object));
    }
  }

  async share(): Promise<void> {
    this.unread = '';
    try {
      const context = this.getUIContext().getHostContext() as common.UIAbilityContext;
      await entry.errand(() => shareInvitation(context, this.at().code?.invite ?? ''));
    } catch (e) {
      this.unread = Errors.shown(Errors.unexpected(t('error_generic'), e as Object));
    }
  }

  // The camera and this device's own code, where the other one shows.
  @Builder
  others() {
    if (has(this.screen, AD.ownCode)) {
      LogicButton({
        screen: this.screen, name: AD.ownCode, label: t('show_qr'), press: () => {
          this.press(AD.ownCode);
        }
      })
    }
    if (has(this.screen, JN.ownCode)) {
      LogicButton({
        screen: this.screen, name: JN.ownCode, label: t('show_qr'), press: () => {
          this.press(JN.ownCode);
        }
      })
    }
    ForEach([AD.scan, JN.scan, JI.scan].filter((b: string) => has(this.screen, b)), (scan: string) => {
      LogicButton({
        screen: this.screen, name: scan, label: t('scan_qr'), press: () => {
          this.press(scan);
        }
      })
    }, (scan: string) => scan)
  }

  // This device's own code; a new one's digits too, unless they are of no use
  // any more.
  @Builder
  ownCode() {
    Code({ screen: this.name(), modules: this.at().code?.modules ?? [], label: t('join_qr_label') })
    if ((this.at().code?.digits ?? '').length > 0) {
      Text(grouped(this.at().code?.digits ?? ''))
        .id(`${this.name()}.digits`)
        .fontFamily('monospace')
        .fontSize(34)
        .fontWeight(FontWeight.Bold)
        .fontColor($r('app.color.text'))
        .textAlign(TextAlign.Center)
        .copyOption(CopyOptions.LocalDevice)
        .accessibilityText((this.at().code?.digits ?? '').split('').join(' '))
        .width('100%')
    }
    Hint({ text: t(this.name() === AD.screen ? 'add_code_hint' : 'join_code_hint'), middle: true })
    if (Number(this.at().code?.expiresMs ?? 0) > 0) {
      Minutes({ ends: Number(this.at().code?.expiresMs ?? 0) })
    }
    this.others()
  }

  // The invitation that this device sends.
  @Builder
  invitation() {
    Code({ screen: IN.screen, modules: this.at().code?.modules ?? [], label: t('invite_qr_label') })
    Hint({ text: t('new_device_open'), middle: true })
    if (Number(this.at().code?.expiresMs ?? 0) > 0) {
      Hint({
        text: t('works_once_until', new Date(Number(this.at().code?.expiresMs ?? 0)).toLocaleTimeString(undefined, { timeStyle: 'short' })),
        middle: true
      })
    }
    if (this.at().secretPath) {
      Said({ text: t('invite_own_server'), tag: 'IN.secret' })
    }
    WideButton({
      label: t('invite_share_2'), look: Look.ACCENT, tag: 'IN.share', press: () => {
        this.share();
      }
    })
  }

  // Who wants to join: what the admin and the device itself say stands over
  // the buttons.
  @Builder
  asks() {
    Heading({ text: t(this.name() === IN.screen ? 'accept' : 'join_add_name_2', this.at().asks?.name ?? '') })
    if (this.at().asks?.acceptedBy) {
      Said({ text: t('forwarded', this.at().asks?.acceptedBy?.name ?? ''), tag: 'AD.by' })
    }
    Hint({
      text: t('join_says_2', saidKind(this.at().asks?.kind ?? cbb.api.v1.DeviceKind.DEVICE_KIND_UNSPECIFIED), saidKey(this.at().asks?.key)),
      middle: true
    })
    if ((this.at().asks?.fingerprint ?? '').length > 0) {
      Hint({ text: t('used_invitation_accept'), middle: true })
      Compared({ screen: this.name(), fingerprint: this.at().asks?.fingerprint ?? '' })
    }
    if (this.at().asks?.thenAlone && this.at().asks?.acceptedBy) {
      Said({ text: t('next_devices_come', this.at().asks?.acceptedBy?.name ?? ''), tag: 'AD.alone' })
    }
    if (this.name() === IN.screen) {
      LogicButton({
        screen: this.screen, name: IN.accept, label: t('accept_2'), look: Look.ACCENT, press: () => {
          this.press(IN.accept);
        }
      })
      LogicButton({
        screen: this.screen, name: IN.decline, label: t('invitation_decline'), press: () => {
          this.press(IN.decline);
        }
      })
    } else {
      LogicButton({
        screen: this.screen, name: AD.add, label: t('add'), look: Look.ACCENT, press: () => {
          this.press(AD.add);
        }
      })
      LogicButton({
        screen: this.screen, name: AD.refuse, label: t(this.at().asks?.acceptedBy ? 'dont_add' : 'cancel'), press: () => {
          this.press(AD.refuse);
        }
      })
    }
  }

  // The code of the other device, typed or pasted.
  @Builder
  field() {
    TextArea({
      placeholder: t(this.name() === AD.screen ? 'add_code_field' : this.name() === JI.screen ? 'invitation_text' : 'join_code_field'),
      text: this.typed
    })
      .id(`${this.name()}.field`)
      .fontFamily('monospace')
      .maxLines(4)
      .onChange((v: string) => {
        this.typed = v;
      })
    LogicButton({
      screen: this.screen, name: this.code(), look: Look.ACCENT, fits: this.typed.trim().length > 0,
      label: t(this.name() === AD.screen ? 'add' : this.name() === JI.screen ? 'join_notice_go' : 'invitation_join'), press: () => {
        const text = this.typed;
        this.typed = '';
        this.give(text);
      }
    })
    if (this.name() === JI.screen) {
      WideButton({
        label: t('invitation_open_file'), able: can(this.screen, this.code()), tag: 'JI.file', press: () => {
          this.openFile();
        }
      })
    }
  }

  @Builder
  step() {
    if (this.at().step === cbb.api.v1.JoiningScreen.Step.TAKE) {
      if (this.at().camera) {
        CodeScan({
          able: can(this.screen, this.code()), first: true, tag: `${this.name()}.camera`, found: (text: string) => {
            this.give(text);
          }
        })
      }
      Hint({ text: this.takeHint(), middle: true })
      if (this.at().admin) {
        Said({ text: t('code_goes_confirm', this.at().main ?? ''), tag: `${this.name()}.main` })
      }
      this.others()
    } else if (this.at().step === cbb.api.v1.JoiningScreen.Step.SHOW) {
      if (this.name() === IN.screen) {
        this.invitation()
      } else {
        this.ownCode()
      }
    } else if (this.at().step === cbb.api.v1.JoiningScreen.Step.INVITATION) {
      Heading({ text: t('invitation_title') })
      Hint({ text: t('join_only_if'), middle: true })
      Hint({ text: t('device_syncs_through'), middle: true })
      LogicButton({
        screen: this.screen, name: JI.join, label: t('invitation_join'), look: Look.ACCENT, press: () => {
          this.press(JI.join);
        }
      })
      LogicButton({
        screen: this.screen, name: JI.decline, label: t('invitation_decline'), press: () => {
          this.press(JI.decline);
        }
      })
    } else if (this.at().step === cbb.api.v1.JoiningScreen.Step.SEND) {
      Said({ text: t('code_goes_confirm', this.at().main ?? ''), tag: `${this.name()}.main` })
      LogicButton({
        screen: this.screen, name: AD.send, label: t('send_code'), look: Look.ACCENT, press: () => {
          this.press(AD.send);
        }
      })
    } else if (this.at().step === cbb.api.v1.JoiningScreen.Step.ASKS) {
      this.asks()
    } else if (this.at().step === cbb.api.v1.JoiningScreen.Step.FINGERPRINT) {
      Heading({ text: t('key_fingerprint') })
      Compared({ screen: this.name(), fingerprint: this.at().fingerprint ?? '' })
      Hint({ text: t('whoever_invited_you'), middle: true })
    }
  }

  build() {
    Column({ space: 20 }) {
      this.step()
      if (this.unread.length > 0) {
        ErrorText({ text: this.unread })
      } else {
        Problem({ screen: this.name(), text: this.problem })
      }
      if (this.screen.wait) {
        Waiting({ text: this.waiting(), tag: `${this.name()}.wait` })
      }
      if (this.at().strange) {
        // New devices on a network of this device do not find it; the person
        // may trust that network. As a failure, it says so already.
        Column({ space: 8 }) {
          if (this.at().step === cbb.api.v1.JoiningScreen.Step.SHOW) {
            Said({ text: t('computer_network_none') })
          }
          Hint({ text: t('why_new_network_d'), middle: true })
          LogicButton({
            screen: this.screen, name: AD.trust, label: t('trust_network'), press: () => {
              this.press(AD.trust);
            }
          })
        }
        .id('AD.strange')
        .width('100%')
      }
      if (this.again().length > 0) {
        LogicButton({
          screen: this.screen, name: this.again(), label: t(this.name() === IN.screen ? 'new_invitation' : 'try_again'), look: Look.ACCENT,
          press: () => {
            this.press(this.again());
          }
        })
      }
      if (has(this.screen, JN.newDigits)) {
        LogicButton({
          screen: this.screen, name: JN.newDigits, label: t('join_new_digits'), look: Look.ACCENT, press: () => {
            this.press(JN.newDigits);
          }
        })
      }
      // Before a code is sent only a link may bring another.
      if ((this.at().step === cbb.api.v1.JoiningScreen.Step.TAKE || this.at().step === cbb.api.v1.JoiningScreen.Step.SHOW) &&
        has(this.screen, this.code())) {
        this.field()
      }
    }
    .width('100%')
  }
}
