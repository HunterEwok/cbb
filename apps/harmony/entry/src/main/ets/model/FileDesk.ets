// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What the screens FL and SF need of the phone (docs/apps.md, "Files on
// phones and tablets"): the files that are open, in a folder that closes with
// them, and the copies in the outbox, which go once no screen has them. What
// may be done and when is the shared logic's (docs/screens.md).

import { fileIo } from '@kit.CoreFileKit';
import { util } from '@kit.ArkTS';
import { cbb } from '../api/cbb';
import { hex, unhex } from '../core/Engine';
import { Errors, Failure } from '../core/Errors';
import { can, Refusal } from '../core/ScreenLogic';
import { FL, SF } from '../core/Screens';
import { t } from '../core/Text';
import { Lot, Outbox, removeFolder, Source } from './Outbox';
import { ScreenStore } from './ScreenStore';

// Files that the person opened, for as long as they look at them. The engine
// keeps them sealed; here they lie open until they close or the app starts
// again.
export class OpenedFiles {
  // Where the engine puts them (clip.media): a folder that is not there yet.
  readonly into: string;
  // What the engine opened, each with the file it is in.
  parts: cbb.api.v1.IMediaPart[] = [];
  private readonly folder: string;

  constructor(root: string) {
    this.folder = `${root}/${util.generateRandomUUID(false)}`;
    fileIo.mkdirSync(this.folder, true);
    this.into = `${this.folder}/files`;
  }

  // The files among them that lie in into, and only these.
  files(): cbb.api.v1.IMediaPart[] {
    return this.parts.filter((p: cbb.api.v1.IMediaPart) => p.dir !== true && (p.file ?? '').startsWith(`${this.into}/`) &&
      !(p.file ?? '').split('/').includes('..'));
  }

  close(): void {
    removeFolder(this.folder);
  }
}

@ObservedV2
export class FileDesk {
  @Trace opened: OpenedFiles | undefined = undefined;
  // How many choices of files are being copied into the outbox now.
  @Trace copying: number = 0;

  // Tells the person that the files did not open, for lack of a place.
  failed: (why: Failure) => void = () => {};
  // Runs when the files that wait here are others, with their IDs in hex.
  waits: (ids: string[]) => void = () => {};

  private readonly screens: ScreenStore;
  private readonly outbox: Outbox;
  // Where files lie open.
  private readonly root: string;
  // The files whose notification was pressed before the list of what waits was
  // there.
  private pressed: string = '';
  // The lots that a screen has or had, by their names.
  private handed: Map<string, Lot> = new Map();
  // The lots that the app makes itself, until a screen has them.
  private own: Set<string> = new Set();
  private waiting: string = '';
  private cleaned: boolean = false;

  constructor(screens: ScreenStore, outbox: Outbox, root: string) {
    this.screens = screens;
    this.outbox = outbox;
    this.root = root;
  }

  // The app is in front: FL is open from now on, and the files that another
  // app shared meanwhile ask for their device.
  async start(inGroup: boolean): Promise<void> {
    if (!this.cleaned) {
      this.cleaned = true;
      // What the app left open or unsent when it ended before.
      removeFolder(this.root);
      this.outbox.clean();
    }
    const files = this.screens.get(FL.screen);
    // One that got no list asks again. What is on its way stays.
    const failed = (files?.problem ?? undefined) !== undefined && (files?.files?.going ?? []).length === 0 && this.opened === undefined;
    if ((files === undefined || failed) && !this.screens.opens(FL.screen)) {
      await this.screens.open({ screen: FL.screen });
    }
    if (inGroup) {
      await this.offer();
    }
  }

  // Asks for the device of the next files that another app shared (SF1).
  private async offer(): Promise<void> {
    if (this.screens.get(SF.screen) !== undefined || this.screens.opens(SF.screen)) {
      return;
    }
    const lot = this.outbox.lots().find((l: Lot) => !this.handed.has(l.id) && !this.own.has(l.id));
    if (lot === undefined) {
      return;
    }
    this.handed.set(lot.id, lot);
    await this.screens.open({ screen: SF.screen, files: { lot: lot.id, parts: lot.parts } });
  }

  // The person leaves SF, and the files that go nowhere go (SF3).
  async leave(): Promise<void> {
    await this.screens.close(SF.screen);
    this.sweep();
    await this.offer();
  }

  // Sends these files to the device with this ID in hex (FL10), and returns
  // once they are copied. Throws when they cannot be read: then nothing goes.
  async send(to: string, sources: Source[]): Promise<void> {
    if (!can(this.screens.get(FL.screen), FL.send)) {
      throw new Refusal(new Failure(t('cbb_does_not_answer'), `${FL.send} cannot be pressed`));
    }
    const lot = await this.copy(sources);
    // At once, before another change of FL finds that no screen has it.
    this.handed.set(lot.id, lot);
    this.own.delete(lot.id);
    this.screens.press(FL.send, FL.screen, { files: { lot: lot.id, parts: lot.parts, device: unhex(to) } }).then(() => this.sweep());
  }

  // The chosen files, whole; the caller removes the lot.
  async copy(sources: Source[]): Promise<Lot> {
    const id = this.outbox.newId();
    this.own.add(id);
    this.copying++;
    try {
      return await this.outbox.copy(id, sources);
    } catch (e) {
      this.own.delete(id);
      throw e as Error;
    } finally {
      this.copying--;
    }
  }

  remove(lot: Lot): void {
    this.own.delete(lot.id);
    this.outbox.remove(lot);
  }

  // A press on the notification about files, which may come before FL knows
  // them.
  async press(id: string): Promise<void> {
    this.pressed = id;
    await this.openPressed();
  }

  private async openPressed(): Promise<void> {
    const files = this.screens.get(FL.screen);
    if (this.pressed.length === 0 || !can(files, FL.open) ||
      !(files?.files?.came ?? []).some((f: cbb.api.v1.FilesScreen.ICame) => hex(f.id) === this.pressed)) {
      return;
    }
    const id = this.pressed;
    this.pressed = '';
    await this.open(unhex(id));
  }

  // Opens files that wait (FL1).
  async open(id: Uint8Array): Promise<void> {
    if (this.opened !== undefined) {
      return;
    }
    let folder: OpenedFiles;
    try {
      folder = new OpenedFiles(this.root);
    } catch (e) {
      this.failed(Errors.unexpected(t('files_not_opened'), e as Object));
      return;
    }
    await this.screens.press(FL.open, FL.screen, { media: { copy: id, into: folder.into } });
    const now = this.screens.get(FL.screen)?.files?.opened;
    if (!now || hex(now.id) !== hex(id)) {
      folder.close();
      return;
    }
    folder.parts = now.parts ?? [];
    this.opened = folder;
  }

  // The person is done with the open files, by this button of FL.
  async done(button: string): Promise<void> {
    await this.screens.press(button, FL.screen);
  }

  // A screen changed.
  changed(screen: cbb.api.v1.Screen): void {
    if (screen.name === SF.screen && screen.send?.step === cbb.api.v1.SendScreen.Step.GOES) {
      // FL shows them from now on.
      this.leave();
    }
    if (screen.name !== FL.screen) {
      return;
    }
    if (!screen.files?.opened) {
      this.shut();
    }
    this.sweep();
    const now = (screen.files?.came ?? []).map((f: cbb.api.v1.FilesScreen.ICame) => hex(f.id));
    if (Number(screen.version) > 1 && now.join() !== this.waiting) {
      this.waiting = now.join();
      this.waits(now);
    }
    if (this.pressed.length > 0) {
      this.openPressed();
    }
  }

  // A defect of the logic closed the screens. The files stay in the outbox,
  // and the app asks about them again.
  broke(): void {
    this.shut();
    this.handed.clear();
  }

  private shut(): void {
    const folder = this.opened;
    this.opened = undefined;
    folder?.close();
  }

  // Erases the lots that no screen has any more.
  private sweep(): void {
    const kept = (this.screens.get(FL.screen)?.files?.going ?? []).map((g: cbb.api.v1.FilesScreen.IGoing) => g.lot ?? '');
    kept.push(this.screens.get(SF.screen)?.send?.lot ?? '');
    for (const id of Array.from(this.handed.keys())) {
      if (!kept.includes(id)) {
        const lot = this.handed.get(id);
        this.handed.delete(id);
        if (lot !== undefined) {
          this.outbox.remove(lot);
        }
      }
    }
  }
}
