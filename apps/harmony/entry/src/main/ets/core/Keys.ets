// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone's keys in HUKS (src/main/cpp/keys.cpp): the member key; the
// admin key and the key that the keys of the group owner are sealed to, which
// ask for the user's face, fingerprint or PIN through User Authentication Kit;
// and whether the device guards
// them as a phone does.

import cbb from 'libcbb_napi.so';
import { BusinessError } from '@kit.BasicServicesKit';
import { userAuth } from '@kit.UserAuthenticationKit';
import { read, Result } from './Core';
import { Errors } from './Errors';

export type Which = 'member' | 'admin';

export interface Key {
  public: string; // the point, base64
  created: boolean;
}

export function ensure(which: Which): Promise<Result<Key>> {
  return cbb.keyEnsure(which).then((text: string) => read<Key>(text, `key: ${which}`));
}

// The key that wraps the engine folder's local key (EngineConfig.folderKey,
// 32 bytes, base64), kept in the file at path sealed by a HUKS key that never
// leaves the phone, so that the folder alone opens nothing. Once
// HUKS has lost that key, the folder gets a new one; a file that does not
// open for another reason is a failure, never replaced by a new key.
export function folderKey(path: string): Promise<Result<FolderKey>> {
  return cbb.folderKey(path).then((text: string) => read<FolderKey>(text, 'key: folder'));
}

export interface FolderKey {
  key: string; // base64
}

export function forget(): Promise<Result<Object>> {
  return cbb.keyForget().then((text: string) => read<Object>(text, 'key: forget'));
}

// Deletes the one key which, as when the group's root took the admin key
// back and the phone makes a new one.
export function drop(which: Which): Promise<Result<Object>> {
  return cbb.keyDrop(which).then((text: string) => read<Object>(text, `key: drop ${which}`));
}

// Makes the key that the keys of the group owner are sealed to
// (docs/bus-owner.md, "On a phone"), for a new group or one that moves here.
export function makeOwner(): Promise<Result<Object>> {
  return cbb.ownerKeyMake().then((text: string) => read<Object>(text, 'key: owner'));
}

// What a person who does not confirm leaves the system's dialog with; any
// other result is the phone's own failure.
const DECLINED: number[] = [
  userAuth.UserAuthResultCode.FAIL, userAuth.UserAuthResultCode.CANCELED, userAuth.UserAuthResultCode.TIMEOUT,
  userAuth.UserAuthResultCode.LOCKED, userAuth.UserAuthResultCode.CANCELED_FROM_WIDGET
];

// Hands the native module the prompt for those keys: title is the line
// the system's dialog shows.
export function setPrompt(title: string): void {
  cbb.setAuth((challenge: ArrayBuffer): Promise<ArrayBuffer> => {
    return new Promise<ArrayBuffer>((resolve, reject) => {
      const param: userAuth.AuthParam = {
        challenge: new Uint8Array(challenge),
        authType: [userAuth.UserAuthType.FACE, userAuth.UserAuthType.FINGERPRINT, userAuth.UserAuthType.PIN],
        authTrustLevel: userAuth.AuthTrustLevel.ATL3
      };
      const widget: userAuth.WidgetParam = { title: title };
      try {
        const auth = userAuth.getUserAuthInstance(param, widget);
        auth.on('result', {
          onResult(result: userAuth.UserAuthResult): void {
            if (result.result === userAuth.UserAuthResultCode.SUCCESS && result.token !== undefined) {
              resolve(result.token.buffer.slice(result.token.byteOffset, result.token.byteOffset + result.token.byteLength) as ArrayBuffer);
            } else {
              // keys.cpp tells the two apart by the first words.
              const why = DECLINED.includes(result.result) ? 'the user did not confirm' : 'the phone could not ask the user';
              reject(`auth: ${why} (${result.result})`);
            }
          }
        });
        auth.start();
      } catch (e) {
        Errors.log(`auth: could not ask the user: ${String(e)}`);
        reject(`auth: ${String(e)}`);
      }
    });
  });
}

// Whether this device guards its keys as a phone does (docs/apps.md, "Big
// screens"): HUKS keeps them in the TEE, so it takes a fingerprint or face
// sensor strong enough for ATL3, enrolled or not yet. One rule for phones
// and tablets: such a device gets the phone's set; another one the
// computer's, and the app says so before it becomes the group's main device.
export function guardsLikeAPhone(): boolean {
  const types: userAuth.UserAuthType[] = [userAuth.UserAuthType.FINGERPRINT, userAuth.UserAuthType.FACE];
  for (const type of types) {
    try {
      userAuth.getAvailableStatus(type, userAuth.AuthTrustLevel.ATL3);
      return true;
    } catch (e) {
      if ((e as BusinessError).code === userAuth.UserAuthResultCode.NOT_ENROLLED) {
        return true;
      }
    }
  }
  return false;
}
