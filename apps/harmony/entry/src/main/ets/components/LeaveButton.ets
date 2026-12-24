// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Leaving the group (docs/scenario.md, LV): the button and its question, in
// Settings and on Home. The main device of a group with other devices closes
// the group instead: the question names them. Once the group is closed, the
// question says what leaving means for those that were off. A main device
// whose key for closing is gone is asked whether to leave the group to the
// others. What goes wrong shows on the page, and the button may be pressed
// again.

import { router } from '@kit.ArkUI';
import { t } from '../core/Text';
import { app } from '../model/AppModel';
import { Leaving, Notice } from '../model/Member';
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
        await this.leave(closes ? Leaving.CLOSE : Leaving.LEAVE, names);
      } }
    });
  }

  // The recovery key comes first, unless the group says that nobody kept one.
  askWithoutClosing(names: string[]): void {
    const unsaved = app.member.notices.some((n: Notice) => n.kind === 'recovery_not_saved');
    this.getUIContext().showAlertDialog({
      title: t('leave_behind_title'),
      message: [t('leave_behind_key'), unsaved ? '' : t('leave_behind_recovery'), t('leave_behind_text', names.join(', '))]
        .filter((s: string) => s.length > 0).join('\n\n'),
      primaryButton: { value: t('cancel'), action: () => {} },
      secondaryButton: { value: t('leave_behind'), fontColor: $r('app.color.error'), action: async () => {
        await this.leave(Leaving.WITHOUT_CLOSING, names);
      } }
    });
  }

  question(): string {
    if (app.member.groupClosed()) {
      return t('leave_closed_text');
    }
    return t(app.isRoot() ? 'settings_leave_root_confirm' : 'settings_leave_confirm');
  }

  // If the engine names devices the list did not show, it asks about them; if
  // the key that closes the group is gone, about leaving it to names.
  async leave(how: Leaving, names: string[]): Promise<void> {
    if (await app.leave(how)) {
      router.clear();
      router.replaceUrl({ url: 'pages/Start' });
    } else if (app.keysGone) {
      this.askWithoutClosing(names);
    } else if (app.closesFor.length > 0) {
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
