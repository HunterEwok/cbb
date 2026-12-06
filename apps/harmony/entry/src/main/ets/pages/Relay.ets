// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The group's blind relay, as the iPhone's and Android's (docs/apps.md,
// "Away from home"): where the devices meet when the group has no hub, a
// computer, a router or a board; the root sets it once the user read what
// a relay learns, and the others see where it stands.

import { router } from '@kit.ArkUI';
import { t } from '../core/Text';
import { app } from '../model/AppModel';
import { BusyLine, EMPHASIZED_BUTTON, ErrorText, PageTitle } from '../components/Common';

// A server's key: the pin of its public key, 44 characters of base64.
const KEY_LENGTH: number = 44;

@Entry
@ComponentV2
struct Relay {
  @Local relay: string = '';
  @Local relayKey: string = '';
  @Local busy: boolean = false;
  @Local error: string = '';
  // Off, the project's relay or the user's own, as picked here; '' until a
  // pick, the group's own choice shown.
  @Local choice: string = '';

  aboutToAppear(): void {
    // The relay is the group's, as the member meets it.
    this.relay = app.member.relayProject ? '' : app.member.relayAt;
    this.relayKey = '';
    app.show('');
  }

  // An address with its port and a key, or both empty.
  pair(address: string, key: string): boolean {
    const a = address.trim();
    const k = key.trim();
    if (a.length === 0 && k.length === 0) {
      return true;
    }
    return a.includes(':') && k.length === KEY_LENGTH;
  }

  relayLine(): string {
    if (app.member.relayAt.length === 0) {
      return t('relay_off');
    }
    if (!app.member.running || app.member.paused) {
      return t('relay_paused');
    }
    if (!app.member.relayConnected) {
      return t('relay_connecting');
    }
    return app.member.relayOnline === 0 ? t('relay_alone') : t('relay_with', app.member.relayOnline);
  }

  meet(): void {
    if (!this.pair(this.relay, this.relayKey)) {
      this.error = t('relay_bad');
      return;
    }
    this.error = '';
    if (this.relay.trim().length === 0) {
      this.leave();
      return;
    }
    this.getUIContext().showAlertDialog({
      title: t('relay_ask_title'),
      message: t('relay_ask_body'),
      primaryButton: { value: t('cancel'), action: () => {} },
      secondaryButton: { value: t('relay_meet'), action: async () => {
        this.busy = true;
        await app.setRelay(this.relay.trim(), this.relayKey.trim());
        this.busy = false;
      } }
    });
  }

  // The group's choice now: off, the project's or its own.
  current(): string {
    if (app.member.relayAt.length === 0) {
      return 'off';
    }
    return app.member.relayProject ? 'project' : 'own';
  }

  shown(): string {
    return this.choice.length > 0 ? this.choice : this.current();
  }

  pick(choice: string): void {
    this.choice = choice;
    this.error = '';
    if (choice === this.current()) {
      return;
    }
    if (choice === 'off') {
      this.leave();
    } else if (choice === 'project') {
      this.getUIContext().showAlertDialog({
        title: t('relay_ask_title'),
        message: t('relay_ask_body'),
        primaryButton: { value: t('cancel'), action: () => {
          this.choice = '';
        } },
        secondaryButton: { value: t('relay_meet'), action: async () => {
          this.busy = true;
          await app.setRelay('default', 'default');
          this.busy = false;
          this.choice = '';
        } }
      });
    }
  }

  @Builder
  choiceRow(label: string, value: string) {
    Row({ space: 8 }) {
      Radio({ value: value, group: 'relay' }).checked(this.shown() === value)
        .enabled(!this.busy && !app.busy)
        .onChange((on: boolean) => {
          if (on) {
            this.pick(value);
          }
        })
      Text(label).fontColor($r('app.color.text'))
    }
  }

  async leave(): Promise<void> {
    this.busy = true;
    if (await app.setRelay('', '')) {
      this.relay = '';
      this.relayKey = '';
    }
    this.busy = false;
  }

  @Builder
  section(title: string) {
    Text(title).fontSize(15).fontWeight(FontWeight.Medium).fontColor($r('app.color.accent')).margin({ top: 8 })
  }

  @Builder
  note(text: string) {
    Text(text).fontSize(12).fontColor($r('app.color.secondary'))
  }

  build() {
    Scroll() {
      Column({ space: 12 }) {
        PageTitle({ title: $r('app.string.relay_title'), back: () => {
          router.back();
        } })

        // The root's key renews the group's server credentials when the app
        // opens; until it does, the relay and the hubs' forwarders take nobody.
        if (app.member.periodOverdue) {
          ErrorText({ text: t('period_overdue') })
        }
        // The relay is the group's, which only the root sets.
        if (!app.isRoot()) {
          this.note(t('relay_by_root'))
          Text(this.relayLine()).fontSize(13).fontColor($r('app.color.secondary'))
          ErrorText({ text: app.member.relayError })
        } else {
          this.note(t('relay_body'))
          // Off, the project's (cbb.tools, filled in) or the user's own, as
          // the iPhone and the Mac offer it.
          this.choiceRow(t('server_off'), 'off')
          this.choiceRow(t('server_project'), 'project')
          this.choiceRow(t('server_own'), 'own')
          if (this.shown() === 'project') {
            Text('cbb.tools').fontFamily('monospace').fontColor($r('app.color.secondary'))
          }
          if (this.shown() === 'own') {
            TextInput({ placeholder: $r('app.string.relay_address'), text: this.relay })
              .onChange((v: string) => {
                this.relay = v;
              })
            TextInput({ placeholder: $r('app.string.relay_key'), text: this.relayKey })
              .maxLength(KEY_LENGTH)
              .onChange((v: string) => {
                this.relayKey = v;
              })
            Button($r('app.string.relay_meet'), { type: ButtonType.Capsule, buttonStyle: ButtonStyleMode.EMPHASIZED }).attributeModifier(EMPHASIZED_BUTTON)
              .width('100%')
              .enabled(!this.busy && !app.busy && app.member.running && this.relay.trim().length > 0 &&
                this.relayKey.trim().length > 0)
              .onClick(() => {
                this.meet();
              })
          }
          Text(this.relayLine()).fontSize(13).fontColor($r('app.color.secondary'))
          ErrorText({ text: app.member.relayError })
        }

        BusyLine({ busy: this.busy || app.busy })
        ErrorText({ text: app.error })
        ErrorText({ text: this.error })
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
