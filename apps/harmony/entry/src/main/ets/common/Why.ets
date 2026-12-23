// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// "Why it does not sync" (docs/apps.md): the core decides the reasons, the
// app only says each code in its words, as the other phones do.

import { t } from '../core/Text';
import { Why } from '../model/Member';

// The codes with a title and an action of their own.
const TITLED: string[] = ['not_in_group', 'removed', 'frozen', 'stopped',
  'secrets_stopped', 'sync_off', 'only_device', 'away_off', 'new_network', 'clock_off', 'no_proof', 'not_met', 'no_hub', 'hub_not_met', 'tunnel_blocked', 'hub_unreachable',
  'host_silent', 'broken', 'key_lost', 'alone', 'relay_down', 'hub_waiting', 'muted', 'forwarder_down', 'entries_stale', 'newer', 'unreached',
  'devices_offline', 'devices_sync_off', 'devices_muted', 'update',
  'admins_conflict', 'admits_conflict', 'root_two_histories', 'recovery_fork', 'change_arriving', 'checkpoint_stuck', 'owner_disagrees', 'no_secrets_here', 'nothing_here', 'copy_waits'];
const NO_ACTION: string[] = ['secrets_stopped', 'devices_offline', 'devices_sync_off', 'devices_muted', 'update', 'copy_waits'];

// What is wrong.
export function whyTitle(r: Why): string {
  if (!TITLED.includes(r.code)) {
    return r.code;
  }
  const until = r.until_ms ?? 0;
  const date = until > 0 ? new Date(until).toLocaleString() : '';
  const names = (r.devices ?? []).join(', ');
  switch (r.code) {
    case 'tunnel_blocked':
    case 'hub_unreachable':
    case 'host_silent':
      return t(`why_${r.code}_t`, r.device ?? '');
    case 'sync_off':
    case 'muted':
      return until > 0 ? t(`why_${r.code}_until_t`, date) : t(`why_${r.code}_t`);
    case 'unreached':
    case 'devices_offline':
    case 'devices_sync_off':
    case 'devices_muted':
    case 'admits_conflict':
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
  return t(`why_${r.code}_d`);
}

// The code and the core's detail, for the error details.
export function whyDetail(r: Why): string {
  return [r.code, r.detail ?? ''].filter((s: string) => s.length > 0).join(': ');
}
