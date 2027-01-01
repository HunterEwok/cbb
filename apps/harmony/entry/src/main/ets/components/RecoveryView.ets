// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The recovery key that a new group has or a move made, shown once
// (docs/apps.md, "Recovery key"). It first offers where to save it: "Write on
// a sheet" shows the sheet, its QR code and text, which prints or saves as a
// picture through the system's printing and save picker; "Write to YubiKey"
// asks the YubiKey's PIN, and the core seals the key into the card's first
// empty retired slot while the person holds it to the phone or has it plugged
// in (docs/protocol.md, "The recovery key on a YubiKey"). Both are allowed.
// Leaving without either asks first. Afterwards the phone has no copy.

import { common } from '@kit.AbilityKit';
import { print } from '@kit.BasicServicesKit';
import { fileIo, fileUri, picker } from '@kit.CoreFileKit';
import { image } from '@kit.ImageKit';
import { cbb } from '../api/cbb';
import { Errors } from '../core/Errors';
import { can } from '../core/ScreenLogic';
import { MV } from '../core/Screens';
import { t } from '../core/Text';
import { canReachCard } from '../common/YubiKey';
import { entry } from '../model/Entry';
import { ErrorText } from './Common';
import { QrView } from './QrView';
import { Asked, Hint, Look, OverPage, Problem, Question, Waiting, Waits, WideButton } from './ScreenParts';

// The sheet's component, which the picture is taken of.
const SHEET_ID: string = 'recoverySheet';

@ComponentV2
export struct RecoveryView {
  // The screen that it is part of, CR or MV.
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param @Require recovery: cbb.api.v1.ProcessState.IShowRecovery = {};
  @Param problem: string = '';
  // The group moves only once the key is kept; the person can leave it.
  @Param moves: boolean = false;
  // Writes the key to the YubiKey, and says whether it is there.
  @Param seal: (pin: string) => Promise<boolean> = () => Promise.resolve(false);
  // Goes on, with whether the person kept the key.
  @Param done: (kept: boolean) => Promise<void> = () => Promise.resolve();
  @Event cancel: () => void = () => {};
  @Local onSheet: boolean = false;
  @Local sheetSeen: boolean = false;
  @Local saved: boolean = false;
  @Local sealed: boolean = false;
  @Local busy: boolean = false;
  @Local failed: string = '';
  @Local pin: string = '';
  // What is asked: 'pin', 'done' or 'unsaved'; the last one stays as it goes.
  @Local asks: string = '';
  @Local asking: boolean = false;
  // The picture of the sheet in the app's temporary files, while it lives.
  private picture: string = '';
  private readonly made: string = new Date().toLocaleDateString(undefined, { dateStyle: 'long' });

  aboutToDisappear(): void {
    this.pin = '';
    this.dropPicture();
  }

  context(): common.UIAbilityContext {
    return this.getUIContext().getHostContext() as common.UIAbilityContext;
  }

  idle(): boolean {
    return !this.busy && !this.screen.wait;
  }

  dropPicture(): void {
    if (this.picture.length > 0) {
      try {
        fileIo.unlinkSync(this.picture);
      } catch (e) {
        Errors.log(`recovery: the sheet's picture stays: ${String(e)}`);
      }
      this.picture = '';
    }
  }

  // The sheet as a PNG: taken of its component on screen, written to the
  // app's temporary files for printing, and its bytes.
  async sheetPicture(): Promise<ArrayBuffer> {
    const pixels = await this.getUIContext().getComponentSnapshot().get(SHEET_ID);
    const png = await image.createImagePacker().packToData(pixels, { format: 'image/png', quality: 100 });
    this.dropPicture();
    const path = `${this.context().tempDir}/recovery-sheet.png`;
    const f = fileIo.openSync(path, fileIo.OpenMode.CREATE | fileIo.OpenMode.TRUNC | fileIo.OpenMode.WRITE_ONLY);
    try {
      fileIo.writeSync(f.fd, png);
    } finally {
      fileIo.closeSync(f);
    }
    this.picture = path;
    return png;
  }

  async printSheet(): Promise<void> {
    this.failed = '';
    try {
      await this.sheetPicture();
      await entry.errand(() => print.print([fileUri.getUriFromPath(this.picture)], this.context()));
      this.saved = true;
    } catch (e) {
      this.failed = Errors.shown(Errors.unexpected(t('recovery_print_failed'), e as Object));
    }
  }

  async saveSheet(): Promise<void> {
    this.failed = '';
    try {
      const png = await this.sheetPicture();
      const uris = await entry.errand(() => new picker.DocumentViewPicker(this.context()).save({
        newFileNames: [`${t('recovery_page_title')}.png`]
      }));
      if (uris.length === 0) {
        return;
      }
      const f = fileIo.openSync(uris[0], fileIo.OpenMode.WRITE_ONLY | fileIo.OpenMode.TRUNC);
      try {
        fileIo.writeSync(f.fd, png);
      } finally {
        fileIo.closeSync(f);
      }
      this.saved = true;
    } catch (e) {
      this.failed = Errors.shown(Errors.unexpected(t('error_save_files'), e as Object));
    } finally {
      this.dropPicture();
    }
  }

  async write(): Promise<void> {
    const pin = this.pin;
    this.pin = '';
    this.asking = false;
    if (!this.idle()) {
      return;
    }
    this.busy = true;
    try {
      if (await this.seal(pin)) {
        this.sealed = true;
      }
    } finally {
      this.busy = false;
    }
  }

  async close(kept: boolean): Promise<void> {
    this.asking = false;
    if (!this.idle()) {
      return;
    }
    this.busy = true;
    try {
      await this.done(kept);
    } finally {
      this.busy = false;
    }
  }

  // The person goes on, and is asked first unless the key is surely kept.
  leave(): void {
    if (!this.idle()) {
      return;
    }
    if (this.sealed || this.saved) {
      this.close(true);
      return;
    }
    this.ask(this.sheetSeen ? 'done' : 'unsaved');
  }

  ask(what: string): void {
    this.asks = what;
    this.asking = true;
  }

  question(): Question {
    const q = new Question();
    if (this.asks === 'pin') {
      q.title = t('yubikey_write');
      q.body = t('yubikey_open_body');
      q.yes = t('join_notice_go');
      q.danger = false;
      q.tag = `${this.screen.name}.seal`;
    } else if (this.asks === 'done') {
      q.title = t('recovery_done_title');
      q.body = t('recovery_done_body');
      q.yes = t('recovery_kept');
      q.no = t('back');
      q.danger = false;
      q.tag = `${this.screen.name}.kept`;
    } else {
      q.title = t('recovery_unsaved_title');
      q.body = t('recovery_unsaved_body');
      q.yes = t('recovery_leave_unsaved');
      q.no = t('back');
      q.tag = `${this.screen.name}.unsaved`;
    }
    return q;
  }

  @Builder
  asked() {
    Asked({
      question: this.question(), able: this.asks !== 'pin' || (this.pin.length >= 6 && this.pin.length <= 8),
      confirm: () => {
        if (this.asks === 'pin') {
          this.write();
        } else {
          this.close(this.asks === 'done');
        }
      },
      refuse: () => {
        this.pin = '';
        this.asking = false;
      }
    }) {
      if (this.asks === 'pin') {
        TextInput({ placeholder: t('yubikey_pin'), text: this.pin })
          .id(`${this.screen.name}.pin`)
          .type(InputType.Password)
          .maxLength(8)
          .onChange((v: string) => {
            this.pin = v;
          })
      }
    }
  }

  // The page on screen: black on white, as printed.
  @Builder
  sheet() {
    Column({ space: 12 }) {
      Text(t('recovery_page_title')).fontWeight(FontWeight.Bold).fontSize(20).fontColor('#000000')
      Text(t('recovery_made_2', this.made)).fontSize(14).fontColor('#000000')
      Column() {
        QrView({ modules: this.recovery.modules ?? [], side: 240 })
      }
      .accessibilityText(t('recovery_qr'))
      .alignItems(HorizontalAlign.Center)
      .width('100%')
      Text((this.recovery.text ?? []).join('\n'))
        .fontFamily('monospace')
        .fontSize(16)
        .fontWeight(FontWeight.Medium)
        .fontColor('#000000')
        .textAlign(TextAlign.Center)
        .width('100%')
      Text(t('recovery_page_keep')).fontSize(14).fontColor('#000000')
      Text(t('recovery_page_how')).fontSize(14).fontColor('#000000')
    }
    .id(SHEET_ID)
    .alignItems(HorizontalAlign.Start)
    .padding(20)
    .backgroundColor('#ffffff')
    .borderRadius(12)
    .width('100%')
  }

  @Builder
  choice() {
    if (this.moves && !this.sealed) {
      Text(t('groups_new_recovery')).fontSize(16).fontColor($r('app.color.text')).width('100%')
    }
    Hint({ text: t('recovery_save_body') })
    WideButton({
      label: t('recovery_write_sheet'), look: Look.ACCENT, tag: `${this.screen.name}.sheet`, press: () => {
        this.onSheet = true;
        this.sheetSeen = true;
      }
    })
    if (canReachCard()) {
      WideButton({
        label: t('yubikey_write'), look: Look.ACCENT, able: this.idle() && !this.sealed, tag: `${this.screen.name}.yubikey`, press: () => {
          this.ask('pin');
        }
      })
    }
    if (this.screen.wait) {
      Waits({ screen: this.screen })
    } else {
      Problem({ screen: this.screen.name ?? '', text: this.problem })
    }
    if (this.sealed) {
      Text(t('yubikey_sealed')).fontSize(16).fontColor($r('app.color.text')).width('100%')
    }
    WideButton({
      label: t('done'), able: this.idle(), tag: `${this.screen.name}.done`, press: () => {
        this.leave();
      }
    })
  }

  build() {
    Column() {
      OverPage({
        title: t('recovery_save_title'), leave: this.onSheet ? t('back') : this.moves ? t('cancel') : t('done'),
        tag: this.onSheet ? `${this.screen.name}.back` : this.moves ? MV.cancel : `${this.screen.name}.leave`,
        able: this.onSheet || (this.idle() && (!this.moves || can(this.screen, MV.cancel))),
        left: () => {
          if (this.onSheet) {
            this.onSheet = false;
          } else if (this.moves) {
            this.cancel();
          } else {
            this.leave();
          }
        }
      }) {
        if (this.onSheet) {
          Hint({ text: t('recovery_write_down') })
          this.sheet()
          WideButton({
            label: t('recovery_print'), look: Look.ACCENT, tag: `${this.screen.name}.print`, press: () => {
              this.printSheet();
            }
          })
          WideButton({
            label: t('recovery_save_file'), tag: `${this.screen.name}.file`, press: () => {
              this.saveSheet();
            }
          })
          Hint({ text: t('recovery_file_warning') })
          ErrorText({ text: this.failed })
        } else {
          this.choice()
        }
      }
    }
    .width('100%')
    .height('100%')
    .bindSheet(this.asking!!, this.asked(), { height: SheetSize.FIT_CONTENT, showClose: false, dragBar: false })
  }
}
