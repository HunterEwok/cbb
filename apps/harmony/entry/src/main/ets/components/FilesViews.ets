// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The screens of files FL and SF (docs/scenario.md).

import { image } from '@kit.ImageKit';
import { media } from '@kit.MediaKit';
import { fileIo } from '@kit.CoreFileKit';
import { cbb } from '../api/cbb';
import { hex } from '../core/Engine';
import { Errors } from '../core/Errors';
import { can, has } from '../core/ScreenLogic';
import { FL, SF } from '../core/Screens';
import { t } from '../core/Text';
import { mediaOf } from '../core/FileNames';
import { ErrorText } from './Common';
import { Asked, Card, EngineAway, Hint, LogicButton, Look, Press, Problem, Question, sizeText, Waiting, waits, waitText } from './ScreenParts';

// Of thousands the first few are enough for one line.
const NAMES: number = 5;
const PICTURE: number = 44;

function sumKey(s: cbb.api.v1.FilesScreen.ISum | null | undefined): string {
  return `${(s?.names ?? []).join('/')}:${s?.files}:${s?.size}`;
}

// What a person reads of some files: their names, how many and how large.
@ComponentV2
export struct FilesSum {
  @Param @Require sum: cbb.api.v1.FilesScreen.ISum = {};

  build() {
    Column() {
      Text((this.sum.names ?? []).slice(0, NAMES).join(', '))
        .fontSize(14).fontColor($r('app.color.secondary')).maxLines(1).textOverflow({ overflow: TextOverflow.Ellipsis }).width('100%')
      Hint({ text: `${t('files_count', this.sum.files ?? 0)} · ${sizeText(Number(this.sum.size ?? 0))}` })
    }
    .width('100%')
  }
}

@ComponentV2
struct Came {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param @Require files: cbb.api.v1.FilesScreen.ICame = {};
  @Event open: () => void = () => {};

  build() {
    Button({ type: ButtonType.Normal, buttonStyle: ButtonStyleMode.NORMAL }) {
      Row({ space: 16 }) {
        Text('📥').fontSize(18)
        Column() {
          Text(t('files', this.files.origin?.name ?? '')).fontSize(16).fontWeight(FontWeight.Medium).fontColor($r('app.color.text')).width('100%')
          FilesSum({ sum: this.files.sum ?? {} })
        }
        .layoutWeight(1)
        if (!can(this.screen, FL.open) && waits(this.screen) === cbb.api.v1.Screen.Wait.What.MOMENT) {
          LoadingProgress().width(20).height(20).color($r('app.color.accent'))
        }
        Text('›').fontSize(18).fontColor($r('app.color.secondary'))
      }
      .width('100%')
    }
    .id(FL.open)
    .enabled(can(this.screen, FL.open))
    .padding(16)
    .borderRadius(14)
    .backgroundColor($r('app.color.surface'))
    .width('100%')
    .onClick(() => {
      this.open();
    })
  }
}

@ComponentV2
struct Moving {
  @Param @Require title: string = '';
  @Param sum: cbb.api.v1.FilesScreen.ISum | undefined = undefined;
  @Param @Require done: number = 0;
  @Param @Require total: number = 0;

  here(): number {
    return Math.min(this.done, this.total);
  }

  build() {
    Card({ tag: 'FL8' }) {
      Text(this.title).fontSize(16).fontWeight(FontWeight.Medium).fontColor($r('app.color.text')).width('100%')
      if (this.sum !== undefined) {
        FilesSum({ sum: this.sum })
      }
      if (this.total > 0) {
        Progress({ value: this.here(), total: this.total, type: ProgressType.Linear }).color($r('app.color.accent')).width('100%')
        Hint({ text: t('of', sizeText(this.here()), sizeText(this.total)) })
      } else {
        // The first bytes are not there yet.
        LoadingProgress().width(24).height(24).color($r('app.color.accent'))
      }
    }
  }
}

@ComponentV2
struct Failed {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param @Require going: cbb.api.v1.FilesScreen.IGoing = {};
  @Param @Require why: string = '';
  @Event press: Press = () => {};

  build() {
    Card() {
      Text(t('sent_2', this.going.device?.name ?? '')).fontSize(16).fontWeight(FontWeight.Medium).fontColor($r('app.color.text')).width('100%')
      FilesSum({ sum: this.going.sum ?? {} })
      Column() {
        ErrorText({ text: this.why })
      }
      .id('FL9.problem')
      .width('100%')
      LogicButton({
        screen: this.screen, name: FL.sendAgain, label: t('send_again'), press: () => {
          this.press(FL.sendAgain, { going: this.going.number });
        }
      })
      LogicButton({
        screen: this.screen, name: FL.drop, label: t('do_send'), look: Look.DANGER, press: () => {
          this.press(FL.drop, { going: this.going.number });
        }
      })
    }
  }
}

// The cards of the screen FL: the files that came for the person, those on
// their way, and those that did not go. They stand over the devices, each
// only while there is something to say.
@ComponentV2
export struct FilesCards {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param problem: string = '';
  // Says why the device with this name did not get files.
  @Param why: (e: cbb.api.v1.IError, device: string) => string = () => '';
  // Opens the files with this ID (FL1).
  @Event open: (id: Uint8Array) => void = () => {};
  @Event press: Press = () => {};

  at(): cbb.api.v1.IFilesScreen {
    return this.screen.files ?? {};
  }

  build() {
    Column({ space: 12 }) {
      if (!this.at().opened) {
        Problem({ screen: FL.screen, text: this.problem })
      }
      ForEach(this.at().came ?? [], (f: cbb.api.v1.FilesScreen.ICame) => {
        Came({
          screen: this.screen, files: f, open: () => {
            this.open(f.id ?? new Uint8Array(0));
          }
        })
      }, (f: cbb.api.v1.FilesScreen.ICame) => `${hex(f.id)}:${f.origin?.name}:${sumKey(f.sum)}`)
      ForEach(this.at().coming ?? [], (m: cbb.api.v1.IFilesMoving) => {
        Moving({ title: t('way', m.device?.name ?? ''), done: Number(m.done ?? 0), total: Number(m.total ?? 0) })
      }, (m: cbb.api.v1.IFilesMoving) => JSON.stringify(m))
      ForEach(this.at().going ?? [], (g: cbb.api.v1.FilesScreen.IGoing) => {
        if (g.problem) {
          Failed({
            screen: this.screen, going: g, why: this.why(g.problem, g.device?.name ?? ''), press: (name: string, given?: cbb.api.v1.IScreenPress) => {
              this.press(name, given);
            }
          })
        } else {
          Moving({ title: t('way_2', g.device?.name ?? ''), sum: g.sum ?? undefined, done: Number(g.done ?? 0), total: Number(g.total ?? 0) })
        }
      }, (g: cbb.api.v1.FilesScreen.IGoing) => JSON.stringify(g))
    }
    .width('100%')
  }
}

// A small picture of an image or a video, as the system draws it; a sheet of
// paper for any other file.
async function pictureOf(path: string): Promise<image.PixelMap | undefined> {
  const kind = mediaOf(path);
  const size: image.Size = { width: PICTURE * 3, height: PICTURE * 3 };
  if (kind === 'image') {
    const source = image.createImageSource(path);
    try {
      return await source.createPixelMap({ desiredSize: size });
    } finally {
      source.release();
    }
  }
  if (kind === 'video') {
    const file = fileIo.openSync(path, fileIo.OpenMode.READ_ONLY);
    const frames = await media.createAVImageGenerator();
    try {
      frames.fdSrc = { fd: file.fd };
      return await frames.fetchFrameByTime(0, media.AVImageQueryOptions.AV_IMAGE_QUERY_CLOSEST_SYNC, size);
    } finally {
      await frames.release();
      fileIo.closeSync(file);
    }
  }
  return undefined;
}

@ComponentV2
struct FileRow {
  @Param @Require part: cbb.api.v1.IMediaPart = {};
  @Local picture: image.PixelMap | undefined = undefined;

  aboutToAppear(): void {
    pictureOf(this.part.file ?? '').then((p: image.PixelMap | undefined) => {
      this.picture = p;
    }).catch((e: Object) => {
      Errors.log(`no picture of a file: ${String(e)}`);
    });
  }

  build() {
    Row({ space: 16 }) {
      if (this.picture !== undefined) {
        Image(this.picture).width(PICTURE).height(PICTURE).objectFit(ImageFit.Cover).borderRadius(6)
      } else {
        Text('📄').fontSize(24).width(PICTURE).textAlign(TextAlign.Center)
      }
      Column() {
        Text(this.part.path ?? '').fontSize(16).fontColor($r('app.color.text')).maxLines(2).textOverflow({ overflow: TextOverflow.Ellipsis }).width('100%')
        Hint({ text: sizeText(Number(this.part.size ?? 0)) })
      }
      .layoutWeight(1)
    }
    .accessibilityGroup(true)
    .width('100%')
  }
}

// Files that are open (FL1): what they are, and the ways to have them. The
// app saves and shares them, and hands a press of those on only once they are
// there.
@ComponentV2
export struct OpenedFilesView {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param problem: string = '';
  @Param busy: boolean = false;
  @Event press: (button: string) => void = () => {};
  @Local deletes: boolean = false;

  parts(): cbb.api.v1.IMediaPart[] {
    return (this.screen.files?.opened?.parts ?? []).filter((p: cbb.api.v1.IMediaPart) => p.dir !== true);
  }

  question(): Question {
    const q = new Question();
    q.title = t('delete_these_files');
    q.body = t('they_go_device');
    q.yes = t('delete');
    q.tag = 'FL7.yes';
    return q;
  }

  @Builder
  asked() {
    Asked({
      question: this.question(),
      confirm: () => {
        this.deletes = false;
        this.press(FL.delete);
      },
      refuse: () => {
        this.deletes = false;
      }
    })
  }

  @Builder
  way(name: string, label: string, look: Look) {
    if (has(this.screen, name)) {
      LogicButton({
        screen: this.screen, name: name, label: label, look: look, fits: !this.busy, press: () => {
          if (name === FL.delete) {
            this.deletes = true;
          } else {
            this.press(name);
          }
        }
      })
    }
  }

  build() {
    Column({ space: 16 }) {
      this.way(FL.saved, t('save_downloads'), Look.ACCENT)
      this.way(FL.photos, t('save_gallery'), Look.QUIET)
      this.way(FL.share, t('invite_share'), Look.QUIET)
      this.way(FL.delete, t('delete'), Look.DANGER)
      if (this.busy) {
        Waiting({ text: waitText(cbb.api.v1.Screen.Wait.What.MOMENT), tag: 'FL.wait' })
      }
      Problem({ screen: FL.screen, text: this.problem })
      Hint({ text: t('cbb_keeps_them') })
      Card() {
        ForEach(this.parts(), (p: cbb.api.v1.IMediaPart) => {
          FileRow({ part: p })
        }, (p: cbb.api.v1.IMediaPart) => `${p.file}:${p.path}:${p.size}`)
      }
    }
    .width('100%')
    .bindSheet(this.deletes!!, this.asked(), { height: SheetSize.FIT_CONTENT, showClose: false, dragBar: false })
  }
}

// SF: the device for files that another app shared.
@ComponentV2
export struct SendFilesView {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Event press: Press = () => {};

  why(r: cbb.api.v1.SendScreen.IRow): string {
    return r.why === 'offline' ? t('offline') : r.why === 'waiting' ? t('busy_2') : '';
  }

  able(r: cbb.api.v1.SendScreen.IRow): boolean {
    return r.can === true && can(this.screen, SF.device);
  }

  build() {
    Column({ space: 16 }) {
      Card() {
        FilesSum({ sum: this.screen.send?.sum ?? {} })
      }
      if (this.screen.send?.step === cbb.api.v1.SendScreen.Step.CHOOSE) {
        Card({ title: t('which_device_gets') }) {
          ForEach(this.screen.send?.devices ?? [], (r: cbb.api.v1.SendScreen.IRow) => {
            Button({ type: ButtonType.Normal, buttonStyle: ButtonStyleMode.TEXTUAL }) {
              Row({ space: 12 }) {
                Text(r.device?.name ?? '').fontSize(16).fontColor($r('app.color.text')).layoutWeight(1)
                Text(this.why(r)).fontSize(14).fontColor($r('app.color.secondary'))
              }
              .width('100%')
            }
            .id(SF.device)
            .enabled(this.able(r))
            .opacity(this.able(r) ? 1 : 0.5)
            .constraintSize({ minHeight: 48 })
            .width('100%')
            .onClick(() => {
              this.press(SF.device, { device: { device: r.device?.id } });
            })
          }, (r: cbb.api.v1.SendScreen.IRow) => JSON.stringify(r))
          if ((this.screen.send?.devices ?? []).length === 0) {
            Hint({ text: t('device_group_takes') })
          }
        }
      }
      EngineAway({ screen: this.screen })
    }
    .width('100%')
  }
}
