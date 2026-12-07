<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-143: Release publishes through store APIs

- Status: accepted
- Decided: the owner, 2026-12-04

## Decision

A release reaches every store with a publishing API by itself (the owner, 2026-12-04: a release in
git updates and publishes in the stores whatever they allow; all stores start together, each
store's own documented process first): one tool, `tools/stores`, puts the build, every language's
texts and pictures and the release notes on each store's own stage, from one set of store pages in
the repository (`apps/android/app/fastlane`, `apps/ios/fastlane`, `apps/harmony/store`): Google
Play's testing track, the App Store's version in App Review from the TestFlight build, RuStore's
moderation with manual publication, AppGallery's version filled in (its HarmonyOS app from the Mac,
where it is signed).

Release to everyone is one step, the same for every store and made from that same build, never a
new upload: the owner's run of the `stores` workflow (`release`, for one store or all, version code
and share typed, dry run first), or the release's own where `apps/stores.toml` says so; it ships as
the owner's step. The step follows each store's API: Google Play promotes the track's release, the
App Store releases the version waiting for its developer, RuStore's "Manual publication" publishes
the approved version, AppGallery's submission is the release (its API has no hold after approval).
Testing stages the APIs do not reach (RuStore's alpha and beta, AppGallery's open testing) stay in
the stores' consoles.

`apps/stores.toml`, which the tag carries, says for each store whether the release reaches it,
whether the tool writes there and how the release to everyone goes, with no defaults in the code.
Each store's key follows the store's current advice (AppGallery's Service Account; Google Play's
Workload Identity Federation once its check passes). Where a store has no API (RuStore's Aurora OS
card, Jolla Harbour, OpenRepos and Chum) the published release makes a set checked against the
store's limits, uploaded by hand; each store's forms and first version stay by hand; F-Droid reads
the repository itself.

## Consequences

It replaces `tools/playupload` and RuStore's shell script, whose tests live on in `tools/stores`.
