// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The pages that open from Start and Home, one over another (pages/Main.ets
// draws them), and the way back from each. What the shared logic opens over
// all of them is in Flows.ets.

// What a page is about.
export class At {
  // The device, by its ID in hex, and the collection.
  device: string = '';
  collection: string = '';
  // The name that the collection has now.
  name: string = '';
}

export class Places {
  static readonly DEVICE: string = 'device';
  static readonly ARRANGE: string = 'arrange';
  static readonly COLLECTION: string = 'collection';
  static readonly NAME: string = 'name';
  static readonly KEYBOARD: string = 'keyboard';
  static readonly SETTINGS: string = 'settings';
  static readonly PASTE: string = 'paste';
  static readonly COPIES: string = 'copies';
  static readonly WHY: string = 'why';

  readonly stack: NavPathStack = new NavPathStack();

  open(name: string): void {
    this.stack.pushPathByName(name, new At());
  }

  // Opens the page of a device.
  device(name: string, device: string): void {
    const at = new At();
    at.device = device;
    this.stack.pushPathByName(name, at);
  }

  // Opens the page of a collection.
  collection(name: string, collection: string): void {
    const at = new At();
    at.collection = collection;
    this.stack.pushPathByName(name, at);
  }

  // The name of a collection, of a new one with this device too, in place of
  // the page that asked for it.
  rename(at: At): void {
    this.stack.replacePathByName(Places.NAME, at);
  }

  back(): void {
    this.stack.pop();
  }

  // Start and Home have nothing over them again.
  clear(): void {
    this.stack.clear();
  }

  // A page that a big screen shows beside the devices goes.
  drop(name: string): void {
    this.stack.removeByName(name);
  }
}

export const places: Places = new Places();
