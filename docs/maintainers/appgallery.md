<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# AppGallery

For maintainers. AppGallery.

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
  HAP, signed on the maintainer's computer ([Signing for HarmonyOS](signing-harmony.md#signing-for-harmonyos)).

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
pictures ([Store pictures](store-pictures.md#store-pictures)) and the privacy policy link.

When a release is published, `published.yml` (job `appgallery`) sends the Android bundle on with
`go run ./tools/stores appgallery` (AppGallery Connect's Publishing API): it takes the `appgallery`
artifact (kept for 30 days) of the tag's release run, finds the app by its package name, binds each
locale's icon and phone screenshots (AppGallery's Android app is a phone app: its API has no tablet
or TV type), uploads the bundle, and sets each locale's name, descriptions (plain text) and "What's
new". With `release = "manual"` it stops there and the release step submits the version
([Release to everyone](stores.md#release-to-everyone); the API has no hold after approval); otherwise it submits it for review with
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

The HarmonyOS app is signed on the Mac ([Signing for HarmonyOS](signing-harmony.md#signing-for-harmonyos)), so it goes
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
