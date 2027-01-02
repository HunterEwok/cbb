// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// One send from the Share menu (docs/apps.md, "HarmonyOS"), as the iPhone's
// share extension does it: the extension keeps the text in the app's files, and
// the app's engine sends it the next time the app runs. Images and files wait
// in the outbox (Outbox.ets), and the app asks which device gets them. The
// extension runs no engine of its own, since two engines with one device key
// would fight over the group's state.

import { fileIo } from '@kit.CoreFileKit';
import { Errors, Failure } from '../core/Errors';
import { Membership } from '../core/Membership';
import { t } from '../core/Text';
import { Shared } from '../common/Share';

const QUEUE: string = 'share-queue';
// What an item keeps, written last: an item without it was cut short and
// goes.
const ITEM: string = 'item.json';

interface Kept {
  text: string;
  secret?: boolean;
}

// A share that waits for the app: its folder and its text.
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

// Why the app of the folder filesDir takes nothing now; undefined when it does.
export function notShared(filesDir: string): Failure | undefined {
  const m = Membership.load(filesDir);
  if (m === undefined) {
    return new Failure(t('share_no_group'), 'share: no member.json');
  }
  return m instanceof Failure ? m : undefined;
}

// Keeps the shared text for the app of the folder filesDir; undefined once
// it is kept, else the failure to show.
export function queueShared(filesDir: string, s: Shared): Failure | undefined {
  const not = notShared(filesDir);
  if (not !== undefined) {
    return not;
  }
  if (s.text.trim().length === 0) {
    return new Failure(t('error_share_nothing'), 'share: no text');
  }
  const dir = `${filesDir}/${QUEUE}/${Date.now()}-${Math.floor(Math.random() * 1000000)}`;
  const kept: Kept = { text: s.text, secret: s.secret };
  try {
    fileIo.mkdirSync(dir, true);
    const f = fileIo.openSync(`${dir}/${ITEM}`, fileIo.OpenMode.CREATE | fileIo.OpenMode.WRITE_ONLY | fileIo.OpenMode.TRUNC);
    fileIo.writeSync(f.fd, JSON.stringify(kept));
    fileIo.closeSync(f);
  } catch (e) {
    removeDir(dir);
    return Errors.unexpected(t('share_failed'), e as Object);
  }
  Errors.log('share: kept a text for the app');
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
