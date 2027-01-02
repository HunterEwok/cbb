// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The screen HM (docs/scenario.md) on Home: the mark of the connection, the
// two switches, and the question before sync over the internet.

import { cbb } from '../api/cbb';
import { can, has } from '../core/ScreenLogic';
import { HM } from '../core/Screens';
import { t } from '../core/Text';
import { untilText } from '../common/MuteTime';
import { Asked, Problem, Question } from './ScreenParts';

const Mark = cbb.api.v1.HomeScreen.Mark;

// The signs' colours, the same in every theme.
const RED: string = '#D92D20';
const DARK: string = '#2B2F36';
const GREEN: string = '#0B6B3A';
const YELLOW: string = '#7A5200';

// CBB is off here, and until when.
export function offTitle(untilMs: number): string {
  const until = untilText(untilMs);
  return until.length > 0 ? t('sync_off_until_2', until) : t('sync_off_2');
}

// The mark in words, for the screen reader.
export function markTitle(mark: cbb.api.v1.HomeScreen.Mark | null | undefined): string {
  switch (mark) {
    case Mark.LOCAL:
      return t('local_network_only');
    case Mark.OFF:
      return t('cbb_off');
    case Mark.TROUBLE:
      return t('connection_problem');
    default:
      return t('lab_connected');
  }
}

type Draw = (ctx: CanvasRenderingContext2D) => void;

function line(ctx: CanvasRenderingContext2D, colour: string, width: number, points: number[][]): void {
  ctx.strokeStyle = colour;
  ctx.lineWidth = width;
  ctx.beginPath();
  points.forEach((p: number[], i: number) => {
    if (i === 0) {
      ctx.moveTo(p[0], p[1]);
    } else {
      ctx.lineTo(p[0], p[1]);
    }
  });
  ctx.stroke();
}

function dot(ctx: CanvasRenderingContext2D, colour: string, radius: number, x: number, y: number): void {
  ctx.fillStyle = colour;
  ctx.beginPath();
  ctx.arc(x, y, radius, 0, 2 * Math.PI);
  ctx.fill();
}

function power(ctx: CanvasRenderingContext2D, colour: string): void {
  line(ctx, colour, 2, [[12, 3], [12, 12]]);
  // A circle of 8 around (12, 12.3), open at the top.
  const gap = Math.asin(5.6 / 8);
  ctx.beginPath();
  ctx.arc(12, 12.31, 8, -Math.PI / 2 + gap, 1.5 * Math.PI - gap);
  ctx.stroke();
}

function globe(ctx: CanvasRenderingContext2D, colour: string): void {
  line(ctx, colour, 2, [[3, 12], [21, 12]]);
  ctx.beginPath();
  ctx.arc(12, 12, 9, 0, 2 * Math.PI);
  ctx.stroke();
  ctx.beginPath();
  ctx.ellipse(12, 12, 4, 9, 0, 0, 2 * Math.PI);
  ctx.stroke();
}

function wifi(ctx: CanvasRenderingContext2D): void {
  ctx.strokeStyle = DARK;
  ctx.lineWidth = 2.2;
  for (const arc of [[3, 10, 13], [6.5, 13.5, 8], [9.5, 16.8, 3.5]]) {
    // The arc of radius r over the middle, from x to its mirror at 24 - x,
    // both ends at y.
    const half = Math.asin((12 - arc[0]) / arc[2]);
    const y = arc[1] + Math.sqrt(arc[2] * arc[2] - (12 - arc[0]) * (12 - arc[0]));
    ctx.beginPath();
    ctx.arc(12, y, arc[2], -Math.PI / 2 - half, -Math.PI / 2 + half);
    ctx.stroke();
  }
  dot(ctx, DARK, 1.3, 12, 19.8);
}

// A sign drawn by hand in a box of 24 in the middle of a square of box units.
@ComponentV2
struct Sign {
  @Param @Require side: number = 24;
  @Param box: number = 24;
  // What the sign is now: it is drawn again when this changes.
  @Param @Require what: string = '';
  @Param @Require draw: Draw = () => {};
  private settings: RenderingContextSettings = new RenderingContextSettings(true);
  private ctx: CanvasRenderingContext2D = new CanvasRenderingContext2D(this.settings);

  @Monitor('what')
  again(): void {
    this.redraw();
  }

  redraw(): void {
    const unit = this.side / this.box;
    this.ctx.clearRect(0, 0, this.side, this.side);
    this.ctx.save();
    this.ctx.scale(unit, unit);
    this.ctx.translate(this.box / 2 - 12, this.box / 2 - 12);
    this.ctx.lineCap = 'round';
    this.ctx.lineJoin = 'round';
    this.draw(this.ctx);
    this.ctx.restore();
  }

  build() {
    Canvas(this.ctx).width(this.side).height(this.side).onReady(() => {
      this.redraw();
    })
  }
}

// One of the two switches as a round button. Off, its symbol is struck
// through and the colours stay. The screen reader says a switch.
@ComponentV2
struct RoundSwitch {
  @Param @Require sign: (ctx: CanvasRenderingContext2D, colour: string) => void = () => {};
  @Param @Require title: string = '';
  @Param @Require on: boolean = false;
  @Param @Require able: boolean = false;
  @Param @Require tag: string = '';
  @Event press: () => void = () => {};

  // The accent of the theme, as a canvas takes it.
  colour(): string {
    const c = this.getUIContext().getHostContext()?.resourceManager.getColorSync($r('app.color.accent').id) ?? 0;
    return `rgb(${(c >> 16) & 255}, ${(c >> 8) & 255}, ${c & 255})`;
  }

  build() {
    Button({ type: ButtonType.Circle, buttonStyle: ButtonStyleMode.NORMAL }) {
      Sign({ side: 24, what: `${this.on}:${this.colour()}`, draw: (ctx: CanvasRenderingContext2D) => {
        this.sign(ctx, this.colour());
        if (!this.on) {
          line(ctx, this.colour(), 2.4, [[4, 4], [20, 20]]);
        }
      } })
    }
    .id(this.tag)
    .width(48)
    .height(48)
    .backgroundColor($r('app.color.surface'))
    .accessibilityText(this.title)
    .accessibilityRole(AccessibilityRoleType.TOGGLER)
    .accessibilityChecked(this.on)
    .enabled(this.able)
    .opacity(this.able ? 1 : 0.4)
    .onClick(() => {
      this.press();
    })
  }
}

// The globe for sync over the internet, the power symbol for CBB on this
// device. While CBB is off the globe waits, pale, and keeps its position.
@ComponentV2
export struct SyncSwitches {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Event press: (button: string) => void = () => {};

  // The button of a switch as it stands now.
  internet(): string {
    return this.screen.home?.internet ? HM.internetOff : HM.internetOn;
  }

  power(): string {
    return has(this.screen, HM.on) ? HM.on : HM.off;
  }

  build() {
    Row({ space: 10 }) {
      RoundSwitch({
        sign: globe, title: t('main_switch_away'), on: this.screen.home?.internet === true, able: can(this.screen, this.internet()), tag: this.internet(),
        press: () => {
          this.press(this.internet());
        }
      })
      RoundSwitch({
        sign: power, title: t('app_name'), on: this.screen.home?.on === true, able: can(this.screen, this.power()), tag: this.power(),
        press: () => {
          this.press(this.power());
        }
      })
    }
  }
}

// How the exchange stands, as one symbol on a circle: green signal bars, a
// yellow house while only the local network is on, Wi-Fi in a red prohibition
// sign while CBB is off, Wi-Fi with a red "!" while something is wrong. The
// colours are the same in every theme, and in the other phones' apps.
@ComponentV2
export struct ConnectionMark {
  @Param @Require mark: cbb.api.v1.HomeScreen.Mark = Mark.MARK_UNSPECIFIED;
  @Param side: number = 34;

  signs(): boolean {
    return this.mark === Mark.OFF || this.mark === Mark.TROUBLE;
  }

  draw(ctx: CanvasRenderingContext2D): void {
    switch (this.mark) {
      case Mark.LOCAL:
        line(ctx, YELLOW, 2.2, [[3, 11], [12, 4], [21, 11]]);
        line(ctx, YELLOW, 2.2, [[5, 10], [5, 20], [19, 20], [19, 10]]);
        break;
      case Mark.OFF:
        wifi(ctx);
        ctx.strokeStyle = RED;
        ctx.lineWidth = 2.6;
        ctx.beginPath();
        ctx.arc(12, 12, 16.6, 0, 2 * Math.PI);
        ctx.stroke();
        line(ctx, RED, 2.6, [[0.3, 23.7], [23.7, 0.3]]);
        break;
      case Mark.TROUBLE:
        wifi(ctx);
        dot(ctx, RED, 6, 12, 5);
        line(ctx, '#FFFFFF', 2, [[12, 1.9], [12, 5.8]]);
        dot(ctx, '#FFFFFF', 1.05, 12, 8.2);
        break;
      default:
        for (const bar of [[4, 17], [9, 13], [14, 9], [19, 5]]) {
          line(ctx, GREEN, 2.2, [[bar[0], 20], [bar[0], bar[1]]]);
        }
    }
  }

  build() {
    Stack() {
      // The signs draw in a box of 37, which the prohibition sign fills; the
      // bars and the house in a box of 24 inside it.
      Sign({ side: this.side, box: this.signs() ? 37 : 40.8, what: `${this.mark}`, draw: (ctx: CanvasRenderingContext2D) => {
        this.draw(ctx);
      } })
    }
    .backgroundColor(this.mark === Mark.LOCAL ? '#FFF1C7' : this.signs() ? '#FDE3E1' : '#DDF3E6')
    .borderRadius(this.side / 2)
    .clip(true)
    .id(`mark-${this.mark}`)
    .width(this.side)
    .height(this.side)
    .accessibilityGroup(true)
    .accessibilityText(markTitle(this.mark))
  }
}

// The question before this device syncs over the internet for the first time
// (HM8), over whatever screen asked for it.
@ComponentV2
export struct InternetQuestion {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Event press: (button: string) => void = () => {};

  question(): Question {
    const q = new Question();
    q.title = t('turn_sync_over');
    q.body = t('away_dialog_text');
    q.yes = t('away_turn_on');
    q.danger = false;
    q.tag = HM.agree;
    q.noTag = HM.decline;
    return q;
  }

  build() {
    Asked({
      question: this.question(), able: can(this.screen, HM.agree),
      confirm: () => {
        this.press(HM.agree);
      },
      refuse: () => {
        this.press(HM.decline);
      }
    })
  }
}

// What Home says at its top: the mark, where sync stands and its switches,
// over the question of HM8.
@ComponentV2
export struct HomeTop {
  @Param @Require screen: cbb.api.v1.IScreen = {};
  @Param problem: string = '';
  // "5 of 7 online".
  @Param online: string = '';
  @Event press: (button: string) => void = () => {};
  // The answer is given once, and the question goes at once with it.
  @Local asks: boolean = false;

  aboutToAppear(): void {
    this.asks = this.screen.home?.asks === true;
  }

  @Monitor('screen.home.asks')
  asked(): void {
    this.asks = this.screen.home?.asks === true;
  }

  // Why the switch of CBB is off, or how many devices are there.
  said(): string {
    return this.screen.home?.on === false ? offTitle(Number(this.screen.home?.offUntilMs ?? 0)) : this.online;
  }

  @Builder
  question() {
    InternetQuestion({
      screen: this.screen, press: (name: string) => {
        this.asks = false;
        this.press(name);
      }
    })
  }

  build() {
    Column({ space: 12 }) {
      Row({ space: 12 }) {
        ConnectionMark({ mark: this.screen.home?.mark ?? Mark.MARK_UNSPECIFIED })
        Text(this.said()).fontSize(14).fontColor($r('app.color.secondary')).layoutWeight(1)
        SyncSwitches({
          screen: this.screen, press: (name: string) => {
            this.press(name);
          }
        })
      }
      .width('100%')
      Problem({ screen: HM.screen, text: this.problem })
    }
    .width('100%')
    .bindSheet(this.asks!!, this.question(), { height: SheetSize.FIT_CONTENT, showClose: false, dragBar: false })
  }
}
