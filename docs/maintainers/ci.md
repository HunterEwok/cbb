<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# CI

For maintainers. CI, dependencies and SDKs, and workflow rules.

[`.github/workflows/ci.yml`](../../.github/workflows/ci.yml) runs on every pull request. It does
not rerun on `main` because branch protection requires every pull request to be up to date with
`main` before squash merging.

The `changes` job detects which areas a pull request touches (`.github/ci-changes.sh`) so untouched
areas skip their jobs while `ci-ok` still counts them as passed. The jobs are:

- **check**: `gofmt`, `go mod tidy -diff`, `go mod verify`, `go vet`, `staticcheck`,
  `golangci-lint`, `govulncheck`, `actionlint`, `zizmor`, [`tools/repocheck`](../../tools/repocheck/main.go) (with
  `-tests-since` against the pull request base), `tools/strings -lint` (termbase and Vale),
  `tools/docs` (the documentation by Vale),
  `tools/tokens -check`, `tools/icon -check`, `tools/site check -strict`, `.github/shellcheck.sh`,
  `.github/release-targets.sh`, `typos`, Biome (`biome.json`), and `reuse lint` (`REUSE.toml`).
- **test**: `go test -race` with coverage on Linux x86-64, Linux ARM64, and Windows (plus 32-bit
  Go tests on Linux and Rust Windows ACL unit tests on Windows). macOS `go test -race` runs inside
  `buildmac`.
- **go coverage** and **coverage**: cross-package Go coverage (`-coverpkg`, including TPM, desktop
  clipboards, and container e2e) combined with Rust, Swift, Kotlin, Qt, and JS coverage against
  `tools/coverage/floor.json` ([Testing: coverage](../testing.md#coverage)).
- **build (Linux, FreeBSD, Windows)**: builds release targets across Linux (including ARMv6 for
  Raspberry Pi Zero W), FreeBSD, and Windows (`CGO_ENABLED=0` for Go helpers; see
  [Design: build](../design.md#build)).
- **test and build (macOS), homebrew, Mac app** (`buildmac`): runs `CBBKit` tests, `go test -race`, macOS release builds with ad hoc hardened-runtime signing and hook
  checks, Homebrew formula install test (`packaging/homebrew/formula.sh`), Mac app tests and
  unsigned `.pkg` install/uninstall test, and iOS Rust core build.
- **test (linux/mips under qemu)** and **cbb for MIPS (no tunnel)** (`rustmips`): big-endian and
  little-endian softfloat MIPS Go tests under QEMU and Rust router builds without the tunnel.
- **test (freebsd)** and **OpenWrt**: FreeBSD tests inside a VM and OpenWrt rootfs and apk feed
  install/remove tests (`tools/e2e/openwrt.sh`).
- **upgrade from the last release**: tests upgrading from the previous release (`tools/e2e/upgrade.sh`).
- **mdns with avahi**, **e2e**, and **desktop clipboards**: real-socket mDNS tests beside
  `avahi-daemon`, three-member Docker e2e tests (`tools/e2e/e2e.sh`), and Wayland (headless sway)
  and X11 (Xvfb) clipboard tests.
- **packaging** and **windows installer**: `systemd-analyze verify` and `security`, desktop entry
  validation, OPNsense hook check, `get.sh` and `cbb update` verification against signed test
  releases, SBOM generation, winget manifest check, and Windows `install.ps1` / `uninstall.ps1`
  tests on `windows-latest`.
- **a release build ignores the test hooks** (`hooks`): verifies on Linux and Windows that release
  builds carry no test-hook marker (`.github/hooks-marker.sh`) and ignore all test hooks
  (`.github/release-ignores-hooks.sh`), and that test builds fail those checks
  (`.github/hooks-refused.sh`).
- **phone kit (Linux)**, **iPhone app** (iPhone and iPad simulators), and **codeql-swift**: `CBBKit`
  tests and Go cross-tests on Linux, XcodeGen + `xcodebuild test` without signing on simulators,
  and Swift CodeQL analysis on every pull request.
- **tray app**: builds and tests `apps/desktop` (including browser UI and screenshot checks) on
  Linux and Windows.
- **Android app**, **Android app on an emulator**, and **F-Droid build reproduces**: Kotlin `kit`
  tests and cross-tests, full and `fdroid` APK and Wear OS builds, unit tests, lint, SBOM,
  instrumented emulator tests, and F-Droid reproducibility (`packaging/fdroid/reproduce.sh`).
- **Aurora app**, **HarmonyOS app (native module)**, **Aurora and HarmonyOS apps' code on the
  computer**, and **phone core**: unsigned Aurora 5, Aurora 4, and Sailfish OS RPMs, HarmonyOS
  Node-API build and ArkTS compiler/linter checks, host-side Qt 5 and Node tests, and `ffi/bind.sh`
  builds for Android.
- **cbb (Rust)** jobs (`rustcheck`, `rust-build`, `rust`, `rust-coverage`, `rustinstall`): MSRV
  `cargo check`, `cargo fmt`, `clippy` per target, ARM64/ARMv6 builds, sharded `cargo-nextest` runs
  with coverage, optimized stack verification, and `--no-helper` / rootless installer tests.
- **service tests on the Rust cbb** (`service-build`, `service`, `service-coverage`): sharded
  `internal/service` tests against the Rust `cbb` binary with coverage
  ([Testing: running tests in parallel](../testing.md#running-tests-in-parallel)).
- **the core on the ESP32** and **ZX Spectrum Next**: `cbb-core` `no_std` builds for ESP32-C6
  (RISC-V) and ESP32-S3 (Xtensa), Nano ESP32 firmware self-test in QEMU, and `.cbb` / `.pibridge`
  builds with z88dk plus host frame-parser tests.
- **advisories**, **docker image**, **website**, **differential**, **model**, and **the frozen
  format**: OSV-Scanner and `cargo-deny`, multi-arch Docker build and container e2e, `nginx -t` +
  HTML validation + Lighthouse, Go/Rust/Kotlin differential fuzzing (`.github/differential.sh`),
  Quint record-model tests (`docs/model/records-v3.qnt`), and `tools/formatfreeze` + `gen.py`
  vector checks.
- **ci-ok**: final aggregation job required by the branch ruleset.

Companion workflows outside `ci.yml`:

- [`prcheck.yml`](../../.github/workflows/prcheck.yml): verifies commit author/committer/co-author
  addresses, that GitHub verified every commit's signature, and pull request metadata
  (`tools/prcheck`); required by the branch ruleset.
- [`nightly.yml`](../../.github/workflows/nightly.yml): daily extended differential fuzzing,
  native Go and Cargo fuzz targets, 1,000-seed group simulation, slow core tests, mutation testing
  (`cargo-mutants`), reproducible-build checks, Miri on `ffi/`, ASan on `cbb` and `ffi/`, Rust core
  branch coverage, and 10× unstable-test sweeps; on Mondays, from its second schedule, only the
  look-ahead with the Rust beta and the newest Xcode ([testing](../testing.md), "Warnings").
- [`pins.yml`](../../.github/workflows/pins.yml): weekly check (`tools/pins`) for outdated
  manually pinned tool versions and nightly toolchains that Dependabot does not manage.
- [`channel.yml`](../../.github/workflows/channel.yml),
  [`monitor.yml`](../../.github/workflows/monitor.yml),
  [`aurora.yml`](../../.github/workflows/aurora.yml),
  [`release.yml`](../../.github/workflows/release.yml), and
  [`published.yml`](../../.github/workflows/published.yml): release channel, server monitoring,
  Aurora signing, and release automation described below.

## Dependencies and SDKs

- Take Dependabot's weekly pull requests the week they come, several combined into one
  pull request when they arrive together. Hold a version back only with an `ignore` entry
  in [`.github/dependabot.yml`](../../.github/dependabot.yml) that says why and what lifts
  it, and skip only the versions known to fail, so a fixed release comes as a pull request.
- An update that brings a deprecation fixes it in the same pull request: CI fails on
  warnings ([testing](../testing.md), "Warnings").
- Raise the SDKs every year on a schedule, not on a store's deadline:
  - Android's `targetSdk` and `compileSdk` (now 37) in the first Android release after
    Google's new API level comes out, well before Google Play's yearly requirement in
    August;
  - the iPhone, Watch and Mac apps with the Xcode that Apple requires for the App Store
    each April, which CI's runner image brings first to the look-ahead;
  - HarmonyOS's `compatibleSdkVersion` and the Aurora SDK when the stores ask for them.
- Raise the oldest supported systems (now Android 10, Wear OS on Android 11, iOS 17, watchOS 10, macOS 14) once a
  year, in the release after the September releases of Android and iOS, by one version
  at a time, and only when the old one blocks a replacement of a deprecated API or the
  share of its users is small; the change goes into the changelog.

## Workflow rules

- Pin every third-party action to a full commit SHA with the version in a trailing comment;
  Dependabot updates them.
- Set `permissions: contents: read` at the workflow level; grant elevated permissions only on the
  individual job that needs them.
- Check out with `persist-credentials: false` unless a job pushes commits (annotate any exception
  with `# zizmor: ignore[...]`).
- Resolve every `zizmor` finding or document a required exception with `# zizmor: ignore[<audit>]`
  stating the reason.
- In a job that runs Gradle, call
  [`.github/actions/maven-mirror`](../../.github/actions/maven-mirror/action.yml) before the first
  `./gradlew`. Gradle then takes Maven Central's files from Google's mirror, because Maven Central
  refuses a runner that asks often (status 429). `verification-metadata.xml` checks the files as
  before. A version that Maven Central published within the last hours can be missing from the
  mirror.
- Never pass secrets to pull request workflows.
- Pin Go development tools (`staticcheck`, `govulncheck`, `actionlint`) in `go.mod` and run them
  with `go tool`. Allow them explicitly in
  [`.github/dependabot.yml`](../../.github/dependabot.yml) because Go records them as indirect
  dependencies that Dependabot otherwise skips. `golangci-lint` and `gremlins` bring hundreds of
  dependencies, so they live in their own module, `.github/tools/go/go.mod`, run with
  `go tool -modfile=.github/tools/go/go.mod`, and Dependabot updates that module too.
