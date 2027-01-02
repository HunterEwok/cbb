// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// A remote invitation (docs/scenario.md, IN and JI) as a file: the person
// shares it to the new device, and opens it there.

import { common } from '@kit.AbilityKit';
import { fileIo, fileUri } from '@kit.CoreFileKit';
import { systemShare } from '@kit.ShareKit';
import { uniformTypeDescriptor } from '@kit.ArkData';
import { util } from '@kit.ArkTS';
import { Errors } from '../core/Errors';

// An invitation is one short line: a larger file is none.
const MOST: number = 4096;

// The text of a file that the person chose.
export function readInvitation(uri: string): string {
  const file = fileIo.openSync(uri, fileIo.OpenMode.READ_ONLY);
  try {
    const into = new ArrayBuffer(MOST + 1);
    const n = fileIo.readSync(file.fd, into);
    if (n > MOST) {
      throw new Error(`not an invitation: more than ${MOST} bytes`);
    }
    return util.TextDecoder.create('utf-8').decodeToString(new Uint8Array(into, 0, n)).trim();
  } finally {
    fileIo.closeSync(file);
  }
}

function folder(context: common.Context): string {
  return `${context.cacheDir}/invites`;
}

// Opens the system's sheet with the invitation: its file, or its text where
// the file is not written.
export async function shareInvitation(context: common.UIAbilityContext, text: string): Promise<void> {
  let record: systemShare.SharedRecord = { utd: uniformTypeDescriptor.UniformDataType.PLAIN_TEXT, content: text };
  try {
    const dir = folder(context);
    if (!fileIo.accessSync(dir)) {
      fileIo.mkdirSync(dir);
    }
    const path = `${dir}/cbb.cbbinvite`;
    const file = fileIo.openSync(path, fileIo.OpenMode.CREATE | fileIo.OpenMode.TRUNC | fileIo.OpenMode.WRITE_ONLY);
    try {
      fileIo.writeSync(file.fd, `${text}\n`);
    } finally {
      fileIo.closeSync(file);
    }
    record = { utd: uniformTypeDescriptor.UniformDataType.FILE, uri: fileUri.getUriFromPath(path), title: 'cbb.cbbinvite' };
  } catch (e) {
    Errors.log(`the file of the invitation: ${String(e)}`);
  }
  await new systemShare.ShareController(new systemShare.SharedData(record)).show(context, {
    previewMode: systemShare.SharePreviewMode.DEFAULT,
    selectionMode: systemShare.SelectionMode.SINGLE
  });
}

// The invitation is over, and its file goes.
export function removeInvitation(context: common.Context): void {
  const dir = folder(context);
  try {
    if (fileIo.accessSync(dir)) {
      fileIo.rmdirSync(dir);
    }
  } catch (e) {
    Errors.log(`the file of the invitation stays: ${String(e)}`);
  }
}
