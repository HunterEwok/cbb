<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Signing for HarmonyOS

For maintainers. Signing for HarmonyOS.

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
