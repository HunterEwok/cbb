// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Leaving the group (docs/scenario.md, LV): the button and its question, in
// Settings and on Home. The main device of a group with other devices closes
// the group instead: the question names them. Once the group is closed, the
// question says what leaving means for those that were off. What goes wrong
// shows on the page, and the button may be pressed again.

import { router } from '@kit.ArkUI';
import { t } from '../core/Text';
import { app } from '../model/AppModel';
import { NORMAL_BUTTON } from './Common';

@ComponentV2
export struct LeaveButton {
  // What the person's yes does before.
  @Event before: () => Promise<void> = async () => {};

  // Asks, with the devices named for which the group ends.
  ask(names: string[]): void {
    const closes = names.length > 0;
    this.getUIContext().showAlertDialog({
      message: closes ? t('close_group_text', names.join(', ')) : this.question(),
      primaryButton: { value: t('cancel'), action: () => {} },
      secondaryButton: { value: t(closes ? 'close_group' : 'settings_leave'), fontColor: $r('app.color.error'), action: async () => {
        await this.before();
        await this.leave(closes);
      } }
    });
  }

  question(): string {
    if (app.member.groupClosed()) {
      return t('leave_closed_text');
    }
    return t(app.isRoot() ? 'settings_leave_root_confirm' : 'settings_leave_confirm');
  }

  // If the engine names devices the list did not show, it asks about them.
  async leave(closing: boolean): Promise<void> {
    if (await app.leave(closing)) {
      router.clear();
      router.replaceUrl({ url: 'pages/Start' });
    } else if (!closing && app.closesFor.length > 0) {
      this.ask(app.closesFor);
    }
  }

  build() {
    Button(app.closeNames().length > 0 ? $r('app.string.close_group') : $r('app.string.settings_leave'),
      { type: ButtonType.Capsule, buttonStyle: ButtonStyleMode.NORMAL }).attributeModifier(NORMAL_BUTTON)
      .width('100%')
      .fontColor($r('app.color.error'))
      .enabled(!app.busy)
      .onClick(() => {
        this.ask(app.closeNames());
      })
  }
}
