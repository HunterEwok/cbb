// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What another app shared to CBB (the system's share sheet, Share Kit): a
// text, or images and files by their URIs, which the outbox copies
// (model/Outbox.ets).

import { Want } from '@kit.AbilityKit';
import { systemShare } from '@kit.ShareKit';
import { uniformTypeDescriptor } from '@kit.ArkData';

export class Shared {
  text: string = '';
  // The text goes as a secret: the user chose Send as a secret.
  secret: boolean = false;
  uris: string[] = [];
}

// Reads the shared data of want, or undefined when it shares nothing.
export async function sharedOf(want: Want): Promise<Shared | undefined> {
  if (want.action !== 'ohos.want.action.sendData') {
    return undefined;
  }
  const out = new Shared();
  const data = await systemShare.getSharedData(want);
  for (const r of data.getRecords()) {
    if (r.content !== undefined && r.content.length > 0 &&
      (r.utd === uniformTypeDescriptor.UniformDataType.PLAIN_TEXT || r.utd === uniformTypeDescriptor.UniformDataType.TEXT ||
        r.utd === uniformTypeDescriptor.UniformDataType.HYPERLINK)) {
      out.text = out.text.length > 0 ? `${out.text}\n${r.content}` : r.content;
      continue;
    }
    if (r.uri !== undefined && r.uri.length > 0) {
      out.uris.push(r.uri);
    }
  }
  return out;
}
