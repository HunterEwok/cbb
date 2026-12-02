// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Keeping the app's window out of screenshots, screen recordings and the
// recent apps' preview while a page shows what lets a device join (the
// window's code and digits, an invitation's QR code) or the group's
// recovery key. A failure goes to the log with its details.

import { common } from '@kit.AbilityKit';
import { window } from '@kit.ArkUI';
import { Errors } from '../core/Errors';

export async function keepPrivate(context: common.Context, on: boolean): Promise<void> {
  try {
    const w = await window.getLastWindow(context);
    await w.setWindowPrivacyMode(on);
  } catch (e) {
    Errors.log(`private window ${on}: ${Errors.unexpected('', e as Object).details}`);
  }
}
