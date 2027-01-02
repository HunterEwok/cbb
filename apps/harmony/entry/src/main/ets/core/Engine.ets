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
import { wordsOf } from './Words';

// The API version the app speaks (api/src/lib.rs).
export const API: number = 1;

const BROKEN: string = 'This build of CBB is broken.';

// What the engine tells the app.
export interface EngineHost {
  event: (e: cbb.api.v1.Event) => void;
  log: (line: string) => void;
}

// An error answer as a failure to show: the app's own text by its code, and
// its code, kind, English message and details underneath; device is the name
// of the other device that it is about, if it is about one.
export function failureOf(e: cbb.api.v1.IError, what: string, device: string = ''): Failure {
  const kind = cbb.api.v1.Error.Kind[e.kind ?? 0] ?? String(e.kind ?? 0);
  const english = e.message ?? '';
  let details = `${what}: ${e.code ?? ''} (${kind})`;
  if (english.length > 0) {
    details += `\n${english}`;
  }
  if ((e.details ?? '').length > 0) {
    details += `\n${e.details}`;
  }
  const message = english.length > 0 ? wordsOf(e, device) : BROKEN;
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
      if (r.ok?.error) {
        return Result.failed<Engine>(failureOf(r.ok.error, 'engine: open'));
      }
      return Result.failed<Engine>(r.failure ?? new Failure(BROKEN, 'engine: open: no engine and no error'));
    }
    return Result.of<Engine>(new Engine(opened.handle));
  }

  // Sends request (its operation set) and answers the Response, or the
  // failure of an error answer.
  async call(request: cbb.api.v1.IRequest, what: string): Promise<Result<cbb.api.v1.Response>> {
    const r = await this.send(request, what);
    if (r.ok?.error) {
      return Result.failed<cbb.api.v1.Response>(failureOf(r.ok.error, what));
    }
    return r;
  }

  // The same, with an error answer as it is; a failure is one of the way to
  // the engine.
  async send(request: cbb.api.v1.IRequest, what: string): Promise<Result<cbb.api.v1.Response>> {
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
    if (r.ok !== undefined && !r.ok.error && r.ok.id !== id) {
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
