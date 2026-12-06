<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# F-Droid

For maintainers. F-Droid.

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
