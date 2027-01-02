// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Home (docs/scenario.md, HM): how the exchange stands and its two switches,
// the notices, the files, the paste button that sends what the person copied,
// and the group's devices as tiles or a list, in the person's order and
// collections. A tap opens a device, a long press arranges its tile. A big
// screen (from 720 vp wide: a tablet, a foldable open) shows the devices on
// orbits around this phone, or as tiles or a list, and a device's details in a
// pane beside them (docs/apps.md, "Big screens"); a sidebar with the devices'
// sections (all, each collection) and the parts of Settings, which stands from
// 1040 vp and slides in behind ☰ below; the keyboard's shortcuts, a right
// click's menu on a tile, and drag and drop: on a tile to paste on its device,
// beside the tiles to send to the group.

import { unifiedDataChannel, uniformTypeDescriptor } from '@kit.ArkData';
import { KeyCode } from '@kit.InputKit';
import { i18n } from '@kit.LocalizationKit';
import { common } from '@kit.AbilityKit';
import { cbb } from '../api/cbb';
import { nameOf } from '../common/Devices';
import { Errors } from '../core/Errors';
import { can } from '../core/ScreenLogic';
import { AD, HM, IN } from '../core/Screens';
import { t } from '../core/Text';
import { entry } from '../model/Entry';
import { app, Tile } from '../model/AppModel';
import { Joins } from '../model/Flows';
import { Device, Member } from '../model/Member';
import { Places, places } from '../model/Places';
import { BusyLine, NORMAL_BUTTON, NoteLine } from './Common';
import { DeviceDetail } from './DeviceDetail';
import { Alerts, HomeFiles, HomeFooter, LostPhoneCard } from './HomeCards';
import { HomeTop } from './HomeViews';
import { Orbit } from './Orbit';
import { dayAndTime, WideButton } from './ScreenParts';
import { SettingsBody } from './SettingsBody';
import { keyOf, may, muteMenu, TileView } from './Tiles';

// From how wide a screen is a big one, in vp.
const WIDE_VP: number = 720;
// From how wide the sidebar stands beside the devices and the details (its
// 280, 360 of devices, the details' 400), in vp; narrower it slides in.
const SIDEBAR_VP: number = 1040;
const SIDEBAR_WIDTH: number = 280;
// What may be dropped on a tile or beside the tiles.
const DROPS: uniformTypeDescriptor.UniformDataType[] = [uniformTypeDescriptor.UniformDataType.PLAIN_TEXT,
  uniformTypeDescriptor.UniformDataType.IMAGE, uniformTypeDescriptor.UniformDataType.FILE];

// What was dropped: a text, or files.
class Dropped {
  text: string = '';
  uris: string[] = [];
}

function dropped(event: DragEvent): Dropped {
  const out = new Dropped();
  try {
    for (const r of event.getData().getRecords()) {
      if (r instanceof unifiedDataChannel.PlainText) {
        out.text += r.textContent;
      } else if (r instanceof unifiedDataChannel.Image) {
        out.uris.push(r.imageUri);
      } else if (r instanceof unifiedDataChannel.File) {
        out.uris.push(r.uri);
      }
    }
  } catch (e) {
    app.fail(Errors.unexpected(t('error_share_nothing'), e as Object));
  }
  return out;
}

// What a settings row of the sidebar says: 's:' and a part of SettingsBody.
function settingsLabel(key: string): string {
  switch (key) {
    case 's:general':
      return t('appearance');
    case 's:notifications':
      return t('settings_notifications');
    case 's:move':
      return t('change_root');
    case 's:group':
      return t('settings_group');
    case 's:lab':
      return t('lab');
    case 's:why':
      return t('why_screen');
    default:
      return t('settings_about');
  }
}

@ComponentV2
export struct HomeView {
  // The model's member, a field so that the monitors see its devices.
  @Local member: Member = app.member;
  @Local tiles: Tile[] = [];
  @Local wide: boolean = false;
  // The device whose details a big screen shows beside the devices.
  @Local selected: string = '';
  // Whether the sidebar stands beside the devices, or has slid in.
  @Local sidebar: boolean = false;
  @Local drawer: boolean = false;
  // The sidebar's section: 'all', 'c:' and a collection's ID,
  // or 's:' and a part of Settings.
  @Local section: string = 'all';

  aboutToAppear(): void {
    this.rearrange();
  }

  @Monitor('member.devices', 'member.view')
  rearrange(): void {
    this.tiles = app.arranged(this.member.devices);
    if (!this.sections().includes(this.section)) {
      this.section = 'all';
    }
  }

  collections(): Tile[] {
    return this.tiles.filter((x: Tile) => x.kind === 'collection');
  }

  settingsRows(): string[] {
    return ['s:general', 's:notifications', 's:group', 's:move', 's:lab', 's:why', 's:about']
      .filter((key: string) => key !== 's:move' || !app.isRoot());
  }

  // The sidebar's rows in its order, which Ctrl+1 to 9 open.
  sections(): string[] {
    return ['all'].concat(this.collections().map((c: Tile) => `c:${c.id}`), this.settingsRows());
  }

  // Opens a section; another one closes the details.
  choose(section: string): void {
    this.drawer = false;
    if (section !== this.section) {
      this.section = section;
      this.selected = '';
    }
  }

  sectionTitle(): string {
    if (this.section.startsWith('c:')) {
      return this.collections().find((c: Tile) => `c:${c.id}` === this.section)?.name ?? '';
    }
    return this.section.startsWith('s:') ? settingsLabel(this.section) : t('app_name');
  }

  // The tiles of the section: all of them in the person's order, or the
  // devices in the collection.
  shownTiles(): Tile[] {
    if (!this.wide || this.section === 'all') {
      return this.tiles;
    }
    const devices = this.collections().find((c: Tile) => `c:${c.id}` === this.section)?.devices ?? [];
    return devices.map((d: Device) => {
      const x = new Tile();
      x.device = d;
      x.id = d.id;
      return x;
    });
  }

  openTile(tile: Tile): void {
    if (tile.kind === 'collection') {
      places.collection(Places.COLLECTION, tile.id);
    } else if (tile.device !== undefined) {
      this.openDevice(tile.device.id);
    }
  }

  openDevice(id: string): void {
    if (this.wide) {
      this.selected = id;
    } else {
      places.device(Places.DEVICE, id);
    }
  }

  // This phone stays first, and no arrangement holds it.
  arrangeTile(tile: Tile): void {
    if (tile.device?.self === true) {
      return;
    }
    if (tile.kind === 'collection') {
      places.collection(Places.ARRANGE, tile.id);
    } else {
      places.device(Places.ARRANGE, tile.device?.id ?? '');
    }
  }

  // Whether this phone may paste on the device of a tile.
  pastesOn(item: Tile): boolean {
    return item.device !== undefined && may(item.device, 'paste');
  }

  // A right click on a tile: paste on its device and mute or unmute it,
  // besides arranging it.
  tileActions(item: Tile): void {
    const sheets: SheetInfo[] = [];
    const d = item.device;
    if (d !== undefined && this.pastesOn(item)) {
      sheets.push({
        title: t('paste_on_it'), action: () => {
          places.device(Places.PASTE, d.id);
        }
      });
    }
    if (d !== undefined && can(app.screens.get(HM.screen), HM.mute)) {
      if (may(d, 'unmute')) {
        sheets.push({ title: t('device_unmute'), action: () => { app.mute(d.id, false); } });
      } else if (may(d, 'mute')) {
        sheets.push({ title: t('device_mute'), action: () => { muteMenu(this.getUIContext(), d.id); } });
      }
    }
    if (d?.self !== true) {
      sheets.push({ title: t('arrange_title'), action: () => { this.arrangeTile(item); } });
    }
    if (sheets.length === 0) {
      return;
    }
    this.getUIContext().showActionSheet({ title: d === undefined ? item.name : nameOf(d), message: '', sheets: sheets });
  }

  // Text, a picture or files dropped on a tile: pasted on its device.
  dropOn(item: Tile, event: DragEvent): void {
    const what = dropped(event);
    if (item.device !== undefined && this.pastesOn(item) && (what.uris.length > 0 || what.text.length > 0)) {
      app.drop(item.device.id, what.text, what.uris);
    }
  }

  // Dropped beside the tiles: a text goes to the group, as Share sends it;
  // images and files want a tile.
  dropBeside(event: DragEvent): void {
    const what = dropped(event);
    if (what.uris.length > 0) {
      app.say(t('error_media_one_device'));
    } else {
      this.member.sendDropped(what.text);
    }
  }

  // The arrows choose the device before or after the chosen one, as they stand.
  step(by: number): void {
    const ids = this.shownTiles().filter((x: Tile) => x.device !== undefined).map((x: Tile) => (x.device as Device).id);
    if (ids.length === 0) {
      return;
    }
    const at = ids.indexOf(this.selected);
    this.selected = at < 0 ? ids[by > 0 ? 0 : ids.length - 1] : ids[Math.min(Math.max(at + by, 0), ids.length - 1)];
  }

  // The keyboard on a big screen: Ctrl+1 to 9 the sidebar's rows, Ctrl+,
  // the settings, Ctrl+N adds a device, the arrows choose one, Esc closes
  // its details.
  handleKey(e: KeyEvent): boolean {
    if (!this.wide || entry.locked || e.type !== KeyType.Down) {
      return false;
    }
    const ctrl = e.getModifierKeyState !== undefined && e.getModifierKeyState(['Ctrl']);
    if (ctrl && e.keyCode >= KeyCode.KEYCODE_1 && e.keyCode <= KeyCode.KEYCODE_9) {
      const s = this.sections();
      const i = e.keyCode - KeyCode.KEYCODE_1;
      if (i < s.length) {
        this.choose(s[i]);
      }
      return true;
    }
    if (ctrl && e.keyCode === KeyCode.KEYCODE_COMMA) {
      this.choose('s:general');
      return true;
    }
    if (ctrl && e.keyCode === KeyCode.KEYCODE_N && app.isAdmin()) {
      this.add();
      return true;
    }
    if (ctrl || this.section.startsWith('s:')) {
      return false;
    }
    if (e.keyCode === KeyCode.KEYCODE_DPAD_DOWN || e.keyCode === KeyCode.KEYCODE_DPAD_UP) {
      this.step(e.keyCode === KeyCode.KEYCODE_DPAD_DOWN ? 1 : -1);
      return true;
    }
    if (e.keyCode === KeyCode.KEYCODE_DPAD_RIGHT || e.keyCode === KeyCode.KEYCODE_DPAD_LEFT) {
      // From right to left the left arrow goes on, as the tiles stand.
      const on = i18n.isRTL(i18n.System.getAppPreferredLanguage()) ? KeyCode.KEYCODE_DPAD_LEFT : KeyCode.KEYCODE_DPAD_RIGHT;
      this.step(e.keyCode === on ? 1 : -1);
      return true;
    }
    if (e.keyCode === KeyCode.KEYCODE_ESCAPE && (this.selected.length > 0 || this.drawer)) {
      this.selected = '';
      this.drawer = false;
      return true;
    }
    return false;
  }

  online(): string {
    const online = this.member.devices.filter((d: Device) => d.online === true || d.self === true).length;
    return t('online_count', online, this.member.devices.length);
  }

  // This phone, as the group has it.
  me(): Device | undefined {
    return this.member.devices.find((d: Device) => d.self === true);
  }

  muted(): string {
    return this.member.mutedUntil > 0 ? t('why_muted_until_t', dayAndTime(this.member.mutedUntil)) : t('why_muted_t');
  }

  // A new device (AD).
  add(): void {
    app.flows.join(new Joins(AD.screen));
  }

  // "+" of the main device: a new device, or an invitation (IN).
  addMenu(): MenuElement[] {
    return [
      { value: t('admit_title'), action: () => { this.add(); } },
      { value: t('main_invite'), action: () => { app.flows.join(new Joins(IN.screen)); } }
    ];
  }

  // The next way to show the devices.
  nextLayout(): MenuElement {
    const all = this.wide ? ['orbit', 'tiles', 'list'] : ['tiles', 'list'];
    const now = this.wide ? app.wideLayout : app.deviceList ? 'list' : 'tiles';
    const next = all[(all.indexOf(now) + 1) % all.length];
    return {
      value: t('view_next', t(next === 'orbit' ? 'main_show_orbit' : next === 'tiles' ? 'layout_tiles' : 'layout_list')), action: () => {
        if (this.wide) {
          app.setWideLayout(next);
        } else {
          app.setDeviceList(next === 'list');
        }
      }
    };
  }

  menu(): MenuElement[] {
    const items: MenuElement[] = [this.nextLayout()];
    items.push({ value: t('collection_new'), action: () => { places.open(Places.NAME); } });
    if (app.hasArrangement()) {
      items.push({
        value: t('main_reset_order'), action: () => {
          app.arrange({ 'op': 'reset' } as Record<string, Object>);
        }
      });
    }
    items.push({
      value: t('settings_title'), action: () => {
        if (this.wide) {
          this.choose('s:general');
        } else {
          places.open(Places.SETTINGS);
        }
      }
    });
    return items;
  }

  @Builder
  round(symbol: string) {
    Text(symbol).fontSize(22).fontColor($r('app.color.text'))
  }

  @Builder
  addButton() {
    // Right after the group was made here it stands out (CR6), until its first
    // press.
    if (app.isRoot()) {
      Button({ type: ButtonType.Circle }) {
        this.round('+')
      }
      .id('add')
      .width(44)
      .height(44)
      .backgroundColor($r('app.color.surface'))
      .border({ width: app.flows.highlightAdd ? 3 : 0, color: $r('app.color.accent'), radius: 22 })
      .accessibilityText(t('admit_title'))
      .bindMenu(this.addMenu())
    } else if (app.isAdmin()) {
      Button({ type: ButtonType.Circle }) {
        this.round('+')
      }
      .id('add')
      .width(44)
      .height(44)
      .backgroundColor($r('app.color.surface'))
      .accessibilityText(t('admit_title'))
      .onClick(() => {
        this.add();
      })
    }
  }

  @Builder
  header() {
    Row({ space: 8 }) {
      if (this.wide && !this.sidebar) {
        this.menuButton()
      }
      Text(this.wide ? this.sectionTitle() : t('app_name'))
        .fontSize(28)
        .fontWeight(FontWeight.Bold)
        .fontColor($r('app.color.text'))
        .layoutWeight(1)
        .maxLines(1)
        .textOverflow({ overflow: TextOverflow.Ellipsis })
      this.addButton()
      Button({ type: ButtonType.Circle }) {
        this.round('⋯')
      }
      .id('menu')
      .width(44)
      .height(44)
      .backgroundColor($r('app.color.surface'))
      .accessibilityText(t('more'))
      .bindMenu(this.menu())
    }
    .padding({ left: 24, right: 24, top: 8, bottom: 8 })
    .width('100%')
  }

  // Where sync stands, what the group says, the paste button and what came
  // last.
  @Builder
  top() {
    if (app.screens.get(HM.screen) !== undefined) {
      HomeTop({
        screen: app.screens.get(HM.screen) as cbb.api.v1.IScreen, problem: app.problem(app.screens.get(HM.screen)), online: this.online(),
        press: (name: string) => {
          app.say('');
          app.screens.pressing(name, HM.screen);
        }
      })
    }
    // Another device muted this phone; any device ends the mute, this one too.
    if (this.member.muted) {
      Text(this.muted()).id('muted').fontSize(14).fontColor($r('app.color.error')).width('100%')
      if ((this.me()?.may ?? []).includes('unmute')) {
        WideButton({
          label: t('device_unmute'), tag: 'unmute', able: can(app.screens.get(HM.screen), HM.mute), press: () => {
            app.mute(this.member.me, false);
          }
        })
      }
    }
    Alerts({
      select: (id: string) => {
        this.openDevice(id);
      }
    })
    HomeFiles()
    NoteLine({ text: app.message, failed: app.failed })
    NoteLine({ text: this.member.error, failed: true })

    // HarmonyOS lets an app read what was copied only through the
    // system's paste button: a tap sends it.
    Row({ space: 12 }) {
      PasteButton({ icon: PasteIconStyle.LINES, text: PasteDescription.PASTE, buttonType: ButtonType.Capsule })
        .id('paste')
        .enabled(this.member.running && !this.member.muted)
        .onClick((event: ClickEvent, result: PasteButtonOnClickResult) => {
          if (result === PasteButtonOnClickResult.SUCCESS) {
            this.member.sendPasteboard();
          }
        })
      Text(t('main_send_note')).fontSize(13).fontColor($r('app.color.secondary')).layoutWeight(1)
    }
    .width('100%')
    if (this.member.last.length > 0) {
      Text(this.member.last).fontSize(15).fontColor($r('app.color.text')).maxLines(2).textOverflow({ overflow: TextOverflow.Ellipsis })
    }
    this.received()
  }

  // The last copy that came from another device, with Copy.
  @Builder
  received() {
    if (this.member.lastId.length > 0) {
      Row({ space: 12 }) {
        Column() {
          Text(t('last_received', this.member.lastFrom)).fontSize(13).fontColor($r('app.color.secondary'))
          if (this.member.lastText.length > 0) {
            Text(this.member.lastText).fontSize(15).fontColor($r('app.color.text')).maxLines(2).textOverflow({ overflow: TextOverflow.Ellipsis })
          }
        }
        .alignItems(HorizontalAlign.Start)
        .layoutWeight(1)
        Button(t('main_copy_received'), { type: ButtonType.Capsule, buttonStyle: ButtonStyleMode.NORMAL })
          .id('copy')
          .attributeModifier(NORMAL_BUTTON)
          .enabled(this.member.running)
          .onClick(() => {
            this.member.copyReceived();
          })
      }
      .width('100%')
    }
    if (this.member.fetching) {
      BusyLine({ busy: true, label: t('main_fetching') })
    }
    if (this.member.received.length > 0) {
      WideButton({
        label: t('main_save_received'), tag: 'save', able: !app.busy, press: () => {
          app.saveReceived(this.getUIContext().getHostContext() as common.Context);
        }
      })
    }
  }

  @Builder
  tile(item: Tile, row: boolean) {
    TileView({
      item: item, row: row, chosen: this.wide && item.device !== undefined && item.device.id === this.selected,
      open: () => {
        this.openTile(item);
      },
      arrange: () => {
        this.arrangeTile(item);
      }
    })
      .onMouse((e: MouseEvent) => {
        if (e.button === MouseButton.Right && e.action === MouseAction.Press) {
          this.tileActions(item);
        }
      })
      .allowDrop(this.pastesOn(item) ? DROPS : null)
      .onDrop((e: DragEvent) => {
        this.dropOn(item, e);
      })
  }

  // The devices as tiles or a list; columns, the tiles in a row.
  @Builder
  devices(list: boolean, columns: number) {
    if (list) {
      Column({ space: 8 }) {
        ForEach(this.shownTiles(), (item: Tile) => {
          this.tile(item, true)
        }, (item: Tile) => keyOf(item))
      }
      .width('100%')
    } else {
      Grid() {
        ForEach(this.shownTiles(), (item: Tile) => {
          GridItem() {
            this.tile(item, false)
          }
        }, (item: Tile) => keyOf(item))
      }
      .columnsTemplate(Array<string>(columns).fill('1fr').join(' '))
      .columnsGap(12)
      .rowsGap(12)
      .maxCount(1000)
      .layoutDirection(GridDirection.Row)
    }
  }

  // The page: on a phone's screen one column; on a big one the devices,
  // on orbits unless the person chose tiles or a list, and the details beside.
  @Builder
  home() {
    Column() {
      this.header()
      if (this.wide && app.wideLayout === 'orbit' && this.section === 'all') {
        Scroll() {
          Column({ space: 16 }) {
            this.top()
          }
          .padding({ left: 24, right: 24 })
          .alignItems(HorizontalAlign.Start)
          .width('100%')
        }
        .constraintSize({ maxHeight: '45%' })
        .align(Alignment.Top)
        Orbit({
          devices: this.member.devices, selected: this.selected, select: (id: string) => {
            this.selected = id;
          }
        })
          .layoutWeight(1)
        Column({ space: 8 }) {
          HomeFooter()
        }
        .padding({ left: 24, right: 24, bottom: 16 })
        .width('100%')
      } else {
        Scroll() {
          Column({ space: 16 }) {
            this.top()
            this.devices(this.wide ? app.wideLayout === 'list' : app.deviceList, this.wide ? 3 : 2)
            LostPhoneCard()
            HomeFooter()
          }
          .padding({ left: 24, right: 24, bottom: 24 })
          .alignItems(HorizontalAlign.Start)
          .width('100%')
        }
        .layoutWeight(1)
        .align(Alignment.Top)
        .allowDrop(this.wide && this.member.running ? DROPS : null)
        .onDrop((e: DragEvent) => {
          this.dropBeside(e);
        })
      }
    }
    .layoutWeight(1)
    .height('100%')
  }

  // ☰, which slides the sidebar in where it does not stand.
  @Builder
  menuButton() {
    Button({ type: ButtonType.Circle }) {
      this.round('☰')
    }
    .id('sidebar')
    .width(44)
    .height(44)
    .backgroundColor(Color.Transparent)
    .accessibilityText(t('menu'))
    .onClick(() => {
      this.drawer = true;
    })
  }

  @Builder
  sideTitle(title: string) {
    Text(title).fontSize(13).fontWeight(FontWeight.Medium).fontColor($r('app.color.secondary'))
      .padding({ left: 12, top: 16, bottom: 4 })
  }

  // A row of the sidebar; count -1 for none.
  @Builder
  sideRow(key: string, symbol: string, label: string, count: number) {
    Row({ space: 10 }) {
      Text(symbol).fontSize(17).width(24).textAlign(TextAlign.Center).fontColor($r('app.color.text'))
      Text(label).fontColor($r('app.color.text')).layoutWeight(1).maxLines(1).textOverflow({ overflow: TextOverflow.Ellipsis })
      if (count >= 0) {
        Text(`${count}`).fontSize(13).fontColor($r('app.color.secondary'))
      }
    }
    .id(`side.${key}`)
    .padding({ left: 12, right: 12, top: 10, bottom: 10 })
    .borderRadius(10)
    .width('100%')
    .backgroundColor(this.section === key ? $r('app.color.surface') : Color.Transparent)
    .accessibilityRole(AccessibilityRoleType.BUTTON)
    .onClick(() => {
      this.choose(key);
    })
  }

  // The sidebar: the devices' sections and the parts of Settings, with a short
  // line on the keys at its foot.
  @Builder
  sidebarContent() {
    Scroll() {
      Column({ space: 2 }) {
        Text(this.online()).fontSize(15).fontColor($r('app.color.text')).padding({ left: 12, top: 12 })
        this.sideTitle(t('main_devices'))
        this.sideRow('all', '▦', t('all_devices'), this.member.devices.length)
        ForEach(this.collections(), (c: Tile) => {
          this.sideRow(`c:${c.id}`, '\u{1F5C2}', c.name, c.devices.length)
        }, (c: Tile) => `${c.id}:${c.name}:${c.devices.length}:${this.section}`)
        this.sideTitle(t('settings_title'))
        ForEach(this.settingsRows(), (key: string) => {
          this.sideRow(key, '', settingsLabel(key), -1)
        }, (key: string) => `${key}:${this.section === key}`)
        Text(t('shortcuts_hint')).fontSize(11).fontColor($r('app.color.secondary')).padding({ left: 12, right: 12, top: 16 })
      }
      .padding({ left: 8, right: 8, bottom: 16 })
      .alignItems(HorizontalAlign.Start)
      .width('100%')
    }
    .align(Alignment.Top)
    .width('100%')
    .height('100%')
    .backgroundColor($r('app.color.background'))
  }

  // A part of Settings beside the sidebar.
  @Builder
  settingsPane() {
    Column() {
      Row() {
        if (!this.sidebar) {
          this.menuButton()
        }
        Text(this.sectionTitle()).fontSize(28).fontWeight(FontWeight.Bold).fontColor($r('app.color.text')).layoutWeight(1)
      }
      .padding({ left: 24, right: 12, top: 8 })
      .width('100%')
      Scroll() {
        Column() {
          SettingsBody({ part: this.section.substring(2) })
        }
        .padding(24)
        .width('100%')
      }
      .layoutWeight(1)
      .align(Alignment.Top)
    }
    .layoutWeight(1)
    .height('100%')
  }

  // The devices, or a part of Settings, and the chosen device's details beside.
  @Builder
  content() {
    Row() {
      if (this.wide && this.section.startsWith('s:')) {
        this.settingsPane()
      } else {
        this.home()
        if (this.wide && this.selected.length > 0) {
          Divider().vertical(true).color($r('app.color.grid'))
          DeviceDetail({
            deviceId: this.selected, close: () => {
              this.selected = '';
            }
          })
            .width(400)
            .height('100%')
        }
      }
    }
    .width('100%')
    .height('100%')
    .backgroundColor($r('app.color.background'))
  }

  // The width of the window changed: a big screen shows beside the devices what
  // a phone opens over them.
  resized(width: number): void {
    const wide = width >= WIDE_VP;
    this.sidebar = width >= SIDEBAR_VP;
    if (wide === this.wide) {
      return;
    }
    this.wide = wide;
    if (wide) {
      places.drop(Places.DEVICE);
      places.drop(Places.COLLECTION);
      places.drop(Places.SETTINGS);
    } else {
      this.selected = '';
      this.section = 'all';
      this.drawer = false;
    }
  }

  build() {
    Stack() {
      if (this.wide) {
        SideBarContainer(this.sidebar ? SideBarContainerType.Embed : SideBarContainerType.Overlay) {
          this.sidebarContent()
          this.content()
        }
        .showSideBar(this.sidebar || this.drawer)
        .showControlButton(false)
        .sideBarWidth(SIDEBAR_WIDTH)
        .minSideBarWidth(SIDEBAR_WIDTH)
        .maxSideBarWidth(SIDEBAR_WIDTH)
        .divider({ strokeWidth: 1, color: $r('app.color.grid') })
        .onChange((shown: boolean) => {
          if (!this.sidebar) {
            this.drawer = shown;
          }
        })
      } else {
        this.content()
      }
    }
    .id('home')
    .width('100%')
    .height('100%')
    .backgroundColor($r('app.color.background'))
    .focusable(true)
    .defaultFocus(true)
    .onKeyEvent((e: KeyEvent) => {
      this.handleKey(e);
    })
    .onAreaChange((_: Area, area: Area) => {
      this.resized(Number(area.width));
    })
  }
}
