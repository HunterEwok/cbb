<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The apps

For anyone using the Connect Beyond Borders apps on a phone, tablet, watch, TV, or computer. For
installing the background service on computers, routers, and servers, see
[Installing](install.md). For engineering details, see [App specification](../apps.md).

Connect Beyond Borders provides native apps for phones, tablets, watches, Android TV, and desktop
computers. Phone apps can hold the group's main key and manage devices; desktop apps provide a
window and menu icon over the background service running on that computer.

## Available apps

| App | Where to get it | Notes |
|---|---|---|
| **Android** (Android 10 or later) | `cbb-X.Y.Z.apk` in each [GitHub release](https://github.com/HunterEwok/cbb/releases) | Includes Wear OS watch support, self-updates, and push notifications |
| **Android without Google** (F-Droid build) | `cbb-fdroid-X.Y.Z.apk` in each [GitHub release](https://github.com/HunterEwok/cbb/releases) | Reproducible build with no Google Play services; uses UnifiedPush for closed-app notifications and omits Wear OS |
| **Android TV, Google TV, and Fire OS** | Same Android APK (`cbb-X.Y.Z.apk` or `cbb-fdroid-X.Y.Z.apk`) | D-pad interface; joins as a receive-only member |
| **iPhone and iPad** (iOS 17 or later) | Comes in version 0.7; until then, built from `apps/ios` with Xcode | Control Center switch requires iOS 18 or later |
| **Apple Watch** (watchOS 10 or later) | Bundled with the iPhone app | Works through the paired iPhone, and over the internet when that is out of reach |
| **Wear OS** (Wear OS 3 or later) | `cbb-wear-X.Y.Z.apk` in each [GitHub release](https://github.com/HunterEwok/cbb/releases) (install with `adb install`) | Works through the paired Android phone (full build) |
| **Aurora OS and Sailfish OS** | Built from `apps/silica` (signed RPMs for Aurora OS 5.1.5) | Stores keys in OP-TEE (the main key behind an app PIN) on Aurora 5; file keys on Aurora 4 and Sailfish OS |
| **HarmonyOS** (HarmonyOS 5 or later, phone, tablet, and watch) | Waits for AppGallery; until then, built from `apps/harmony` | Stores keys in HUKS; watch app works through the paired HarmonyOS phone |
| **Mac app** (macOS 14 or later) | `cbb-X.Y.Z.pkg` in each [GitHub release](https://github.com/HunterEwok/cbb/releases) | Menu bar app installed together with the background service |
| **Tray app for Linux and Windows** | Included in the Windows and Linux (x86-64, ARM64) release archives | Installed automatically with the service (requires GTK 4 and WebKitGTK 6.0 on Linux) |

For which apps have been tested on real hardware versus emulators and CI, see
[Platform parity](../parity.md#on-real-devices).

## Phones

### Start or join a group

When you open the app with no group configured, you have three choices:

- **Create a group:** The app creates the group's main key inside your phone's security hardware
  (Secure Enclave on iPhone, Keystore on Android, OP-TEE on Aurora OS 5, or HUKS on HarmonyOS)
  and asks you to confirm with your face, fingerprint, passcode, or (on Aurora OS) the app's own
  PIN. It then shows the group's **recovery key** once and offers **Write on a sheet**, **Write
  to YubiKey** (over NFC or USB-C where supported), or both. After you save it, the app opens
  **Home**, where **+** adds a device.
- **Join a group:** Opens the camera to scan the code that **Add a device** shows on the group's
  main device. **Show QR Code** shows this phone's own QR code and eight digits instead, for the main
  device to scan or type. A phone always joins as a member; the main device can promote it to an admin afterward.
- **Join with an invitation:** Joins a group over the internet, through the group's server. It scans
  the invitation's QR code or takes its text; it also opens the
  invitation's file.

To add a device from **Home** on the main device, tap **+** and choose **Add a device** or
**Send an invitation** (for a device that is [not on the local
network](over-the-internet.md#a-computer-that-is-not-on-the-local-network-an-invitation)).
**Add a device** opens the camera to scan the new device's code. You can also type the eight digits
the new device shows, or let a new device with a camera scan this phone's code (**Show QR Code**).
The app then asks about the new device by its name.

### Everyday syncing

The **Home** screen shows how many devices are online alongside two switches:

- **Sync** (house icon): Tap to turn syncing off or on for this phone. Touch and hold to pause
  syncing for 15 minutes, 1 hour, 8 hours, or until you turn it back on. While sync is off, your
  clipboard stays private to this phone.
- **Internet** (globe icon): Turns syncing over the internet on or off. While **Sync** is off,
  **Internet** waits until you turn **Sync** back on.

On iPhone and iPad these are two round buttons beside the count: a globe for **Internet** and a
power symbol that turns CBB off or on for this phone. A button that is off is struck through. While
CBB is off, **Internet** keeps its position and cannot be pressed. The symbol at the bottom of
**Home** shows how syncing stands:

- **Green signal bars:** All is well.
- **Yellow house:** Only the local network is on.
- **Wi-Fi in a prohibition sign:** CBB is off on this phone.
- **Wi-Fi with an exclamation mark:** Something is wrong. Tap it to see why and what to do.

Group notices show one at a time; close one and it does not come back.

Under the header, **Home** shows any group notices, the latest copy received (with a **Copy**
button to put it back on your clipboard), and your group's devices as tiles or a list. Each
device tile shows its online status as a dot, on iPhone, iPad and Mac as a bright or dim icon; the
details page shows it as text.

How copying and pasting work depends on your phone's operating system:

- **Opening the app (all phones):** When you open **CBB** or return to it from the background, it
  sends your clipboard if you copied something new; otherwise it pulls the group's latest copy.
  While the app stays open on screen, incoming copies enter your clipboard automatically.
- **iPhone:** iOS lets apps read the clipboard only in the foreground. On first setup, allow
  **Paste from Other Apps** in iOS Settings so iOS does not prompt each time (if you decline, a
  system paste button appears on **Home**). Outside the app, swap your clipboard with the group
  in one gesture with the app's **CBB** shortcut or the **Sync clipboard** home-screen widget.
  To set up the shortcut for a double tap on the back of the phone:
  1. In **CBB**, open **Settings** and tap **Add the Back Tap shortcut**.
  2. Choose **Shortcuts**, then **Add Shortcut**.
  3. In iOS **Settings**, open **Accessibility** → **Touch** → **Back Tap** → **Double Tap**
     and choose **CBB**.

  Tapping the back of the phone twice then sends what you copied, or fetches what a computer
  copied, without opening the app. You can also assign the **CBB** shortcut to the Action
  button, or run it by saying its name to Siri. Use the **Sync** control in Control Center
  (iOS 18 or later) to toggle sync on or off. **Share → Connect Beyond Borders** queues
  text, links, images, or files (up to 50 MB together) and sends them the next time you open
  **CBB**. On iOS 17 or later, Dynamic Island and the Lock Screen show active pairing, the
  time connected to the server, and sync confirmation (never clipboard text).
- **Android:** Copies from your computers arrive on your phone's clipboard automatically in the
  background. To send copies from your phone automatically too, turn on **Clipboard sync** in
  **Settings** (an accessibility service; on Android 13 or later, APK installs require **Allow
  restricted settings** in App info first). Without **Clipboard sync**, send in one tap using:
  - **Send** in the ongoing CBB notification
  - The **Send clipboard** home-screen widget
  - **Share → Connect Beyond Borders** or the text selection menu (up to 100 MB for files)
  - **Send** in the menu of a long press on the CBB icon, which you can also drag to the home
    screen as its own button; on a Pixel, Quick Tap runs it too (**Settings** → **System** →
    **Gestures** → **Quick Tap** → **Open app**, then the gear beside CBB)
  - The **Sync** tile in Android Quick Settings toggles sync on or off (long-press to open the
    app).
- **Aurora OS and HarmonyOS:** Opening the app syncs as above. **Share → Connect Beyond Borders**
  sends text, and asks which device gets images and files; on HarmonyOS the text goes the next time you open **CBB**.
  Aurora OS shows the status on its app cover, where sync goes off and on; HarmonyOS includes a home-screen widget and Live View status.

For images, formatted text, and where received files are saved, see
[Images, files and formatted text](images-and-files.md).

### Organizing devices

You can arrange your devices into custom order and group them into **collections** (for example,
"Office" or "Home"). Your layout and collections stay on that device only and are never shared
with the group or any server.

- Switch between **Tiles** and **List** (and **Orbit** on tablets and desktops) from the menu on
  **Home**.
- Start **Arrange devices** from the menu (or long-press a tile) to drag devices into order or
  drop them into collections, or use **Back to the group's order** to reset.
- When a group has more than 12 devices, **Home** displays a search bar and **Online** / **Needs
  attention** filters.

### Managing devices

Tap any device on **Home** to view its status, role, operating system, and Connect Beyond Borders
version, with extra technical details (device type, MAC address, device ID) under **More**.

A device's page has the buttons that your phone may use on it:

- **Sync** or **Mute / Unmute:** Turn sync on or off on a connected computer, or mute any device
  for 15 minutes, 1 hour, 8 hours, or until it is unmuted (you can also mute directly from
  the corner button on a device tile).
- **Paste:** Send text, images, or files directly into the focused app on a computer that has
  remote paste enabled ([Remote paste](remote-paste.md)).
- **Quick actions:** Run allowed actions such as locking or sleeping a computer
  ([Quick actions](quick-actions.md)).
- **Make it an admin** (main device only): Let another phone or
  computer [start adding devices](#add-a-device-on-an-admin). You confirm each one on the main device. Macs with
  Apple silicon or a T2 chip keep their keys in the Secure Enclave, and Linux and
  Windows PCs with a TPM keep them in the TPM. Whoever copies the keys of a device that keeps them in a
  file can act as this admin, and the app says so first
  ([Keys and attestation](keys.md#admins-and-attestation)).
- **Rename** and **Remove** (main device only): Give a device another name, or remove it from the
  group.

Every action that changes the group asks for your face, fingerprint, passcode, or (on Aurora OS 5) your
admin PIN. The phone's secure element enforces the PIN, and
seven wrong PINs permanently lock the key storage behind it. The phone cannot change the group any
more. Because the lock outlives leaving the group, the phone can be a main device again only after
**CBB** is reinstalled.

### Add a device on an admin

When the main device is not at hand, an admin starts adding a device, and you confirm it on the main
device:

1. On the new device choose **Join a group**. It shows a QR code and eight digits.
2. On the admin choose **Add a device**, then scan the code or type the digits, and confirm with your
   face, fingerprint or passcode. The phone needs a screen lock for that.
3. On the main device open **CBB**. **Home** says **NAME asks to join the group. Forwarded by ADMIN.** Tap
   **Answer**, check that this is the device you are adding, and tap **Add**.

**Result:** The new device, the admin and the main device all say that it joined.

- The code is good for 5 minutes. When the main device was off for longer, begin again.
- The main device and the new one have to be on the same local network. The admin only carries the code.
- If a question comes up that you did not start, tap **Don't add**, and see whether the admin is still in your
  hands.
- **Without the question:** turn on **Settings > Advanced settings > Add without asking** on the main device. It then
  asks once about each admin, whose device can open the group's key from there on.
- The iPhone, iPad and Mac apps do this. On other computers, `cbb pair` does
  ([Without the app](without-app.md#3-add-a-second-admin-and-keep-your-recovery-sheet-safe)).

### A second phone and a lost phone

- **Add a second phone:** On the second phone tap **Join a group**, then **Show QR Code**. On your
  main phone tap **+**, choose **Add a device** and scan that code. The second phone joins as a member.
- **If a phone is lost:** Remove it from **Home** on the main device. Your other devices stay
  in the group. If the lost phone was the **main device**, open **Settings > Move the group to
  this device** on another device in the group, provide your recovery key (sheet or YubiKey), and
  leave the lost phone unticked so the group refuses it. See
  [If a device is lost](lost-device.md).

### Settings

Basic settings appear first on the **Settings** screen:

- **Appearance and theme:** Choose **System**, **Dark**, or **Light** appearance and one of
  **twelve themes** (Chalkboard, Blueprint, Precise, Glass, Soft, Swiss, Hardware, Art Deco,
  Liquid Glass, Terminal, Retro, and Paper). Android 12 and later also offer **Material You** (wallpaper
  colors); Aurora OS follows the system ambience.
- **Language:** Follow the system language or choose from eight languages: English, Chinese
  (Simplified), Spanish, Russian, Arabic, Swahili, Hebrew, and Hindi. Arabic and Hebrew lay out
  the interface right to left.
- **Notifications:** Turn individual switches on or off for devices joining or leaving, admin
  changes, main-device changes, and problems with the connection to the server (on iPhone, under
  **Advanced settings**, **Notify me when**). On Android, **Notify me when the app is closed**
  lets your devices wake the phone when they need it, with a push that holds nothing of your copies; the switch says
  what Google and the project's push service learn. HarmonyOS has the same switch, with Huawei in Google's place, and
  Huawei delivers such notifications only in mainland China. On iPhone, **Turn on notifications** shows
  while notifications are off and says what Apple and the project's push service learn; once you
  allow them, your devices can wake the phone in the same way, and they turn off in iOS's settings.
- **Recovery key** (on the main device), or on other phones **Move the group to this device**
  under **Advanced settings**.
- **Leave the group:** Deletes this phone's keys and group data while keeping your preferences. Devices of the group that are on drop this phone from their lists at once.
  If this phone is the main device and other devices remain, the button is **Close the group**: it
  names them, and the group ends for all of them. Devices that are on erase it at once, those that are
  off when they next reach this phone. So this phone stays in the closed group; leave it there once
  the others have all been on.
- **About and error details:** Tap the **Version** row seven times to reveal **Show error
  details**, which displays the underlying cause beneath short error messages when reporting a
  problem. On Android (full release APK), **About** also includes update checks and automatic
  update settings.

Turn on **Advanced settings** to access:

- **Why it does not sync:** Explains in plain words why this device is not syncing and what to do
  next (on iPhone and iPad it is on **Home** instead, while something is wrong).
- **Group** (on the main device only): Set **Copy lifetime** (1 minute to 1 hour; 5 minutes by
  default), **Secret lifetime** (5 seconds to 2 minutes; 60 seconds by default), and **Require
  attestation** ([Keys and attestation](keys.md#require-attestation)).
- **Lab** (Android, Aurora OS, and HarmonyOS): Experimental features such as the Bluetooth
  keyboard ([The lab](lab.md)).

### Tablets and foldables

On wide screens—iPads, Android tablets, Aurora tablets, HarmonyOS tablets, and unfolded
foldables—the app automatically switches to a split view with a sidebar (sections for **All
devices**, collections, and settings), an **Orbit** layout option, a
side-by-side device details pane, keyboard shortcuts, and drag-and-drop (drop text or files onto
a device tile to remote paste, or beside the tiles to copy to the group). On a narrow window, such
as split-screen mode, it switches back to the phone layout.

### Android TV

Installing the Android APK on Android TV, Google TV, or Fire OS gives a D-pad-navigable
interface. A TV that joins a group shows a QR code and eight digits, which the group's main device
scans or types, and runs as a receive-only member.

## Watches

The **Apple Watch**, **Wear OS**, and **HarmonyOS watch** apps work through their paired phone
and never show your clipboard. Each watch app displays:

- How many devices are online and the device list (organized by your phone's collections)
- Recent group events (Wear OS and HarmonyOS watches)
- Your phone's **Sync** (house) and **Internet** (globe) switches

Apple Watch shows your iPhone's colors and has two pages. The first has the same connection symbol
as the iPhone, how many devices are online, and two buttons: a power symbol for CBB on your iPhone
and a globe for **Internet**. If something is wrong, it says what; tap the symbol for more. Turn the
Digital Crown for the devices.

On Apple Watch every device opens its card, where the iPhone's admin actions (make it an
admin, or take that back) ask your iPhone to do them; open CBB on the iPhone if it says
so.

To add an Apple Watch, open CBB on the watch and tap **Join a group**: it shows a code, which you
scan on its own iPhone with **Add a device**. That iPhone has to be the group's main device. If
another device is, such as a Mac, make an invitation there and open it on the iPhone while the watch
shows its code. The watch is a device of its own and stays in the group when the iPhone leaves it.

When its iPhone is out of reach, an Apple Watch reaches your group over the internet by itself. To turn that
off, use **Sync without iPhone** in the watch's settings. With [a server of your own](../admin/server.md#behind-a-web-server)
it works only if that has a certificate from a public authority, such as Let's Encrypt.

## Desktop apps

The **Mac app** (menu bar) and the **tray app for Linux and Windows** (system tray) connect to
the background service already running on your computer. Your clipboard syncs automatically
whether the app window is open or closed, so there are no manual Send or Fetch buttons.

Both desktop apps provide:

- **System tray or menu bar icon:** Shows online device count, **Sync** (with pause durations),
  **Internet**, **Open CBB**, **Settings**, update notifications, and **Quit**.
- **Main window:** Displays devices as **Tiles**, a **List**, or **Orbit**, supports custom order
  and **collections**, shows group notices and alerts, and opens a device's details pane beside
  the list.
- **Onboarding and pairing:** When not in a group, offers **Create a group**, **Join a group**,
  **Join with an invitation** (paste its text), and **Move the group to this computer** (using a recovery key).
  On the group's main device, **+** adds a device by the eight digits it shows, shows a QR
  code for a phone to scan, or sends an invitation.
- **Admin controls:** Lets you mute devices. On the main
  device it also removes and renames devices, makes admins, and sets the group's lifetimes and
  attestation. Actions that change the group ask for your administrator password or
  system confirmation (Touch ID, Windows Hello, or polkit).
- **Remote paste on macOS:** The Mac app acts as the remote paste receiver while open, once you
  grant it Accessibility permission in **System Settings > Privacy & Security > Accessibility**.
- **Settings:** Appearance, all twelve themes, eight languages, **Open at sign-in**, **Advanced
  settings** (on the tray app including **Why it does not sync**), and **Show error details**
  (seven clicks on the version). The Mac app has the same two round buttons and the same connection
  symbol at the bottom of its window as the iPhone (point at the symbol to read why, click it for
  more).

## In a terminal

On a computer without a desktop, or over SSH, run:

```sh
cbb ui
```

It opens the same screens as the desktop apps, written in text: your devices, adding and joining, files, and
settings. It runs on every computer but Windows.

- **Keys:** Tab and the arrows move, Enter presses, Space opens a device's menu, Esc goes back, and Ctrl+C
  closes the app. Your clipboard goes on syncing.
- **Adding a phone:** the app shows a QR code in the terminal for the phone to scan. Another computer
  joins by its eight digits.
- **Changing the group:** run `sudo cbb ui` if the app says that only the administrator may do it.

When something does not work as expected, see [Troubleshooting](troubleshooting.md).
