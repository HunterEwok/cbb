<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# RuStore

For maintainers. RuStore.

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
  developer certificate ([Signing for Aurora OS](signing-aurora.md#signing-for-aurora-os)), from the set the
  published release makes, with the page and the steps ([The sets to upload by hand](stores.md#the-sets-to-upload-by-hand)).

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
for the release step ([Release to everyone](stores.md#release-to-everyone)), `at-once` goes on sale,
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
([Store pictures](store-pictures.md#store-pictures)), and the privacy policy link.
