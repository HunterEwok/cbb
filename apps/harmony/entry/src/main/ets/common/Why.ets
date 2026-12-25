// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// "Why it does not sync" (docs/apps.md): the core decides the reasons, the
// app only says each code in its words, as the other phones do.

import { t } from '../core/Text';
import { Why } from '../model/Member';

// The codes with a title and an action of their own.
const TITLED: string[] = ['not_in_group', 'removed', 'group_closed', 'key_copied', 'behind', 'nothing_here', 'sync_off', 'away_off', 'new_network',
  'clock_off', 'no_proof', 'not_met', 'no_hub', 'host_silent', 'broken', 'key_lost', 'damaged', 'disk_full', 'alone', 'muted', 'group_older', 'newer',
  'devices_offline', 'devices_sync_off', 'devices_muted', 'update'];
const NO_ACTION: string[] = ['devices_offline', 'devices_sync_off', 'devices_muted', 'update'];

// What is wrong.
export function whyTitle(r: Why): string {
  if (!TITLED.includes(r.code)) {
    return r.code;
  }
  const until = r.until_ms ?? 0;
  const date = until > 0 ? new Date(until).toLocaleString() : '';
  const names = (r.devices ?? []).join(', ');
  switch (r.code) {
    case 'host_silent':
      return r.device ? t(`why_${r.code}_t`, r.device) : t('why_host_silent_unknown_t');
    case 'sync_off':
    case 'muted':
      return until > 0 ? t(`why_${r.code}_until_t`, date) : t(`why_${r.code}_t`);
    case 'devices_offline':
    case 'devices_sync_off':
    case 'devices_muted':
      return t(`why_${r.code}_t`, names);
    case 'no_proof':
    case 'not_met':
    case 'update':
      return t(`why_${r.code}_t`, r.value ?? '');
    default:
      return t(`why_${r.code}_t`);
  }
}

// What to do, '' when there is nothing to do.
export function whyAction(r: Why): string {
  if (!TITLED.includes(r.code) || NO_ACTION.includes(r.code)) {
    return '';
  }
  switch (r.code) {
    case 'removed':
      return t('why_not_in_group_d');
    case 'damaged':
      return t('why_key_lost_d');
    default:
      return t(`why_${r.code}_d`);
  }
}

// The code and the core's detail, for the error details.
export function whyDetail(r: Why): string {
  return [r.code, r.detail ?? ''].filter((s: string) => s.length > 0).join(': ');
}
