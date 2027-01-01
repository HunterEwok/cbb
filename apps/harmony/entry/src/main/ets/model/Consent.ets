// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The person's confirmation of what they pressed (docs/apps.md, "Confirming an
// action"): the face, the finger or the PIN. What the keys of the group owner
// sign, on the main device, asks as the engine opens the key; the rest asks
// here. Whether this device may do a thing at all is the executor's to say.

import { askUser, hasScreenLock, Unconfirmed } from '../core/Keys';
import { Failure } from '../core/Errors';
import { Refusal } from '../core/ScreenLogic';
import { AD, CR, DC, GC, HM, IN, LV, PS, SV } from '../core/Screens';
import { t } from '../core/Text';

// For how long one confirmation counts.
export const KEEP_MS: number = 30000;
// For how long the system takes the token of the entry for the keys of the
// group owner: a little less, as cpp/keys.cpp does with the token of a key.
const TOKEN_MS: number = 25000;

// What a button asks for.
class Confirms {
  // The line of the system's dialog.
  readonly reason: string;
  // Only an admin's device does it.
  readonly admin: boolean;
  // The keys of the group owner sign it.
  readonly signs: boolean;

  constructor(reason: string, admin: boolean, signs: boolean) {
    this.reason = reason;
    this.admin = admin;
    this.signs = signs;
  }
}

function signed(reason: string): Confirms {
  return new Confirms(reason, true, true);
}

function asked(reason: string): Confirms {
  return new Confirms(reason, true, false);
}

// What any device of the group may do.
function anyone(reason: string): Confirms {
  return new Confirms(reason, false, false);
}

const CONFIRMS: Map<string, Confirms> = new Map<string, Confirms>([
  [AD.add, signed('reason_add_device')],
  [IN.accept, signed('reason_add_device')],
  [AD.send, asked('send_new_devices')],
  [LV.close, signed('close_group')],
  [LV.leaveOpen, signed('leave_behind')],
  [DC.rename, asked('reason_rename')],
  [DC.makeAdmin, signed('reason_make_admin')],
  [DC.takeAdmin, signed('reason_take_admin')],
  [DC.askAgain, asked('change_whether_admins')],
  [DC.remove, signed('reason_remove')],
  [GC.keep, signed('change_which_devices')],
  [GC.drop, signed('change_which_devices')],
  [SV.change, asked('change_groups_server')],
  [DC.mute, anyone('mute_unmute_device')],
  [DC.unmute, anyone('mute_unmute_device')],
  [HM.mute, anyone('mute_unmute_device')],
  [DC.action, anyone('reason_action')],
  [DC.actionsOff, anyone('reason_action')],
  [PS.paste, anyone('reason_paste')],
  [PS.files, anyone('reason_paste')]
]);

// What the consent asks the system and knows of the phone; the tests put their
// own in place of it.
export interface Asks {
  // Throws Unconfirmed.
  ask: (title: string) => Promise<Uint8Array>;
  locked: () => boolean;
  now: () => number;
  // A build for developers goes on without a screen lock.
  debug: boolean;
  root: () => boolean;
  admin: () => boolean;
}

export function asksHere(debug: boolean, root: () => boolean, admin: () => boolean): Asks {
  return { ask: askUser, locked: hasScreenLock, now: () => Date.now(), debug: debug, root: root, admin: admin };
}

export class Consent {
  // The system's dialog is on the screen.
  asking: boolean = false;
  private readonly asks: Asks;
  // Until when the last confirmation counts.
  private until: number = 0;
  // The token of the entry into the app, and until when it opens a key.
  private token: Uint8Array | undefined = undefined;
  private tokenUntil: number = 0;
  // The reasons of the actions that the person asked for, which run now.
  private permits: string[] = [];
  // One question is on the screen at a time.
  private last: Promise<void> = Promise.resolve();

  constructor(asks: Asks) {
    this.asks = asks;
  }

  // The app left the screen: whoever opens it next confirms anew.
  forget(): void {
    this.until = 0;
    this.token = undefined;
  }

  // The person enters the app, which counts as their confirmation for a while.
  // Throws when they did not confirm.
  async enter(): Promise<void> {
    const token = await this.question('unlock_cbb');
    const now = this.asks.now();
    this.until = now + KEEP_MS;
    this.token = token;
    this.tokenUntil = now + TOKEN_MS;
  }

  // The system's dialog, after the one that is there now.
  private async question(title: string): Promise<Uint8Array> {
    const before = this.last;
    let done: () => void = () => {};
    this.last = new Promise<void>((resolve) => {
      done = resolve;
    });
    await before;
    this.asking = true;
    try {
      return await this.asks.ask(t(title));
    } finally {
      this.asking = false;
      done();
    }
  }

  // The person is there and confirms. Throws a Refusal.
  async person(reason: string): Promise<void> {
    if (this.asks.now() < this.until) {
      return;
    }
    if (!this.asks.locked()) {
      if (this.asks.debug) {
        return;
      }
      throw new Refusal(new Failure(t('error_no_screen_lock'), 'consent: the device has no screen lock'));
    }
    try {
      await this.question(reason);
    } catch (e) {
      throw new Refusal(new Failure(t('error_not_confirmed_here'), `consent: ${(e as Error).message}`));
    }
    this.until = this.asks.now() + KEEP_MS;
  }

  // Runs the work of an action that the person asked for, during which the
  // keys of the group owner may open.
  async during(reason: string, work: () => Promise<void>): Promise<void> {
    this.permits.push(reason);
    try {
      await work();
    } finally {
      this.permits.splice(this.permits.lastIndexOf(reason), 1);
    }
  }

  // The token that opens the keys of the group owner. They open only for an
  // action that the person asked for.
  async owner(): Promise<Uint8Array> {
    if (this.permits.length === 0) {
      throw new Unconfirmed(false, 'nobody asked for an action that the key signs');
    }
    // Once: when the system does not take it, the key asks for another.
    const token = this.token;
    this.token = undefined;
    if (token !== undefined && this.asks.now() < this.tokenUntil) {
      return token;
    }
    return this.question(this.permits[this.permits.length - 1]);
  }

  // Runs the work of the press of a button that the person confirms. The
  // engine has all it signs once the work is done. The keys of a group that is
  // made or moves here need a confirmation of their own.
  async confirming(button: string, work: () => Promise<void>): Promise<void> {
    const what = CONFIRMS.get(button);
    if (what === undefined) {
      this.forget();
      await this.during(button === CR.create ? 'start_new_group' : 'reason_change_root', work);
      return;
    }
    await this.manage(what.reason, what.admin, what.signs, work);
  }

  // The same for a change that no screen of the shared logic has.
  async manage(reason: string, admin: boolean, signs: boolean, work: () => Promise<void>): Promise<void> {
    if (admin && !this.asks.admin()) {
      throw new Refusal(new Failure(t('error_not_admin'), 'consent: not an admin'));
    }
    if (!this.asks.root() || !signs) {
      await this.person(reason);
    }
    await this.during(reason, work);
  }
}
