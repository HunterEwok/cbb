// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The entry to the app (docs/apps.md, "Entering the app"): each time it comes
// to the front it asks for the face, the finger or the PIN, and shows no
// screen before. components/LockView.ets draws the lock.

import { systemDateTime } from '@kit.BasicServicesKit';
import { Errors } from '../core/Errors';

// How long a choice of files may take before the app asks again.
const ERRAND_MS: number = 120000;

// What the entry needs of the phone.
export interface Door {
  // Whether there is anything to ask with; without, the app opens at once.
  asks: () => boolean;
  // Asks the person. Throws when they did not confirm.
  ask: () => Promise<void>;
  // The person is in.
  entered: () => void;
  // A clock that never goes back, in milliseconds.
  now: () => number;
}

export function uptime(): number {
  return systemDateTime.getUptime(systemDateTime.TimeType.STARTUP);
}

@ObservedV2
export class Entry {
  // Whether the lock covers the app.
  @Trace locked: boolean = false;

  private door: Door = { asks: () => false, ask: async () => {}, entered: () => {}, now: uptime };
  // The person was not asked yet since the app came to the front.
  private first: boolean = false;
  private asking: boolean = false;
  // The app opened a screen of the system for an answer.
  private errands: boolean = false;
  // When the person left the app that they had entered.
  private out: number | undefined = undefined;

  init(door: Door): void {
    this.door = door;
  }

  // The system asks the person something for the app, such as which files. Who
  // comes back from it entered already.
  async errand<T>(work: () => Promise<T>): Promise<T> {
    this.errands = true;
    try {
      return await work();
    } finally {
      // The answer may be here before the app is in front again.
      if (this.out === undefined) {
        this.errands = false;
      }
    }
  }

  // The app is no longer in front.
  left(): void {
    // The system's question may cover the app too.
    if (this.asking) {
      return;
    }
    this.out = this.locked ? undefined : this.door.now();
  }

  // The app comes to the front, for the first time or again.
  comes(): void {
    if (this.asking) {
      return;
    }
    const back = this.errands && this.out !== undefined && this.door.now() - this.out < ERRAND_MS;
    this.errands = false;
    this.out = undefined;
    this.locked = !back && this.door.asks();
    this.first = this.locked;
  }

  // Asks at once as the app comes, and after a cancel only when the person
  // presses Unlock.
  asksFirst(): Promise<void> {
    if (!this.first) {
      return Promise.resolve();
    }
    this.first = false;
    return this.enter();
  }

  async enter(): Promise<void> {
    if (this.asking || !this.locked) {
      return;
    }
    this.asking = true;
    try {
      await this.door.ask();
      this.locked = false;
    } catch (e) {
      Errors.log(`entry: the app stays locked: ${(e as Error).message}`);
    } finally {
      this.asking = false;
    }
    if (!this.locked) {
      this.door.entered();
    }
  }
}

export const entry: Entry = new Entry();
