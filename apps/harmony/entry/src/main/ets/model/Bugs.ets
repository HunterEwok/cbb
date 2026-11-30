// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Bug reports (docs/api.md, "Bug reports"): the app files a break with the
// engine (engine.bug_report), which builds, filters and seals the report
// and keeps what was sent and what the user allowed in its folder; one
// report waits for the user's answer (engine.bug, engine.bug_answer). The
// engine posts nothing itself: this class posts what host.bug.outbox hands
// out to bug.cbb.tools and tells the engine how it went (host.bug.sent).

import { http } from '@kit.NetworkKit';
import { cbb } from '../api/cbb';
import { buffer } from '../core/Engine';
import { Errors, Failure } from '../core/Errors';
import { Member } from './Member';

interface FixedIn {
  fixed_in?: string;
}

@ObservedV2
export class Bugs {
  // The app asks "Oops, something broke" while asking is true.
  @Trace asking: boolean = false;
  // Whether the question offers "Always allow": after the user allowed twice.
  @Trace offerAlways: boolean = false;
  // The version the server said fixes this break, '' when none.
  @Trace fixedIn: string = '';
  // The report as it would go, for "Technical details".
  @Trace report: string = '';

  private member: Member | undefined = undefined;

  init(member: Member): void {
    this.member = member;
  }

  // The report that waits, from the engine's answer: asking turns true for
  // one the app asks about.
  private take(b: cbb.api.v1.IEngineBugResult | null | undefined): void {
    const report = b?.report ?? '';
    if (report.length === 0 || b?.action !== 'ask') {
      return;
    }
    this.offerAlways = b?.offerAlways === true;
    this.fixedIn = b?.fixedIn ?? '';
    this.report = report;
    this.asking = true;
  }

  // Files a break with the engine: its action, ask (asking turns true when
  // the app asks, in release mode), send (it goes by itself: the user
  // always allows) or skip; '' when the engine refused the input, which
  // goes to the log.
  async file(input: cbb.api.v1.IEngineBugReport, ask: boolean): Promise<string> {
    if (this.member === undefined) {
      return '';
    }
    const a = await this.member.req({ engineBugReport: input }, 'bug: report');
    if (a.ok === undefined) {
      const f = a.failure as Failure;
      Errors.log(`bug: no report: ${f.message} ${f.details}`);
      return '';
    }
    if (ask) {
      this.take(a.ok.engineBug);
    }
    await this.send();
    return a.ok.engineBug?.action ?? '';
  }

  // The user allowed the report asked about, and maybe always.
  async allow(always: boolean): Promise<void> {
    this.close();
    await this.answer(true, always);
    await this.send();
  }

  // The user cancelled it: nothing goes.
  async cancel(): Promise<void> {
    this.close();
    await this.answer(false, false);
  }

  private close(): void {
    this.asking = false;
    this.report = '';
  }

  private async answer(allow: boolean, always: boolean): Promise<void> {
    if (this.member === undefined) {
      return;
    }
    const a = await this.member.req({ engineBugAnswer: { allow: allow, always: always } }, 'bug: answer');
    if (a.ok === undefined) {
      Errors.log(`bug: no answer: ${(a.failure as Failure).details}`);
    }
  }

  // Once the engine is open: posts the reports it hands out, the allowed
  // ones and those that wait to go again, and asks about one that waits
  // since the last time (in release mode; debug mode shows breaks whole).
  async resend(): Promise<void> {
    await this.send();
    if (this.member === undefined || this.asking || Errors.showDetails()) {
      return;
    }
    const a = await this.member.req({ engineBug: {} }, 'bug: waiting');
    if (a.ok !== undefined) {
      this.take(a.ok.engineBug);
    }
  }

  private async send(): Promise<void> {
    if (this.member === undefined) {
      return;
    }
    const a = await this.member.req({ hostBugOutbox: {} }, 'bug: outbox');
    if (a.ok === undefined) {
      Errors.log(`bug: no outbox: ${(a.failure as Failure).details}`);
      return;
    }
    for (const p of a.ok.hostBugOutbox?.posts ?? []) {
      await this.post(p);
    }
  }

  private async post(p: cbb.api.v1.HostBugOutboxResult.IPost): Promise<void> {
    if (this.member === undefined) {
      return;
    }
    let ok = false;
    let fixed = '';
    const req = http.createHttp();
    try {
      const r = await req.request(p.url ?? '', {
        method: http.RequestMethod.POST,
        header: { 'Content-Type': 'application/json' } as Record<string, string>,
        extraData: buffer(p.body ?? new Uint8Array(0)),
        expectDataType: http.HttpDataType.STRING,
        connectTimeout: 15000,
        readTimeout: 15000
      });
      ok = r.responseCode === 200;
      if (ok) {
        try {
          fixed = (JSON.parse((r.result as string).substring(0, 4096)) as FixedIn).fixed_in ?? '';
        } catch (e) {
          fixed = '';
        }
      } else {
        Errors.log(`bug: the report did not go, it waits: HTTP ${r.responseCode}`);
      }
    } catch (e) {
      Errors.log(`bug: the report did not go, it waits: ${(e as Error).message}`);
    } finally {
      req.destroy();
    }
    await this.member.req({ hostBugSent: { fingerprint: p.fingerprint ?? '', ok: ok, fixedIn: fixed } }, 'bug: sent');
  }
}
