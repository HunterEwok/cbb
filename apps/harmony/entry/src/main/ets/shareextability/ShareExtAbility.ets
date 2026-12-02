// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// CBB in the system's Share menu (docs/apps.md, "HarmonyOS"), as the
// iPhone's share extension: a sheet inside the share panel that keeps the
// text, the link, or the images and files for the app, which sends them the
// next time it runs (model/ShareQueue.ets), and closes itself. A text waits
// for the user's choice: Send, or Send as a secret.

import { ShareExtensionAbility, UIExtensionContentSession, Want } from '@kit.AbilityKit';
import { preferences } from '@kit.ArkData';
import { Errors } from '../core/Errors';
import { setPrompt } from '../core/Keys';
import { setResources, t } from '../core/Text';
import { Shared, sharedOf } from '../common/Share';
import { queueShared } from '../model/ShareQueue';
import { sheet } from '../model/Sheet';

// How long the sheet shows that it kept them before it closes.
const SENT_MS: number = 1200;

export default class ShareExtAbility extends ShareExtensionAbility {
  onSessionCreate(want: Want, session: UIExtensionContentSession): void {
    const prefs = preferences.getPreferencesSync(this.context, { name: 'settings' });
    Errors.init(prefs);
    setResources(this.context.resourceManager);
    setPrompt(t('auth_title'));
    sheet.phase = 'sending';
    sheet.message = '';
    sheet.close = () => {
      session.terminateSelf().catch((e: Error) => Errors.log(`share: closing: ${e.message}`));
    };
    session.loadContent('pages/ShareSheet');
    this.send(want);
  }

  private async send(want: Want): Promise<void> {
    try {
      const shared = await sharedOf(want, this.context.cacheDir);
      if (shared === undefined) {
        sheet.phase = 'failed';
        sheet.message = t('error_share_nothing');
        return;
      }
      Errors.log(`share: ${shared.text.length > 0 ? 'a text' : ''} ${shared.files.length} files, from the Share menu`);
      if (shared.files.length === 0 && shared.text.trim().length > 0) {
        sheet.choose = (secret: boolean) => {
          shared.secret = secret;
          this.keep(shared);
        };
        sheet.phase = 'choosing';
        sheet.message = t('share_secret_note');
        return;
      }
      this.keep(shared);
    } catch (e) {
      sheet.phase = 'failed';
      sheet.message = Errors.shown(Errors.unexpected(t('share_failed'), e as Object));
    }
  }

  // Keeps what was shared for the app and says so.
  private keep(shared: Shared): void {
    sheet.phase = 'sending';
    try {
      const failure = queueShared(this.context.filesDir, shared);
      if (failure !== undefined) {
        sheet.phase = 'failed';
        sheet.message = Errors.shown(failure);
        return;
      }
      sheet.phase = 'sent';
      sheet.message = t('share_queued');
      setTimeout(() => sheet.close(), SENT_MS);
    } catch (e) {
      sheet.phase = 'failed';
      sheet.message = Errors.shown(Errors.unexpected(t('share_failed'), e as Object));
    }
  }
}
