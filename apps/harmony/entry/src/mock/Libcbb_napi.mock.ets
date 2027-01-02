// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The Previewer's stand-in for libcbb_napi.so (mock-config.json5): it speaks
// the core's ABI and the app API and answers every request with an error,
// so the pages show as on a phone with no key and no group, and the error
// details say why. Never part of a build for a phone.

import { cbb } from '../main/ets/api/cbb';

const ABI: number = 1;
const NO_CORE: string = '{"abi":1,"error":{"code":1,"name":"previewer","message":"The Previewer has no core.",' +
  '"details":"previewer: libcbb_napi.so is a stand-in"}}';

interface Opened {
  handle: Object | null;
  answer: ArrayBuffer;
}

// The engine's error answer, encoded.
function refused(): ArrayBuffer {
  const b = cbb.api.v1.Response.encode({
    error: { code: 'previewer/no_core', kind: cbb.api.v1.Error.Kind.UNAVAILABLE, message: 'The Previewer has no core.',
      details: 'previewer: libcbb_napi.so is a stand-in' }
  }).finish();
  return b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) as ArrayBuffer;
}

function answer(): Promise<string> {
  return Promise.resolve<string>(NO_CORE);
}

const mock: Record<string, Object> = {
  'abi': (): number => ABI,
  'call': (): string => NO_CORE,
  'setAuth': (): void => {},
  'keyEnsure': answer,
  'keyForget': answer,
  'keyDropAdmin': answer,
  'folderKey': answer,
  'setCard': (): void => {},
  'qrRead': (): string => NO_CORE,
  'engineOpen': (): Promise<Opened> => Promise.resolve<Opened>({ handle: null, answer: refused() }),
  'engineCall': (): Promise<ArrayBuffer> => Promise.resolve<ArrayBuffer>(refused()),
  'engineClose': (): Promise<void> => Promise.resolve(),
  // No screen opens.
  'screensTake': (): ArrayBuffer => new ArrayBuffer(0),
};

export default mock;
