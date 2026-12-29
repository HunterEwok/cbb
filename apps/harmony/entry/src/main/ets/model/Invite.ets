// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Remote invitations (docs/protocol.md, section 12) as the engine's process
// invite: an admin opens one through the group's server, shares its text or
// QR code, and admits the device that uses it once the user compared its
// fingerprint. And reading one the phone got, before it joins by it.

import { cbb } from '../api/cbb';
import { failureOf, hex } from '../core/Engine';
import { Errors, Failure } from '../core/Errors';
import { t } from '../core/Text';
import { Member } from './Member';

// What the user scanned or pasted, read: the text to join with, or the
// error. An invitation carries no expiry: the group refuses one whose time is
// over.
export class InvitationText {
  text: string = '';
  error: string = '';
}

export function isInvitation(text: string): boolean {
  return text.trim().startsWith('cbb://join#');
}

// Reads an invitation on member's engine, before the phone joins by it.
export async function readInvitation(member: Member, text: string): Promise<InvitationText> {
  const out = new InvitationText();
  out.text = text.trim();
  const r = await member.req({ processReadInvite: { invite: out.text } }, 'invite: read');
  if (r.ok === undefined) {
    out.error = Errors.shown(r.failure as Failure);
  }
  return out;
}

@ObservedV2
export class Invite {
  // idle, opening (waiting for the server), open, joining (the user is asked),
  // admitting, done or failed.
  @Trace state: string = 'idle';
  // The invitation's text, cbb://join#..., and its QR code's rows.
  @Trace text: string = '';
  @Trace modules: string[] = [];
  @Trace expiresMs: number = 0;
  // The device that used it, once the user is asked.
  @Trace joiningName: string = '';
  @Trace joiningKind: cbb.api.v1.DeviceKind = cbb.api.v1.DeviceKind.DEVICE_KIND_UNSPECIFIED;
  @Trace fingerprint: string = '';
  // The name of the device that joined by it.
  @Trace joined: string = '';
  @Trace error: string = '';

  private member: Member | undefined = undefined;
  private process: string = '';
  // The version of the state that asked about the device.
  private askedVersion: number = 0;

  // Opens one for seconds; the group's key signs the record of the device
  // admitted, after the user's consent.
  async open(member: Member, seconds: number): Promise<void> {
    await this.close();
    this.member = member;
    this.error = '';
    this.joined = '';
    if (!member.running) {
      this.fail(new Failure(t('error_not_running'), 'invite: no group'));
      return;
    }
    this.state = 'opening';
    const opened = await member.openProcess({ invite: { expiresS: seconds } }, 'invite',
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

  // The user's answer about the device that used it.
  answer(yes: boolean): void {
    if (this.member !== undefined && this.process.length > 0) {
      // The version of the question asked, so that a late answer never
      // answers the next device's.
      this.member.answer({ process: this.process, confirm: yes, version: this.askedVersion }, 'invite: answer');
    }
  }

  // Ends it, or forgets how the last one ended.
  async cancel(): Promise<void> {
    this.state = 'idle';
    await this.close();
    this.error = '';
    this.joined = '';
  }

  private step(s: cbb.api.v1.ProcessState): void {
    if (this.state === 'idle') {
      return;
    }
    const code = s.showCode;
    if (code !== null && code !== undefined) {
      if (this.text !== (code.invite ?? '')) {
        this.text = code.invite ?? '';
        this.modules = code.modules ?? [];
        this.expiresMs = (code.expiresMs ?? 0) > 0 ? code.expiresMs as number : Date.now();
        Errors.log('invite: open');
      }
      this.state = 'open';
      return;
    }
    const c = s.confirm;
    if (c !== null && c !== undefined) {
      this.joiningName = c.name ?? '';
      this.joiningKind = c.kind ?? cbb.api.v1.DeviceKind.DEVICE_KIND_UNSPECIFIED;
      this.fingerprint = c.fingerprint ?? '';
      this.askedVersion = Number(s.version ?? 0);
      this.state = 'joining';
      return;
    }
    if (s.connecting !== null && s.connecting !== undefined) {
      // Admitted: it gets what it needs from this phone.
      this.state = 'admitting';
      return;
    }
    if (s.done !== null && s.done !== undefined) {
      this.joined = s.done.device?.name ?? '';
      Errors.log(`invite: ${hex(s.done.device?.id)} joined`);
      this.process = '';
      this.clearShown();
      this.state = 'done';
      return;
    }
    const f = s.failed;
    if (f !== null && f !== undefined) {
      if (f.retry === true) {
        return;
      }
      this.process = '';
      const e = f.error;
      this.fail(e !== null && e !== undefined ? failureOf(e, 'invite') : new Failure(t('error_invite_failed'), 'invite: failed'));
      return;
    }
    if (s.closed !== null && s.closed !== undefined) {
      this.process = '';
      this.fail(new Failure(t('error_invite_failed'), `invite: closed: ${s.closed.reason ?? ''}`));
    }
  }

  // Closed or stopped while it waited.
  private cancelled(): boolean {
    return this.state === 'idle';
  }

  private fail(f: Failure): void {
    this.close();
    this.error = Errors.shown(f);
    this.state = 'failed';
  }

  private clearShown(): void {
    this.text = '';
    this.modules = [];
    this.joiningName = '';
    this.joiningKind = cbb.api.v1.DeviceKind.DEVICE_KIND_UNSPECIFIED;
    this.fingerprint = '';
  }

  private async close(): Promise<void> {
    const p = this.process;
    this.process = '';
    this.clearShown();
    if (p.length > 0 && this.member !== undefined) {
      await this.member.closeProcess(p);
    }
  }
}
