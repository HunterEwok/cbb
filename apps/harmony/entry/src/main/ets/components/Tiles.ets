// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// A device or a collection on Home, as a tile or a row of the list
// (docs/apps.md, "Collections and the order of the tiles"), with the corner
// that mutes a device for the group (HM11).

import { cbb } from '../api/cbb';
import { glyph, kind, marks, nameOf, system } from '../common/Devices';
import { MuteTime, muteTimes } from '../common/MuteTime';
import { can } from '../core/ScreenLogic';
import { HM } from '../core/Screens';
import { t } from '../core/Text';
import { app, Tile } from '../model/AppModel';
import { Device } from '../model/Member';
import { offTitle } from './HomeViews';

// Whether this phone may take the action on the other device now.
export function may(d: Device, action: string): boolean {
  return app.member.running && d.self !== true && (d.may ?? []).includes(action);
}

// What a tile shows, for the key of its list.
export function keyOf(item: Tile): string {
  return item.kind === 'collection' ? `c:${item.id}:${item.name}:${JSON.stringify(item.devices)}` : `d:${JSON.stringify(item.device)}`;
}

// How long to mute the device.
export function muteMenu(ui: UIContext, device: string): void {
  ui.showActionSheet({
    title: t('device_mute'), message: t('device_mute_note'),
    sheets: muteTimes().map((m: MuteTime) => {
      const choice: SheetInfo = {
        title: m.title, action: () => {
          app.mute(device, true, m.ms);
        }
      };
      return choice;
    })
  });
}

// Another device is muted, or CBB is off on this one.
function held(d: Device): string {
  if (d.self !== true) {
    return d.muted === true ? t('muted_mark') : '';
  }
  const home: cbb.api.v1.IHomeScreen | null | undefined = app.screens.get(HM.screen)?.home;
  return home?.on === false ? offTitle(Number(home.offUntilMs ?? 0)) : d.muted === true ? t('muted_mark') : '';
}

// The system of a device, or its kind, then where it stands.
@ComponentV2
struct DeviceLine {
  @Param @Require device: Device = { id: '', name: '' };

  first(): string {
    const s = system(this.device);
    return [s.length > 0 ? s : kind(this.device)].concat(marks(this.device)).join(' · ');
  }

  build() {
    Text() {
      Span(this.first())
      if (held(this.device).length > 0) {
        Span(` · ${held(this.device)}`).fontColor($r('app.color.error'))
      }
    }
    .fontSize(12)
    .fontColor($r('app.color.secondary'))
    .maxLines(3)
    .textOverflow({ overflow: TextOverflow.Ellipsis })
  }
}

// Mutes the device for the group or unmutes it. A tap holds until undone; a
// long press picks a time.
@ComponentV2
struct MuteCorner {
  @Param @Require device: Device = { id: '', name: '' };

  title(): string {
    return t(this.device.muted === true ? 'device_unmute' : 'device_mute');
  }

  build() {
    Column() {
      Text(this.device.muted === true ? '\u{1F507}' : '\u{1F508}').fontSize(14)
    }
    .id(`mute.${this.device.id}`)
    .width(40)
    .height(40)
    .justifyContent(FlexAlign.Center)
    .enabled(can(app.screens.get(HM.screen), HM.mute))
    .accessibilityText(`${this.title()}, ${nameOf(this.device)}`)
    .accessibilityRole(AccessibilityRoleType.TOGGLER)
    .accessibilityChecked(this.device.muted === true)
    .onClick(() => {
      app.mute(this.device.id, this.device.muted !== true);
    })
    .gesture(LongPressGesture().onAction(() => {
      if (this.device.muted !== true) {
        muteMenu(this.getUIContext(), this.device.id);
      }
    }))
  }
}

@ComponentV2
export struct TileView {
  @Param @Require item: Tile = new Tile();
  @Param chosen: boolean = false;
  // As a row of the list.
  @Param row: boolean = false;
  @Event open: () => void = () => {};
  @Event arrange: () => void = () => {};

  device(): Device {
    return this.item.device ?? { id: '', name: '' };
  }

  on(): boolean {
    return this.device().online === true || this.device().self === true;
  }

  // Muted, as a dashed line around it says.
  muted(): boolean {
    return this.item.kind !== 'collection' && this.device().muted === true;
  }

  mutes(): boolean {
    return this.item.kind !== 'collection' && (may(this.device(), 'mute') || may(this.device(), 'unmute'));
  }

  // How many of a collection's devices are online.
  count(): string {
    return t('collection_online', this.item.devices.filter((d: Device) => d.online === true || d.self === true).length, this.item.devices.length);
  }

  spoken(): string {
    if (this.item.kind === 'collection') {
      return `${this.item.name}, ${this.count()}`;
    }
    return [nameOf(this.device()), t(this.on() ? 'device_status_online' : 'device_status_offline')].concat(marks(this.device())).join(', ');
  }

  @Builder
  words() {
    Text(this.item.kind === 'collection' ? this.item.name : nameOf(this.device()))
      .fontSize(14)
      .fontWeight(FontWeight.Medium)
      .fontFamily('monospace')
      .fontColor($r('app.color.text'))
      .maxLines(1)
      .textOverflow({ overflow: TextOverflow.Ellipsis })
    if (this.item.kind === 'collection') {
      Text(this.count()).fontSize(12).fontColor($r('app.color.secondary'))
    } else {
      DeviceLine({ device: this.device() })
    }
  }

  @Builder
  sign() {
    Text(this.item.kind === 'collection' ? '\u{1F5C2}' : glyph(this.device()))
      .fontSize(this.row ? 24 : 30)
      .opacity(this.item.kind === 'collection' || this.on() ? 1 : 0.4)
  }

  @Builder
  dot() {
    if (this.item.kind !== 'collection') {
      Circle().width(8).height(8).fill(this.on() ? $r('app.color.online') : $r('app.color.offline'))
    }
  }

  @Builder
  face() {
    if (this.row) {
      Row({ space: 12 }) {
        this.sign()
        Column({ space: 2 }) {
          this.words()
        }
        .alignItems(HorizontalAlign.Start)
        .layoutWeight(1)
        this.dot()
        Text('›').fontSize(18).fontColor($r('app.color.secondary'))
      }
      .padding(12)
      .width('100%')
    } else {
      Column({ space: 4 }) {
        Row({ space: 6 }) {
          this.sign()
          this.dot()
        }
        this.words()
      }
      .alignItems(HorizontalAlign.Start)
      .justifyContent(FlexAlign.Start)
      .padding(12)
      .constraintSize({ minHeight: 120 })
      .width('100%')
    }
  }

  build() {
    Stack({ alignContent: Alignment.TopEnd }) {
      Column() {
        this.face()
      }
      .id(this.item.kind === 'collection' ? `c.${this.item.id}` : `d.${this.device().id}`)
      .width('100%')
      .borderRadius(this.row ? 14 : 20)
      .backgroundColor($r('app.color.surface'))
      .border(this.chosen ? { width: 2, color: $r('app.color.accent'), radius: this.row ? 14 : 20 } :
        this.muted() ? { width: 1.5, color: $r('app.color.error'), radius: this.row ? 14 : 20, style: BorderStyle.Dashed } :
          { width: 0 })
      .accessibilityGroup(true)
      .accessibilityText(this.spoken())
      .accessibilityRole(AccessibilityRoleType.BUTTON)
      .onClick(() => {
        this.open();
      })
      .gesture(LongPressGesture().onAction(() => {
        this.arrange();
      }))
      if (!this.row && this.mutes()) {
        MuteCorner({ device: this.device() })
      }
    }
    .width('100%')
  }
}
