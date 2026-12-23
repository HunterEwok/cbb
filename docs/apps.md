<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# App specification

For developers building and maintaining the Connect Beyond Borders apps (iPhone and iPad, Android,
Android TV, Aurora OS and Sailfish OS, HarmonyOS, Apple Watch, Wear OS, HarmonyOS watches, macOS,
and the Linux and Windows tray app). For end-user instructions, see [The apps](guide/apps.md). For
system architecture and the core ABI, see [Design](design.md) and
[The core's entry point](core-api.md). For real-device test coverage, see
[Platform parity](parity.md#on-real-devices). For planned work, see [Roadmap](roadmap.md).

## Principles

- **Only what is needed.** Create or join a group, pair devices, share the clipboard, inspect
  devices, and manage group roles and rules. No clipboard history, accounts, cloud storage, or
  telemetry.
- **Minimal interaction.** Everyday syncing runs automatically where the operating system allows it,
  and otherwise takes one tap or gesture (home-screen widgets, Shortcuts, Share sheets, Quick
  Settings, or Control Center). Adding a device uses a QR scan with a 6-digit fallback when no
  camera is available.
- **Shared visual system.** Eleven themes defined once in `apps/design/tokens.json` (default:
  **Chalkboard**) with monospaced type for codes, device IDs, and fingerprints, WCAG AA contrast
  (4.5:1) across every palette, and reduced motion honored across platforms.
- **Native UI layers over a shared core.** SwiftUI on iOS, watchOS, and macOS; Jetpack Compose on
  Android and Wear OS; Qt 5.6 and Silica QML on Aurora OS and Sailfish OS; ArkTS and ArkUI on
  HarmonyOS; and Go with Wails 3 (plain HTML, CSS, and JavaScript) for the Linux and Windows tray
  app. Every phone app links the same Rust core (`core/` through `ffi/`). Every desktop app talks to
  the local `cbb` service over its control socket. All apps support platform accessibility APIs
  (VoiceOver, TalkBack, font scaling, Dynamic Type, D-pad focus) and haptic feedback.

## Screens

In the user interface, the device that holds the group's root key is called the **main device**
(*root* in the protocol and command-line tools).

1. **Start** (no group configured). Shown on iPhone, Android, Aurora OS, and HarmonyOS:
   - **Settings and language:** iOS (`StartView.swift`) and Android (`Screens.kt`) show both the
     Settings button and the language menu on Start. Aurora OS (`MainPage.qml`) puts **Settings**
     in the pull-down menu, with language inside `SettingsPage.qml`. HarmonyOS (`Start.ets`) places
     language inside **Settings**.
   - **Create a group:** Runs the engine's `create_group` process ([api.md](api.md),
     "Processes") with a root key in hardware security storage (Secure Enclave on iPhone/iPad,
     StrongBox or TEE on Android, OP-TEE behind an app PIN on Aurora OS 5, HUKS on HarmonyOS; file
     keys on Aurora OS 4 and Sailfish OS). It displays the recovery
     key screen once (**Write on a sheet** and **Write to YubiKey**). On iOS the phone goes
     **Home** once the sheet is kept, where **+** (**Add a device**, in the accent color, pulsing
     until its first press while the app stays open, as on the Mac) opens the camera; on Android it opens the home pairing window behind the
     recovery sheet; on Aurora OS and HarmonyOS the user opens the pairing window from **Add a
     device**. Because the recovery key is part of the group ID,
     nothing replaces or removes it afterward; losing it prevents changing the main device, so
     recovery requires creating a new group (D-126).
   - **Restore a group** (iPhone, iPad and Mac, small under the ways in): the recovery key
     brings the group back on a device in no group, without joining first ("Changing the main
     device").
   - **Join a group:** The new device always dials the admin's pairing window
     ([protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 6, "The window and who dials"; D-119). On iOS **Join a
     group** opens the camera for a window's QR code, beside a field that takes 6 digits or a
     pasted `cbb://pair?...` link. **Show QR Code**, or a phone without a camera, shows this
     phone's own code instead (`cbb://joiner?...`, the engine's `join` with `own_code`; D-154),
     which a phone of the group scans on **Add a device**; the engine finds the window that phone
     opens for it. On Android **Join a group** opens the camera to scan the window's QR code and accepts a 6-digit code or
     pasted `cbb://pair?...` link. When the user types 6 digits, the engine finds the window on the
     local network. Aurora OS also accepts pasted links and HarmonyOS scans QR codes with Scan Kit. A wrong code joins no device and writes nothing; three failed attempts or
     one admitted device close the window.
   - **Join with an invitation:** For joining over the internet through a group hub
     ([protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 12). The user scans the invitation QR code, pastes its
     text, or opens an invitation file (up to 4096 bytes). A confirmation screen warns to join only
     requested invitations (invitations disclose no group, hub, or expiry before joining) and offers **Join** or **Decline** (declining sends
     nothing). While joining, the phone shows its key fingerprint for the inviting admin to compare.
   - **A group of CBB 0.6:** At the first start the engine erases its folder unread and the app the
     keys and files it kept for that group (`Membership`, `LiveGroup.eraseOldGroup`), without a
     question; the app's settings stay, and it opens on **Start**.
   - **Group state:** The device list, main-device role, and admin roles come from the engine
     ([The app API](api.md), "The app's state"). Joining phones join as ordinary
     members and offer their admin key as they join (iOS and Android ask Face ID or the
     fingerprint once first; a person who declines joins all the same), so that the root can
     make them admins later (D-142); no screen admits a device as an admin as it joins, and an
     invitation names no kind of device, so any device joins by it (D-148). A member phone offers its key again after the root took it back, with a new
     key that asks its person once while the app is in front.

2. **Home.** Displays the online device count, two header switches, any notices or alerts, the last
   received copy, and the group's devices as tiles or a list:
   - **Sync** (house icon): Tap toggles sync on this device; long press pauses sync for 15 minutes,
     1 hour, 8 hours, or until turned on again. When sync is off, the local clipboard stays private
     both ways. Sync mode is persisted in `mode`, and timed pause or mute expiries in `mute.json`
     ([design.md](design.md), "Sync on and off").
   - **Internet** (globe icon): Toggles syncing over the internet. Turning it on asks for consent
     the first time only (the Apple apps keep the yes in `InternetConsented`); while **Sync** is off, **Internet** waits in a disabled state and
     keeps its position.
   - On the iPhone and iPad, the reference ([The reference apps](#the-reference-apps)), the two
     are round buttons beside the count, a globe and a power symbol, and the connection symbol stands
     at the bottom of Home; the other phone apps follow them.
   - **Opening-app sync rule (D-128):** Home has no manual Send button. On launch or return from the
     background (ignoring system sheets or screen rotation), the app sends the clipboard if it
     changed since the app last saw it, or fetches the group's current copy if not, without
     swapping; in the mode send it fetches nothing, in the mode receive it sends nothing. While the app stays in the foreground, incoming copies write to the clipboard
     automatically; in the background, no phone app writes to the clipboard (including Android,
     `LiveGroup.kt`).
   - **Last received copy:** A compact bar below notices shows the latest received copy, its sender,
     and a **Copy** button. Secrets hide their text and clear when their lifetime expires (D-129).
   - **Platform clipboard prompts:** On first Home launch on iOS, `PasteNote.swift` prompts once to
     trigger the system setting so **Settings > CBB > Paste from Other Apps** appears and can be set
     to **Allow**; if declined, Home offers no paste button of its own (the scenario's choice). On
     Android, if automatic foreground reading fails, Home shows **Send what I copied**.
   - **One-tap triggers outside the app:**
     - **iOS:** The app's **CBB** shortcut (`apps/ios/Shortcuts/CBB.plist`, signed by
       `apps/ios/Shortcuts/sign.sh` on a Mac into `CBB/Resources/CBB.shortcut`) runs Get
       Clipboard, then the **Sync clipboard** action (`SyncClipboardIntent`) with its text, so it
       sends what the phone copied or fetches the latest copy without opening the app; the
       action alone cannot read the clipboard from the background. **Settings → Add the Back Tap
       shortcut** hands the file to the Shortcuts app through the share sheet, and its footer
       names the way to Back Tap, which iOS offers no link to. iOS shows no app its shortcuts or
       what Back Tap runs, so the section goes once **Sync clipboard** first runs. With the app in
     front the action runs silently (an empty dialog); its banner says what it did only when the
     app is not on screen. The action only swaps the clipboard with the group's copy and says
     "Done." at once; the copy goes in the background (`AppModel.deliverInBackground`, an iOS
     background task of up to 30 seconds), and one not delivered by then goes at the next opening,
     background refresh or push. The **Sync clipboard**
       home-screen widget (`SyncWidget`) opens the app briefly to swap the clipboard. The **Sync** Control Center control (`SyncControl`, iOS 18 and later) toggles
       **Sync** when in a group (it has no long press and does nothing without a group).
       **Share > Connect Beyond Borders** (`ShareViewController.swift`) accepts text, links, images,
       or files up to 50 MiB, stores them in `ShareQueue` inside the `group.tools.cbb` app group,
       and sends them on the next foreground launch. For a text or a link it offers **Send** and
       **Send as a secret** (the item's `secret` flag). The quick action **Send as a secret** in the
       menu of a long press on the app's icon (`UIApplicationShortcutItems`, `QuickActions.swift`)
       makes that opening sync as the button does, the clipboard's text going as a secret. Ad-hoc debug builds lack the app group
       entitlement, so their share extension reports no group.
     - **Android:** The **Send clipboard** home-screen widget (`SendWidget`), ongoing notification
       **Send** action, accessibility button/gesture, and the **Send** shortcut of the app's icon swap the
       clipboard through a brief transparent activity. The Quick Settings tile (`SyncTileService`)
       toggles **Sync** on tap (lit when on, struck through when off) and opens the app on long
       press or when not in a group.
     - **Aurora OS and HarmonyOS:** See [Notifications](#notifications) and
       [HarmonyOS](#harmonyos).
   - **Adding devices and single-admin hint:** On the main device or an admin phone, **+** opens
     **Add a device** (home pairing window) and its menu offers **Send an invitation**. When a group
     has only one admin, Home shows a dismissible **Lost a phone?** reminder card once.
   - **Group stops:** Conditions that halt sync (conflicting admins, two histories from one key,
     unreadable newer records) appear in [Why it does not sync](#why-it-does-not-sync).
   - **Muting a device** ([design.md](design.md), "Muting a device"): On an admin phone, a device's
     page offers **Mute** (15 minutes, 1 hour, 8 hours, or **Until an admin unmutes it**) for a
     connected device, or **Unmute** for a muted device—never both. Both sign a `mute` command after
     biometric, passcode, or PIN confirmation. A muted device keeps its copies local, and Home
     displays a banner until an admin unmutes it. The iPhone and iPad offer the reference's times
     (**For an hour**, **For 8 hours**, **Until tomorrow**, **Until I turn it back on**) and a
     greyed mute with its reason while the device is offline.
   - **Muting from the tile:** Each device tile includes a corner button (at the trailing end of the
     row, so on the left in Arabic and Hebrew) with a 28 pt/dp visual icon inside a 44 pt/dp touch
     target, while the rest of the tile opens the device card. On another device's tile (visible to
     admins) it mutes or unmutes that device for the group. On the iPhone, iPad and Mac this
     device's own tile has none: its sync is the switch at the top of Home. On Android `MuteCorner`
     uses the speaker glyph on all tiles including this phone; on the tray app and Aurora OS this
     device's tile toggles its own sync switch. When muted, the button fills with the danger color and the
     tile border becomes dashed. The UI updates optimistically and reverts with an error only if the
     command fails. Aurora OS knows another device's mute state while that peer is connected.
   - **Images and files** ([design.md](design.md), "Images and files"): Copies up to 100 MiB sync to
     phones (larger copies stay on computers). Images are deduplicated by hash; iOS sends PNG, JPEG,
     or GIF (converting other formats such as HEIC to JPEG, or PNG when alpha is present). Received
     images enter the clipboard automatically while the app is open (through `FileProvider` on
     Android). Received files save once when the app is open:
     - **Android:** `Downloads/CBB` for files; `Pictures/CBB` or `Movies/CBB` via MediaStore for a
       single image or video. Share accepts up to 100 MiB.
     - **iPhone and iPad:** **Files > On My iPhone > CBB > Received** for files; **Photos**
       (Recents, using write-only `NSPhotoLibraryAddUsageDescription`) for a single image, video, or
       fetched clipboard image.
     - **Aurora OS:** `Downloads/CBB/<timestamp>` for files, `Pictures/CBB` for a single image (also
       copied to the clipboard), and `Videos/CBB` for a single video.
     - **HarmonyOS:** Single received image goes to the pasteboard; other files wait for the user to
       save through `DocumentViewPicker`. Only the latest copy's files are kept in the app's
       `received/` folder: the next copy, a restart and leaving the group delete them.

3. **Add a device.** Opens a 5-minute pairing window on the main device or an admin phone
   (`PairingView.swift` / `AddDeviceView.swift`, `Pairing06.kt`, `WindowPage.qml`,
   `OpenWindow.ets`), showing a QR code and 6 digits while announcing `_cbb._tcp` (`p=1`, `f`, `i`)
   on the local network. The joining device scans the QR code or enters the 6 digits and joins
   directly without a second confirmation prompt. On iOS the screen opens the camera first: a
   joining device's own code (D-154) asks **Add <name>?**, and on yes the window opens for that
   device alone (`AddDevice.joiner`), showing nothing while it dials; **Show QR Code** opens the
   window above, which a phone without a camera starts with. A code that is no joining device's
   says so once, and the camera stays. A window that ends without a device (three wrong codes, or
   its time ran out) offers **Open again** on the iPhone and the Mac.
   The window's page, the joining page and an invitation's QR code are kept out of screenshots,
   screen recordings and the recent apps' preview, as the recovery sheet is: `FLAG_SECURE` on
   Android, the window's privacy mode on HarmonyOS (`common/Private.ets`). iOS lets no app refuse
   a screenshot, so there those pages and the recovery sheet only go blank in the app switcher
   (`Shielded.swift`); Aurora OS shows the app's cover there, never a page, and has no way to
   refuse a screenshot either.
   The iPhone and Mac apps open `cbb://` links (`CFBundleURLTypes`): on iOS an invitation (`cbb://join#...`) opens the screen
   that accepts it, a window's link (`cbb://pair?...`) the join screen, which dials it, and a
   joining device's code (`cbb://joiner?...`) **Add a device**, which asks about it
   (`AppModel.open`); the Mac joins by a window's link in no group (`MacModel.open`).

4. **Devices** (tiles on Home and each device's detail card). Each tile shows the device glyph
   (laptop, computer, phone, tablet, TV, board, server, router, game console, watch, retro computer,
   or other; SF Symbols on Apple platforms, `FormGlyph` on Android), an online status dot, name, OS,
   and role/status marks (**This device** on the iPhone and iPad, **This phone** in the other
   apps until they follow them, **main device**, **admin**, **hub**, **frozen**). Phones
   never connect to each other, and over the internet a phone connects only to its hub, so a device a
   connected computer reaches counts as online, as the core's `devices` says on every phone (iOS
   and Android show it as "online through the hub"). Tapping a tile opens its detail card:
   - **Header and details:** Icon, name, online/offline status, badges (**main device**, **admin**,
     **hub**, **frozen**, plus **This device** on iOS), a line of OS, CBB version and where its keys
     are (in a file, in hardware, in proven hardware), and a **More**
     section listing device type, MAC address, role, copy flags, standing, hub status, and device ID.
     (On Android, `LiveGroup.devices06` populates `osVersion`, `version`, `mac`, and `form` for
     this phone only.)
   - **Admin controls:**
     - **Sync switch** (house): Turns sync on or off on a connected computer by signing a `mode`
       command ([protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 15). The iPhone's card has none: muting is
       the one way it keeps a device's copies apart, as on the Mac.
     - **Mute / Unmute:** Signs a `mute` command.
     - **Paste on it…** ([design.md](design.md), "Remote paste"): Sends text as a paste (the
       computer types it where the paste does not go in; there is no typing switch), with optional
       Enter and secret flag, or picked images/files to a computer or small
       device by signing a `paste` command. On iOS, `PasteView.swift` reads `UIPasteboard.general`
       when the text field is left empty and offers `PhotosPicker` and `fileImporter` (up to
       100 MiB).
     - **Quick actions** ([protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 15; iOS and Android): Lists the preset
       and user-defined actions enabled on an online computer; reboot and shutdown ask for a second
       confirmation. **Turn all off** signs `actions-off`.
     - **Overflow menu (`…`):** **Rename**, **Make it an admin** (main device only; warns when a
       computer stores its keys in files), **Make it a hub** (for a computer that is not frozen and
       stopped being one; a phone is never a hub, D-134; signs a `hub` command per [protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 11,
       "Several hubs"), **Freeze** (for another admin computer), **Unfreeze** (main device only),
       and **Remove** (asks once, then requires biometric, passcode, or PIN confirmation). Moving
       the main-device role uses the recovery key rather than device removal. On the iPhone and
       iPad these are buttons on the card, only those the engine lists for the device
       (`Device.actions`), with **Remove admin rights** and **Stop being a hub** once taken
       ([The reference apps](#the-reference-apps)).
   - **Non-admin view:** Displays device information without admin actions and states that only an
     admin can add or remove devices.

5. **Settings.** Organized into basic settings first and an **Advanced settings** switch for
   less common controls:
   - **Basic settings:** Appearance (**System**, **Dark**, **Light**) icons, language selector, and
     the **11 themes** (iOS and Android; Aurora OS follows system ambience and omits the theme
     selector), **Notifications**, **Apple Watch** / **Wear OS watch** (on main device when
     applicable), **Recovery key** (main device, Android and HarmonyOS; the iPhone shows the key
     only once, when the group is made) or **Move the group to this phone** (other devices; among the advanced settings on iPhone, iPad and Mac), **Advanced settings**, **Admin PIN** (Aurora OS 5; see
     [The admin PIN on Aurora](#the-admin-pin-on-aurora)), **Leave the group**, and **About**.
     Tapping the version row 7 times reveals **Show error details**, which prints the underlying
     error under each user-facing message (enabled by default in debug builds; overridden by launch
     argument `-ShowErrorDetails` on iOS, debug-only intent extra `ShowErrorDetails` on Android, and
     `CBB_ERROR_DETAILS` on Aurora OS).
   - **iPhone and iPad:** the main page's **Notifications** shows **Turn on notifications** only
     while iOS does not let the app notify: the first press asks iOS, a later one opens the app's
     page in iOS's settings, where notifications also turn off. **Advanced settings** has the event
     switches (**Notify me when**), the group's settings, **Move the group to this phone** (on the
     Mac **Move the group to this Mac**, also among the advanced ones) and, last, **Servers and networks** (the main device and admins),
     a switch that shows **Internet**, **Strict networks** (the group's hub) and **Blind
     relay** (on the iPad, the sidebar's **Internet** part shows them at once). Why it does not sync
     is on Home ([The reference apps](#the-reference-apps)).
   - **Advanced settings:** [Why it does not sync](#why-it-does-not-sync), **Internet** and
     **Blind relay** (on Android, the Settings section shows **Blind relay** while the
     internet-sync status appears on Home; on Aurora OS, Group and Blind relay stay visible outside **Advanced
     settings**), **Group** (admins: **Copy lifetime** and **Secret lifetime**, D-129; main device:
     **Require attestation**), and **Lab** (Android, Aurora OS, HarmonyOS). Brief inline tips explain complex
     settings until dismissed (`TipKit` on iOS).
   - **Over the internet and blind relay:** The core has no way over the internet yet
     ([On the bus](bus.md#not-built)), so these screens say so. The main device configures the group's blind relay (`relay`
     manage action) after displaying what a relay observes; other devices show the relay status
     read-only.
   - **Server credentials renewal:** Group server credentials rotate every 30 days
     ([protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 18). On iOS and Android, the main device prompts to renew
     them on foreground launch (**Renew the group's keys for sync over the internet**). On HarmonyOS,
     periodic `AppModel.duties()` checks 1 minute after start and every 6 hours. On Aurora OS,
     `RelayPage.qml` provides a renew button when credentials are due or expired.
   - **Remote invitations:** On an admin phone, **+ > Send an invitation** (or the pull-down menu on
     Aurora OS) creates a 1-hour single-use invitation through a connected hub
     ([protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 12), displays its QR code, and shares `cbb.cbbinvite`
     (or copies the invitation text on Aurora OS and HarmonyOS) for `cbb pair -invite` on a
     computer. When a device connects, the app shows its fingerprint and asks **Admit …?** before
     signing admission.
   - **Leave the group** (D-83; [design.md](design.md), "Leaving the group"): Asks once, stops
     syncing, deletes all device keys, group files, and tunnel state, keeps UI preferences, and
     returns to **Start**. When the phone is the group's main device and other devices remain, its
     watch among them, the one question names them instead: **Remove every device and leave?**
     (D-138); one dialog either way, since a second one opened from the first does not show on
     every system. The phone removes them all with its root key (Face ID, BiometricPrompt, the
     HarmonyOS prompt or the Aurora admin PIN), the devices connected at that moment learn it, and
     the app says which devices were off and keep the group until each one leaves it. The Mac app
     and the tray app ask the same, in their Settings. From the answer until it is done,
     **Leaving the group…** with a spinner covers the whole window, so the old screen never
     stays in sight. If leaving fails, the app shows why. When group
     records revoke this phone, the app leaves the group by itself once two reads in a row show it
     (D-141), and the start screen says **This phone was removed from the group. It can join a
     group again.** Only when that leave fails does Home display **This phone was removed from the
     group** with the same leave button. A computer's service leaves the same way.

Errors appear inline as a single plain-language line with the next step rather than blocking modal
dialogs.

### Notices

The engine produces the list of the group's active notices, exposed through
`notices` on phones ([core-api.md](core-api.md)) and `cbb status` on desktop apps. Home displays
each notice above the device list (under alerts on macOS and the tray app):

| Notice kind | Parameters | Dismissable | Meaning |
|---|---|---|---|
| `change_arriving` | none | no | A change of the group's main device is arriving. |
| `removals_waiting` | none | no | Removals are waiting until every admin confirms them. |
| `root_room_waiting` | `percent` | no | Shown on the main device when waiting removals fill 50% or more of its record room. |
| `ack_owed` | `removals`, `days_left` | no | This admin device has a removal to confirm on its next admin action. |
| `frozen_holding` | `device` | no | A frozen admin is holding removals back until unfrozen or removed. |
| `checkpoint_stuck` | none | no | A checkpoint is waiting for records that no peer has offered. |
| `device_left` | `device`, `name` | yes | The device left the group by itself and is gone from the list (D-153): "X left the group.", by the name that comes with the notice. |
| `returned_after_removal` | `device`, `devices` | yes | A device removed before a main-device change counts again and can be removed again. |
| `refused` | `why`, `by`, `at_ms`, `action` | yes | On a computer: it refused a command for a switch its user can turn on here ([Refused commands](#refused-commands)). |
| `action_refused` | `device`, `action`, `code` | yes | From the app's state ([api.md](api.md#actions-that-wait)): the device refused an action (NT8); the text comes by `code`. |
| `action_no_answer` | `device`, `action` | yes | From the app's state: the device did not answer an action in 30 seconds (NT8). |
| `cancel_refused` | `device`, `action`, `code` | yes | From the app's state: the reverse of a cancelled action was refused (DC21). |
| `root_changed` | `name`, `from` | yes | From the app's state: the main device is now `name`, before it was `from` (NT1). |

The phone apps also include UI text for `admins_silent` and `recovery_not_saved` if supplied.
Dismissable notices show a **Hide** button that sends `dismiss` over the member or control socket
without administrator elevation; non-dismissable notices stay until the condition clears. Unknown
notice kinds are ignored. The Apple apps show one notice at a time, each with a close button: a
closed notice never shows again on that device (its ID kept in `ClosedNotices`), and a dismissable
one is also sent `dismiss`.

### Before you join

**Join a group** and **Join with an invitation** first show **Before you join**, in every app that
joins (iPhone and iPad, Mac, Android, HarmonyOS, Aurora OS, the tray): one notice that the device
allows everything from the moment it joins (D-152), and that each part is turned off in Settings.
On a computer it names remote paste with Enter, the quick actions such as restart and shut down,
and being a hub; on a phone, that admins can manage it. Both say that sync over the internet
is on. It is a notice, not a list of consents: **Continue** goes on to the code, the digits or the
invitation, **Cancel** stays on Start, and **Don't show again** keeps it away on that device
(`JoinNoticeHidden` in the Apple apps, the `tips` preferences on Android, HarmonyOS and Aurora OS,
`join_notice_hidden` in the tray's `desktop.json`).

### Waiting for a device

A change that a device must take before it holds (**Make it a hub**, **Stop being a hub**, **Make
it an admin**, **Remove admin rights**, **Freeze**, **Unfreeze**, **Rename**) shows **Waiting for
NAME to confirm…** with a small spinner on the device's card from the moment it is sent until the
answer comes, in every app (iPhone and iPad, Mac, Android, HarmonyOS, Aurora OS, the tray). While it
waits, the card's actions are off, so the same change cannot go twice and its opposite cannot cross
it; the answer brings the new state or the reason it was refused (see "Refused commands"). Mute
stays as it is: its tile shows the new state at once and goes back only on a refusal.

The Apple apps (iPhone and iPad, the watch, Mac) take what waits from the app's state
([api.md](api.md#actions-that-wait)), not from a guess of their own: a card waits while the state
lists an action for its device, and an app opened later shows the same wait. They read no status on
a timer: each revision of the state comes as an event, and an older one is dropped. An action whose
card is closed meanwhile ends in a notice only when the device refused it or did not answer.
Beside the wait, **Cancel** shows when the state says the action has a reverse this device may
send (`can_cancel`); pressed, the line becomes **Cancelling…** until the earlier state holds, and the
engine sends the reverse by itself once the device's outcome is known.

### Entering the app

The iPhone and iPad app asks for Face ID, Touch ID or the passcode each time it comes to the front
from the background or starts, and shows no screen before (a lock and **Unlock**, which asks
again after a cancel). A device with no passcode set enters at once. The check counts as human
confirmation for the next 30 seconds: the group's keys sign with it, and the engine hears it as
`host.entered`. With the same check the main phone renews the group's server credentials when the
state names the duty `renew_server_keys` (14 days or less left), without another prompt; a failure
tries again at the next entry. The opening's sync runs after the entry. The widget, Share, Back Tap
and shortcuts do not open the app and work without it. The Mac has no entry; the watch asks its
own passcode per action.

### A message that no longer holds

A failed action's message says how things stood. The iPhone, Android and Mac apps note what it may
depend on when it shows (sync from the internet here and which devices are hubs; on the Mac
also why it does not sync) and take it off the screen once that changes, as when the forwarder a
hub lacked came. Every other message stays until the next one replaces it or the person closes
it.

### Refused commands

A device that refuses an admin's command answers with a word of the message catalogue
([errors](reference/errors.md#refused-commands)), and the sending app shows, instead of the
device's own words, what to do and where, with the device by name: for example "Remote paste is
off on Desk. Turn it on there: Settings, Advanced, Paste from other devices." The device's reason
goes to the app's log, and under the message only with **Show error details** on. The words are
in `core/src/wire.rs` (`why`); each app keeps one text per word in `apps/l10n` (iPhone and Mac
`AppModel.refusal` / `MacModel.refusal`, Android `AppModel.refusal` with `refused_*`, HarmonyOS
`refusal` in `AppModel.ets`, Aurora `refusal` in `app.cpp`), and `cbb` in `member/src/cli.rs`,
which the tray app shows as `cbb` prints it.

On the refusing computer, a refusal its own user can lift (remote paste, Enter, the console, an
app that was closed, a hub it may not become, a quick action that is off) is a notice of kind
`refused` for an hour (one per word and sender, at most 16). The Mac
and tray apps show it with **Allow**, which turns the switch on (the service asks the user to
confirm), and post it once as a system notification with the same **Allow**; turning the switch
on, or **Hide**, ends it. Other refusals and every command carried out tell only the sender: an
app notifies only what needs its user or matters, never routine work.

The computers' **Advanced** settings hold the switches these words point to: **Paste from other
devices** with **Enter and line breaks** (`computer.paste_receive`), on the Mac also
**Accessibility**, and **Hub** (`computer.hub_allow`, `cbb global hub allow`): on from the join,
the computer is one of the group's hubs while **Internet** is on there; **Stop being a hub**
turns it off and **Make it a hub** on. The app reads both from `engine.status` (`paste`,
`hub_allow`).

### Changing the main device

Only the group's recovery key changes the main device, and the change takes effect immediately. On a
non-main phone, **Settings > Move the group to this phone** accepts the recovery sheet (QR scan or
text entry) or a YubiKey holding the recovery secret; the key stays in memory only for this
operation. On the iPhone, iPad and Mac the text goes into the sheet's own grid of four rows of four
groups of four characters (`RecoveryKeyField`): a full group moves on to the next, letters become
capitals, and a key pasted as one line into any group spreads over all of them.

The core previews the resulting device list (`change_preview`), labeling each device's outcome
(stays, stays an admin, loses admin rights, stays frozen, removed, or already removed). The user can
uncheck devices to remove them in the same operation; the previous main device starts unchecked. If
another main-device change is already arriving, the screen warns and requires an explicit toggle
(**Replace it** on the iPhone) to overwrite it. Biometric, passcode, or PIN confirmation signs the change (`change_root`). On Android,
the recovery and change-root dialogs set `SecureFlagPolicy.SecureOn` (`FLAG_SECURE`) to prevent
screenshots.

On a device in no group, **Restore a group** on Start takes the same key and restores the group
there (D-158): the engine finds a device of the group on the local network, takes the group from it and makes this device the main device. Every device stays, so nothing is
previewed; a lost one is removed from Home afterward. A YubiKey works on the Mac; on the iPhone the
sheet's QR code or text.

Every device in the group displays a notice naming the new and previous main devices until dismissed,
with a **This wasn't me** button that explains someone holds the recovery key and offers
**Leave the group**.

## The reference apps

The Mac, iPhone, iPad and Apple Watch apps are the reference: every other client is brought to
their screens, words and behaviour. What they share:

- **Words.** One label everywhere, from the termbase (`apps/l10n/terms.json`): **This device**
  for the device the app runs on (never This Mac or This phone), **Main device**, **Admin**,
  **Hub**, **Internet**, **Local network**.
- **Tiles.** All tiles of a screen have one height. On the iPhone, iPad and Mac a tile shows its
  chips as symbols at the end of its last line, beside the system, and a legend under the tiles
  names the symbols the group's devices carry; the device card shows the chips with their words; at the accessibility text
  sizes an iPhone or iPad tile grows with its text. This device always comes first and cannot be
  moved ([Collections and the order of the tiles](#collections-and-the-order-of-the-tiles)). A
  tile shows the device's icon, name, system and chips for its role: **This device**, **Main
  device** or **Admin**, **Hub**, **Frozen**; a narrow tile in the other apps shows the chips as
  icons only. The icon is bright while the device is online and dim while it is not (the other apps
  show a dot), VoiceOver says **online** or **offline**, and this device is always online. Tiles
  come in two sizes, as Apple's Home has them: large while every device fits the space as a large
  tile (on the iPhone and iPad, while two large tiles fit a row), normal otherwise. A tile is never
  wider than 320 points (growing with the text size on the iPhone and iPad), and the grid is
  centred, so a few devices never fill a wide window. **View**, **Tile size to fit**, **Large
  tiles** and **Normal tiles** fix the size (`TileSize`, `TileMetrics` in `Views/Tiles.swift`).
- **Switches.** Two round buttons of 44 points beside the count of devices online
  (`RoundSwitch` in `Views/ConnectionMark.swift`): the globe turns sync over the internet on, after a
  question the first time, or off, and the power symbol turns CBB on this device on or off. They have
  the theme's accent; off, the symbol is struck through and the colours stay. While CBB is off the
  globe is pale, cannot be pressed and keeps its position. VoiceOver reads two switches, **Internet**
  and **CBB**. The Watch shows the same two.
- **Connection symbol** (`ConnectionMark`), always at the bottom of Home or the window, in the same
  colours in every theme. `Connection` in `CBBModel` chooses it, the first that holds: CBB is off,
  dark Wi-Fi in a red prohibition sign; a reason stops or warns, dark Wi-Fi with a red "!"; Internet
  is off, a yellow house; else green signal bars. In the first two a press opens the reasons
  ([Why it does not sync](#why-it-does-not-sync)), which also say until when CBB is off; on the Mac
  the pointer reads the first one.
- **Device card.** A button shows only when the action can be taken now, as the engine lists it in
  `Device.actions` ([core-api.md](core-api.md)); a paired action shows its opposite once taken:
  **Make it an admin** and **Remove admin rights** (`admins.take`, `cbb admin -revoke`), **Make it
  a hub** and **Stop being a hub**, **Freeze** and **Unfreeze**. A phone or a watch is never
  offered **Make it a hub**. An action that is possible but waits for something (a frozen device's
  hub switch) is greyed with its reason. **More**, under the buttons and open at first, lists type, role, MAC address, copies, over the
  internet and last seen in rows that never wrap, and the device ID on one line, shortened in the
  middle, whole on hover, copied with a click. Muting another device offers **For an hour**, **For
  8 hours**, **Until tomorrow** (8 in the morning) and **Until I turn it back on**, as Slack pauses
  its notifications (`MuteTime`); a muted device's card says **Muted until …** with **Unmute**. An
  offline device cannot be muted and says why.
- **Settings** (the iPhone's, which the Mac's sheet follows): the look (light or dark and the
  color), the language in a row of its own (**Language**), **Turn on notifications** while the
  system does not let the app notify (iPhone), then **Advanced settings**: the switches for each
  kind of event (**Notify me when**), remote paste (Mac), the group's lifetimes and admin keys,
  moving the group to this device with the recovery key, and last, for the main device
  and admins, **Servers and networks** behind its own switch (where this device stands with the
  hub's forwarder and the blind relay, the hub's strict networks, the relay's address), then
  **About**. Each server on the internet is **Project server** (cbb.tools, filled in, not edited) or
  **Your own server** (its address and key): **Strict networks** (on the iPhone the group's hub,
  on a Mac that is a hub its own) and, on that Mac, **Forwarder** (the project's from the start); the **Blind relay**
  (off by default), which the main device chooses and the others see. Home shows the hub's
  forwarder and the relay small at its bottom, since they concern the whole group: the
  project's server as `cbb.tools` with a seal, another by its address and port, the symbol in
  color once it works, and where each stands in the pointer's help and VoiceOver. The other
  apps offer the same choices: the tray app in its Settings (**Advanced**, with the hub's strict
  networks and forwarder there rather than on its card), Android and HarmonyOS on their relay
  settings, Aurora OS on its relay page (`RelayPage.qml`).
- **iPad.** The sidebar stays, as Apple lays out an iPad app; the content is the iPhone's, with
  tiles chosen by the space beside the card.
- **Apple Watch.** Every device opens its card; the iPhone's admin and hub actions are there and
  the watch asks the iPhone to do them ([Apple Watch](#apple-watch)).

## Why it does not sync

Every app (iPhone, Android, Aurora OS, HarmonyOS, macOS, and the tray app) includes a
**Why it does not sync** screen that displays the highest-priority
reason first in large type and secondary reasons below it. The reference apps (Mac, iPhone, iPad)
open it from a button on their main screen, shown only while a reason is a warning or a stop; the
other apps still open it under **Advanced settings** until they follow them. The Rust core computes all reasons in
`cbb_core::why` (`core/src/why.rs`), returning a sorted
list of `{code, level, until_ms?, device?, devices?, value?, detail?}` objects. Desktop apps read
`why` from `cbb status`, phone apps call `why` (or `view.warnings`) on the member
([core-api.md](core-api.md)), and `cbb status` prints the first blocking reason. When **Show error
details** is on, each row also shows its code and `detail` text. In the reference apps a reason
that has one carries its button: **Turn on** for `sync_off`, **Turn on Internet** for `away_off`
(the consent question the first time), **Leave the group** for `removed`, and on the Mac **This is
my local network** for `new_network`.

| Code | Level | Parameters | Meaning |
|---|---|---|---|
| `not_in_group` | `stop` | — | Device is not in a group. |
| `removed` | `stop` | — | Group records removed this device; leave and join again. |
| `recovery_fork` | `stop` | — | Recovery key signed two changes at one step; group halted permanently. |
| `root_two_histories` | `stop` | — | Main device key signed two histories; group waits for main device resolution or recovery. |
| `admins_conflict` | `stop` | — | Two admins conflict over a device; main device must resolve. |
| `admits_conflict` | `warn` | `devices` | Two admins admitted these devices differently, so they count for nothing until the main device admits each itself, removes it, or removes one of the two admins. |
| `owner_disagrees` | `stop` | `devices` | Peers follow a different main device; leave and join again. |
| `frozen` | `stop` | — | Group records froze this device's keys. |
| `nothing_here` | `stop` | — | Group records grant this device no clipboard exchange. |
| `stopped` | `stop` | — | Group records halted exchange until the main device decides. |
| `sync_off` | `stop` | `until_ms` | Sync is turned off locally (timed or indefinite). |
| `away_off` | `stop` | — | No group peer is on this network; turn **Internet** on. |
| `new_network` | `stop` | `devices` | Nobody is near, and on these interfaces the computer is on a network where it never met its group: its port is closed there, and the others cannot find it (mark it trusted via app button or `sudo cbb network`). |
| `clock_off` | `stop` | `detail` | Nobody is near, and a device of the group announces itself with a clock more than 10 minutes off: this clock or the other one is wrong. |
| `no_proof` | `stop` or `info` | `value` | The address `value` that somebody named is of no device of the group (`stop` when nobody is near). |
| `not_met` | `stop` | `value`, `detail` | This device met no other one of its group for `value` days, at least 14; perhaps it was removed. The host never says so. |
| `no_hub` | `stop` | `detail` | **Internet** is on, but the group has no hub. |
| `hub_not_met` | `stop` | `detail` | **Internet** is on, but this device has not been on the hub's local network since: a hub gives a device its way in only on a connection on the local network. |
| `tunnel_blocked` | `stop` | `device`, `detail` | Plain WireGuard tunnel to hub did not connect; network may block it. |
| `hub_unreachable` | `stop` | `device`, `detail` | Hub did not answer even with an obfuscated tunnel. |
| `host_silent` | `stop` | `device` | The bus's host did not answer in this session yet, so nothing is exchanged. |
| `broken` | `stop` | `value`, `detail` | An error stopped the group on this device; `value` is its code. |
| `relay_down` | `stop` | `detail` | Blind relay did not answer. |
| `hub_waiting` | `stop` | `detail` | This device is the active hub and no peer has connected yet; devices reach it over the internet once they have been on its local network with **Internet** on. |
| `alone` | `stop` | `detail` | Connected to hub or relay, but no other group device is online. |
| `secrets_stopped` | `warn` | — | Group stopped sending secrets until the main device decides. |
| `no_secrets_here` | `warn` | — | Group does not seal secrets to this device. |
| `change_arriving` | `warn` | — | Main-device change records are still arriving from peers. |
| `checkpoint_stuck` | `warn` | — | Root checkpoint is waiting for records no peer has offered. |
| `muted` | `warn` | `until_ms` | An admin muted this device; local copies do not reach the group. |
| `forwarder_down` | `warn` | `detail` | Hub's forwarder rejected or missed registration. |
| `entries_stale` | `warn` | `detail` | Forwarder entry-point list is out of date. |
| `newer` | `warn` or `stop` | `value` | Group holds records or settings from a newer version (`stop` when `update_needed` is set). |
| `unreached` | `warn` | `devices` | Peers on the local network cannot connect inbound to this computer (firewall). |
| `only_device` | `info` | — | Only device in the group; add another phone or computer. |
| `copy_waits` | `info` | `devices` | Copies are waiting for their senders' device records. |
| `devices_offline` | `info` | `devices` | Listed peers are offline (shown only while at least one peer is connected). |
| `devices_sync_off` | `info` | `devices` | Listed peers have sync turned off. |
| `devices_muted` | `info` | `devices` | Listed peers are muted. |
| `update` | `info` | `value` | A newer CBB release is available. |

## The lab

Experimental features—the ZX Spectrum Next bridge, Arduino Nano ESP32 firmware, network TV remotes
from computers, and Bluetooth keyboard emulation on Linux, Android, Aurora OS, and HarmonyOS—sit
outside the core 1.0 guarantee. In the phone apps that support Bluetooth keyboard emulation
(Android, Aurora OS, HarmonyOS), its screen lives in a **Lab** section at the bottom of
**Advanced settings**. On macOS and the tray app, non-hub hub controls and hub tunnel/forwarder
settings are also gated behind **Advanced settings** (on macOS in Settings, not on the device's
card).

## Big screens

Layout adapts to window width, independent of device class or group rights. Group rights follow key
protection ([design.md](design.md)): a key in security hardware paired with strong biometrics earns
phone-level trust; without both, the device warns before creating a group.

- **iPad** (universal binary, `apps/ios/CBB/Views/PadHome.swift`): An iPad has the same hardware key
  protection and rights as an iPhone (Secure Enclave). On Start under **Create a group**, it notes
  that the main device is best kept on a device always at hand, such as a phone. In a regular-width
  window, Home uses a split view:
  - **Sidebar** (280–400 pt, 320 pt default): Group header with online count and the two round
    switches beside it; **Devices**
    (**All devices**, **Needs attention** when any device is frozen, and each collection with its
    count and rename/ungroup context menu); and **Settings** (Appearance, Notifications, Recovery
    key, Over the internet [status and blind relay], Group rules for admins, and About with Leave). Each settings section opens directly in the detail column without an
    **Advanced settings** switch. Below 1100 pt window width, the sidebar collapses behind its
    toggle button; **+** always resides in the detail toolbar.
  - **Devices column and detail pane:** notices
    and last received copy above tiles (default), list, or orbit (orbit for **All devices** only),
    with toolbar search. The toolbar's **View** menu chooses the layout and the tile size; the
    tiles take the size the column leaves them ([The reference apps](#the-reference-apps)). Selecting a device opens its
    card on the trailing edge at 400 pt (scaling with Dynamic Type up to 520 pt) and outlines the
    selected tile. When less than 360 pt remains for the device list, the card pushes as a separate
    page. Switching sidebar sections closes the detail card.
  - **Keyboard:** `Command-1` through `Command-9` select sidebar sections in order, `Command-,`
    opens Settings, `Command-N` adds a device, one press of an arrow key moves the choice by one
    device, and `Escape` closes the detail card.
  - **Pointer and drag-and-drop:** Tiles lift on hover; right-click or touch-and-hold opens a
    context menu with remote paste, mute/unmute (for admins), and arrangement actions. Dropping
    text, an image, or files onto a tile that accepts remote paste pastes them there (for admins);
    dropping text or an image beside tiles copies it to the group.
  - **Narrow windows and platform limits:** Compact widths (Slide Over, split screen) switch to the
    phone layout. Start and Join constrain content to 560 pt (`Tokens.readableWidth`). The iPad app
    is single-window (`UIApplicationSupportsMultipleScenes: false`), disabled on macOS and visionOS,
    omits Apple Watch settings, and does not accept incoming remote pastes.
- **Foldable iPhone:** Uses the phone layout on compact screens (locked portrait in
  `Orientation.swift`) and the split-view layout on regular-width screens (rotating freely).
- **Android tablets, foldables, and wide windows** (`apps/android/app/src/main/kotlin/tools/cbb/TabletHome.kt`):
  Switches to the wide layout at 600 dp (`screenWidthDp >= 600`).
  - **Sidebar** (300 dp, scaling up to 1.3× with font scale): Group header and switches; **Devices**
    (**All devices**, **Needs attention**, collections with counts); **Settings** (Appearance,
    Notifications [with auto-send and watch], Recovery key [or Move the group on non-main devices],
    Over the internet [blind relay], **Send to the computers** [Share allow-list and Lab Bluetooth
    keyboard], Group [lifetimes, admin keys, leave], Why it does not sync, and About [with updates]).
    The sidebar stays pinned when the window fits sidebar + 360 dp + detail pane; otherwise it opens
    as a drawer behind `☰`. A footer lists keyboard shortcuts.
  - **Devices column and detail pane:** Defaults to **Orbit** (`DeviceLayout.ORBIT`, switchable via
    `⋯` to tiles or list; orbit for **All devices** only), with **+** beside it for admins.
    Selecting a device opens a 400 dp detail pane (scaling up to 520 dp) on the trailing edge when
    at least 360 dp remains for devices, or as a separate page otherwise.
  - **Keyboard, pointer, and drag-and-drop:** `Ctrl+1` through `Ctrl+9` (or `Meta+1..9`),
    `Ctrl+,`, `Ctrl+N` (admin), `Ctrl+F` (when search is active, over 12 devices), arrows, and
    `Esc`. Right-click or long-press opens the tile menu (paste, mute/unmute, arrange). Dragging
    text, images, or files onto a paste-capable tile sends remote paste; dropping beside tiles sends
    to the group.
  - **Key-guard check (`Keys.guardsLikeAPhone`):** Requires both hardware-backed keys (StrongBox or
    TEE) and a strong biometric sensor (`BIOMETRIC_STRONG`, enrolled or unenrolled). On Start under
    **Create a group**, devices lacking either warn that they guard the group less well than a phone
    with both; wide devices with both show the same always-at-hand note as iPad.
  - **Device icons:** Drawn on a 24×24 grid by `DeviceGlyph` (`DeviceKind.kt`) delegating to
    `FormGlyph` (`apps/android/shared/src/main/kotlin/tools/cbb/Glyph.kt`).
- **Aurora tablets and landscape phones** (`apps/silica/qml/pages/MainPage.qml`): Width thresholds
  are measured in `Theme.pixelRatio` units. At 760 units and wider, `DeviceCard.qml` (400 units
  wide, with a header close button and **Close** pull-down action) stands at the trailing edge beside
  the tiles. At 1060 units and wider, a 300-unit sidebar (**All devices**, **Needs attention**,
  collections, and **Settings** pushing `SettingsPage.qml`) appears on the leading edge. Because
  Aurora OS exposes no biometric API to regular apps, `NewGroupPage.qml` always displays the
  key-guard note. Silica provides no keyboard shortcuts or drag-and-drop.
- **HarmonyOS tablets and foldables** (`apps/harmony/entry/src/main/ets/pages/Main.ets`): Switches
  to the wide layout at 720 vp, with tiles, list, or orbit (`Orbit.ets`, for **All devices** only)
  and a 400 vp `DeviceDetail` pane on the trailing edge. Folding below 720 vp clears the selection
  and returns to the phone layout.
  - **Sidebar** (280 vp `SideBarContainer`): Pinned (`Embed`) from 1040 vp and sliding (`Overlay`
    behind `☰`) below 1040 vp. Lists **Devices** (**All devices**, **Needs attention**, collections)
    and **Settings** (Language, Notifications, Recovery key [main device] or Move the group [other
    devices], Blind relay, Group, Lab, Why it does not sync, and About [including 7-tap **Show error
    details**]), opening each section in `components/SettingsBody.ets`. A footer shows keyboard
    shortcuts.
  - **Keyboard, pointer, and drag-and-drop:** `Ctrl+1` through `Ctrl+9`, `Ctrl+,`, `Ctrl+N`
    (admin), arrow keys, and `Esc`. Right-click opens an action sheet (paste, mute/unmute, arrange);
    long-press opens Arrange. Drag-and-drop pastes onto a paste-capable tile or copies to the group
    beside tiles.
  - **Key-guard check (`Keys.guardsLikeAPhone`):** HUKS stores keys in the TEE, so a fingerprint or
    face sensor at ATL3 (enrolled or unenrolled) satisfies phone-level protection. `Start.ets` shows
    the warning when missing, or the always-at-hand note at 600 vp and wider when present.

## Dynamic Island

Live Activities on iPhone (iOS 18 and later, inside the `Widgets` extension in `apps/ios/Widgets/`)
and Live View on HarmonyOS (`apps/harmony/entry/src/main/ets/model/Live.ets`) surface active
operations in the Dynamic Island or Live View and on the Lock Screen using the dark theme palette:

- **Over the internet:** Shield icon and elapsed timer while connected through a group hub's tunnel
  (iOS and HarmonyOS).
- **Sync result:** Displays the sync outcome for 4 seconds on iOS (`Island.flash`) and briefly on
  HarmonyOS (`Live.synced`). On iOS, `AppModel.sync` triggered from the app passes a 30-character
  text preview for non-secret copies, whereas Shortcut syncs omit the preview.
- **Adding a device:** Active on HarmonyOS (`Live.ets` displays a timer and completion status). On
  iOS, `StatusActivity.Kind.adding` is defined in `StatusActivity.swift` and rendered by
  `StatusActivityWidget.swift`, though the app does not currently trigger it.

## Notifications

Phone apps detect group changes by comparing the current device list against the previously stored
snapshot, posting local notifications for each enabled event kind (all enabled by default):

- **iPhone** (`apps/ios/CBB/App/GroupEvents.swift` `GroupEvent` / `Notifier`, `PushSetup.swift`,
  `BackgroundRefresh.swift`, `apps/ios/NotificationService/NotificationService.swift`): Five event
  switches—devices joined or removed, admin changes, freezes or unfreezes, main-device changes
  (`takeover`), and hub unreachable for 2 minutes (`Notifier.hubGrace = .seconds(120)`), under
  **Advanced settings**, **Notify me when**. Push follows iOS's permission: on once notifications are
  allowed (release builds carrying the app group), off, which takes the phone off the push list,
  once they are turned off in iOS's settings. With push on, a group peer wakes a phone it is
  not connected to; a connected phone gets no push. A copy comes as a silent push
  (`push/send` `silent`): the app takes it in the background (`AppDelegate`, up to 20 seconds for
  a peer) and shows nothing. Of the events only those the person must know show: the main device
  changed, the hub stopped, and this phone removed (`pusher::shown`); the others are silent. A
  shown push is decrypted in `NotificationService` via `PushVault`; from a push service without
  the `silent` field a copy shows there with up to 300 characters and a **Copy** action, never a
  secret's. A copy's notification goes once the group's copy lifetime has passed, the next time
  the app runs (`Notifier.clearCopies`); Android's goes by itself (`setTimeoutAfter`).
  Otherwise, `BackgroundRefresh` requests iOS `BGAppRefreshTask` (`tools.cbb.refresh`),
  waiting up to 20 seconds for an online peer plus 3 seconds for records without touching the
  clipboard. Turning the switch on requests notification permission (`PushSetup.set(on:)`);
  otherwise `Notifier.askOnce()` asks when first joining a group.
- **Android** (`apps/android/app/src/main/kotlin/tools/cbb/GroupEvents.kt`, `SyncService.kt`,
  `PushSetup.kt`, `PushPlatform.kt`): Same 5 switches and 7 events (sorted by name, removals last,
  2-minute hub grace) posted on channel `"The group's events"`. The foreground service (`SyncService`,
  type `connectedDevice`) keeps group connections alive in the background so events arrive
  immediately; the app holds a `WifiManager.MulticastLock` while its engine runs a group, so that
  the engine finds the other devices. Closed-app sealed
  push wakes the app; it notifies on channel `"While the app is closed"` only for the events
  iPhone shows (`PushSetup.shown`), never for a copy,
  using Firebase Cloud Messaging in the `full` flavor (`src/full/.../PushPlatform.kt`) and
  UnifiedPush in the `fdroid` flavor (`src/fdroid/.../PushPlatform.kt`).
- **Aurora OS** (`apps/silica/src/events.cpp`, `qml/system/Notifier.qml`, `qml/cover/CoverPage.qml`,
  `qml/system/ShareTarget.qml`): Watches `Member::devicesChanged` while the app or its cover runs
  and notifies through `Nemo.Notifications` for 4 event kinds (devices joined or removed, admin
  changes, freezes or unfreezes, main-device changes; it does not implement the 2-minute hub-unreachable
  event). The app cover displays sync/mute state, connected device count, last copy, and latest
  event, with **one** cover action to pause or resume sync. System sharing (`ShareProvider`,
  `X-Share Method text`, `secret` and `files`) sends text, images, and files up to 50 MiB; the
  `secret` method, **Send as a secret**, sends a text as a secret.
  Opening the app applies the opening rule (D-128) via the core's `opened` and `took` calls against
  a stored clipboard SHA-256 hash (`board/seen`). Incoming copies write to the clipboard only while
  `ApplicationActive`; single images save to `Pictures/CBB` (and clipboard), single videos to
  `Videos/CBB`, and other files to `Downloads/CBB/<timestamp>` with a notification.
  The app has no push while closed: Aurora OS offers push only through an organization's Aurora
  Center, which must enroll the phone (roadmap item 73).

## Apple Watch

The Apple Watch app (`apps/ios/Watch`, watchOS 10) talks to its paired iPhone over WatchConnectivity
(`WatchLink` on iPhone, `WatchModel` on watch). watchOS gives it no sockets to the internet, only
URLSession (TN3135). With **Sync without iPhone** on (on by default, in the watch's **Settings** at the bottom of its
page), and only while the iPhone is
out of reach, the watch runs the kit's engine itself (`WatchEngine`, CBBKit on watchOS) with the
member key it made in its Secure Enclave when its iPhone added it. The way over the internet is not
written yet for the engine on the bus ([On the bus](bus.md), "Not built"): it goes through
URLSession (D-146), and until then the watch exchanges nothing by itself.
Once the iPhone is in reach again the engine stops and the watch shows what the iPhone says. A
watch added before it made such a key goes only through its iPhone. While the engine runs, the
watch draws the engine's own app state (`state.watch`, `WatchModel.own`): the devices, what each
card may press as the state's `can` says, what waits, and the outcomes of actions that did not go
through, each closable (`group.dismiss`); a line on its page says whether it goes through the
hub. Its actions go to its engine, not to the iPhone: after the watch's passcode
(D-156) the engine signs them with the watch's admin key (`host.group_key`), which signs for 30
seconds after the passcode and refuses otherwise; a wait shows **Cancel**, which the engine turns
into the reverse action (`intent.cancel`). **Leave the group** then leaves on the watch's own: the
engine tells the others that the watch left (D-153) and the watch deletes its keys. The iPhone's
switches, **Add a device** and the actions with the phone's rights (D-145) need the iPhone. The engine runs while the app does. When the watch's engine breaks or does
not start, the watch hands the break to its iPhone (`WatchState.bugKey`, queued until the iPhone is
in reach), which files the bug report and offers it as for its own breaks. A switch of the
iPhone's turned on the watch while the iPhone is out of reach waits: the system keeps it
(`transferUserInfo`, the last turn of a switch replacing one still waiting) and hands it to the
iPhone once it is in reach; the watch shows the switch turned and says only **No network: it goes
as soon as there is one.**

It has the iPhone's theme, light or dark as the iPhone shows it (`WatchState.theme` and `dark`), and
two pages turned with the crown (`WatchHome`):

- **The state** (`WatchStatus`): the iPhone's connection symbol ([The reference
  apps](#the-reference-apps)), under it how many devices are online, or **Off**, or the first reason
  in up to five lines, and two round buttons of 72 points, smaller on a small watch: CBB on the
  iPhone, then **Internet**. A tap on the symbol of trouble or of CBB off opens the reasons whole,
  with what to do: the iPhone sends them as codes (`WatchState.why`), and the watch says them in its
  own language. An iPhone out of reach for 5 seconds is trouble too: **iPhone unavailable**, over
  what it said last.
- **The devices**, each with its icon, bright while online and dim while not, and its role under its
  name (**Main device**, **Admin**, **Hub**, **Frozen**), grouped by the phone's collections; then
  **Add a device**, **Leave the group** and **Settings**.

Online follows one rule on every device (`host.near` in [api.md](api.md)): a device this one
reaches now, without a push. The watch shows its iPhone online while WatchConnectivity reaches
it, the iPhone's app woken if need be, and the iPhone, told the watch's device ID by the watch's
own context (`WatchState.deviceKey`), shows the watch online while the watch's app is open. A watch is
always online to itself (`WatchState.mark`; on Wear OS and HarmonyOS watches too), and an opened
watch app asks the iPhone for the state as it is now (`WatchState.refreshKey`): what the iPhone said
last may be from before.

Every device opens its card (`WatchDeviceView`): its name, role and online state, and, while the
watch is an admin, what the watch may do to it (`WatchState.Device.can`, of
`WatchState.watchActions`: **Make it a hub**, **Mute**, **Unmute**, **Freeze this admin**,
**Remove from the group**), each after a tap that confirms it. The watch signs these itself
(D-140): it sends `WatchState.Sign` to the phone, which opens the engine's process `watch_sign`
([api.md](api.md), "Processes") and hands each message the engine needs signed to the watch as a
`WatchState.Need`; the watch shows what it says, checks that it is signed by its key, in its group and of the kind
the action writes to that device, asks for the watch's passcode (`deviceOwnerAuthentication`,
for each action, D-145) and signs with its Secure Enclave key; the phone passes the signature back and answers done or why
not. The phone computes `can` from its own card's `Device.actions`: an admin watch has an admin
phone's grants and is never the main device, so it makes and takes no admins, thaws nothing and
removes no admin; the engine checks each action again.

The watch also acts with its phone's own rights (D-145). A phone with a Secure Enclave makes its
root key and its admin key there with an application password (`KeychainIdentity.makeKey` with
`password`, `LiveGroup.makeGroupKey`): 32 random bytes that the key asks for before each signature,
kept in the keychain behind Face ID, Touch ID or the passcode (`KeyPassword`). The phone's own
actions open the password after Face ID and the key with it. Settings, Apple Watch, **Approve with
Apple Watch** hands the paired watch, whose app must be open, a copy after Face ID
(`WatchState.Password`), which the watch keeps while unlocked, on that watch only, with the group's
ID (`WatchKey.keepPassword`); turning it off makes the phone stop taking the watch's asks at once
and asks the watch to forget the copy (`WatchState.forgetKey`). While the watch keeps it, the phone
lists for each device what its card offers, of `WatchState.nearActions` (**Make it an admin**,
**Remove admin rights**, **Make it a hub**, **Stop being a hub**, **Mute**, **Unmute**,
**Unfreeze**, **Freeze**, **Remove**), as `WatchState.Device.near`, never for itself or for a watch,
and never **Make it an admin** for a computer whose keys sit in a file or a rootless one, which the
phone's card warns of first. While the watch keeps the password, its card offers these too, whether
the phone answers that moment or not (the watch looks for it for ten seconds): after a tap
that confirms it and the watch's passcode (`deviceOwnerAuthentication`), the watch sends
`WatchState.Near` with the action, the device, a counter higher than any before and the password;
the phone refuses a counter it saw or an older one, runs the action as its own card does with the
key opened by the password (`LiveGroup.watchPassword`), asking no one, also while it is locked, in a
background task when the watch woke the app. An action the phone does not offer goes the watch's own
way above, and one neither way takes is refused on the watch. Once the phone took an action, the
card's buttons wait with "Waiting for … to confirm…" until the phone's state shows it, or for a
minute, as on the iPhone. A key made before has no password and cannot get one: Settings says so, and the watch can
approve once the key is made again. The iPad makes its keys the same way, but no watch pairs with
it.

The phone pushes `WatchState` (`hasGroup`, `group` (the group's ID), `devices` with their `role`,
`hub`, `frozen`, `can` and `near`, `away`, `sync`, `events`, `details` (the phone's error details
switch), `theme`, `dark`, `why`; never the clipboard) whenever state changes. The watch caches the latest state and
reports when the iPhone is unreachable. Group notifications mirror from the iPhone automatically.

`WatchKey` (`apps/ios/Watch/WatchKey.swift`) makes an unlocked-only Secure Enclave P-256 key when
the root phone adds the watch (Settings, **Add Apple Watch**; `devices.add_watch`): the key is the
watch's device key and, once the root makes the watch an admin from its card in the list as any
device's (**Make it an admin**), its admin key. After the root took its rights back, **Make it
an admin** first asks the watch, whose app must be open, for a new key under its device ID
(`WatchState.renewKey`, `WatchKey.renew`), which the phone hands the engine as the watch's offer
(`devices.add_watch` with `watch`, D-144). When the phone leaves its group or joins a
different group, `WatchModel` deletes the watch's key. The watch's **Leave the group** asks for
its passcode, then sends `WatchState.Leave` (its device ID, a counter higher than any before and,
while it keeps one, the password); its iPhone, when it is an admin, removes the watch as its card's
**Remove** does, and on done the watch deletes its key and password and shows **Join a group**.
The iPhone and the watch tell a key in the Secure Enclave by its keychain item's
`kSecAttrTokenID` (`KeychainIdentity.inSecureEnclave(label:)`), which the system sets when the key
is made, and log what they found.

A watch in no group shows **Join a group** (D-155): a QR code, `cbb://watch?n=<name>&c=<nonce>`
(`WatchState.JoinCode`, a 16-byte nonce kept until the watch is in a group or 10 minutes pass), which the core draws
(`WatchCore.qr`, `cbb_qr_make`; watchOS has no QR code filter). The iPhone it is paired with scans
it on **Add a device**, asks **Add <name>?** and adds it as **Add Apple Watch** does, with the
nonce in its ask (`WatchState.codeKey`); the watch makes its key only while it shows that code and
otherwise answers `notThisWatch`, and the iPhone then says that only the watch's own iPhone can add
it. Under the QR code the watch shows six digits from the nonce (`JoinCode.digits`); its hello
while the code shows carries the code (`WatchState.shownKey`), so the digits typed into the iPhone's
**Add a device** ask as the scanned code would.

A watch that approves its iPhone's actions shows **Add a device** (D-155): after its passcode it
sends `WatchState.Near` with action `add_device` as `WatchState.windowKey`; the iPhone opens a
window as its own **Add a device** does, with the key opened by the password the watch sent, and
answers with the window's QR code and digits (`WatchState.Window`), which the watch shows while the
iPhone keeps the window open in a background task. The new device scans the code or asks for the
six digits; the iPhone tells the end with `WatchState.windowEndKey` (the device that joined, or why
not), and leaving the screen closes the window (`WatchState.closeWindowKey`).

**Add Apple Watch** is one step for the person: once the watch is in the group, the phone also
turns on **Approve with Apple Watch** (D-145), which hands the watch the password of the phone's
key after Face ID; if that fails, the message says to turn it on in Settings. The phone checks
that the watch answers before it asks for Face ID, and the switch says **Waiting for the watch…**
until the watch answers. The watch's row in Settings opens its card. Settings shows the message
of its own changes at its top, as the Mac app's Settings do, rather than only on Home behind it.

## Wear OS

The Wear OS app (`apps/android/wear`, Wear OS 3 / `minSdk = 30`, Compose for Wear OS) is the
counterpart to the Apple Watch app and communicates only with its paired Android phone over the
Google Play services Wearable Data Layer:

- **State sync:** `WatchLink` (`apps/android/app/src/full/kotlin/tools/cbb/WatchLink.kt`) writes
  `WatchState` (`apps/android/shared`: `hasGroup`, `group`, `devices`, `away`, `sync`, `events`,
  `signs`, `theme`, and error-detail flag; never the clipboard) to data item `/cbb/state`.
- **Switch commands:** The watch sends `/cbb/sync` and `/cbb/away` (`1` or `0`) to `WatchListener`
  on the phone, which toggles the corresponding switch and publishes the updated `/cbb/state`.
- **Shared module and signing:** The phone and watch share application ID `tools.cbb`, the same
  signing key, and `apps/android/shared` (design tokens, device glyphs, `WatchState`).
- **Admin key hooks:** `WearListener` and `WatchKey` implement the Data Layer paths (`/cbb/certify`,
  `/cbb/key`, `/cbb/admitted`, `/cbb/ask`, `/cbb/body`, `/cbb/signed`, `/cbb/done`) with an
  unlocked-only Keystore P-256 key requiring a secure lock screen. Wrist signing, which the Apple
  Watch app has (D-140), is not built here yet: the phone sets `signs = false` (see
  [Roadmap](roadmap.md)).

Group notifications mirror from the Android phone through standard Android notification bridging.

## The Mac app

The Mac app (`apps/macos`, SwiftUI, macOS 14 and later) provides a menu bar item and management
window over the background `cbb` service installed by the `.pkg` installer or Homebrew. The service
and pasteboard agent continue syncing when the app is closed. The app connects to the service's
control socket (`Control.swift`, JSON header line plus payload, as a member of the `_cbb` group) and
polls status and devices every 4 seconds.

- **Menu bar item (`CBBMacApp.swift`, `SettingsView.swift`):** Runs without a Dock icon
  (`LSUIElement: true`) while its window is closed; while the window is open the app is an
  ordinary one (`NSApp.setActivationPolicy(.regular)`), in the Dock, Command-Tab and Stage
  Manager. Shows online device count, **CBB** (a checkmark, with **Turn sync off** and its
  times), **Internet** (the first time, turning it on opens the window for consent), **Open CBB**, **Settings**,
  any available update, and **Quit**. Uses template SVG images generated by `tools/icon` in three
  states (no group or problem, in group, another device online). Registers as a login item on first
  launch via `SMAppService.mainApp`, toggled by **Open at sign-in**. Opened by the user (Finder,
  Launchpad, Spotlight, or opened again while it runs) it shows the main window; started at sign-in
  it stays in the menu bar, and opens the window once if not in a group. Closing the window leaves
  it in the menu bar.
- **Start window:** When not in a group, offers **Create a group** (`cbb new`), **Join a group**
  (`JoinSheet.swift`: this Mac's own code, the API's `join` with `own_code`, beside a field for a
  window's 6 digits or its pasted `cbb://pair?...` link, and **Scan QR Code** only on a Mac with a
  camera, `QRScanner.swift`, which **Add a device** offers the same way for a joining device's
  code), **Join with an invitation** (`JoinInviteSheet.swift`,
  `cbb pair -invite - -app FILE` showing this Mac's fingerprint from the status JSON file while
  joining), and **Restore a group** (`RecoverySheet` in no group: the recovery key, or a YubiKey).
- **Main window (`MainView.swift`, `Switches.swift`, `OrbitView.swift`, `Tiles.swift`):** Group
  header with the two round switches, Internet and CBB on this Mac, update banner, alerts card (`GroupAlerts.swift`: stops, conflicts
  with `cbb resolve` / `cbb remove` on main device, local mute banner, newer records), group notices
  one at a time with a close button (`dismiss` over the control socket when dismissable), the connection
  symbol at the bottom, crash bug-report prompt (`BugSheet.swift`),
  and devices as tiles, list, or orbit around this Mac ([The reference apps](#the-reference-apps)).
  The detail pane always stands beside the devices as a panel framed as a tile, in the window's
  own color without its grid: this Mac's at first, then the device chosen last, with no close
  button; search and filters appear with more than 12 other devices
  or with **Edit**, **Find Devices** (`Command-F`). Every tile includes the corner mute button
  (`MuteCorner`); arranging the tiles is in a tile's context menu. The toolbar has **+** and
  **Settings**; the **View** menu chooses **as Tiles**, **as List** or **as Orbit** (`Command-1`
  to `Command-3`) and the tile size, **File**, **Add a Device…** is `Command-N`, and Delete
  removes the selected device after the card's question.
- **Device card (`DeviceDetail.swift`):** Shows name, **online** or **offline**, chips (**This device**, **Main
  device**, **Admin**, **Hub**, **Frozen**), OS, CBB version and where its keys are, the mute card
  for other devices (`cbb mute -on` / `cbb unmute -on`), the buttons the service lists for the device
  (`Device.actions`, [The reference apps](#the-reference-apps): **Rename**, **Make it an admin** or
  **Remove admin rights** (`cbb admin -revoke`), **Make it a hub** or **Stop being a hub**,
  **Freeze** or **Unfreeze**, **Remove**), and under them **More**, open at first (type, role, MAC
  address, copies, over the internet, last seen, device ID). This Mac leaves in **Settings**, as the phones do.
- **Hub controls:** **Stop being a hub** runs `cbb global hub off -yes`, with `-on <id>` for
  another device, after a question. **Make it a hub**
  (`cbb global hub -firewall no` with `-away-on` if sync over the internet is off on this Mac; or
  `cbb global hub -on <id>` for another admin computer, or `-forward-only` for a non-admin,
  non-rootless computer with the `hub` capability). On a Mac that is no admin, only its own card
  offers **Stop being a hub**, while it is one. Tunnel obfuscation (WireGuard, AmneziaWG, VLESS) and forwarder settings
  (`cbb global hub -keep -firewall no`) appear on this Mac's card when it is a hub and **Advanced
  settings** is enabled. The project's own forwarder shows by its name, cbb.tools, with a seal
  and a line on what it does with the traffic, and the address in the pointer's help; another
  forwarder shows the address it was set with.
- **Pairing and invitations (`AddDeviceSheet.swift`, `InviteSheet.swift`):** On an admin Mac, **+**
  runs `cbb pair -app FILE` and displays the QR code and 6
  digits read from the JSON file (`code`, `qr`, `address`, `expires`, `refused`, `done`, `name`);
  closing removes the file and closes the window. **Device far away? Send an invitation** runs
  `cbb invite -for 1h -app FILE -answers FILE`, displays the QR code and text, prompts with the
  joiner's fingerprint, and writes the decision to the answers file.
- **Settings (`SettingsView.swift`):** Sheet (opened from menu bar or `Command-,`), laid out as the
  iPhone's, with appearance icons, **11 themes** (shared `Theme.swift` and `Tokens.swift`), language
  (`AppleLanguages`, applied on reopen), **Open at sign-in**, **Move the group to this Mac** via
  `cbb recovery -leave … -yubikey` when it is not the main device, **Advanced settings** (remote
  paste permission status, and for admins **Copy lifetime**, **Secret lifetime** [`cbb ttl`], and
  on the main device **Require attestation** [`cbb keys`]), and
  **About** (7 clicks reveal **Show error details**, also controlled by `ShowErrorDetails` default
  and passed as `CBB_DEBUG=1`).
- **Privilege confirmation (`Admin.swift`):** Runs `cbb` as the regular user first for group
  operations so the service prompts via Touch ID or macOS password confirmation; invokes `osascript`
  (`do shell script … with administrator privileges`) only for operations that require root
  (`update`, `pair -code`, `pair -invite`) or when `cbb` exits with code `77` (`needsAdminExit`).
  Exit code `75` is treated as user cancellation.
- **Remote paste (`PasteTarget.swift`):** Because macOS restricts synthetic input to GUI apps with
  Accessibility permission, the Mac app serves as the remote-paste target while open, keeping a
  `watch` connection with `inject: "desktop"`, `paste_only: true`, `images: true`, `files: true`,
  and `html: true` ([protocol.md](protocol.md), section 8). Text pastes write through the pasteboard
  tagged `org.nspasteboard.TransientType` (and `org.nspasteboard.ConcealedType` for secrets), press
  `Cmd+V`, and restore prior non-Universal-Clipboard items after 0.5 seconds unless `changeCount`
  advanced. Typing posts layout-independent Unicode key events. Media pastes (`paste_media`) write
  files into `Caches/Pasted/<UUID>` (cleaned after 600 s) with `com.apple.quarantine` before pasting
  without restoring the pasteboard. Refuses input without Accessibility permission, on a locked
  screen, in a background session, or under Secure Event Input.

Each release packages the Mac app inside the Developer ID-signed and notarized `cbb-X.Y.Z.pkg`
([signing-macos.md](maintainers/signing-macos.md#signing-for-macos)). CI builds and tests it ad hoc in
the `test and build (macOS), homebrew, Mac app` job.

## The tray app

The tray app (`apps/desktop`, binary `cbb-desktop`) is the Linux and Windows counterpart to the Mac
app: a standalone Go module built with [Wails 3](https://v3.wails.io) (pinned to a Wails 3 nightly
in `apps/desktop/go.mod`; GTK 4 and WebKitGTK 6.0 on Linux, WebView2 on Windows). It talks to the
local service over the control socket via `internal/control`, while the background service and
clipboard agent keep syncing independently.

- **Window (`frontend/`):** Plain HTML, CSS, and JavaScript with no build step. Displays the group
  header with **Sync** (direct control socket `OpSync`; click toggles, hold or right-click picks
  pause durations) and **Internet** (`cbb global`), update banner, alerts card, group notices with
  **Dismiss**, crash bug-report dialog, and devices as tiles, list, or orbit beside a device detail
  card. Opens automatically on startup when not in a group (`Start` screen: **Create a group**,
  **Join a group**, **Join with an invitation**, **Recovery key**); closing the window hides it to
  the tray, and launching `cbb-desktop` again reopens the window. Search and filters appear with
  more than 12 other devices.
- **Device card and tiles (`frontend/app.js`):** Shows name, online dot, badges (**This computer**,
  **main device**, **admin**, **hub**, **frozen**), OS, CBB version and where its keys are, **Sync** switch, **Mute** /
  **Unmute** (direct control socket for this computer; `cbb mute -on` / `cbb unmute -on` for other
  devices), **More**, and hub controls (non-hub hub line and tunnel/forwarder controls appear when
  **Advanced settings** is enabled; supports forward-only hubs via `MakeHub` /
  `cbb global hub -on <id> -forward-only`). Every tile has the corner mute/sync button
  (`muteCorner`) and is draggable at all times (`draggable="true"`); holding 600 ms without moving
  or right-clicking opens `#tile-menu`.
- **Tray item (`desk.go`, `trayicon*.go`):** Shows online device count, **Sync** (with pause
  submenu), **Internet**, **Open CBB**, **Settings**, available update, and **Quit**. Uses the
  three-state single-color glyph generated by `tools/icon`: black and white `.ico` files on Windows
  (switched automatically with taskbar theme) and white or black 48 px `.png` files on Linux
  (selected once at startup from the desktop portal's `org.freedesktop.appearance` `color-scheme`).
- **Settings (`frontend/app.js`, `desk.go`):** Stored in `<UserConfigDir>/cbb/desktop.json`.
  Includes appearance icons, language selector (English plus `frontend/l10n/`), **11 themes**
  (`frontend/tokens.js`), **Open at sign-in** (`cbb-tray.desktop` with `Hidden=true` in the user's
  autostart directory on Linux; `StartupApproved\Run` `"cbb tray"` on Windows), **Advanced
  settings** (Why it does not sync, hub and tunnel settings on this computer's card, **Move the
  group to this computer** via `cbb recovery -leave … -yubikey`, and for admins **Copy lifetime**,
  **Secret lifetime** [`cbb ttl`], and on the main device **Require attestation** [`cbb keys`]),
  and **About** (7 clicks reveal **Show error details**, matching `CBB_DEBUG=1`/`0` or non-release builds).
- **Privilege confirmation (`admin.go`, `admin_linux.go`, `admin_windows.go`):** Runs `cbb` as the
  regular user first (`userConfirms = true`) so the service confirms through polkit (Linux) or
  Windows Hello (Windows). Falls back to administrator elevation—`pkexec` without a shell on Linux,
  or elevated PowerShell via `ShellExecuteExW` `runas` with single-quoted literal arguments and a
  temp output file on Windows—only for commands that require root (`update`, `pair -app`) or when
  `cbb` exits `77` (`needsAdminExit`). A dismissed prompt changes nothing silently.
- **Pairing and invitations (`admit.go`, `invite.go`, `join.go`):** **Add a device** (`+`) runs
  `cbb pair -app FILE` and reads the status JSON (`code`, `qr`,
  `address`, `expires`, `refused`, `done`, `name`); on Linux `cbb` overwrites the pre-created file
  with `O_NOFOLLOW` without creating files in `/tmp`. **Send an invitation** runs
  `cbb invite -for 1h -app FILE -answers FILE`. **Join a group** runs `cbb pair -app FILE` in no group, showing this computer's own code from
  the file's `code` (D-154) beside a field for a window's 6 digits or link, which runs
  `cbb pair -code`; and
  **Join with an invitation** runs `cbb pair -invite - -app FILE`.

CI vets, tests, and builds `cbb-desktop` in the `tray app` jobs on Linux and Windows. Windows
releases bundle `cbb-desktop.exe` (built without cgo); `install.ps1` adds the `cbb tray` Run entry
and a Start menu shortcut. Linux amd64 and arm64 releases bundle `cbb-desktop`; `install.sh` checks
GTK 4 and WebKitGTK 6.0 via `ldd`, installing desktop and autostart entries when present or printing
the required packages otherwise.

## Android: the clipboard without taps

Android 10 and later restrict clipboard reads to the app holding input focus (or the default IME),
while clipboard writes are permitted at any time.

**Receiving.** A foreground service (`SyncService.kt`, type `connectedDevice`, with an ongoing
notification) maintains connections to group peers. Incoming copies update `lastReceived` in the background and are written to the Android
clipboard when the app is in the foreground (D-128).

**Automatic sending: "Clipboard sync" (`CopyWatcher.kt`).** An optional accessibility service the
user turns on in Android's Accessibility settings, reached only through the consent dialog
(`AutoSendConsent.kt`). The dialog, titled "Turn on Clipboard sync?", says what the service
reads (only that a copy happened, then the copied text for a moment), what it does with it (sends
it end-to-end encrypted to the group's devices), and what it never does (read anything else on the
screen, keep anything, or send anything to the project or outside the group). **Agree** opens the
Accessibility settings; **Not now**, Back, or a tap outside closes it and changes nothing. Two ways
lead to it: a card on Home (`AutoSendCard`, on phones and tablets, not TVs) shown while the service
is off until the user taps **Not now**, and the **Open Accessibility settings** button in Settings.
Google Play requires this prominent disclosure for an app that is not an accessibility tool.

1. Watches for `TYPE_VIEW_CLICKED` events matching platform and common app "Copy" labels across
   system languages, and on Android 13 and later watches `TYPE_WINDOWS_CHANGED` for the system
   clipboard overlay window.
2. Shows a 1-pixel `TYPE_ACCESSIBILITY_OVERLAY` window briefly to gain input focus (falling back to
   a non-exported transparent `SendActivity` after 700 ms), reads the clipboard, and sends it to the
   group. Copies marked `android.content.extra.IS_SENSITIVE` (password managers and received
   secrets) are skipped automatically, while manual taps still send them, as secrets.
3. On Android 12 and later, the system displays "CBB pasted from your clipboard" on each read.

Permissions declared in `apps/android/app/src/main/res/xml/accessibility_copy.xml`:

- `typeViewClicked`: Detects clicks on "Copy" actions by reading only the clicked element's label.
- `typeWindowsChanged` with `flagRetrieveInteractiveWindows`: Checks window titles for the system
  clipboard overlay.
- `flagRequestAccessibilityButton`: Registers the system accessibility button or gesture to trigger
  a clipboard swap.
- `canRetrieveWindowContent="true"`: Declared in the service configuration; `CopyWatcher.kt` does
  not inspect screen fields or perform remote paste (phones do not receive remote paste, D-132).
- No package filter: Copying occurs in any app.

On Android 13 and later, APKs installed outside an app store require **App info > ⋮ > Allow
restricted settings** before Android lets the user enable an accessibility service. The setup screen
(`AutoSend` in `Screens.kt`) shows this guidance and an **App info** button on Android 13 and later.

**One-tap sending without the accessibility service:**

- Home-screen widget **Send clipboard** (`SendWidget.kt`).
- **Send** action in the ongoing service notification.
- Text selection (`ACTION_PROCESS_TEXT`) and **Share > Send to the computers**
  (`OutsideSendActivity`, exported), and beside them **Send as a secret** (`OutsideSecretActivity`,
  for a text, also a shortcut in the menu of a long press on the icon), which sends the text, or
  the clipboard, as a secret. Prompts **Allow** or **Always for this app**, identifying the
  calling app only from Android's system referrer (ignoring intent extras). Approved apps appear in
  Settings with an option to **Ask every app again**.
- **Send** shortcut of the app's icon (`res/xml/shortcuts.xml`, opening `OutsideSendActivity`):
  in the menu of a long press on the icon, and its own icon once dragged to the home screen, so the
  launcher lists one app. Gesture apps that start shortcuts can use it. Launches from the home
  screen the user chose or the system UI sync immediately; launches from any other app, even one
  that says it is a home screen, and a Share without text prompt with **Always for this
  app** so another app cannot silently pull group copies onto the clipboard.
- System accessibility button or gesture when **Clipboard sync** is enabled.
- Opening the app (opening-app rule).

Internal triggers (widget, notification, `CopyWatcher`) open the non-exported `SendActivity`;
external triggers open the exported `OutsideSendActivity`. Each runs briefly with focus, swaps or
sends the clipboard, displays a one-line toast, and closes.

Received secrets clear from the clipboard after their configured secret lifetime (`ttlMS`, 60
seconds by default) even while the app is in the background: `Clipboard.kt` tracks a change counter
incremented on app writes and `CopyWatcher` copy events, clearing the clipboard without reading it
when no subsequent change occurred.

## Android TV

The same Android APK supports Android TV, Google TV, and Fire OS (and sideloaded Meta Quest Horizon
OS) by declaring `LEANBACK_LAUNCHER`, a TV banner (`@drawable/banner`), and optional touchscreen and
camera hardware features. `Tv.isTv` checks `UiModeManager.currentModeType == UI_MODE_TYPE_TELEVISION`.
Every interactive control supports D-pad navigation with an accent focus ring (`Modifier.focusRing`).

TV behavior differs from phone behavior:

- **Joining only:** Start offers only **Join a phone's group**, opening the 6-digit pairing window
  entry screen with no camera. The TV joins as an ordinary member with no admin key. Locally
  `LiveGroup` records `form = "tv"` for UI display; on the wire `CoreMember` and `CorePairing`
  report `os = "android"`.
- **Receive only:** Starts in `receive` sync mode and hides auto-send, accessibility service setup,
  Share confirmation, Bluetooth keyboard, and push registration.

Platform constraints on TVs:

- Android 13 and later require **Allow restricted settings** for sideloaded APKs when enabling
  accessibility services.
- Android 17 Advanced Protection Mode blocks accessibility services for non-accessibility apps.
- Fire OS runs the signed Android APK; Vega OS on newer Fire TV sticks does not run Android apps.
- Meta Quest (Horizon OS) runs the APK as a phone app and receives copies into its clipboard.

## Android: the Bluetooth keyboard

The Android app acts as a Bluetooth HID keyboard through `BluetoothHidDevice`
(`BluetoothKeyboard.kt`, `KeyboardSettings.kt`, under **Settings > Advanced settings > Lab >
Bluetooth keyboard**; hidden on TVs). Nothing needs to be installed on the target device (Android
TV, Google TV, Fire TV, iPhone, iPad, Apple TV, macOS, Windows, Linux, Steam Deck, PlayStation 5;
Xbox and Nintendo Switch require USB HID such as the Nano ESP32).

- **Act as a Bluetooth keyboard:** Registers the app with Android's HID device profile (only one app
  can register at a time). Retries once after 2 seconds if the Bluetooth stack restarts; reports
  unsupported hardware if the profile proxy does not connect within 5 seconds (some vendor builds
  omit `BluetoothHidDevice`).
- **Type into:** Lists paired devices and adopts a host that connects on its own. **Make this phone
  visible** makes the device discoverable for 120 seconds.
- **Keyboard layout:** English (US) or Russian (`apps/android/kit/.../Keyboard.kt`, checked against
  `testdata/interop/keyboard.json` alongside `cbb_core::keyboard`). If any character has no mapping
  in the selected layout, nothing is typed and the app lists the unsupported characters.
- **Speed and limit:** 10, 20 (default), or 40 characters per second; maximum 4096 characters.
- **Type the clipboard:** Types the phone's clipboard onto the connected host.
- **Permissions:** Requests `BLUETOOTH_CONNECT` and `BLUETOOTH_ADVERTISE` on Android 12 and later.

**Linux Bluetooth LE keyboard:** `cbb keyboard` ([cli.md](reference/cli.md)) delegates through
`cbb-helper` (`internal/peripheral/keyboard_linux.go` and `internal/blekeyboard`) to register a HID
over GATT (HOGP) service with BlueZ, preserving classic Bluetooth input devices. `cbb keyboard pair`
makes the adapter discoverable for 2 minutes with a temporary default `NoInputNoOutput` pairing
agent. The agent shows the first device that asks to pair (its name, printable characters only,
and its address) and lets it bond only on the user's yes within 20 seconds: at the terminal
`cbb keyboard pair` asks, elsewhere `cbb keyboard accept ADDRESS` or `refuse ADDRESS` answers.
It takes one device a window, which then closes, makes that device trusted, and authorizes only
the HID service and only for it; any other device or service is refused. `cbb keyboard` lists
the paired hosts and `cbb keyboard forget ADDRESS` removes one, never another of the computer's
Bluetooth devices. Bonded hosts (up to 16) are tracked in `keyboard-hosts` so stale
authentication bonds are removed automatically. Uses the same US and Russian layout tables (`internal/keyboard`, verified
against `testdata/interop/keyboard.json`) and tests against a fake BlueZ on a private D-Bus
(`internal/blekeyboard/bluetest`).

On Linux and Aurora OS alike the input reports notify only over an encrypted link
(`encrypt-notify`), so a host that did not pair cannot subscribe to what is typed; the keyboard's
D-Bus objects answer only the bus name that owns `org.bluez`, and its reports go to that name
alone rather than to every program on the system bus.

**Aurora OS Bluetooth LE keyboard:** `apps/silica/src/blekeyboard.cpp` registers the same HID over
GATT service with BlueZ using the sandbox `Bluetooth` permission, obtaining HID reports and the
report map from the core's `keyboard` operation. **Settings > Advanced settings > Lab > Bluetooth
keyboard** (`KeyboardPage.qml`) provides the enable switch, 2-minute visibility as `"CBB keyboard"`,
layout, speed (10, 20, or 40 chars/s), and **Type the clipboard** (also available from the main
page's pull-down menu while connected). Aurora's system pairing dialog handles pairing.

## A computer as a TV's remote

A computer can type onto a TV over the local network without installing an app on the TV
(`cbb remote` in [cli.md](reference/cli.md), implemented in `internal/tvremote`). The TV is a local
target of that computer, not a group member, and holds no group keys. Paired TVs (up to 16) are
stored in `tvs.json`.

- **Android TV and Google TV (`internal/tvremote/androidtv`):** Speaks Android TV Remote v2 over TLS
  using a self-signed 2048-bit RSA client certificate and pins the TV's SHA-256 certificate at
  pairing. Pairing on TCP 6467 displays a 6-character hexadecimal code (`0–9`, `A–F`) on the TV;
  control on TCP 6466 injects text through the TV's input method with Enter as key 66.
- **Apple TV (`internal/tvremote/appletv`):** Speaks the Companion protocol on TCP 49153 (discovered
  via `_companion-link._tcp`, overridable by explicit port). Pairing uses HomeKit SRP-6a pair-setup
  with the 4-digit PIN shown on the TV and exchanges Ed25519 keys saved in `tvs.json`; each session
  runs X25519 pair-verify and ChaCha20-Poly1305 framing, then replaces the focused text field with
  one `_tiC` event carrying an RTI archive in a binary property list. Requires Apple TV **Settings >
  AirPlay and HomeKit > Allow Access** set to **Everyone on the Same Network** or **Everyone**.
- **Roku (`internal/tvremote/roku`):** Sends HTTP External Control Protocol (`POST /keypress/...`)
  requests on TCP 8060 with no pairing or encryption. Adding a Roku requires explicit consent
  (`-consent`), and Roku OS 14.1 and later require **Control by mobile apps** to be enabled.
- **Local network restriction:** `CheckHost` rejects non-local addresses at add time, and every
  connection enforces `netguard.ControlHome` regardless of DNS changes.
- **Errors and tests:** Errors name the TV, protocol, and required user action, with underlying
  errors in details. Unit tests run against fake servers (`androidtv/atvtest`, `appletv/atvtest`,
  and an `httptest` Roku stub).

## The admin PIN on Aurora

Aurora OS 5.1.5 provides regular sandboxed apps no biometric or OS authentication prompt (authd sits
outside the app sandbox, and neither unlock code nor fingerprint exposes a public API). The Aurora
app therefore uses an app-specific PIN enforced by OP-TEE wherever iPhone uses Face ID (D-94):

- **Two tokens (`src/platform/keystore_tee.cpp`):** The member key lives in the QCA-initialized
  token (`"CBB"`, PIN `0000`), so everyday sync and keyboard actions never ask for a PIN. Once
  initialized or in a group, an unresponsive TEE returns an error and retries rather than
  re-initializing the token (which would wipe the member key). The root or admin key lives in a
  second token in slot `"APP"`, initialized with the user's PIN and an SO PIN that is replaced with
  an unstored random value once the user's PIN succeeds (verified directly against the token rather
  than clearable app settings). Other apps cannot access either token.
- **Folder key (`KeyStore::folderKey`):** The member token also holds a secret key `cbb-folder`,
  never extractable; HMAC-SHA256 under it of a fixed label is the 32-byte key that wraps the
  engine folder's local key (`EngineConfig.folder_key`), so the folder's files alone open
  nothing. The file store of Sailfish OS and Aurora 4 gives no folder key: a key beside the
  folder would guard it no better than the folder's own permissions.
- **PIN rules and prompts (`src/pinrule.h`, `tests/pinrule_test.cpp`):** Required before generating
  or signing with the admin key (creating a group, adding devices, device admin actions, main-device
  settings, changing the main device). A new or changed PIN must be 6 to 64 digits and pass
  `pinrule.h` checks rejecting repeats, runs, doubled patterns, 5 or more identical digits, two
  simple segments, palindromes, counting pairs, 6- and 8-digit dates, year-suffix repeats, and 80
  common keypad PINs (existing pre-rule PINs of 4+ characters still unlock their token). The PIN
  dialog advises not to reuse the phone's unlock code. Once handed to OP-TEE, the app wipes its own
  bytes of the PIN (the rule is checked on a copy it wipes too) and clears the dialog's fields; the
  copies Qt Quick keeps of a field's text are out of its reach. The token stays logged in for 30
  seconds from last use (D-137) and logs out immediately when the app leaves the foreground. **Settings > Change the admin PIN** updates it after verifying the
  current PIN.
- **Wrong PIN lockout:** OP-TEE enforces 7 attempts. The dialog reports remaining tries from token
  flags and the app's counter (saying only that some tries were used if the local counter was lost).
  A seventh wrong PIN locks the admin token permanently; the phone remains in the group as a member,
  Settings reports the lockout, and restoring admin rights requires reinstalling and joining as a
  new device (or moving the main device with the recovery key).
- **Leaving and file-backed targets:** Leaving deletes the admin key if the token is logged in;
  otherwise the key stays unusable and is marked stale for replacement. Aurora OS 4 and Sailfish OS
  use `src/platform/keystore_file.cpp` (level `file`) and require no PIN; its keys are made and
  used through the engine's `host.new_device_key` and `host.sign_digest` on the app's engine for
  bug reports, which holds no group key.

## Collections and the order of the tiles

Users can reorder device tiles and organize devices into **collections** (D-72)—distinct from
"folder" (copied directory) and "group" (sync group):

- **Local only:** Stored by each device's member in `arrangement.json` inside the state directory;
  never sent to peers, hubs, forwarders, or relays. Paired watches display their phone's layout.
- **Single level:** A device belongs to at most one collection, and collections cannot nest.
- **This device:** Treated as an ordinary tile (first by default, movable or placeable in a
  collection).
- **Display only:** Controls tile order, collection summaries, watch sections, and remote-paste
  pickers.

`cbb_core::arrange` (`core/src/arrange.rs`, verified by `testdata/arrangement/vectors.json`) defines
the rules and the JSON:

```json
{"v": 1, "group": "<group tag>", "items": [
  {"device": "3f2a…"},
  {"collection": {"id": "c1", "name": "Office", "devices": ["9b01…", "77de…"]}},
  {"device": "a0c4…"}]}
```

Rules:

1. **View:** Stored items render in order. Unlisted device IDs and collections with no listed
   devices (except newly created empty ones) are skipped. Unplaced listed devices append to the top
   level in default order. This device always comes first on its own: the stored items leave it
   out, wherever an earlier version placed it, and an operation that names it fails.
2. **Prune:** Unlisted device IDs (and collections emptied by pruning) are dropped only when the
   complete device list is loaded.
3. **Group or version change:** A different group tag or format version starts empty.
4. **Limits:** At most 32 collections (`MAX_COLLECTIONS`). Collection names are trimmed to 1–64
   bytes (`MAX_NAME`) and need not be unique.
5. **Operations** (validated and applied atomically): `move` (an item before another item or to the
   end of its level; moving a device before a device inside a collection joins that collection;
   collections cannot nest), `into` (append device to collection), `out` (place device immediately
   after its collection), `new` (create collection with smallest free `cN` ID at its first device's
   position, or at the end if empty), `rename`, `ungroup` (replace collection with its devices in
   place), and `reset` (restore default device order while keeping collections, each positioned
   where its first device falls). Moving the last device out of a collection removes the collection.
6. **Default:** Nothing is written until the first user edit.

Platform interactions:

- **iPhone and iPad** (`Views/Arrange.swift`, `AppModel`): Start Arrange mode from **… > Arrange
  devices** or a tile's long-press **Arrange** action; end with **Done**. Tiles show dashed
  outlines, ignore open-on-tap, and drag to reorder or drop onto collections. Context menus and
  VoiceOver custom actions (**Move earlier**, **Move later**, **Move to start**, **Move to end**,
  **Take out of collection**) expose every operation without dragging. Collection tiles display up
  to 4 device icons, name, online count, and a danger indicator if a member is frozen; tapping opens
  the collection page. Groups with more than 12 devices show search and **Online** / **Needs
  attention** filters (flat results, Arrange disabled). **… > Back to the group's order** sends
  `reset`. Orbit keeps default group order.
- **Android** (`Arrange.kt`, `AppModel`): Same Arrange mode, started from **… > Arrange devices** or
  a tile's long-press menu and ended with **Done**. In Arrange mode, each tile also adds a `⋮`
  button reachable by keyboard or D-pad, and TalkBack exposes the same custom actions.
- **Mac app** (`Views/Arrange.swift`, `MacModel`): Same Arrange mode as iOS, with **Arrange
  devices** and **Back to the group's order** in the toolbar, right-click context menus, and
  `Option` with arrow keys, `Home`, or `End` moving the focused tile in Arrange mode.
- **Tray app** (`frontend/app.js`, `arrange.go`, `Desk.Arrange`): Uses no separate Arrange mode.
  Tiles are draggable at all times (`draggable="true"`), dropping a device onto a collection adds it
  to that collection, holding 600 ms without moving or right-clicking opens `#tile-menu` with every
  move/collection action, and `Alt` with arrow keys, `Home`, or `End` moves the focused tile.
  `Escape` closes the open detail pane or collection page. Search and filters appear with more than
  12 other devices. Orbit keeps default group order.
- **Aurora OS** (`qml/pages/DeviceItems.qml`, `ArrangePage.qml`, `CollectionPage.qml`,
  `App::arranged`): Long press without dragging opens `ArrangePage.qml` with all actions; long press
  plus drag lifts and reorders tiles directly with no Arrange mode (holding over the middle of a
  collection drops into it). The main page pull-down menu includes **New collection…** and **Back to
  the group's order**; collection pages put **Rename** and **Ungroup** in their pull-down menu.
- **Watches:** Phones send devices in the user's order with each device's `collection` name in
  `WatchState`. Apple Watch and Wear OS list uncollected devices under **Devices** followed by one
  section per collection; HarmonyOS watches render devices in exact tile order with inline
  collection headers. Watches do not modify the arrangement.

## What the member shows

Every app renders its device list from one answer (`devices.view` of the engine on phones, the
control socket on computers). The `view` operation returns:

```json
{
  "tiles": [{"device": {"...": "..."}}, {"collection": {"id": "c1", "name": "Office", "devices": []}}],
  "online": 1,
  "others": 3,
  "custom": true,
  "warnings": []
}
```

- `tiles`: Devices and collections in the user's order, including this device.
- `online` / `others`: Count of online peers and total other group members.
- `custom`: Whether a stored arrangement exists.
- `warnings`: Output of `cbb_core::why` (omitted when empty).

The `arrange` operation accepts one `Op` (`move`, `into`, `out`, `new`, `rename`, `ungroup`, or
`reset`), persists the change, and returns the updated `view` response (or returns an error without
modifying state). Devices removed from the group drop out automatically on the next `view` call. No
app computes or stores its own tile order.

## HarmonyOS

The app for HarmonyOS 5 and later (`apps/harmony`, native ArkTS/ArkUI without an Android
compatibility layer) talks to its group only through the engine inside the app ([api.md](api.md),
"The engine inside the app"). A Node-API native module (`libcbb_napi.so`,
`entry/src/main/cpp/napi_init.cpp`) wraps `cbb_engine_open`, `cbb_engine_call` and
`cbb_engine_close`, running calls on worker threads with Promises, and answers the engine's `sign`
with the HUKS key whose point it is given, its `transmit` with the YubiKey of `setCard`, and its
events and log lines on the main thread. The messages are protobuf.js's static code
(`entry/src/main/ets/api`, written by `apps/harmony/api/gen.sh`); `core/Engine.ets` sets each
request's version and ID and turns an error into a `Failure` with its code and details. Pairing,
joining, invitations, making the group and changing its main device run as the engine's processes
(`model/Pairing06.ets`, `model/Join.ets`, `model/Invite.ets`, `model/AppModel.ets`); the stateless
core stays for the keyboard's layouts, QR codes from the camera and the core's version. Its
protocol OS identifier is `harmonyos`. It provides all standard phone screens—Start, Home (tiles,
list, and wide-screen orbit), Device detail (without Quick actions), Open window, Join window,
Invitations, Recovery key, Change main device, Arrange and collections, Settings, Why it does not
sync, and Lab.

- **Keys (`cpp/keys.cpp`, `ets/core/Keys.ets`):** P-256 keys in HUKS inside the TEE (level
  `hardware`). The member key signs silently; the admin/root key requires User Authentication Kit
  (face, fingerprint, or PIN at ATL3) with a 30-second auth timeout (`tokenReuse = 25` s) so
  multi-signature operations prompt once. The key that wraps the engine folder's local key
  (`EngineConfig.folder_key`, `Keys.folderKey`) is 32 random bytes in `${filesDir}/folder-key`,
  sealed with AES-256-GCM by the HUKS key `cbb-folder` that never leaves the TEE; a file that is
  there but does not open is never replaced by a new key.
- **Clipboard and Share (`common/Clipboard.ets`, `common/Share.ets`, `shareextability/`,
  `model/ShareQueue.ets`):** Incoming copies write freely while in the foreground (secrets set
  `ShareOption.LOCALDEVICE` and clear on TTL if unchanged). Reading the clipboard uses the system
  `PasteButton` (the app does not request `ohos.permission.READ_PASTEBOARD`). Opening the app uses
  `pasteboard.on('update')` change counts to apply the opening rule (D-128); tapping `PasteButton`
  swaps the clipboard. **Share > CBB** (`ShareExtAbility`, `pages/ShareSheet.ets`) queues text,
  links, images, or files up to 50 MiB in `${filesDir}/share-queue/` (`ShareQueue.ets`, each item's
  `item.json` written last), as the iPhone's Share extension does; the app sends the queue the next
  time its engine starts, and the sheet says so. A text waits on the sheet for **Send** or **Send as
  a secret**; the app's shortcut **Send as a secret** (`shortcuts_config.json`, action `secret`)
  swaps the clipboard as the paste button does, its text going as a secret. A copy whose share
  option is not cross-device goes as a secret. Single received images go to the pasteboard; other files wait for saving via
  `DocumentViewPicker`.
- **QR codes (`common/Scan.ets`, `components/QrView.ets`):** Scan Kit reads pairing windows,
  invitations, and recovery sheets. `QrView.ets` renders QR codes from core modules for **Add a
  device**, **Send an invitation**, and the recovery sheet.
- **Remote paste (`pages/Paste.ets`):** Admin phones send pasted or typed text (with optional Enter
  and secret flag) and up to 20 picked files (`DocumentViewPicker`) as the command `paste`.
- **Over the internet and blind relay (`pages/Relay.ets`, `model/AppModel.ets`):** Uses the Rust
  member's user-space tunnel and blind relay. The main device configures the relay (`away.relays`)
  and renews 30-day server credentials inside periodic `AppModel.duties()` (1 minute after start,
  then every 6 hours).
- **Attestations (`model/AppModel.ets`, `model/Member.ets`):** Inside `AppModel.duties()`, the main
  device fetches `keys.json` and `attest-status.json` from `https://cbb.tools/attest/` at most once
  every 24 hours and hands them to the engine (`host.attest_status`, `host.attest_verify`) whenever
  peer attestations are pending ([protocol.md](protocol.md), section 17).
- **YubiKey (`common/YubiKey.ets`):** Connects the engine's card steps to NFC reader mode
  (`ohos.permission.NFC_TAG`, IsoDep, transport `apdu`) and USB-C CCID devices (`usbManager`,
  `setCard` bulk flag, transport `ccid_bulk`) for sealing on `Recovery.ets` and opening on
  `ChangeRoot.ets`.
- **Outside the app (`widget/`, `insightintents/`, `model/Live.ets`):** Form Kit home-screen widget
  **Sync clipboard** (`SyncCard.ets`: sync button plus sync-toggle/online-count row), app-icon
  long-press shortcut, Intents Kit (`SyncClipboard` and `ToggleSync`), and Live View (`Live.ets`:
  adding a device, over the internet, and quick-sync result; requires Huawei Live View approval).
  The app's ability is exported, so it turns sync off or on only for a tap that carries the random
  token kept with the widget's state (`common/Widgets.ets`); a sync from anywhere sends only to
  the user's own group, after the system lets the app read the pasteboard.
- **Bluetooth LE keyboard (`model/Keyboard.ets`, `pages/Keyboard.ets`):** Serves HID over GATT via
  `@kit.ConnectivityKit` (`ble` GATT server and advertising) using core report maps and reports,
  typing the clipboard on `PasteButton` tap. Omits the report-mode LED output characteristic (`2a4d`
  ref `0002`) because HarmonyOS indexes characteristics by UUID alone, while keeping `BOOT_OUTPUT`
  (`2a32`).
- **Background (`entryability/EntryAbility.ets`, `module.json5`):** Requests a
  `MULTI_DEVICE_CONNECTION` continuous task while the member runs, falling back to
  `requestSuspendDelay` if unavailable.
- **Notifications and errors (`model/Events.ets`, `core/Errors.ets`, `model/Bugs.ets`):** Posts
  local notifications for 4 event kinds (devices joined/removed, admin changes, freezes/unfreezes,
  main-device changes) plus received files. Seven taps on version in Settings reveal **Show error
  details**. The engine restarts a broken member by itself; its `engine_bug` event shows the
  failure, the app files it with `engine.bug_report`, in release builds offers to send the
  report, and posts what `host.bug.outbox` hands out ([api.md](api.md), "Bug reports").
- **Building and checking:** The Rust core builds with OpenHarmony's free native SDK
  (`ffi/ohos-sdk.sh`, `apps/harmony/build.sh`). `apps/harmony/check.sh` runs OpenHarmony's ArkTS
  compiler and linter without a Huawei developer account, and `apps/harmony/nodetest/run.sh` runs
  the Hypium and watch logic tests under Node.js, with protobuf.js for the generated messages. Building and signing the `.hap` package requires
  DevEco Studio or HarmonyOS CLI tools and a Huawei developer account.

### HarmonyOS watches

The watch module (`apps/harmony/wearable`, HarmonyOS 5 and later) communicates with the paired
HarmonyOS phone over Wear Engine (`model/Watch.ets` on phone, `model/Link.ets` on watch, sharing
byte-identical `common/WatchState.ets`, `common/Wear.ets`, `core/Errors.ets`, and `core/Text.ets`,
verified by `apps/harmony/check.sh`).

- **State and switches:** The phone scans for a connected watch every 30 seconds (`LOOK_MS = 30000`),
  diffs state every 2 seconds, and sends `WatchState` (never the clipboard). Because Wear Engine
  messages cap near 1 KB (`MAX_MESSAGE = 1000`), `WatchState.fit()` drops events first and then
  trailing devices, recording the omitted count in `more`. The watch sends `sync` and `away`
  toggles, caches the latest state in preferences, and displays devices in the phone's tile order
  with inline collection headers.
- **Wear Engine setup:** Requires Wear Engine approval from Huawei, the AppGallery Connect client ID
  in `module.json5`, and the signing certificate fingerprint in `WatchState.FINGERPRINT`.
- **Admin key:** `wearable/.../model/AdminKey.ets`, `model/Link.ets`, and `model/Watch.ets`
  implement HUKS screen-lock-gated P-256 key creation, and the root phone writes the watch's record
  with `devices.add_watch`. As on Wear OS, wrist signing, which the Apple Watch app has (D-140),
  is not built here yet (`WatchState.signs = false`; see [Roadmap](roadmap.md)): the phone answers
  an action with "later".

## Releasing the Android app

Each release publishes `cbb-X.Y.Z.apk` (`full` flavor), `cbb-fdroid-X.Y.Z.apk` (`fdroid` flavor),
and `cbb-wear-X.Y.Z.apk` (Wear OS), signed with the project's release key
([android.md](maintainers/android.md#android-signing-key)), and builds the store bundles
as workflow artifacts: `cbb-play-X.Y.Z.aab` and `cbb-wear-play-X.Y.Z.aab` for Google Play,
`cbb-rustore-android-X.Y.Z.aab` for RuStore. The phone app carries the core for the four
processors Android 10 runs on (`arm64-v8a`, `armeabi-v7a`, `x86`, `x86_64`); `abiFilters` keeps
out the folders of other processors that libraries such as JNA bring, so no store offers the app
to a phone it cannot start on, and `apps/android/abis.sh` checks every APK and bundle for it.

### Shrinking

R8 shrinks the release builds of the phone and watch apps (`isMinifyEnabled`), and nothing else:
`proguard-rules.pro` in each app turns off renaming (`-dontobfuscate`) and rewriting
(`-dontoptimize`), so a stack trace in a bug report or in Google Play's reports reads as it is,
with no mapping file to keep. What goes is the libraries' code the apps never call. The rules keep
the apps' own code and the API's messages whole (the instrumented tests reach into them), and
JNA's classes, the kit's `Library` interface, its callbacks and its structures' fields, which JNA
finds by reflection and from native code. A debug build shrinks too with `-Pcbb.shrink`, which the
emulator's instrumented tests and the bench's phone suite use, so they run on the code a release
ships. That build also reads `proguard-tests.pro`, which keeps Kotlin, the coroutines and AndroidX
whole: the test APK carries no copy of a library the app has and calls the app's, so R8 must not
take out what only the tests call. F-Droid builds the shrunk release from the same rules and gets the same APK.

### Updates

The `full` APK installed directly from a GitHub release updates itself (`ApkUpdate.kt`):
**Settings > About > Updates** checks manually, and **Update automatically** (off by default) checks
once a day on foreground launch.

- **Verification:** Fetches `keys.json` and `stable.json` from
  `https://raw.githubusercontent.com/HunterEwok/cbb/channel/`, and `release.json` and
  `cbb-X.Y.Z.apk` from `https://github.com/HunterEwok/cbb/releases/download/v<ver>/`, falling back
  to `https://dl.cbb.tools`, sending no version, device, or group data. Verifies signatures using
  the same rules as `cbb update` ([protocol.md](protocol.md), section 16).
- **Installation:** Confirms the APK matches `release.json` size and SHA-256, has package
  `tools.cbb`, carries a higher `longVersionCode`, and shares this app's signing certificate before
  committing to `PackageInstaller` with `USER_ACTION_NOT_REQUIRED` (Android 12 and later). Android
  prompts once to allow **Install unknown apps** for the first self-update.
- **When hidden:** Copies installed by an app store (Google Play, F-Droid, Amazon, Samsung, Huawei,
  Aurora), the `play` and `fdroid` flavors (`BuildConfig.STORE` names the store that updates them),
  and builds without pinned release roots hide the Updates section.

### F-Droid

`apps/android/app/build.gradle.kts` defines three Gradle flavors from one source tree:

- **`full` (`cbb-X.Y.Z.apk`):** Includes `play-services-wearable` (`src/full/kotlin/tools/cbb/WatchLink.kt`)
  for Wear OS, `firebase-messaging` (`src/full/kotlin/tools/cbb/PushPlatform.kt`) for FCM sealed
  push, and self-update (`BuildConfig.STORE` empty, with installer permissions in
  `src/full/AndroidManifest.xml`).
- **`play` (`cbb-play-X.Y.Z.aab`, for Google Play):** The full build's code (`src/full/kotlin`) and
  services (`src/play/AndroidManifest.xml`) without self-update or installer permissions, which
  Google Play forbids (`BuildConfig.STORE = "com.android.vending"`). Google Play signs it with its
  own key ([Maintaining: Google Play](maintainers/play.md#google-play)).
- **`fdroid` (`cbb-fdroid-X.Y.Z.apk`):** Contains no Google Play services or Firebase dependencies.
  Uses a no-op `WatchLink` (`src/fdroid/.../WatchLink.kt`), UnifiedPush
  (`org.unifiedpush.android:connector` in `src/fdroid/.../PushPlatform.kt`) for sealed push, and
  `BuildConfig.STORE = "org.fdroid.fdroid"` with no installer permissions. RuStore takes its
  bundle, `cbb-rustore-android-X.Y.Z.aab`, which RuStore signs with its own app signing key
  ([Maintaining: RuStore](maintainers/rustore.md#rustore)).

All three share application ID `tools.cbb`. `full` and `fdroid` share the release signing key, so
users can switch between them in place while keeping group state and settings; `play` has Google
Play's key, so moving to or from it means installing again. To support F-Droid reproducible builds
(`packaging/fdroid/tools.cbb.yml`), the build fixes:

- Version metadata in `apps/android/version.properties` (kept in sync with `CHANGELOG.md` by
  `tools/repocheck`).
- Exact NDK (`cbb.ndk`) and Rust toolchain (`cbb.rust`) in `apps/android/gradle.properties`, with
  remapped checkout and Cargo paths in `ffi/bind.sh`.
- Disabled APK metadata blocks (`dependenciesInfo { includeInApk = false }`,
  `vcsInfo.include = false`).

CI's `fdroid` job runs `packaging/fdroid/reproduce.sh` to build the `fdroid` APK twice (the second
from a clean copy without `.git`, different directory, timezone, and umask) and verifies byte-for-byte
equality; the `android` job verifies no Google Play services enter `fdroid` and no installer
permission enters `play`. Fastlane store
metadata and icon live in `apps/android/app/fastlane/metadata/android` (`en-US` and `ru-RU`).

## Languages

- Every user-facing string comes from platform localization catalogs generated from a single source,
  `apps/l10n/<language>.json`, by `go run ./tools/strings` (`tools/strings/catalog/catalog.go`):
  - Apple String Catalogs (`*.xcstrings`) for iOS, ShareExtension, NotificationService, Watch,
    Widgets, InfoPlist, and macOS.
  - Android XML (`apps/android/app/src/main/res/values*/strings.xml` and `apps/android/wear/...`).
  - Qt translation files (`apps/silica/translations/cbb-<language>.ts`).
  - HarmonyOS resources (`apps/harmony/{entry,wearable}/src/main/resources/*/element/string.json`).
  - Tray app JSON (`apps/desktop/frontend/l10n/<language>.json`).
- `apps/l10n/en.json` defines each string ID, its `"in"` targets, optional `"en"` override, and
  `"translate": false` for untranslated names. `tools/repocheck` verifies that generated files match
  the source, no translations are missing, and format directives (`%@`, `%s`, `%1$s`, `%1`) match
  the English text.
- Eight supported languages: English (source), Chinese (Simplified), Spanish, Russian, Arabic,
  Swahili, Hebrew, and Hindi. Arabic and Hebrew render right-to-left across all apps (including the
  tray app). Layouts avoid fixed text widths and use leading/trailing alignment.
- Language defaults to the system language with an in-app override in Settings (and always on Start
  on iOS and Android).

### Words in the apps

App copy follows each platform's own conventions (Apple Human Interface Guidelines, Material Design
Writing guidelines, Microsoft Writing Style Guide, and platform-published translations): action
labels use verbs matching dialog titles, sentences stay short and plain without slang, and hardware
actions follow platform sheets (plug in over USB-C, hold to the phone for NFC, touch when blinking).

`go run ./tools/strings -lint` enforces wording in CI (D-133):

- **Termbase (`apps/l10n/terms.json`):** Defines each concept's required term (`use`), detection
  regex (`find`), disallowed variants (`avoid`), and valid exceptions (`except`). When English names
  a concept, every language with a `find` pattern must use its corresponding term.
- **Vale (`tools/strings/lint.go`, `tools/strings/vale/vale.ini`):** Runs a pinned Vale version
  directly through `go run` against generated per-language term rules
  (`tools/strings/vale/styles/<language>/Terms.yml`) and shared formatting rules
  (`tools/strings/vale/styles/Cbb`: ellipsis character, language quotes, single spaces).
- **One English text, one translation:** Strings that share the same English text apart from
  platform placeholders must share the same translation in each language unless given a distinct
  bracketed ID whose translation actually differs in at least one language.

## Themes

- **Eleven themes** defined in `apps/design/tokens.json`: **Chalkboard** (`board`, default—matching
  the website), **Blueprint**, **Precise**, **Glass**, **Soft**, **Swiss**, **Hardware**,
  **Art Deco**, **Liquid Glass**, **Terminal**, and **Retro**.
- Each theme specifies style tokens (display/body/mono fonts, corner radii for buttons/cards/tiles/chips,
  stroke width, material [`flat`, `glass`, `liquid`, `metal`], optional surface grid, dashed
  inactive lines, uppercase small labels) plus separate `dark` and `light` palettes. Appearance
  follows **System**, **Dark**, or **Light**.
- `tokens.json` sets `"default": "board"`; `go run ./tools/tokens` places the default theme first in
  all generated files.
- Themes style only app surfaces, borders, typography, and accent; native system controls (switches,
  sheets, dialogs, biometric prompts) retain the platform look.
- **Glass** and **Liquid Glass** use Liquid Glass on iOS 26 and macOS 26; Android renders glass
  surfaces with palette opacity and a hairline border.
- Android 12 and later add **Material You** (dynamic wallpaper colors using **Precise** geometry).
  Aurora OS follows the system ambience.
- Watch apps and Live Activities / Live Views use the dark palette only.
- `go run ./tools/tokens -check` fails if any palette falls below 4.5:1 WCAG AA contrast for text,
  dim text, danger text, or accent text on background or surface.

## Layout of the repository

- `apps/ios/` — iPhone, iPad, Apple Watch, Widgets, ShareExtension, and NotificationService
  (SwiftUI). `project.yml` generates `CBB.xcodeproj` via XcodeGen (not committed).
  `apps/ios/CBBKit/` wraps the Rust core; its tests run on Linux as well.
  `project.yml` declares `_cbb._tcp`, which the core searches for through Bonjour, in
  `NSBonjourServices`, with `NSLocalNetworkUsageDescription`.
- `apps/android/` — Gradle project (Kotlin, Compose) containing `kit` (JVM protocol/FFI wrapper),
  `shared` (tokens, glyphs, `WatchState`), `app` (`full` and `fdroid` flavors, phone/tablet/TV), and
  `wear` (Wear OS). Reproducible F-Droid recipe lives in `packaging/fdroid/`.
- `apps/silica/` — Aurora OS 5, Aurora OS 4, and Sailfish OS app (Qt 5.6, Silica QML, C++ over
  `ffi/`), with platform-specific keystore and shell layers in `src/platform/` and per-target RPM
  specs in `packaging/`.
- `apps/harmony/` — HarmonyOS 5 and later phone/tablet app (`entry/`) and watch module
  (`wearable/`) in ArkTS/ArkUI over a Node-API C++ wrapper (`entry/src/main/cpp/`), with
  account-free ArkTS checking (`check.sh`) and Node.js logic tests (`nodetest/`).
- `apps/macos/` — macOS menu bar and desktop app (SwiftUI), generated from `project.yml` via
  XcodeGen.
- `apps/desktop/` — Linux and Windows tray app (Go, Wails 3, plain HTML/CSS/JS frontend), a
  standalone Go module.
- `apps/design/` — Shared design tokens (`tokens.json`) and master icons (`icon/light.png`,
  `icon/dark.png`, `icon/aurora.svg`, `icon/tray/*.svg`):
  - `go run ./tools/tokens` generates `apps/ios/CBB/Theme/Tokens.swift` (shared with macOS),
    `apps/android/shared/src/main/kotlin/tools/cbb/Tokens.kt`, `apps/desktop/frontend/tokens.js`,
    and HarmonyOS default-theme color resources
    (`apps/harmony/entry/src/main/resources/{base,dark}/element/color.json` and
    `apps/harmony/wearable/src/main/resources/base/element/color.json`).
  - `go run ./tools/icon` generates launcher icons for iOS (light and dark), Apple Watch, macOS,
    Android adaptive foreground, and HarmonyOS (app, phone, watch); menu bar template SVGs for macOS
    and symbolic SVGs, white/black PNGs, and white/black ICOs in `apps/desktop/trayicon/`; and the
    ZX Spectrum Next logo.
- **YubiKey recovery integration (`host.card`, D-127; [protocol.md](protocol.md), section 9, "The
  recovery key on a YubiKey"):** The Rust core speaks PIV (`seal` and `open` via `RecoveryCard` or
  native bindings), placing the sealed recovery secret in the first unused retired slot (95 down to
  82) without altering the card's management key (requires firmware 5.3 or later). Each platform
  supplies only the card transport:
  - **Android (`YubiKey.kt`: `YubiKeys`, `YubiKeyNfc`, `YubiKeyUsb`):** Activity NFC reader mode
    (`apdu`) and USB-C CCID via `UsbManager` (`ccid_bulk`), listening to both simultaneously.
  - **HarmonyOS (`common/YubiKey.ets`):** NFC IsoDep (`apdu`) and USB-C `usbManager` (`ccid_bulk`),
    listening to both simultaneously.
  - **iPhone and iPad (`App/YubiKeyNfc.swift`, `App/YubiKeyUsb.swift`):** Core NFC sheet (requires
    the NFC entitlement from the Apple developer account; `CBB_NFC=1` in `device.sh`) and
    CryptoTokenKit (`TKSmartCardSlotManager`) for USB-C. Note that `ChangeRootView.swift` currently
    gates **Use a YubiKey instead** on `YubiKeyNfc.available`.
  - **Aurora OS (`PivThread` in `src/app.cpp`):** USB-C only through the system `pcscd` socket
    (transport `pcsc`).
- Shared user-facing terminology lives in [the glossary](reference/glossary.md) and
  `apps/l10n/terms.json`; the wire protocol is specified in [protocol.md](protocol.md).
