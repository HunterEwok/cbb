// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Joining a group of 0.6 from afar by a remote invitation (docs/protocol.md,
// section 12) as the engine's process join with the invitation's text: the
// phone dials the hub through the invitation's guest tunnel and shows its
// fingerprint, which the inviting admin compares; once admitted, the engine
// runs the group and reaches the hub through that tunnel until the hub's
// offer comes. A phone joins on the local network through the pairing window
// (Pairing06.ets).

import { cbb } from '../api/cbb';
import { failureOf, hex } from '../core/Engine';
import { Errors, Failure } from '../core/Errors';
import { t } from '../core/Text';
import { Member } from './Member';

@ObservedV2
export class Join {
  // idle, dialing (until the hub answered through the guest tunnel),
  // joining (waiting for the inviting admin), joined or failed.
  @Trace state: string = 'idle';
  @Trace error: string = '';
  // The words the phone shows while it joins by an invitation, which the
  // inviting admin compares.
  @Trace fingerprint: string = '';

  // The phone joined the group (its ID) as the device device (in hex).
  onJoined: (group: string, device: string) => void = () => {};

  private member: Member | undefined = undefined;
  private process: string = '';
  private answered: boolean = false;

  // Joins on member's engine by a remote invitation's text, which the user
  // accepted (the consent to reach a server on the internet), as the phone
  // named name.
  async startInvite(member: Member, invite: string, name: string): Promise<void> {
    await this.free();
    this.member = member;
    this.error = '';
    this.fingerprint = '';
    this.answered = false;
    this.state = 'dialing';
    const opened = await member.openProcess({ join: { invite: invite.trim(), name: name, consent: true } }, 'join',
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
    Errors.log('join: dialing the hub of the invitation');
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
    const shown = s.showFingerprint;
    if (shown !== null && shown !== undefined) {
      this.fingerprint = shown.fingerprint ?? '';
    }
    this.answered = this.answered || (s.connecting !== null && s.connecting !== undefined) ||
      (s.confirm !== null && s.confirm !== undefined) || (s.sentToRoot !== null && s.sentToRoot !== undefined);
    if (s.done !== null && s.done !== undefined) {
      const group = s.done.group ?? '';
      const device = hex(s.done.device?.id);
      this.process = '';
      Errors.log(`join: joined ${group.substring(0, 16)} as ${device} by an invitation`);
      this.state = 'joined';
      this.onJoined(group, device);
      return;
    }
    const f = s.failed;
    if (f !== null && f !== undefined) {
      if (f.retry === true) {
        return;
      }
      this.process = '';
      const e = f.error;
      const failure = e !== null && e !== undefined ? failureOf(e, 'join') : new Failure(t('error_broken'), 'join: failed');
      this.fail(this.answered ? failure : new Failure(t('error_invite_no_hub'), failure.details));
      return;
    }
    if (s.closed !== null && s.closed !== undefined) {
      this.process = '';
      this.fail(new Failure(t('error_broken'), `join: closed: ${s.closed.reason ?? ''}`));
      return;
    }
    this.state = this.answered ? 'joining' : 'dialing';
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
