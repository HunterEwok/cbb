// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The group's part of Settings: its server, how large files may be, how long a
// copy lives, which devices keep a copy of the group, what an admin may do,
// the move of the group to this phone, and leaving it.

import { cbb } from '../api/cbb';
import { Errors } from '../core/Errors';
import { GC, MV, SV } from '../core/Screens';
import { t } from '../core/Text';
import { app } from '../model/AppModel';
import { ServerOpens } from '../model/Flows';
import { Device, Member } from '../model/Member';
import { Places, places } from '../model/Places';
import { ErrorText } from './Common';
import { copiesText } from './CopiesForm';
import { LeaveButton } from './HomeCards';
import { SwitchRow } from './PasteForm';
import { Card, Hint, WideButton } from './ScreenParts';
import { serverName } from './ServerForm';

const MIB: number = 1024 * 1024;
// What the person may choose: 25 MB to 1 GB, the most that goes at once.
const SIZES: number[] = [25 * MIB, 50 * MIB, 100 * MIB, 250 * MIB, 500 * MIB, 1024 * MIB];
// The lifetimes a copy and a secret may have, in milliseconds, inside the
// engine's bounds: 1 min to 1 h, and 5 s to 1 min.
const TTL_CHOICES: number[] = [60000, 300000, 900000, 1800000, 3600000];
const SECRET_TTL_CHOICES: number[] = [5000, 15000, 30000, 60000];

// The choices with the present one when it is none of them, as the command
// line may set any.
function withCurrent(choices: number[], current: number): number[] {
  return choices.includes(current) ? choices : choices.concat([current]).sort((a: number, b: number) => a - b);
}

function lifetime(ms: number): string {
  const s = Math.round(ms / 1000);
  return s >= 60 && s % 60 === 0 ? t('ttl_minutes', s / 60) : t('ttl_seconds', s);
}

// In the units that the choices are whole in.
function size(bytes: number): string {
  const mega = bytes / MIB;
  return new Intl.NumberFormat(undefined, {
    style: 'unit', unit: mega >= 1024 ? 'gigabyte' : 'megabyte', unitDisplay: 'short', maximumFractionDigits: 1
  }).format(mega >= 1024 ? mega / 1024 : mega);
}

// A name with the value chosen now, and the others in a menu.
@ComponentV2
struct ChoiceRow {
  @Param @Require title: string = '';
  // The values, as the menu names them.
  @Param @Require values: string[] = [];
  @Param @Require chosen: number = -1;
  @Param tag: string = '';
  @Event choose: (index: number) => void = () => {};

  menu(): MenuElement[] {
    return this.values.map((v: string, i: number) => {
      const item: MenuElement = {
        value: v, action: () => {
          if (i !== this.chosen) {
            this.choose(i);
          }
        }
      };
      return item;
    });
  }

  build() {
    Row({ space: 16 }) {
      Text(this.title).fontSize(16).fontColor($r('app.color.text')).layoutWeight(1)
      Text(this.chosen < 0 ? '…' : this.values[this.chosen])
        .id(this.tag)
        .fontSize(16)
        .fontColor($r('app.color.accent'))
        .padding({ top: 12, bottom: 12 })
        .enabled(this.chosen >= 0)
        .accessibilityRole(AccessibilityRoleType.BUTTON)
        .bindMenu(this.menu())
    }
    .width('100%')
  }
}

// A row that opens a page: what it is, and how it stands now.
@ComponentV2
export struct LinkRow {
  @Param @Require title: string = '';
  @Param value: string = '';
  @Param tag: string = '';
  @Event open: () => void = () => {};

  build() {
    Row({ space: 16 }) {
      Text(this.title).fontSize(16).fontColor($r('app.color.accent'))
      Text(this.value).fontSize(16).fontColor($r('app.color.secondary')).textAlign(TextAlign.End).layoutWeight(1)
    }
    .id(this.tag)
    .padding(16)
    .borderRadius(14)
    .backgroundColor($r('app.color.surface'))
    .accessibilityGroup(true)
    .accessibilityRole(AccessibilityRoleType.BUTTON)
    .width('100%')
    .onClick(() => {
      this.open();
    })
  }
}

// How large the files may be that this phone sends or takes at once.
@ComponentV2
struct FileSizes {
  @Local now: cbb.api.v1.ISettings | undefined = undefined;
  @Local problem: string = '';

  aboutToAppear(): void {
    this.ask();
  }

  async ask(change?: cbb.api.v1.ISettingsSet): Promise<void> {
    const r = await app.limits(change);
    if (r.ok === undefined) {
      this.problem = r.failure === undefined ? '' : Errors.shown(r.failure);
      return;
    }
    this.problem = '';
    this.now = r.ok;
  }

  sizes(current: number): number[] {
    return withCurrent(SIZES, current);
  }

  local(): number {
    return Number(this.now?.maxCopy ?? 0);
  }

  away(): number {
    return Number(this.now?.maxCopyAway ?? 0);
  }

  build() {
    Card({ title: t('size_files') }) {
      ChoiceRow({
        title: t('local_network'), values: this.sizes(this.local()).map((n: number) => size(n)),
        chosen: this.now === undefined ? -1 : this.sizes(this.local()).indexOf(this.local()), tag: 'max-copy', choose: (i: number) => {
          this.ask({ maxCopy: this.sizes(this.local())[i] });
        }
      })
      ChoiceRow({
        title: t('over_internet'), values: this.sizes(this.away()).map((n: number) => size(n)),
        chosen: this.now === undefined ? -1 : this.sizes(this.away()).indexOf(this.away()), tag: 'max-copy-away', choose: (i: number) => {
          this.ask({ maxCopyAway: this.sizes(this.away())[i] });
        }
      })
      ErrorText({ text: this.problem })
      Hint({ text: t('most_device_sends') })
    }
  }
}

// The server of the group, which opens SV.
@ComponentV2
export struct ServerRow {
  build() {
    Column() {
      if (app.member.server !== undefined) {
        LinkRow({
          title: t('kind_server'), value: serverName(app.member.server), tag: SV.screen, open: () => {
            app.flows.server = new ServerOpens();
          }
        })
      }
    }
    .width('100%')
  }
}

@ComponentV2
export struct GroupSettings {
  @Local member: Member = app.member;

  copies(): string[] {
    return this.member.devices.filter((d: Device) => d.group_copy === true).map((d: Device) => d.name);
  }

  // The keys of the group owner lie in the chip of this phone, which asks the
  // person each time.
  never(): boolean {
    return this.member.ownerKey === 'chip';
  }

  build() {
    Column({ space: 16 }) {
      FileSizes()
      if (app.isRoot()) {
        Card() {
          ChoiceRow({
            title: t('settings_ttl_copies'), values: withCurrent(TTL_CHOICES, this.member.ttlMs).map((ms: number) => lifetime(ms)),
            chosen: withCurrent(TTL_CHOICES, this.member.ttlMs).indexOf(this.member.ttlMs), tag: 'ttl', choose: (i: number) => {
              app.setTtl(withCurrent(TTL_CHOICES, this.member.ttlMs)[i], undefined);
            }
          })
          ChoiceRow({
            title: t('settings_ttl_secrets'), values: withCurrent(SECRET_TTL_CHOICES, this.member.secretTtlMs).map((ms: number) => lifetime(ms)),
            chosen: withCurrent(SECRET_TTL_CHOICES, this.member.secretTtlMs).indexOf(this.member.secretTtlMs), tag: 'ttl-secret',
            choose: (i: number) => {
              app.setTtl(undefined, withCurrent(SECRET_TTL_CHOICES, this.member.secretTtlMs)[i]);
            }
          })
        }
        LinkRow({
          title: t('copy_group'), value: copiesText(this.copies()), tag: GC.screen, open: () => {
            places.open(Places.COPIES);
          }
        })
        Card({ title: t('settings_group') }) {
          SwitchRow({
            title: t('settings_require_attestation'), on: this.member.keyLevel === 'proven', able: !app.busy, tag: 'key-level',
            change: (on: boolean) => {
              app.setKeyLevel(on ? 'proven' : 'hardware');
            }
          })
          Hint({ text: t('settings_require_attestation_note') })
        }
        Card({ title: t('admins') }) {
          SwitchRow({
            title: t('add_without_asking'), on: this.member.adminsAlone, able: !this.never() && !app.busy, tag: 'admins-alone',
            change: (on: boolean) => {
              app.setAdminsAlone(on);
            }
          })
          Hint({ text: t(this.never() ? 'available_groups_key' : 'cbb_asks_you') })
        }
      }
    }
    .width('100%')
  }
}

// A rare step, for a lost main device: the group moves to this phone with the
// recovery key (MV).
@ComponentV2
export struct MoveSection {
  build() {
    Card({ title: t('change_root') }) {
      WideButton({
        label: t('change_root'), tag: MV.screen, able: !app.flows.busy, press: () => {
          app.flows.openMove();
        }
      })
      Hint({ text: t('change_root_tip') })
    }
  }
}

@ComponentV2
export struct LeaveSection {
  words(): string {
    if (app.closes()) {
      return t('leave_footer_root');
    }
    return app.member.groupClosed() ? t('why_group_closed_d') : t('leave_footer');
  }

  build() {
    Card({ title: t('settings_leave') }) {
      Hint({ text: this.words() })
      LeaveButton()
    }
  }
}
