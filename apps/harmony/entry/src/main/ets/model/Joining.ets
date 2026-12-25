// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// A device that joins the group (docs/scenario.md, AD and JN), as the pages
// of the main device and of the new one show it: the engine's processes
// add_device and join (docs/api.md, "Processes").

import { cbb } from '../api/cbb';
import { failureOf, hex } from '../core/Engine';
import { Errors, Failure } from '../core/Errors';
import { keysOf, Member } from './Member';

export enum Step {
  // Nothing runs: nobody finds this phone.
  IDLE = 'idle',
  // The process opens.
  BEGINS = 'begins',
  // This phone shows its code, and a new one its digits too.
  SHOWS = 'shows',
  // It looks for the other device.
  LOOKS = 'looks',
  // The person decides about the device name.
  ASKS = 'asks',
  // The device name gets all it needs.
  ADDS = 'adds',
  // The person at the main device decides.
  WAITS = 'waits',
  // The code was no good: the person gives another one.
  FAILED = 'failed',
  // It ended without a device; the person may try again.
  OVER = 'over',
  // The device name is in the group.
  DONE = 'done'
}

function broken(code: string, english: string): Failure {
  return failureOf({ code: code, kind: cbb.api.v1.Error.Kind.FAILED, message: english }, 'joining');
}

function reason(e: cbb.api.v1.IError | null | undefined): Failure {
  return e !== null && e !== undefined ? failureOf(e, 'joining') : broken('engine/bug', 'the engine gave no reason');
}

// The digits in two groups of four, as they show.
export function shownDigits(digits: string): string {
  return digits.length === 8 ? `${digits.substring(0, 4)} ${digits.substring(4)}` : digits;
}

@ObservedV2
export class Joining {
  @Trace step: Step = Step.IDLE;
  // The QR code's rows, '1' for a dark module.
  @Trace modules: string[] = [];
  // The text of the QR code.
  qr: string = '';
  // A new device's eight digits.
  @Trace digits: string = '';
  // The other device.
  @Trace name: string = '';
  // What a new device says it is and where its key is, while the person
  // decides about it: its own word, which nothing checks.
  kind: cbb.api.v1.DeviceKind = cbb.api.v1.DeviceKind.DEVICE_KIND_UNSPECIFIED;
  keys: string = '';
  // Why the digits are of no use, or what failed.
  @Trace error: string = '';
  // On the main device, which adds a device to its group.
  @Trace adds: boolean = false;

  // This phone joined the group (its ID) as the device (in hex).
  onJoined: (group: string, device: string) => void = () => {};

  private member: Member;
  private process: string = '';
  private version: number = 0;
  // Counts the processes, so that the states of one left behind are nothing.
  private turn: number = 0;

  constructor(member: Member) {
    this.member = member;
  }

  // Whether a device joins, or may.
  runs(): boolean {
    return this.step !== Step.IDLE && this.step !== Step.OVER && this.step !== Step.DONE;
  }

  // Begins with the text the camera read from the other device's code. One
  // that is of no use here only says why.
  async scanned(text: string): Promise<void> {
    const code = text.trim();
    const scheme = code.toLowerCase();
    const joiner = scheme.startsWith('cbb://joiner?');
    const main = scheme.startsWith('cbb://pair?');
    if (joiner && !this.adds) {
      this.error = Errors.shown(broken('join/own_code', 'this is the code of a new device'));
    } else if (main && this.adds) {
      this.error = Errors.shown(broken('join/group_code', 'this is the code of a group'));
    } else if (!joiner && !main) {
      this.error = Errors.shown(broken('join/not_code', 'this is not a code of CBB'));
    } else {
      await this.typed(code);
    }
  }

  // Begins with the code or the digits of the other device.
  async typed(text: string): Promise<void> {
    const code = text.trim();
    if (!this.adds) {
      await this.open({ join: { qr: code } });
    } else {
      await this.open({ addDevice: code.includes('://') ? { joiner: code } : { digits: code } });
    }
  }

  // Shows a code of this phone, and from now on the other device finds it.
  async show(): Promise<void> {
    await this.open(this.adds ? { addDevice: {} } : { join: { ownCode: {} } });
  }

  // The person wants other digits.
  async newDigits(): Promise<void> {
    const f = await this.say({ digits: true });
    if (f !== undefined) {
      this.end(f);
    }
  }

  // The person lets the device in. When they do not confirm it to the system,
  // the question stays.
  async confirm(): Promise<void> {
    if (this.step !== Step.ASKS) {
      return;
    }
    const turn = this.turn;
    this.error = '';
    this.step = Step.ADDS;
    const f = await this.say({ confirm: true });
    if (f !== undefined && turn === this.turn) {
      this.error = Errors.shown(f);
      this.step = Step.ASKS;
    }
  }

  // Leaves it: a device that waits for the person's yes hears no.
  async stop(): Promise<void> {
    const asked = this.step === Step.ASKS;
    const process = this.process;
    const version = this.version;
    this.forget();
    this.step = Step.IDLE;
    this.error = '';
    if (process.length === 0) {
      return;
    }
    if (asked) {
      await this.member.answer({ process: process, version: version, confirm: false }, 'joining');
    }
    await this.member.closeProcess(process);
  }

  private async say(a: cbb.api.v1.IProcessAnswer): Promise<Failure | undefined> {
    a.process = this.process;
    a.version = this.version;
    return this.member.answer(a, 'joining');
  }

  private forget(): void {
    this.turn++;
    this.process = '';
    this.version = 0;
    this.qr = '';
    this.modules = [];
    this.digits = '';
    this.name = '';
  }

  // Opens the process that takes the place of the one there is.
  private async open(kind: cbb.api.v1.IProcessOpen): Promise<void> {
    const before = this.process;
    this.forget();
    this.error = '';
    this.step = Step.BEGINS;
    const turn = this.turn;
    const follow = (s: cbb.api.v1.ProcessState) => {
      if (turn === this.turn) {
        this.shows(s);
      }
    };
    kind.replaces = before;
    let opened = await this.member.openProcess(kind, 'joining', follow);
    if (before.length > 0 && opened.failure?.code === 'process/unknown') {
      // The one before is gone already.
      kind.replaces = '';
      opened = await this.member.openProcess(kind, 'joining', follow);
    }
    if (turn !== this.turn) {
      // The person left while it opened.
      this.member.closeProcess(opened.ok ?? '');
    } else if (opened.ok === undefined) {
      this.end(opened.failure as Failure);
      // The one before runs on, and nobody follows it.
      this.member.closeProcess(kind.replaces ?? '');
    }
  }

  private shows(s: cbb.api.v1.ProcessState): void {
    const version = s.version ?? 0;
    if (version <= this.version) {
      return;
    }
    this.version = version;
    this.process = s.process ?? '';
    if (s.showCode !== null && s.showCode !== undefined) {
      this.qr = s.showCode.qr ?? '';
      this.modules = s.showCode.modules ?? [];
      this.digits = s.showCode.digits ?? '';
      const e = s.showCode.digitsError;
      this.error = e !== null && e !== undefined ? Errors.shown(reason(e)) : '';
      this.step = Step.SHOWS;
    } else if (s.starting !== null && s.starting !== undefined) {
      this.looks('');
    } else if (s.connecting !== null && s.connecting !== undefined) {
      this.looks(s.connecting.name ?? '');
    } else if (s.confirm !== null && s.confirm !== undefined) {
      this.name = s.confirm.name ?? '';
      this.kind = s.confirm.kind ?? cbb.api.v1.DeviceKind.DEVICE_KIND_UNSPECIFIED;
      this.keys = keysOf(s.confirm.key);
      this.error = '';
      this.step = Step.ASKS;
    } else if (s.sentToRoot !== null && s.sentToRoot !== undefined) {
      this.error = '';
      this.step = Step.WAITS;
    } else if (s.done !== null && s.done !== undefined) {
      this.done(s.done);
    } else if (s.failed !== null && s.failed !== undefined) {
      if (s.failed.retry === true) {
        this.error = Errors.shown(reason(s.failed.error));
        this.step = Step.FAILED;
      } else {
        this.end(reason(s.failed.error));
      }
    } else if (s.closed !== null && s.closed !== undefined) {
      this.end(broken('process/closed', 'another program took its place'));
    }
  }

  private looks(name: string): void {
    this.name = name;
    this.error = '';
    this.step = name.length > 0 ? Step.ADDS : Step.LOOKS;
  }

  private done(d: cbb.api.v1.ProcessState.IDone): void {
    const device = hex(d.device?.id);
    this.forget();
    this.name = d.device?.name ?? '';
    this.error = '';
    Errors.log(`joining: ${device} is in the group`);
    this.step = Step.DONE;
    if (!this.adds) {
      this.onJoined(d.group ?? '', device);
    }
  }

  private end(f: Failure): void {
    this.forget();
    this.error = Errors.shown(f);
    this.step = Step.OVER;
  }
}
