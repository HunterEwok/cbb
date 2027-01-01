// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Settings (docs/apps.md, Settings): the language and the notifications first,
// then the group's server, the switch for the advanced ones, leaving the group
// and about. The page shows them all, the advanced ones behind their switch; a
// big screen's sidebar opens one part of them beside it (docs/apps.md, "Big
// screens"), with no switch: each has its own part.

import { common } from '@kit.AbilityKit';
import { i18n } from '@kit.LocalizationKit';
import { cbb } from '../api/cbb';
import { openSite, sitePage, SOURCE } from '../common/Site';
import { Errors } from '../core/Errors';
import { WH } from '../core/Screens';
import { t } from '../core/Text';
import { app } from '../model/AppModel';
import { EVENT_KINDS } from '../model/Events';
import { ServerOpens } from '../model/Flows';
import { Places, places } from '../model/Places';
import { NoteLine } from './Common';
import { GroupSettings, LeaveSection, LinkRow, MoveSection, ServerRow } from './GroupSettings';
import { SwitchRow } from './PasteForm';
import { Card, Hint } from './ScreenParts';
import { WhyForm } from './WhyForm';

// The languages of the apps (docs/apps.md, Languages), '' for the phone's.
const LANGUAGES: string[] = ['', 'en', 'zh-Hans', 'es', 'ru', 'ar', 'sw', 'he', 'hi'];
// So many taps on the version show the switch for the error details, as the
// build number shows the developer options.
const TAPS: number = 7;

function languageName(code: string): string {
  return code.length === 0 ? t('settings_language_phone') : i18n.System.getDisplayLanguage(code, code, true);
}

export function languageMenu(): MenuElement[] {
  return LANGUAGES.map((code: string) => {
    const item: MenuElement = {
      value: languageName(code), action: () => {
        try {
          i18n.System.setAppPreferredLanguage(code.length > 0 ? code : 'default');
          Errors.log(`settings: language ${code.length > 0 ? code : 'of the phone'}`);
        } catch (e) {
          app.fail(Errors.unexpected(t('error_language'), e as Object));
        }
      }
    };
    return item;
  });
}

// Why it does not sync (WH), with what to do. over: everything syncs again,
// and the person pressed a button for it.
@ComponentV2
export struct WhySection {
  @Event over: () => void = () => {};
  @Local ended: boolean = false;
  private readonly view: Object = new Object();

  aboutToAppear(): void {
    app.screens.came({ screen: WH.screen }, this.view);
  }

  aboutToDisappear(): void {
    app.screens.went(WH.screen, this.view);
  }

  screen(): cbb.api.v1.IScreen | undefined {
    return app.screens.get(WH.screen);
  }

  go(name: string): void {
    switch (name) {
      case WH.server:
        app.flows.server = new ServerOpens();
        break;
      case WH.restore:
        app.flows.openMove();
        break;
      default:
        app.flows.askToLeave();
    }
  }

  async pressed(name: string, given?: cbb.api.v1.IScreenPress): Promise<void> {
    await app.screens.press(name, WH.screen, given);
    if (this.screen()?.why?.over === true) {
      this.over();
    }
  }

  build() {
    // AppGallery updates the app.
    WhyForm({
      screen: this.screen(), problem: app.problem(this.screen()), details: app.errorDetails, updates: false,
      go: (name: string) => {
        this.go(name);
      },
      press: (name: string, given?: cbb.api.v1.IScreenPress) => {
        this.pressed(name, given);
      }
    })
  }
}

@ComponentV2
export struct SettingsBody {
  @Param part: string = '';
  @Local language: string = '';
  @Local notify: boolean[] = [];
  @Local taps: number = 0;

  aboutToAppear(): void {
    const preferred = i18n.System.getAppPreferredLanguage();
    this.language = LANGUAGES.includes(preferred) ? preferred : '';
    this.notify = EVENT_KINDS.map((k: string) => app.events.isOn(k));
  }

  shows(part: string): boolean {
    return this.part.length === 0 || this.part === part;
  }

  // An advanced part: on the page while the switch is on, or beside the
  // sidebar.
  more(part: string): boolean {
    return this.part.length === 0 ? app.flows.home && app.advanced : this.part === part;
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

  async visit(url: string): Promise<void> {
    const why = await openSite(this.getUIContext().getHostContext() as common.UIAbilityContext, url);
    if (why !== undefined) {
      app.fail(why);
    }
  }

  @Builder
  heading(title: string) {
    Text(title).fontSize(17).fontWeight(FontWeight.Medium).fontColor($r('app.color.text')).width('100%')
  }

  @Builder
  general() {
    Card({ title: t('appearance') }) {
      Row() {
        Text(t('settings_language')).fontSize(16).fontColor($r('app.color.text')).layoutWeight(1)
        Text(`文A ${languageName(this.language)}`)
          .id('language')
          .fontSize(16)
          .fontColor($r('app.color.accent'))
          .padding({ top: 12, bottom: 12 })
          .accessibilityRole(AccessibilityRoleType.BUTTON)
          .bindMenu(languageMenu())
      }
      .width('100%')
    }
  }

  @Builder
  notifications() {
    Card({ title: t('settings_notifications') }) {
      ForEach(EVENT_KINDS, (kind: string, i: number) => {
        SwitchRow({
          title: t(`notify_kind_${kind}`), on: this.notify[i] === true, tag: `notify.${kind}`, change: (on: boolean) => {
            app.events.setOn(kind, on);
            const next = this.notify.slice();
            next[i] = on;
            this.notify = next;
          }
        })
      }, (kind: string) => kind)
      SwitchRow({
        title: t('push_switch'), on: app.push.on, able: !app.push.busy, tag: 'push', change: (on: boolean) => {
          app.push.set(on, this.getUIContext().getHostContext() as common.UIAbilityContext);
        }
      })
      Hint({ text: t('push_note') })
      if (app.push.problem.length > 0) {
        NoteLine({ text: app.push.problem, failed: true })
      }
    }
  }

  // What the last change made here said, a refusal above all.
  @Builder
  note() {
    Row({ space: 8 }) {
      NoteLine({ text: app.message, failed: app.failed }).layoutWeight(1)
      Text('✕')
        .id('note.close')
        .fontSize(16)
        .fontColor($r('app.color.secondary'))
        .padding(8)
        .accessibilityText(t('close'))
        .accessibilityRole(AccessibilityRoleType.BUTTON)
        .onClick(() => {
          app.say('');
        })
    }
    .alignItems(VerticalAlign.Top)
    .padding(16)
    .borderRadius(14)
    .backgroundColor($r('app.color.surface'))
    .width('100%')
  }

  @Builder
  about() {
    Card({ title: t('settings_about') }) {
      Row() {
        Text(t('settings_version')).fontSize(16).fontColor($r('app.color.text')).layoutWeight(1)
        Text(AppStorage.get<string>('version') ?? '').fontSize(16).fontFamily('monospace').fontColor($r('app.color.secondary'))
      }
      .id('version')
      .constraintSize({ minHeight: 48 })
      .width('100%')
      .onClick(() => {
        this.taps++;
      })
      if (this.taps >= TAPS || app.errorDetails) {
        SwitchRow({
          title: t('settings_error_details'), on: app.errorDetails, tag: 'error-details', change: (on: boolean) => {
            app.setErrorDetails(on);
          }
        })
        Hint({ text: t('settings_error_details_note') })
      }
      // Within the app, as the stores ask.
      this.link(t('privacy_policy'), 'privacy', () => {
        this.visit(sitePage('privacy.html'));
      })
      this.link(t('source'), 'source', () => {
        this.visit(SOURCE);
      })
    }
  }

  @Builder
  link(title: string, tag: string, open: () => void) {
    Text(title)
      .id(tag)
      .fontSize(16)
      .fontColor($r('app.color.accent'))
      .constraintSize({ minHeight: 48 })
      .width('100%')
      .accessibilityRole(AccessibilityRoleType.BUTTON)
      .onClick(open)
  }

  build() {
    Column({ space: 16 }) {
      if (this.shows('general')) {
        this.general()
      }
      if (app.flows.home && this.shows('notifications')) {
        this.notifications()
      }
      if (app.message.length > 0) {
        this.note()
      }
      if (app.flows.home && this.shows('group')) {
        ServerRow()
      }
      if (app.flows.home && this.part.length === 0) {
        Card() {
          SwitchRow({
            title: t('advanced_settings'), on: app.advanced, tag: 'advanced', change: (on: boolean) => {
              app.setAdvanced(on);
            }
          })
        }
      }
      if (this.more('why')) {
        this.heading(t('why_screen'))
        WhySection()
      }
      if (this.more('group')) {
        GroupSettings()
      }
      if (this.more('move') && app.flows.home && !app.isRoot()) {
        MoveSection()
      }
      // What works but is no promise of 1.0 (docs/apps.md, "The lab").
      if (this.more('lab')) {
        this.heading(t('lab'))
        LinkRow({
          title: t('keyboard_switch'), value: this.keyboardState(), tag: 'keyboard', open: () => {
            places.open(Places.KEYBOARD);
          }
        })
      }
      if (app.flows.home && this.shows('group')) {
        LeaveSection()
      }
      if (this.shows('about')) {
        this.about()
      }
    }
    .width('100%')
  }
}
