// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The shared logic of the screens (docs/screens.md) for the app: it gets what
// the person presses and what the engine says, sends the engine what follows,
// and has the screens as they stand. take is another function than the
// native module's only in the tests.

import native from 'libcbb_napi.so';
import { cbb } from '../api/cbb';
import { buffer, failureOf } from './Engine';
import { Errors, Failure } from './Errors';

// A failure that is thrown on the way of a press: work that runs the person's
// confirmation ends with it.
export class Refusal extends Error {
  readonly failure: Failure;

  constructor(failure: Failure) {
    super(failure.message);
    this.failure = failure;
  }
}

// The screens' library (screens/include/cbb_screens.h) in the native module:
// one for as long as the app runs. The bytes may have a key, so none stay.
function library(input: cbb.api.v1.IScreenInput): cbb.api.v1.ScreenOutput {
  const bytes: Uint8Array = cbb.api.v1.ScreenInput.encode(input).finish();
  const given = buffer(bytes);
  bytes.fill(0);
  try {
    const output = new Uint8Array(native.screensTake(given));
    // The message keeps views of these bytes (the ids of the devices), so they
    // are not wiped.
    return cbb.api.v1.ScreenOutput.decode(output);
  } catch (e) {
    const bug: cbb.api.v1.IError = {
      code: 'screens/bytes',
      kind: cbb.api.v1.Error.Kind.BUG,
      message: 'The screens\' bytes do not read.',
      details: String(e)
    };
    return new cbb.api.v1.ScreenOutput({ bug: bug });
  } finally {
    new Uint8Array(given).fill(0);
  }
}

export class ScreenLogic {
  // The open screens, by their names.
  private open_: Map<string, cbb.api.v1.Screen> = new Map();
  private readonly send: (request: cbb.api.v1.IRequest) => Promise<cbb.api.v1.Response>;
  private readonly take: (input: cbb.api.v1.IScreenInput) => cbb.api.v1.ScreenOutput;

  // Runs after a screen changed, with its name.
  changed: (name: string) => void = () => {};
  // Runs after a defect of the logic, which closed every screen: the app says
  // so (docs/screens.md, "A defect of the logic").
  broke: (why: Failure) => void = () => {};

  // send is the way to the engine: it takes a request with its operation set.
  constructor(send: (request: cbb.api.v1.IRequest) => Promise<cbb.api.v1.Response>,
    take: (input: cbb.api.v1.IScreenInput) => cbb.api.v1.ScreenOutput = library) {
    this.send = send;
    this.take = take;
  }

  screen(name: string): cbb.api.v1.Screen | undefined {
    return this.open_.get(name);
  }

  async open(open: cbb.api.v1.IScreenOpen): Promise<void> {
    this.open_.delete(open.screen ?? '');
    await this.gives({ open: open });
  }

  // Hands the press of a button on, and returns once the engine answered all
  // that followed from it: what a confirmation opened is needed until then.
  // given has what the person gave with it; the rest of it is set here.
  async press(button: string, on: string, given: cbb.api.v1.IScreenPress = {}): Promise<void> {
    const shown = this.open_.get(on);
    if (shown === undefined) {
      return;
    }
    given.screen = on;
    given.version = shown.version;
    given.button = button;
    await this.gives({ press: given });
  }

  // The person left the screen.
  async close(name: string): Promise<void> {
    this.open_.delete(name);
    await this.gives({ close: { screen: name } });
  }

  // An event of the engine, in the order they came.
  event(e: cbb.api.v1.IEvent): void {
    if (e.process || e.stateChanged || e.clipFilesArrived || e.clipFilesMoving) {
      this.later({ event: e });
    }
  }

  // The engine stopped, and runs again. What the app knows of its state goes
  // in before the second.
  engineGone(): void {
    this.later({ engineGone: {} });
  }

  engineBack(): void {
    this.later({ engineBack: {} });
  }

  // Takes the input at once, and sends what follows in its own time.
  private later(input: cbb.api.v1.IScreenInput): void {
    this.gives(input).catch((e: Object) => {
      Errors.log(`the screens: ${Errors.unexpected('', e).details}`);
    });
  }

  private async gives(input: cbb.api.v1.IScreenInput): Promise<void> {
    for (const request of this.given(input)) {
      // The engine counts its own.
      const id = request.id;
      let answer: cbb.api.v1.IResponse;
      try {
        answer = await this.send(request);
      } catch (e) {
        // The way to the engine, not the engine.
        answer = {
          error: {
            code: 'host/unreachable',
            kind: cbb.api.v1.Error.Kind.FAILED,
            message: 'CBB did not answer. Try again.',
            details: Errors.unexpected('', e as Object).details
          }
        };
      }
      answer.id = id;
      await this.gives({ answer: answer });
    }
  }

  private given(input: cbb.api.v1.IScreenInput): cbb.api.v1.IRequest[] {
    const output = this.take(input);
    if (output.bug) {
      const why = failureOf(output.bug, 'the screens');
      Errors.log(why.details);
      const names = Array.from(this.open_.keys());
      this.open_.clear();
      names.forEach((name: string) => this.changed(name));
      this.broke(why);
    }
    for (const s of output.screens) {
      const screen = s as cbb.api.v1.Screen;
      const known = problems(this.open_.get(screen.name));
      problems(screen).forEach((problem: cbb.api.v1.IError, lot: number) => {
        if (problem.code !== known.get(lot)?.code) {
          Errors.log(failureOf(problem, screen.name).details);
        }
      });
      this.open_.set(screen.name, screen);
      this.changed(screen.name);
    }
    return output.requests;
  }
}

// What a screen shows as not done, by the number of the files that did not go;
// 0 has why its last step did not work.
function problems(screen: cbb.api.v1.IScreen | undefined): Map<number, cbb.api.v1.IError> {
  const all: Map<number, cbb.api.v1.IError> = new Map();
  for (const g of screen?.files?.going ?? []) {
    if (g.problem) {
      all.set(Number(g.number ?? 0), g.problem);
    }
  }
  if (screen?.problem) {
    all.set(0, screen.problem);
  }
  return all;
}

// The button, where the screen has it.
export function button(screen: cbb.api.v1.IScreen | undefined, name: string): cbb.api.v1.Screen.IButton | undefined {
  return (screen?.buttons ?? []).find((b: cbb.api.v1.Screen.IButton) => b.name === name);
}

export function has(screen: cbb.api.v1.IScreen | undefined, name: string): boolean {
  return button(screen, name) !== undefined;
}

export function can(screen: cbb.api.v1.IScreen | undefined, name: string): boolean {
  return button(screen, name)?.can === true;
}
