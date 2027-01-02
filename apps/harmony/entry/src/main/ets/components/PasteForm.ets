// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The screen PS (docs/scenario.md): a text, pictures or files for the place
// where the person writes on a device, with Enter after it if asked
// (docs/design.md, "Remote paste").

import { common } from '@kit.AbilityKit';
import { picker } from '@kit.CoreFileKit';
import { photoAccessHelper } from '@kit.MediaLibraryKit';
import { cbb } from '../api/cbb';
import { Errors } from '../core/Errors';
import { can } from '../core/ScreenLogic';
import { PS } from '../core/Screens';
import { t } from '../core/Text';
import { clipboardText } from '../common/Clipboard';
import { entry } from '../model/Entry';
import { ErrorText } from './Common';
import { Hint, LogicButton, Look, Problem, Waiting, waits, waitText, WideButton } from './ScreenParts';

// The most that one paste takes of files.
const MOST: number = 100;

@ComponentV2
export struct SwitchRow {
  @Param @Require title: string = '';
  @Param @Require on: boolean = false;
  @Param able: boolean = true;
  @Param tag: string = '';
  @Event change: (on: boolean) => void = () => {};
  // As the switch stands. It goes back when the change did not happen: able
  // changes as one begins and ends.
  @Local shown: boolean = false;

  aboutToAppear(): void {
    this.shown = this.on;
  }

  @Monitor('on', 'able')
  again(): void {
    this.shown = this.on;
  }

  build() {
    Row({ space: 12 }) {
      Text(this.title).fontSize(16).fontColor($r('app.color.text')).layoutWeight(1)
      Toggle({ type: ToggleType.Switch, isOn: this.shown })
        .id(this.tag)
        .accessibilityText(this.title)
        .enabled(this.able)
        .selectedColor($r('app.color.accent'))
        .onChange((on: boolean) => {
          this.shown = on;
          // The system calls it too when the app turns the switch.
          if (on !== this.on) {
            this.change(on);
          }
        })
    }
    .constraintSize({ minHeight: 48 })
    .width('100%')
  }
}

@ComponentV2
export struct PasteForm {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  // The device's name until the screen has it.
  @Param device: string = '';
  @Param problem: string = '';
  // The app reads what the person chose, before the press.
  @Param busy: boolean = false;
  @Event paste: (what: cbb.api.v1.ScreenPress.IPaste) => void = () => {};
  @Event files: (uris: string[], enter: boolean) => void = () => {};
  @Local text: string = '';
  @Local enter: boolean = false;
  @Local secret: boolean = false;
  @Local unread: string = '';

  waiting(): boolean {
    return this.busy || (this.screen.wait ?? undefined) !== undefined;
  }

  name(): string {
    const said = this.screen.paste?.device?.name ?? '';
    return said.length > 0 ? said : this.device;
  }

  // Of the system's choices of files and of pictures, which need no right.
  async choose(pictures: boolean): Promise<void> {
    this.unread = '';
    const context = this.getUIContext().getHostContext() as common.Context;
    try {
      let uris: string[] = [];
      if (pictures) {
        uris = (await entry.errand(() => new photoAccessHelper.PhotoViewPicker().select({
          MIMEType: photoAccessHelper.PhotoViewMIMETypes.IMAGE_TYPE, maxSelectNumber: MOST
        }))).photoUris;
      } else {
        uris = await entry.errand(() => new picker.DocumentViewPicker(context).select({ maxSelectNumber: MOST }));
      }
      if (uris.length > 0) {
        this.files(uris, this.enter);
      }
    } catch (e) {
      this.unread = Errors.shown(Errors.unexpected(t('error_share_nothing'), e as Object));
    }
  }

  build() {
    Column({ space: 16 }) {
      TextArea({ placeholder: t('paste_text'), text: this.text })
        .id('PS.text')
        .constraintSize({ minHeight: 96 })
        .maxLines(10)
        .onChange((v: string) => {
          this.text = v;
        })
      // HarmonyOS lets an app read what was copied only through the system's
      // paste button: a tap puts it in the field.
      PasteButton({ icon: PasteIconStyle.LINES, text: PasteDescription.PASTE, buttonType: ButtonType.Capsule })
        .onClick(async (event: ClickEvent, result: PasteButtonOnClickResult) => {
          if (result === PasteButtonOnClickResult.SUCCESS) {
            this.text = await clipboardText();
          }
        })
      // Why the computer did not take it, right under the text, where the
      // keyboard does not hide it.
      if (this.unread.length > 0) {
        ErrorText({ text: this.unread })
      } else if (!this.waiting()) {
        Problem({ screen: PS.screen, text: this.problem })
      }
      LogicButton({
        screen: this.screen, name: PS.paste, label: t('paste'), look: Look.ACCENT, fits: !this.busy && this.text.length > 0, press: () => {
          this.paste({ text: this.text, secret: this.secret, enter: this.enter });
        }
      })
      if (this.waiting()) {
        Waiting({ text: waitText(waits(this.screen)), tag: 'PS.wait' })
      }
      Hint({ text: t('paste_on_body', this.name()) })
      SwitchRow({
        title: t('paste_enter'), on: this.enter, tag: 'PS.enter', change: (on: boolean) => {
          this.enter = on;
        }
      })
      SwitchRow({
        title: t('paste_secret'), on: this.secret, tag: 'PS.secret', change: (on: boolean) => {
          this.secret = on;
        }
      })
      Hint({ text: t('paste_note') })
      WideButton({
        label: t('paste_picture'), able: !this.waiting() && can(this.screen, PS.files), tag: 'PS.photo', press: () => {
          this.choose(true);
        }
      })
      WideButton({
        label: t('paste_files'), able: !this.waiting() && can(this.screen, PS.files), tag: PS.files, press: () => {
          this.choose(false);
        }
      })
      Hint({ text: t('picture_files_go') })
    }
    .width('100%')
  }
}
