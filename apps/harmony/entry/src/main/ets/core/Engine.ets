// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The app API's engine inside the app (docs/api.md, "The engine inside the
// app"): encoded Requests in, encoded Responses out, through the native
// module's engineOpen, engineCall and engineClose over ffi's cbb_engine_*.
// Every page talks to the group through it.

import native, { Handle, Opened } from 'libcbb_napi.so';
import { cbb } from '../api/cbb';
import { Errors, Failure } from './Errors';
import { Result } from './Core';
import { t } from './Text';

// The API version the app speaks (api/src/lib.rs).
export const API: number = 1;

const BROKEN: string = 'This build of CBB is broken.';

// What the engine tells the app.
export interface EngineHost {
  event: (e: cbb.api.v1.Event) => void;
  log: (line: string) => void;
}

// What a device that joins says went wrong (docs/reference/errors.md).
const JOINING: Map<string, string> = new Map<string, string>([
  ['join/not_code', 'join_not_code'],
  ['join/newer', 'join_newer'],
  ['join/digits', 'join_no_digits'],
  ['join/own_code', 'join_own_code'],
  ['join/group_code', 'join_group_code'],
  ['join/digits_wrong', 'join_digits_wrong'],
  ['join/digits_late', 'join_digits_late'],
  ['join/digits_tried', 'join_digits_tried'],
  ['join/wrong_digits', 'join_wrong_digits'],
  ['join/refused', 'join_refused'],
  ['join/lost', 'join_lost'],
  ['join/no_answer', 'join_no_answer'],
  ['join/late', 'join_late'],
  ['join/tried', 'join_tried'],
  ['join/not_saved', 'join_not_saved'],
  ['join/unfinished', 'join_unfinished'],
  ['join/no_network', 'join_no_network'],
  ['join/not_invite', 'error_invite_not'],
  ['join/invite_over', 'join_invite_over'],
  ['join/invite_late', 'join_invite_late'],
  ['join/invite_used', 'join_invite_used'],
  ['join/invite_refused', 'join_invite_refused'],
  ['join/invite_ended', 'join_invite_ended'],
  ['away/off', 'error_away_off'],
  ['away/not_yet', 'error_away_not_yet'],
  ['server/another', 'error_server_another'],
  ['server/old_http', 'error_server_old_http'],
  ['server/full', 'error_server_full'],
  ['share/full', 'error_server_full'],
  ['mailbox/full', 'error_server_full'],
  ['mailbox/busy', 'error_server_full']
]);

// The app's own text for an engine's error, by its code and kind
// (docs/api.md, "Errors and logs"), as the iPhone's and Android's: the
// engine's message is an English fallback, which goes to the details.
function ownText(code: string, kind: number, words: string): string {
  if (code === 'commands/not_done') {
    return t('error_device_not_connected');
  }
  const joining = JOINING.get(code);
  if (joining !== undefined) {
    return t(joining);
  }
  // The rest of the server's codes: it did not answer, or not as a server.
  if (code.startsWith('server/')) {
    return t('error_invite_no_server');
  }
  if (code === 'rights/not_root') {
    return t('error_not_root');
  }
  if (code === 'rights/admins') {
    return t('error_admins_full');
  }
  if (code.startsWith('rights/')) {
    return t('error_only_admin');
  }
  if (code === 'group/refused') {
    return t('error_group_refused');
  }
  // Not built on the bus, or not written in CBB (docs/bus.md, "Not built").
  if (code === 'bus/not_built' || code === 'engine/not_written') {
    return t('error_not_yet');
  }
  if (code === 'clip/too_long') {
    return t('error_too_long');
  }
  if (code === 'clip/over_limit') {
    return t('error_over_limit');
  }
  if (code === 'clip/no_files') {
    return t('error_no_files');
  }
  if (code === 'records/newer') {
    return t('error_saved_newer');
  }
  if (code === 'records/older') {
    return t('why_group_older_t');
  }
  if (code === 'group/settings_full') {
    return t('error_group_full');
  }
  if (code === 'process/unknown' || code === 'process/closed') {
    return t('error_not_finished');
  }
  if (code === 'owner/declined') {
    return t('error_not_confirmed_here');
  }
  if (code === 'records/key') {
    return t('error_chip');
  }
  if (code === 'records/key_lost') {
    return t('why_key_lost_t');
  }
  if (code === 'records/damaged' || code === 'bus/broken_record') {
    return t('error_saved_damaged');
  }
  if (code === 'records/full') {
    return t('error_storage_full');
  }
  if (code === 'group/already') {
    return t('error_in_group');
  }
  if (code === 'group/closed') {
    return t('error_group_closed');
  }
  if (code === 'group/unfinished') {
    return t('error_unfinished');
  }
  if (code === 'group/none') {
    return t('why_not_in_group_t');
  }
  if (code === 'away/consent') {
    return t('error_consent');
  }
  if (kind === cbb.api.v1.Error.Kind.UNAVAILABLE) {
    return t('error_unavailable_here');
  }
  if (kind === cbb.api.v1.Error.Kind.BUG) {
    return t('error_broken');
  }
  return t('error_generic');
}

// An error answer as a failure to show: the app's own text by its code, and
// its code, kind, English message and details underneath.
export function failureOf(e: cbb.api.v1.IError, what: string): Failure {
  const kind = cbb.api.v1.Error.Kind[e.kind ?? 0] ?? String(e.kind ?? 0);
  const english = e.message ?? '';
  let details = `${what}: ${e.code ?? ''} (${kind})`;
  if (english.length > 0) {
    details += `\n${english}`;
  }
  if ((e.details ?? '').length > 0) {
    details += `\n${e.details}`;
  }
  const message = english.length > 0 ? ownText(e.code ?? '', e.kind ?? 0, `${english} ${e.details ?? ''}`) : BROKEN;
  return new Failure(message, details, e.code ?? '', e.details ?? '');
}

export class Engine {
  private handle: Handle;
  private ids: number = 0;

  private constructor(handle: Handle) {
    this.handle = handle;
  }

  // Opens the engine over config.
  static async open(config: cbb.api.v1.IEngineConfig, host: EngineHost): Promise<Result<Engine>> {
    let opened: Opened;
    try {
      opened = await native.engineOpen(buffer(cbb.api.v1.EngineConfig.encode(config).finish()),
        (bytes: ArrayBuffer) => {
          let e: cbb.api.v1.Event;
          try {
            e = cbb.api.v1.Event.decode(new Uint8Array(bytes));
          } catch (err) {
            Errors.log(`engine: an event does not read: ${String(err)}`);
            return;
          }
          host.event(e);
        }, host.log);
    } catch (err) {
      return Result.failed<Engine>(Errors.unexpected(BROKEN, err as Object));
    }
    if (opened.handle === null) {
      const r = decodeResponse(opened.answer, 'engine: open');
      return Result.failed<Engine>(r.failure ?? new Failure(BROKEN, 'engine: open: no engine and no error'));
    }
    return Result.of<Engine>(new Engine(opened.handle));
  }

  // Sends request (its operation set) and answers the Response, or the
  // failure of an error answer.
  async call(request: cbb.api.v1.IRequest, what: string): Promise<Result<cbb.api.v1.Response>> {
    this.ids++;
    const id = this.ids;
    request.api = API;
    request.id = id;
    let answer: ArrayBuffer;
    try {
      answer = await native.engineCall(this.handle, buffer(cbb.api.v1.Request.encode(request).finish()));
    } catch (err) {
      return Result.failed<cbb.api.v1.Response>(Errors.unexpected(BROKEN, err as Object));
    }
    const r = decodeResponse(answer, what);
    if (r.ok !== undefined && r.ok.id !== id) {
      return Result.failed<cbb.api.v1.Response>(new Failure(BROKEN, `${what}: the answer is to another request`));
    }
    return r;
  }

  // Stops the engine: its threads end and it sends no more events.
  async close(): Promise<void> {
    await native.engineClose(this.handle);
  }
}

function decodeResponse(bytes: ArrayBuffer, what: string): Result<cbb.api.v1.Response> {
  if (bytes.byteLength === 0) {
    return Result.failed<cbb.api.v1.Response>(new Failure(BROKEN, `${what}: no answer`));
  }
  let r: cbb.api.v1.Response;
  try {
    r = cbb.api.v1.Response.decode(new Uint8Array(bytes));
  } catch (err) {
    return Result.failed<cbb.api.v1.Response>(new Failure(BROKEN, `${what}: the answer does not read: ${String(err)}`));
  }
  if (r.error !== undefined && r.error !== null) {
    return Result.failed<cbb.api.v1.Response>(failureOf(r.error, what));
  }
  return Result.of<cbb.api.v1.Response>(r);
}

// The bytes as an ArrayBuffer of their own, as the native module takes them.
export function buffer(b: Uint8Array): ArrayBuffer {
  return b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) as ArrayBuffer;
}

// Bytes as lower-case hex, the app's way of naming a device.
export function hex(b: Uint8Array | null | undefined): string {
  if (b === null || b === undefined) {
    return '';
  }
  let s = '';
  for (let i = 0; i < b.length; i++) {
    s += b[i].toString(16).padStart(2, '0');
  }
  return s;
}

// Hex as bytes; an odd or bad digit ends it.
export function unhex(s: string): Uint8Array {
  const out = new Uint8Array(Math.floor(s.length / 2));
  for (let i = 0; i < out.length; i++) {
    const v = parseInt(s.substring(2 * i, 2 * i + 2), 16);
    if (isNaN(v)) {
      return out.subarray(0, i);
    }
    out[i] = v;
  }
  return out;
}
