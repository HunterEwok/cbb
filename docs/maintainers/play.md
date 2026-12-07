<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Google Play

For maintainers. Google Play.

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
the release's too. Production is the release step ([Release to everyone](stores.md#release-to-everyone)):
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
