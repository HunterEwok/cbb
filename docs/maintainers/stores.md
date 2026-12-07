<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Publishing to the stores

For maintainers. What each release does: `apps/stores.toml`, release to everyone, the sets to upload
by hand, the store pages and keys.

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
| Jolla Store, OpenRepos, Chum | Sailfish OS | No API: the set to upload, both RPMs with the en-US page of `apps/silica/store/sailfish`, checked; job `hand-sets` in `published.yml` | Uploading the set, as its `STEPS.txt` says ([Sailfish OS stores](sailfish.md#sailfish-os-stores)) |

## What each release does: `apps/stores.toml`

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

## Release to everyone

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

## The sets to upload by hand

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

## The store pages

The store pages live in the repository, one set for every store:

- `apps/android/app/fastlane/metadata/android/<locale>/` (fastlane's layout, which F-Droid reads):
  `title.txt`, `short_description.txt`, `full_description.txt`, `changelogs/<versionCode>.txt` and
  `images/` ([Store pictures](store-pictures.md#store-pictures)), for Google Play, RuStore and AppGallery's Android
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

## Keys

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
