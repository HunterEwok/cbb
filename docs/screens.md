<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The shared screens

For developers who write or change a screen of an app. Some screens have their logic once, in Rust, for every
app: what the person can press now, what the screen waits for, why a step failed, what the engine is asked next.
Each app draws them with its own system's controls. What a person sees and does is in
[the app scenario](scenario.md); the messages of the engine are on [The app API](api.md).

The logic has these screens, which the iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS apps draw:

| Screen | What it is | Its logic |
|---|---|---|
| MV | Move the group to this device, or restore it there | `screens/src/mv.rs` |
| AD, IN | Add a device, send an invitation | `screens/src/joining.rs` |
| JN, JI | Join a group, by a code or by an invitation | `screens/src/joining.rs` |
| CR | Create a group | `screens/src/create.rs` |
| LV | Leave the group, or close it | `screens/src/leave.rs` |
| FL | Files that came, files on their way | `screens/src/files.rs` |
| SF | The device that gets the files | `screens/src/send.rs` |
| DC, PS | A device: its actions, what waits for it, a paste on it | `screens/src/device.rs` |
| GC | Which devices keep a copy of the group | `screens/src/copies.rs` |
| NT | The notices of the group | `screens/src/notices.rs` |
| HM, WH | The switches and the connection mark of Home, and why it does not sync | `screens/src/home.rs` |
| SV | The server of the group | `screens/src/server.rs` |

## How it works

```
 the person          the app                    screens/               the engine
   presses ──► ScreenPress ──► take(ScreenInput) ──► ScreenOutput.requests ──► answers
   sees    ◄── draws       ◄── ScreenOutput.screens ◄── take(answer, event) ◄──┘
```

- **The crate `screens/`** (`cbb-screens`) has one function, `Screens::take`: an input goes in, and out come
  requests for the engine and the screens that changed, each whole. It has no thread, no clock, no network and no
  disk, and does not know the core: the same inputs always give the same outputs. One small file of the core is compiled
  into it, which reads the digits of a new device, so that no screen refuses what the core takes.
- **The messages** are in `api/proto/cbb/api/v1/screen.proto`. A `Screen` has a version, its buttons (a button that
  is not listed is not shown, `can` says whether it can be pressed), the problem of the last step, what it waits for,
  and its own content, such as `MoveScreen`.
- **The app** sends the requests to its engine, hands every answer and event back, and says when the engine is out of
  reach and when it is back (`EngineGone`, `EngineBack`). It adds no rule of its own: no "if this step, hide that
  button" in a view.
- **How it opens.** `ScreenOpen` says which screen, whether this device has a camera and shows it first, the
  `request` of a notice that the screen answers, and on an iPhone with a watch that its app `carries` a connection. While the
  screen says `carries` too, the app opens that connection. An open screen takes the code of a link as a press, as if it was scanned.
- **Where a process stands** comes in an answer or an event, whichever is first. The screen goes on with the later
  state and asks again when an answer is older than an event was.
- **Rights, reasons and limits** come from the engine. The logic does not work them out again.
- **A confirmation.** A button with `confirm` changes the group. On a phone the app has the person confirm it with their
  face, finger or code before it hands the press on. On a computer the service asks (`host.admin.confirm`).
  A screen with `now` names a button that the person pressed already by what they gave before, as an admin who scanned
  a code, or who chose the watch to add: the app presses it at once, with the same confirmation.
- **Texts** are the app's: it has one for each wait, each step and each error code that it words itself, in
  `apps/l10n`.

### Where it runs

| App | The library | Who hands it the engine's words |
|---|---|---|
| iPhone, iPad | in the core's library (`ffi/`) | `LiveGroup` |
| Android | in the core's library (`ffi/`) | `LiveGroup` |
| HarmonyOS | in the core's library (`ffi/`) | `Member` |
| Aurora OS, Sailfish OS | in the core's library (`ffi/`) | `Member` |
| Linux | in the app, as a Rust crate | `App` (`desk/src/model`), over the service's socket or from the core in the app |
| `cbb ui` in the terminal | in `cbb`, as a Rust crate | The same `App`, over the service's socket |
| Windows | in the app's library `cbb_ffi.dll` (`ffi/`) | `AppModel`, over the service's socket or from the core in the app |
| Mac | `libcbb_screens.a` alone (`ffi/bind.sh mac`), without the core | `MacModel`, over the control socket |

A computer's screens live in its app, not in the service: the service stays small, and a screen outlives a lost
connection to it. When the connection breaks, the screen says so, and it asks where the process stands once the
service is back.

The C functions are in `screens/include/cbb_screens.h`: `cbb_screens_take` gets bytes and gives bytes. In Swift,
`ScreenLogic` (`CBBKit/Sources/CBBScreens`) calls them and `ScreenStore` (`apps/ios/CBB/Screens`) hands the screens to
the views. In Kotlin they are `ScreenLogic` (`apps/android/kit`) and `ScreenStore` (`apps/android/app`),
in ArkTS `core/ScreenLogic.ets` and `model/ScreenStore.ets`, in C++ one class, `Screens` (`apps/silica/src/screens.h`), whose
screens QML reads as `app.screens.MV`, in C# `ScreenLogic` (`apps/windows/Core`), whose screens `AppModel.Screen` gives to the views, in the Linux app and the one for the terminal `App` (`desk/src/model`).

### A defect of the logic

A panic in `screens/`, or bytes that do not read, comes as `ScreenOutput.bug`, with its code (`screens/panic`,
`screens/bytes`) and the original text. It closes every screen; what the engine said of the group stays, so each opens
again. The app writes the defect to the log, takes the sheets away and says **Something in CBB broke, and the screen
closed. Open it again.** Where the details of errors are on, as in a debug build, the code and the original text stand
under it. In Swift, Kotlin and ArkTS this is `ScreenLogic.broke`, and `screensBroke` in each app's model; in C++ `Screens::broke` and `App::broke`.

### Keys and PINs

A press may carry a recovery key or a PIN, and a screen may carry a new recovery key. None of them stays in the
logic: what the person gave goes into one request, and the new key comes in one output. `cbb_screens_take`
overwrites its input and erases its own copies, and `cbb_screens_done` erases the output. A field with a secret is
marked in the schema, and no message of these goes to the log. The keys in the examples are made up.

## The names

`screens/names.json` names each screen and button by its row of the scenario: `MV6.saved` is the button "saved" of the
row MV6. Every app has the same names:

- as constants, which `go run ./tools/screens` writes for each language (`names::mv::NEW_KEY_SAVED`,
  `Screens.MV.newKeySaved`);
- as the accessibility identifier of the control (the test tag on Android), so a test finds it in any app;
- in the log and in a bug report.

`go run ./tools/screens -check` fails when a constant is out of date, when a row of the screen has no example, or when
an example or a button has no row.

## The examples

A file in `screens/examples` for each screen has, step by step, what goes in, what the engine is asked and what the screen then
is. A step that changes two screens at once, as SF does when it hands files to FL, has the second one under `also`.
`cargo test -p cbb-screens` runs them, and the apps draw them:

- A debug build of the iPhone or the Mac app that starts with `-screenExamples PATH` shows each screen of the
  file, one after another, without an engine; several paths stand with a colon between two.
- `ExamplesUITests` goes through them on the iPhone in English and Russian, checks that exactly the listed buttons are
  there and can be pressed when they should be.
- `ScreenPicturesTests` draws them as the Mac does, in a window that never shows: it takes no screen, mouse, keyboard or camera.
- Both leave a picture of a step that fails, and of every step when asked ([Testing](testing.md)).
- `ExamplesTest` does on Android what `ExamplesUITests` does on the iPhone, in a unit test without a device. `PagesTest` draws
  whole pages around them, on a phone, a tablet and a TV. With `CBB_SCREEN_PICTURES=DIR` both leave their pictures there.
- `examples.test.cjs` does it for HarmonyOS under Node: `arkui.cjs` stands in for ArkUI and builds what each view draws as
  a tree, in which the test finds the buttons by their names. `walk.test.cjs` goes through the whole app on the fake engine.
- `tests/qt/pages` does it for Aurora OS on the computer, in English and Russian: the app's real QML, with `tests/qt/modules` standing in for
  Silica. `tests/qt/walks` goes through the whole app on the fake engine, and on the real one where a test says so.

## How to add a screen

Take DC, the card of a device, as the example.

1. **The scenario.** Correct its rows in `docs/scenario.md` first: what the person presses, what happens, what each error
   says. The code follows them.
2. **The names.** Add the screen and its buttons to `screens/names.json`. A row that no example can show goes under
   `elsewhere` with the reason. Run `go run ./tools/screens`.
3. **The messages.** Add `DeviceScreen` to `Screen.content` in `screen.proto`, with what the view draws and nothing
   else, and what a press carries to `ScreenPress.with`. Write the code of each language anew
   ([The app API](api.md#the-generated-code-and-the-checks)).
4. **The logic.** Write `screens/src/device.rs` after `mv.rs`: `open`, `press`, `answer`, `event`, `gone`, `back`,
   `buttons`, `shown`. Hold it in `Screens` beside `mv`, with its own `For::Dc(Ask)`. Three rules keep it simple:
   - one request at a time, and only the engine's state after an answer moves the screen;
   - while an answer is pending, an event changes only what the screen waits for;
   - a press that does not fit the screen does nothing. A yes to a list carries the version that the person saw.
5. **The secrets.** What the messages carry in secret fields goes into `wipe.rs`, and its value into `secrets` of the
   examples: the test looks for it in all that the screens have. What a screen keeps for a later request, as a code until
   the engine has it, answers to `Screens::holds`, and the step of the example says so in `keeps`. Add each field to the
   tests of `wipe.rs`.
6. **The examples.** Write `screens/examples/dc.json` with the inputs: each row, each error, the engine gone at each step,
   a press that comes too late. `CBB_SCREENS_WRITE=1 cargo test -p cbb-screens --test examples` writes what follows from
   them; read all of it before you commit it.
7. **The texts.** Add them to `apps/l10n` in all eight languages and run `go run ./tools/strings`.
8. **The views.** Draw the screen from `SharedScreen` in `apps/ios/CBB/Screens`, which both apps compile, and leave to
   each app what differs: the sheet around it, the camera, the YubiKey. Give each control its name as the
   identifier, and add the file of examples to `ExamplesUITests`. On Android the view is a composable in
   `apps/android/app`, with the same name as the one in Swift, and `ExamplesTest` has the file. On HarmonyOS it is a struct in `components/` of `apps/harmony`,
   and `examples.test.cjs` has the file. On Aurora OS it is a page or a part of one in `apps/silica/qml/pages`, each button a
   `LogicButton` with its name, and `tests/qt/pages` has the file.
9. **The real engine.** Walk each path of the screen in `engine/tests/*/screens.rs`, where the app is
   `engine/tests/devices/app.rs`, or the one of `engine/tests/cpb/screens.rs` for several screens at once: it presses, and
   hears the engine's own events. The words of the engine in the examples
   are written by hand, so a screen can pass all of them and stand still on a phone. Where a computer's service says something in
   another way, as with [the two IDs of a process](api.md#one-process-in-several-programs), the same goes into a test of
   the service (`member/src/service/screens.rs`). Until then the screen is not done.
10. **The old code goes** in the same change.

### A new platform

It needs the library, the generated messages, the constants (a few lines in `tools/screens/names`), a small class as
`ScreenLogic` is, and the views. A program in Rust, such as the one for Linux, takes the crate as it is. The test
that draws the examples comes first: with it each screen is done when its pictures are right.
