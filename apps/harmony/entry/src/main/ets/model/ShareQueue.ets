// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// One send from the Share menu (docs/apps.md, "HarmonyOS"), as the iPhone's
// share extension does it: the extension keeps the text, or the images or
// files, in the app's files, and the app's engine sends them the next time
// the app runs. The extension runs no engine of its own, since two engines
// with one device key would fight over the group's state.

import { fileIo } from '@kit.CoreFileKit';
import { Errors, Failure } from '../core/Errors';
import { Membership } from '../core/Membership';
import { t } from '../core/Text';
import { Shared } from '../common/Share';
import { MAX_SEND_BYTES } from './Member';

const QUEUE: string = 'share-queue';
// What an item keeps beside its files, written last: an item without it
// was cut short and goes.
const ITEM: string = 'item.json';

interface Kept {
  text: string;
  secret?: boolean;
  files: string[];
  types: string[];
}

// A share that waits for the app: its folder, its text, its files' paths
// and their types.
export class QueuedShare {
  dir: string = '';
  shared: Shared = new Shared();
}

function removeDir(dir: string): void {
  try {
    if (fileIo.accessSync(dir)) {
      fileIo.rmdirSync(dir);
    }
  } catch (e) {
    Errors.log(`share: removing ${dir}: ${String(e)}`);
  }
}

// Keeps what was shared for the app of the folder filesDir; undefined once
// it is kept, else the failure to show.
export function queueShared(filesDir: string, s: Shared): Failure | undefined {
  const m = Membership.load(filesDir);
  if (m === undefined) {
    return new Failure(t('share_no_group'), 'share: no member.json');
  }
  if (m instanceof Failure) {
    return m;
  }
  if (m.isBefore06()) {
    return new Failure(t('before06_title'), 'share: a group from before 0.6');
  }
  if (s.files.length === 0 && s.text.trim().length === 0) {
    return new Failure(t('error_share_nothing'), 'share: no text');
  }
  let total = 0;
  for (const f of s.files) {
    try {
      total += fileIo.statSync(f).size;
    } catch (e) {
      Errors.log(`share: ${f}: ${String(e)}`);
    }
  }
  if (total > MAX_SEND_BYTES) {
    return new Failure(t('error_share_too_large'), `share: ${total} bytes`);
  }
  const dir = `${filesDir}/${QUEUE}/${Date.now()}-${Math.floor(Math.random() * 1000000)}`;
  const kept: Kept = { text: s.text, secret: s.secret, files: [], types: [] };
  try {
    fileIo.mkdirSync(dir, true);
    for (let i = 0; i < s.files.length; i++) {
      const name = s.files[i].substring(s.files[i].lastIndexOf('/') + 1);
      fileIo.moveFileSync(s.files[i], `${dir}/${name}`);
      kept.files.push(name);
      kept.types.push(s.types[i]);
    }
    const f = fileIo.openSync(`${dir}/${ITEM}`, fileIo.OpenMode.CREATE | fileIo.OpenMode.WRITE_ONLY | fileIo.OpenMode.TRUNC);
    fileIo.writeSync(f.fd, JSON.stringify(kept));
    fileIo.closeSync(f);
  } catch (e) {
    removeDir(dir);
    return Errors.unexpected(t('share_failed'), e as Object);
  }
  Errors.log(`share: kept ${kept.text.length > 0 ? 'a text' : ''} ${kept.files.length} files for the app`);
  return undefined;
}

// The shares that wait in the app's folder filesDir, oldest first; one cut
// short goes.
export function queuedShares(filesDir: string): QueuedShare[] {
  const root = `${filesDir}/${QUEUE}`;
  const out: QueuedShare[] = [];
  let names: string[] = [];
  try {
    if (!fileIo.accessSync(root)) {
      return out;
    }
    names = fileIo.listFileSync(root).sort();
  } catch (e) {
    Errors.log(`share: the queue: ${String(e)}`);
    return out;
  }
  for (const name of names) {
    const dir = `${root}/${name}`;
    try {
      if (!fileIo.accessSync(`${dir}/${ITEM}`)) {
        removeDir(dir);
        continue;
      }
      const kept = JSON.parse(fileIo.readTextSync(`${dir}/${ITEM}`)) as Kept;
      const q = new QueuedShare();
      q.dir = dir;
      q.shared.text = kept.text ?? '';
      q.shared.secret = kept.secret === true;
      q.shared.files = (kept.files ?? []).map((f: string) => `${dir}/${f}`);
      q.shared.types = kept.types ?? [];
      out.push(q);
    } catch (e) {
      Errors.log(`share: ${name} does not read, it goes: ${String(e)}`);
      removeDir(dir);
    }
  }
  return out;
}

// A share that went.
export function dropShare(q: QueuedShare): void {
  removeDir(q.dir);
}
