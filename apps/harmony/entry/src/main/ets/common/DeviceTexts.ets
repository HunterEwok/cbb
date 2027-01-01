// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The words of the screens about a device (docs/scenario.md, DC and PS).

import { cbb } from '../api/cbb';
import { DC } from '../core/Screens';
import { t } from '../core/Text';
import { refusedWords } from '../core/Words';

// The title of a quick action: the presets in words, another by its name.
export function actionTitle(id: string): string {
  switch (id) {
    case 'lock':
      return t('action_lock');
    case 'sleep':
      return t('action_sleep');
    case 'reboot':
      return t('action_reboot');
    case 'shutdown':
      return t('action_shutdown');
    case 'cancel-shutdown':
      return t('action_cancel');
    case 'restart':
      return t('action_restart');
    case 'keyboard-layout':
      return t('action_keyboard_layout');
    default:
      return id;
  }
}

// The name of the device that the screen is about; '' for a screen about none.
export function about(screen: cbb.api.v1.IScreen | undefined): string {
  const d = screen?.device?.device;
  if (d) {
    return (d.displayName ?? '').length > 0 ? d.displayName ?? '' : d.name ?? '';
  }
  return screen?.paste?.device?.name ?? '';
}

// Why the last step on the device did not work, where it has words of its
// own; '' else.
export function deviceWords(screen: cbb.api.v1.IScreen): string {
  const code = screen.problem?.code ?? '';
  if (screen.name === DC.screen && code === 'api/args') {
    return t('rename_invalid');
  }
  if (!code.startsWith('command/')) {
    return '';
  }
  return refusedWords(screen.device?.stays ? 'stays' : code.substring('command/'.length), about(screen));
}
