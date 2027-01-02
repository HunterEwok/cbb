# Contributing

Connect Beyond Borders is developed by one maintainer. Thank you for your interest. For help
with using CBB, see [SUPPORT.md](SUPPORT.md).

## Issues are welcome

- **Bugs:** open an issue with the bug report form.
- **Ideas and questions:** open an issue with the feature request form.
- **Security problems:** do not open an issue; follow [SECURITY.md](SECURITY.md).
- **A commercial license:** open an issue with the commercial license form.

Forks and packages: see [BRAND.md](BRAND.md) for the icon, the name and official builds.

## Code contributions

Pull requests are not accepted at this time. This keeps the copyright of the whole project
with the maintainer, so the licensing stays simple and no contributor agreement is needed;
it is also what lets the maintainer offer a commercial license (see the
[README](README.md#license)).
If you have found a fix, please describe the problem and the idea of the fix in an issue.

Pull requests from forks are closed without review.

## Conventions

The maintainer follows these rules; they are written down to keep the history consistent.

- **English only** in code, comments, documentation, commit messages and issues; the apps'
  translations are the one exception.
- **License header.** Every Go file, except generated code and code copied from other
  projects, starts with:

  ```go
  // SPDX-License-Identifier: AGPL-3.0-only
  // Copyright (C) 2026 HunterEwok
  ```

  Scripts and other source files start with the same two lines in their own comment style.
  A file that cannot carry them, such as an image or a JSON file, takes its license from
  [REUSE.toml](REUSE.toml); `reuse lint` checks that every file has one.

- **Copied code** lives in its own directory below a `third_party` directory beside the
  code that uses it (`internal/third_party`, `core/src/third_party`,
  `member/src/third_party`), with its `LICENSE` and a `README.md` that names the source and
  version, which `repocheck` checks; its files keep their own
  copyright notices, and REUSE.toml names its copyright and license for the whole directory.

- **Pull requests.** Every change goes into `main` through a pull request and is merged with
  squash. `main` is protected.
- **Commit messages.** A short summary line in the imperative mood ("Add the pairing
  window"), then a blank line and the details, if any.
  Every author, committer and co-author is one of the addresses in `tools/prcheck`
  (the owner's GitHub address, `Claude <noreply@anthropic.com>`, GitHub's and Dependabot's):
  GitHub lists any other address as a contributor of its own, for good. The pull request's
  title and description become the squash commit's message, so they do not link to a
  conversation with an assistant (`claude.ai/...`) or name a model. Every commit is signed
  (main's ruleset requires a signature GitHub verified); never turn signing off for a commit
  (`git -c commit.gpgsign=false`). CI's `prcheck` workflow checks all three, again whenever
  the description is edited.
- **Changelog.** User-visible changes go into [CHANGELOG.md](CHANGELOG.md) under
  *Unreleased*.
- **Go code.** `gofmt`, `go vet`, `staticcheck`, `golangci-lint` (`.golangci.yml`) and
  `govulncheck` pass, and tests cover the change. An error is handled or dropped on purpose
  (`_ =`), never ignored, and a narrowing integer conversion is bounded first or says why it
  cannot overflow.
- **Tests.** A change keeps every test function of every language, running: one that replaces
  a test keeps its name, and a test does not skip where it did not (`t.Skip`, `#[ignore]`,
  `XCTSkip`, `@Ignore`, an `assume`). A test that only some builds leave out
  (`#[cfg_attr(…, ignore)]`) may do so once `exceptions.toml` lists it. `go run ./tools/repocheck -tests-since origin/main`
  lists the tests a branch lost or made skip, and CI runs it against the pull request's base.
  A test removed together with what it tests gets a line in
  `tools/repocheck/removed-tests.txt` in the same change: the file, the test and why.
- **Exceptions.** Every place that steps around one of the repository's own checks is
  listed in [exceptions.toml](exceptions.toml) with a reason and a review date: a test that
  skips or is left out (`t.Skip`, `#[ignore]`, `#[cfg_attr(…, ignore)]`, `XCTSkip`,
  `@Ignore`, an `assume`, with where it does run), a Rust `#[allow]` or `#[expect]`, a linter turned off in place
  (`nolint`, `lint:ignore`, `@Suppress`, `swiftlint:disable`, `shellcheck disable`, `noqa`),
  a comment that names a workaround, an advisory that OSV-Scanner lets pass, a dependency
  that Dependabot holds back, a git source that cargo-deny allows, and a CI step with
  `continue-on-error`. `repocheck` fails on a place the file does not list, on an entry
  with no reason, and on a review date that has passed; on that date the exception goes,
  its cause is fixed, or it gets a new reason and date. Generated code and code copied from
  other projects are not counted. `go run ./tools/repocheck -draft-exceptions` prints an
  entry for each new place, to fill in.
- **One bug, every client.** A bug found in one app or in `cbb` is looked for in every
  other client that has the same path: the iPhone, Mac, Android, Wear OS, HarmonyOS, Aurora
  OS and watch apps, `cbb` on computers and small devices, and the core and `ffi/` under
  them. The pull request that fixes it fixes every client that has it, or names those left
  and why.
- **Installers.** Every platform has the same three: a one-line `get` that downloads a
  release and checks it against `SHA256SUMS`, an `install` for an unpacked archive, and an
  `uninstall` that the install leaves on the machine. `get.sh` serves Linux and macOS,
  `get.ps1` Windows; CI runs each of them.
  The installers speak the user's language through `packaging/l10n.sh` (`say`, `sayerr`, `t`,
  `note`) and `packaging/windows/l10n.ps1` (`T`): a message is a constant printf format whose
  only directive is `%s`, with its values as arguments, and every catalog
  `packaging/l10n/<language>.tsv` (English text, a tab, the translation) translates it with
  its `%s` in the same order. `repocheck` checks both ways. The release puts the catalogs
  into `get.sh` and `get.ps1` (`packaging/l10n-embed.sh`), which run alone.
- **Documentation.** Each page says at the top who it is for and sits in its reader's part
  of [docs/README.md](docs/README.md), which `repocheck` checks: users' guides in plain
  words (`docs/guide`), administrators' pages (`docs/admin`), exact reference without the
  reasons (`docs/reference`), and the engineers' pages. A new command, flag or `CBB_*`
  variable goes into the reference in the same change. A change to the wire format changes
  [the protocol](docs/protocol.md), which is normative (MUST, SHOULD), its registries
  (section 19), the interop vectors and every implementation together
  ([testing](docs/testing.md)). [What is planned](docs/planned.md) names what is to come,
  and a design goes into [the design](docs/design.md) once it is built.

  How a page is written, after the
  [Google developer documentation style guide](https://developers.google.com/style) and
  [Diátaxis](https://diataxis.fr/) (one page serves one need: learning, a task, looking up a
  fact, or understanding why):

  - **Short first.** A page opens with who it is for and a paragraph that says what it
    holds; the details follow.
  - **At most 500 lines a page.** A page that grows past it is split into pages of one
    subject each. `repocheck` counts the lines of every page of `docs/` and the Markdown
    files at the top of the repository (the changelog aside); a longer page is listed in
    [exceptions.toml](exceptions.toml) (`long-page`) with the reason and the date by which
    it is split.
  - **One fact, one place.** A number, a rule or a list lives on one page; the others link
    to it.
  - **The current state only, in the present tense.** What was is in git and
    the changelog. A page states what holds and gives the reason in words. No file of the
    repository cites a decision by a number (`D-…`), which `repocheck` checks.
  - **Short sentences.** Most under 26 words, none over 40: split a longer one, or make a
    list.
  - **The project's words.** "Local network" and "internet", "admin", "main device" (`root`
    in commands), as in [the glossary](docs/reference/glossary.md) and the apps' termbase.

  `go run ./tools/docs`, which CI runs, checks the pages with Vale: Google's style
  (`tools/docs/third_party/Google`) and the project's rules (`tools/docs/styles/Cbb`). An
  error fails the check; a warning is counted by rule and by page (`-v` shows each one, and
  `go run ./tools/docs FILE...` checks only those pages). A rule whose warnings reach zero
  becomes an error in `tools/docs/vale.ini`, so the count only goes down.

  The users' guides (`docs/guide`) are also translated into every language of the website,
  in `site/docs/<language>/guide/<page>.md`: the same headings, links, pictures and code
  blocks as the English page, only the text translated. When you change a guide page, change
  its translations in the same pull request (or say in it which languages are left), then
  run `go run ./tools/site docs-sync`; `go run ./tools/site check -strict`, which CI runs,
  fails on a translation that follows an older page. The text inside the pictures of `docs/images` is
  translated in `tools/diagrams/l10n/<language>.json`; `python3 tools/diagrams/diagrams.py`
  draws them again. Every other page stays English and opens on GitHub from the website.
- **No secrets.** No tokens, keys, real addresses or device names in the repository.
  GitHub secret scanning with push protection is enabled.

## Development

The checks that CI runs, by part. CI also builds every target; see
`.github/workflows/ci.yml`.

### Go

Connect Beyond Borders needs Go; `go.mod` names the exact toolchain, and the `go` command downloads
it when needed. From the repository root:

```sh
gofmt -l .                     # prints nothing when the code is formatted
go mod tidy -diff
go mod verify
go vet ./...
go tool staticcheck ./...
go tool -modfile=.github/tools/go/go.mod golangci-lint run ./...
go tool govulncheck ./...
go tool actionlint             # GitHub Actions workflows
# The check job's Python and npm tools, pinned by hash in .github/tools, once into a venv:
python3 -m venv /tmp/lint && /tmp/lint/bin/pip install -q --require-hashes --only-binary :all: -r .github/tools/build-requirements.txt
/tmp/lint/bin/pip install -q --require-hashes --no-build-isolation --only-binary :all: --no-binary reuse -r .github/tools/lint-requirements.txt
mkdir -p /tmp/npm && cp .github/tools/package*.json /tmp/npm/ && npm ci --prefix /tmp/npm --ignore-scripts
/tmp/lint/bin/zizmor --offline --min-severity low .github/workflows   # their security
go run ./tools/prcheck -base origin/main   # the branch's authors and co-authors (PR_TITLE, PR_BODY: the texts)
go run ./tools/repocheck       # English only, license headers, copied code, no build output or files over 1 MiB, documentation links and names
go run ./tools/tokens -check   # apps/design/tokens.json -> Swift and Kotlin, WCAG contrast
go run ./tools/strings -check  # apps/l10n -> the apps' String Catalogs, strings.xml, .ts, string.json and tray l10n
go run ./tools/strings -lint   # the apps' words: the termbase apps/l10n/terms.json and Vale (docs/apps.md, "Words in the apps")
go run ./tools/docs            # the documentation's words: Vale with Google's style and the project's (CONTRIBUTING, "Documentation")
go run ./tools/icon -check     # the apps' icons
sh .github/shellcheck.sh       # every shell script
/tmp/lint/bin/typos            # spelling of the English text (_typos.toml)
/tmp/npm/node_modules/.bin/biome ci   # the tray app's HTML, CSS and JavaScript (biome.json)
/tmp/lint/bin/reuse lint       # every file's copyright and license (REUSE.toml)
go test -race ./...           # on a Mac too before a push: a fault of one system's race build shows only there
go build -o /dev/null ./cmd/...
GOOS=linux GOARCH=arm GOARM=6 go build -o /dev/null ./cmd/cbb-helper   # Raspberry Pi Zero W
GOOS=freebsd go vet ./...                                         # FreeBSD (the freebsd job runs the tests)
# Big-endian, 32-bit MIPS, as on many routers (the mips job; qemu-user-static, or qemu-user and qemu-user-binfmt
# on Ubuntu 26.04 (then qemu-mips), with binfmt
# for the tests that start the test binary again):
GOARCH=mips GOMIPS=softfloat go test -exec qemu-mips-static ./internal/mdns ./internal/helper
```

### The other parts

cbb and the Rust workspace (the `rust` job in CI). `rust-toolchain.toml` names the one Rust
that CI, the release and the phones' libraries build with, and rustup takes it for every
`cargo` run in the repository; the Android app's `cbb.rust` and F-Droid's recipe name the same
version (repocheck checks), and a job that looks ahead puts another toolchain over it with
`RUSTUP_TOOLCHAIN`:

The core and the phones' bindings deny panics outside their tests (`core/src/lib.rs`,
`ffi/src/lib.rs`): read with `get`, add with `checked_` or `saturating_` operations, and
return an error. Where something truly cannot fail, allow the lint on that item with a
`reason`.

```sh
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
CBB_FULL_SIZE=1 cargo test -p cbb-core --features std,tls,web records   # the records' tests at real size too (minutes; CI's rust job)
cargo build -p cbb-core --target riscv32imac-unknown-none-elf   # the core without an OS
cargo deny --locked check licenses bans sources   # the crates' licenses and sources (deny.toml, CI's advisories job)
cargo build --release -p cbb-member -p cbb-mailbox --features cbb-member/testhooks && go build -tags testhooks -o target/release/cbb-helper ./cmd/cbb-helper && \
  CBB_TEST_RUST_SERVICE=$PWD/target/release/cbb go test ./internal/service   # the service as the host of the ready-made test group
```

The end-to-end tests run `cbb` and `cbb-helper` built with the test hooks (the feature and
build tag `testhooks`; `member/src/testbuild.rs`, `internal/testhook`): only such a build reads the variables that change whom they trust or
their clock (`CBB_TEST_AHEAD_FILE`, `CBB_RELEASE_ROOTS`, `CBB_HELPER`,
`CBB_TEST_ATTEST_ROOTS`, `CBB_TEST_TPM_ROOTS`, `CBB_TEST_BLUEZ`, `CBB_TEST_GROUP`), and says so in `cbb version`
and its log. Never install one; a release never has them. CI's `hooks` job runs
`.github/release-ignores-hooks.sh` on `cbb` and `cbb-helper` built as the release builds them:
with every hook set they answer as without, and `tools/hookprobe` checks that the helper still
refuses an attestation under the roots `CBB_TEST_ATTEST_ROOTS` names. On Linux it also starts
the service with `CBB_TPM=off` and checks that a release ignores it. The release workflow does
not run them; it looks with `.github/hooks-marker.sh` for the line a hooks build says itself
with in every program it publishes, and the `hooks` job checks that the same script finds that
line in a hooks build. A new hook that changes whom they trust or their clock goes into the
list in `.github/release-ignores-hooks.sh`.

#### A TPM for the tests

`tools/devtpm` gives `cbb` a TPM where the machine has none: swtpm with an EK certificate of
a test maker in it, and `cbb-helper` built with the test hooks on it. Only builds with the hooks read
`CBB_TPM_SIMULATOR` and `CBB_TEST_TPM_ROOTS`. `devtpm run` runs a command with the helper and the
TPM, so that a `cbb` built with the test hooks keeps its keys in that TPM and proves them to its
group's root; it stops the TPM and removes its state when the command ends:

```sh
go run ./tools/devtpm run -- cargo run -p cbb-member --features testhooks -- service
```

A computer that has a TPM or a Secure Enclave tries keys in a file with `CBB_TPM=off` in the environment of
the service: only a debug build and one with the test hooks obey it, for new keys. Any other build uses
the hardware and says so in one line of its log.

The Android app (`apps/android`, Gradle 9 with JDK 17 or later): the protocol core `kit` has
no Android dependencies and builds anywhere with Rust, whose core its tests build (see below);
the app needs the Android SDK with the NDK of `cbb.ndk` in `apps/android/gradle.properties`,
the Rust of `cbb.rust` there with the Android targets and cargo-ndk for the core, and
Google's Maven repository (CI, or a Mac with Android Studio). It has two builds, full and fdroid
([docs/apps.md](docs/apps.md#f-droid)):

```sh
cd apps/android && ./gradlew -p kit test
cd apps/android && ./gradlew :app:assembleDebug :app:testFullDebugUnitTest :app:testFdroidDebugUnitTest :app:lintFullDebug :app:lintFdroidDebug
sh packaging/fdroid/reproduce.sh . /tmp/cbb-reproduce   # the F-Droid build is reproducible
cd apps/android && ./gradlew :shared:testDebugUnitTest :wear:assembleDebug :wear:lintDebug
```

Gradle checks every dependency it downloads against its SHA-256 in
`apps/android/gradle/verification-metadata.xml`, and the kit's own build (`-p kit`) against
`apps/android/kit/gradle/verification-metadata.xml`, and resolves every configuration to the
versions in the projects' `gradle.lockfile`. A
change of a dependency, Dependabot's weekly one too, needs the lock files and both metadata
files written again, the metadata from the same tasks CI and the release run, on an empty
Gradle cache: a warm cache holds metadata Gradle parsed before, so it leaves out the parent
POMs and BOMs that CI's empty cache reads. The last pass checks them (the release tasks
build unsigned):

```sh
cd apps/android
export GRADLE_USER_HOME=$(mktemp -d)
t=":app:assembleDebug :app:assembleRelease :app:bundlePlayRelease :app:bundleFdroidRelease
   :app:verifyRoborazziFullDebug :app:testFdroidDebugUnitTest :app:lintFullDebug :app:lintPlayDebug
   :app:lintFdroidDebug :shared:testDebugUnitTest :shared:lintDebug :wear:assembleDebug
   :wear:assembleRelease :wear:lintDebug :wear:bundleRelease"
w="--write-verification-metadata sha256"
./gradlew --refresh-dependencies $w --write-locks :app:dependencies :shared:dependencies \
   :wear:dependencies
./gradlew --refresh-dependencies $w --write-locks -p kit dependencies
./gradlew --refresh-dependencies --write-verification-metadata sha256 --continue $t
./gradlew --refresh-dependencies --write-verification-metadata sha256 -p kit test jacocoTestReport
export GRADLE_USER_HOME=$(mktemp -d)
./gradlew --continue $t && ./gradlew -p kit test jacocoTestReport
```

The phone kit (Swift package, runs on Linux too), with the Rust core it links:

```sh
sh ffi/bind.sh host /tmp/cbb-core
cd apps/ios/CBBKit && swift test -Xlinker -L/tmp/cbb-core
```

The phones' engine runs on the bus (docs/bus.md): `ffi/` exports it and the core's one entry point
(docs/api.md, docs/core-api.md) as the C functions of `ffi/include/cbb_core.h`, which the
Swift kit links as its module `CCbbCore` and the Kotlin kit calls through JNA (`Core.swift`,
`Core.kt`). Its `bind.sh` builds the libraries; the Android app's `bindCore` task and the Kotlin kit's tests build them
themselves, and CI builds them with the latest Rust (`phone core (android)`, and the
`phone kit (macos-latest)` job for the iPhone's):

```sh
cargo test -p cbb-ffi
ANDROID_NDK_HOME=<ndk> ffi/bind.sh android OUT   # needs cargo-ndk
ffi/bind.sh ios OUT                              # macOS with Xcode
ffi/bind.sh mac OUT                              # macOS: the shared screens alone, for the Mac app
ffi/bind.sh host OUT                             # the static library, for swift test
```

The app for Aurora OS and Sailfish OS (`apps/silica`, Qt 5.6 with Silica QML around the same
core): one code in `src/` and `qml/`, and what differs by system in
`src/platform/` (where the key is kept, the application shell) and `packaging/<target>` (the
`.spec` and `.desktop`), chosen by qmake's `CBB_TARGET`: `aurora5` (the key in OP-TEE),
`aurora4` and `sailfish` (the package `harbour-cbb`), the last two with the key in a file. Each RPM is built in its system's Platform SDK (Aurora 5.1.5, Aurora 4.0.2,
Sailfish OS 4.6), which `psdk.sh` sets up as root (about 10 GB) for the `SYSTEM` in the
environment; CI's `Aurora app` jobs build every package and architecture unsigned
(`ci.sh`), and the workflow `aurora` signs Aurora 5's with the developer certificate after
the maintainer approves.
The texts go by name, `T.t("name")` in QML and `Text::of("name")` in C++, and
`translations/cbb-<language>.ts` has each in its language, English too, made from `apps/l10n`
like every app's ([Translations](#translations)), where its place is `aurora:<name>`.
The QML runs on Qt 5.6: its JavaScript is ES5 (`apps/silica/tests/qml` checks it, and that
each text asked for is there).
Aurora's own interfaces (the sandbox's permissions, the authentication service's client,
localization, packaging) are documented for 5.1.5, the version the app is built for, at
[developer.auroraos.ru/doc/5.1.5](https://developer.auroraos.ru/doc/5.1.5/); the pages
without the version describe newer releases.

```sh
sudo apps/silica/psdk.sh /srv/psdk setup armv7hl   # the SDK, its tooling and a target
apps/silica/build.sh prepare   # the core for armv7hl and aarch64, the icons (rustup, the GNU cross compilers, ImageMagick)
sudo cp -a apps/silica /srv/psdk/root/home/builder/ && sudo chroot /srv/psdk/root chown -R builder /home/builder/silica
sudo apps/silica/psdk.sh /srv/psdk run '~/silica/build.sh rpm AuroraOS-5.1.5.105-base-armv7hl.default'
# Sailfish OS: the same with SYSTEM=sailfish and its own folder
sudo SYSTEM=sailfish apps/silica/psdk.sh /srv/sfos setup armv7hl
sudo SYSTEM=sailfish apps/silica/psdk.sh /srv/sfos run '~/silica/build.sh rpm SailfishOS-4.6.0.13-armv7hl.default sailfish'
```

The whole app is tested on the computer too, with desktop Qt 5, `modules` standing in for
Silica, and the core built for the computer: its C++, each example of the shared screens, and
walks through the app on the fake engine and on the real one. It takes the packages
`qtbase5-dev`, `qtdeclarative5-dev`, `qttools5-dev-tools`, `qml-module-qtquick2` and
`qml-module-qtquick-window2`, and `dbus-daemon`; with a file named, the run measures it with
gcov for `tools/coverage` (`gcovr`):

```sh
apps/silica/tests/qt/run.sh                 # the tests
apps/silica/tests/qt/run.sh /tmp/aurora.info  # with coverage, as LCOV
```

The app for HarmonyOS 5 and later (`apps/harmony`, in development; the plan is
[docs/apps.md](docs/apps.md)): ArkTS and ArkUI in `entry/src/main/ets`, over the Rust core
through the Node-API module in `entry/src/main/cpp` (`napi_init.cpp`, one function for each
C function of `ffi/include/cbb_core.h`; `keys.cpp`, the keys in HUKS). `build.sh` builds the
core's static library with OpenHarmony's native SDK, which `ffi/ohos-sdk.sh` downloads (no
account, about 2.5 GB); the app itself builds in DevEco Studio or with `hvigorw` from the
HarmonyOS command line tools, both of which need a Huawei developer account, as does
signing it for a phone. `check.sh` compiles the ArkTS and runs the ArkTS linter with
OpenHarmony's own compiler, which needs no account, so that a change to the app is checked
before it reaches DevEco Studio. CI's `HarmonyOS app` job builds and links the native module,
runs its host test and `check.sh`, which checks both modules, the phone's `entry` and the
watch's `wearable`. DevEco Studio's Previewer loads no native module and takes the stand-in in
`entry/src/mock/` instead, which answers every request with an error, so the pages show as on a
phone in no group; outside mainland China DevEco offers only a watch emulator, which runs the
`wearable` module. The tests in `entry/src/ohosTest` (Hypium) run on a phone
or the emulator, and on the computer under Node (`nodetest/run.sh`): TypeScript turns the
model, core and common ArkTS into JavaScript, `nodetest/shim.cjs` plays Hypium, ArkUI's
decorators and the kits, and the native module's `call` goes to the real core built for the
computer. The engine (`engineOpen`, `engineCall`) runs the core's fake engine through
`core-call engine`, in the scenario a test puts in `globalThis.cbbScenario` (`no_group`,
`member` or `root`), with device keys kept in memory. Beside them, `nodetest/member.test.cjs` tests the phone's
model of its group on that fake engine and on a scripted one, and `nodetest/app.test.cjs` the app's
model around it (its start, the group's settings, notifications, bug reports, the Share menu).
`nodetest/arkui.cjs` stands in for ArkUI: it builds what a view draws as a tree, where a test reads
texts and presses buttons. On it `nodetest/examples.test.cjs` draws every step of `screens/examples`
([The shared screens](docs/screens.md)), and on the whole app of `nodetest/whole.cjs`
`nodetest/walk.test.cjs` goes through the screens as a person does, `nodetest/files.test.cjs` through the files, and
`nodetest/pages.test.cjs` through the pages around them and the watch's page;
`nodetest/entry.test.cjs` tests the lock of the app, `nodetest/push.test.cjs` its token of Push Kit,
`nodetest/keyboard.test.cjs` the phone as a Bluetooth keyboard, `nodetest/yubikey.test.cjs` its
YubiKey, `nodetest/phone-watch.test.cjs` the phone's side of its watch,
`nodetest/pieces.test.cjs` the smaller pieces (devices, widgets, keys, sharing, errors in debug
and release) and `nodetest/plumbing.test.cjs` the network, the bug reports, the group's file and
the engine. `nodetest/watch.test.cjs` tests the watch's link to its phone, with a
fake Wear Engine, and `nodetest/wear.test.cjs` the pieces below it (Wear Engine's
P2P link, the watch's messages and errors). The stand-in kits of
`nodetest/kits.cjs` (the pasteboard, files, crypto, HTTP, networks, notifications, preferences)
go in `globalThis.cbbKits` for `shim.cjs`, and `shim.cjs` lets a test swap the native module's
functions and the build's DEBUG flag. CI runs them in its `Aurora and HarmonyOS apps' code on the computer` job.

```sh
apps/harmony/build.sh             # the core for arm64-v8a, into apps/harmony/core/ffi
apps/harmony/build.sh hap         # also the app, with hvigorw on PATH and a signing config
sh ffi/ohos-sdk.sh ~/ohos-sdk ets # the SDK's native and ArkTS parts, once
apps/harmony/check.sh ~/ohos-sdk  # the ArkTS through the compiler and the linter (Node.js, Python 3)
apps/harmony/nodetest/run.sh      # the ohosTest suite and the watch's test under Node (cargo, a C compiler, Node.js)
```

The differential run of all three implementations (Go, Rust and JDK 17;
[docs/differential.md](docs/differential.md)):

```sh
sh .github/differential.sh 1 20000 /tmp/differential
```

The app (macOS with Xcode):

```sh
sh ffi/bind.sh ios apps/ios/CbbCore   # the Rust core the kit links; needs Rust
sh apps/ios/xcodegen.sh apps/ios   # pinned XcodeGen; CBB.xcodeproj and Info.plist are not committed
xcodebuild test -project apps/ios/CBB.xcodeproj -scheme CBB \
  -destination 'platform=iOS Simulator,name=iPhone 16' CODE_SIGN_IDENTITY=- DEVELOPMENT_TEAM=  # any installed iPhone simulator
```

#### The iPhone app on your own phone

No developer account is needed: Xcode signs the app with a free Personal Team, any Apple ID.
Such a build runs for 7 days, and a free team may have three apps on a phone at a time.

1. Sign in to Xcode (Settings, Accounts) with your Apple ID.
2. On the iPhone turn on Developer Mode (Settings, Privacy & Security), connect it by cable,
   unlock it and trust the Mac; for the watch app turn on Developer Mode on the paired
   Apple Watch too.
3. Run `apps/ios/device.sh`: it builds the core when missing, generates the
   project, builds the Debug app with the watch app, installs both and launches the app
   (`--test` runs the app's unit tests on the phone instead; `--all` adds the share
   extension and the widgets).
4. On the first run trust the developer on the phone (Settings, General, VPN & Device
   Management).

A free team's app runs only on the devices its profile lists, and a build for a device adds
it: when Xcode reaches the watch, `device.sh` builds the watch app for it first, which adds
the watch. When the watch shows only as paired (a watch new to Xcode often does), keep it
unlocked near the phone and open Xcode's Devices and Simulators window until the watch shows
as connected, then run the script again; otherwise the watch refuses the app as one whose
integrity it could not verify.

The build has its own bundle identifier (`CBB_BUNDLE_ID`, `dev.<team>.cbb`)
and goes without the app group and the shared keychain, which need the developer account,
as the simulator's build does: the share extension finds no group in it.

The Windows app (`apps/windows`, C# with WinUI 3; docs/apps.md, "The Windows app"). The app is built
on Windows, with the .NET 10 SDK and Rust; its tests also run on Linux, with Xvfb, iproute2, Noto fonts and Microsoft's SDK (`dotnet-install.sh --channel 10.0`; Ubuntu's package stops with NU1403, as its parts differ from `packages.lock.json`):

```sh
cargo build -p cbb-ffi -p cbb-member && CBB_NATIVE=target/debug sh apps/windows/test.sh   # Linux
pwsh apps/windows/build.ps1 -Test    # Windows: the tests on WinUI
pwsh apps/windows/build.ps1          # the app for the installer, in dist/windows-app; -Store: the store's package
apps/windows/api/gen.sh              # the API's messages again, after a change to the schema
# The Linux app (docs/apps.md; sudo apt-get install libgtk-4-dev libadwaita-1-dev; for the tests also xvfb, iproute2 and GStreamer's plugins):
cargo build -p cbb-member && sh apps/linux/test.sh && sh apps/linux/build.sh dist/linux-app
cargo test -p cbb-console   # the app for the terminal, cbb ui; CBB_PICTURES=DIR writes what each example shows
```

The Mac app (macOS with Xcode):

```sh
sh ffi/bind.sh mac apps/macos/CbbScreens   # the shared logic of the screens (docs/screens.md); needs Rust
sh apps/ios/xcodegen.sh apps/macos   # CBBMac.xcodeproj and Info.plist are not committed
xcodebuild test -project apps/macos/CBBMac.xcodeproj -scheme CBBMac \
  -destination 'platform=macOS' CODE_SIGN_IDENTITY=- DEVELOPMENT_TEAM=
```


### Translations

The apps' strings have one source, `apps/l10n/<language>.json` (English and the seven
languages of the website), and `tools/strings` writes every app's files from it: the String
Catalogs of the iPhone, Watch and Mac apps, Android's `res/values*/strings.xml`, Aurora's
`translations/cbb-<language>.ts`, the HarmonyOS app's `resources/*/element/string.json` and
the tray's `frontend/l10n`. Edit only the source:
`en.json` gives each string's ID (its English text) and the places that show it, such as
`ios`, `mac`, `tray`, `aurora:MainPage`, `android:settings`, `harmony:settings_title` or
`harmony-wear:sync` (the HarmonyOS watch)
([tools/strings/catalog](tools/strings/catalog/catalog.go) lists them), and each language's
file has its translation under that ID. Texts are plain; the tool escapes them for Android
and Qt. When Xcode adds a new key to a catalog, move it into the source.

```sh
go run ./tools/strings          # sort the source and write the apps' files
go run ./tools/strings -check   # what tools/repocheck checks too
go run ./tools/strings -lint    # the words: the termbase and Vale, as CI checks them
```

The words follow the termbase, `apps/l10n/terms.json`: for each concept the word each
language uses and the words it does not. `-lint` checks every string against it, runs
Vale's rules on every language and fails when one English text has two translations
([apps](docs/apps.md), "Words in the apps"). It needs only Go: `go run` builds the Vale it
names once and keeps it in the build cache.

`cbb`'s texts are translated in `member/l10n/<language>.json` (English text, its translation),
and `cbb-helper`'s in `cmd/cbb-helper/l10n`. A text `cbb` prints goes through `tr!`, which
translates it at once. A message of the service or the core goes through `cbb_core::en!`, an
English `format!` whose places are only `{}` (or `{0}`, `{1}`): the service may run in another
language than the person's terminal, so it says every message in English, and `cbb` finds the
template that made it in the catalogs and shows its translation (`l10n::translate`). Logs, wire
text and the server tools (`cbb-bug`, `cbb-digest`, `cbb-wake`) stay English and use
neither; only `cbb-digest`'s mails to the maintainer are translated with `tr!`.
The test `catalogs_are_complete` fails when a catalog lacks a text of `tr!` or `en!`, or a
translation changes its places.
