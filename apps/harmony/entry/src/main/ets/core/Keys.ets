// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone's keys in HUKS (src/main/cpp/keys.cpp): the member key; the key
// that the keys of the group owner are sealed to, which asks for the user's
// face, fingerprint or PIN through User Authentication Kit; and whether the
// device guards them as a phone does.

import cbb from 'libcbb_napi.so';
import { BusinessError } from '@kit.BasicServicesKit';
import { userAuth } from '@kit.UserAuthenticationKit';
import { read, Result } from './Core';
import { buffer } from './Engine';
import { Errors } from './Errors';

export interface Key {
  public: string; // the point, base64
  created: boolean;
}

// The member key, made the first time.
export function ensure(): Promise<Result<Key>> {
  return cbb.keyEnsure().then((text: string) => read<Key>(text, 'key: member'));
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

// Deletes the key of an admin that this phone may keep from an earlier
// version: nothing uses it.
export function dropAdmin(): Promise<Result<Object>> {
  return cbb.keyDropAdmin().then((text: string) => read<Object>(text, 'key: drop admin'));
}

// What a person who does not confirm leaves the system's dialog with; any
// other result is the phone's own failure.
const DECLINED: number[] = [
  userAuth.UserAuthResultCode.FAIL, userAuth.UserAuthResultCode.CANCELED, userAuth.UserAuthResultCode.TIMEOUT,
  userAuth.UserAuthResultCode.LOCKED, userAuth.UserAuthResultCode.CANCELED_FROM_WIDGET
];

// Nobody confirmed: the person declined, or the phone could not ask.
export class Unconfirmed extends Error {
  // The person was asked, and did not confirm.
  readonly declined: boolean;

  constructor(declined: boolean, details: string) {
    super(details);
    this.declined = declined;
  }
}

// Asks for the person's face, finger or PIN with the system's dialog, whose
// line is title, and answers the token of their consent. Throws Unconfirmed.
export function askUser(title: string): Promise<Uint8Array> {
  return new Promise<Uint8Array>((resolve, reject) => {
    const param: userAuth.AuthParam = {
      challenge: new Uint8Array(0),
      authType: [userAuth.UserAuthType.FACE, userAuth.UserAuthType.FINGERPRINT, userAuth.UserAuthType.PIN],
      authTrustLevel: userAuth.AuthTrustLevel.ATL3
    };
    const widget: userAuth.WidgetParam = { title: title };
    try {
      const auth = userAuth.getUserAuthInstance(param, widget);
      auth.on('result', {
        onResult(result: userAuth.UserAuthResult): void {
          if (result.result === userAuth.UserAuthResultCode.SUCCESS && result.token !== undefined) {
            resolve(result.token);
          } else {
            reject(new Unconfirmed(DECLINED.includes(result.result), `the result of the question is ${result.result}`));
          }
        }
      });
      auth.start();
    } catch (e) {
      reject(new Unconfirmed(false, String(e)));
    }
  });
}

// Hands the native module what gives it the token of the person's consent for
// the key of the group owner.
export function setOwnerConsent(consent: () => Promise<Uint8Array>): void {
  // keys.cpp asks for no challenge: the consent is by time.
  cbb.setAuth((_: ArrayBuffer): Promise<ArrayBuffer> => new Promise<ArrayBuffer>((resolve, reject) => {
    consent().then((token: Uint8Array) => {
      resolve(buffer(token));
    }).catch((e: Error) => {
      // keys.cpp tells the two apart by the first words.
      const why = e instanceof Unconfirmed && e.declined ? 'the user did not confirm' : 'the phone could not ask the user';
      reject(`auth: ${why} (${e.message})`);
    });
  }));
}

// Whether the device has a PIN, without which the system has nothing to ask
// the person with.
export function hasScreenLock(): boolean {
  try {
    userAuth.getAvailableStatus(userAuth.UserAuthType.PIN, userAuth.AuthTrustLevel.ATL3);
    return true;
  } catch (e) {
    Errors.log(`auth: no PIN: ${String(e)}`);
    return false;
  }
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
