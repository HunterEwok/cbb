// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The names of a copy's files (docs/protocol.md, section 1): the app makes
// the names of the files that the person chose ones every system takes,
// before they go to the engine, which refuses any other.

import { buffer } from '@kit.ArkTS';

// The most bytes of a path and of one name in it.
export const MAX_PATH: number = 16 * 1024;
export const MAX_NAME: number = 765;

const NOT_ALLOWED: string = '/\\:*?"<>|';
const DEVICES: string[] = ['CON', 'PRN', 'AUX', 'NUL', 'CONIN$', 'CONOUT$'];
const NUMBERED: RegExp = /^(COM|LPT)[0-9\u00b9\u00b2\u00b3]$/;

const IMAGES: string[] = ['png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp', 'heic', 'heif', 'dng'];
const VIDEOS: string[] = ['mp4', 'mov', 'mkv', 'webm', '3gp', 'm4v', 'avi', 'ts'];

// How many bytes the text has in UTF-8.
export function bytesOf(text: string): number {
  return buffer.byteLength(text, 'utf-8');
}

function baseOf(name: string): string {
  const dot = name.indexOf('.');
  return dot < 0 ? name : name.substring(0, dot);
}

// Whether name is a device name of Windows: before its first dot, and without
// the spaces that end that part, one of DEVICES, or COM or LPT followed by one
// digit, in any case of ASCII letters.
function isDevice(name: string): boolean {
  const base = baseOf(name).replace(/ +$/, '').replace(/[a-z]/g, (c: string) => c.toUpperCase());
  return DEVICES.includes(base) || NUMBERED.test(base);
}

// The name under which a receiver writes a name of a copy: a device name of
// Windows gets "_" after its base, any other stays as it is.
function saved(name: string): string {
  return isDevice(name) ? `${baseOf(name)}_${name.substring(baseOf(name).length)}` : name;
}

function allowed(point: number): boolean {
  return !(point < 0x20 || (point >= 0x7f && point <= 0x9f) || (point >= 0xd800 && point <= 0xdfff) ||
    (point < 0x80 && NOT_ALLOWED.includes(String.fromCharCode(point))));
}

// A name that every system takes, made of one that a system gave: what it may
// not hold becomes "_", a device name of Windows gets "_" after its base and
// one that ends in a dot or a space gets "_" after it. It loses characters at
// its end until it has at most MAX_NAME bytes.
export function cleanName(given: string): string {
  const points = Array.from(given).map((c: string) => allowed(c.codePointAt(0) ?? 0) ? c : '_');
  while (true) {
    const name = points.join('');
    if (name.length === 0 || name === '.' || name === '..') {
      return '_';
    }
    let fixed = saved(name);
    if (fixed.endsWith('.') || fixed.endsWith(' ')) {
      fixed += '_';
    }
    if (bytesOf(fixed) <= MAX_NAME) {
      return fixed;
    }
    points.pop();
  }
}

// cleanName beside the names of the same folder in taken, which gets it: one
// that is taken, in any case, gets " (2)" and so on before its extension.
export function freeName(given: string, taken: Set<string>): string {
  const clean = cleanName(given);
  const last = clean.lastIndexOf('.');
  const dot = last > 0 ? last : clean.length;
  let name = clean;
  for (let n = 2; taken.has(name.toLowerCase()); n++) {
    name = cleanName(`${clean.substring(0, dot)} (${n})${clean.substring(dot)}`);
  }
  taken.add(name.toLowerCase());
  return name;
}

// Whether a receiver can write a path of clean names.
export function fitsPath(path: string): boolean {
  return bytesOf(path.split('/').map((n: string) => saved(n)).join('/')) <= MAX_PATH;
}

// What the gallery takes it as, by its name: 'image', 'video' or ''.
export function mediaOf(name: string): string {
  const ext = name.substring(name.lastIndexOf('.') + 1).toLowerCase();
  return IMAGES.includes(ext) ? 'image' : VIDEOS.includes(ext) ? 'video' : '';
}
