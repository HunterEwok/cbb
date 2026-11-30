// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The bug report (docs/core-api.md, "Bug reports") through the engine's
// host.bug operations (docs/api.md): the engine builds and seals the report
// and keeps the state; this class keeps that state in the app's settings,
// posts reports to bug.cbb.tools and sends again what waits, and holds the
// report the app asks about in release mode.

import { http } from '@kit.NetworkKit';
import { preferences } from '@kit.ArkData';
import { util } from '@kit.ArkTS';
import { cbb } from '../api/cbb';
import { buffer } from '../core/Engine';
import { Errors, Failure } from '../core/Errors';
import { Member } from './Member';

const STATE_KEY: string = 'bug_state';
const URL: string = 'https://bug.cbb.tools/';

interface ReportVersion {
  version?: string;
}

interface FixedIn {
  fixed_in?: string;
}

// The report the app asks about: what goes, sealed, and where.
class Offered {
  fingerprint: string = '';
  version: string = '';
  post: Uint8Array = new Uint8Array(0);
  url: string = '';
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

  private offered: Offered | undefined = undefined;
  private prefs: preferences.Preferences | undefined = undefined;
  private member: Member | undefined = undefined;

  init(prefs: preferences.Preferences, member: Member): void {
    this.prefs = prefs;
    this.member = member;
  }

  // The state as the engine last gave it: its JSON's bytes.
  private state(): Uint8Array {
    const text = this.prefs?.getSync(STATE_KEY, '') as string | undefined;
    return new util.TextEncoder().encodeInto(text ?? '');
  }

  private keep(r: cbb.api.v1.Response | undefined): void {
    const b = r?.hostBug?.state;
    if (b !== null && b !== undefined && b.length > 0 && this.prefs !== undefined) {
      this.prefs.putSync(STATE_KEY, util.TextDecoder.create('utf-8').decodeToString(b));
      this.prefs.flush();
    }
  }

  // Offers the report of a break: the engine's action, ask (asking turns
  // true), send (it goes without asking) or skip; '' when the engine
  // refused the input, which goes to the log.
  async offer(input: cbb.api.v1.IHostBugReport): Promise<string> {
    if (this.member === undefined) {
      return '';
    }
    input.nowMs = Date.now();
    input.state = this.state();
    const a = await this.member.req({ hostBugReport: input }, 'bug: report');
    if (a.ok === undefined) {
      const f = a.failure as Failure;
      Errors.log(`bug: no report: ${f.message} ${f.details}`);
      return '';
    }
    const o = a.ok.hostBugReport;
    const action = o?.action ?? '';
    const report = o?.report ?? '';
    let version = '';
    try {
      version = (JSON.parse(report) as ReportVersion).version ?? '';
    } catch (e) {
      version = '';
    }
    const offered = new Offered();
    offered.fingerprint = o?.fingerprint ?? '';
    offered.version = version;
    offered.post = o?.post ?? new Uint8Array(0);
    offered.url = o?.url ?? '';
    if (action === 'ask') {
      this.offered = offered;
      this.offerAlways = o?.offerAlways === true;
      this.fixedIn = o?.fixedIn ?? '';
      try {
        this.report = JSON.stringify(JSON.parse(report), null, 2);
      } catch (e) {
        this.report = report;
      }
      this.asking = true;
    } else if (action === 'send') {
      this.send(offered);
    }
    return action;
  }

  // The user allowed the report asked about, and maybe always.
  async allow(always: boolean): Promise<void> {
    const o = this.offered;
    if (o === undefined || this.member === undefined) {
      return;
    }
    this.cancel();
    this.keep((await this.member.req({ hostBugAllow: { state: this.state(), always: always } }, 'bug: allow')).ok);
    this.send(o);
  }

  // The user cancelled it: nothing goes.
  cancel(): void {
    this.offered = undefined;
    this.asking = false;
    this.report = '';
  }

  // Sends the reports that wait, once the engine is open.
  async resend(): Promise<void> {
    if (this.member === undefined) {
      return;
    }
    const a = await this.member.req({ hostBugPending: { state: this.state(), nowMs: Date.now() } }, 'bug: pending');
    if (a.ok === undefined) {
      return;
    }
    this.keep(a.ok);
    for (const q of a.ok.hostBug?.queue ?? []) {
      const o = new Offered();
      o.fingerprint = q.fingerprint ?? '';
      o.version = q.version ?? '';
      o.post = q.post ?? new Uint8Array(0);
      this.send(o);
    }
  }

  private async send(o: Offered): Promise<void> {
    if (o.post.length === 0 || this.member === undefined) {
      return;
    }
    let ok = false;
    let fixed = '';
    const req = http.createHttp();
    try {
      const r = await req.request(o.url.length > 0 ? o.url : URL, {
        method: http.RequestMethod.POST,
        header: { 'Content-Type': 'application/json' } as Record<string, string>,
        extraData: buffer(o.post),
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
    const a = await this.member.req({
      hostBugSent: {
        state: this.state(), fingerprint: o.fingerprint, version: o.version, post: o.post, ok: ok, fixedIn: fixed,
        nowMs: Date.now()
      }
    }, 'bug: sent');
    this.keep(a.ok);
  }
}
