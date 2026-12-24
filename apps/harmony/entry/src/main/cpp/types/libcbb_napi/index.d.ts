// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// libcbb_napi.so (src/main/cpp/napi_init.cpp): the Rust core's C functions
// (ffi/include/cbb_core.h, docs/core-api.md) and the keys in HUKS. The app
// talks to the core through the engine of the app API (docs/api.md): its
// requests and answers are encoded Protobuf messages; call is the core's
// JSON for the few functions outside the engine. Every function that may
// block or sign answers a Promise and runs off the main thread.

// An engine, given back to stop it.
export interface Handle {}

// Which key signs: the member key (no prompt) or the admin key (the user's
// face, fingerprint or PIN before each signature).
export type Which = 'member' | 'admin';

// An engine of the app API (docs/api.md, "The engine inside the app") and
// the encoded Response cbb_engine_open answered: handle is null when the
// engine did not start, and answer then says why.
export interface Opened {
  handle: Handle | null;
  answer: ArrayBuffer;
}

export const abi: () => number;
export const call: (request: string) => string;

// The app's function that turns HUKS's challenge into the auth token of
// User Authentication Kit, rejecting when the user declines.
export const setAuth: (auth: (challenge: ArrayBuffer) => Promise<ArrayBuffer>) => void;
export const keyEnsure: (which: Which) => Promise<string>;
export const keyForget: () => Promise<string>;
// Deletes the one key which: {"ok":{}} or an error.
export const keyDrop: (which: Which) => Promise<string>;
// Makes the key that the keys of the group owner are sealed to, which the
// engine uses after the user's face, fingerprint or PIN: {"ok":{}} or an
// error.
export const ownerKeyMake: () => Promise<string>;
// The key that wraps the engine folder's local key, sealed in the file at
// path by a HUKS key (keys.h, folderKey): {"ok":{"key"}} base64.
export const folderKey: (path: string) => Promise<string>;

// The YubiKey on the phone's NFC: the app's function sends an APDU to the
// IsoDep tag and answers the card's answer, its status word last; the engine
// uses it for the card's steps (the recovery secret of 0.6). With bulk, the
// YubiKey on USB-C: the function writes the bytes it is given to the CCID
// interface and answers [0], or for an empty buffer reads one transfer and
// answers [0] and what came (the transport ccid_bulk).
export const setCard: (transmit: (apdu: ArrayBuffer) => Promise<ArrayBuffer>, bulk?: boolean) => void;
export const qrRead: (gray: ArrayBuffer, width: number, height: number, stride: number) => string;

// The engine of the app API over an encoded EngineConfig, with the points of
// the keys its sign takes: the member key's, signing without a prompt, and
// the group's key's (the admin or root key, after the user's face,
// fingerprint or PIN), empty for none. Its events (encoded Events) and log
// lines come to the functions on the main thread.
export const engineOpen: (config: ArrayBuffer, deviceKey: ArrayBuffer, groupKey: ArrayBuffer,
  onEvent: (event: ArrayBuffer) => void, onLog: (line: string) => void) => Promise<Opened>;
// An encoded Request's encoded Response, off the main thread.
export const engineCall: (engine: Handle, request: ArrayBuffer) => Promise<ArrayBuffer>;
// The keys' points the engine's sign takes from now on.
export const engineKeys: (engine: Handle, deviceKey: ArrayBuffer, groupKey: ArrayBuffer) => void;
// Stops the engine; its events and log lines stop.
export const engineClose: (engine: Handle) => Promise<void>;
