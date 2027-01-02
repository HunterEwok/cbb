// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Files that wait on this device to go to another one (docs/apps.md, "Files
// on phones and tablets"): Share and the pickers copy them here, each choice
// of the person in a folder of its own, and the app sends it from here. What
// was sent goes at once, and what nobody sent, after a day.

import { fileIo } from '@kit.CoreFileKit';
import { util } from '@kit.ArkTS';
import { cbb } from '../api/cbb';
import { buffer } from '../core/Engine';
import { Errors, Failure } from '../core/Errors';
import { OUTBOX } from '../core/Membership';
import { bytesOf, fitsPath, freeName } from '../core/FileNames';
import { Refusal } from '../core/ScreenLogic';
import { t } from '../core/Text';

// The largest copy, all its files together, as in the core.
export const MAX_SIZE: number = 1073741824;
// The most files of a copy, and the most bytes of all their paths.
export const MAX_PARTS: number = 10000;
const MAX_PATHS: number = 2 * 1024 * 1024;
// How long files wait to be sent, and how long the copying of some may take
// before it counts as broken off.
const KEPT_MS: number = 24 * 3600000;
const COPYING_MS: number = 3600000;
const CHUNK: number = 1024 * 1024;
// What a lot's folder says it holds.
const LIST: string = 'files';

function refusal(text: string, details: string): Refusal {
  return new Refusal(new Failure(t(text), details));
}

// A file of another app, as the system's picker or Share gives it.
export class Source {
  readonly uri: string;

  constructor(uri: string) {
    this.uri = uri;
  }

  name(): string {
    const last = this.uri.substring(this.uri.lastIndexOf('/') + 1);
    try {
      return decodeURIComponent(last);
    } catch (e) {
      return last;
    }
  }
}

// Whether uri is one that another app or the system hands over. This app
// reads a URI with its own rights, so a path, or a URI of this app itself,
// could name the app's own files (the group's, its settings) and send them to
// the group.
export function foreign(uri: string, own: string): boolean {
  const from = /^file:\/\/([^\/]+)\//.exec(uri);
  return from !== null && from[1] !== own;
}

// One choice of files, whole.
export class Lot {
  // Names the lot for as long as it is there.
  readonly id: string;
  readonly folder: string;
  readonly parts: cbb.api.v1.IMediaPart[];

  constructor(id: string, folder: string, parts: cbb.api.v1.IMediaPart[]) {
    this.id = id;
    this.folder = folder;
    this.parts = parts;
  }
}

export function removeFolder(dir: string): void {
  try {
    if (fileIo.accessSync(dir)) {
      fileIo.rmdirSync(dir);
    }
  } catch (e) {
    Errors.log(`files: ${dir} stays: ${String(e)}`);
  }
}

export class Outbox {
  // The outbox in the app's folder dir.
  static of(dir: string): string {
    return `${dir}/${OUTBOX}`;
  }

  private readonly dir: string;
  private readonly own: string;
  private readonly most: number;
  private readonly now: () => number;

  // own is the app's bundle name.
  constructor(dir: string, own: string, most: number = MAX_SIZE, now: () => number = () => Date.now()) {
    this.dir = dir;
    this.own = own;
    this.most = most;
    this.now = now;
  }

  private names(): string[] {
    return fileIo.accessSync(this.dir) ? fileIo.listFileSync(this.dir) : [];
  }

  // The lots that wait, the oldest first.
  lots(): Lot[] {
    const out: Lot[] = [];
    for (const name of this.names().filter((n: string) => !n.startsWith('.')).sort()) {
      const lot = this.read(name);
      if (lot !== undefined) {
        out.push(lot);
      }
    }
    return out;
  }

  private read(id: string): Lot | undefined {
    const folder = `${this.dir}/${id}`;
    try {
      const size = fileIo.statSync(`${folder}/${LIST}`).size;
      const bytes = new ArrayBuffer(size);
      const file = fileIo.openSync(`${folder}/${LIST}`, fileIo.OpenMode.READ_ONLY);
      try {
        fileIo.readSync(file.fd, bytes);
      } finally {
        fileIo.closeSync(file);
      }
      const files = cbb.api.v1.ScreenFiles.decode(new Uint8Array(bytes));
      for (const p of files.parts) {
        p.file = `${folder}/${p.file}`;
      }
      return new Lot(id, folder, files.parts);
    } catch (e) {
      Errors.log(`files: ${id} does not read: ${String(e)}`);
      return undefined;
    }
  }

  // Erases a lot: it was sent, or the person does not want to send it.
  remove(lot: Lot): void {
    removeFolder(lot.folder);
  }

  // Erases what waited too long, and what was never copied whole.
  clean(): void {
    for (const name of this.names()) {
      const copying = name.startsWith('.');
      const began = Number.parseInt(name.substring(copying ? 1 : 0), 10);
      const age = Number.isNaN(began) ? Number.MAX_VALUE : this.now() - began;
      // A time to come is of a clock that was wrong.
      if (age > (copying ? COPYING_MS : KEPT_MS) || age < -KEPT_MS) {
        removeFolder(`${this.dir}/${name}`);
      }
    }
  }

  // The name of a lot that is not there yet: by time, for their order and
  // their age.
  newId(): string {
    return `${String(this.now()).padStart(13, '0')}-${util.generateRandomUUID(false)}`;
  }

  // Copies the chosen files into the lot with this name, which waits here only
  // once it is whole: when one cannot be read, there is none, so that nobody
  // sends a part of what the person chose.
  async copy(id: string, sources: Source[]): Promise<Lot> {
    if (sources.length === 0) {
      throw refusal('there_files_send', 'no files');
    }
    if (sources.length > MAX_PARTS) {
      throw refusal('these_more_than', `${sources.length} files`);
    }
    const folder = `${this.dir}/.${id}`;
    try {
      fileIo.mkdirSync(folder, true);
      const taken: Set<string> = new Set();
      const parts: cbb.api.v1.IMediaPart[] = [];
      let size = 0;
      let paths = 0;
      for (const source of sources) {
        const path = freeName(source.name(), taken);
        paths += bytesOf(path);
        if (!fitsPath(path) || paths > MAX_PATHS) {
          throw refusal('names_files_folders', `a path of ${path.length} characters`);
        }
        const name = String(parts.length);
        const here = await this.copyOne(source, `${folder}/${name}`, size);
        size += here;
        parts.push({ path: path, size: here, file: name });
      }
      const list: Uint8Array = cbb.api.v1.ScreenFiles.encode({ lot: id, parts: parts }).finish();
      const file = fileIo.openSync(`${folder}/${LIST}`, fileIo.OpenMode.CREATE | fileIo.OpenMode.TRUNC | fileIo.OpenMode.WRITE_ONLY);
      try {
        fileIo.writeSync(file.fd, buffer(list));
      } finally {
        fileIo.closeSync(file);
      }
      fileIo.renameSync(folder, `${this.dir}/${id}`);
    } catch (e) {
      removeFolder(folder);
      throw e as Error;
    }
    const lot = this.read(id);
    if (lot === undefined) {
      throw new Error(`cannot read the files of ${id}`);
    }
    return lot;
  }

  // Copies in pieces, for large files, and returns how many bytes there were.
  private async copyOne(source: Source, to: string, before: number): Promise<number> {
    if (!foreign(source.uri, this.own)) {
      throw refusal('files_not_read', 'a file of this app itself');
    }
    let from: fileIo.File;
    try {
      from = fileIo.openSync(source.uri, fileIo.OpenMode.READ_ONLY);
    } catch (e) {
      throw refusal('files_not_read', String(e));
    }
    let here = 0;
    try {
      const out = fileIo.openSync(to, fileIo.OpenMode.CREATE | fileIo.OpenMode.TRUNC | fileIo.OpenMode.WRITE_ONLY);
      try {
        const chunk = new ArrayBuffer(CHUNK);
        while (true) {
          let n = 0;
          try {
            n = await fileIo.read(from.fd, chunk);
          } catch (e) {
            throw refusal('files_not_read', String(e));
          }
          if (n <= 0) {
            break;
          }
          here += n;
          if (before + here > this.most) {
            throw refusal('files_larger_than', `${before + here} bytes or more`);
          }
          await fileIo.write(out.fd, n === CHUNK ? chunk : chunk.slice(0, n));
        }
      } finally {
        fileIo.closeSync(out);
      }
    } finally {
      fileIo.closeSync(from);
    }
    return here;
  }
}
