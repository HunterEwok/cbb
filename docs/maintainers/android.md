<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Android

For maintainers. Android signing key, Firebase for push and the push service's VAPID key.

## Android signing key

The `android` job in `.github/workflows/release.yml` builds three signed APKs from the tag—the full
phone build (`cbb-X.Y.Z.apk`), the F-Droid build (`cbb-fdroid-X.Y.Z.apk`), and the Wear OS app
(`cbb-wear-X.Y.Z.apk`)—verifies all three with `apksigner verify --print-certs`, checks with
`apps/android/abis.sh` that every processor the phone's APKs carry libraries for (`arm64-v8a`,
`armeabi-v7a`, `x86`, `x86_64`) has the core `libcbb_ffi.so`, and generates
`sbom-android.cdx.json`. The store bundles ([Google Play](play.md#google-play), [RuStore](rustore.md#rustore),
[AppGallery](appgallery.md#appgallery)) are signed with each store's own upload key; the job fails if a bundle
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
