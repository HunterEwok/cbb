<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Repository

For maintainers. Account and repository settings.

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
  ([Signing for Aurora OS](signing-aurora.md#signing-for-aurora-os)). Restrict **Deployment branches and tags** to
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
secrets; see [A rehearsal of a release](releases.md#a-rehearsal-of-a-release)).

| Secret | Purpose | Procedure |
|---|---|---|
| `CBB_ANDROID_KEYSTORE_BASE64`, `CBB_ANDROID_KEYSTORE_PASSWORD`, `CBB_ANDROID_KEY_ALIAS`, `CBB_ANDROID_KEY_PASSWORD` | Android release signing key | [Android signing key](android.md#android-signing-key) |
| `CBB_PLAY_UPLOAD_KEYSTORE_BASE64`, `CBB_PLAY_UPLOAD_KEYSTORE_PASSWORD`, `CBB_PLAY_UPLOAD_KEY_ALIAS`, `CBB_PLAY_UPLOAD_KEY_PASSWORD` | Google Play upload key for the Play bundles | [Google Play](play.md#google-play) |
| `CBB_PLAY_SERVICE_ACCOUNT_JSON` | Google Cloud service account key that sends the Play bundles to the internal testing track, with the store page | [Google Play](play.md#google-play) |
| `CBB_RUSTORE_ANDROID_UPLOAD_KEYSTORE_BASE64`, `CBB_RUSTORE_ANDROID_UPLOAD_KEYSTORE_PASSWORD`, `CBB_RUSTORE_ANDROID_UPLOAD_KEY_ALIAS`, `CBB_RUSTORE_ANDROID_UPLOAD_KEY_PASSWORD` | RuStore upload key for the RuStore bundle | [RuStore](rustore.md#rustore) |
| `CBB_RUSTORE_API_KEY_ID`, `CBB_RUSTORE_API_KEY` | RuStore API key that sends the RuStore bundle and store page to moderation when a release is published | [RuStore](rustore.md#rustore) |
| `CBB_APPGALLERY_ANDROID_UPLOAD_KEYSTORE_BASE64`, `CBB_APPGALLERY_ANDROID_UPLOAD_KEYSTORE_PASSWORD`, `CBB_APPGALLERY_ANDROID_UPLOAD_KEY_ALIAS`, `CBB_APPGALLERY_ANDROID_UPLOAD_KEY_PASSWORD` | AppGallery upload key for the AppGallery Android bundle | [AppGallery](appgallery.md#appgallery) |
| `CBB_APPGALLERY_SERVICE_ACCOUNT` | AppGallery Connect Service Account's key file that sends the AppGallery Android bundle and store page when a release is published | [AppGallery](appgallery.md#appgallery) |
| `CBB_WINDOWS_CERT_BASE64`, `CBB_WINDOWS_CERT_PASSWORD` | Windows Authenticode certificate | [Signing for Windows](signing-windows.md#signing-for-windows) |
| `CBB_APPLE_DEVID_APP_P12`, `CBB_APPLE_DEVID_APP_PASSWORD` | Apple Developer ID Application certificate | [Signing for macOS](signing-macos.md#signing-for-macos) |
| `CBB_APPLE_DEVID_INSTALLER_P12`, `CBB_APPLE_DEVID_INSTALLER_PASSWORD` | Apple Developer ID Installer certificate (`.pkg`) | [Signing for macOS](signing-macos.md#signing-for-macos) |
| `CBB_APPLE_DISTRIBUTION_P12`, `CBB_APPLE_DISTRIBUTION_PASSWORD`, `CBB_APPLE_PROFILES` | Apple Distribution certificate and App Store profiles (TestFlight) | [Signing for macOS](signing-macos.md#signing-for-macos) |
| `CBB_ASC_KEY`, `CBB_ASC_KEY_ID`, `CBB_ASC_ISSUER_ID` | App Store Connect API key (App Manager role) for notarization, TestFlight and the App Store's version | [Signing for macOS](signing-macos.md#signing-for-macos) |
| `CBB_OPENWRT_FEED_KEY` | OpenWrt apk feed ECDSA P-256 signing key | [The OpenWrt feed](distribution.md#the-openwrt-feed) |
| `CBB_HOMEBREW_TAP_KEY` | SSH deploy key for `HunterEwok/homebrew-tap` | [Homebrew](distribution.md#homebrew) |

GitHub does not allow reading secret values back. Generate every key on the maintainer's Mac and
store an encrypted offline backup (an encrypted disk image or password manager) before uploading
it:

```sh
gh secret set NAME --env release < file
```

You can also add secrets in **Settings → Environments → release → Add environment secret**.
