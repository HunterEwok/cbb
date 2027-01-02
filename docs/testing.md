<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Testing

For contributors, engineers, and security reviewers: how Connect Beyond Borders is tested from single
functions to physical devices, and which test level verifies each property. For per-component build
and test commands, see [Contributing](../CONTRIBUTING.md#development). For what each workflow on
GitHub checks, see [Releases and their checks](releases.md#checks-on-github). For differential and native fuzzing, see
[Differential fuzzing](differential.md).

## Levels

| Level | What it verifies | Where | When it runs |
|---|---|---|---|
| Static checks and lints | Formatting, linters, vulnerability scans, license compliance, workflow security, spelling, design tokens, translations, and repository rules | `check` and `advisories (Rust, Android, tray app)` jobs | Every pull request in CI |
| Unit tests | Individual packages, types, and functions meet their contracts | `*_test.go`, `cargo test`, `swift test`, `./gradlew -p kit test`, Qt host tests, Node host tests | Every pull request in CI |
| Interop vectors | Go, Rust core, Swift kit, and Kotlin kit agree on shared formats and rules | `testdata/interop` | Every pull request in CI |
| Differential fuzzing | Go and the Rust core produce identical verdicts on mutated inputs | `differential (Go, Rust)` job; nightly `differential, a fresh seed` | Every relevant pull request; nightly |
| Cross tests | The apps and the core agree through the real library | Phone kit tests through `cbb_core` and `ffi` | Every pull request in CI |
| Service tests | The real service with the ready-made group | `internal/service`, `member/tests` | Every pull request in CI |
| System tests | Built binaries on real operating systems: containers, sockets, clipboards, installers, and hook isolation | `mdns with avahi`, `packaging`, `windows installer`, `OpenWrt`, `test (freebsd)`, `test (linux/mips under qemu)`, `docker image`, `cbb (Rust), the optimized builds and the installers`, `a release build ignores the test hooks` | Every pull request in CI |
| App and firmware builds and tests | Phone, watch, desktop, and embedded targets build and pass automated tests on simulators, emulators, QEMU, and runners | `phone kit (Linux)`, `iPhone app`, `tray app`, `Windows app (screens and logic)`, `Windows app (build and WinUI)`, `Linux app (amd64)`, `Flatpak`, `Android app`, `Android app on an emulator`, `F-Droid build reproduces`, `Aurora app`, `HarmonyOS app (native module)`, `Aurora and HarmonyOS apps' code on the computer`, `phone core`, `the core on the ESP32`, `ZX Spectrum Next`, and the Mac app part of `test and build (macOS), homebrew, Mac app` | Every pull request in CI |
| Nightly deep checks | Native fuzzers, slow tests, Miri, AddressSanitizer, mutation testing, reproducible builds, branch coverage, and flakiness repeats | `.github/workflows/nightly.yml` | Nightly |
| Bench scenarios | Physical devices sync real copies over real networks | [The test bench's catalogue](../tools/bench/testbench-catalogue.md) | Before each release |

Run the local checks for every component a change touches before pushing (see
[Contributing](../CONTRIBUTING.md#development)). In CI, the `changes` job runs
`.github/ci-changes.sh` to determine which parts a pull request modifies, and only the jobs that
build or test those parts run. Changes to unrecognized paths, `.github/workflows/ci.yml`,
`.github/workflows/release.yml`, `.github/actions/*`, `.github/*.sh`, `.github/*.ps1`, `go.mod`,
`go.sum`, or `testdata/*` trigger all jobs. The `ci-ok` job aggregates every required job for branch
protection; skipped jobs count as passed because `main` already tested those unchanged files.

## Unit tests

- **Go**: `go test -race` runs on Linux x86-64 (`ubuntu-latest`), Linux ARM64 (`ubuntu-24.04-arm`),
  Windows (`windows-latest`), and macOS (inside `test and build (macOS), homebrew, Mac app`), with a
  32-bit x86 run (`GOARCH=386`) on `internal/group` and `internal/helper`, a
  big-endian 32-bit MIPS run under QEMU (`test (linux/mips under qemu)`), and a FreeBSD run
  (`test (freebsd)`). Test Go changes under `-race` on macOS as well as Linux because OS-specific
  race-detector issues can surface on only one platform.
- **Clock injection**: Go code takes time from the caller (`now time.Time`), so unit tests exercise
  lifetimes and renewals at exact boundaries without sleeping.
- **System integrations**: TPM tests run against `swtpm` (`member/src/tpm`, `internal/tpmkey`), the desktop agent's
  against `Xvfb`, a headless Sway and a private D-Bus (`member/tests/agent`), and the Mac's and Windows'
  pasteboard tests against the system's own.
- **Rust core and firmware**: `cbb_core` is `no_std`. Its unit tests run on the host, and the
  `the core on the ESP32` job cross-compiles `cbb_core` with TLS for ESP32-C6 (RISC-V) and ESP32-S3
  (Xtensa), builds the Arduino Nano ESP32 firmware (`esp32/`), and runs the firmware console, flash
  persistence, and TLS 1.3 self-test in Espressif's QEMU (`esp32/qemu-test.sh`).

## Interop vectors

`testdata/interop` holds JSON test vectors that keep Go, the Rust core (`cbb_core`), the Swift kit,
and the Kotlin kit aligned on shared encodings and rules:

- **Go-generated vectors** (`go-attest.json`, `go-release.json`, `go-release-envelopes.json`,
  `go-release-vapid.json`, `go-zxnext.json`, `media-names.json`): Written by Go tests with `-update` and verified by
  `cbb_core` (`core/src/vectors.rs`, `core/src/attest.rs`, `core/src/api/signed.rs`), the Swift kit,
  and the Kotlin kit. A Go test fails if a committed vector is out of date and prints the command to
  regenerate it.
- **A fixed vector**: `go-sekey-seal.json` holds a secret that a program in Go sealed in the format of
  the Secure Enclave ([Protocol](protocol.md), section 17). `member/src/sekey.rs` opens it.
- **Rust-generated and cross-checked vectors**: `seal-go.json` holds messages sealed by Go's
  `crypto/hpke`, and `seal-rust.json` holds messages sealed by `core/src/seal.rs` (regenerated with
  `CBB_UPDATE_VECTORS=1`); `core/src/seal.rs` opens both. `keyboard.json` is generated by `cbb_core`
  tests and checked by the phone kits. `strict.json`, `strict-files.json` and
  `strict-generated-1.json` cover manifests and release files.
- **External standard vectors**: `xwing-hpke-pq.json` (from `draft-ietf-hpke-pq-05`) is verified by
  `core/src/seal.rs`, and `nist-slh-dsa-sha2-128s.json` (NIST SLH-DSA-SHA2-128s) is verified by both
  `core/src/vectors.rs` and `internal/release/release_test.go`. Neither file is regenerated by tests.

Beside them, `testdata/cbor` covers each rule of the [CBOR profile](protocol.md#conventions),
`testdata/sheet` the recovery sheet and the object on a YubiKey, `testdata/arrangement` the order of
the tiles, `testdata/tls` a hash and a keyed hash for TLS, and `testdata/api` the [app API](api.md).
`testdata/agent` holds what the desktop's clipboard agent answers: how it reads copied files and
formatted text, puts a text in, names a saved file and types a character, and the clipboard formats,
bitmaps and keys of Windows and the Mac.

Any change to a form must update [Protocol](protocol.md), the vectors, and every implementation in the
same pull request.

[Differential fuzzing](differential.md) mutates vectors from `testdata/interop` and checks that Go
and the Rust core return identical verdicts; any disagreement is promoted to a
permanent vector.

## Cross tests

- **Phone kits and core**: `EngineTests` of the Swift kit (`apps/ios/CBBKit/Tests/CBBKitTests`) and
  `EngineTest` of the Kotlin kit (`apps/android/kit/src/test/kotlin/tools/cbb/kit`) open the engine
  through the real library of `ffi/`; the Aurora and HarmonyOS apps' tests on the computer do the
  same. The exchange itself is tested in Rust between the four devices of the ready-made group
  (`core/tests/bus.rs`, `ffi/src/engine/phone/tests.rs`).

- **The shared screens**: `cargo test -p cbb-screens` runs the examples in `screens/examples`, and looks for each secret
  of theirs in every output but the one that hands it on. `ScreenLogicTests` of the Swift kit drives the same library
  through its C functions.

## Service and system tests

- **Go service tests (`internal/service`)**: Start the built `cbb` with `cbb-helper` beside it as the
  host of the ready-made group of `testdata/bus` (`CBB_TEST_GROUP=host`, which only a build with the
  feature `testhooks` reads, puts its records into the state folder) and test the clipboard, secrets, quick actions, remote paste, updates
  and the control socket through real programs. `lan_test.go` starts up to three of the group's devices as services that
  connect to each other, and counts their connections.
- **Rust service tests (`member/tests`)**: Run `cbb service` and exercise the control and admin
  sockets with plain JSON (`member/tests/common/mod.rs`):
  - `control_contract.rs`: Verifies every operation replies once on the expected socket and that a
    broken client cannot stop the service.
  - `helper_faults.rs`: Runs a fake `cbb-helper` that crashes, hangs, or writes garbage.
  - `cli_commands.rs`: Exercises CLI commands against a fake service.
  - `next_link.rs`: Exercises `cbb next link` UART framing against a real echo server.
  - `agent/`: Runs `cbb agent` in a session of its own against a fake service: on X11 under Xvfb, on
    Wayland under the tests' own compositor and a headless Sway, and with the desktop's portals that
    the tests play on a private D-Bus. Copies, pastes, secrets, files and lost connections are checked
    from outside, as other programs of the session see them. Its X11 part also runs on FreeBSD
    (`test (freebsd)`). On Windows it runs in the session of the one who starts it, and overwrites the
    clipboard there only with `CBB_TEST_CLIPBOARD=1`. On a Mac it has a pasteboard of its own.
    The parts that no desktop shows are tested beside the code
    (`member/src/agent/tests`, `member/src/uinput/tests.rs`). The forms of the clipboard of Windows
    and the quick actions of a Mac are among them, so every system checks them.
- **Ports**: A test never looks for a free port and gives it to a program, since a connection of
  another test may take the port first. The program takes port 0 and says which one it got. For a
  program that cannot say it the test holds the port (`internal/porttest`,
  `member/tests/common/port.rs`).
- **Docker image (`tools/e2e/docker.sh`)**: Starts two containers of the image, checks that a
  container makes no group without `CBB_KEYS_IN_FILE`, and that each stops cleanly and starts again.
- **A server of one's own (`tools/e2e/server.sh`)**: `get.sh --server` on Linux, macOS, FreeBSD and OpenWrt in the
  installer jobs: an update keeps the link, wrong settings are told, and `uninstall.sh` leaves nothing.
- **Labels (`tools/e2e/labels.sh`)**: On a kernel with AppArmor or SELinux: who the service answers while it observes,
  enforces or is off, a program that gives itself the label, a second device, an update, a change that fails or has to
  wait, and that the system keeps `cbb` from nothing it needs. CI runs it on Ubuntu, and on Fedora in QEMU
  (`tools/e2e/labels-vm.sh`).
- **Labels on a real desktop (`tools/e2e/labels-desktop.sh`)**: By hand, with a person at the screen: the agent, the
  window with a real graphics card, the clipboard and GNOME's portal, all in `enforce`. It changes no firewall and no network.
- **Installer jobs**: `packaging`, `windows installer`, `OpenWrt`, `test (freebsd)`,
  `cbb (Rust), the optimized builds and the installers`, and the
  macOS installer steps in `test and build (macOS), homebrew, Mac app` install, start, verify,
  update, and cleanly uninstall the service on each target platform.

## The simulation

`core/tests/simulation.rs` runs the four devices of the ready-made group on the real core and the real
bus in one program. The network, the clocks, the random numbers and the disks are the simulation's
(`core/tests/sim`), and all of them come from one number: the same number is the same run, to the
last byte on the network.

In a run:

- **The network** loses, delays, repeats, reorders and damages messages, parts devices and joins them
  again, and sends old messages once more under any name.
- **The power** goes at any record, which is then on the disk whole or not at all. A disk is full for a
  while.
- **The device key** of one device is outside the bus; it signs, refuses, or says nothing for a while.
  In half of the runs that device is a phone whose platform says when it is locked, and which is
  unlocked for some seconds at times.
- **The group owner** changes the owner key, removes devices, also on the running host, and closes the
  group. The power goes during
  that too, and the owner refuses a signature and goes on later.
- **People** copy texts and hidden texts, change the settings and turn the exchange off.
- **Sessions** last an hour in most runs, and a day, as in a group of CBB, in the others.

All the time the simulation checks that a phone locked again keeps its session, and that no copy of
another device appears where the exchange is off. Then the network is quiet, and it checks:

- Every device of the group is in the same group state with the same settings, and the next copy
  reaches all of them and nobody else. A removed device says that it is removed, and a device of a
  closed group that the group is closed.
- The owner signed no two different things under one number, and the host sent nothing before the
  change and the copy of the group were saved.
- No device announced two different sessions under one number. No text of a copy and no private key of
  the owner, the recovery key among them, was in a message or in a record.
- No device asked for the time that is, over and over.

A second kind of run makes a group from nothing, with the power, the disk, the owner or the device key
failing. Such a group is whole and has a recovery key, or there is none and the device makes another one.
Its host then lives alone for days, among messages of another group, until the closure ends the group in
some runs. No key of the owner and no closure is in a record of the bus or on the network.

A third kind lets devices [join](bus-joining.md) that group: up to 11 of them, by each of the three ways. The person
types wrong digits, says no, closes the screen or removes a device; a stranger is at the door;
the power, the network and the disks fail. In every second run the group owner also lets what admins bring come in by
[their locks](bus-owner.md#the-locks-of-the-admins), and takes that back. The group never has a device that neither the person nor a lock let in, the
person is asked about one device at a time, and no secret of a code, no digits and no owner key is in
a message. When it is quiet, every device that is in gets the next copy, and three new ones join,
each by another way.

A fourth kind is the first one with a group that [moves](bus-owner.md#moving-the-group), up to six times,
to a member or to a device that was removed and comes in anew, while the former host runs or is off. The person
takes out devices, gives the move up, uses a recovery key from before or does not sign; the new host is lost before
another device has its copy, and the person makes the move again with every recovery key; the power or
the disk fails at the write, which leaves all the old records or has all the new ones. When it is quiet, there is
one host. A device it cannot bring over the changes of the owner key it missed is counted as left behind; every other
one follows the host, and a former host that follows has no owner key any more.

A fifth kind has devices far from each other, which meet only over a server with mailboxes, one of the person's own or one with the
limit of the project's. A device sleeps, starts again, or leaves the network at home; a connection to a server breaks in
the middle, the servers answer nobody for a while, and a stranger puts junk into a mailbox. In half of
the runs the host is lost for good, and a device that was never in the group takes its place. No command is done
twice, and what a device says of one is true. When all are awake, everybody gets the next copy.

A sixth kind invites devices from other networks, each over a server with mailboxes. The person makes invitations, cancels
them, says yes or no, or does not answer; two devices come with the same one, or one comes too late; the devices sleep,
lose their connection, restart, and lose messages. At the end every device is in the group and exchanges with the host, it
says why not with the right reason, or the host says that it was lost on its way in. No mailbox of an invitation is left
at the server. Then, with nothing lost, a second device hears that another one was first, and the first one hears the no.

In every eighth run of the first four kinds the owner key is in a [chip](bus-owner.md#an-owner-key-born-in-the-chip): a change waits
until the person confirms it or not, up to two days, while the group goes on and the power may go.

`cargo test` makes 40 runs of each kind and those that found a bug before. A longer series:

```sh
CBB_SIM_FIRST=1000 CBB_SIM_RUNS=1000 cargo test --release -p cbb-core --test simulation -- --nocapture
```

A failure names its number, prints what happened in the run, and how to repeat it:

```sh
CBB_SIM_RUN=1359 cargo test -p cbb-core --test simulation -- --nocapture
CBB_SIM_MADE=26 cargo test -p cbb-core --test simulation -- --nocapture   # of a new group
CBB_SIM_JOINED=30 cargo test -p cbb-core --test simulation -- --nocapture # of devices that join
CBB_SIM_MOVED=30 cargo test -p cbb-core --test simulation -- --nocapture  # of a group that moves
CBB_SIM_DISTANT=30 cargo test -p cbb-core --test simulation -- --nocapture # of devices far from each other
CBB_SIM_INVITED=30 cargo test -p cbb-core --test simulation -- --nocapture # of devices with an invitation
```

`engine/tests/moving/many.rs` moves a group six times in a run through the engine's processes, with its
threads, its disk and real connections. The person leaves at any step, does not confirm or has a used
recovery key; the disk fails or the power goes at any byte of the write; the host changes the group
meanwhile or is off; damaged and old copies lie beside the good one. After each move there is one host,
the others follow it, and copies go both ways. A number repeats what the people do, not the order in
which messages arrive. `cargo test` makes 3 runs. A longer series:

```sh
CBB_MOVES_FIRST=100 CBB_MOVES_RUNS=200 cargo test -p cbb-engine --features cpb,faults --test moving many -- --nocapture
```

A run of the core repeated by its number shows each message and the log lines between them as well. A bug it finds
gets two tests: its shortest form in `core/tests/troubles.rs` or `moving.rs`, and its number in `FOUND`,
`FOUND_MOVED` or `FOUND_DISTANT` in `core/tests/simulation.rs`. When the simulation learns something new, the numbers
mean other runs. Then undo each fix for a moment, find the first number that fails without it, and write
that one down.

## Running tests in parallel

Go runs packages in `go test ./...` concurrently, and Cargo runs tests within each test binary
concurrently. The tests of `internal/service` run one after another: each starts a service of its
own.

Other long CI jobs also split across runners where splitting shortens wall-clock time:

- **Rust workspace tests**: `cbb (Rust), the checks and the Raspberry Pi builds` and
  `cbb (Rust), the optimized builds and the installers` run alongside the test pipeline.
  `cbb (Rust), the build of the tests` compiles all tests once into a `cargo-nextest` archive; two
  `cbb (Rust) (1)` / `(2)` jobs partition the tests (`--partition hash:PART/2`, `.config/nextest.toml`,
  named when they run past a minute); and
  `cbb (Rust), the coverage` combines the profiles into `coverage-rust.json`.
- **iPhone and iPad UI tests**: `iPhone app (iPhone)` and `iPhone app (iPad)` run in parallel, each
  booting its simulator while building only the simulator Rust libraries for the runner's
  architecture (`ffi/bind.sh ios-sim`) and the arm64 one of the watch (`watch-sim`).
- **Android**: `Android app` runs the Kotlin kit tests before building and testing the Android and
  Wear OS apps in one job.
- **Cross-compilation**: `build (Linux, FreeBSD, Windows)` builds all Linux, FreeBSD, and Windows
  targets in one job because splitting it would not reduce overall CI latency.

To stay within the five-runner macOS concurrency limit, CI keeps macOS work compact:

- Changes that touch only Go skip `iPhone app` (`iosapp` in `.github/ci-changes.sh`), while the
  Swift kit's tests still run.
- Shorter macOS tasks share one runner in `test and build (macOS), homebrew, Mac app`: Swift kit
  tests, `go test -race`, macOS release archives and hook
  checks, Homebrew formula and installer tests, Mac app tests and `.pkg` verification, and
  `ffi/bind.sh ios` with the latest stable Rust, and `ffi/bind.sh watch` with its pinned nightly.
- `codeql-swift.yml` (Swift) and `codeql.yml`'s `analyze (go, macos)` (the Go files built only on
  macOS) run on every pull request alongside the other jobs and take the next free macOS runners:
  the ruleset of `main` merges a pull request only once Code scanning has CodeQL's results for
  every configuration `main` has.

Jobs with heavy Rust builds (`iPhone app`, `codeql-swift`, the Swift kit step of `test and build
(macOS), homebrew, Mac app` and its phone core step, `phone core (android)`, `service tests on the Rust cbb, the build`,
`cbb (Rust), the build of the tests`, and `Aurora and HarmonyOS apps' code on the computer`) cache
incremental artifacts per pull request via `.github/actions/rust-cache`. Pull requests do not share
caches with each other, and release and F-Droid builds compile from scratch.

## Before and beside CI

Test changes locally on every platform available before pushing:

- **Linux**: Rust and Go tests, service tests on the Rust `cbb`, and container e2e.
- **macOS**: Apple builds, unit tests, and `go test -race` on macOS.
- **Android and Windows**: Local Linux machines can build and unit-test Android apps, screenshots,
  lint, and F-Droid reproducibility; Windows machines run Windows Go/Rust tests and the installer.
  The Android emulator job (`Android app on an emulator`) requires hardware virtualization and runs
  in CI.

CI remains the merge gate (`ci-ok`).

## Time

Time-dependent rules that span minutes or days are tested with a controlled clock rather than real
wall-clock waits:

- **Rust core and bus**: they read no system clock; callers supply the time, so tests move it as they
  like.
- **Rust service (`member/src/uptime.rs`)**: The service reads wall time only through
  `uptime::wall_ms()` and running time through `uptime::now()`. `tools/repocheck` rejects direct
  `SystemTime::now()` calls elsewhere in `member/src` outside allowed non-rule files. A test build moves both
  clocks by the file `CBB_TEST_AHEAD_FILE` names. `cbb-helper` reads no clock.
- **Test bench (`go run ./tools/bench -cbb FILE time`)**: An ordinary build runs in containers whose
  date and time the bench sets with libfaketime, each its own: ahead, behind, in 1970, and changed
  under the running service.

## Power loss

Interrupted saves must leave either the complete previous state or the complete new state, and a
member must never act on state it has not finished saving:

- **Whole files (`engine/src/whole.rs`)**: The service (`files::write_atomic`) and the records of the
  group are saved by one function: write a temporary file, sync, rename. Tests inject faults at
  every byte and step, both abrupt process termination and OS errors, and verify that either the old
  or the new file remains intact. Leftover temporary files older than one hour are removed on startup by
  `files::sweep`.

- **Records of the group (`engine/tests/disk.rs`)**: A device of the ready-made group starts and copies
  while the power goes at one step after another. It starts again each time, is in its group, and no
  other device takes it for a copy of its key.

## Soak

`tools/soak/soak.sh` runs a small group for days on one Linux machine with Docker. Each member is a
container with an address of its own, joins as people let devices in, and finds the others by mDNS.
The stand checks that copies arrive on every member, kills the service of random members with
`SIGKILL` (never that of member 1, so that slow leaks surface), and checks that a restarted member
recovers intact. At the end of every hour two members copy at the same moment, and the whole group
must settle on one of the two. Several stands run at once, each with its own `SOAK_NAME`.

Two profiles are supported (`SOAK_PROFILE`):

- **calm** (default): 3 members; one checked text copy every 2 minutes; one random `SIGKILL` every
  10 to 60 minutes.
- **load**: 8 members; the calm schedule plus a 60-second burst of one copy per second every 10
  minutes (one in ten near the 1 MiB text limit, last copy verified on all members) and a random
  file up to 64 MiB every 30 minutes to one of them (verified there by SHA-256), with kills timed inside
  bursts. Runs under `nice 10` and pinned to one CPU core (`taskset`) so a calm stand beside it is
  not perturbed.

```sh
SOAK_FOR=3600 sh tools/soak/soak.sh run BINDIR   # one hour, with the log on the screen
SOAK_FOR=604800 sh tools/soak/soak.sh start BINDIR   # a week, in the background
sh tools/soak/soak.sh follow    # the log as it grows; status and verdict show what there is so far
sh tools/soak/soak.sh stop      # stops the stand and prints the log and the verdict
```

`BINDIR` holds `cbb` and `cbb-helper` as a release has them (musl: with glibc the memory seems to
grow). Every 10 minutes the log gets a line with the time run, copies, losses, restarts, and memory.
`stop` keeps the log beside the stand's folder, and after a `FAIL` the folder with the members' logs.

Every 24 hours, a summary line is written to `soak.log` with copies sent, checked, arrived, and
missed; kills and whole vs. broken restarts; checked-copy delivery percentiles (`p50`, `p95`, `max`
across the slowest member, plus per-member `p95`); peak RSS and open file descriptors; RSS and
descriptor floor movement; and disk growth rate. Because single RSS samples fluctuate with large
copies, memory and open files are evaluated using hourly floors (six samples at 10-minute intervals
after a 1-hour warm-up following start or restart), while single-sample metrics are printed as
`raw_*` for inspection.

`verdict` (and `stop`) reports `PASS` only when all fixed bounds hold:

- Zero missed copies: a checked text copy must reach all members within 60 s. A copy goes once, to the
  devices that are online, so after a kill the stand first waits until the member is connected to all.
  A file counts as missed unless `cbb send` says that it was delivered and the member saves it whole.
- Zero broken restarts.
- One copy in the whole group at the end of every hour.
- Delivery `p95` at most 10 s (`10000 ms`).
- No member's RSS floor grows by more than 1 MiB (`calm`) or 4 MiB (`load`) over its first window's
  floor, and no member's RSS floor rises for three consecutive windows (a rise being at least 64 KiB
  over the previous window).
- No member's open-file floor rises above its first window's floor.
- Combined member state, record, and log directories grow by at most 20 MiB per member per day
  (measured starting 6 hours after the first sample).

These bounds are fixed ahead of measurement: exceeding a bound is a defect, not a reason to relax the
limit. Soak reports record duration, commit, hardware (CPU architecture and core count logged by
`start`), copy and restart counts, delivery percentiles, memory and file-descriptor growth, and
verdict.

## Bench scenarios

Unit and CI tests cannot prove that a copy on a physical iPhone reaches a Windows PC across café
Wi-Fi. The test bench (`tools/bench`) verifies physical devices across every platform with a
[catalogue of cases](../tools/bench/testbench-catalogue.md) and a
[list of the product's functions](../tools/bench/testbench-functions.md) that the cases cover. Security cases block a release; cases
that cannot run remain on the list with a recorded skip reason.

`tools/bench/long.sh` starts the runs that take long on a Linux computer with Docker, each with one
command: it builds `cbb`, `cbb-helper` and the server `cbb-mailbox` as a release has them, goes on
without the terminal, and shows the log. The last line is the result. When a case in containers fails, the
report has the logs of the scenario's devices and what `cbb status` said on each, in `report/devices`: at most 5 MiB
of a log, from its end. One that shows an invitation, a key or a copied text is not kept, and fails a case of its own.

A case waits for an event, such as a copy that reached the other device, and its time limit only keeps it from
waiting for ever. Where the speed itself is the question (E12), a small control job runs beside `cbb` in the same
containers. A measurement in which the computer held the job up is made again, at most three times in all. When none
counts, the case says `BUSY` and why: it did not fail and did not pass, and the run ends with status 3 when nothing failed.

```sh
sh tools/bench/long.sh fleet                       # every scenario in containers
sh tools/bench/long.sh repeat G7-two-at-once 22    # one scenario 22 times
sh tools/bench/long.sh soak 24                     # the soak for a day; load and group beside it
sh tools/bench/long.sh follow fleet                # the log again; stop ends a run with its report
```

## App languages, accessibility, and screenshots

Every app is verified across all eight project languages (`zh`, `en`, `es`, `ru`, `ar`, `sw`, `he`,
`hi`) and for screen readers, large text, and keyboard navigation:

- **Static checks**: `tools/repocheck` verifies that every app string catalog, Android
  `strings.xml`, tray JSON, and CLI translation covers all eight languages, is complete, and
  preserves format placeholders. `tools/tokens -check` verifies WCAG AA contrast for every palette.
- **Tray app (`apps/desktop`, `TestWindow` in headless Chrome)**: Verifies all eight languages with
  no untranslated English, no clipped text, and no horizontal overflow; right-to-left layout in
  Arabic and Hebrew; accessible names for all controls; contrast across all ten palettes in light
  and dark themes; layout at 2x text size; and keyboard Tab focus across the header and Settings.
- **Windows app (`apps/windows/Tests`)**: Draws each example of the shared screens in English and Russian,
  compares its buttons with the logic's, and fails on a control without a name for screen readers. The whole
  window is walked on the engine's made-up groups and on two real services, where it makes a group, adds a
  second computer and sends a file. The tests draw with Uno Platform on Linux and with WinUI on Windows; a
  difference between the two shows only in the second job.
- **Linux app (`apps/linux/tests`, under Xvfb)**: Does the same in GTK, and plays the desktop for what stands
  around the window: its portals, notifications, tray and password store. The program itself runs there too,
  is started a second time with a link, and ends.
- **The app for the terminal (`console/tests`, `member/tests/ui_terminal.rs`)**: Draws the same examples on a
  terminal of 80×24 signs without colors and Unicode, compares the buttons, and presses the keys. `cbb ui` then runs in
  a real pseudo-terminal, where it gives the terminal back at its end and ends when the terminal goes away. The
  examples and the engine of the tests are those of the Linux app (`desk/testkit`).
- **Android (`LanguagesTest`, `AccessibilityTest` on Robolectric)**: Verifies Start and Settings
  screens in all eight languages with no truncated text or ellipsis, right-to-left layout in Arabic
  and Hebrew, accessible names, at least 48 dp touch targets, and no clipping at font scale 2.
- **iPhone and Mac (`ReadersUITests`)**: Launches each language with `-AppleLanguages`, checks
  rendered strings against the catalog, verifies right-to-left header layout on iPhone, and runs
  Xcode's accessibility audit (clipped text, labels, touch targets, and Dynamic Type at the largest
  accessibility size in English, Swahili, and Hindi on iPhone). Settings is audited as it opens, on the screen a person sees, as Apple's audit is meant
  to be run; its rows run on past the screen, and the audit steps the text up itself, so a row
  near the bottom edge, pushed past it by the rows above, counts as clipped although it wraps
  whole: clipped text within two rows of the edge is let through there, and the test then
  scrolls to the version at the foot of the list. A text the audit marks as clipped although
  it shows whole (at a larger size some letters, such as Hindi vowel signs or a Chinese closing
  quote, draw a little past the text's width; a padding does not help) is written with
  `Text.hairSpaced` (`apps/ios/CBB/Views/HairSpaced.swift`): a hair space on each side, read by
  VoiceOver without them. It goes only on a text the audit marks, never ahead of it, and the
  audit is never weakened for it. On iPhone and iPad, `ReadersUITests`
  also tests Home's legacy-group and member notice cards in English and Arabic using `-showcase
  -showcaseAlerts -showcaseNoDevices` (a group with no device tiles, since the audit counts text
  running past the screen edge as clipped), confirming that only a dismissable notice has a close button and that it hides no other. Text and iPhone button
  contrast is verified directly on captured screenshots (at least 4.5:1 between darkest and lightest
  pixels) because Xcode's built-in audit reports false contrast failures on high-contrast elements.
  Every UI test launches the debug build with `-noEntry`: nobody is there to pass the entry by
  face, finger or passcode, so the app opens as on a phone with no passcode.
  The unit tests run inside the app, started with `-noEntry -noIsland`: a Live Activity left by
  them makes iOS start the app once more, without arguments, just as the first UI test starts it.
  CI exports all `.xcresult` screenshots (`ios-screens-iPhone`, `ios-screens-iPad`, `mac-windows`),
  embeds English, failed-audit, and lost-tap screenshots in failed job logs (`.github/pictures.py`),
  and records failed iPhone test activities (`.github/activities.py`).
- **iPad (`PadUITests`, skipped on iPhone)**: Launches a debug build with `-showcase`
  (`apps/ios/CBB/App/Showcase.swift`, local fixture only) to verify the sidebar, detail card beside
  tiles, arrow keys, Escape (sent via `XCUIKeyboardKey.simulatorEscape`, `U+241B`), Settings,
  Command-1, portrait layout, Arabic right-to-left card placement, and largest-text clipping.
  On both, `-showcaseConnection` with `local`, `off` or `trouble` sets the state of the connection
  mark, which a test reads in each state, light and dark.
- **The shared screens (`ExamplesUITests`, iPhone and Mac)**: Launches a debug build with `-screenExamples` and the
  path of a file in `screens/examples` ([The shared screens](screens.md#the-examples)), goes through its screens in
  English and Russian and checks each button. On the iPhone and iPad it also goes
  through the steps at the largest text in Spanish and, in the dark, in Hindi, and no text is cut.
  Only a step that fails leaves a picture, as in the Mac's `ScreenPicturesTests`. To look the screens
  over, run `TEST_RUNNER_CBB_PICTURES=1 xcodebuild test ...`: then every step leaves one.
- **iPhone Home (`PhoneHomeUITests`, skipped on iPad)**: Launches the same `-showcase` group with
  the tiles in every language and opens a device's card in English, attaching each screen
  (`phone-home-<language>`, `phone-card-en`) for the App Store's iPhone screenshots. It also checks
  that Home's header keeps one layout from the smallest text size to the largest: the audit steps
  through the sizes, and reports a text whose view a change of layout replaced as clipped. A switch
  drawn as a symbol (`RoundSwitch`) names itself by an accessibility label, since the audit also
  counts a text it only holds for VoiceOver.
- **Apple Watch (`-showcase`)**: The watch app's debug build launched with `-showcase` lists the
  same made-up group without a paired iPhone, for the App Store's watch screenshots;
  `-showcaseConnection` works as on the iPhone.
- **Android store pictures (`StoreScreenshotsTest`, `TvStoreScreenshotsTest`,
  `TabletStoreScreenshotsTest`, only with `CBB_STORE_SCREENSHOTS` set)**: Draws
  Home, a device's details and Settings on a phone, a TV and a tablet with the same made-up group (`AppModel.showcase`, which
  reads no live group), in English and Russian, under Robolectric's native
  graphics into fastlane's `images`.
- **iOS CI image**: `iPhone app` runs on GitHub's `xcode-27` image with Xcode 27.2 and the latest
  iOS runtime so clipped-text audits handle Devanagari conjuncts and Chinese punctuation accurately.
- **Other big screens**: Android `TabletHomeTest` verifies sidebar section state across restarts.
  HarmonyOS ArkTS is compiled and linted by `apps/harmony/check.sh`, and `walk.test.cjs` tries its
  sidebar, keys, and drops.

Pixel screenshot comparisons run where rendering is deterministic across machines: the tray app on
Linux with Noto fonts (`fonts-noto-core`, `fonts-noto-mono`, `fonts-droid-fallback`) and Android
screens under Robolectric native graphics (`ScreenshotTest`). Up to 0.3% differing pixels are
tolerated for font-smoothing differences across browser builds; actual and diff images are CI
artifacts (`tray-screenshots`, on failures `android-screenshots`). Simulator screenshots vary by
Xcode and iOS release, so iPhone and Mac screenshots are attached for visual review rather than
pixel-diffed.

After intentional UI changes, regenerate and inspect reference screenshots before committing:

```sh
cd apps/desktop && CBB_UPDATE_SCREENSHOTS=1 go test -run 'TestWindow/screenshots' .
cd apps/android && ./gradlew :app:recordRoborazziFullDebug
```

Tray screenshot references match CI's Linux Chrome build; if a local Chrome version differs by more
than 0.3%, verify the local screenshots visually and adopt the reference images from the CI job's
`tray-screenshots` artifact. It holds every picture that differs at all, from a green run too: replace
each one whose words or parts changed.

### Dangerous screens

`TestWindow/dangerous screens` (`apps/desktop/dangerous_test.go`) renders every security-critical
tray screen in all eight languages into a single HTML review sheet with captions: what joining
allows, this computer's code, invitation fingerprint comparison, removing a device, promoting an
admin computer, the closed group's alert, moving the group
with the recovery key, lost-group warnings, closing the group and leaving the closed one. `DangerousScreensTest` on Android Robolectric
contributes the Android invitation fingerprint, removing a device, closing and leaving the group, and
the recovery sheet's screens.

This sheet is for human and native-speaker review before a release and is not pixel-compared. CI
draws both on every run and uploads them as the artifacts `dangerous-screens` and
`dangerous-screens-android`. For one sheet with both, run Android first, so that the tray test embeds
its images:

```sh
export CBB_DANGEROUS_SHEET=/tmp/sheet
(cd apps/android && ./gradlew :app:testFullDebugUnitTest --tests 'tools.cbb.DangerousScreensTest')
(cd apps/desktop && go test -run 'TestWindow/dangerous' .)
```

iPhone screens are not yet included in the combined sheet.

## Coverage

CI measures line or statement coverage per component (and branch coverage where supported) and
publishes a summary table in the `coverage` job. `tools/coverage` aggregates reports and fails CI if
any row drops more than 1 percentage point below its floor in `tools/coverage/floor.json`.

Targets above the floors emit warnings without failing CI:

- **Lines / statements**: 90% (`-target 90`)
- **Branches**: 80% (`-branch-target 80`), and 90% for protocol cores (`-core-branch-target 90`)

Floors only rise as coverage improves, locking in gains. Test-only Rust modules compiled under
`#[cfg(test)]` (listed in `rustTestOnly` in `tools/coverage/main.go`: `vectors.rs` and `verdicts.rs`) are excluded from product line totals.

Branch rows appear as `PART/branches` where the toolchain reports them: JaCoCo for Kotlin,
`llvm-cov` for Swift, and the nightly `rust core, branch coverage` job for `cbb_core` (which
requires nightly Rust). Go reports statement coverage only.

Below the coverage table, `tools/coverage` enforces two hard gates that fail CI immediately:

- **Closed audit findings (`-audit testdata/audit/closed.json`)**: Every closed security audit
  finding lists one or more regression tests by opaque ID; removing a listed test fails the gate.
  If a test is removed along with the feature it tested, update its entry to the replacement named
  in `tools/repocheck/removed-tests.txt`.
- **Mutation survivors (`-mutants`)**: Every surviving mutant must be explicitly listed in
  `tools/mutants/missed.txt` (enforced nightly via `tools/mutants/check.sh`).

| Part | What counts | Measured by |
|---|---|---|
| `go` | Statements in `cmd/` and `internal/`, excluding `third_party/` and test-fake packages listed in `testFakes` (`tools/coverage/main.go`) | `go coverage` (cross-package `-coverpkg`, Avahi mDNS), `service tests on the Rust cbb` (`cover-go-service.out`), and per-OS profiles from `test` and macOS `go test` |
| `go-core` | Statements in `internal/group` | Same profiles as `go` |
| `go-tray` | Statements in `apps/desktop` | `go test -coverprofile` in `tray app (ubuntu-latest)` (including `TestWindow` in headless Chrome) |
| `rust-core` | Lines in `core/src`, excluding `third_party/`, `rustTestOnly` and the part on the bus | `cargo llvm-cov nextest` across the two `cbb (Rust)` shards, merged by `cbb (Rust), the coverage` |
| `rust-bus` | Lines in `core/src/bus.rs` and `core/src/bus/` | Same as `rust-core` |
| `rust-mailbox` | Lines in `mailbox/src` | Same as `rust-core` |
| `rust-member` | Lines in `member/src`, excluding `rustTestOnly` (Rust tests alone) | Same as `rust-core` |
| `rust-desk` | Lines in `desk/src` that the workspace's tests or the Linux app's run | LCOV of `rust-core`'s and `rust-linux`'s runs together |
| `rust-console` | Lines in `console/src` | Same as `rust-core` |
| `rust-linux` | Lines in `apps/linux/src` | `apps/linux/test.sh` (llvm-cov) in `Linux app (amd64)` |
| `rust-service` | Lines in `member/src` from Rust member tests and Go service tests combined | `cargo llvm-cov` in `service tests on the Rust cbb` |
| `swift-kit` | Lines (and branches) in `apps/ios/CBBKit/Sources`, excluding the generated app API messages (`Sources/CBBAPI`) | `swift test --enable-code-coverage` in `test and build (macOS), homebrew, Mac app` |
| `kotlin-kit` | Lines (and branches) in `apps/android/kit`, excluding the generated app API messages (`src/generated`) | JaCoCo in `Android app` |
| `kotlin-watch` | Lines (and branches) in `apps/android/shared` (`WatchState` and shared design) | `createDebugUnitTestCoverageReport` (JaCoCo) in `Android app` |
| `js-tray` | Lines in `apps/desktop/frontend` scripts | Browser coverage under `TestWindow` (`CBB_JS_COVERAGE`, LCOV) in `tray app (ubuntu-latest)` |
| `csharp-windows` | Lines in the Windows app's C# (`apps/windows/Core`, `App/Ui` and `App/Views`, without the generated messages and `App/Shell`, which only runs on Windows) | `apps/windows/test.sh` (Cobertura) in `Windows app (screens and logic)` |
| `cpp-aurora` | Lines in the Aurora app's C++ (`apps/silica/src`, without the generated messages, `main.cpp`, the key store in OP-TEE and the shells of the systems) | `apps/silica/tests/qt/run.sh` (Qt 5 + `gcovr` LCOV) in `Aurora and HarmonyOS apps' code on the computer` |
| `ets-harmony` | Lines in HarmonyOS phone model, core, and common ArkTS (`apps/harmony/entry/src/main/ets`) | `apps/harmony/nodetest/run.sh` (compiled TypeScript + Node test runner against host `libcbb_ffi.a`) in `Aurora and HarmonyOS apps' code on the computer` |
| `ets-harmony-watch` | Lines in HarmonyOS watch ArkTS (`apps/harmony/wearable/src/main/ets`) | `apps/harmony/nodetest/run.sh` with `watch.test.cjs`, `wear.test.cjs` and `pages.test.cjs` in `Aurora and HarmonyOS apps' code on the computer` |

Tests too slow for pull requests carry `#[ignore]` with a reason and run nightly in
`the core's slow tests`: the constant-time comparison of secrets (`core/src/secret.rs`, Welch's t-test
on one thread; excluded from `cfg(coverage)` builds, whose instrumentation slows only the measured
crate).

Coverage is a diagnostic signal, not proof of correctness: executing a line without asserting its
effect raises the percentage without catching bugs.

To measure Go coverage locally:

```sh
go test -coverpkg=./cmd/...,./internal/... -coverprofile=cover.out ./cmd/... ./internal/...
go run ./tools/coverage -go cover.out -floor tools/coverage/floor.json
```

To measure `rust-service` coverage locally on Linux:

```sh
eval "$(cargo llvm-cov show-env --sh)"
cargo llvm-cov clean --workspace
cargo test --release -p cbb-member && cargo build --release -p cbb-member -p cbb-mailbox --features cbb-member/testhooks
CGO_ENABLED=0 go build -tags testhooks -o target/release/cbb-helper ./cmd/cbb-helper
CBB_TEST_RUST_SERVICE=$PWD/target/release/cbb go test ./internal/service
cargo llvm-cov report --release --json --summary-only --output-path service.json
go run ./tools/coverage -llvm rust-service=service.json -floor tools/coverage/floor.json
```

## Firmware size

Small devices link only the `cbb_core` modules they call, so flash footprint is measured on linked
binaries. `tools/size` (`cbb-size`) builds for ESP32-C6 RISC-V (`riscv32imac-unknown-none-elf`,
release profile) with opaque inputs that prevent dead-code elimination; it is never executed.

`sh tools/size/size.sh` builds an empty binary, one binary per feature (`p256`, `json`,
`seal`, `tls`, `bus`), one binary with all of them (`all`), and one binary calling the full
C ABI entry point (`api`). For each build, it sums flash sections (`.text`, `.rodata`, `.data`,
`.sdata`, `.srodata`), computes the delta over the empty binary, and compares against
`tools/size/baseline.txt`. Because features overlap, individual deltas do not sum to `all`.

The `the core on the ESP32` CI job runs `size.sh` on every Rust change, appends the table to the job
summary, and fails if `all` grows more than 10% over baseline. Intentional size increases update
`tools/size/baseline.txt` in the same pull request with `sh tools/size/size.sh -update`.

## Unsafe code

`cbb_core` forbids unsafe code (`#![forbid(unsafe_code)]` in `core/src/lib.rs`). Unsafe code lives
only in `member/src` and `mailbox/src` (OS syscalls) and `ffi/src` (C ABI entry points) and is checked nightly in
`.github/workflows/nightly.yml`:

- **Miri (`miri (the C functions of ffi, part 1/8)` and on)**: Runs
  `cargo +nightly miri nextest run --locked -p cbb-ffi --lib` with Miri's isolation off, as the phone's
  engine keeps files, to validate FFI pointer handling. Miri is slow, so each test has its own process and
  each part runs a share of them. It has no networks to ask for and no multicast: the phone's engine gets
  one fixed network there and no mDNS.
- **AddressSanitizer (`address sanitizer (the Rust cbb and ffi)`)**: Runs Rust tests for
  `cbb-member` and `cbb-ffi` and runs `go test -timeout 60m ./internal/service`
  against an ASan-instrumented `cbb` binary, covering OS syscalls that Miri cannot execute.

## Go linters

The check job runs `golangci-lint` with the linters of [`.golangci.yml`](../.golangci.yml):
`errcheck` (every error is handled or dropped on purpose with `_ =`), `errorlint` (errors wrapped
with `%w` and compared with `errors.Is` and `errors.As`), `exhaustive` (a `switch` on an enum names
every value or has a `default`), `bodyclose` (every HTTP response body is closed) and `gosec` with
`G115` (a narrowing integer conversion is bounded first, or carries `//nolint:gosec // G115:` with
the reason). Each such comment is listed in [`exceptions.toml`](../exceptions.toml).

The tests of `internal/service` fail when a goroutine outlives them: their `TestMain` runs
[`internal/leakcheck`](../internal/leakcheck/leakcheck.go), which uses `goleak`.

## Mutation testing

Coverage shows that code ran; mutation testing checks whether tests catch deliberate bugs (such as
dropped checks, boundary shifts like `<` to `<=`, or early returns). The nightly workflow runs
`cargo mutants` and `gremlins` on parsers of untrusted input:

- `mutants-rust`: Mutates `core/src/strict.rs` across 8 shards.
- `mutants-service`: Mutates `core/src/seal.rs` (`--lib`) and `member/src/control.rs` across 4
  shards each.
- `mutants-go`: `gremlins` mutates the Go readers of network input (`internal/mdns` and the TV remotes' wire code). Each package has a floor for the share of its mutants the tests
  catch (its efficacy), set just under what they catch today; falling below it fails the job. Raise
  a floor when new tests catch more.

Each shard runs `tools/mutants/check.sh` against `tools/mutants/missed.txt` (ignoring line and
column numbers) and fails on any unlisted surviving mutant. Write a test to kill each new survivor;
if a mutant is strictly equivalent and unobservable to callers, document why in
`tools/mutants/missed.txt`.

A mutant can make a loop endless and take memory until the machine stops. `mutants-service` and `mutants-go`
give each test process 4 GiB (`prlimit --data` and `ulimit -d`), so the mutant dies and counts as caught. The
tests of the whole core, which `mutants-rust` runs, need more than that by themselves.

To run mutation testing locally:

```sh
cargo mutants --in-place -p cbb-core -f core/src/strict.rs
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER="prlimit --data=4294967296"
cargo mutants --in-place -p cbb-core -f core/src/seal.rs --cargo-test-arg=--lib
cargo mutants --in-place -p cbb-member -f member/src/control.rs
tools/mutants/check.sh mutants.out/missed.txt tools/mutants/missed.txt
ulimit -d 4194304
GOFLAGS=-count=1 go tool -modfile=.github/tools/go/go.mod gremlins unleash --workers 2 --timeout-coefficient 30 ./internal/mdns
```

`GOFLAGS=-count=1` keeps gremlins' first, timed run out of the test cache: every mutant's run is
timed against it, and a cached run makes them all time out.

## MobSF

The `mobsf` job scans the release APKs the `android` job builds (the full, F-Droid and Wear OS
apps, shrunk as a release's) with MobSF, the Mobile Security Framework, running beside the job
(its image pinned by digest in `ci.yml`). CI holds no release key, so the job first signs the APKs
(v2 and v3, as a release's) with a key it makes and throws away; an unsigned APK would stay a
finding. [`tools/mobsf`](../tools/mobsf/main.go) uploads each
APK through MobSF's API, keeps the report and scorecard as the job's artifact `mobsf-reports`, and
fails on a finding of high severity that [`exceptions.toml`](../exceptions.toml) does not list
(kind `mobsf`), or on a listed one no APK shows any more. Each listed finding says why it stays;
today both are in native libraries built without a stack protector: the Rust core
and JNA's. To run it locally:

```sh
docker run -d -p 8000:8000 -e MOBSF_API_KEY=local opensecurity/mobile-security-framework-mobsf:v4.6.9
MOBSF_API_KEY=local go run ./tools/mobsf -out /tmp/mobsf app-full-release.apk app-fdroid-release.apk
```

### MASVS

How the Android app meets each group of OWASP's Mobile Application Security Verification
Standard (MASVS 2), checked by hand against the code and by the MobSF scan above:

| Group | How the app meets it |
|---|---|
| STORAGE | The device's key lives in the Android Keystore, in StrongBox where the phone has it, else the TEE (`Keys.kt`); the group's state stays in the app's private storage, and no backup or device transfer takes it (`allowBackup="false"`, `data_extraction_rules.xml`). A copy lives minutes (5 by default, a secret 60 seconds). |
| CRYPTO | All cryptography is the Rust core's ([cryptography](cryptography.md)): standard algorithms from audited crates, no key in the code, random numbers from the system. |
| AUTH | A device joins by a QR code or eight digits, and the person at the main device confirms it ([joining](bus-joining.md)); the main device's key needs the screen lock, and a phone without one is refused as the main device. |
| NETWORK | Every connection is the core's TLS 1.3 to a peer checked by its pinned key, never by the system's certificate authorities alone; the app allows no cleartext traffic (Android's default for its target version), and MobSF finds nothing in its network setup. Push bodies are sealed end to end. |
| PLATFORM | Exported components: the main activity, Share's activity (which asks before it sends), the Quick Settings tile and the accessibility service (each behind the system's permission), and UnifiedPush's receivers in the F-Droid build. Screens with secrets set `FLAG_SECURE`. |
| CODE | Dependencies are pinned and verified (Gradle's verification metadata and lock files), watched by Dependabot and OSV-Scanner; Kotlin's warnings are errors; R8 removes the libraries' unused code ([apps](apps.md#shrinking)); the minimum Android version is 10. |
| RESILIENCE | Not a goal: the app is open source and reproducible, and its security rests on keys, not on hiding code, so it neither obfuscates nor detects rooted phones. |
| PRIVACY | No trackers or analytics (MobSF finds none of its 432), no account; the app asks for each permission where it is used, and push through `cbb.tools` is off until the user agrees ([design](design.md), "Push"). |

## Not tested yet

Components built and tested in CI that have not yet run on physical hardware are listed in
[README status](../README.md#status) and [Platform parity](parity.md#on-real-devices) (including
physical Windows PCs, physical Android phones and hardware attestation, HarmonyOS phones, FreeBSD,
OpenWrt, Sailfish OS, Wear OS, Linux tray app, and physical ESP32 boards). Do not treat those
platforms as hardware-verified until the test bench has run on them.

## Warnings

The code builds without warnings, and deprecated APIs are replaced as soon as their
replacement works on the oldest system an app supports. CI fails on a warning:

| Part | How a warning fails the build |
|---|---|
| Rust | `cargo clippy -- -D warnings` for the workspace and the builds CI makes besides (MIPS, musl, Windows, macOS, FreeBSD, the firmware); cargo's own warnings, such as a dependency no build uses (`cargo::unused_dependencies`), fail the step from its output, since the oldest Rust the crates declare has no `[lints.cargo]` |
| Kotlin | `allWarningsAsErrors` in every Gradle module; `-Pcbb.warnings=report` keeps them warnings for a local look. Wire's generated messages write a needless `!!` for a packed repeated field, so in the kit that one diagnostic (`UNNECESSARY_NOT_NULL_ASSERTION`) stays a warning |
| Gradle | CI's builds run with `--warning-mode fail`, so a deprecation Gradle will remove fails them |
| Swift, C | `SWIFT_TREAT_WARNINGS_AS_ERRORS` and `GCC_TREAT_WARNINGS_AS_ERRORS` for the debug builds in the iPhone and Mac apps' `project.yml` (a release is never held up by one); the kit's `swift test` with `-Xswiftc -warnings-as-errors` |
| Go | `go vet`, `staticcheck` and `golangci-lint` (CONTRIBUTING, "Go code", and [Go linters](#go-linters)); coverage builds name only the packages a test binary can cover (`COVERPKG_INTERNAL` in `ci.yml`), without Go's warning that nothing matched |

Where the replacement needs a newer system than the oldest one supported, the old call
stays with the narrowest suppression and a comment that says why and from which version
the new one works (`Keys.kt`: `canAuthenticate()` on Android 10).

Warnings from other people's code are not ours to fix and are listed here, each with
the reason: the ZX Spectrum Next toolchain's C, Wails's GTK calls in the tray's
`linux_cgo.c`, the HarmonyOS SDK's CMake files, the npm packages that `protobufjs-cli`
pulls in for `apps/harmony/api` (its newest release still needs `glob` 8), the
`x/tools` module `govulncheck` downloads, and actions' own Node warnings.

Once a week (Mondays) the nightly workflow's look-ahead jobs build with the next tools
with the same checks: clippy on the Rust beta (`ahead-rust`) and the kit and the Mac app
with the newest Xcode on the runner image, betas too (`ahead-apple`). A red look-ahead
is fixed before the tool ships. Other tools arrive with Dependabot's weekly updates, whose pull
requests CI checks the same way.

## Red tests

Every failing test is a real defect until its root cause is fixed. Never skip, disable, or retry a
failing test to make CI pass.

Tests requiring host capabilities (an X server, a Wayland compositor, IPv6 loopback, `swtpm`, or `uinput`)
may skip with an explanation on a developer machine, but fail in CI when the environment variable `CI`
or the explicit switch (`CBB_TEST_IPV6=1`, `CBB_TEST_UINPUT=1`, `CBB_TEST_X11=1`, `CBB_TEST_AVAHI=1`, `CBB_TPM_REQUIRED=1`) is set.

## Known failures

When an external platform defect causes a test step to fail with documented evidence, keep the test
running inside a strict expected-failure wrapper (such as `XCTExpectFailure` with `isStrict`) so
the test fails as soon as the external defect is fixed, tag it `KNOWN-ISSUE(<release>)`, and verify
the covered behavior manually until resolved. Only the maintainer approves entries.

No steps are currently marked as known failures.

## Unstable tests

An intermittent failure is a real bug (a race condition, an overly tight timeout, or an assumed
ordering). The nightly workflow runs `unstable tests` (10
repetitions of `internal/service` against `cbb` with `cbb-helper`) and `unstable tests (tray app)` (10 repetitions of `apps/desktop`), summarizing every
failing test and failure count. The hardware test bench also detects flakes via
`go run ./tools/bench -repeat 5 -scenario NAME fleet`, recording intermittent cases in `flaky.txt`. A pull request that changes the
iPad's arrow keys (`padkeys` in `.github/ci-changes.sh`) runs their test 20 times on a simulator in
`iPhone app (iPad keys)`, which fails when one run fails.

Track any test observed failing intermittently in the table below until its root cause is fixed:

| Test | Where | Observed rate | Known details |
|---|---|---|---|
| `TestWindow` | `apps/desktop` (Linux, Windows) | Rarely (~1 in 300 runs on Linux) | Chrome starts but does not expose its DevTools port within 30 s; on Linux the last log line appears ~5 s after launch following failed desktop-portal D-Bus calls. The test logs startup timing to the job summary and keeps the last 200 lines of Chrome `--v=1` output for diagnosis |
