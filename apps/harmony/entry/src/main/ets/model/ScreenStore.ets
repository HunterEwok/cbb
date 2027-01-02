// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The open screens of the shared logic (docs/screens.md), for the views.

import { cbb } from '../api/cbb';
import { Errors, Failure } from '../core/Errors';
import { button, Refusal, ScreenLogic } from '../core/ScreenLogic';

@ObservedV2
export class ScreenStore {
  // How many times a defect of the logic closed the screens.
  @Trace defects: number = 0;
  @Trace private shown: Map<string, cbb.api.v1.Screen> = new Map();
  @Trace private refusals: Map<string, Failure> = new Map();

  // Runs after a screen changed.
  changed: (screen: cbb.api.v1.Screen) => void = () => {};
  // Runs after a defect of the logic closed the screens; the log has it.
  broke: (why: Failure) => void = () => {};
  // Runs after the person did not confirm a button of a screen.
  refused: (screen: string, why: Failure) => void = () => {};

  private readonly logic: ScreenLogic;
  private readonly confirming: (button: string, work: () => Promise<void>) => Promise<void>;
  // The screens that open now, and the view that each open one is of.
  private opening: Set<string> = new Set();
  private views: Map<string, Object> = new Map();

  // confirming runs the work of the press of a button with what the person's
  // face, finger or code opened for it, and throws a Refusal when they did
  // not confirm.
  constructor(logic: ScreenLogic, confirming: (button: string, work: () => Promise<void>) => Promise<void>) {
    this.logic = logic;
    this.confirming = confirming;
    logic.changed = (name: string) => this.change(name);
    logic.broke = (why: Failure) => {
      this.defects++;
      this.broke(why);
    };
  }

  private change(name: string): void {
    const screen = this.logic.screen(name);
    if (screen === undefined) {
      this.shown.delete(name);
      return;
    }
    this.shown.set(name, screen);
    this.changed(screen);
    // The person pressed it already, by what they gave before.
    if (screen.now.length > 0) {
      this.pressing(screen.now, name);
    }
  }

  // The screen as it stands; undefined while it is not open.
  get(name: string): cbb.api.v1.Screen | undefined {
    return this.shown.get(name);
  }

  // Why the last press did not go to the logic: the person did not confirm it.
  unconfirmed(screen: string): Failure | undefined {
    return this.refusals.get(screen);
  }

  opens(name: string): boolean {
    return this.opening.has(name);
  }

  // With view the screen is that view's, which closes it as it goes.
  async open(open: cbb.api.v1.IScreenOpen, view?: Object): Promise<void> {
    const name = open.screen ?? '';
    this.shown.delete(name);
    this.refusals.delete(name);
    if (view === undefined) {
      this.views.delete(name);
    } else {
      this.views.set(name, view);
    }
    this.opening.add(name);
    try {
      await this.logic.open(open);
    } finally {
      this.opening.delete(name);
    }
  }

  // Returns once the engine answered all that followed from the press.
  async press(name: string, on: string, given: cbb.api.v1.IScreenPress = {}): Promise<void> {
    const pressed = button(this.shown.get(on), name);
    if (pressed?.can !== true) {
      return;
    }
    this.refusals.delete(on);
    if (pressed.confirm !== true) {
      await this.logic.press(name, on, given);
      return;
    }
    try {
      await this.confirming(name, () => this.logic.press(name, on, given));
    } catch (e) {
      const why = e instanceof Refusal ? e.failure : Errors.unexpected('', e as Object);
      Errors.log(`${name} was not confirmed: ${why.details}`);
      this.refusals.set(on, why);
      this.refused(on, why);
    }
  }

  // The same, for a view, which does not wait.
  pressing(name: string, on: string, given: cbb.api.v1.IScreenPress = {}): void {
    this.press(name, on, given);
  }

  async close(screen: string): Promise<void> {
    this.shown.delete(screen);
    this.refusals.delete(screen);
    this.views.delete(screen);
    await this.logic.close(screen);
  }

  // A view that shows the screen came.
  came(open: cbb.api.v1.IScreenOpen, view: Object): void {
    this.open(open, view);
  }

  // The view goes, and the screen with it unless another view opened it since.
  went(screen: string, view: Object): void {
    if (this.views.get(screen) === view) {
      this.close(screen);
    }
  }
}
