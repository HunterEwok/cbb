// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// How the phone is woken while the app is closed (docs/bus-exchange.md, "Waking
// a device"): through Huawei's Push Kit, once the person turned it on. The app
// gives Push Kit's token to the engine each time the engine runs a group. A push
// is a notification with one phrase, which the system shows by itself; the app
// takes what waits when the person opens it. While the person does not want it,
// or the system shows no notification of the app, the engine hears that nobody
// may wake this phone.

import { common } from '@kit.AbilityKit';
import { preferences } from '@kit.ArkData';
import { i18n } from '@kit.LocalizationKit';
import { notificationManager } from '@kit.NotificationKit';
import { pushService } from '@kit.PushKit';
import { cbb } from '../api/cbb';
import { siteLanguage } from '../common/Site';
import { Errors, Failure } from '../core/Errors';
import { t } from '../core/Text';

const ON: string = 'push_on';
// The phone left its group and Push Kit still has the token.
const OWED: string = 'push_owed';
// The number of a push's notification, as the service sends it
// (member/src/pushd/pushkit.rs).
export const NOTIFICATION: number = 1000000;

// Gives the engine the token; the failure when it did not take it.
export type Tell = (token: cbb.api.v1.IHostPush) => Promise<Failure | undefined>;

@ObservedV2
export class Push {
  // The devices may wake this phone: the person wants it, and the system shows
  // the app's notifications.
  @Trace on: boolean = false;
  @Trace busy: boolean = false;
  // Why it does not work, under the switch.
  @Trace problem: string = '';

  private prefs: preferences.Preferences | undefined = undefined;
  private tell: Tell | undefined = undefined;
  // The engine runs a group.
  private inGroup: boolean = false;
  // One thing after another: the last one holds.
  private queue: Promise<void> = Promise.resolve();

  init(prefs: preferences.Preferences, tell: Tell): void {
    this.prefs = prefs;
    this.tell = tell;
    if (prefs.getSync(OWED, false) === true) {
      this.next(() => this.drop());
    }
  }

  // The person turned the switch. The system asks them once whether the app may
  // notify, and after a refusal only its settings change that.
  set(on: boolean, context: common.UIAbilityContext): Promise<void> {
    return this.next(async () => {
      this.problem = '';
      if (on && !(await this.allowed())) {
        try {
          await notificationManager.requestEnableNotification(context);
        } catch (e) {
          this.problem = Errors.shown(Errors.unexpected(t('push_refused'), e as Object));
          return;
        }
      }
      this.keep(ON, on);
      await this.say();
    });
  }

  // The engine runs a group: it hears the token, or that there is none.
  opened(): Promise<void> {
    this.inGroup = true;
    return this.next(() => this.say());
  }

  // The app came to the front: what the push is for it takes by itself, and the
  // person may have changed the system's settings meanwhile.
  shown(): Promise<void> {
    return this.next(async () => {
      try {
        await notificationManager.cancel(NOTIFICATION);
      } catch (e) {
        // There is none, as a rule.
      }
      if (this.inGroup && ((this.wanted() && await this.allowed()) !== this.on || this.problem.length > 0)) {
        await this.say();
      }
    });
  }

  // The phone left its group, whose devices could wake it by the token.
  left(): Promise<void> {
    this.inGroup = false;
    return this.next(async () => {
      this.problem = '';
      if (this.on) {
        this.on = false;
        this.keep(OWED, true);
        await this.drop();
      }
    });
  }

  private next(work: () => Promise<void>): Promise<void> {
    this.queue = this.queue.then(async () => {
      this.busy = true;
      try {
        await work();
      } catch (e) {
        this.problem = Errors.shown(Errors.unexpected(t('push_problem'), e as Object));
      } finally {
        this.busy = false;
      }
    });
    return this.queue;
  }

  private wanted(): boolean {
    return this.prefs?.getSync(ON, false) === true;
  }

  // Whether the system shows the app's notifications.
  async allowed(): Promise<boolean> {
    try {
      return await notificationManager.isNotificationEnabled();
    } catch (e) {
      Errors.log(`push: the system does not say whether the app may notify: ${String(e)}`);
      return false;
    }
  }

  // Tells the engine how the phone is woken now.
  private async say(): Promise<void> {
    this.on = this.wanted() && await this.allowed();
    if (!this.inGroup || this.tell === undefined) {
      return;
    }
    this.problem = '';
    const push: cbb.api.v1.IHostPush = {};
    let why: Failure | undefined = undefined;
    if (this.on) {
      try {
        const token = await pushService.getToken();
        push.huawei = { token: token, language: siteLanguage(i18n.System.getAppPreferredLanguage()) };
      } catch (e) {
        why = Errors.unexpected(t('push_problem'), e as Object);
      }
    }
    const refused = await this.tell(push);
    why = why ?? refused;
    if (why !== undefined) {
      this.problem = Errors.shown(new Failure(t('push_problem'), why.details));
    } else {
      Errors.log(`push: ${this.on ? 'the devices can wake this phone' : 'off'}`);
    }
  }

  // Push Kit forgets the token; when it cannot now, the next start tries again.
  private async drop(): Promise<void> {
    try {
      await pushService.deleteToken();
      this.keep(OWED, false);
    } catch (e) {
      Errors.log(`push: the token stays: ${Errors.unexpected('', e as Object).details}`);
    }
  }

  private keep(name: string, on: boolean): void {
    this.prefs?.putSync(name, on);
    this.prefs?.flush();
  }
}
