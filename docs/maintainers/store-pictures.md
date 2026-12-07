<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Store pictures

For maintainers. Store pictures.

The Android stores' pictures are in `apps/android/app/fastlane/metadata/android/<locale>/images`,
where F-Droid reads them; `tools/stores` sends the same files to Google Play, RuStore and
AppGallery ([Publishing to the stores](stores.md#publishing-to-the-stores)), and the App Store's are in
`apps/ios/fastlane/screenshots` ([iPhone app to TestFlight](signing-macos.md#iphone-app-to-testflight)):

- `icon.png` (en-US, which F-Droid shows for every language): 512 by 512, opaque to its edges, as
  RuStore asks; written by `go run ./tools/icon`, which CI checks.
- `phoneScreenshots/1.png` to `4.png` (en-US and ru-RU): 1233 by 2193 pixels (9:16), opaque, under
  3 MB: Home light and dark, a device's details and Settings, with the App Store's made-up group.
- `featureGraphic.png` (en-US and ru-RU, the same picture, without words): 1024 by 500, opaque,
  cut from the App Store's header artwork (the icon between six kinds of device); Google Play
  requires it, and F-Droid shows it above the description. It is replaced by hand.
- `wearScreenshots/1.png` to `3.png` (en-US and ru-RU): the Wear OS app, 454 by 454 pixels,
  square and opaque, without the watch's frame or round mask, as Google Play asks of a Wear OS
  app: the switches, the devices and the latest events, with the same made-up group.
- `tvScreenshots/1.png` to `4.png` (en-US and ru-RU): the app on a TV, 1920 by 1080 (16:9),
  opaque: Home light and dark, a device's details and Appearance, with the TV an ordinary member of
  the same made-up group, as Google Play asks of an Android TV app.
- `tenInchScreenshots/1.png` to `4.png` (en-US and ru-RU): the app on a tablet lying down,
  1920 by 1080 (16:9), opaque, the size RuStore recommends: Home light and dark with the sidebar, a
  device's details beside the devices and Appearance, with the tablet in the phone's place in the
  same made-up group.
- `tvBanner.png` (en-US): Google Play's TV banner, 1280 by 720, the TV launcher's banner
  (`@drawable/banner`) drawn larger.

They suit all three stores at once: Google Play takes 2 to 8 phone screenshots in 9:16 with sides
from 320 to 3840 pixels, RuStore at least 3 of at most 2160 by 3840 and 3 MB, in 16:9 (9:16
standing). After a change to the screens, draw them all again with one command (on Linux, as
CI's Android jobs), look at them and commit them; it ends with `go run ./tools/stores check`:

```sh
sh apps/android/screenshots.sh
```

The App Store's pictures come from one command on a Mac with Xcode, which ends with the same
check:

```sh
sh apps/ios/screenshots.sh
```

It takes, with the debug build's made-up group (`-showcase`), Home in every language and a
device's card in English on an iPhone simulator with the Dynamic Island's medium display
(`PhoneHomeUITests`, 1206 by 2622), Home, a card and Settings on a 13-inch iPad simulator
(`PadUITests`), and the watch app's list in every language on an Apple Watch simulator, into
`apps/ios/fastlane/screenshots/<locale>/iphone`, `ipad` and `watch`. `CBB_IPHONE`, `CBB_IPAD` and
`CBB_WATCH` name other simulators.

AppGallery's HarmonyOS page needs the phone's and the watch's screenshots in
`apps/harmony/store/en-US/images/phoneScreenshots` and `watchScreenshots`. The HarmonyOS apps show
the same made-up group when started with the parameter `showcase`, without the engine or Wear
Engine, keeping nothing; on an emulator of DevEco Studio, with `hdc` from its SDK:

```sh
hdc shell aa start -b tools.cbb.ark -a EntryAbility --ps showcase on
hdc shell aa start -b tools.cbb.ark -a WearAbility --ps showcase phone
hdc shell aa start -b tools.cbb.ark -a WearAbility --ps showcase away
hdc shell snapshot_display -f /data/local/tmp/shot.jpeg
hdc file recv /data/local/tmp/shot.jpeg
```

`phone` shows the watch with its phone in reach, `away` with the phone out of reach and its last
state. Until the pictures are taken that way and committed, the HarmonyOS app stays off in
`apps/stores.toml`.

The Aurora OS app's pictures (RuStore's Aurora OS card) are taken on a phone, with the same
made-up group: the app started inside its sandbox with the URL `cbb-showcase:<language>` (a URL,
as sailjail passes the app only the files and URLs of its `Exec` line's `%U`) shows the group and
saves nothing. As `defaultuser` over SSH:

```sh
invoker --type=silica-qt5 -s /usr/bin/tools.cbb.aurora cbb-showcase:ru
```

Aurora lets no app but the system's take the screen, so the person at the phone takes each picture
with both volume keys at once; they land in `~/Pictures/Screenshots`, 720 by 1440. RuStore asks
for 9:16, so they are cut to 720 by 1280 (100 pixels off the top, the status bar, and 60 off the
bottom), and go in `apps/silica/store/aurora/ru-RU/images/phoneScreenshots/`. The Sailfish OS
stores' pictures are to be taken the same way on a Sailfish OS phone, with `cbb-showcase:en` and
`/usr/bin/harbour-cbb` (not tried yet: the project has no Sailfish OS phone), into `apps/silica/store/sailfish/en-US/images/phoneScreenshots/`; until
they are there, `sailfish` stays off in `apps/stores.toml`.
