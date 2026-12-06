<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Maintaining

For the project maintainer. This page documents repository settings, GitHub Actions workflows,
release procedures, offline signing keys, server monitoring, abuse handling, and platform
distribution that live outside the source tree. Checked boxes mark one-time settings that are
already in place.

## Account

- [x] Enable two-factor authentication on the GitHub account with a passkey or hardware security
  key.
- [ ] Optional: sign commits with an SSH key (`git config gpg.format ssh`) and add the public key
  to GitHub as a signing key so commits appear as Verified.

## Repository settings

### General

**Settings → General**

- [x] Features: disable Wiki and Projects; enable Issues.
- [x] Pull Requests: allow **squash merging** only; enable **Automatically delete head branches**.
- [x] Releases: enable **release immutability**.

### Moderation

**Settings → Moderation**

- Interaction limits stay off unless needed for a temporary cool-down.
- Code of conduct reports go to GitHub Support through **Report content**, as described in
  [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). A personal repository has no maintainer report
  inbox and publishes no email address for conduct reports.

### Code security

**Settings → Advanced Security** (named **Code security** on some accounts)

- [x] Enable **Private vulnerability reporting** ([SECURITY.md](../../SECURITY.md) relies on it).
- [x] Enable **Dependency graph**, **Dependabot alerts**, and **Dependabot security updates**.
- [x] Enable **Secret scanning** and **Push protection**.
- [ ] Keep **CodeQL** default setup off. GitHub rejects advanced workflow results while default
  setup is active, and default setup cannot build the Android Kotlin app or the XcodeGen-generated
  iPhone app. Instead, two custom workflows upload SARIF results:
  - [`.github/workflows/codeql.yml`](../../.github/workflows/codeql.yml) scans GitHub Actions, Go
    (Linux and Windows), Rust, and Java/Kotlin on every pull request, on pushes to `main`, and
    weekly. Go files compiled only on macOS run in its `analyze (go, macos)` job on every pull
    request, on pushes to `main` that touch macOS Go files, and on the weekly schedule.
  - [`.github/workflows/codeql-swift.yml`](../../.github/workflows/codeql-swift.yml) scans the
    iPhone app and `CBBKit` on every pull request (called from `ci.yml`), on
    pushes to `main` touching `apps/ios/**`, weekly, by manual dispatch, and during releases when
    `main` has no passing analysis for the tagged commit.
- [`.github/workflows/scorecard.yml`](../../.github/workflows/scorecard.yml) runs OpenSSF Scorecard
  weekly, on pushes to `main`, and on manual dispatch, uploading findings to Code scanning and
  publishing the score for the README badge. Its `Binary-Artifacts` check passes Android's
  `gradle-wrapper.jar` only when the first workflow containing the wrapper validation step passes
  on `main`'s latest commit:
  [`.github/workflows/android-wrapper.yml`](../../.github/workflows/android-wrapper.yml) runs on
  every push to `main`, and `scorecard.yml`'s first job waits up to five minutes for its run on
  the same commit. That wait is a job of its own because the scorecard API publishes a score only
  from a job whose steps are all `uses:`; a score it refuses fails the run
  (`fail_on_publish_error`), and the findings still go to Code scanning.

### Actions

**Settings → Actions → General**

- [x] Workflow permissions: **Read repository contents and packages permissions**.
- [x] Disable **Allow GitHub Actions to create and approve pull requests**.
- [x] Fork pull request workflows: **Require approval for all external contributors**.

### Environments

**Settings → Environments**

- [ ] **release**: holds every release signing and distribution secret
  ([Release secrets](#release-secrets)). Restrict **Deployment branches and tags** to *Selected
  branches and tags*: tag pattern `v*` and branch `main`. Configure no required reviewers because
  pushing a release tag is the maintainer's approval.
- [ ] **aurora**: holds the Aurora OS developer certificate
  ([Signing for Aurora OS](#signing-for-aurora-os)). Restrict **Deployment branches and tags** to
  tag pattern `v*` and branch `main`, as for **release**, and configure no required reviewers: only
  a release tag or a run from `main` reaches the key.

### Rulesets

**Settings → Rules → Rulesets**

Branch ruleset **Production Branch Protection** (active, targeting the default branch `main`):

- [x] Restrict deletions and block force pushes.
- [x] Require linear history.
- [x] Require a pull request before merging: 0 required approvals and **Require extra approval for
  unattributed changes** off (a single maintainer cannot approve their own pull request); allow
  squash merging only.
- [x] Require status checks `ci-ok` (from [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml))
  and `prcheck` (from [`.github/workflows/prcheck.yml`](../../.github/workflows/prcheck.yml)) from
  the GitHub Actions app, with branches up to date before merging. Because `ci-ok` aggregates
  every CI job, individual jobs can change without editing the ruleset.
- [x] Require code scanning results from CodeQL (alerts: errors and warnings; security alerts:
  medium or higher). It waits for CodeQL's results for every configuration `main` has, so every
  CodeQL analysis, Swift and the Go files built only on macOS included, runs on every pull request.
- [x] Keep the bypass list empty.

Tag ruleset **releases** (active, targeting `refs/tags/v*`):

- [x] Restrict updates and deletions, and block force pushes, so release tags cannot move. Keep
  the bypass list empty.

Tag ruleset **release tags: create** (active, targeting `refs/tags/v*`):

- [ ] Restrict tag creation, with **Repository admin** in the bypass list (always allow). Only the
  maintainer can create release tags; apps and tokens with write access cannot. Keep this separate
  from **releases** so **releases** keeps an empty bypass list.

### Release secrets

Store all release keys as environment secrets in **Settings → Environments → release**, never as
repository secrets (a repository secret is accessible to any workflow on any branch).

The jobs that read these secrets name the `release` environment: `build`, `macos-app`, `testflight`,
`android`, `google-play`, and `openwrt-feed` in `.github/workflows/release.yml`, and `homebrew`,
`rustore`, `appgallery` and `app-store` in `.github/workflows/published.yml`, and `run` in
`.github/workflows/stores.yml`. `tools/repocheck` fails if any job in these workflows reads a
secret outside the `release` environment. To verify secrets without releasing, trigger a manual run
from `main` with an empty tag input (a manual run with a tag input is a rehearsal that reads no
secrets; see [A rehearsal of a release](#a-rehearsal-of-a-release)).

| Secret | Purpose | Procedure |
|---|---|---|
| `CBB_ANDROID_KEYSTORE_BASE64`, `CBB_ANDROID_KEYSTORE_PASSWORD`, `CBB_ANDROID_KEY_ALIAS`, `CBB_ANDROID_KEY_PASSWORD` | Android release signing key | [Android signing key](#android-signing-key) |
| `CBB_PLAY_UPLOAD_KEYSTORE_BASE64`, `CBB_PLAY_UPLOAD_KEYSTORE_PASSWORD`, `CBB_PLAY_UPLOAD_KEY_ALIAS`, `CBB_PLAY_UPLOAD_KEY_PASSWORD` | Google Play upload key for the Play bundles | [Google Play](#google-play) |
| `CBB_PLAY_SERVICE_ACCOUNT_JSON` | Google Cloud service account key that sends the Play bundles to the internal testing track, with the store page | [Google Play](#google-play) |
| `CBB_RUSTORE_ANDROID_UPLOAD_KEYSTORE_BASE64`, `CBB_RUSTORE_ANDROID_UPLOAD_KEYSTORE_PASSWORD`, `CBB_RUSTORE_ANDROID_UPLOAD_KEY_ALIAS`, `CBB_RUSTORE_ANDROID_UPLOAD_KEY_PASSWORD` | RuStore upload key for the RuStore bundle | [RuStore](#rustore) |
| `CBB_RUSTORE_API_KEY_ID`, `CBB_RUSTORE_API_KEY` | RuStore API key that sends the RuStore bundle and store page to moderation when a release is published | [RuStore](#rustore) |
| `CBB_APPGALLERY_ANDROID_UPLOAD_KEYSTORE_BASE64`, `CBB_APPGALLERY_ANDROID_UPLOAD_KEYSTORE_PASSWORD`, `CBB_APPGALLERY_ANDROID_UPLOAD_KEY_ALIAS`, `CBB_APPGALLERY_ANDROID_UPLOAD_KEY_PASSWORD` | AppGallery upload key for the AppGallery Android bundle | [AppGallery](#appgallery) |
| `CBB_APPGALLERY_SERVICE_ACCOUNT` | AppGallery Connect Service Account's key file that sends the AppGallery Android bundle and store page when a release is published | [AppGallery](#appgallery) |
| `CBB_WINDOWS_CERT_BASE64`, `CBB_WINDOWS_CERT_PASSWORD` | Windows Authenticode certificate | [Signing for Windows](#signing-for-windows) |
| `CBB_APPLE_DEVID_APP_P12`, `CBB_APPLE_DEVID_APP_PASSWORD` | Apple Developer ID Application certificate | [Signing for macOS](#signing-for-macos) |
| `CBB_APPLE_DEVID_INSTALLER_P12`, `CBB_APPLE_DEVID_INSTALLER_PASSWORD` | Apple Developer ID Installer certificate (`.pkg`) | [Signing for macOS](#signing-for-macos) |
| `CBB_APPLE_DISTRIBUTION_P12`, `CBB_APPLE_DISTRIBUTION_PASSWORD`, `CBB_APPLE_PROFILES` | Apple Distribution certificate and App Store profiles (TestFlight) | [Signing for macOS](#signing-for-macos) |
| `CBB_ASC_KEY`, `CBB_ASC_KEY_ID`, `CBB_ASC_ISSUER_ID` | App Store Connect API key (App Manager role) for notarization, TestFlight and the App Store's version | [Signing for macOS](#signing-for-macos) |
| `CBB_OPENWRT_FEED_KEY` | OpenWrt apk feed ECDSA P-256 signing key | [The OpenWrt feed](#the-openwrt-feed) |
| `CBB_HOMEBREW_TAP_KEY` | SSH deploy key for `HunterEwok/homebrew-tap` | [Homebrew](#homebrew) |

GitHub does not allow reading secret values back. Generate every key on the maintainer's Mac and
store an encrypted offline backup (an encrypted disk image or password manager) before uploading
it:

```sh
gh secret set NAME --env release < file
```

You can also add secrets in **Settings → Environments → release → Add environment secret**.

## CI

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

### Dependencies and SDKs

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

### Workflow rules

- Pin every third-party action to a full commit SHA with the version in a trailing comment;
  Dependabot updates them.
- Set `permissions: contents: read` at the workflow level; grant elevated permissions only on the
  individual job that needs them.
- Check out with `persist-credentials: false` unless a job pushes commits (annotate any exception
  with `# zizmor: ignore[...]`).
- Resolve every `zizmor` finding or document a required exception with `# zizmor: ignore[<audit>]`
  stating the reason.
- Never pass secrets to pull request workflows.
- Pin Go development tools (`staticcheck`, `govulncheck`, `actionlint`) in `go.mod` and run them
  with `go tool`. Allow them explicitly in
  [`.github/dependabot.yml`](../../.github/dependabot.yml) because Go records them as indirect
  dependencies that Dependabot otherwise skips. `golangci-lint` and `gremlins` bring hundreds of
  dependencies, so they live in their own module, `.github/tools/go/go.mod`, run with
  `go tool -modfile=.github/tools/go/go.mod`, and Dependabot updates that module too.

## Releases

### Prepare and publish a release

1. Open a release preparation pull request on a branch from `main` that updates:
   - [`CHANGELOG.md`](../../CHANGELOG.md): move items from `## [Unreleased]` to
     `## [X.Y.Z] - YYYY-MM-DD` and update the comparison links at the bottom.
     `packaging/release-notes.sh` reads this section and fails the release if it is missing.
   - `apps/android/version.properties`: set `versionName=X.Y.Z` and
     `versionCode=X*10000 + Y*100 + Z` (`tools/repocheck` verifies agreement with `CHANGELOG.md`,
     and `release.yml` fails if a non-prerelease tag differs).
   - `apps/silica/packaging/aurora4/tools.cbb.aurora.spec`,
     `apps/silica/packaging/aurora5/tools.cbb.aurora.spec`, and
     `apps/silica/packaging/sailfish/harbour-cbb.spec`: update `Version:` to `X.Y.Z`
     (`tools/repocheck` checks these against `CHANGELOG.md`).
   - `apps/harmony/AppScope/app.json5`: `versionName` `X.Y.Z` and `versionCode` the Android one,
     so one version code names the release in every store's release step (`tools/repocheck`
     checks both).
   - `apps/android/app/fastlane/metadata/android/en-US/changelogs/<versionCode>.txt`: add the
     release notes F-Droid and Google Play show (at most 500 characters; `tools/repocheck` fails
     without them), the other locales' for Google Play, RuStore and AppGallery, and
     `apps/ios/fastlane/metadata/<locale>/changelogs/<versionCode>.txt` for the App Store, written
     for the Apple apps (`go run ./tools/stores check` fails without them).
2. Merge the pull request once `ci-ok` and `prcheck` pass.
3. Tag `main` and push the tag (never build releases on a workstation):

   ```sh
   git tag -a vX.Y.Z -m vX.Y.Z
   git push origin vX.Y.Z
   ```

   `.github/workflows/release.yml` verifies pinned root keys, builds all platform archives, APKs,
   macOS `.pkg`, TestFlight upload, OpenWrt feed, ZX Spectrum Next archive, SBOMs, `SHA256SUMS`,
   winget manifest, and Sigstore build provenance attestations (`actions/attest-build-provenance`
   and `provenance.intoto.jsonl`). Once Swift CodeQL passes for the tagged commit (reusing `main`'s
   passing analysis when present), it creates a draft release and builds and pushes the unsigned
   Docker image (`ghcr.io/hunterewok/cbb:X.Y.Z-unsigned`), appending its attested digest to the
   draft notes.
4. Sign and publish the draft release on your Mac with `release-sign publish`
   ([Signed releases](#signed-releases)).
5. After publication, `.github/workflows/published.yml` verifies the published release files under
   the pinned roots, tags the signed Docker image digest as `X.Y.Z` (and `latest` when moving
   forward on a stable release), verifies all attestations and image digests (`release-check`), and
   updates the Homebrew tap (`homebrew`).

A tag of the form `vX.Y.Z-rc.N` creates a pre-release, which `releases/latest`, `get.sh`, Homebrew,
`winget-manifest.zip`, `stable.json`, and Docker `latest` skip. Pre-releases need no preparation
pull request: `packaging/release-notes.sh` reads `CHANGELOG.md`'s *Unreleased* section, and the
Android build derives `versionName` and `versionCode` from the tag.

For the first Docker image push to `ghcr.io/hunterewok/cbb`, change package visibility from private
to public once in GitHub package settings.

### Release archives

Archive names omit the version (`cbb-<os>-<arch>.tar.gz`, or `cbb-windows-<arch>.zip` on Windows)
so `releases/latest/download/` URLs stay fixed for `get.sh` and `get.ps1`. Each archive contains a
`cbb/` directory with:

- `cbb` (`cbb.exe` and windowless `cbbw.exe` on Windows);
- `cbb-helper`, `cbb-forward`, and `cbb-relay` on every target except MIPS routers (where `cbb`
  runs alone);
- `cbb-push` and `cbb-bug` on Linux targets except MIPS;
- the tray app `cbb-desktop` on Linux `amd64`/`arm64` and `cbb-desktop.exe` on Windows;
- `LICENSE`, `THIRD_PARTY_NOTICES` (Rust crate licenses from `packaging/notices.sh`, followed by
  Go module licenses, copied third-party code licenses, and Go runtime notices from
  `packaging/archive.sh`), and `packaging/`.

### Test builds

Test-only builds—Rust features `benchtime`, `testhooks`, and `fuzzing`, and Go build tags
`benchtime` and `testhooks`—must never ship in a release. Multiple guards prevent this
(`member/src/testbuild.rs`, `internal/testhook/testhook.go`):

- `CBB_RELEASE_BUILD=1` (set by `release.yml`) causes Rust compilation to fail if `benchtime`,
  `testhooks`, or `fuzzing` is enabled.
- Test builds print the marker `cbb-test-build-not-for-release` in `cbb version` and
  `cbb-helper version` and embed it in the binary.
- `release.yml` runs `.github/hooks-marker.sh absent` on every program it archives, and
  `.github/release-go.sh` checks `go version -m` to reject `-tags=.*(benchtime|testhooks)` on
  every Go binary.
- Test hook variables (`CBB_TEST_*`, `CBB_TPM_SIMULATOR`, `CBB_HELPER`, `CBB_RELEASE_DIR`, and
  `CBB_RELEASE_ROOTS`; see [Settings and environment variables](../reference/config.md)) are read
  only through `member/src/testbuild.rs` and `internal/testhook`, which release builds ignore.
  `tools/repocheck` fails if production code reads any hook directly.
- CI's `hooks`, `buildmac`, and `packaging` jobs verify that release builds ignore all test hooks
  (`.github/release-ignores-hooks.sh`) and that test builds are caught by both
  `.github/hooks-marker.sh` and `.github/release-ignores-hooks.sh` (`.github/hooks-refused.sh`).

### What a release is built from

`tools/sbom` generates deterministic CycloneDX 1.6 JSON software bills of materials (no timestamps;
UUID serial numbers derived from content) listed in `SHA256SUMS` and `release.json`:

- `sbom-go.cdx.json`: Go modules embedded in every Go binary inside the release archives
  (`cbb-helper`, `cbb-forward`, and `cbb-desktop` / `cbb-desktop.exe`) and the Go standard library.
- `sbom-member.cdx.json`: crates compiled into `cbb-member` across all release targets (excluding
  dev and build dependencies), with checksums from `Cargo.lock`.
- `sbom-phone-core.cdx.json`: crates compiled into `cbb-ffi` across iOS and Android targets.
- `sbom-ios-kit.cdx.json`: Swift packages from `apps/ios/CBBKit/Package.resolved`.
- `sbom-android.cdx.json`: Maven dependencies for the full Android build, F-Droid build, and Wear
  OS app, collected by `packaging/sbom.init.gradle.kts` without modifying Gradle build files.

The Docker image receives its own SBOM as a GitHub registry attestation (`actions/attest` with
`sbom-path`) rather than a Buildx SBOM attestation, which would add an `unknown` platform entry to
the image index. CI's `packaging` and `Android app` jobs generate these SBOMs on every pull request.

### A rehearsal of a release

To test the release pipeline without signing or publishing anything, run
[`.github/workflows/release.yml`](../../.github/workflows/release.yml) manually (**Actions →
release → Run workflow**) from any branch with the **tag** input set to `vX.Y.Z` or `vX.Y.Z-rc.N`.

The `roots` job validates the tag characters (`0-9`, `a-z`, `.`, `-`) and sets `sign=false` for
rehearsals (`sign=true` is set only for a pushed tag or a manual keys check from `main` with an
empty tag input). Because `sign` is `false`, jobs do not enter the `release` environment and read
no secrets: binaries stay unsigned or ad hoc signed, and the rehearsal omits APKs, `.pkg`,
TestFlight, OpenWrt feed, draft release, Swift CodeQL, and Docker image pushes. The `release-files`
job uploads the built archives, `SHA256SUMS`, SBOMs, `get.sh`, `get.ps1`, and (for non-prerelease
tags) `winget-manifest.zip` as the `release-files` artifact for 7 days.

If `TestPinnedRootsComplete` fails during a rehearsal, the `roots` job logs a warning and summary
and continues; pushed tags and manual keys checks stop on failure.

## Signed releases

`tools/release-sign` creates and signs the release metadata files specified in
[Protocol](../protocol.md), section 16, on the maintainer's Mac. Signing keys never enter CI.

### Root keys and release keys

- **Root keys** (one-time setup): generate one P-256 key on each of two YubiKeys kept in separate
  locations, in an unused retired PIV slot (slot `82`, confirmed empty with
  `ykman piv keys info 82`; nothing else on the YubiKey is reset):

  ```sh
  ykman piv keys generate --algorithm ECCP256 --pin-policy ALWAYS --touch-policy ALWAYS 82 root-N.pem
  ykman piv certificates generate --subject "CN=Connect Beyond Borders release signing root N" 82 root-N.pem
  ykman piv keys attest 82 > root-N-attest.pem
  ```

  Export the slot `f9` attestation certificate alongside `root-N-attest.pem` into
  `internal/release/roots/attestation/` (`internal/release/roots/README.md`). Create each root's
  post-quantum half beside it ([Two signatures](#two-signatures)). Commit both halves of `root-1`
  and `root-2` to `internal/release/roots/roots.pem` (read by Go's `internal/release.Roots` and
  Rust's `release::ROOTS_PEM`) and mirror them in `packaging/get.sh` (`release_roots`) and, for
  the P-256 halves, `packaging/windows/get.ps1` (`$releaseRoots`).
- **Release key**: create a P-256 key in the Mac's Secure Enclave requiring Touch ID per signature,
  or in retired PIV slot `83` on a YubiKey:

  ```sh
  swift tools/release-sign/se.swift create ~/.config/cbb-release/release.se
  ```

  Generate its post-quantum half sealed to the same hardware ([Two signatures](#two-signatures)). A
  root key certifies both halves in `keys.json` (valid for 90 days).
- **The `channel` branch**: stores the active `keys.json`, `stable.json`, and `entries.json`
  ([Protocol](../protocol.md), section 16, "Where the files are") because published GitHub releases
  are immutable. `release-sign publish` creates the branch on the first signed release; only
  `release-sign` and `.github/workflows/channel.yml` write to it.

### Channel key and automatic renewal

Generate the channel key once on `cbb.tools`, readable only by root:

```sh
openssl ecparam -name prime256v1 -genkey -noout -out /etc/cbb-channel/channel-key.pem
```

Create its post-quantum half as a systemd encrypted credential and export both public halves to
`channel.pem` ([Two signatures](#two-signatures)), then copy `channel.pem` to your Mac and certify
it once with `release-sign publish -channel cbb.tools=channel.pem` (or `release-sign renew`).

Build `release-sign` for `cbb.tools` with `GOOS=linux GOARCH=amd64 go build ./tools/release-sign`
and install it at `/usr/local/bin/release-sign`. A twice-weekly systemd timer
(`site/deploy/cbb-channel.service` and `site/deploy/cbb-channel.timer`, Monday and Thursday at
05:00 UTC, running as user `cbb-channel` with both key halves passed as systemd credentials) runs:

```sh
/usr/local/bin/release-sign extend \
  -key "file:$CREDENTIALS_DIRECTORY/channel-key.pem+slh:$CREDENTIALS_DIRECTORY/channel-pq.pem" \
  -out /srv/cbb.tools/channel
```

`extend` reads the `channel` branch, verifies it under the pinned roots, re-signs `stable.json`
for **14 days** with the same release and a higher sequence number, re-signs `entries.json` for
**30 days** with the same forwarders and relays if present, and writes them beside `keys.json` at
`https://cbb.tools/channel/`.

The daily `.github/workflows/channel.yml` workflow runs `release-sign take channel`, which commits
the renewed `stable.json` and `entries.json` to the `channel` branch only if they verify under the
pinned roots, advance the sequence number within bounds, and keep the same release, forwarders, and
relays. GitHub holds no signing key and `cbb.tools` holds no GitHub token.

### Publishing with release-sign

Once `release.yml` finishes the draft release and its `docker` job appends the image digest to the
draft notes, run on your Mac with `gh` authenticated:

```sh
release-sign publish -version X.Y.Z [-min-from X.Y.Z]
```

`publish` performs these steps:

1. Verifies that pinned roots are complete (`release.CompleteRoots`).
2. Downloads all draft files and verifies each file's Sigstore build provenance attestation—and the
   Docker image's attestation in `ghcr.io`—against `refs/tags/vX.Y.Z` and
   `.github/workflows/release.yml`.
3. Keeps the `channel` branch's `keys.json` if it has at least 45 days of validity left and already
   certifies the release key and any requested extra keys; otherwise signs a new `keys.json` (valid
   90 days) with a YubiKey root key (PIN and touch).
4. Signs `release.json`, `zxnext.json` (when `cbb-zxnext.tar.gz` is present), and `stable.json`
   (for non-prereleases, valid 14 days) with the release key (Touch ID per file).
5. Verifies all signed files and assets under the pinned roots as a client device would, and that
   `SHA256SUMS` gives every file of `release.json` its sum, as `verify` and `mirror` check later.
6. Refuses draft notes whose install line does not pin `get.sh` by the SHA-256 it signs
   (`packaging/release-notes.sh` writes that line).
7. Uploads `release.json` (and `zxnext.json`) to the draft, prompts for confirmation, compares the
   files GitHub serves (their digests from the API) with those it checked, publishes the release,
   compares them again and deletes the release if they changed, and commits `keys.json` and
   `stable.json` to the `channel` branch.

Useful flags:

- `-no-publish`: stops after uploading `release.json`, leaving the release as a draft.
- `-docker none`: signs a release with no Docker image.
- Manual subcommands for individual steps: `release-sign manifest`, `sign`, `channel`, `keys`, and
  `verify` (see usage comments in `tools/release-sign/main.go`).
- Test drill with throwaway keys in files: `release-sign drill -version X.Y.Z DIR ROOTS.pem`.

### Entry points and server key pins

- **Entry points** ([Protocol](../protocol.md), section 16, "Entry points"): to publish or update
  non-built-in server entry points without a release, check out the `channel` branch on your Mac
  and run:

  ```sh
  release-sign entries -key se:~/.config/cbb-release/release.se -in in.json channel
  ```

  `in.json` lists forwarder VLESS paths and optional relay endpoints:

  ```json
  {
    "forwarders": [
      {
        "name": "cbb.tools:8764",
        "vless": [
          {"transport": "xhttp", "server_name": "cbb.tools", "port": 443, "path": "/banMEJvnYJJap8S"}
        ]
      }
    ],
    "relays": [
      {"name": "cbb.tools:8765", "endpoints": ["relay.cbb.tools:8765"]}
    ]
  }
  ```

  Omitting `endpoints` defaults a relay to its `name`. `entries` signs `entries.json` valid for
  30 days (`-days`, maximum 100), verifies it under the pinned roots, and writes it to `channel`;
  commit and push the file. `release-sign extend` on `cbb.tools` renews it automatically, `take`
  accepts renewals only when both forwarders and relays match, `due` warns when expiry approaches,
  and `mirror` serves the newest verified copy.
- **Push service key**: `cbb-push` has no built-in pin, so groups reach it only after `keys.json`
  lists its public key. On `cbb.tools`, `cbb-push` creates `/var/lib/private/cbb-push/push.pem` on
  first start (preserve this file). Extract its public key and certify it on your Mac:

  ```sh
  # On cbb.tools:
  sudo openssl pkey -in /var/lib/private/cbb-push/push.pem -pubout -out push-pub.pem

  # On the Mac:
  release-sign renew -push cbb.tools:8767=push-pub.pem
  ```

- **Rotating a forwarder, relay, or push service key** without a release:
  1. Generate the new server key beside the active key on `cbb.tools` and export its public key
     (`openssl pkey -in relay.pem -pubout -out relay-2.pem`; OpenSSL skips the WireGuard block of
     a relay key file).
  2. Add the new pin alongside the old pin on your Mac:
     `release-sign renew -relay cbb.tools:8765=relay-2.pem` (or `-forwarder cbb.tools:8764=...` or
     `-push cbb.tools:8767=...`).
  3. Wait for `dl.cbb.tools` and the `channel` branch to serve the new `keys.json` and allow a few
     days for devices to fetch it.
  4. Switch the server to the new key file and restart the service.
  5. After a few more days, remove the old pin with `release-sign renew -drop <old-pin>`.
     `keys.json` holds at most 64 key entries (`maxKeys` in `internal/release/release.go`), so drop
     retired keys before adding more.

### Renewal reminders and key compromise

- **Renewal reminders**: `.github/workflows/channel.yml` runs `release-sign due channel` daily and
  opens the issue **Release channel: renewal due** when:
  - `keys.json` expires within **21 days** (run `release-sign renew -new-keys` on your Mac with a
    YubiKey);
  - `stable.json` expires within **5 days** (check `cbb-channel.timer` on `cbb.tools`, or run
    `release-sign renew` on your Mac);
  - `entries.json` expires within **10 days** (check `cbb-channel.timer` on `cbb.tools`, or run
    `release-sign entries` on your Mac).
- **Lost or stolen Mac**: sign a new `keys.json` with a YubiKey root key certifying a new release
  key and dropping the old one (`-drop NAME`).
- **Lost YubiKey**: sign with the second YubiKey root key and pin a replacement second root in the
  next release.
- **Compromised channel key**: generate a new key on `cbb.tools`, copy its public PEM to your Mac,
  and run `release-sign renew -drop cbb.tools -channel cbb.tools-2=channel.pem`.

### The status key

`cbb-attest.service` on `cbb.tools` mirrors Google's Android key-attestation revocation list as
`attest-status.json` ([Protocol](../protocol.md), section 17, "Revoked attestations"). The status
key signs only `attest-status.json`, limiting compromise impact to serving a stale revocation list
until the key is dropped from `keys.json`.

Generate the key in `/etc/cbb-attest/`, readable only by root, with its post-quantum half stored as
a systemd encrypted credential:

```sh
openssl ecparam -name prime256v1 -genkey -noout -out /etc/cbb-attest/status-key.pem
release-sign pq-new -key file:/etc/cbb-attest/status-key.pem -out - -public /etc/cbb-attest/status.pem | \
  systemd-creds encrypt --name=status-pq.pem - /etc/cbb-attest/status-pq.cred
```

Certify both halves in `keys.json` with `-status mirror=status.pem`. A daily systemd timer
(`site/deploy/cbb-attest.service` and `site/deploy/cbb-attest.timer`, 04:00 UTC, running as user
`cbb-attest`) runs `/usr/local/bin/attest-status` (valid for 8 days) into `/srv/cbb.tools/attest`
and copies `keys.json` beside it from `/srv/cbb.tools/channel`. If Google's list removes a
previously revoked serial number, `attest-status` stops safely; verify Google's list and run
`attest-status` once with `-allow-drop`.

### TPM makers' certificates

`internal/attest/tpmroots/roots.pem` lists the root and intermediate CA certificates trusted for
TPM endorsement key (EK) attestation ([Protocol](../protocol.md), section 17, "TPM evidence").
Before each release:

1. Download Microsoft's `TrustedTpm.cab` (URL in `internal/attest/tpmroots/README.md`).
2. Verify its Authenticode signature.
3. Extract the root and intermediate certificates as PEM into `internal/attest/tpmroots/roots.pem`.
4. Review the diff for added or removed manufacturers and record the source date in
   `internal/attest/tpmroots/README.md`.

### Two signatures

Every release signing key has an ECDSA P-256 half and an SLH-DSA-SHA2-128s half, and every signed
release file carries signatures from both ([Protocol](../protocol.md), section 16, "Two
signatures"). Devices accept a file only when both signatures verify under the two halves of the
same named key.

Because YubiKeys and the Mac Secure Enclave do not support SLH-DSA, each hardware key's
post-quantum half is sealed in two layers (`tools/release-sign/seal.go`):

1. Symmetric encryption under the maintainer's passphrase (`scrypt` + `XChaCha20-Poly1305`), which
   protects a copied file even against an adversary who breaks P-256.
2. `age` encryption to a P-256 key stored in the same hardware (a second retired PIV slot on the
   YubiKey, or the Mac Secure Enclave), which requires the hardware for every decryption.

Keep the encrypted files only on the Mac's encrypted disk and encrypted backup image—never in a
repository, message, or unencrypted cloud folder. `release-sign` prompts for the passphrase once
per run on `/dev/tty` (never via flag or environment variable, never logged), decrypts the
post-quantum half for each signature, and clears it from memory immediately afterward. The hardware
prompts twice per signed file: once for the P-256 signature and once to unwrap the post-quantum
half.

Every pinned root in `internal/release/roots/roots.pem` carries both halves (`root-1` and `root-2`).
Three checks enforce completeness: `release-sign publish` checks `release.CompleteRoots`,
`release.yml`'s `roots` job runs `TestPinnedRootsComplete` before building, and `publish` verifies
every signed output under the pinned roots.

Every signing key in `keys.json` pairs one P-256 half and one SLH-DSA half under one `(name, use)`.
Readers reject duplicate algorithms under the same `(name, use)` (except server TLS pins for
forwarders, relays, and push services). `release-sign` refuses reusing an existing key name, and
`-drop` with either half's pin drops both halves of a signing key.

#### Hardware post-quantum halves (Mac)

1. Install tools on the Mac:

   ```sh
   brew install age age-plugin-yubikey age-plugin-se
   ```

2. Choose one strong passphrase shared across all hardware halves (at least 5 random words, 24
   characters, and 10 distinct characters; `pq-new` enforces length, word count, and character
   diversity). The first `pq-new` run prompts twice and writes `passphrase.check` in
   `~/.config/cbb-release/pq` (`CBB_RELEASE_PQ_DIR`) so later runs catch typos before touching the
   hardware. Store the passphrase in a password manager and on paper with your offline backup:
   `passphrase.check` is not hardware-wrapped (allowing offline scrypt guesses at ~1 s each), and
   losing the passphrase makes every hardware post-quantum half unrecoverable. If `passphrase.check`
   is missing beside existing `.age` files, restore it from backup before running `release-sign`.
3. Create an `age` key in an empty retired PIV slot on each YubiKey (for example slot 3 = PIV `84`,
   leaving `82` and `83` untouched):

   ```sh
   age-plugin-yubikey --generate --slot 3 --pin-policy always --touch-policy always > yubikey-K.identity
   ```

   Note the printed recipient (`age1yubikey1...`). The identity file points to the YubiKey and holds
   no secret key material.
4. Create the Mac Secure Enclave `age` key once:

   ```sh
   age-plugin-se keygen --access-control any-biometry -o release-se.identity
   ```

   Note the printed recipient (`age1se1...`).
5. Generate and verify each hardware key's post-quantum half (`piv:82` for a root, `piv:83` for a
   YubiKey release key, or `se:~/.config/cbb-release/release.se` for the Mac release key):

   ```sh
   release-sign pq-new -key piv:82 -to age1yubikey1... -identity yubikey-K.identity -name root-K -public root-K-public.pem
   release-sign pq-check -key piv:82 -public root-K-public.pem
   ```

   `pq-new` stores `HASH.age`, `HASH.identity`, and `HASH.pub` in `~/.config/cbb-release/pq` and
   test-decrypts the half once. `pq-check` signs a test body with both halves and prints
   `both halves sign, and the signatures check out under root-K-public.pem`.
6. Back up `~/.config/cbb-release/pq`, the `.identity` files, and the `.pub`/public PEM files in an
   AES-256 encrypted disk image (`pq-keys.dmg`) with an off-site copy. A lost YubiKey permanently
   loses its sealed halves; replace it by signing a new `keys.json` with the remaining root and
   pinning a new second root in the next release.

#### Server post-quantum halves (`cbb.tools`)

Server keys (the channel key and status key) have no interactive passphrase; systemd encrypts their
post-quantum halves to the server host key with `systemd-creds`:

```sh
release-sign pq-new -key file:/etc/cbb-channel/channel-key.pem -out - -public /etc/cbb-channel/channel.pem | \
  systemd-creds encrypt --name=channel-pq.pem - /etc/cbb-channel/channel-pq.cred
```

(`-out -` writes only into a pipe; `-out FILE` creates a mode-`0600` file.) Verify the pair as the
systemd unit reads it (never via a pipe, because `pq-check` opens the half twice):

```sh
systemd-run --pipe --wait \
  -p LoadCredential=channel-key.pem:/etc/cbb-channel/channel-key.pem \
  -p LoadCredentialEncrypted=channel-pq.pem:/etc/cbb-channel/channel-pq.cred \
  /bin/sh -c 'exec release-sign pq-check -key "file:$CREDENTIALS_DIRECTORY/channel-key.pem+slh:$CREDENTIALS_DIRECTORY/channel-pq.pem" -public /etc/cbb-channel/channel.pem'
```

Install `site/deploy/cbb-channel.service`, `site/deploy/cbb-attest.service`, and their `.timer`
units in `/etc/systemd/system/` and run `systemctl daemon-reload`. Verify encrypted credential
loading with `systemctl cat cbb-attest.service | grep LoadCredentialEncrypted`, and confirm hybrid
signatures on served JSON with `jq -c '[.sigs[].alg]'` (expected output: `[1,4]`).

## Watching cbb.tools

Updates, the attestation revocation mirror, the forwarder, the open blind relay, and the push
service depend on `cbb.tools`. Two watches send their alerts to the maintainer's Telegram chat
with [`site/deploy/cbb-alert.sh`](../../site/deploy/cbb-alert.sh), in English or Russian: one
from inside the server, one from outside, which also notices the server gone as a whole.

From inside, Monit with [`site/deploy/monit-cbb.conf`](../../site/deploy/monit-cbb.conf)
(installed as in [site/README.md](../../site/README.md), "The server", step 9) checks every two
minutes the load, memory, swap and disk, the `cbb-*` and nginx units (a failed timer's run
included), the age of `traffic.json` and `attest-status.json`, a burst of traffic over 25 MB/s
for ten minutes, the certificates, and the ports 8764, 8765 and 8767. `sudo monit summary` shows the state, and `/status` to the bot
([`site/deploy/cbb-alert-bot.sh`](../../site/deploy/cbb-alert-bot.sh)) sends a summary of it.

From outside, [`.github/workflows/monitor.yml`](../../.github/workflows/monitor.yml) runs
`go run ./tools/monitor` every hour from GitHub Actions. It sends an alert when its result
changes and once a day while it fails (secrets `CBB_ALERT_TOKEN` and `CBB_ALERT_CHAT`,
repository variable `CBB_ALERT_LANG`), and a failed run mails the maintainer too. A check
fails when:

- `https://cbb.tools/` or `https://dl.cbb.tools/` fails over HTTPS, or its TLS certificate expires
  within 14 days (nginx's built-in ACME module in `site/deploy/nginx.conf` renews certificates
  automatically; check `/var/log/nginx/error.log` and reload nginx if renewal stalled).
- The forwarder (`cbb.tools:8764`), the open blind relay (`cbb.tools:8765`), or the push service
  (`cbb.tools:8767`) refuses a TCP connection (UDP cannot be probed externally without group
  keys).
- A served signed file is missing or approaches expiry: `cbb.tools/channel/keys.json` or
  `dl.cbb.tools/keys.json` within **21 days** (run `release-sign renew -new-keys` or check
  `cbb-mirror.timer`), `cbb.tools/channel/stable.json` or `dl.cbb.tools/stable.json` within
  **5 days** (check `cbb-channel.timer` or `cbb-mirror.timer`), or
  `cbb.tools/attest/attest-status.json` within **5 days** (check `cbb-attest.service`: it stops
  when Google's list drops serial numbers that the last list revoked, until the maintainer runs it
  once with `-allow-drop`).
- Rolling 24-hour traffic in `https://cbb.tools/status/traffic.json` exceeds 1 TB (half the
  hosting plan's 2 TB throttle threshold) or the file is older than 2 hours (`cbb-traffic.timer`
  stopped). See [The servers' budget: money and traffic](../relay-budget.md#money-and-traffic) for
  the response order.

Server rebuild
procedures, configuration backups, and user communication templates live in the maintainer's
private runbook outside the repository.

### An abuse report

Handle abuse reports sent to `abuse@cbb.tools` as defined in
[The servers' budget: abuse reports](../relay-budget.md#abuse-reports):

1. If the report is a security vulnerability rather than server abuse, follow
   [SECURITY.md](../../SECURITY.md) instead.
2. If the report does not include a group tag or period tag, reply that the servers keep no logs,
   IP addresses, or clipboard content and request the group tag (16 hex characters from `cbb status`)
   or period tag (`period TAG`, 32 hex characters).
3. When the report includes a valid tag, append it with the date to `refused-groups` beside the
   forwarder and relay keys on `cbb.tools`:

   ```sh
   echo "TAG  # YYYY-MM-DD, report of DATE" | sudo tee -a /var/lib/cbb-forward/refused-groups
   echo "TAG  # YYYY-MM-DD, report of DATE" | sudo tee -a /var/lib/cbb-relay/refused-groups
   ```

   Both services reload the file within 10 seconds and drop active registrations for the tag. An
   invalid line keeps the previous list active and logs a warning (`journalctl -u cbb-forward`,
   `journalctl -u cbb-relay`). Removing the line admits the group again immediately.
4. Reply to the reporter confirming the group is refused and noting that the servers hold no logs,
   addresses, or content.
5. For deliberate traffic floods against the servers, block the offending source at the firewall,
   network, or hosting-provider level per the service terms.

## Ways out carry only cbb

The forwarder, VLESS over XHTTP, the blind relay, and the release mirror on `cbb.tools` must never
act as a general-purpose proxy to arbitrary destinations:

- The forwarder relays only WireGuard packets between a registered hub and its clients.
- VLESS routes every outbound connection only to the forwarder, its registration listener, or the
  local release mirror, ignoring the client's requested destination.
- A hub's in-process network stack opens only the member port and forwards nothing else.

Automated tests verify these invariants by dialing arbitrary TCP/UDP IPv4, IPv6, hostname, and
loopback targets and asserting failure:

- VLESS over XHTTP: `internal/vless/onlycbb_test.go`.
- Hub tunnel: `internal/tunnel/onlycbb_test.go` and `member/src/hub.rs`
  (`a_client_reaches_only_the_member_listener`).
- Blind relay: `member/src/nettest/relayd.rs` (`a_dial_reaches_no_address`).
- `cbb` tunnel: `member/src/tunnel.rs` (`link_reaches_nothing_from_the_tunnel`).
- Forwarder packet routing: `internal/forward` (`FuzzForwardWire`).

After any server configuration change on `cbb.tools`, run this read-only audit and record the
output in the private runbook:

1. Verify kernel forwarding and NAT are off and no tunnel interfaces exist:
   - `sysctl net.ipv4.ip_forward net.ipv6.conf.all.forwarding` both return `0`.
   - `iptables -S` and `ip6tables -S` show `FORWARD DROP`.
   - `iptables -t nat -S` and `ip6tables -t nat -S` have no rules.
   - `ip -br link` shows no `wg` or `tun` interface.
2. Verify every `proxy_pass` in `/etc/nginx` targets loopback only, and no `stream` block exists.
3. Verify `cbb-forward` runs without `-vless-mirror`, or points `-vless-mirror` only at the loopback
   `dl.cbb.tools` server serving `/*.json` and `/vX.Y.Z/*` (404 for all other paths).
4. Verify no unexpected proxy or subscription service listens on any public address beyond the
   ports permitted in `ufw status`.

## Homebrew

The Homebrew tap lives at [HunterEwok/homebrew-tap](https://github.com/HunterEwok/homebrew-tap)
with formula `Formula/cbb.rb` (`brew install hunterewok/tap/cbb`). After each stable release
publication (not pre-releases), `.github/workflows/published.yml` verifies the published release
files under the pinned roots, generates `Formula/cbb.rb` with `packaging/homebrew/formula.sh` from
`SHA256SUMS`, and pushes it to the tap's `main` branch. CI's `buildmac` job verifies formula
installation on every pull request.

One-time setup:

- [x] Create public repository `HunterEwok/homebrew-tap` (empty).
- [x] Generate an SSH key pair: `ssh-keygen -t ed25519 -N '' -C homebrew-tap -f homebrew-tap`.
- [x] Add `homebrew-tap.pub` to `HunterEwok/homebrew-tap` under **Settings → Deploy keys → Add
  deploy key** with **Allow write access**.
- [ ] Store the private key (`homebrew-tap`) in the `release` environment as
  `CBB_HOMEBREW_TAP_KEY`, then delete both local key files (a lost key is replaced by generating a
  new pair).

To verify the deploy key without a release, trigger **Actions → published → Run workflow** from
`main`; the `homebrew` job runs `git push --dry-run` against the tap. Without
`CBB_HOMEBREW_TAP_KEY`, the release still succeeds with a warning; you can update the tap manually
by running `sh packaging/homebrew/formula.sh vX.Y.Z SHA256SUMS` and committing `Formula/cbb.rb`.

## winget

The package `HunterEwok.cbb` installs the Windows release zip as winget's portable `cbb` command
(users then run `cbb install` in an administrator terminal). For each non-prerelease tag, the
`release-files` job in `.github/workflows/release.yml` runs `packaging/winget/manifest.sh` against
`SHA256SUMS` and packages the three YAML manifests into `winget-manifest.zip`, which the `release`
job attaches to the draft release. CI's `packaging` job checks `manifest.sh` on every pull request.

After each stable release, submit the manifest to
[microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) from a Windows PC:

1. Unpack `winget-manifest.zip` into a local folder.
2. Validate and test-install the manifest:

   ```powershell
   winget validate --manifest <folder>
   winget install --manifest <folder>
   ```

3. Submit the pull request (`manifests/h/HunterEwok/cbb/<version>`):

   ```powershell
   wingetcreate submit <folder>
   ```

## The OpenWrt feed

The `openwrt-feed` job in `.github/workflows/release.yml` wraps each Linux release archive into a
`noarch` apk package for OpenWrt 25.12 and later (`packaging/openwrt/feed.sh`, run inside the
pinned `alpine:3.23` image because OpenWrt's own `apk` omits `mkpkg` and `mkndx`), creates one feed
per Go architecture, signs each `packages.adb` index with an ECDSA P-256 key, and attaches
`openwrt-feed.tar.gz` (`<arch>/packages.adb`, `<arch>/cbb-<version>.apk`, and public key `cbb.pem`)
to the release. CI's `OpenWrt` job builds, installs, and removes a feed signed with a test key on
every pull request.

One-time setup:

- [ ] Generate the feed key: `openssl ecparam -name prime256v1 -genkey -noout -out feed.pem`.
- [ ] Store `feed.pem` in the `release` environment as `CBB_OPENWRT_FEED_KEY` and keep an encrypted
  offline backup (rotating the key requires routers to fetch the new public key).

Publishing a feed after a release:

Because `CBB_OPENWRT_FEED_KEY` lives in CI, deploy `openwrt-feed.tar.gz` only from a published,
offline-signed release—never from a draft:

1. Download the published release files and verify them with `release-sign verify` under the pinned
   roots (using `keys.json` and `stable.json` from the `channel` branch, or `keys.json` with
   `-pinned` for a pre-release).
2. Unpack the verified `openwrt-feed.tar.gz` into the site's `openwrt/` directory on `cbb.tools`
   (served at `https://cbb.tools/openwrt/<arch>/packages.adb`).

Without `CBB_OPENWRT_FEED_KEY`, the release still succeeds with a warning and omits the feed.

## The ZX Spectrum Next's files

The `zxnext` job in `.github/workflows/release.yml` extracts the ARMv6 `cbb` binary for the
Raspberry Pi Zero from `cbb-linux-armv6.tar.gz`, builds `.cbb` (`CBB`), its overlay (`CBB.OVL`),
its driver (`CBB.DRV`), and `CBBPI.GZ` with the SHA-256 hashes of the overlay, driver, and Pi `cbb`
embedded inside `CBB` (`make PI_CBB=...`, `apps/zxnext/pins.sh`, `ovl.sh`), and lays them out with
`packaging/zxnext/site.sh` into `cbb-zxnext.tar.gz`. The archive holds `zxnext/` with five files
(`CBB`, `CBB.OVL`, `CBB.DRV`, `cbb`, and `cbb.gz`) plus `LIST` (name, size, CRC-32, and SHA-256 per
file). All files must come from one build; `.cbb install` refuses files whose hashes do not match
those embedded in `CBB`.

`release-sign publish` signs the same list as `zxnext.json` ([Protocol](../protocol.md), section
16) and uploads it with the release. On every run, `release-sign mirror` writes `zxnext/SIGNED`
(the current `keys.json` followed by `zxnext.json`, one JSON object per line), which `.cbb update`
verifies on the attached Pi before accepting a newer `CBB`.

Because NextZXOS's `.http` and the ESP8266 do not support TLS, `site/deploy/nginx.conf` serves
`/zxnext` and `/zxnext/` over plain HTTP on port 80 while keeping the HTTPS redirect inside
`location /` (a server-level `return 301` would preempt the `/zxnext` locations):

```nginx
location = /zxnext { alias /srv/cbb.tools/zxnext/CBB; default_type application/octet-stream; }
location /zxnext/ { root /srv/cbb.tools; default_type application/octet-stream; }
```

`/srv/cbb.tools/zxnext` lives outside `www` so website deploys leave it untouched. Do not copy
files there manually: `cbb-mirror.timer` ([The mirror](#the-mirror)) unpacks verified releases
automatically. The initial `.http -h cbb.tools -u /zxnext -f CBB` download trusts the network;
`.cbb install` guards against download corruption, and `.cbb update` verifies signatures against
pinned roots ([Threat model](../threat-model.md)).

## The mirror

`https://dl.cbb.tools/` mirrors releases on `cbb.tools` using the layout in
[Protocol](../protocol.md), section 16, "Where the files are": `keys.json`, `stable.json`, and
`entries.json` at the root, and each release's files plus `release.json` under `vX.Y.Z/`.
`cbb update`, installers, the Android app, and small devices fall back to the mirror when GitHub is
unreachable; every client verifies signatures locally, so the mirror is untrusted.

An hourly systemd timer (`site/deploy/cbb-mirror.service` and `site/deploy/cbb-mirror.timer`, user
`cbb-mirror`, holding no keys) runs `release-sign mirror`. Each run:

1. Fetches `keys.json`, `stable.json`, and `entries.json` from the `channel` branch,
   `/srv/cbb.tools/channel`, and the mirror itself, keeping the newest verified files so the mirror
   never rolls back.
2. Downloads the release named in `stable.json` and recursively any older release referenced by
   `min_from`, verifies every file against `release.json`, moves verified directories into place,
   and updates the top-level JSON files last. Previously mirrored releases remain on disk for
   devices upgrading across `min_from` steps.
3. With `-zxnext /srv/cbb.tools/zxnext`, unpacks the newest verified `cbb-zxnext.tar.gz` (writing
   `LIST` last) and refreshes `zxnext/SIGNED`.

Because pre-releases are not listed in `stable.json`, mirror a pre-release manually after
`release-sign publish`:

```sh
sudo -u cbb-mirror release-sign mirror -out /srv/dl.cbb.tools -zxnext /srv/cbb.tools/zxnext -version X.Y.Z-rc.N
```

One-time setup on `cbb.tools`:

- [x] Create a DNS `A` record for `dl.cbb.tools` pointing to the server (DNS only).
- [x] Install `release-sign` (`GOOS=linux GOARCH=amd64 go build ./tools/release-sign`) at
  `/usr/local/bin/release-sign`, create the system user, and prepare directories:

  ```sh
  useradd --system --no-create-home --shell /usr/sbin/nologin cbb-mirror
  install -d -o cbb-mirror -g cbb-mirror -m 755 /srv/dl.cbb.tools /srv/cbb.tools/zxnext
  ```

- [x] Merge the `dl.cbb.tools` server blocks and `/zxnext` locations from `site/deploy/nginx.conf`
  into the live nginx configuration, verify with `nginx -t`, and run `systemctl reload nginx` (the
  ACME module obtains the certificate automatically).
- [x] Install `cbb-mirror.service` and `cbb-mirror.timer` in `/etc/systemd/system/`, run
  `systemctl daemon-reload`, and run `systemctl enable --now cbb-mirror.timer`. Verify with
  `systemctl start cbb-mirror` and `journalctl -u cbb-mirror`.

## Signing for Windows

When `CBB_WINDOWS_CERT_BASE64` and `CBB_WINDOWS_CERT_PASSWORD` are set in the `release`
environment, `.github/workflows/release.yml` signs all six Windows executables (`cbb.exe`,
`cbbw.exe`, `cbb-desktop.exe`, `cbb-helper.exe`, `cbb-forward.exe`, and `cbb-relay.exe`) with
Authenticode (`osslsigncode`, SHA-256, timestamped via `http://timestamp.digicert.com`). Without
these secrets, the binaries stay unsigned and SmartScreen warns on first launch. Once installed
binaries are signed, `cbb update` on Windows accepts only updates from the same signer.

One-time setup:

- [ ] Obtain an OV code-signing certificate exportable as PKCS#12 (`.pfx`).
- [ ] Add `CBB_WINDOWS_CERT_BASE64` (`base64 -w0 cert.pfx`) and `CBB_WINDOWS_CERT_PASSWORD` to the
  `release` environment.

To test signing without a release, trigger `release.yml` manually from `main` with an empty tag
input.

## Signing for macOS

### Command-line binaries

When `CBB_APPLE_DEVID_APP_P12`, `CBB_APPLE_DEVID_APP_PASSWORD`, and `CBB_ASC_*` are set in the
`release` environment, `.github/workflows/release.yml` signs `cbb` (`tools.cbb.cli`), `cbb-helper`
(`tools.cbb.helper`), `cbb-forward` (`tools.cbb.forward`), and `cbb-relay` (`tools.cbb.relay`) with
the **Developer ID Application** certificate and hardened runtime (`packaging/macos/sign.sh`), then
notarizes each binary with `notarytool` (`packaging/macos/notarize.sh`). Certificates live only in
a temporary per-step keychain (`packaging/macos/keychain.sh`). Without the secrets, binaries are
signed ad hoc. No binary carries entitlements (`sign.sh` rejects any signature with one). CI's
`buildmac` job signs pull request builds ad hoc with the same hardened-runtime flags and runs each
binary to verify startup.

### Mac app and `.pkg` installer

The `macos-app` job in `release.yml` combines the signed ARM64 and Intel slices of `cbb` and
`cbb-helper` with `lipo`, builds universal `CBB.app`, signs and notarizes `CBB.app`, packages both
with `packaging/macos/pkg.sh` signed by **Developer ID Installer** (`CBB_APPLE_DEVID_INSTALLER_P12`
and `CBB_APPLE_DEVID_INSTALLER_PASSWORD`), notarizes and staples `cbb-X.Y.Z.pkg`, and validates it
with `spctl --assess --type install`. Installing the `.pkg` copies `CBB.app` to `/Applications` and
runs `install.sh` non-interactively for the console user (preserving prior firewall and auto-update
answers). Without the secrets, the release omits `.pkg`. CI's `buildmac` job builds, installs, and
uninstalls an unsigned `.pkg` on every pull request.

The Mac app updates through the signed `.pkg`; planned Sparkle self-updates are tracked in
[Roadmap](../roadmap.md).

### iPhone app to TestFlight

The `testflight` job in `release.yml` (`apps/ios/testflight.sh`) archives the iPhone app with its
share extension, widgets, Apple Watch app, and notification service extension, signs all five
targets manually with **Apple Distribution** (`CBB_APPLE_DISTRIBUTION_P12`,
`CBB_APPLE_DISTRIBUTION_PASSWORD`) and their App Store provisioning profiles (`CBB_APPLE_PROFILES`,
a base64-encoded `.tar.gz` of the five `.mobileprovision` files matched by App ID), exports the
`.ipa`, and uploads it to App Store Connect using `CBB_ASC_*`. Its version is the numeric prefix of
the tag (for example `0.6.0` for `v0.6.0-rc.1`), and its build number is `GITHUB_RUN_NUMBER`. A
manual keys-check run from `main` builds and signs version `0.0.0` without uploading.

Every bundle carries the same privacy manifest, `apps/ios/PrivacyInfo.xcprivacy`: no tracking,
the push token and crash reports as data not linked to the person, and the reasons for the
required-reason APIs (defaults, file timestamps, the monotonic clock). Its data must match the App
Privacy answers in App Store Connect; `testflight.sh` refuses an archive whose app or extension
lacks it.

The App Store's screenshots come from CI's `ios-screens-iPhone` and `ios-screens-iPad` artifacts:
iPhone Home and a device's card (`PhoneHomeUITests`, 1206 × 2622, the required "iPhone with
Dynamic Island (medium display)" size as it is) and the iPad's sidebar, card and settings
(`PadUITests`, 13-inch, turned to landscape 2752 × 2064). The other slots are taken on the Mac's
newest simulators: the same tests on the largest iPhone (1320 × 2868) and on iPhone Duo (its
outer and inner displays), and the watch app launched with `-showcase`, which shows the same
made-up group, captured with `xcrun simctl io <device> screenshot` (Apple Watch Ultra, one size
for every language).

When the release is published, `published.yml` (job `app-store`) takes it on to the App Store with
`go run ./tools/stores appstore`: it waits until Apple has processed the build of the release run
(whose run number is the build number), takes the App Store version being prepared (renamed to the
release's version) or makes one, writes every locale's texts of `apps/ios/fastlane/metadata`
(`name`, `subtitle`, `description`, `keywords`, `promotional_text`, `support_url`,
`marketing_url`, `privacy_url`, and `copyright.txt` for the version) with the "What's new" of the
App Store's own release notes (`apps/ios/fastlane/metadata/<locale>/changelogs/<versionCode>.txt`,
written for the Apple apps and never taken from the Android notes, which name Android and Wear OS;
none on the app's first version, which Apple refuses), places the screenshots
of `apps/ios/fastlane/screenshots/<locale>/<set>/` through the App Asset Library, chooses the
build and sends the version to App Review, released as soon as it passes. Each screenshot is
uploaded once, found again by its SHA-256 in its reference name; a set goes to the placement group
whose sizes App Store Connect's reference data matches to its files (name the folder after a group,
such as `IPHONE_DYNAMIC_ISLAND_MEDIUM_PROFILE`, when several match), and a kind of device without
a set keeps what App Store Connect has. A pre-release stays out. Forms (age rating, App Privacy,
review notes) and the first submission's questions stay in App Store Connect; until the build
answers the encryption question the job stops before App Review and says so. Run `published` by
hand from `main` to check that the key finds the app.

The build carries the watch app, and Apple requires Apple Watch screenshots of such an app ("Required
for Apple Watch apps", one size in every language): App Review refuses the submission while App
Store Connect has none, and the job then shows Apple's message. Put them in
`apps/ios/fastlane/screenshots/<locale>/watch/` (the Mac's simulator shots above), or add them in
App Store Connect by hand, where the tool leaves them.

App Store Connect prompts for encryption export compliance on each uploaded build until
`ITSAppUsesNonExemptEncryption` is set in `Info.plist`. App Store provisioning profiles expire
annually: regenerate them in the Apple Developer portal and update `CBB_APPLE_PROFILES`.

### Apple Developer account inventory

Team `U2ZJ8F2JCJ` holds the following assets (all certificates generated on the maintainer's Mac
with dedicated keys via `openssl genrsa 2048` and CSRs—never Xcode automatic signing—and backed up
offline beside the other release keys):

- **Certificates**: Developer ID Application (binaries and `CBB.app`), Developer ID Installer
  (`.pkg`), Apple Distribution (TestFlight and App Store), and Apple Development (local testing on
  maintainer devices). Each `.p12` has its own password.
- **Identifiers**: App Groups `group.tools.cbb` and `group.tools.cbb.push`; App IDs `tools.cbb`
  (both App Groups, NFC Tag Reading, Push Notifications), `tools.cbb.share` (`group.tools.cbb`),
  `tools.cbb.widgets`, `tools.cbb.watchkitapp`, `tools.cbb.push` (`group.tools.cbb.push`), and
  `tools.cbb.mac`.
- **Provisioning profiles**: App Store profiles for the five iPhone App IDs (renewed yearly; edit,
  re-save, and re-download any profile after changing its App ID capabilities).
- **Keys**: App Store Connect API key (App Manager role) for CI, plus two APNs keys (Sandbox for
  development builds and Production for `cbb-push`).

Never revoke a Developer ID certificate when rotating it: revoking invalidates all previously
signed releases. Let the old certificate expire and sign future releases with the new one; existing
timestamped signatures remain valid.

To verify macOS signing and notarization without a release, trigger `release.yml` manually from
`main` with an empty tag input.

## Android signing key

The `android` job in `.github/workflows/release.yml` builds three signed APKs from the tag—the full
phone build (`cbb-X.Y.Z.apk`), the F-Droid build (`cbb-fdroid-X.Y.Z.apk`), and the Wear OS app
(`cbb-wear-X.Y.Z.apk`)—verifies all three with `apksigner verify --print-certs`, checks with
`apps/android/abis.sh` that every processor the phone's APKs carry libraries for (`arm64-v8a`,
`armeabi-v7a`, `x86`, `x86_64`) has the core `libcbb_ffi.so`, and generates
`sbom-android.cdx.json`. The store bundles ([Google Play](#google-play), [RuStore](#rustore),
[AppGallery](#appgallery)) are signed with each store's own upload key; the job fails if a bundle
carries the release key's certificate or another store's. Android accepts app updates only when signed with the same key, so create
the keystore once and keep an encrypted offline backup permanently:

```sh
keytool -genkeypair -v -keystore cbb-release.jks -alias cbb \
  -keyalg EC -groupname secp256r1 -validity 36500 -dname "CN=cbb"
base64 -i cbb-release.jks | pbcopy   # macOS; Linux: base64 -w0 cbb-release.jks
```

Upload four secrets to the `release` environment:

- `CBB_ANDROID_KEYSTORE_BASE64`: base64-encoded keystore;
- `CBB_ANDROID_KEYSTORE_PASSWORD`: keystore password;
- `CBB_ANDROID_KEY_ALIAS`: `cbb`;
- `CBB_ANDROID_KEY_PASSWORD`: key password (same as keystore password for PKCS#12).

The release certificate's SHA-256 is
`1699cd3736fb41846f57c1dc16e4e4dd9212d70133907e6edf46b3e27ce6b36d` (`CN=CBB`), which F-Droid's
recipe names (`AllowedAPKSigningKeys` in `packaging/fdroid/tools.cbb.yml`) and anyone can compare
with `apksigner verify --print-certs`. The release reads it from that recipe and stops when an APK
carries another certificate. `apps/android/cert.sh` checks each APK's and bundle's signature and
gives its certificate's SHA-256, hashed from the certificate itself (`apksigner verify
--print-certs-pem`, `keytool -printcert -rfc`), not read from the tools' text for people; CI runs it
on the debug builds.

Without these secrets, the release omits all APKs. To test the key without a release, run
`release.yml` manually from `main` with an empty tag input; the job builds, signs, and verifies the
APKs as workflow artifacts without publishing.

## Firebase for push

The Android full build receives closed-app push notifications through Firebase Cloud Messaging
(FCM); the F-Droid build uses UnifiedPush and requires no Firebase configuration.

The Firebase project (`cbb-primary`) contains one Android app (`tools.cbb`) with Analytics and
Gemini disabled. Its `google-services.json` lies in `apps/android/app/`, and Google's services
Gradle plugin reads it for the full and play builds, as the Firebase console's instructions set
it up, with the Firebase BoM for the library's version. The plugin's tasks are off for the
fdroid build, and F-Droid's recipe removes the plugin and the file
(`packaging/fdroid/tools.cbb.yml`). These values are not secret, since every APK carries them;
the API key is restricted to the Firebase Installations and FCM Registration APIs and to
`tools.cbb`'s signing certificates (the release key, Google Play's app signing key, and for a
test on a phone the debug certificate of the computer that builds, removed after). To change
the Firebase app, download its `google-services.json` again from the Firebase console and
replace the file. A build without the file compiles normally without push support. GitHub's secret scanning
skips the file (`.github/secret_scanning.yml`), since the key in it is public.

The certificate entries do not change between releases, since every release is signed with the
same key; only a new signing key (the release key or Google Play's app signing key) needs its
SHA-1 added to the API key's Android restrictions, or push stops working in builds signed with
it. The release key's SHA-1 is `AF:1C:C5:71:BB:98:BB:91:69:29:FA:58:34:AD:39:92:FB:6E:3C:EA`.

On `cbb.tools`, `cbb-push` sends FCM HTTP v1 requests using a service account restricted to the
*Firebase Cloud Messaging API Admin* role. Its JSON key resides at `/etc/cbb/push/fcm.json` (owned
by `root:root`, mode `0600`) and is injected via systemd credentials
(`packaging/linux/cbb-push.service`). To rotate the key:

1. Create a new JSON key for the service account in the Firebase console.
2. Replace `/etc/cbb/push/fcm.json` (mode `0600`) and run `sudo systemctl restart cbb-push`.
3. Delete the old key in the Firebase console.

### The push service's VAPID key

`cbb-push` signs each post to a UnifiedPush distributor with its VAPID key (RFC 8292), so that
an endpoint the F-Droid app registered under the key takes posts from `cbb-push` only. The key
is a P-256 key made on `cbb.tools` and kept there encrypted by `systemd-creds` (bound to the
host's key, and to its TPM where it has one), never in plain form on disk:

```sh
sudo sh -c 'umask 077 && openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 |
  systemd-creds encrypt --name=vapid.pem - /etc/cbb/push/vapid.cred'
sudo systemd-creds decrypt --name=vapid.pem /etc/cbb/push/vapid.cred - |
  openssl pkey -pubout > vapid-public.pem
sudo systemctl restart cbb-push
```

The app learns the public half from `keys.json`, where it is listed with `use` `vapid` and the
service's address: copy `vapid-public.pem` to the Mac and add it at the next release with
`release-sign publish -vapid cbb.tools:8767=vapid-public.pem` (or `release-sign renew`). Until
`keys.json` lists it, the app registers without a VAPID key and the distributor takes posts as
before. To change the key, list the new public half beside the old one, wait until the phones
registered again under the new one (a `keys.json` that a 0.6.3 or older device reads must not
list two `vapid` keys under one name, as it takes them for halves of one signer), switch the
service to it, and drop the old one with `-drop` and its pin.

## Bug reports

The apps and `cbb` seal each bug report to the robot's key, an X-Wing key pair the maintainer
made with `cbb-bug keygen` ([Bug reports](../core-api.md#bug-reports)). Its public half is
`ROBOT_KEY_B64` in `core/src/bug.rs`; with it empty, nothing is sent, and a test of the core
fails. The secret was made on the maintainer's Mac, at `~/.config/cbb-release/bug/robot.secret`
(mode `0600`), with a copy in the encrypted backup of the release keys. A copy lies on
`cbb.tools` too, encrypted by `systemd-creds` for the collector alone ([The
collector](#the-collector)), which opens the reports there: they hold templates of the code
and no values put into them, so the secret on the server opens nothing personal. Without it no
report opens, ever.

On `cbb.tools`, nginx serves `bug.cbb.tools` (`packaging/linux/nginx-bug.conf`, installed as
`/etc/nginx/conf.d/bug.cbb.tools.conf`) and passes the posts to `cbb-bug`
(`packaging/linux/cbb-bug.service`, from the Linux release archive), which keeps the sealed
reports by day for 30 days and gives them, still sealed, to the collector on a second loopback
port (`-feed 127.0.0.1:8792`). `bug.cbb.tools` has the server's IPv4 address and an IPv6 address of
its own (`…:2cbb`, like `mail.cbb.tools`' `…:1cbb`, which the server never sends from). Its DNS
records stay unproxied (DNS only): nginx limits each client address, which a proxy would hide.
nginx's ACME module gets the certificate from the `letsencrypt` issuer that `cbb.tools.conf`
declares, as for `dl.cbb.tools`, so no certbot runs.

To set the receiver up, from a release whose Linux archive carries `cbb-bug`:

```sh
sudo install -m 755 -o root -g root cbb-bug /usr/local/bin/cbb-bug
sudo install -m 644 -o root -g root cbb-bug.service /etc/systemd/system/cbb-bug.service
sudo systemctl daemon-reload && sudo systemctl enable --now cbb-bug
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8791/        # 405
sudo install -m 644 -o root -g root nginx-bug.conf /etc/nginx/conf.d/bug.cbb.tools.conf
sudo nginx -t && sudo systemctl reload nginx
curl -s -o /dev/null -w '%{http_code}\n' https://bug.cbb.tools/          # 403, from anywhere
curl -s -o /dev/null -w '%{http_code}\n' -X POST -d x https://bug.cbb.tools/   # 400
```

A later release replaces the binary with the same `install` line and `sudo systemctl restart
cbb-bug`. The reports lie in `/var/lib/private/cbb-bug` (`DynamicUser`, readable by root only).
The collector opens them by itself; to read them by hand, copy the folder to the Mac and open
it there:

```sh
ssh cbb.tools 'sudo tar -C /var/lib/private -czf - cbb-bug' > ~/cbb-bugs.tgz
mkdir -p ~/cbb-bugs && tar -xzf ~/cbb-bugs.tgz -C ~/cbb-bugs
cbb-bug read ~/.config/cbb-release/bug/robot.secret ~/cbb-bugs
```

To replace the key, make a new pair, put its public half in `ROBOT_KEY_B64`, and keep the old
secret until the last release that sealed to it is 30 days old.

## The collector

`cbb-digest` on `cbb.tools` (`packaging/linux/cbb-digest.service`, from the Linux release
archive) gathers what goes wrong and mails it to the maintainer. Every ten minutes it asks its
sources what is new and keeps it as records of one shape for 90 days in
`/var/lib/private/cbb-digest`:

- **GitHub**: the finished runs of the scheduled workflows (`-github-workflows a.yml,b.yml`
  names others), with a red run's failing jobs and steps, asked with a fine-grained token that
  may only read Actions.
- **Machines**: the runs that the maintainer's computers send after their own test runs, with
  `CBB_DIGEST_TOKEN=... cbb-digest send -url https://digest.cbb.tools/v1/runs -job tests -failed
  -log run.log` (`-ok` for a green one; `-log -` reads the log on input, of which the last 8 KiB
  go). Each machine has a token of its own, made on `cbb.tools` with `sudo cbb-digest machine
  NAME`, which prints it once; the collector keeps only its SHA-256 in
  `/etc/cbb/digest/machines.json`. nginx serves `digest.cbb.tools`
  (`packaging/linux/nginx-digest.conf`) and passes the posts to its loopback port 8793.
- **Crash reports**: `cbb-bug`'s sealed reports from its feed, which it opens with the robot's
  secret.
- **Mails** to `*@cbb.tools` from the `cbb_mail` database (`incoming_emails`), read by `psql`
  as the role `cbb_digest`, which may read only the columns the query takes (the default in
  `member/src/digestd/sources.rs`; `-mail-query FILE` gives another, whose columns are `id`,
  `at` in ms, `sender`, `recipient`, `subject`, `body`, and optionally `spam` and `action`).
  A mail that needs an answer (`ai_action_needed`) comes first in the summary; one whose
  `spam_score` is above `-mail-spam-above SCORE` is only counted. Only the sender's domain is
  kept, never the whole address.

It mails at once a red run of any source, a crash fingerprint that reached ten reports in a day,
and a source that failed six rounds in a row; on Monday at 07:00 UTC (`-weekly-hour`) it mails
the week: a table the code builds, under a summary an AI service writes from it. The service is
asked without tools, at a chat completions endpoint (`-ai-url`, `-ai-model`), and only one that
does not train on what it is sent is used; everything it gets is marked as data, so a crafted
mail or log can spoil only the summary. When it does not answer, the table goes alone. Mails
are in Russian (`CBB_LANG=ru` in the unit; `en` for English). Debug mode (`-debug` or `CBB_DEBUG=1`) puts
a failure's real error in the mail; release mode only says that it failed, and the service's
log has the error in both. The weekly summaries are kept in `summaries/`.

Mail goes out through the Cloudflare Worker in `packaging/cloudflare/digest-mail`, since
`cbb.tools` sends no mail itself: the Worker takes the collector's posts with its token and
sends them from `digest@cbb.tools` to the one address its `send_email` binding allows.

Its secrets are encrypted by `systemd-creds` in `/etc/cbb/digest/` (`robot.cred`,
`github.cred`, `ai.cred`, `mail.cred`, and `pgpass.cred`, the database role's password as a
`pgpass` line); a secret left empty turns its part off. The other
settings go in `/etc/cbb/digest.env` as `CBB_DIGEST_FLAGS`. To set it up, from a release whose
Linux archive carries `cbb-digest`:

```sh
sudo install -m 755 -o root -g root cbb-digest /usr/local/bin/cbb-digest
sudo install -d -m 700 /etc/cbb/digest
# The mail database's role, which reads only the columns the collector takes.
pw=$(openssl rand -hex 24)
sudo -u postgres psql -d cbb_mail -v pw="$pw" <<'SQL'
CREATE ROLE cbb_digest LOGIN PASSWORD :'pw';
GRANT CONNECT ON DATABASE cbb_mail TO cbb_digest;
GRANT USAGE ON SCHEMA public TO cbb_digest;
GRANT SELECT (id, sender_email, recipient_email, subject, body_text, received_at, spam_score, ai_action_needed) ON incoming_emails TO cbb_digest;
SQL
printf '127.0.0.1:5432:cbb_mail:cbb_digest:%s\n' "$pw" | sudo systemd-creds encrypt --name=pgpass - /etc/cbb/digest/pgpass.cred
unset pw
# Each secret from a file of its own, then the file goes.
sudo systemd-creds encrypt --name=robot.secret robot.secret /etc/cbb/digest/robot.cred
sudo systemd-creds encrypt --name=github.token github.token /etc/cbb/digest/github.cred
sudo systemd-creds encrypt --name=ai.key ai.key /etc/cbb/digest/ai.cred
sudo systemd-creds encrypt --name=mail.token mail.token /etc/cbb/digest/mail.cred
echo 'CBB_DIGEST_FLAGS="-ai-url URL -ai-model MODEL -mail-url WORKER_URL -mail-db postgresql://cbb_digest@127.0.0.1/cbb_mail"' | sudo tee /etc/cbb/digest.env
sudo install -m 644 -o root -g root cbb-digest.service /etc/systemd/system/cbb-digest.service
sudo systemctl daemon-reload && sudo systemctl enable --now cbb-digest
sudo install -m 644 -o root -g root nginx-digest.conf /etc/nginx/conf.d/digest.cbb.tools.conf
sudo nginx -t && sudo systemctl reload nginx
sudo cbb-digest machine laptop        # the laptop's token, once
```

`cbb-digest -weekly-now` with the same flags sends the week's mail at once, to try the setup.

## Signing for Aurora OS

Aurora OS installs an RPM only when signed with an Open Mobile Platform developer certificate
(profile `regular`, `CN=hunterewok`, GOST R 34.10-2012 key). Updates require the same certificate,
and uninstalling removes the app's OP-TEE key, so every build installed on a phone uses this
certificate.

CI's `Aurora app` jobs build unsigned RPMs. Each release builds the signed RPMs for RuStore and
publishes them (the `aurora` job; a rehearsal builds them unsigned). To build signed RPMs between
releases, run [`.github/workflows/aurora.yml`](../../.github/workflows/aurora.yml) manually from
`main` (**Actions → aurora → Run workflow**); the **aurora** environment admits only `main` and
release tags, so a run from another branch gets no key and fails. A branch's RPM can still be signed
on the maintainer's Mac.

Upload the three secrets from `ci-keys.dmg` on the maintainer's Mac:

```sh
base64 -i hunterewok_key.pem | gh secret set CBB_AURORA_KEY_BASE64 -R HunterEwok/cbb --env aurora
base64 -i hunterewok_cert.pem | gh secret set CBB_AURORA_CERT_BASE64 -R HunterEwok/cbb --env aurora
gh secret set CBB_AURORA_KEY_PASSWORD -R HunterEwok/cbb --env aurora
```

The signing job logs the SHA-256 of the certificate it signs with ("developer certificate:
sha256 …"); it matches `shasum -a 256 hunterewok_cert.pem` of the maintainer's copy when the
secrets hold the right certificate.

`apps/silica/ci.sh` signs the RPMs inside the Platform SDK using `rpmsign-external` (passing the
passphrase via `KEY_PASSPHRASE`); the workflow names them for RuStore's two fields and uploads them
as workflow artifacts: `cbb-rustore-aurora-X.Y.Z-32bit.rpm` (armv7hl) and
`cbb-rustore-aurora-X.Y.Z-64bit.rpm` (aarch64). A phone installs the same files.

## Publishing to the stores

A published release goes on to every store with a publishing API by itself, through
`tools/stores` (`go run ./tools/stores` lists its commands), as `apps/stores.toml` at its tag
says. It puts the build on each store's own stage; release to everyone is one more step, the same
for every store and made from that same build ([Release to everyone](#release-to-everyone)):

| Store | Kind | What goes by itself | What stays by hand |
|---|---|---|---|
| Google Play | Phone, tablet and TV (one bundle), Wear OS (its own bundle) | Both bundles to the testing track of `apps/stores.toml`, release notes, every locale's texts and each kind of picture; job `google-play` in `release.yml`, at the tag | Closed testing's testers, forms |
| RuStore | Android (phone, tablet, TV) | Bundle, ru-RU texts (and the TV texts), icon, screenshots by device type, "What's new", moderation, update priority; job `rustore` in `published.yml` | Alpha and beta testing (RuStore Console only: the API neither makes a testing version nor moves one on), the first version, forms |
| RuStore | Aurora OS, 32-bit and 64-bit | No API: the set to upload, both signed RPMs with the ru-RU page of `apps/silica/store/aurora` (texts, icon, screenshots, "What's new"), checked; job `hand-sets` in `published.yml` ([The sets to upload by hand](#the-sets-to-upload-by-hand)) | Uploading the set in RuStore Console, as its `STEPS.txt` says; the first version |
| AppGallery | Android (phone) | Bundle, every locale's texts, icon, phone screenshots, "What's new"; review unless `release = "manual"`; job `appgallery` in `published.yml` | Open testing (AppGallery Connect only: the Publishing API has none), the first version, forms |
| AppGallery | HarmonyOS (phone, watch) | Off in `apps/stores.toml` until a check and a dry run against AppGallery pass; then the package, the page of `apps/harmony/store` with the phone's and the watch's screenshots, from the Mac | All of it until then: AppGallery Connect |
| App Store | iPhone, iPad, Apple Watch | Off in `apps/stores.toml` until the repository has Apple Watch screenshots; then the version, every locale's texts, screenshots by placement group, App Review's notes, TestFlight's "What to Test", the build, App Review; job `app-store` in `published.yml` (`testflight` in `release.yml` uploads the build) | Forms, the review contact, the first submission |
| F-Droid | Android | Everything: it reads the repository at each tag | |
| Jolla Store, OpenRepos, Chum | Sailfish OS | No API: the set to upload, both RPMs with the en-US page of `apps/silica/store/sailfish`, checked; job `hand-sets` in `published.yml` | Uploading the set, as its `STEPS.txt` says ([Sailfish OS stores](#sailfish-os-stores)) |

### What each release does: `apps/stores.toml`

The release pull request edits `apps/stores.toml`, so the tag's commit says which stores that
release reaches and how. The file has no defaults: `go run ./tools/stores check` (in CI) fails
when a store or a setting is missing or wrong.

| Setting | Meaning |
|---|---|
| `enabled` | The release reaches the store; `reason` says why not. A store that is off fetches nothing, not even the release run's bundle. |
| `write` | The tool writes to the store. With `false` a published release only compares (`-dry-run`), and the owner makes the first write (`first-write`). |
| `release` | Release to everyone: `manual`, the owner's step ([Release to everyone](#release-to-everyone)), or made by the release itself, `at-once` or `staged` (`percent` of users first; the App Store's is Apple's 7-day phased release). It ships `manual`; switching it on is the owner's word. |
| `track` | Google Play only: the testing track, `internal`, `alpha` or `beta`. Production is the release step. |
| `update-priority` | Google Play's in-app update priority and RuStore's `priorityUpdate`, 0 to 5. |

`aurora` and `sailfish`, the stores without a publishing API, take only `enabled` and `reason`.

Every store ships on and writing (`write = true`); before the first tag the owner runs the
`stores` workflow from `main` for `all` stores: `check` (every key works) and `pages` (every store
page against the live one), and reads the one summary. A store that has to be taken back to
compare-only gets `write = false`; then `dry-run` from the release's tag shows all the release would
change, and `first-write` from the same tag writes the page and the package and asks for no review,
so the owner looks at them in the store's console before any reviewer does. The `stores` workflow
does each of them for one store or for all of them in one run (store `all`), each store's job with
that store's secrets only, and writes every store's answer to the run's summary; every command also
takes `-check`, `-pages`, `-dry-run`, `-first-write` and `-skip STORE` on a computer. `-check`,
`-pages` and `-dry-run` work on a store that is off.

A read-only run is held to reading in one place, the tool's HTTP transport: it refuses every request
that is not a read, but for the sign-ins and Google Play's scratch edit (opened, validated and
deleted, never committed), each at its own address only (the key's token address, Google's
Security Token Service and IAM Credentials, RuStore's `/public/auth`, the Publishing API's
edits), and the tests check each store's dry run against the requests its stand-in received.

### Release to everyone

Every store's release to everyone is the same step, `stores STORE -release -version-code N
-percent P`: the `stores` workflow's `release-dry-run`, then `release`, from the release's tag, for
one store or `all` (which takes 100 only). It moves on the version the tag put on the store's stage,
never a new upload, and follows each store's own process and API:

| Store | The stage the tag puts the build on | The release step |
|---|---|---|
| Google Play | The testing track of `apps/stores.toml` | The testing track's release (it must hold exactly version code N; the watch's follows as N plus 1000000000) to production, to P% of users |
| App Store | The version, from the TestFlight build, through App Review, waiting for its developer ("Manually release this version") | Releases the approved version (`appStoreVersionReleaseRequests`), to everyone (`-percent 100`) or by Apple's 7-day phased release (`-phased`) |
| RuStore | The version through moderation, publication type manual | Publishes the approved version (`READY_FOR_PUBLICATION`) by the API's "Manual publication", its share first (`publish-settings`, 5 to 75) when not everyone |
| AppGallery | The version filled in: package, texts, pictures | Submits it for review (the Publishing API has no hold after approval and no open testing), released when it passes: to everyone, or by phase to P% |

A `release` run starts with every chosen store's release dry run, each with that store's secrets
only (job `release-dry-run`), and a store writes only once all of them passed, so one run never
releases in some stores and stops in others; job `released` ends the run's summary with a table of
which stores released and which did not. A store that `apps/stores.toml` has off is left out of
the release step, its dry run too, with a notice.

The guards are the same for every store: the version is named by its version code, which the
store must hold where the step expects it; the share is typed; the step is refused while the store
has `write = false`; and the dry run reads the store and writes nothing. With `release = "at-once"`
or `"staged"`, the release makes the step itself: Google Play's job moves the track's release to
production right after the upload, and the App Store, RuStore and AppGallery take the store's own
automatic release (released when approved). Each path follows the store's own reference: Google
Play's [tracks](https://developers.google.com/android-publisher/tracks), App Store Connect's
[release requests](https://developer.apple.com/documentation/appstoreconnectapi/post-v1-appstoreversionreleaserequests),
RuStore's [manual publication](https://www.rustore.ru/help/en/work-with-rustore-api/api-upload-publication-app/manual-publishing)
and [publication settings](https://www.rustore.ru/help/en/work-with-rustore-api/api-upload-publication-app/publishing-change-settings),
and AppGallery's [app-submit](https://developer.huawei.com/consumer/en/doc/development/AppGallery-connect-References/agcapi-app-submit-0000001158245061).

### The sets to upload by hand

RuStore's Aurora OS card and the Sailfish OS stores have no publishing API, so the published
release makes each of them a set to upload by hand: the `hand-sets` job of `published.yml` runs
`stores aurora` and `stores sailfish` on the release's RPMs and keeps the set as the run's artifact
`aurora-set-vX.Y.Z` or `sailfish-set-vX.Y.Z`. The tool takes only the release's own files (the
names of this version, each an RPM), checks the page against the store's limits (RuStore's Aurora
OS card: name 50 characters, short description 80, full description 4000, a 512 × 512 icon,
9:16 screenshots under 3 MB) and other stores' names, and writes `rpm/`, `title.txt`,
`short_description.txt`, `full_description.txt`, `whats_new.txt` (the version code's
`changelogs/N.txt`), `icon.png`, `screenshots/` and `STEPS.txt`, the store's form step by step. The
same set on a computer:

```sh
go run ./tools/stores aurora -out /tmp/aurora-set \
  cbb-rustore-aurora-X.Y.Z-32bit.rpm cbb-rustore-aurora-X.Y.Z-64bit.rpm
```

The pages are `apps/silica/store/aurora/ru-RU/` and `apps/silica/store/sailfish/en-US/`, with the
files of the other pages; `go run ./tools/icon` writes both icons from the Silica app's own
(`apps/design/icon/aurora.png`). On RuStore's Aurora OS card the version goes to moderation with
manual publication, and is published when the other stores release.

### The store pages

The store pages live in the repository, one set for every store:

- `apps/android/app/fastlane/metadata/android/<locale>/` (fastlane's layout, which F-Droid reads):
  `title.txt`, `short_description.txt`, `full_description.txt`, `changelogs/<versionCode>.txt` and
  `images/` ([Store pictures](#store-pictures)), for Google Play, RuStore and AppGallery's Android
  app. `apps/android/app/fastlane/stores/<locale>/full_description.txt` replaces a locale's
  description for the stores other than F-Droid, where F-Droid's speaks of its own build; RuStore
  and AppGallery get it as plain text. `stores/ru-RU/tv_short_description.txt` and
  `tv_full_description.txt` give RuStore's TV texts (the phone's otherwise),
  `stores/ru-RU/moderator_notes.txt` RuStore's note for moderators (180 characters) and
  `stores/en-US/reviewer_notes.txt` AppGallery's (10 to 300).
- `apps/harmony/store/<AppGallery code>/`: the HarmonyOS app's own page, `title.txt`,
  `short_description.txt`, `full_description.txt` and the pictures (`images/icon.png`,
  `images/phoneScreenshots/`, `images/watchScreenshots/`). Another platform's page is never its
  default: without its texts the check fails once `harmony` is on.
- `apps/ios/fastlane/metadata/<locale>/` and `apps/ios/fastlane/screenshots/<locale>/<set>/`, by
  App Store locale, for the App Store; `apps/ios/fastlane/review_information/notes.txt` is App
  Review's notes (4000 bytes). The review contact stays in App Store Connect, out of the public
  repository.
- The release notes of `changelogs/<versionCode>.txt` under the Android pages are the "What's
  new" of Google Play, RuStore and AppGallery; those under `apps/ios/fastlane/metadata/<locale>/`
  are the App Store's "What's new" and TestFlight's "What to Test" (4000 characters), written for
  the Apple apps. The release pull request writes both for each locale, and the check fails when
  one is missing or longer than the tightest store that shows it.

Each store's required pictures are checked in its default language, RuStore's in `ru-RU`, the only
one it sends. For a language without screenshots of its own, Google Play shows the default
language's and the App Store the primary language's; AppGallery's reference does not say, so the
tool binds the `en-US` pictures to that language itself. Every dry run lists those languages.

Each store has its own language codes; the tool maps them by one table (`tools/stores/languages.go`)
and never sends a folder's name on:

| Language | Google Play, F-Droid (folder) | App Store | AppGallery | RuStore |
|---|---|---|---|---|
| English | `en-US` | `en-US` | `en-US` | |
| Russian | `ru-RU` | `ru` | `ru-RU` | the card |
| Chinese (Simplified) | `zh-CN` | `zh-Hans` | `zh-CN` | |
| Spanish | `es-ES` | `es-ES` | `es-ES` | |
| Arabic | `ar` | `ar-SA` | `ar` | |
| Swahili | `sw` | none | none | |
| Hebrew | `iw-IL` | `he` | `he_IL` | |
| Hindi | `hi-IN` | `hi` | `hi-IN` | |

`check` also looks at each text as fastlane's precheck does: another platform's or store's name
(App Review guideline 2.3.10; Google Play's metadata policy) and words left from a draft. A finding
fails the check for a store that is on and is a note for one that is off; the wording is the
owner's. Apple counts the keywords (100) and App Review's notes in bytes, so a line in Cyrillic
fits half as many letters.

### Keys

Every key follows the store's own current advice, lives in the environment `release` (Settings →
Environments), and is used with the least role that works:

| Store | Key | Least role | Secret | Rotate and revoke |
|---|---|---|---|---|
| Google Play | The service account's JSON key (project `cbb-primary`); Google advises against long-lived keys, and `stores play` also takes a keyless sign-in by Workload Identity Federation, tried with the `stores` workflow's `check-keyless` (the repository variables `CBB_PLAY_WIF_PROVIDER` and `CBB_PLAY_WIF_SERVICE_ACCOUNT`) before the key goes | No Google Cloud role; in Play Console, for `tools.cbb` only: View app information, Release to testing tracks, Manage store presence; the release to everyone (`-release`) also needs Release to production | `CBB_PLAY_SERVICE_ACCOUNT_JSON` | Google Cloud Console → IAM → Service accounts → Keys: add a key, set the secret, delete the old key (deleting revokes it at once) |
| RuStore | API key: key id and private key | Access to `tools.cbb` and the publishing methods | `CBB_RUSTORE_API_KEY_ID`, `CBB_RUSTORE_API_KEY` | RuStore Console → RuStore API: a new key, set both secrets, delete the old key |
| AppGallery | Service Account key (`private.json`), which Huawei advises over API clients; the tool signs a token with it and never sends the key | Developer-level account, role App administrator (submitting a version needs it) | `CBB_APPGALLERY_SERVICE_ACCOUNT`; on the Mac `~/.config/cbb-release/appgallery/service-account.json` | AppGallery Connect → Users and permissions → Service account: a new key, set the secret, delete the old key |
| App Store | App Store Connect team API key (`.p8`), shared with notarization and TestFlight | App Manager (sending a version to App Review needs it) | `CBB_ASC_KEY`, `CBB_ASC_KEY_ID`, `CBB_ASC_ISSUER_ID` | App Store Connect → Users and Access → Integrations: generate a key, set the three secrets, revoke the old key |

Huawei documents the Service Account on the file upload only. `stores appgallery -check` signs in
and reads the app's page, so its first run shows whether the publishing methods take it; if they
refuse it, AppGallery goes back to an API client, never both kinds at once.

What the stores' references leave open, and how the tool reads it:

- RuStore refuses "screenshots of different orientations"; its own list example holds a portrait
  phone screenshot and a landscape tablet one in one version, so the tool reads it per device type.
- AppGallery's `deviceType` on screenshots (4 phone, 7 watch) is sent only for an app of several
  device types, the HarmonyOS app.
- F-Droid takes a folder's name as the language (RFC 5646); Hebrew's folder is Google Play's
  `iw-IL`, which BCP 47 keeps as a deprecated form of `he`.

`go test ./tools/stores` (in CI) runs every store's commands against stand-ins for their APIs,
dry runs and release modes included. Each command answers a refusal with the store's own
message. A store that `apps/stores.toml` has on fails its job at the tag when its secrets are
missing, so no release misses a store quietly; a store without a key is turned off there, with the
reason.

## F-Droid

F-Droid publishes the `fdroid` flavor ([App specification: F-Droid](../apps.md#f-droid)) using the
build recipe in `packaging/fdroid/tools.cbb.yml`, submitted to
[fdroiddata](https://gitlab.com/fdroid/fdroiddata) as `metadata/tools.cbb.yml`.

One-time submission steps:

1. Confirm that `AllowedAPKSigningKeys` is the release certificate's SHA-256
   (`1699cd3736fb41846f57c1dc16e4e4dd9212d70133907e6edf46b3e27ce6b36d`, from
   `apksigner verify --print-certs cbb-fdroid-X.Y.Z.apk`), that `ndk` matches `cbb.ndk` in
   `apps/android/gradle.properties`, and that the `Builds` entry names the latest release.
2. Verify reproducibility on F-Droid's buildserver image in a clone of `fdroiddata`:

   ```sh
   fdroid build -v -l tools.cbb
   ```

3. Open a merge request to `fdroiddata` adding `metadata/tools.cbb.yml`.

After acceptance, F-Droid's update check (`UpdateCheckData` reading
`apps/android/version.properties`) detects each new tag automatically and publishes the project's
signed `cbb-fdroid-X.Y.Z.apk` whenever F-Droid's build reproduces it bit for bit. CI's `fdroid`
job runs `packaging/fdroid/reproduce.sh` on pull requests to catch reproducibility regressions before
tagging.

## Google Play

Google Play publishes the `play` flavor ([App specification: F-Droid](../apps.md#f-droid)): the
full build without the app's own update, as Google Play forbids an app it installed to update
itself. Google Play signs what it publishes with its own app signing key, which Google creates
when the first bundle is uploaded; the release key never goes to Google. Play builds and the
GitHub or F-Droid builds therefore do not update each other: moving between them means
uninstalling, and the phone joins its group again.

The `android` job in `release.yml` builds two bundles signed with the **upload key** and keeps
them as the `google-play` workflow artifact for 30 days, not as release assets:

- `cbb-play-X.Y.Z.aab`: the phone, tablet and TV app (`:app:bundlePlayRelease`);
- `cbb-wear-play-X.Y.Z.aab`: the Wear OS app, whose version code is the phone's plus
  1000000000, because Google Play takes each version code once across all form factors.

Create the upload key once and back it up as the release key is; if it is lost, Play Console
resets it on request:

```sh
keytool -genkeypair -v -keystore cbb-play-upload.jks -alias upload \
  -keyalg RSA -keysize 4096 -validity 36500 -dname "CN=cbb"
base64 -i cbb-play-upload.jks | gh secret set CBB_PLAY_UPLOAD_KEYSTORE_BASE64 -R HunterEwok/cbb --env release
gh secret set CBB_PLAY_UPLOAD_KEYSTORE_PASSWORD -R HunterEwok/cbb --env release
printf upload | gh secret set CBB_PLAY_UPLOAD_KEY_ALIAS -R HunterEwok/cbb --env release
gh secret set CBB_PLAY_UPLOAD_KEY_PASSWORD -R HunterEwok/cbb --env release
```

Without these secrets the release has no bundles for Google Play and warns.

After the draft release exists, the `google-play` job sends both bundles to the testing track
`apps/stores.toml` names (`internal`) in one edit with `go run ./tools/stores play` (the Google
Play Developer API): the phone's bundle to that track, the Wear OS app's to the Wear OS form
factor's own track (`wear:internal`), released to the track's testers, with the update priority and the release notes of
`apps/android/app/fastlane/metadata/android/<locale>/changelogs/<versionCode>.txt` (the phone's
version code), and every locale's store page: the texts, and each kind of picture whose files
differ from Google Play's (by SHA-256), replaced as a whole. Google Play validates the edit before
it is committed, and an edit that fails is deleted. It skips pre-releases, whose version code is
the release's too. Production is the release step ([Release to everyone](#release-to-everyone)):
the owner's `stores` workflow `release`, or this job right after the upload when `release` is
`at-once` or `staged`; it needs the service account's **Release to production** permission too. Without `CBB_PLAY_SERVICE_ACCOUNT_JSON` the job fails while Google Play is on in
`apps/stores.toml`; with Google Play off, the bundles go up by hand from the `google-play` artifact. Create the service account once:

1. In Google Cloud Console, in the project `cbb-primary`, enable the **Google Play Android
   Developer API** and create the service account `play-upload` with no project role; add a JSON
   key to it.
2. In Play Console, **Users and permissions → Invite new users**: the service account's address,
   with the app `tools.cbb` only and only **Release apps to testing tracks**, **Manage store
   presence** (the store page) and **View app information**. The page goes in the same edit as
   the bundles, so without **Manage store presence** Google Play refuses the edit and no bundle
   goes up either; the job then says which permission is missing.
3. Store the key and delete the downloaded file:

   ```sh
   gh secret set CBB_PLAY_SERVICE_ACCOUNT_JSON -R HunterEwok/cbb --env release < play-upload.json
   rm play-upload.json
   ```

Google advises Workload Identity Federation over a service account's key. To try it before the key
goes, the owner sets it up once in the same Google Cloud project and runs the `stores` workflow's
`check-keyless` for `play`; the release jobs keep the key until that check passes:

1. **IAM → Workload Identity Federation → Create pool** `github`, with an OIDC provider `cbb` for
   `https://token.actions.githubusercontent.com`, the attribute mapping `google.subject =
   assertion.sub`, `attribute.repository = assertion.repository`, and the condition
   `assertion.repository == 'HunterEwok/cbb'`.
2. On the service account, grant **Service Account Token Creator** to the principal set
   `principalSet://iam.googleapis.com/projects/NUMBER/locations/global/workloadIdentityPools/github/attribute.repository/HunterEwok/cbb`.
3. Set the repository variables (not secrets: neither is a key)
   `CBB_PLAY_WIF_PROVIDER` (`projects/NUMBER/locations/global/workloadIdentityPools/github/providers/cbb`)
   and `CBB_PLAY_WIF_SERVICE_ACCOUNT` (the service account's address).

The Wear OS form factor must be added in Play Console (**Test and release → Advanced settings →
Form factors**) before its track takes a bundle. CI's `android` job
builds the play bundle on every pull request and fails if the play APK asks for
`REQUEST_INSTALL_PACKAGES` or `UPDATE_PACKAGES_WITHOUT_USER_ACTION`.

In Play Console (the account is a personal one):

1. Create the app `tools.cbb`, free, default language English (United States); its store texts
   and pictures are in `apps/android/app/fastlane/metadata/android`.
2. Upload `cbb-play-X.Y.Z.aab` to the **Closed testing** track, accepting Play App Signing with a
   key Google generates; add the Wear OS form factor and upload `cbb-wear-play-X.Y.Z.aab` to its
   closed track.
3. Fill in **App content**: privacy policy (`docs/guide/privacy.md`), no ads, the Data safety form,
   the declarations for the accessibility service (CopyWatcher, with the consent screen of
   [App specification](../apps.md#android-the-clipboard-without-taps) and a short video), the
   foreground service type `connectedDevice` (with a video), and the app's access for review (a
   test group's QR code and the six-digit code in the review notes).
4. A personal account opens production only after a closed test with at least 12 testers who
   stay opted in for 14 days in a row; then apply for production access in Play Console.

## RuStore

RuStore takes the Android app as a bundle and the Aurora OS app as RPMs:

- **Android**: `cbb-rustore-android-X.Y.Z.aab`, the `rustore` workflow artifact (kept for 30 days,
  not a release asset), goes to RuStore by itself when the release is published (below); by hand,
  it is uploaded from the release run's artifacts. It is the `fdroid` flavor's bundle (`:app:bundleFdroidRelease`):
  no self-update, no Google services, push through UnifiedPush, no Wear OS app. As with Google
  Play, the bundle is signed with an **upload key**, and RuStore signs what it publishes with the
  **app signing key** it was given once, made by the project and never the release key: RuStore's
  build and the GitHub, F-Droid or Google Play builds do not update each other.
- **Aurora OS** (Aurora OS 5 only): upload `cbb-rustore-aurora-X.Y.Z-32bit.rpm` into the 32-bit
  field and `cbb-rustore-aurora-X.Y.Z-64bit.rpm` into the 64-bit one, signed with the `regular`
  developer certificate ([Signing for Aurora OS](#signing-for-aurora-os)), from the set the
  published release makes, with the page and the steps ([The sets to upload by hand](#the-sets-to-upload-by-hand)).

The two Android keys live on the maintainer's Mac in `~/.config/cbb-release/rustore-android/`,
with their passwords in the password manager. They were made once:

```sh
cd ~/.config/cbb-release/rustore-android
keytool -genkeypair -v -keystore cbb-rustore-android-signing.jks -alias cbb \
  -keyalg RSA -keysize 4096 -validity 36500 -dname "CN=cbb Android"
keytool -genkeypair -v -keystore cbb-rustore-android-upload.jks -alias upload \
  -keyalg RSA -keysize 4096 -validity 36500 -dname "CN=cbb Android"
keytool -exportcert -rfc -alias upload -keystore cbb-rustore-android-upload.jks -file upload-cert.pem
base64 -i cbb-rustore-android-upload.jks | gh secret set CBB_RUSTORE_ANDROID_UPLOAD_KEYSTORE_BASE64 -R HunterEwok/cbb --env release
gh secret set CBB_RUSTORE_ANDROID_UPLOAD_KEYSTORE_PASSWORD -R HunterEwok/cbb --env release
printf upload | gh secret set CBB_RUSTORE_ANDROID_UPLOAD_KEY_ALIAS -R HunterEwok/cbb --env release
gh secret set CBB_RUSTORE_ANDROID_UPLOAD_KEY_PASSWORD -R HunterEwok/cbb --env release
```

In RuStore Console, the app's signing key went up encrypted with the PEPK tool and the command
RuStore Console shows (it holds RuStore's encryption key), together with `upload-cert.pem`.
Without the four secrets the release has no RuStore bundle and warns.

When a release is published, `published.yml` (job `rustore`) sends the Android bundle on through
RuStore's publishing API with `go run ./tools/stores rustore`: it takes the `rustore` artifact of
the tag's release run, checks that it is signed and not with the release key, creates a draft of a
new version with the ru-RU page's name, descriptions (plain text), "What's new"
(`ru-RU/changelogs/<versionCode>.txt`), the TV texts and the note for moderators, uploads the
icon, replaces the screenshots, uploads the bundle and sends the draft to moderation with the
update priority of `apps/stores.toml`. Once it passes, the release mode decides: `manual` waits
for the release step ([Release to everyone](#release-to-everyone)), `at-once` goes on sale,
`staged` goes to `percent` of users. A
pre-release stays out. RuStore's API works only once a version is
on sale, and refuses a bundle with a sensitive permission no earlier version had: that version, and
a release published more than 30 days after its tag, go up by hand in RuStore Console. The Aurora OS
RPMs always go up by hand: the API takes only Android files.

RuStore refuses "screenshots of different orientations"; its pages do not say whether that holds
for each device type or for the whole version, but its own list example holds a portrait phone
screenshot and a landscape tablet one in one version, so the tool reads it per device type. For each
type the ru-RU page has pictures of (phone, tablet, TV), it replaces the draft's screenshots of that
type, sent in the orientation of the type's first picture (any other is named in the job's log and
not sent); a type the page has none of keeps what RuStore copied from the version on sale.

The API key is made once in RuStore Console, under "RuStore API": a new key with access to
`tools.cbb` and the publishing methods. RuStore shows its id and gives the private key once:

```sh
printf '%s' 'KEY ID' | gh secret set CBB_RUSTORE_API_KEY_ID -R HunterEwok/cbb --env release
gh secret set CBB_RUSTORE_API_KEY -R HunterEwok/cbb --env release   # paste the private key
```

Without them a published release fails RuStore's job while RuStore is on in `apps/stores.toml`. Run
`published` by hand from `main`, or the `stores` workflow's `check`, to check that RuStore takes
the key: it only asks for a token. A dry run reads the version on sale and its screenshots.

Both need the RuStore Console developer account, the store texts (from
`apps/android/app/fastlane/metadata/android/ru-RU` for Android), the pictures
([Store pictures](#store-pictures)), and the privacy policy link.

## AppGallery

AppGallery keeps a HarmonyOS app and an Android app as two separate apps with two package names
(AppGallery refuses a HarmonyOS package name equal to an Android one):

- **Android** (`tools.cbb`, for Huawei's phones without Google services):
  `cbb-appgallery-android-X.Y.Z.aab`, the `appgallery` workflow artifact (kept for 30 days, not
  a release asset), goes to AppGallery by itself when the release is published (below). It is the `fdroid` flavor's bundle, as for RuStore: no self-update, no Google
  services, push through UnifiedPush, no Wear OS app. It is signed with AppGallery's own **upload
  key**; with App Signing turned on in AppGallery Connect, Huawei makes and keeps the app signing
  key and signs what it publishes, so AppGallery's build and the GitHub, F-Droid, Google Play or
  RuStore builds do not update each other.
- **HarmonyOS** (`tools.cbb.ark`, named for Ark, HarmonyOS's own app platform, since AppGallery
  refuses the system's and the vendor's names in a package name): the phone's and the watch's
  HAP, signed on the maintainer's computer ([Signing for HarmonyOS](#signing-for-harmonyos)).

The Android upload key lives on the maintainer's Mac in `~/.config/cbb-release/appgallery-android/`,
with its password in the password manager. It is made once:

```sh
mkdir -p ~/.config/cbb-release/appgallery-android && cd ~/.config/cbb-release/appgallery-android
keytool -genkeypair -v -keystore cbb-appgallery-android-upload.jks -alias upload \
  -keyalg RSA -keysize 4096 -validity 36500 -dname "CN=cbb Android"
keytool -exportcert -rfc -alias upload -keystore cbb-appgallery-android-upload.jks -file upload-cert.pem
base64 -i cbb-appgallery-android-upload.jks | gh secret set CBB_APPGALLERY_ANDROID_UPLOAD_KEYSTORE_BASE64 -R HunterEwok/cbb --env release
gh secret set CBB_APPGALLERY_ANDROID_UPLOAD_KEYSTORE_PASSWORD -R HunterEwok/cbb --env release
printf upload | gh secret set CBB_APPGALLERY_ANDROID_UPLOAD_KEY_ALIAS -R HunterEwok/cbb --env release
gh secret set CBB_APPGALLERY_ANDROID_UPLOAD_KEY_PASSWORD -R HunterEwok/cbb --env release
```

In AppGallery Connect, App Signing takes `upload-cert.pem` as the upload certificate. Without the
four secrets the release has no AppGallery bundle and warns. Both apps need the store texts, the
pictures ([Store pictures](#store-pictures)) and the privacy policy link.

When a release is published, `published.yml` (job `appgallery`) sends the Android bundle on with
`go run ./tools/stores appgallery` (AppGallery Connect's Publishing API): it takes the `appgallery`
artifact (kept for 30 days) of the tag's release run, finds the app by its package name, binds each
locale's icon and phone screenshots (AppGallery's Android app is a phone app: its API has no tablet
or TV type), uploads the bundle, and sets each locale's name, descriptions (plain text) and "What's
new". With `release = "manual"` it stops there and the release step submits the version
([Release to everyone](#release-to-everyone); the API has no hold after approval); otherwise it submits it for review with
`reviewer_notes.txt` as the remark, released when it passes (`staged`: AppGallery's phased
release); while AppGallery still parses the bundle it tries again every two minutes, for twenty.
A pre-release stays out, and the first version goes up by hand.

The Service Account is made once in AppGallery Connect, **Users and permissions → Service account →
Create**, at the Developer level with the role **App administrator**; AppGallery Connect gives its
key file once:

```sh
mkdir -p ~/.config/cbb-release/appgallery && mv ~/Downloads/private.json ~/.config/cbb-release/appgallery/service-account.json
gh secret set CBB_APPGALLERY_SERVICE_ACCOUNT -R HunterEwok/cbb --env release < ~/.config/cbb-release/appgallery/service-account.json
go run ./tools/stores appgallery -check -key ~/.config/cbb-release/appgallery/service-account.json
```

The `stores` workflow's `check` for `appgallery` and `harmony` does the same from GitHub.

The HarmonyOS app is signed on the Mac ([Signing for HarmonyOS](#signing-for-harmonyos)), so it goes
up from there, once `apps/stores.toml` turns `harmony` on, with the same key: its package and the
page of `apps/harmony/store` (its own texts, and the phone's and the watch's screenshots, by device
type):

```sh
go run ./tools/stores appgallery -key ~/.config/cbb-release/appgallery/service-account.json \
  -package tools.cbb.ark -dry-run cbb-harmony-X.Y.Z.app
```

The HarmonyOS app goes through the HarmonyOS publishing API, which Huawei documents apart from
AppGallery Connect's (HarmonyOS developer documentation, "Publishing API 指南"), so the tool follows
it for `tools.cbb.ark` and keeps AppGallery Connect's `/publish/v2` for the Android app:
`/publish/v3/app-info`, `app-language-info`, `app-file-info` (the icons and screenshots, each list
by language and device type: 4 for the phone, 12 for the smart watch), `app-package-info`, then the
package's compile status (`/publish/v3/package/compile/status`, read again every two minutes while
AppGallery compiles), and `app-submit` with a JSON body. The app id (`/publish/v2/appid-list`) and the
upload address (`/publish/v2/upload-url/for-obs`) are the same for both apps, as that documentation
names them. Its phased release is a 7-day one with no share (`releasePhase` 3), so the HarmonyOS
app's release step takes `-percent 100`, with `-phased` for the phased release, and its `staged`
release mode takes no `percent`. The API reads a HarmonyOS test version but makes none
(`app-submit` takes the whole network or an enterprise's private release only), so testing stays in
AppGallery Connect. `harmony` stays off until the page has the phone's and the watch's screenshots
and a `-check` and a dry run against the live app have passed.

## Sailfish OS stores

Each release carries the Sailfish OS app as `cbb-sailfish-X.Y.Z-armv7hl.rpm` and
`cbb-sailfish-X.Y.Z-aarch64.rpm` (the release's `sailfish` job, `apps/silica/ci.sh` with
`SYSTEM=sailfish`), unsigned, after Harbour's own validator passed them (`HARBOUR=1`, which runs
the Platform SDK's `rpmvalidation` on each RPM and fails the job on an error):

- **Jolla Store**: upload both RPMs at [Jolla Harbour](https://harbour.jolla.com) ("Add app",
  with the Jolla account; no separate developer account). Jolla checks each version by hand and
  signs what it publishes. Its rules allow only the system libraries on Harbour's list, so the
  package carries the Rust core inside it and requires nothing of its own (`harbour-cbb.spec`).
- **OpenRepos** ([openrepos.net](https://openrepos.net)) and **Chum**: the same RPMs, as the
  community stores take them.

The published release puts both RPMs, the en-US page and the steps in one set
([The sets to upload by hand](#the-sets-to-upload-by-hand)) while `apps/stores.toml` has
`sailfish` on.

## Signing for HarmonyOS

AppGallery takes the HarmonyOS app as a HAP signed with the release certificate and profile that
AppGallery Connect gives for `tools.cbb.ark`. As with Aurora OS, the key never reaches CI or
`build-profile.json5`: the HAP is built unsigned (`apps/harmony/build.sh hap`, with the HarmonyOS
command line tools) and signed on the maintainer's computer:

```sh
export HAP_SIGN_TOOL=PATH/hap-sign-tool.jar  # the SDK's toolchains/lib
export CBB_HARMONY_KEYSTORE_PASSWORD=...     # from the password manager, for this shell only
sh apps/harmony/sign.sh ~/.config/cbb-release/harmony entry-default-unsigned.hap cbb-harmony-X.Y.Z.hap
sh apps/harmony/sign.sh ~/.config/cbb-release/harmony wearable-default-unsigned.hap cbb-harmony-watch-X.Y.Z.hap
```

`~/.config/cbb-release/harmony` holds `key.p12` (the key store made with the certificate
request, CSR, that AppGallery Connect asks for), `release.cer` (the release certificate) and
`release.p7b` (the release profile), and beside them `debug.p12` and `debug.cer`, a key of its own
with its debug certificate, for a debug profile once a phone is registered. They were made once:

```sh
cd ~/.config/cbb-release/harmony
keytool -genkeypair -alias cbb -keyalg EC -groupname secp256r1 -sigalg SHA256withECDSA \
  -keystore key.p12 -storetype pkcs12 -validity 36500 -dname "CN=cbb HarmonyOS"
keytool -certreq -alias cbb -keystore key.p12 -sigalg SHA256withECDSA -file release.csr
keytool -genkeypair -alias cbb-debug -keyalg EC -groupname secp256r1 -sigalg SHA256withECDSA \
  -keystore debug.p12 -storetype pkcs12 -validity 36500 -dname "CN=cbb HarmonyOS debug"
keytool -certreq -alias cbb-debug -keystore debug.p12 -sigalg SHA256withECDSA -file debug.csr
```

In AppGallery Connect, under "Certificates, App ID & Profile", `release.csr` became the release
certificate and `debug.csr` the debug one, and the release profile of `tools.cbb.ark` names the
release certificate, with no restricted permission. A `.cer` from AppGallery Connect is a chain:
Huawei's root, Huawei's intermediate, and last the app's own certificate, whose public key is the
CSR's (`openssl req -in release.csr -noout -pubkey` against the last certificate's). That last
certificate's SHA-256 fingerprint is in `FINGERPRINT` of both copies of `common/WatchState.ets`:
the watch app reaches the phone app through Wear Engine only with it, and `sign.sh` refuses a
package whose signature does not carry that certificate. Wear Engine's `client_id` goes in the
watch module's `module.json5`. The app asks for no restricted permission: it reads the clipboard
only through the system's paste button, so `ohos.permission.READ_PASTEBOARD` is not requested.
Before the first upload AppGallery needs the privacy policy link (whose "What the phone apps may
use" lists each permission's purpose) and the continuous task's reason (keeping the group in
sync while the app is in the background).

## Store pictures

The Android stores' pictures are in `apps/android/app/fastlane/metadata/android/<locale>/images`,
where F-Droid reads them; `tools/stores` sends the same files to Google Play, RuStore and
AppGallery ([Publishing to the stores](#publishing-to-the-stores)), and the App Store's are in
`apps/ios/fastlane/screenshots` ([iPhone app to TestFlight](#iphone-app-to-testflight)):

- `icon.png` (en-US, which F-Droid shows for every language): 512 by 512, opaque to its edges, as
  RuStore asks; written by `go run ./tools/icon`, which CI checks.
- `phoneScreenshots/1.png` to `4.png` (en-US and ru-RU): 1233 by 2193 pixels (9:16), opaque, under
  3 MB: Home light and dark, a device's details and Settings, with the App Store's made-up group.
- `featureGraphic.png` (en-US and ru-RU, the same picture, without words): 1024 by 500, opaque,
  cut from the App Store's header artwork (the icon between six kinds of device); Google Play
  requires it, and F-Droid shows it above the description. It is replaced by hand.
- `wearScreenshots/1.png` to `3.png` (en-US and ru-RU): the Wear OS app, 454 by 454 pixels,
  square and opaque, without the watch's frame or round mask, as Google Play asks of a Wear OS
  app: the switches, the devices and the latest events, with the same made-up group.
- `tvScreenshots/1.png` to `4.png` (en-US and ru-RU): the app on a TV, 1920 by 1080 (16:9),
  opaque: Home light and dark, a device's details and Appearance, with the TV an ordinary member of
  the same made-up group, as Google Play asks of an Android TV app.
- `tenInchScreenshots/1.png` to `4.png` (en-US and ru-RU): the app on a tablet lying down,
  1920 by 1080 (16:9), opaque, the size RuStore recommends: Home light and dark with the sidebar, a
  device's details beside the devices and Appearance, with the tablet in the phone's place in the
  same made-up group.
- `tvBanner.png` (en-US): Google Play's TV banner, 1280 by 720, the TV launcher's banner
  (`@drawable/banner`) drawn larger.

They suit all three stores at once: Google Play takes 2 to 8 phone screenshots in 9:16 with sides
from 320 to 3840 pixels, RuStore at least 3 of at most 2160 by 3840 and 3 MB, in 16:9 (9:16
standing). After a change to the screens, draw them all again with one command (on Linux, as
CI's Android jobs), look at them and commit them; it ends with `go run ./tools/stores check`:

```sh
sh apps/android/screenshots.sh
```

The App Store's pictures come from one command on a Mac with Xcode, which ends with the same
check:

```sh
sh apps/ios/screenshots.sh
```

It takes, with the debug build's made-up group (`-showcase`), Home in every language and a
device's card in English on an iPhone simulator with the Dynamic Island's medium display
(`PhoneHomeUITests`, 1206 by 2622), Home, a card and Settings on a 13-inch iPad simulator
(`PadUITests`), and the watch app's list in every language on an Apple Watch simulator, into
`apps/ios/fastlane/screenshots/<locale>/iphone`, `ipad` and `watch`. `CBB_IPHONE`, `CBB_IPAD` and
`CBB_WATCH` name other simulators.

AppGallery's HarmonyOS page needs the phone's and the watch's screenshots in
`apps/harmony/store/en-US/images/phoneScreenshots` and `watchScreenshots`. The HarmonyOS app has
no made-up group yet, so they cannot be drawn by one command: until it has one, the HarmonyOS
app stays off in `apps/stores.toml`.

The Aurora OS app's pictures (RuStore's Aurora OS card) are taken on a phone, with the same
made-up group: the app started inside its sandbox with the URL `cbb-showcase:<language>` (a URL,
as sailjail passes the app only the files and URLs of its `Exec` line's `%U`) shows the group and
saves nothing. As `defaultuser` over SSH:

```sh
invoker --type=silica-qt5 -s /usr/bin/tools.cbb.aurora cbb-showcase:ru
```

Aurora lets no app but the system's take the screen, so the person at the phone takes each picture
with both volume keys at once; they land in `~/Pictures/Screenshots`, 720 by 1440. RuStore asks
for 9:16, so they are cut to 720 by 1280 (100 pixels off the top, the status bar, and 60 off the
bottom), and go in `apps/silica/store/aurora/ru-RU/images/phoneScreenshots/`. The Sailfish OS
stores' pictures are to be taken the same way on a Sailfish OS phone, with `cbb-showcase:en` and
`/usr/bin/harbour-cbb` (not tried yet: the project has no Sailfish OS phone), into `apps/silica/store/sailfish/en-US/images/phoneScreenshots/`; until
they are there, `sailfish` stays off in `apps/stores.toml`.

