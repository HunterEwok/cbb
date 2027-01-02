// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// A device (docs/scenario.md, DC): what it is, the card of what may be done
// with it, and the rest of what the group knows of it. A page of its own on a
// phone; on a big screen a pane beside the devices.

import { common } from '@kit.AbilityKit';
import { picker } from '@kit.CoreFileKit';
import { photoAccessHelper } from '@kit.MediaLibraryKit';
import { cbb } from '../api/cbb';
import { glyph, keys, kind, marks, nameOf, role, system } from '../common/Devices';
import { hex, unhex } from '../core/Engine';
import { Errors } from '../core/Errors';
import { DC } from '../core/Screens';
import { t } from '../core/Text';
import { app } from '../model/AppModel';
import { entry } from '../model/Entry';
import { Device, Member } from '../model/Member';
import { Places, places } from '../model/Places';
import { NoteLine, PageTitle } from './Common';
import { DeviceCard } from './DeviceCard';
import { Card, Waiting } from './ScreenParts';

// The most files of one choice.
const MOST: number = 500;

async function picked(context: common.Context, what: string): Promise<string[]> {
  if (what === 'photos') {
    return (await new photoAccessHelper.PhotoViewPicker().select({
      MIMEType: photoAccessHelper.PhotoViewMIMETypes.IMAGE_VIDEO_TYPE, maxSelectNumber: MOST
    })).photoUris;
  }
  const options = new picker.DocumentSelectOptions();
  options.maxSelectNumber = MOST;
  return new picker.DocumentViewPicker(context).select(options);
}

// Asks what goes to the device (FL10): photos and videos, or files. The
// system's picker gives a folder only on a computer.
export function chooseFiles(ui: UIContext, device: string): void {
  const send = async (what: string): Promise<void> => {
    try {
      const uris = await entry.errand(() => picked(ui.getHostContext() as common.Context, what));
      if (uris.length > 0) {
        await app.sendFiles(device, uris);
      }
    } catch (e) {
      app.fail(Errors.unexpected(t('error_share_nothing'), e as Object));
    }
  };
  ui.showActionSheet({
    title: t('send_files'), message: '',
    sheets: [
      { title: t('photos_videos'), action: () => { send('photos'); } },
      { title: t('files_3'), action: () => { send('files'); } }
    ]
  });
}

// One line of what the group knows of a device.
@ComponentV2
struct Known {
  @Param @Require label: string = '';
  @Param @Require value: string = '';
  @Param mono: boolean = false;

  build() {
    Row({ space: 16 }) {
      Text(this.label).fontSize(15).fontColor($r('app.color.secondary'))
      Text(this.value)
        .fontSize(15)
        .fontFamily(this.mono ? 'monospace' : 'HarmonyOS Sans')
        .fontColor($r('app.color.text'))
        .textAlign(TextAlign.End)
        .copyOption(CopyOptions.LocalDevice)
        .layoutWeight(1)
    }
    .width('100%')
  }
}

@ComponentV2
export struct DeviceDetail {
  @Param @Require deviceId: string = '';
  // Back from the page, or the pane's close.
  @Event close: () => void = () => {};
  @Local member: Member = app.member;
  @Local more: boolean = true;
  private readonly view: Object = new Object();

  aboutToAppear(): void {
    this.opens();
  }

  @Monitor('deviceId')
  opens(): void {
    if (this.device() !== undefined) {
      app.screens.came({ screen: DC.screen, device: unhex(this.deviceId) }, this.view);
    }
  }

  aboutToDisappear(): void {
    app.screens.went(DC.screen, this.view);
  }

  // Removed here or by another admin: back to the devices.
  @Monitor('member.devices')
  gone(): void {
    if (this.device() === undefined) {
      this.close();
    }
  }

  device(): Device | undefined {
    return this.member.devices.find((d: Device) => d.id === this.deviceId);
  }

  // The screen of this device, and not of the one that the pane showed before.
  screen(): cbb.api.v1.IScreen | undefined {
    const s = app.screens.get(DC.screen);
    return hex(s?.device?.device?.id) === this.deviceId ? s : undefined;
  }

  line(d: Device): string {
    const version = d.os_version ?? '';
    const os = version.startsWith(system(d)) ? version : `${system(d)} ${version}`.trim();
    const cbbVersion = (d.version ?? '').length > 0 ? `CBB ${d.version}` : '';
    return [os, cbbVersion, keys(d)].filter((s: string) => s.length > 0).join(' · ');
  }

  // A phone hides its MAC address from its apps.
  mac(d: Device): string {
    const mac = d.mac ?? '';
    return mac.length > 0 ? mac : d.role === 'phone' ? t('hidden_by_system') : '';
  }

  @Builder
  header(d: Device) {
    Row({ space: 16 }) {
      Text(glyph(d)).fontSize(48)
      Column({ space: 4 }) {
        Flex({ wrap: FlexWrap.Wrap, alignItems: ItemAlign.Center }) {
          Circle().width(8).height(8).margin({ right: 6 })
            .fill(d.online === true || d.self === true ? $r('app.color.online') : $r('app.color.offline'))
          Text(t(d.online === true || d.self === true ? 'device_status_online' : 'device_status_offline'))
            .fontSize(15).fontColor($r('app.color.secondary')).margin({ right: 6 })
          ForEach(marks(d), (m: string) => {
            Text(m).fontSize(12).fontColor($r('app.color.accent'))
              .border({ width: 1, color: $r('app.color.accent'), radius: 10 })
              .padding({ left: 6, right: 6, top: 1, bottom: 1 })
              .margin({ right: 6, top: 2, bottom: 2 })
          }, (m: string) => m)
        }
        Text(this.line(d)).fontSize(13).fontColor($r('app.color.secondary'))
      }
      .alignItems(HorizontalAlign.Start)
      .layoutWeight(1)
    }
    .alignItems(VerticalAlign.Top)
    .width('100%')
  }

  @Builder
  known(d: Device) {
    Text(`${this.more ? '▾' : '▸'} ${t('more')}`)
      .id('device.more')
      .fontSize(16)
      .fontColor($r('app.color.accent'))
      .padding({ top: 8, bottom: 8 })
      .width('100%')
      .accessibilityRole(AccessibilityRoleType.BUTTON)
      .onClick(() => {
        this.more = !this.more;
      })
    if (this.more) {
      Card() {
        Known({ label: t('device_type'), value: kind(d) })
        Known({ label: t('device_in_group'), value: role(d) })
        if (d.group_copy !== undefined) {
          Known({ label: t('copy_group'), value: t(d.group_copy ? 'up_date' : 'out_date') })
        }
        if (this.mac(d).length > 0) {
          Known({ label: t('device_mac'), value: this.mac(d), mono: (d.mac ?? '').length > 0 })
        }
        Known({ label: t('device_id'), value: d.id, mono: true })
      }
    }
  }

  build() {
    Scroll() {
      Column({ space: 16 }) {
        if (this.device() !== undefined) {
          PageTitle({
            title: nameOf(this.device() as Device), back: () => {
              this.close();
            }
          })
          this.header(this.device() as Device)
          if (this.screen() !== undefined) {
            DeviceCard({
              screen: this.screen() as cbb.api.v1.IScreen, problem: app.problem(this.screen()),
              paste: () => {
                places.device(Places.PASTE, this.deviceId);
              },
              files: () => {
                chooseFiles(this.getUIContext(), this.deviceId);
              },
              press: (name: string, given?: cbb.api.v1.IScreenPress) => {
                app.say('');
                app.screens.pressing(name, DC.screen, given);
              }
            })
          }
          if ((app.files?.copying ?? 0) > 0) {
            Waiting({ text: t('reading_files') })
          }
          NoteLine({ text: app.message, failed: app.failed })
          this.known(this.device() as Device)
        }
      }
      .padding(24)
      .alignItems(HorizontalAlign.Start)
      .width('100%')
    }
    .align(Alignment.Top)
    .width('100%')
    .height('100%')
    .backgroundColor($r('app.color.background'))
  }
}
