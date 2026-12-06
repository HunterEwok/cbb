<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Releases

For maintainers. Prepare and publish a release, release archives, test builds, what a release is
built from and a rehearsal of a release.

## Prepare and publish a release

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
   ([Signed releases](signed-releases.md#signed-releases)).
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

## Release archives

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

## Test builds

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

## What a release is built from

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

## A rehearsal of a release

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
