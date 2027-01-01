// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// How long a mute lasts, or sync stays off on this device: the times Slack
// offers to pause its notifications, and until turned back on.

import { t } from '../core/Text';

const MINUTE_MS: number = 60000;
const HOUR_MS: number = 3600000;

export class MuteTime {
  readonly title: string;
  // Milliseconds from now, 0 for until turned back on.
  readonly ms: number;

  constructor(title: string, ms: number) {
    this.title = title;
    this.ms = ms;
  }
}

// Until tomorrow lasts to 8 in the morning.
function untilTomorrow(now: number): number {
  const next = new Date(now);
  next.setDate(next.getDate() + 1);
  next.setHours(8, 0, 0, 0);
  return Math.max(MINUTE_MS, next.getTime() - now);
}

export function muteTimes(now: number = Date.now()): MuteTime[] {
  return [
    new MuteTime(t('device_mute_hour'), HOUR_MS),
    new MuteTime(t('device_mute_8'), 8 * HOUR_MS),
    new MuteTime(t('until_tomorrow'), untilTomorrow(now)),
    new MuteTime(t('until_i_turn'), 0)
  ];
}

// Until when a mute or a pause lasts, in a few words: the time today, the day
// and the time later; '' for until turned back on.
export function untilText(ms: number, now: number = Date.now()): string {
  if (ms === 0) {
    return '';
  }
  const at = new Date(ms);
  if (at.toDateString() === new Date(now).toDateString()) {
    return at.toLocaleTimeString(undefined, { hour: 'numeric', minute: '2-digit' });
  }
  return at.toLocaleString(undefined, { weekday: 'short', hour: 'numeric', minute: '2-digit' });
}
