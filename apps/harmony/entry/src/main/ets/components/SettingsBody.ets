// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Settings' rows: the language, the error details, the notifications, the
// advanced settings with the lab and why it does not sync, this phone as the
// hub or at a relay, the root's settings of the group (how long a claim
// waits, which keys an admin may keep, the watch as an admin), leaving the
// group, and what this app and its core are. The page Settings shows them
// all, the advanced ones behind their switch; a big screen's sidebar opens
// one part of them beside it (docs/apps.md, "Big screens"), with no switch
// for the advanced settings: each has its own part.

import { router } from '@kit.ArkUI';
import { i18n } from '@kit.LocalizationKit';
import { versionLine } from '../core/Core';
import { Errors } from '../core/Errors';
import { osVersion } from '../core/Phone';
import { t } from '../core/Text';
import { app } from '../model/AppModel';
import { EVENT_KINDS } from '../model/Events';
import { watch } from '../model/Watch';
import { BusyLine, ErrorText, NORMAL_BUTTON } from './Common';
import { WhySection } from './WhySection';

// The languages of the apps (docs/apps.md, Languages), '' for the phone's.
const LANGUAGES: string[] = ['', 'en', 'zh-Hans', 'es', 'ru', 'ar', 'sw', 'he', 'hi'];
const KEY_LEVELS: string[] = ['proven', 'hardware', 'files'];
// The lifetimes a copy and a secret may have (D-129), in milliseconds,
// inside the core's bounds: 1 min to 1 h, and 5 s to 1 min.
const TTL_CHOICES: number[] = [60000, 300000, 900000, 1800000, 3600000];
const SECRET_TTL_CHOICES: number[] = [5000, 15000, 30000, 60000];

// The choices with the group's own when it is none of them.
function withCurrent(choices: number[], current: number): number[] {
  return choices.indexOf(current) >= 0 ? choices : choices.concat([current]).sort((a: number, b: number) => a - b);
}

function lifetime(ms: number): string {
  const s = Math.round(ms / 1000);
  return s >= 60 && s % 60 === 0 ? t('ttl_minutes', s / 60) : t('ttl_seconds', s);
}


@ComponentV2
export struct SettingsBody {
  @Param part: string = '';
  @Local language: string = '';
  @Local core: string = '';
  @Local notify: boolean[] = [];
  @Local error: string = '';
  // Taps on the version: seven show the switch for the error details, as
  // on the other phones.
  @Local taps: number = 0;

  aboutToAppear(): void {
    try {
      const preferred = i18n.System.getAppPreferredLanguage();
      this.language = LANGUAGES.includes(preferred) ? preferred : '';
    } catch (e) {
      this.language = '';
    }
    this.core = versionLine();
    this.notify = EVENT_KINDS.map((k: string) => app.events.isOn(k));
  }

  languageName(code: string): string {
    if (code.length === 0) {
      return t('settings_language_phone');
    }
    try {
      return i18n.System.getDisplayLanguage(code, code, true);
    } catch (e) {
      return code;
    }
  }

  setLanguage(code: string): void {
    try {
      i18n.System.setAppPreferredLanguage(code.length > 0 ? code : 'default');
      this.language = code;
      Errors.log(`settings: language ${code.length > 0 ? code : 'of the phone'}`);
    } catch (e) {
      this.error = Errors.shown(Errors.unexpected(t('error_language'), e as Object));
    }
  }

  keyboardState(): string {
    if (!app.keyboard.on) {
      return t('lab_off');
    }
    if (app.keyboard.state === 'connected') {
      return t('lab_connected');
    }
    return app.keyboard.state === 'failed' ? t('lab_failed') : t('lab_on');
  }

  confirm(message: string, button: string, yes: () => void): void {
    this.getUIContext().showAlertDialog({
      message: message,
      primaryButton: { value: t('cancel'), action: () => {} },
      secondaryButton: { value: button, fontColor: $r('app.color.error'), action: yes }
    });
  }

  // Leaves; the main device of a group with other devices asks once more,
  // naming them, and removes them all.
  async leave(removingAll: boolean = false): Promise<void> {
    if (await app.leave(removingAll)) {
      router.clear();
      router.replaceUrl({ url: 'pages/Start' });
    } else if (!removingAll && app.leaveRemoves.length > 0) {
      this.confirm(t('leave_remove_all_text', app.leaveRemoves.join(', ')), t('leave_remove_all'), () => {
        this.leave(true);
      });
    }
  }

  @Builder
  section(title: string) {
    Text(title).fontSize(15).fontWeight(FontWeight.Medium).fontColor($r('app.color.accent')).margin({ top: 8 })
  }

  @Builder
  switchRow(label: string, note: string, on: boolean, change: (on: boolean) => void) {
    Row() {
      Column({ space: 2 }) {
        Text(label).fontColor($r('app.color.text'))
        if (note.length > 0) {
          Text(note).fontSize(12).fontColor($r('app.color.secondary'))
        }
      }
      .alignItems(HorizontalAlign.Start)
      .layoutWeight(1)
      Toggle({ type: ToggleType.Switch, isOn: on })
        .selectedColor($r('app.color.accent'))
        .onChange(change)
    }
    .width('100%')
  }

  @Builder
  detail(label: string, value: string) {
    Row({ space: 8 }) {
      Text(label).fontSize(13).fontColor($r('app.color.secondary')).width('35%')
      Text(value).fontSize(13).fontColor($r('app.color.text')).layoutWeight(1).copyOption(CopyOptions.LocalDevice)
    }
    .width('100%')
  }

  shows(part: string): boolean {
    return this.part.length === 0 || this.part === part;
  }

  build() {
    Column({ space: 12 }) {
        if (this.shows('general')) {
          Row() {
            Text($r('app.string.settings_language')).fontColor($r('app.color.text')).layoutWeight(1)
            Select(LANGUAGES.map((c: string) => {
              const option: SelectOption = { value: this.languageName(c) };
              return option;
            }))
              .selected(Math.max(LANGUAGES.indexOf(this.language), 0))
              .value(this.languageName(this.language))
              .onSelect((index: number) => {
                this.setLanguage(LANGUAGES[index]);
              })
          }
          .width('100%')
        }

        if (this.shows('notifications')) {
          this.section(t('settings_notifications'))
          ForEach(EVENT_KINDS, (kind: string, i: number) => {
            this.switchRow(t(`notify_kind_${kind}`), '', this.notify[i] === true, (on: boolean) => {
              app.events.setOn(kind, on);
              const next = this.notify.slice();
              next[i] = on;
              this.notify = next;
            })
          }, (kind: string) => kind)
        }

        if (this.part.length === 0) {
          this.switchRow(t('advanced_settings'), '', app.advanced, (on: boolean) => {
            app.setAdvanced(on);
          })
        }
        if (app.membership !== undefined && (this.part === 'why' || (this.part.length === 0 && app.advanced))) {
          WhySection({ why: app.member.why, details: app.errorDetails })
        }
        // The lab: what works but is no promise of 1.0 (docs/apps.md, "The lab").
        if (this.part === 'lab' || (this.part.length === 0 && app.advanced)) {
          this.section(t('lab'))
          Row() {
            Text($r('app.string.keyboard_switch')).fontColor($r('app.color.text')).layoutWeight(1)
            Text(this.keyboardState()).fontColor($r('app.color.secondary'))
          }
          .width('100%')
          .onClick(() => {
            router.pushUrl({ url: 'pages/Keyboard' });
          })
        }

        if (app.membership !== undefined && this.shows('group')) {
          this.section(t('settings_group'))
          if (this.part.length === 0 && app.member.running) {
            Row() {
              Text($r('app.string.relay_title')).fontColor($r('app.color.text')).layoutWeight(1)
              Text(app.member.relayAt)
                .fontSize(13).fontColor($r('app.color.secondary'))
            }
            .width('100%')
            .onClick(() => {
              router.pushUrl({ url: 'pages/Relay' });
            })
          }
          if (app.isRoot() && app.member.running) {
            Row() {
              Column({ space: 2 }) {
                Text($r('app.string.settings_key_level')).fontColor($r('app.color.text'))
                if (app.belowLevel.length > 0) {
                  Text($r('app.string.settings_key_level_below')).fontSize(12).fontColor($r('app.color.error'))
                }
              }
              .alignItems(HorizontalAlign.Start)
              .layoutWeight(1)
              Select([
                { value: t('settings_level_proven') } as SelectOption, { value: t('settings_level_hardware') } as SelectOption,
                { value: t('settings_level_files') } as SelectOption
              ])
                .selected(Math.max(KEY_LEVELS.indexOf(app.member.keyLevel), 0))
                .value([t('settings_level_proven'), t('settings_level_hardware'),
                  t('settings_level_files')][Math.max(KEY_LEVELS.indexOf(app.member.keyLevel), 0)])
                .onSelect((index: number) => {
                  if (KEY_LEVELS[index] !== app.member.keyLevel) {
                    app.setGroupKeyLevel(KEY_LEVELS[index]);
                  }
                })
            }
            .width('100%')
          }
          if (app.isAdmin() && app.member.running) {
            Row() {
              Text($r('app.string.settings_ttl_copies')).fontColor($r('app.color.text')).layoutWeight(1)
              Select(withCurrent(TTL_CHOICES, app.member.ttlMs).map((ms: number) => ({ value: lifetime(ms) } as SelectOption)))
                .selected(withCurrent(TTL_CHOICES, app.member.ttlMs).indexOf(app.member.ttlMs))
                .value(lifetime(app.member.ttlMs))
                .onSelect((index: number) => {
                  const ms = withCurrent(TTL_CHOICES, app.member.ttlMs)[index];
                  if (ms !== app.member.ttlMs) {
                    app.setGroupTtl(ms, undefined);
                  }
                })
            }
            .width('100%')
            Row() {
              Text($r('app.string.settings_ttl_secrets')).fontColor($r('app.color.text')).layoutWeight(1)
              Select(withCurrent(SECRET_TTL_CHOICES, app.member.secretTtlMs).map((ms: number) => ({ value: lifetime(ms) } as SelectOption)))
                .selected(withCurrent(SECRET_TTL_CHOICES, app.member.secretTtlMs).indexOf(app.member.secretTtlMs))
                .value(lifetime(app.member.secretTtlMs))
                .onSelect((index: number) => {
                  const ms = withCurrent(SECRET_TTL_CHOICES, app.member.secretTtlMs)[index];
                  if (ms !== app.member.secretTtlMs) {
                    app.setGroupTtl(undefined, ms);
                  }
                })
            }
            .width('100%')
          }
          if (app.isRoot() && app.member.running) {
            if (this.part.length === 0) {
              Row() {
                Text($r('app.string.recovery_title')).fontColor($r('app.color.text')).layoutWeight(1)
                Text(t('recovery_made')).fontColor($r('app.color.secondary'))
              }
              .width('100%')
              .onClick(() => {
                router.pushUrl({ url: 'pages/Recovery' });
              })
            }
            // The watch as an admin (model/Watch.ets): shown while a watch
            // with CBB is connected, or once it is an admin.
            if (watch.linked || watch.admin) {
              Column({ space: 6 }) {
                Text($r('app.string.watch_admin_title')).fontColor($r('app.color.text'))
                // The HarmonyOS watch signs nothing yet, which the Apple Watch app does (D-140).
                Text($r('app.string.watch_later'))
                  .fontSize(12).fontColor($r('app.color.secondary'))
              }
              .alignItems(HorizontalAlign.Start)
              .width('100%')
            }
          }
          Button($r('app.string.settings_leave'), { type: ButtonType.Capsule, buttonStyle: ButtonStyleMode.NORMAL }).attributeModifier(NORMAL_BUTTON)
            .width('100%')
            .fontColor($r('app.color.error'))
            .enabled(!app.busy)
            .onClick(() => {
              this.confirm(app.isRoot() ? t('settings_leave_root_confirm') : t('settings_leave_confirm'), t('settings_leave'), () => {
                this.leave();
              });
            })
        }

        if (this.shows('about')) {
          this.section(t('settings_about'))
          Row({ space: 8 }) {
            Text(t('settings_version')).fontSize(13).fontColor($r('app.color.secondary')).width('35%')
            Text(AppStorage.get<string>('version') ?? '').fontSize(13).fontColor($r('app.color.text')).layoutWeight(1)
          }
          .width('100%')
          .onClick(() => {
            this.taps++;
          })
          // Seven taps on the version show the error details switch, as the
          // build number shows the developer options; it stays while on.
          if (this.taps >= 7 || app.errorDetails) {
            this.switchRow(t('settings_error_details'), t('settings_error_details_note'), app.errorDetails, (on: boolean) => {
              app.setErrorDetails(on);
            })
          }
          this.detail(t('settings_core'), this.core)
          this.detail(t('settings_system'), osVersion())
          this.detail(t('settings_key'), t('settings_key_tee'))
          if (app.membership !== undefined) {
            this.detail(t('settings_group_tag'), app.membership.groupTag())
            this.detail(t('settings_device'), app.membership.member.device)
          }
        }
        BusyLine({ busy: app.busy })
        ErrorText({ text: app.error })
        ErrorText({ text: this.error })
    }
    .alignItems(HorizontalAlign.Start)
    .width('100%')
  }
}
