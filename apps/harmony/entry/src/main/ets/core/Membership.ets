// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone's place in its group, as the engine says it, kept in member.json
// in the app's files, readable by the app alone. The engine keeps the group
// itself.

import { fileIo } from '@kit.CoreFileKit';
import { Failure } from './Errors';

const FILE_VERSION: number = 2;
const SAVE_FAILED: string = 'The phone could not save the group.';

// What member.json keeps: the device ID, whether this phone holds the
// group's root, the group's ID in hex and whether this phone is an admin. A
// file of version 1 is of CBB 0.6 or before it, whose groups are gone.
export interface Joined {
  device: string;
  root?: boolean;
  group: string;
  admin?: boolean;
}

interface Stored {
  v: number;
  member: Joined;
}

// The app's own files of the group, member.json last: a leave cut short
// still shows the group and can be done again. received holds the group's
// last images or files (Member.take), share-queue what the Share menu left
// to send (ShareQueue), the outbox the files that go to one device.
export const OUTBOX: string = 'outbox';
const APP_FILES: string[] = ['received', 'share-queue', OUTBOX, 'member.json'];

// What a group of CBB 0.6 or before it kept besides.
const OLD_FILES: string[] = ['seal.key', 'server-keys.txt'];

// Every file and folder of the app that a leave deletes, in its order. The
// engine deletes its own.
export function leaveFiles(): string[] {
  return APP_FILES.slice();
}

export class Membership {
  member: Joined;

  constructor(member: Joined) {
    this.member = member;
  }

  isRoot(): boolean {
    return this.member.root === true;
  }

  // An admin: the group's root, or a phone the records make an admin.
  isAdmin(): boolean {
    return this.isRoot() || this.member.admin === true;
  }

  // The first eight bytes of the group ID in hex, as the other apps name
  // the group in the log.
  groupTag(): string {
    return this.member.group.substring(0, 16);
  }

  // Saves member.json, written whole: the engine keeps the group itself.
  save(dir: string): Failure | undefined {
    const member: Joined = {
      device: this.member.device,
      root: this.member.root,
      group: this.member.group,
      admin: this.member.admin
    };
    const stored: Stored = { v: FILE_VERSION, member: member };
    return writeFile(dir, 'member.json', JSON.stringify(stored));
  }

  // A copy, for a change that is kept only once it is saved.
  copy(): Membership {
    const j: Joined = {
      device: this.member.device,
      root: this.member.root,
      group: this.member.group,
      admin: this.member.admin
    };
    return new Membership(j);
  }

  // A group that this phone made or joined, as the device device.
  static of(device: string, group: string, root: boolean): Membership {
    return new Membership({ device: device, root: root, group: group });
  }

  // Deletes the app's files of a group of CBB 0.6 or before it, which the
  // engine erases too; true when there was one.
  static eraseOld(dir: string): boolean | Failure {
    const path = `${dir}/member.json`;
    try {
      if (!fileIo.accessSync(path) || (JSON.parse(fileIo.readTextSync(path)) as Stored).v !== 1) {
        return false;
      }
    } catch (e) {
      // load says what is wrong with it.
      return false;
    }
    return Membership.remove(dir, OLD_FILES) ?? true;
  }

  static load(dir: string): Membership | Failure | undefined {
    const path = `${dir}/member.json`;
    if (!fileIo.accessSync(path)) {
      return undefined;
    }
    try {
      const stored = JSON.parse(fileIo.readTextSync(path)) as Stored;
      if (stored.v === 1) {
        return undefined;
      }
      if (stored.v !== FILE_VERSION || stored.member === undefined || stored.member.device === undefined) {
        return new Failure('The phone could not read its group.', `membership: member.json is version ${stored.v}`);
      }
      return new Membership(stored.member);
    } catch (e) {
      return new Failure('The phone could not read its group.', `membership: member.json: ${String(e)}`);
    }
  }

  // Leaves the group on this phone: deletes the app's files of it.
  static remove(dir: string, besides: string[] = []): Failure | undefined {
    try {
      for (const name of besides.concat(leaveFiles())) {
        const path = `${dir}/${name}`;
        if (!fileIo.accessSync(path)) {
          continue;
        }
        if (fileIo.statSync(path).isDirectory()) {
          fileIo.rmdirSync(path);
        } else {
          fileIo.unlinkSync(path);
        }
      }
      return undefined;
    } catch (e) {
      return new Failure('The phone could not leave the group.', `membership: ${String(e)}`);
    }
  }
}

// Writes the file whole or not at all: to a temporary name, then renamed.
function writeFile(dir: string, name: string, text: string | ArrayBuffer): Failure | undefined {
  const tmp = `${dir}/${name}.tmp`;
  try {
    const f = fileIo.openSync(tmp, fileIo.OpenMode.CREATE | fileIo.OpenMode.TRUNC | fileIo.OpenMode.WRITE_ONLY);
    fileIo.writeSync(f.fd, text);
    fileIo.fsyncSync(f.fd);
    fileIo.closeSync(f);
    fileIo.renameSync(tmp, `${dir}/${name}`);
    return undefined;
  } catch (e) {
    return new Failure(SAVE_FAILED, `membership: ${name}: ${String(e)}`);
  }
}
