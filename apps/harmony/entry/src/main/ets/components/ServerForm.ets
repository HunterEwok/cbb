// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The screen SV (docs/scenario.md): the server through which the group syncs
// over the internet, and on the main device its change, by the link that the
// server printed.

import { cbb } from '../api/cbb';
import { can, has } from '../core/ScreenLogic';
import { SV } from '../core/Screens';
import { t } from '../core/Text';
import { Card, CodeScan, EngineAway, Fact, Hint, LogicButton, Look, Press, Problem, Waiting, Waits, waits } from './ScreenParts';

const PROJECT: string = 'cbb.tools';

// The server as a person names it: the project's own by its site.
export function serverName(server: cbb.api.v1.IEndpoint | null | undefined): string {
  const address = server?.endpoint ?? '';
  return server?.project || address.length === 0 ? PROJECT : address;
}

// The link of a server, which the system opens in the app too
// (docs/scenario.md, ST7 and SV6).
export function isServerLink(text: string): boolean {
  return text.toLowerCase().startsWith('cbb://server?');
}

@ComponentV2
export struct ServerForm {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param problem: string = '';
  @Event press: Press = () => {};
  @Local typed: string = '';

  at(): cbb.api.v1.IServerScreen {
    return this.screen.server ?? {};
  }

  state(): string {
    if (this.at().server?.connected) {
      return t('lab_connected');
    }
    return t((this.at().server?.error ?? '').length === 0 ? 'connected_2' : 'does_not_answer');
  }

  // The server of now, and how this device stands with it.
  @Builder
  now() {
    Card() {
      Fact({ name: t('kind_server'), value: serverName(this.at().server) })
      Fact({
        name: t('state'), value: this.state(),
        bad: !this.at().server?.connected && (this.at().server?.error ?? '').length > 0
      })
    }
    if (this.at().changed) {
      Text(`✓ ${t('group_server_now')}`).id('SV.changed').fontSize(16).fontColor($r('app.color.accent')).width('100%')
    }
    if (this.at().server?.secretPath) {
      Hint({ text: t('link_server_secret'), tag: 'SV.secret' })
    }
    if (!this.at().main) {
      Hint({ text: t('server_changed_groups'), tag: 'SV.main' })
    }
  }

  // The link of another server, and the way back to the project's.
  @Builder
  change() {
    Card({ title: t('another_server') }) {
      CodeScan({
        able: can(this.screen, SV.link), look: Look.QUIET, tag: 'SV.scan', found: (text: string) => {
          this.press(SV.link, { code: text });
        }
      })
      Text(t('servers_link')).fontSize(14).fontColor($r('app.color.secondary')).width('100%')
      TextArea({ placeholder: 'cbb://server?…', text: this.typed })
        .id('SV.field')
        .fontFamily('monospace')
        .maxLines(4)
        .accessibilityText(t('servers_link'))
        .onChange((v: string) => {
          this.typed = v;
        })
      LogicButton({
        screen: this.screen, name: SV.link, label: t('join_notice_go'), look: Look.ACCENT, fits: this.typed.trim().length > 0, press: () => {
          const link = this.typed;
          this.typed = '';
          this.press(SV.link, { code: link });
        }
      })
      if (has(this.screen, SV.project)) {
        LogicButton({
          screen: this.screen, name: SV.project, label: t('back_cbbtools'), press: () => {
            this.press(SV.project);
          }
        })
      }
    }
    Hint({ text: t('server_own_prints') })
  }

  // What the change means, before the person says yes.
  @Builder
  next() {
    Card({ title: t('change_groups_server_2') }) {
      Fact({ name: t('new_server'), value: this.at().next?.project ? PROJECT : this.at().next?.address ?? '' })
      Text(t('every_device_group')).fontSize(16).fontColor($r('app.color.text')).width('100%')
      if (waits(this.screen) === cbb.api.v1.Screen.Wait.What.SERVER) {
        Waiting({ text: t('away_connecting'), tag: 'SV.wait' })
      } else if (this.screen.wait && waits(this.screen) !== cbb.api.v1.Screen.Wait.What.ENGINE) {
        Waits({ screen: this.screen })
      }
      LogicButton({
        screen: this.screen, name: SV.change, label: t('change_server'), look: Look.ACCENT, press: () => {
          this.press(SV.change);
        }
      })
      LogicButton({
        screen: this.screen, name: SV.stay, label: t('cancel'), press: () => {
          this.press(SV.stay);
        }
      })
    }
  }

  build() {
    Column({ space: 16 }) {
      EngineAway({ screen: this.screen })
      this.now()
      Problem({ screen: SV.screen, text: this.problem })
      if (this.at().next) {
        this.next()
      } else if (this.at().main) {
        this.change()
      }
    }
    .width('100%')
  }
}
