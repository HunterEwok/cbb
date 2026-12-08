// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Pairing in a group of 0.6 (docs/apps.md, "Screens"; docs/protocol.md,
// "Pairing in 0.6") as the engine's processes (docs/api.md, "Processes").
// PairWindow: an admin phone opens its home window (process add_device),
// shows its QR code and six digits, and the engine announces it by mDNS; a
// dialing device proves the digits, and nobody is asked. Joiner: a phone
// without a group dials the window whose QR code it scanned, or finds the
// window announced on the local network and proves the six digits the person typed
// (process join), and the engine runs the group once it is in.

import { cbb } from '../api/cbb';
import { failureOf, hex } from '../core/Engine';
import { Errors, Failure } from '../core/Errors';
import { t } from '../core/Text';
import { Member } from './Member';
import { qrAddresses } from './Net';

// The QR code text of a pairing window.
export const WINDOW_QR: string = 'cbb://pair?';

function stateFailure(s: cbb.api.v1.ProcessState.IFailed | null | undefined, what: string): Failure {
  const e = s?.error;
  return e !== null && e !== undefined ? failureOf(e, what) : new Failure(t('error_broken'), `${what}: failed`);
}

@ObservedV2
export class PairWindow {
  // idle, preparing (finding the admin key), open, joining (a device
  // pairs), done (a device joined; the window is closed), closed (its time
  // is up, or three wrong codes: error) or failed.
  @Trace state: string = 'idle';
  @Trace qr: string = '';
  // The QR code's rows, '1' for a dark module.
  @Trace modules: string[] = [];
  // The six digits to show beside the QR code.
  @Trace digits: string = '';
  // The name of the last device that joined.
  @Trace joined: string = '';
  @Trace error: string = '';

  private member: Member | undefined = undefined;
  private process: string = '';

  // Opens the window on member; the group's key signs the record of the
  // device that joins, after the user's consent.
  async open(member: Member): Promise<void> {
    await this.free();
    this.member = member;
    this.error = '';
    this.joined = '';
    this.state = 'preparing';
    if (!member.running) {
      this.fail(new Failure(t('error_not_running'), 'window: no group'));
      return;
    }
    const addrs = qrAddresses().map((a: string) => a.substring(0, a.lastIndexOf(':')));
    if (addrs.length === 0) {
      this.fail(new Failure(t('error_window_wifi'), 'window: no private IPv4 address'));
      return;
    }
    const listened = await member.listen();
    if (listened !== undefined) {
      this.fail(listened);
      return;
    }
    if (this.cancelled()) {
      return; // closed meanwhile
    }
    const opened = await member.openProcess({ addDevice: { addrs: addrs } }, 'window',
      (s: cbb.api.v1.ProcessState) => this.step(s));
    if (opened.ok === undefined) {
      this.fail(opened.failure as Failure);
      return;
    }
    if (this.cancelled()) {
      member.closeProcess(opened.ok);
      return;
    }
    this.process = opened.ok;
  }

  // Closes it, or forgets how the last one ended.
  async close(): Promise<void> {
    this.state = 'idle';
    await this.free();
    this.error = '';
    this.joined = '';
  }

  private step(s: cbb.api.v1.ProcessState): void {
    if (this.state === 'idle') {
      return;
    }
    const code = s.showCode;
    if (code !== null && code !== undefined) {
      if (this.qr !== (code.qr ?? '')) {
        this.qr = code.qr ?? '';
        this.digits = code.digits ?? '';
        this.modules = code.modules ?? [];
        Errors.log('window: open');
      }
      this.state = 'open';
      return;
    }
    if (s.connecting !== null && s.connecting !== undefined) {
      this.error = '';
      this.state = 'joining';
      return;
    }
    if (s.done !== null && s.done !== undefined) {
      // One device per window: the engine closed it.
      this.joined = s.done.device?.name ?? '';
      this.error = '';
      Errors.log(`window: ${hex(s.done.device?.id)} joined`);
      this.process = '';
      this.clearCode();
      this.state = 'done';
      return;
    }
    if (s.failed !== null && s.failed !== undefined) {
      if (s.failed.retry === true) {
        // That attempt failed; the window stays open for another.
        this.error = Errors.shown(stateFailure(s.failed, 'window'));
        this.state = 'open';
        return;
      }
      this.process = '';
      this.fail(stateFailure(s.failed, 'window'));
      return;
    }
    if (s.closed !== null && s.closed !== undefined) {
      // Its time is up, or three wrong codes.
      this.error = Errors.shown(new Failure(t('error_timed_out'), `window: closed: ${s.closed.reason ?? ''}`));
      this.process = '';
      this.clearCode();
      this.state = 'closed';
    }
  }

  // Closed or stopped while it waited.
  private cancelled(): boolean {
    return this.state === 'idle';
  }

  private fail(f: Failure): void {
    this.free();
    this.error = Errors.shown(f);
    this.state = 'failed';
  }

  private clearCode(): void {
    this.qr = '';
    this.modules = [];
    this.digits = '';
  }

  private async free(): Promise<void> {
    const p = this.process;
    this.process = '';
    this.clearCode();
    if (p.length > 0 && this.member !== undefined) {
      await this.member.closeProcess(p);
    }
  }
}

@ObservedV2
export class Joiner {
  // idle, dialing, done or failed.
  @Trace state: string = 'idle';
  // The member that let the phone in, once done.
  @Trace memberName: string = '';
  @Trace error: string = '';

  // The phone joined the group (its ID) as the device device (in hex).
  onJoined: (group: string, device: string) => void = () => {};

  private member: Member | undefined = undefined;
  private process: string = '';

  // Joins on member's engine as the phone named name; qr is a window's QR
  // code text, or empty to find the one window announced on the local network and prove
  // digits, the six the person typed.
  async start(member: Member, qr: string, digits: string, name: string): Promise<void> {
    await this.free();
    this.member = member;
    this.error = '';
    this.memberName = '';
    this.state = 'dialing';
    const join: cbb.api.v1.ProcessOpen.IJoin = qr.trim().length > 0 ? { qr: qr.trim(), name: name } :
      { digits: digits, name: name };
    const opened = await member.openProcess({ join: join }, 'joiner', (s: cbb.api.v1.ProcessState) => this.step(s));
    if (opened.ok === undefined) {
      this.fail(opened.failure as Failure);
      return;
    }
    if (this.cancelled()) {
      member.closeProcess(opened.ok);
      return;
    }
    this.process = opened.ok;
    Errors.log(qr.length === 0 ? 'joiner: looking for a window on the local network' : 'joiner: dialing the window of the code');
  }

  async stop(): Promise<void> {
    this.state = 'idle';
    await this.free();
    this.error = '';
  }

  private step(s: cbb.api.v1.ProcessState): void {
    if (this.state === 'idle') {
      return;
    }
    if (s.done !== null && s.done !== undefined) {
      this.memberName = s.done.admittedBy?.name ?? '';
      const group = s.done.group ?? '';
      const device = hex(s.done.device?.id);
      this.process = '';
      Errors.log(`joiner: joined ${group.substring(0, 16)} as ${device}`);
      this.state = 'done';
      this.onJoined(group, device);
      return;
    }
    if (s.failed !== null && s.failed !== undefined) {
      if (s.failed.retry !== true) {
        this.process = '';
        this.fail(stateFailure(s.failed, 'joiner'));
      }
      return;
    }
    if (s.closed !== null && s.closed !== undefined) {
      this.process = '';
      this.fail(new Failure(t('error_broken'), `joiner: closed: ${s.closed.reason ?? ''}`));
    }
  }

  // Closed or stopped while it waited.
  private cancelled(): boolean {
    return this.state === 'idle';
  }

  private fail(f: Failure): void {
    this.free();
    this.error = Errors.shown(f);
    this.state = 'failed';
  }

  private async free(): Promise<void> {
    const p = this.process;
    this.process = '';
    if (p.length > 0 && this.member !== undefined) {
      await this.member.closeProcess(p);
    }
  }
}
