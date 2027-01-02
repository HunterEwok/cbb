// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The screen WH (docs/scenario.md): why this device does not sync, the reason
// that stops the most first, and the button that helps. The core decides the
// reasons; the app only says each code in its words, with the code itself and
// the engine's words where details are on.

import { cbb } from '../api/cbb';
import { hex } from '../core/Engine';
import { WH } from '../core/Screens';
import { t } from '../core/Text';
import { Card, dayAndTime, EngineAway, Hint, listed, LogicButton, Look, Press, Problem, waits } from './ScreenParts';

// The buttons that open another screen: WH3 SV, WH6 MV, WH12 LV, and WH7
// updates CBB, where the app does that itself.
const LEADS: string[] = [WH.server, WH.restore, WH.update, WH.leave];

function named(d: cbb.api.v1.IDeviceRef | null | undefined): string {
  return (d?.name ?? '').length > 0 ? d?.name ?? '' : hex(d?.id);
}

// What is wrong, in the app's words.
export function whyTitle(r: cbb.api.v1.IWhy): string {
  const names = listed((r.devices ?? []).map((d: cbb.api.v1.IDeviceRef) => named(d)));
  const device = named(r.device);
  const ends = Number(r.untilMs ?? 0);
  const until = ends > 0 ? dayAndTime(ends) : '';
  const value = r.value ?? '';
  switch (r.code) {
    case 'not_in_group':
      return t('why_not_in_group_t');
    case 'removed':
      return t('why_removed_t');
    case 'group_closed':
      return t('why_group_closed_t');
    case 'key_copied':
      return t('why_key_copied_t');
    case 'behind':
      return t('why_behind_t');
    case 'sync_off':
      return until.length === 0 ? t('why_sync_off_t') : t('why_sync_off_until_t', until);
    case 'away_off':
      return t('why_away_off_t');
    case 'new_network':
      return t('why_new_network_t');
    case 'clock_off':
      return t('why_clock_off_t');
    case 'no_proof':
      return t('why_no_proof_t', value);
    case 'not_met':
      return t('why_not_met_t', value);
    case 'host_silent':
      return device.length === 0 ? t('why_host_silent_unknown_t') : t('why_host_silent_t', device);
    case 'broken':
      return t('why_broken_t');
    case 'key_lost':
      return t('why_key_lost_t');
    case 'damaged':
      return t('why_damaged_t');
    case 'disk_full':
      return t('why_disk_full_t');
    case 'alone':
      return t('why_alone_t');
    case 'muted':
      return until.length === 0 ? t('why_muted_t') : t('why_muted_until_t', until);
    case 'group_older':
      return t('why_group_older_t');
    case 'newer':
      return t('why_newer_t');
    case 'devices_offline':
      return t('why_devices_offline_t', names);
    case 'devices_sync_off':
      return t('why_devices_sync_off_t', names);
    case 'devices_muted':
      return t('why_devices_muted_t', names);
    case 'update':
      return t('why_update_t', value);
    case 'nothing_here':
      return t('why_nothing_here_t');
    case 'server':
      // Without an address it is the project's own.
      return value.length === 0 ? t('cbbtools_does_not_answer') : t('groups_server_does', value);
    default:
      return r.code ?? '';
  }
}

const ACTIONS: Map<string, string> = new Map<string, string>([
  ['not_in_group', 'why_not_in_group_d'],
  ['removed', 'why_not_in_group_d'],
  ['group_closed', 'why_group_closed_d'],
  ['key_copied', 'why_behind_d'],
  ['behind', 'why_behind_d'],
  ['sync_off', 'why_sync_off_d'],
  ['away_off', 'turn_internet_switch'],
  ['new_network', 'why_new_network_d'],
  ['clock_off', 'why_clock_off_d'],
  ['no_proof', 'why_no_proof_d'],
  ['not_met', 'why_not_met_d'],
  ['host_silent', 'why_host_silent_d'],
  ['broken', 'why_broken_d'],
  ['damaged', 'why_key_lost_d'],
  ['key_lost', 'why_key_lost_d'],
  ['disk_full', 'why_disk_full_d'],
  ['alone', 'why_alone_d'],
  ['muted', 'why_muted_d'],
  ['group_older', 'why_group_older_d'],
  ['newer', 'why_newer_d'],
  ['nothing_here', 'why_nothing_here_d'],
  ['server', 'local_network_devices']
]);

// What to do, '' when there is nothing to do.
export function whyAction(r: cbb.api.v1.IWhy): string {
  const name = ACTIONS.get(r.code ?? '');
  return name === undefined ? '' : t(name);
}

@ComponentV2
struct Reason {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param @Require row: cbb.api.v1.WhyScreen.IRow = {};
  @Param first: boolean = false;
  @Param details: boolean = false;
  @Param updates: boolean = false;
  @Event go: (button: string) => void = () => {};
  @Event press: Press = () => {};

  why(): cbb.api.v1.IWhy {
    return this.row.why ?? {};
  }

  // The main device brings its group back instead of leaving it.
  action(): string {
    return this.row.button === WH.restore ? t('restore_group_device') : whyAction(this.why());
  }

  label(): string {
    switch (this.row.button) {
      case WH.on:
        return t('away_turn_on');
      case WH.internetOn:
        return t('turn_internet');
      case WH.server:
        return t('kind_server');
      case WH.trust:
        return t('trust_network');
      case WH.restore:
        return t('restore_group_2');
      case WH.update:
        return t('update_cbb');
      default:
        return t('settings_leave');
    }
  }

  build() {
    Column({ space: 8 }) {
      Column({ space: 8 }) {
        Text(whyTitle(this.why()))
          .fontSize(this.first ? 18 : 16)
          .fontWeight(this.first ? FontWeight.Medium : FontWeight.Regular)
          .fontColor(this.why().level === cbb.api.v1.Why.Level.STOP ? $r('app.color.error') : $r('app.color.text'))
          .width('100%')
        if (this.action().length > 0) {
          Hint({ text: this.action() })
        }
        if (this.details) {
          Text([this.why().code ?? '', this.why().detail ?? ''].filter((s: string) => s.length > 0).join(': '))
            .fontFamily('monospace')
            .fontSize(12)
            .fontColor($r('app.color.secondary'))
            .width('100%')
        }
      }
      .id(`why-${this.why().code}`)
      .accessibilityGroup(true)
      .width('100%')
      if ((this.row.button ?? '').length > 0 && (this.updates || this.row.button !== WH.update)) {
        LogicButton({
          screen: this.screen, name: this.row.button ?? '', label: this.label(), look: this.row.button === WH.leave ? Look.DANGER : Look.QUIET,
          press: () => {
            const name = this.row.button ?? '';
            if (LEADS.includes(name)) {
              this.go(name);
            } else {
              this.press(name);
            }
          }
        })
      }
    }
    .width('100%')
  }
}

@ComponentV2
export struct WhyForm {
  // undefined until the screen opens.
  @Param @Require screen: cbb.api.v1.IScreen | undefined = undefined;
  @Param problem: string = '';
  @Param details: boolean = false;
  // Whether the app updates CBB itself.
  @Param updates: boolean = false;
  // Opens the screen that a reason leads to, by its button.
  @Event go: (button: string) => void = () => {};
  @Event press: Press = () => {};

  reasons(): cbb.api.v1.WhyScreen.IRow[] {
    return this.screen?.why?.reasons ?? [];
  }

  @Builder
  reason(row: cbb.api.v1.WhyScreen.IRow, first: boolean) {
    Reason({
      screen: this.screen ?? {}, row: row, first: first, details: this.details, updates: this.updates,
      go: (name: string) => {
        this.go(name);
      },
      press: (name: string) => {
        this.press(name);
      }
    })
  }

  build() {
    Column({ space: 16 }) {
      EngineAway({ screen: this.screen ?? {} })
      if (!this.screen?.why) {
        if (waits(this.screen) !== cbb.api.v1.Screen.Wait.What.ENGINE) {
          LoadingProgress().width(32).height(32).color($r('app.color.accent'))
        }
      } else if (this.reasons().length === 0) {
        Card() {
          Text(`✓ ${t('why_ok')}`).id('WH.ok').fontSize(16).fontWeight(FontWeight.Medium).fontColor($r('app.color.text'))
        }
      } else {
        Card() {
          this.reason(this.reasons()[0], true)
        }
        if (this.reasons().length > 1) {
          Card({ title: t('why_also') }) {
            ForEach(this.reasons().slice(1), (row: cbb.api.v1.WhyScreen.IRow) => {
              this.reason(row, false)
            }, (row: cbb.api.v1.WhyScreen.IRow) => JSON.stringify(row))
          }
        }
      }
      Problem({ screen: WH.screen, text: this.problem })
    }
    .width('100%')
  }
}
