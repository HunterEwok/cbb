<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# App specification

For developers building and maintaining the Connect Beyond Borders apps (iPhone and iPad, Android,
Android TV, Aurora OS and Sailfish OS, HarmonyOS, Apple Watch, Wear OS, HarmonyOS watches, macOS,
and the Linux and Windows apps). For end-user instructions, see [The apps](guide/apps.md). For
system architecture and the core ABI, see [Design](design.md) and
[The core's entry point](core-api.md). For real-device test coverage, see
[Platform parity](parity.md#on-real-devices). For planned work, see [What is planned](planned.md).

## Principles

- **Only what is needed.** Create or join a group, pair devices, share the clipboard, inspect
  devices, and manage group roles and rules. No clipboard history, accounts, cloud storage, or
  telemetry.
- **Minimal interaction.** Everyday syncing runs automatically where the operating system allows it,
  and otherwise takes one tap or gesture (home-screen widgets, Shortcuts, Share sheets, Quick
  Settings, or Control Center). Adding a device uses a QR scan, or eight digits when no
  camera is available.
- **Shared visual system.** Twelve themes defined once in `apps/design/tokens.json` (default:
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
     Settings button and the language menu on Start. Aurora OS (`StartView.qml`) has **Settings**
     in the pull-down menu of its one main page, with the language inside (`SettingsPage.qml`). HarmonyOS
     (`StartView.ets`) places the language inside **Settings**.
   - **Create a group:** Runs the engine's `create_group` process ([api.md](api.md),
     "Processes") with a new key in hardware security storage for the keys of the group owner
     ([The owner of a group](bus-owner.md#on-a-phone)); Aurora OS 4 and Sailfish OS keep their keys in
     a file and say that they cannot make a group. The app displays the recovery
     key screen once (**Write on a sheet** and **Write to YubiKey**), and the group is made as the
     person leaves it: **Leave without saving** asks first, and Home then reminds of it. After an
     error the screen stays with the message, and the same button tries again. When CBB stopped before the group was
     made, the screen closes and Start says to destroy that recovery key. The iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS take the steps
     from [the shared screens](screens.md) (`CreateView`, `CreatePage.qml`). The
     phone goes **Home** then, where **+** (**Add a device**, on iOS in the accent color, pulsing
     until its first press while the app stays open, as on the Mac) adds the next device. Because the recovery key is part of the group ID,
     nothing replaces or removes it afterward; losing it prevents changing the main device, so
     recovery requires creating a new group.
   - **Restore a group** (iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS, small under the ways in): the recovery key
     brings the group back on a device in no group, without joining first ("Changing the main
     device").
   - **Join a group** ([Joining a group](bus-joining.md)): opens the camera for the QR code that
     **Add a device** shows on the group's main device. **Show QR Code** shows this phone's own QR code and
     eight digits instead, and a device without a camera starts with them. The screen then waits until the
     person at the main device has answered. **Show new digits** shows other digits, after wrong ones too;
     the app never does it by itself. A field takes the pasted line of a QR code (`cbb://pair?...`).
   - **Join with an invitation:** For joining from another network through the group's server
     ([Joining a group](bus-joining.md#from-another-network)). The user scans the invitation QR code, pastes its
     text, or opens an invitation file (up to 4096 bytes). A confirmation screen warns to join only
     requested invitations (invitations disclose no group, server, or expiry before joining) and offers **Join** or **Decline** (declining sends
     nothing). While joining, the phone shows its key fingerprint, which the user reads to whoever invited them. When it does
     not come about, the app says why: the invitation is over, late or used, the person said no, or the server does not
     answer ([Errors](reference/errors.md#joining-from-another-network)).
   - **A group of CBB 0.6:** At the first start the engine erases its folder unread and the app the
     keys and files it kept for that group (`Membership`, `LiveGroup.eraseOldGroup`), without a
     question; the app's settings stay, and it opens on **Start**.
   - **Group state:** The device list, main-device role, and admin roles come from the engine
     ([The app API](api.md), "The app's state"). Joining phones join as ordinary members and offer
     no admin key. No screen admits a device as an admin as it joins, and an invitation names no
     kind of device, so any device joins by it. An admin holds no separate key: the main
     device sets and takes back the admin mark in the group's settings with its own confirmation
     alone. An iPhone, Android, or HarmonyOS app that finds an admin key from an earlier version
     deletes it when it opens the group.

2. **Home.** Displays the online device count, two header switches, any notices or alerts, the last
   received copy, and the group's devices as tiles or a list:
   - **Sync** (house icon): Tap toggles sync on this device; long press pauses sync for 15 minutes,
     1 hour, 8 hours, or until turned on again. When sync is off, the local clipboard stays private
     both ways. Sync mode is persisted in `mode`, and timed pause or mute expiries in `mute.json`
     ([design.md](design.md), "Sync on and off").
   - **Internet** (globe icon): Toggles syncing over the internet. Turning it on asks for consent
     the first time only (the Apple apps keep the yes in `InternetConsented`), and a device that joined has it on already; while **Sync** is off, **Internet** waits in a disabled state and
     keeps its position.
   - On the iPhone and iPad, the reference ([The reference apps](#the-reference-apps)), the two
     are round buttons beside the count, a globe and a power symbol, and the connection symbol stands
     at the bottom of Home; the other phone apps follow them.
   - **Opening-app sync rule:** Home has no manual Send button. On launch or return from the
     background (ignoring system sheets or screen rotation), the app sends the clipboard if it
     changed since the app last saw it, or fetches the group's current copy if not, without
     swapping; in the mode send it fetches nothing, in the mode receive it sends nothing. While the app stays in the foreground, incoming copies write to the clipboard
     automatically; in the background, no phone app writes to the clipboard (including Android,
     `LiveGroup.kt`).
   - **Last received copy:** A compact bar below notices shows the latest received copy, its sender,
     and a **Copy** button. Secrets hide their text and clear when their lifetime expires.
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
       **Share > Connect Beyond Borders** (`ShareViewController.swift`) accepts text and links,
       stores them in `ShareQueue` inside the `group.tools.cbb` app group,
       and sends them on the next foreground launch; images and files ask for their device there
       ([Files](#files-on-phones-and-tablets)). For a text or a link it offers **Send** and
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
   - **Adding devices and the recovery key hint:** On the main device, **+** opens
     **Add a device** and its menu offers **Send an invitation**. Home there shows a dismissible
     **Lost a phone?** card once: only the recovery key moves the group to another device.
   - **Group stops:** Conditions that halt sync (the group
     stopped, unreadable newer records) appear in [Why it does not sync](#why-it-does-not-sync).
   - **Muting a device** ([design.md](design.md), "Muting a device"): On every phone, an admin or not, a device's
     page offers **Mute** (15 minutes, 1 hour, 8 hours, or **Until it is unmuted**) or **Unmute**,
     whichever the engine lists for it now (`Device.actions`), never both. Both ask for the face, the
     fingerprint, the passcode or the PIN first. A muted device keeps its copies local, and its Home
     displays a banner until it is unmuted; on the iPhone, iPad, Mac, HarmonyOS and in the tray app the banner has **Unmute**. The iPhone and iPad offer the reference's times
     (**For an hour**, **For 8 hours**, **Until tomorrow**, **Until I turn it back on**) and a
     greyed mute with its reason while the device is offline.
   - **Muting from the tile:** Each device tile includes a corner button (at the trailing end of the
     row, so on the left in Arabic and Hebrew) with a 28 pt/dp visual icon inside a 44 pt/dp touch
     target, while the rest of the tile opens the device card. On the tile of another device that this
     one may mute or unmute now it does that for the group. On the iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS this
     device's own tile has none: its sync is the switch at the top of Home. On the tray app this
     device's tile toggles its own sync switch. When muted, the button fills with the danger color and the
     tile border becomes dashed. The UI updates optimistically and reverts with an error only if the
     command fails.
   - **Images and files** ([design.md](design.md), "Images and files"): Copies up to 100 MiB sync to
     phones (larger copies stay on computers). Images are deduplicated by hash; iOS sends PNG, JPEG,
     or GIF (converting other formats such as HEIC to JPEG, or PNG when alpha is present). Received
     images enter the clipboard automatically while the app is open (through `FileProvider` on
     Android). Received files save once when the app is open:
     - **iPhone, iPad, Android, HarmonyOS and Aurora OS:** they wait in CBB until the person saves, shares or deletes them
       ([Files](#files-on-phones-and-tablets)). On iOS a fetched clipboard image goes to **Photos**
       (write-only `NSPhotoLibraryAddUsageDescription`); on HarmonyOS it goes to the pasteboard.
       On Aurora OS the images and files of a copy for the whole group go to `Pictures/CBB` (one image, which is in the
       clipboard too), `Videos/CBB` (one video) or `Downloads/CBB/<timestamp>` at once.

3. **Add a device** ([Joining a group](bus-joining.md)). On the main device; on iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS on an
   [admin](bus-joining.md#an-admin-carries-the-code) too, which elsewhere does it with `cbb pair` alone. Opens the camera for the
   QR code of the new device, beside a field for its eight digits. **Show QR Code** shows this phone's code instead, for a new device with a
   camera. The app then asks **Add <name>?**, and the owner key opens after the person's yes. Wrong digits and a code
   of another kind say so, and the camera or the field stays. An iPhone, iPad or Mac on which the app may not use the camera
   counts as one without a camera. One screen does both ends: on iOS, the Mac, Android, HarmonyOS and Aurora OS
   [the shared logic](screens.md) leads it and `JoiningView` (`JoiningPage.qml`) draws it, with the invitations. Another code
   replaces the joining before it (`ProcessOpen.replaces`), and leaving the screen ends it.
   - **On an admin** the screen has the camera and the field alone, and says that the code goes to the main device and is
     confirmed there. The code goes to the engine only once the person confirmed it with their face, finger or
     passcode; an iPhone without a passcode sends none and says to turn one on. The screen then says where the code is: the main
     device is out of reach, looks for the new device, or asks there. Leaving the screen calls nothing back.
   - **A device that an admin forwarded** is the notice `asks_to_join` on the main device. **Answer** opens the
     same screen with **Forwarded by** and the admin's name over the buttons, what the device says it is, and **Add** and
     **Don't add**. Leaving it is no answer.
   - **The paired watch** shows a code of its own. **Add a device** on the iPhone takes it, or its eight digits, in the
     same sheet, and asks nothing more than the owner key ([Apple Watch](#apple-watch)).
   The window's page, the joining page and an invitation's QR code are kept out of screenshots,
   screen recordings and the recent apps' preview, as the recovery sheet is: `FLAG_SECURE` on
   Android, the window's privacy mode on HarmonyOS (`common/Private.ets`). iOS lets no app refuse
   a screenshot, so there those pages and the recovery sheet only go blank in the app switcher
   (`Shielded.swift`); Aurora OS shows the app's cover there, never a page, and has no way to
   refuse a screenshot either.
   The iPhone, Mac, Android, HarmonyOS and Aurora OS apps open `cbb://` links: an invitation (`cbb://join#...`) opens the screen
   that accepts it, a window's link (`cbb://pair?...`) the join screen, which dials it, and a
   joining device's code (`cbb://joiner?...`) **Add a device**, which asks about it
   (`AppModel.open`, `MacModel.open` on the Mac and `AppModel.linked` on HarmonyOS, `App::linked` on Aurora OS). A link that starts the app waits until
   the group runs, since what it does depends on the group. A link only brings the Aurora app that runs already to the front: its
   sandbox hands it none, so the code goes in by the camera or as text. The link of a server (`cbb://server?...`) opens **Server**,
   which asks on the main device; out of a group the app says where to open it.

4. **Devices** (tiles on Home and each device's detail card). Each tile shows the device glyph
   (laptop, computer, phone, tablet, TV, board, server, router, game console, watch, retro computer,
   or other; SF Symbols on Apple platforms, `FormGlyph` on Android), an online status dot, name, OS,
   and role/status marks (**This device**, **main device**, **admin**). A device this one reaches now, on the
   local network or over the internet, is online. Tapping a tile opens its detail card:
   - **Header and details:** Icon, name, online/offline status, badges (**main device**, **admin**,
     **This device**), a line of OS, CBB version and where its keys
     are (in a file, in hardware, in proven hardware), and a **More**
     section listing device type, MAC address, role, copy flags, standing, and device ID.
   - **Controls**, each shown only while the engine lists it for the device (`Device.actions`):
     On the iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS [the shared logic](screens.md) leads the card and `DeviceCard` draws it: a button
     that cannot be pressed now is grey with its reason, and an action that waits for the device has **Cancel**.
     - **Sync switch** (house): Turns sync on or off on a connected computer by signing a `mode`
       command ([protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 15). The cards on phones have none: muting is
       the one way it keeps a device's copies apart, as on the Mac.
     - **Mute / Unmute:** Signs a `mute` command.
     - **Paste on it…** ([design.md](design.md), "Remote paste"): Sends text as a paste (the
       computer types it where the paste does not go in; there is no typing switch), with optional
       Enter and secret flag, or picked images/files to a computer or small
       device by signing a `paste` command. On iOS `PasteView.swift` and on Android `PasteForm.kt` (`PasteForm.ets` on HarmonyOS, which asks for it with the system's paste button, `PastePage.qml` on Aurora OS) take the clipboard
       when the text field is left empty and offer the system's pickers of photos and files; the sheet stays
       until the computer took the paste, and says why it did not.
     - **Quick actions** ([protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 15): Lists the preset
       and user-defined actions enabled on an online computer; reboot and shutdown ask for a second
       confirmation. **Turn all off** signs `actions-off`.
     - **Overflow menu (`…`):** **Make it an admin** or **Remove admin rights** (main device
       only), and **Remove** (main device only; asks once, then requires biometric, passcode, or PIN confirmation). Moving
       the main-device role uses the recovery key rather than device removal. On the iPhone,
       iPad, Android, HarmonyOS and Aurora OS these are buttons on the card ([The reference apps](#the-reference-apps)).
   - **Every other device:** Displays device information without these actions and states that only the
     main device can add or remove devices.

5. **Settings.** Organized into basic settings first and an **Advanced settings** switch for
   less common controls:
   - **Basic settings:** Appearance (**System**, **Dark**, **Light**) icons, language selector, and
     the **12 themes** (iOS and Android; Aurora OS follows system ambience and omits the theme
     selector), **Notifications**, **Apple Watch** / **Wear OS watch** (on main device when
     applicable), **Move the group to this device** (other devices; among the advanced settings on iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS;
     the recovery key itself is shown only once, when the group is made), **Advanced settings**, **Admin PIN** (Aurora OS 5; see
     [The admin PIN on Aurora](#the-admin-pin-on-aurora)), **Leave the group**, and **About**.
     Tapping the version row 7 times reveals **Show error details**, which prints the underlying
     error under each user-facing message (enabled by default in debug builds; overridden by launch
     argument `-ShowErrorDetails` on iOS, debug-only intent extra `ShowErrorDetails` on Android, and
     `CBB_ERROR_DETAILS` on Aurora OS).
   - **iPhone and iPad:** the main page's **Notifications** shows **Turn on notifications** only
     while iOS does not let the app notify: the first press asks iOS, a later one opens the app's
     page in iOS's settings, where notifications also turn off. **Advanced settings** has the event
     switches (**Notify me when**), the group's settings, **Move the group to this device** (on the
     Mac **Move the group to this device**, also among the advanced ones). Why it does not sync
     is on Home ([The reference apps](#the-reference-apps)).
   - **Advanced settings:** [Why it does not sync](#why-it-does-not-sync), **Group** (on the main device alone: **Copy lifetime**, **Secret lifetime** and
     **Require attestation**; on iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS also **Add without asking**, which lets the devices of an
     admin in after one question about that admin, and is off where the owner key is in the chip), and **Lab** (Android, Aurora OS, HarmonyOS). Brief inline tips explain complex
     settings until dismissed (`TipKit` on iOS).
   - **Over the internet:** The globe on Home is the one switch; turning it on asks for consent,
     and Home says where it stands. The devices meet at [the server of the group](bus-group.md#the-server-of-the-group).
     On the iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS **Server** shows it, and on the main device changes it by the link or the QR code
     that the server printed (`ServerForm`); elsewhere `cbb global server` does.
   - **Copy of the group** (iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS, among the advanced settings of the main device): which devices
     [keep a copy](bus-owner.md#the-copy-of-the-group), from which the recovery key brings the group back
     (`CopiesForm`).
   - **Remote invitations:** On the main phone, **+ > Send an invitation** (or the pull-down menu on
     Aurora OS) creates a 1-hour invitation for one device through the group's server
     ([Joining a group](bus-joining.md#from-another-network)), displays its QR code, and shares `cbb.cbbinvite`
     (or copies the invitation text on HarmonyOS and Aurora OS). With a server of the group's own it says that the secret path is in the invitation too. When a device
     comes, the app shows its name, its kind and its fingerprint and asks **Admit …?** before
     signing admission. The question stays until the user answers or the invitation ends; a no ends the
     invitation, and the screen offers a new one.
   - **Leave the group** ([design.md](design.md), "Leaving the group"): Asks once, tells the
     other devices, deletes the device's keys and records ([Leaving](bus-group.md#leaving)), keeps UI
     preferences, and returns to **Start**. When the phone is the group's main device and other devices remain, its
     watch among them, the button is **Close the group** and the one question names them;
     one dialog either way, since a second one opened from the
     first does not show on every system. A person confirms it (Face ID, BiometricPrompt, the
     HarmonyOS prompt or the Aurora admin PIN) and the phone stays in the closed group
     ([Closing the group](bus-group.md#closing-the-group)): Home says **The group was closed.**, its switches for sync and Internet are off, and
     what to do, with **Leave the group**, whose question warns that devices that were off learn it
     from this phone alone. No text says which devices know. When closing fails with
     `records/key_lost`, the app asks **Leave the group without closing it?**, with the group's recovery key
     first ([When the key for closing is gone](bus-group.md#when-the-key-for-closing-is-gone)). The Mac app
     and the tray app do the same; the tray app knows it by exit code `78` of `cbb leave -close -yes`. From the answer until it is done, **Leaving the group…** or **Closing the group…** with
     a spinner covers the whole window, so the old screen never stays in sight. If it fails, the app
     shows why and the button stays. The phones, tablets and the Mac take the questions and their order from
     [the shared screens](screens.md) (`LeaveQuestion`).
   - **A group that is over** ([bus-group.md](bus-group.md#when-the-group-is-over)): the engine of a
     removed device, or of one whose group was closed, erases the group by itself. The app hears that
     it is in no group, forgets what it kept of the group as after a leave, and shows **Start**. Until
     it is in a group again, a line there says why, from `engine.status`: **This device was removed
     from the group. It can join a group again.** or **The group was closed. This device can join a
     group again.**

Errors appear inline as a single plain-language line with the next step rather than blocking modal
dialogs.

### Notices

The engine produces the list of the group's active notices, exposed through
`notices` on phones ([core-api.md](core-api.md)) and `cbb status` on desktop apps. Home displays
each notice above the device list (under alerts on macOS and the tray app):

| Notice kind | Parameters | Dismissable | Meaning |
|---|---|---|---|
| `asks_to_join` | `request`, `name`, `by` | no | On the main device: the admin `by` forwarded a new device ([An admin carries the code](bus-joining.md#an-admin-carries-the-code)). **Answer** opens the question, an `admit_request` process with this `request`. The iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS apps show it. |
| `device_left` | `device`, `name` | yes | The device left the group by itself and is gone from the list: "X left the group.", by the name that comes with the notice. |
| `refused` | `why`, `by`, `at_ms`, `action` | yes | On a computer: it refused a command for a switch its user can turn on here ([Refused commands](#refused-commands)). |
| `action_refused` | `device`, `action`, `code` | yes | From the app's state ([api.md](api.md#actions-that-wait)): the device refused an action (NT8); the text comes by `code`. |
| `action_no_answer` | `device`, `action` | yes | From the app's state: the device did not answer an action in 30 seconds (NT8). |
| `cancel_refused` | `device`, `action`, `code` | yes | From the app's state: the reverse of a cancelled action was refused (DC21). |
| `root_changed` | `name`, `from` | yes | From the app's state: the main device is now `name`, before it was `from` (NT1). |
| `device_key_copied` | `device`, `name` | no | Another device uses the key of this one too, as the bus proved ([A key that is copied](bus-group.md#a-key-that-is-copied)): nothing goes to it or comes from it until the main device removes it and adds it again. |
| `group_conflict` | none | no | The owner key signed another state of the group under the number of the one this device has ([Two states with one number](bus-owner.md#two-states-with-one-number)). It goes once the group has a new owner key. |
| `last_recovery_key` | none | no | On the main device, after a move: the used recovery key is still needed, until another phone or computer has the new copy ([Moving the group](bus-owner.md#moving-the-group)). |
| `former_recovery_key/…` | `name`; `yubikey` and `slot` when it is on a YubiKey | yes | On the main device, after a move: the device `name` has the new copy, so the used recovery key goes ([Moving the group](bus-owner.md#moving-the-group)). Closing the notice says that the person destroyed the sheet. |
| `admins_chip_key/…` | none | yes | On the main device, after a move: the owner key is in its security chip, so its admins add no device alone any more ([An owner key born in the chip](bus-owner.md#an-owner-key-born-in-the-chip)). |
| `recovery_not_saved` | none | yes | On the main device: its group was made and the recovery key not kept (CR5). |

Dismissable notices show a **Hide** button that sends `dismiss` over the member or control socket
without administrator elevation; non-dismissable notices have no button and stay until the
condition clears. Unknown notice kinds are ignored.

On the iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS [the shared logic](screens.md) chooses the notices and their buttons, and
`NoticesCard` draws them (NT in [the app scenario](scenario.md)). Every notice that stays shows,
and of the dismissable ones one at a time, with a close button: a closed notice never shows again
on that device (its ID kept in `ClosedNotices`), but a command that is refused again does. The used recovery key goes from there too, with **Erase from the
YubiKey** or **The sheet is destroyed**; in the other apps `cbb recovery -destroy` does it. **Move the group**
stands on `group_conflict`, and **Open the device** on `device_key_copied`.

### Before you join

**Join a group** and **Join with an invitation** first show **Before you join**, in every app that
joins (iPhone and iPad, Mac, Android, HarmonyOS, Aurora OS, the tray): one notice that the device
allows everything from the moment it joins, and that each part is turned off in Settings.
On a computer it names remote paste with Enter and the quick actions such as restart and shut down;
on a phone, that the other devices can manage it. Both say that sync over the internet
is on. It is a notice, not a list of consents: **Continue** goes on to the code, the digits or the
invitation, **Cancel** stays on Start, and **Don't show again** keeps it away on that device
(`JoinNoticeHidden` in the Apple apps, the `tips` preferences on Android, HarmonyOS and Aurora OS,
`join_notice_hidden` in the tray's `desktop.json`).

### Waiting for a device

A change that a device must take before it holds (**Make it an admin**, **Remove admin rights**, **Rename**) shows **Waiting for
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

The phone and tablet apps ask for the face, the finger or the passcode each time they come to the front
from the background or start, and show no screen before (a lock and **Unlock**, which asks
again after a cancel): the iPhone and iPad with Face ID or Touch ID, Android and HarmonyOS with the system's own prompt (`Entry.kt`, `model/Entry.ets`).
What was open stays as it was under the lock. A device with no passcode set enters at once, and so does a TV.
Aurora OS and Sailfish OS let no app ask for the finger or the phone's code, so the app there opens without a question.
Whoever comes back to the Android or HarmonyOS app within two minutes from a choice of files, which may be another app there,
is not asked again. The check counts as human
confirmation for the next 30 seconds: the group's keys sign with it, and the engine hears it as
`host.entered`. The opening's sync runs after the entry. The widget, Share, Back Tap,
the tile and shortcuts do not open the app and work without it; files shared to one device of the group from Android do open it. On HarmonyOS the widget and the shortcuts open the app, and
their sync does not wait for the entry. The Mac has no entry; the watch asks its
own passcode per action.

### A message that no longer holds

A failed action's message says how things stood. The iPhone, Android and Mac apps note what it may
depend on when it shows (sync over the internet here; on the Mac
also why it does not sync) and take it off the screen once that changes, as when the server
answers again. Every other message stays until the next one replaces it or the person closes
it.

### Refused commands

A device that refuses a command of another one answers with a word of the message catalogue
([errors](reference/errors.md#refused-commands)), and the sending app shows, instead of the
device's own words, what to do and where, with the device by name: for example "Remote paste is
off on Desk. Turn it on there: Settings, Advanced, Paste from other devices." The device's reason
goes to the app's log, and under the message only with **Show error details** on. The words are
in `core/src/refusal.rs`; each app keeps one text per word in `apps/l10n` (iPhone, Mac,
Android and HarmonyOS `commandText` in `DeviceTexts`, Aurora `Words::refused`), and `cbb` in `member/src/cli.rs`,
which the tray app shows as `cbb` prints it.

On the refusing computer, a refusal its own user can lift (remote paste, Enter, the console, an
app that was closed, a quick action that is off) is a notice of kind
`refused` for an hour (one per word and sender, at most 16). The Mac
and tray apps show it with **Allow**, which turns the switch on (the service asks the user to
confirm), and post it once as a system notification with the same **Allow**; turning the switch
on, or **Hide**, ends it. Other refusals and every command carried out tell only the sender: an
app notifies only what needs its user or matters, never routine work.

The computers' **Advanced** settings hold the switches these words point to: **Paste from other
devices** with **Enter and line breaks** (`computer.paste_receive`), and on the Mac also
**Accessibility**. The app reads them from `engine.status` (`paste`).

### Changing the main device

Only the group's recovery key changes the main device, and the change takes effect immediately. On a
non-main phone, **Settings > Move the group to this device** accepts the recovery sheet (QR scan or
text entry) or a YubiKey holding the recovery secret; the key stays in memory only for this
operation. On the iPhone, iPad and Mac the text goes into the sheet's own grid of four rows of four
groups of four characters (`RecoveryKeyField`): a full group moves on to the next, letters become
capitals, and a key pasted as one line into any group spreads over all of them.

The engine's `change_root` lists the devices of the group, each as it stays or leaves. The user can
uncheck devices to remove them in the same operation; the previous main device is named in the list and stays unless
the user unchecks it. Then comes the group's new recovery key: a sheet, a YubiKey, or **Leave without saving**.
Biometric, passcode, or PIN confirmation signs the change. The process is in
[Moving the group](bus-owner.md#moving-the-group), and each step in [the app scenario](scenario.md#mv-move-the-group-to-this-device). The iPhone, iPad, Mac,
Android, HarmonyOS and Aurora OS take the steps from [the shared screens](screens.md). In the window on Windows and Linux the
screens end at the list: they do not show the new key, and the move does not happen there. On Android,
the recovery and change-root dialogs set `SecureFlagPolicy.SecureOn` (`FLAG_SECURE`) to prevent
screenshots.

On a device in no group, **Restore a group** on Start takes the same key, from the sheet or a YubiKey.

Every device in the group displays a notice naming the new and previous main devices until dismissed,
with a **This wasn't me** button that explains someone holds the recovery key and offers
**Leave the group**.

## The reference apps

The Mac, iPhone, iPad and Apple Watch apps are the reference: every other client is brought to
their screens, words and behaviour. What they share:

- **Words.** One label everywhere, from the termbase (`apps/l10n/terms.json`): **This device**
  for the device the app runs on (never This Mac or This phone), **Main device**, **Admin**,
  **Server**, **Internet**, **Local network**.
- **Tiles.** All tiles of a screen have one height (on Android, all tiles of a row). On the iPhone, iPad and Mac a tile shows its
  chips as symbols at the end of its last line, beside the system, and a legend under the tiles
  names the symbols the group's devices carry; the device card shows the chips with their words; at the accessibility text
  sizes an iPhone or iPad tile grows with its text. This device always comes first and cannot be
  moved ([Collections and the order of the tiles](#collections-and-the-order-of-the-tiles)). A
  tile shows the device's icon, name, system and chips for its role: **This device**, **Main
  device** or **Admin**; a narrow tile in the other apps shows the chips as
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
  **Make it an admin** and **Remove admin rights** (`admins.take`, `cbb admin -revoke`).
  **More**, under the buttons and open at first, lists type, role, the copy of the group, MAC address
  and last seen in rows that never wrap, and the device ID on one line, shortened in the
  middle, whole on hover, copied with a click. Muting another device offers **For an hour**, **For
  8 hours**, **Until tomorrow** (8 in the morning) and **Until I turn it back on**, as Slack pauses
  its notifications (`MuteTime`); a muted device's card says **Muted until …** with **Unmute**. An
  offline device cannot be muted and says why.
- **Settings** (the iPhone's, which the Mac's sheet follows): the look (light or dark and the
  color), the language in a row of its own (**Language**), **Turn on notifications** while the
  system does not let the app notify (iPhone), then **Advanced settings**: the switches for each
  kind of event (**Notify me when**), remote paste (Mac), the group's lifetimes and key level,
  moving the group to this device with the recovery key, then **About**.
- **iPad.** The sidebar stays, as Apple lays out an iPad app; the content is the iPhone's, with
  tiles chosen by the space beside the card.
- **Apple Watch.** Every device opens its card; the iPhone's admin actions are in the code,
  though nothing is approved from the watch yet ([Apple Watch](#apple-watch)).

### Files on phones and tablets

The logic of the screens FL (files that came, files on their way) and SF (which device gets them) is the
[shared](screens.md) one; `FilesViews` draws them. On the iPhone, iPad, Android, HarmonyOS and Aurora OS they are cards on the home screen
and two sheets (`FileSheets.swift`, `FilesPages` in `Pages.kt`, `FilesViews.ets`, and `OpenedPage.qml` with `SendPage.qml`). The Mac shows the cards of what goes; its service saves what comes.
Below the screens:

- **What goes** is one choice of the person (`FileTree` in `CBBModel`, `Outbox.Draft` in the Kotlin kit, `Outbox.copy` in `Outbox.ets` and in `outbox.cpp`): files, and folders with all that is in
  them, without links. Each gets a name that every system takes, and two of one name a number. More than 1 GiB or
  10,000 files go nowhere.
- **The outbox** (`Outbox` in `CBBKit`, in the Kotlin kit, in `model/Outbox.ets` and in `src/outbox.cpp`) holds the choices on a phone or tablet, on iOS in the app group: Share and the
  app copy the files there in pieces, as an extension gets little memory, and the app sends them from
  there. What Share left asks for its device (SF) when the app opens. A choice that was not copied whole is not sent. The folder stays out of the backups, on iOS its files close when
  the phone is locked, and leaving the group erases it. A choice goes once it was sent, or after a day.
- **Where files come from:** another app through Share or a drop (`HandedFiles`), Photos, as they were taken, and
  Files, also from iCloud Drive (`PickedFiles`). A device's card and its tile's menu have **Send files**, and files
  dropped on the tile or the card go to that device. On the Mac it is the system's panel (`FileSender.pick`). The Mac
  app reads the files itself, since the service may not open what the person keeps in private, and sends
  their bytes to the service ([core-api.md](core-api.md), `send_media`).
  On Android the system's pickers of photos, files and folders give them, Share, and a drop on a tile
  (`PickedFile`): only what another app's provider hands over, never a path or a file of CBB itself. On HarmonyOS it is the same
  with `PhotoViewPicker`, `DocumentViewPicker` and the Share extension (`Source` in `Outbox.ets`). On Aurora OS the system's picker of files gives them (`PickFiles.qml`),
  and Share; a folder comes only file by file.
- **In the background** iOS lets an app run for about half a minute. While files are on their way, in either
  direction, the iPhone stays on the network for that time (`FilesInBackground`), and leaves it when the last is
  there. A longer transfer to another device stops, and the app says that it was not on the screen. So a large one
  needs the app open. On Android the service that syncs carries the files on.
- **The person's part** is `FileDesk`: it holds the outbox and the folder of the open files, gives both to the screens
  by their numbers, and erases what the screens do not need any more.
- **The largest size** is a setting of each device (`FileSizes.swift`), one for the local network and one for the internet.
- **Files of another device** are opened into the temporary folder (`OpenedFiles`), which on iOS closes while the
  phone is locked, and which is erased when the person is done and at the app's next start. They go to Files or to another app through the
  system's sheets (`FileSheets.swift`), or to Photos when all are images and videos (`Gallery`). On Android **Save to
  the gallery** puts images and videos into `Pictures/CBB` and `Movies/CBB`, and **Save to Downloads** the files into
  `Download/CBB` at once, without the system's question where (`Files.save`). On HarmonyOS the files go into the app's folder in the
  downloads, and into the gallery after the system's question (`common/Files.ets`). On Aurora OS they go to `Downloads/CBB`, `Pictures/CBB` and `Videos/CBB`, and
  **Share** puts them into `Downloads/CBB` first, as the other app cannot read the folder of this one. The phone
  forgets them (`clip.files_took`) only after one of these went well, or when the person deletes them.
- **A notification** says **Files from NAME** when they come while the app is not in front, and never what they
  are. It goes once the person has them.

## Why it does not sync

Every app (iPhone, Android, Aurora OS, HarmonyOS, macOS, and the tray app) includes a
**Why it does not sync** screen that displays the highest-priority
reason first in large type and secondary reasons below it. Every app but the tray app
opens it from the connection mark on its main screen, which is always there; the
tray app opens it under **Advanced settings**. The engine finds the
reasons (`engine/src/cpb/show.rs`, in the order of `core/src/why.rs`) and answers a sorted
list of `{code, level, until_ms?, device?, devices?, value?, detail?}` objects. Desktop apps read
`why` from `cbb status`, phone apps call `why` (or `view.warnings`) on the member
([core-api.md](core-api.md)), and `cbb status` prints the first blocking reason. When **Show error
details** is on, each row also shows its code and `detail` text. In the same apps
[the shared logic](screens.md) gives a reason its button (WH in [the app scenario](scenario.md)): **Turn on** for
`sync_off`, **Turn on Internet** where nobody is near (the consent question the first time), **Server**
when the server of the group does not answer, **Trust this network** and **Update CBB** on the Mac, **Restore the
group** or **Leave the group** where nothing else helps. The screen closes once no reason is left.

| Code | Level | Parameters | Meaning |
|---|---|---|---|
| `not_in_group` | `stop` | — | Device is not in a group. |
| `removed` | `stop` | — | Device is in no group: it was removed from its last one. |
| `group_closed` | `stop` | — | Device is in no group: its last one was closed. On the host: its group is closed. |
| `nothing_here` | `stop` | — | Group records grant this device no clipboard exchange. |
| `key_copied` | `stop` | `detail` | Another device uses this device's key: its records were copied. It leaves the group here and is added again. |
| `sync_off` | `stop` | `until_ms` | Sync is turned off locally (timed or indefinite). |
| `away_off` | `stop` | — | No group peer is on this network; turn **Internet** on. |
| `new_network` | `stop` | `devices` | Nobody is near, and on these interfaces the computer is on a network where it never met its group: its port is closed there, and the others cannot find it (mark it trusted via app button or `sudo cbb network`). |
| `clock_off` | `stop` | `detail` | Nobody is near, and a device of the group announces itself with a clock more than 10 minutes off: this clock or the other one is wrong. |
| `no_proof` | `stop` or `info` | `value` | The address `value` that somebody named is of no device of the group (`stop` when nobody is near). |
| `not_met` | `stop` | `value`, `detail` | This device did not meet the main device of its group for `value` days, at least 3. Perhaps it was removed, or the group moved to another device that it cannot follow. The host never says so. |
| `host_silent` | `stop` | `device` | The bus's host did not answer in this session yet, so nothing is exchanged. |
| `behind` | `stop` | `detail` | This device was away while the owner key changed more often than the host can make up for. It has to leave the group here and be added again. |
| `broken` | `stop` | `value`, `detail` | An error stopped the group on this device; `value` is its code. |
| `key_lost` | `stop` | `value`, `detail` | The security chip does not have the key to this device's records: the disk or the app's data came from another device, or the chip was erased. Leave and join again; a computer whose disk was moved gets its group back with the disk in its former place. |
| `damaged` | `stop` | `value`, `detail` | The records of the group on this device do not read. Leave the group here and join it again; on the main device the recovery key brings the group back. |
| `disk_full` | `stop` | `value`, `detail` | The disk had no room when the group was to start: free some, then restart the device. |
| `alone` | `stop` | `detail` | Connected to the server, but no other group device is online. |
| `muted` | `warn` | `until_ms` | This device is muted; local copies do not reach the group. |
| `group_older` | `stop` | — | An earlier version of CBB made this group, and this one does not read its settings: leave it on every device, then make a new one. |
| `newer` | `warn` or `stop` | `value` | Group holds records or settings from a newer version (`stop` when `update_needed` is set). |
| `devices_offline` | `info` | `devices` | Listed peers are offline (shown only while at least one peer is connected). |
| `devices_sync_off` | `info` | `devices` | Listed peers have sync turned off. |
| `devices_muted` | `info` | `devices` | Listed peers are muted. |
| `update` | `info` | `value` | A newer CBB release is available. |

## The lab

Experimental features—the ZX Spectrum Next bridge, Arduino Nano ESP32 firmware, network TV remotes
from computers, and Bluetooth keyboard emulation on Linux, Android, Aurora OS, and HarmonyOS—sit
outside the core 1.0 guarantee. In the phone apps that support Bluetooth keyboard emulation
(Android, Aurora OS, HarmonyOS), its screen lives in a **Lab** section at the bottom of
**Advanced settings**.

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
    (**All devices** and each collection with its
    count and rename/ungroup context menu); and **Settings** (Appearance, Notifications, Recovery
    key, Group rules for admins, and About with Leave). Each settings section opens directly in the detail column without an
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
    context menu with remote paste, mute/unmute, and arrangement actions. Dropping
    text or an image onto a tile of a device that takes remote paste now pastes it there, and files go to the
    device ([Files](#files-on-phones-and-tablets));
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
    (**All devices**, collections with counts); **Settings** (Appearance,
    Notifications [with auto-send and watch], Recovery key [or Move the group on non-main devices],
    **Send to the computers** [Share allow-list and Lab Bluetooth
    keyboard], Group [lifetimes, key level, leave], Why it does not sync, and About [with updates]).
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
  the tiles. At 1060 units and wider, a 300-unit sidebar (**All devices**,
  collections, and **Settings** pushing `SettingsPage.qml`) appears on the leading edge. Because
  Silica provides no keyboard shortcuts or drag-and-drop of files, there are none.
- **HarmonyOS tablets and foldables** (`apps/harmony/entry/src/main/ets/components/HomeView.ets`): Switches
  to the wide layout at 720 vp, with tiles, list, or orbit (`Orbit.ets`, for **All devices** only)
  and a 400 vp `DeviceDetail` pane on the trailing edge. Folding below 720 vp clears the selection
  and returns to the phone layout.
  - **Sidebar** (280 vp `SideBarContainer`): Pinned (`Embed`) from 1040 vp and sliding (`Overlay`
    behind `☰`) below 1040 vp. Lists **Devices** (**All devices**, collections)
    and **Settings** (Language, Notifications, Move the group [other than the main device], Group, Lab, Why it does not sync, and About [including 7-tap **Show error
    details**]), opening each section in `components/SettingsBody.ets`. A footer shows keyboard
    shortcuts.
  - **Keyboard, pointer, and drag-and-drop:** `Ctrl+1` through `Ctrl+9`, `Ctrl+,`, `Ctrl+N`
    (admin), arrow keys, and `Esc`. Right-click opens an action sheet (paste, mute/unmute, arrange);
    long-press opens Arrange. Drag-and-drop pastes onto a paste-capable tile or copies to the group
    beside tiles.
  - **Key-guard check (`Keys.guardsLikeAPhone`):** HUKS stores keys in the TEE, so a fingerprint or
    face sensor at ATL3 (enrolled or unenrolled) satisfies phone-level protection. `StartView.ets` shows
    the warning when missing, or the always-at-hand note at 600 vp and wider when present.

## Dynamic Island

Live Activities on iPhone (iOS 18 and later, inside the `Widgets` extension in `apps/ios/Widgets/`)
and Live View on HarmonyOS (`apps/harmony/entry/src/main/ets/model/Live.ets`) surface active
operations in the Dynamic Island or Live View and on the Lock Screen using the dark theme palette:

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
  `BackgroundRefresh.swift`): Four event
  switches—devices joined or removed, admin changes, main-device changes
  (`takeover`), and the group's server unreachable for 2 minutes (`Notifier.serverGrace = .seconds(120)`), under
  **Advanced settings**, **Notify me when**. Push follows iOS's permission: on once notifications are
  allowed (release builds, which carry the keychain group for push), and off once they are turned off in iOS's settings.
  The app tells the engine the token that iOS gives it at each start (`PushSetup`, [`host.push`](api.md#what-the-host-tells)),
  and the engine gets the address by which a device of the group [wakes the phone](bus-exchange.md#waking-a-device). When
  that fails, **Notifications** in Settings says so. A push makes the app run its group for up to 20 seconds
  (`AppDelegate`); a silent one shows nothing, a loud one shows a phrase that the app holds in its own language.
  A copy's notification goes once the group's copy lifetime has passed, the next time
  the app runs (`Notifier.clearCopies`); Android's goes by itself (`setTimeoutAfter`).
  Otherwise, `BackgroundRefresh` requests iOS `BGAppRefreshTask` (`tools.cbb.refresh`),
  waiting up to 20 seconds for an online peer plus 3 seconds for records without touching the
  clipboard. Turning the switch on requests notification permission (`PushSetup.set(on:)`);
  otherwise `Notifier.askOnce()` asks when first joining a group. Files that came have
  a notification of their own ([Files](#files-on-phones-and-tablets)).
- **Android** (`apps/android/app/src/main/kotlin/tools/cbb/GroupEvents.kt`, `SyncService.kt`,
  `PushSetup.kt`, `PushPlatform.kt`): Same 5 switches and 7 events (sorted by name, removals last,
  2 minutes for the server) posted on channel `"The group's events"`. The foreground service (`SyncService`,
  type `connectedDevice`) keeps group connections alive in the background so events arrive
  immediately; the app holds a `WifiManager.MulticastLock` while its engine runs a group, so that
  the engine finds the other devices. A push [wakes the closed app](bus-exchange.md#waking-a-device)
  through Firebase Cloud Messaging in the `full` flavor (`src/full/.../PushPlatform.kt`) and
  UnifiedPush in the `fdroid` flavor (`src/fdroid/.../PushPlatform.kt`), once the person turns on
  **Notify me when the app is closed**, which asks for the notification permission. Each push starts
  `SyncService`; a loud one also shows *New in your group. Open the app.*, unless the app is in
  front. `PushSetup` gives the push token to the group's engine whenever the engine opens and when the
  platform gives another one, and an empty one while the switch or the permission is off. An error
  shows under the switch, with its code in the detailed mode. The `fdroid` flavor registers at the distributor
  under the [VAPID key](protocol.md#16-signed-releases) of the push service (`PushKey`), so that nobody else can post to the phone: it reads
  `keys.json` from `dl.cbb.tools` at most once a day, when the app starts, keeps the last key if the file does not
  come, and registers without one while the file lists none. Another key gets another endpoint.
- **Aurora OS** (`apps/silica/src/events.cpp`, `qml/system/Notifier.qml`, `qml/cover/CoverPage.qml`,
  `qml/system/ShareTarget.qml`): compares the devices whenever the state changes, while the app or its cover runs,
  and notifies through `Nemo.Notifications` for 3 event kinds (devices joined or removed, admin
  changes, main-device changes; it does not say that the
  server is unreachable), and of files that came while it is not in front. The app cover shows sync and mute, how many
  devices are connected, the last copy and the latest event, with **one** action that turns sync off or on.
  System sharing (`ShareProvider`, `X-Share Method text`, `secret` and `files`) sends a text to the group, with
  **Send as a secret** as a secret, and asks which device gets files. Opening the app applies the opening rule;
  the clipboard that it last saw stays in memory. Incoming copies go to the clipboard only while
  `ApplicationActive`.
  The app has no push while closed: Aurora OS offers push only through an organization's Aurora
  Center, which must enroll the phone.

## Apple Watch

The Apple Watch app (`apps/ios/Watch`, watchOS 10) is a device of the group like any other: the kit's engine runs in
it (`WatchEngine`, CBBKit on watchOS) while the app is open. watchOS gives it no sockets, only URLSession (TN3135), so
near its iPhone the two apps carry the connection of their engines over WatchConnectivity ([On the bus](bus.md#over-the-app)):
`AppWire` in the kit has the logic, `WatchWire.swift` the messages, and the iPhone's `WatchLink` opens the connection
whenever the watch is in reach, and again after a pause when it ended.

Every other device, and the iPhone too when it is far, the watch reaches over the group's server. The engine makes each
request and the system sends it ([Over the app](mailbox-client.md#over-the-app)): `AppRequests` in the kit, with a
`URLSession` of its own. **The way of a request is watchOS's to choose**: the iPhone while it is near, else Wi-Fi, and a
cellular network when there is nothing else. The app adds no rule and asks for no kind of network.

- **The person's word for the internet.** In the group of its iPhone the watch goes by that one's **Internet** switch, and
  keeps its last position (`WatchEngine.internet`). Elsewhere joining is that word, by digits as by an invitation.
- **Sync without iPhone** off ends it while the iPhone is out of reach. Near the iPhone it changes nothing.
- **Why it does not sync** is said on the page as on other devices, by the shared logic (`WH`): the internet is off for the
  watch, the server does not answer, or its certificate is none that watchOS takes. Under it stands what to do.
- **With another main device, whose internet is off,** the watch exchanges nothing after its app starts: each device hears
  from the main device first. It says that this one does not answer, by name, and to connect it to the internet.

Its key is the engine's own, made on the watch, and lies in the group's folder sealed as the iPhone's device key does:
with 32 bytes from the keychain that open after the first unlock and never leave the watch (`AppFolder.key`).

- **Near the iPhone**, and in the iPhone's group, the watch draws what the iPhone says (`WatchState`), and its switches
  and actions go to the iPhone.
- **Out of its reach** with **Sync without iPhone** on (on by default, in the watch's **Settings** at the bottom of its
  page), or in another group than the iPhone, it draws the engine's own app state (`state.watch`, `WatchModel.own`):
  the devices, what each card may press as the state's `can` says, what waits, and the outcomes of actions that did
  not go through, each closable (`group.dismiss`); a line on its page says how it stands with the group's server. Its
  actions go to its engine after the watch's passcode; a wait shows **Cancel**, which the engine turns into the reverse
  action (`intent.cancel`).

**Add a device** and the actions with the phone's rights need the iPhone. When the watch's engine breaks or does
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
  name (**Main device**, **Admin**), grouped by the phone's collections; then
  **Add a device**, **Leave the group** and **Settings**.

Online follows one rule on every device (`host.near` in [api.md](api.md)): a device this one
reaches now, without a push. The watch shows its iPhone online while WatchConnectivity reaches
it, the iPhone's app woken if need be, and the iPhone, told the watch's device ID by the watch's
own context (`WatchState.deviceKey`), shows the watch online while the watch's app is open. A watch is
always online to itself (`WatchState.mark`), and an opened
watch app asks the iPhone for the state as it is now (`WatchState.refreshKey`): what the iPhone said
last may be from before.

Every device opens its card (`WatchDeviceView`): its name, role and online state, and what the
watch may do to it, each after a tap that confirms it and the watch's passcode.

Settings, Apple Watch keeps the switch **Approve with Apple Watch** and its messages
between phone and watch in the code. No key of today—including the key that opens the keys of the
group owner on the [main device](bus-owner.md#on-a-phone)—has a password for a watch. Nothing is
approved from the watch yet, and Settings says so. In the code, **Approve with Apple Watch** sends
a password to the paired watch after Face ID (`WatchState.Password`), which the watch keeps while
unlocked, on that watch only, with the group's ID (`WatchKey.keepPassword`). Turning the switch off
makes the phone stop taking the watch's asks at once and asks the watch to forget the copy
(`WatchState.forgetKey`). While the watch keeps a password, the phone lists each device's actions in
`WatchState.Device.near` from `WatchState.nearActions` (**Make it an admin**, **Remove admin
rights**, **Mute**, **Unmute**, **Remove**). It never lists them for itself or a watch, and never **Make it an admin** for a
computer whose keys sit in a file or a rootless one. After a tap that confirms it and the watch's
passcode (`deviceOwnerAuthentication`), the watch sends `WatchState.Near` with the action, the
device, a counter higher than any before, and the password. The phone refuses a counter it saw or an
older one and runs the action in a background task when the watch woke the app. An action the phone
does not offer is not on the card. Once the phone took an action, the card's buttons wait with
"Waiting for … to confirm…" until the phone's state shows it, or for a minute, as on the iPhone.

The phone pushes `WatchState` (`hasGroup`, `group` (the group's ID), `devices` with their `role`
and `near`, `away`, `sync`, `events`, `details` (the phone's error details
switch), `theme`, `dark`, `why`; never the clipboard) whenever state changes. The watch caches the latest state and
reports when the iPhone is unreachable. Group notifications mirror from the iPhone automatically.

A watch in no group shows **Join a group**: a QR code, `cbb://watch?…`, the line that its engine gives for a new device
whose connection the app carries ([Joining](bus-joining.md#a-watch)). The core draws it (`WatchCore.qr`, `cbb_qr_make`;
watchOS has no QR code filter). Under it stand eight digits made from the line (`WatchState.JoinCode.digits`). The watch
needs a passcode and wrist detection for it.

- **The iPhone it is paired with** reads the code on **Add a device**, or takes the digits, or asks for the code itself when
  the person taps **Add Apple Watch** in Settings (`WatchState.codeKey`). It always asks the watch first: one that shows
  another code answers `notThisWatch`, and the iPhone says that only the watch's own iPhone can add it. The digits open
  nothing; they name the code that the watch's hello carried (`WatchState.shownKey`).
- **Then the joining is the usual one.** The iPhone opens the connection, the shared logic sees that the key behind it is the
  one in the code, and asks for the owner key at once. Only the main device adds a watch.
- **When another device is the main one**, such as a Mac, the person makes an invitation on it and opens it on the iPhone,
  which is in the group already. While the watch shows **Join a group**, the iPhone hands it the text
  (`WatchState.invitationKey`), and the watch asks **You are invited to a group** in place of its code, shows its
  fingerprint and joins over the server (`WatchInvitation`, the shared screen `JI`). The iPhone's **Internet** switch has to
  be on. When the watch shows another page, the iPhone says which one to open.

The watch stays in its group when its iPhone leaves: it is a device of its own. **Leave the group** on the watch asks for
its passcode. Near an iPhone that is an admin it sends `WatchState.Leave` (its device ID, a counter higher than any
before and, while it keeps one, the password), and the iPhone removes it as its card's **Remove** does; else its
engine tells the others that it left. In both cases the watch then deletes the group's folder, its key and the password and
shows **Join a group**. A watch that the group removed does the same.

A watch that approves its iPhone's actions shows **Add a device**: after its passcode it
sends `WatchState.Near` with action `add_device` as `WatchState.windowKey`; the iPhone begins to add
a device and answers with the QR code
(`WatchState.Window`), which the watch shows while the iPhone keeps on in a background task. The iPhone
tells the name of the device that scanned it (`WatchState.windowAskKey`), the watch asks **Add <name>?**
and sends the yes (`WatchState.windowYesKey`). The iPhone tells the end with `WatchState.windowEndKey` (the device
that joined, or why not), and leaving the screen gives it up (`WatchState.closeWindowKey`). No key of
today has a password for a watch, so the watch does not offer this yet.

**Approve with Apple Watch** does not approve actions from the watch yet. The phone checks
that the watch answers before it asks for Face ID, and the switch says **Waiting for the watch…**
until the watch answers. The watch's row in Settings opens its card. Settings shows the message
of its own changes at its top, as the Mac app's Settings do, rather than only on Home behind it.

## Wear OS

The Wear OS app (`apps/android/wear`, Wear OS 3 / `minSdk = 30`, Compose for Wear OS) is the
counterpart to the Apple Watch app and communicates only with its paired Android phone over the
Google Play services Wearable Data Layer:

- **State sync:** `WatchLink` (`apps/android/app/src/full/kotlin/tools/cbb/WatchLink.kt`) writes
  `WatchState` (`apps/android/shared`: `hasGroup`, `devices`, `away`, `sync`, `events`,
  `theme`, and error-detail flag; never the clipboard) to data item `/cbb/state`.
- **Switch commands:** The watch sends `/cbb/sync` and `/cbb/away` (`1` or `0`) to `WatchListener`
  on the phone, which toggles the corresponding switch and publishes the updated `/cbb/state`.
- **Shared module and signing:** The phone and watch share application ID `tools.cbb`, the same
  signing key, and `apps/android/shared` (design tokens, device glyphs, `WatchState`).
- **Actions:** The watch changes nothing in the group; actions with the phone's rights, which the
  Apple Watch app has, are not built here yet.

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
  it in the menu bar. After `cbb update` replaced the app it opens itself anew (`AppUpdate.swift`;
  [design.md](design.md), "Per platform").
- **Start window:** When not in a group, offers **Create a group** (`CreateSheet.swift`: the recovery key goes on a
  sheet or to a YubiKey plugged in here, `NewGroupSheet.swift`), **Join a group**
  (`JoiningSheet.swift`: this Mac's own QR code and eight digits, beside a field
  for the pasted `cbb://pair?...` line, and **Scan QR Code** only on a Mac with a
  camera, `QRScanner.swift`), **Join with an invitation** (the same sheet: its text, its file or its QR code, then this
  Mac's fingerprint while it joins), and **Restore a group** (`MoveSheet.swift`: the recovery key, or a YubiKey).
- **Main window (`MainView.swift`, `Switches.swift`, `OrbitView.swift`, `Tiles.swift`):** Group
  header with the two round switches, Internet and CBB on this Mac, update banner, alerts card (`GroupAlerts.swift`: a stop, the
  local mute banner, newer records), group notices
  (those with a close button one at a time, [Notices](#notices)), the connection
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
  device**, **Admin**), OS, CBB version and where its keys are, the iPhone's card of actions (`DeviceCard.swift`)
  without the paste and the quick actions, and under them **More**, open at first (type, role, copy of the group, MAC
  address, last seen, device ID). This Mac leaves in **Settings**, as the phones do.
- **Joining and invitations (`JoiningSheet.swift`):** **+**, on the main device and on admins, opens **Add a device**
  ([Joining a group](bus-joining.md)): the main device takes the eight digits
  or shows a QR code, and an admin sends the digits or the code on. The service asks for the
  confirmation itself. On the main device, **Device far away? Send an
  invitation** shows the invitation's QR code, shares its file, and asks about the device that comes with
  its fingerprint.
- **Settings (`SettingsView.swift`):** Sheet (opened from menu bar or `Command-,`), laid out as the
  iPhone's, with appearance icons, **12 themes** (shared `Theme.swift` and `Tokens.swift`), language
  (`AppleLanguages`, applied on reopen), **Open at sign-in**, **Move the group to this device** via
  `cbb recovery -leave … -yubikey` when it is not the main device, **Advanced settings** (remote
  paste permission status, and on the main device **Copy lifetime**, **Secret lifetime**
  [`cbb ttl`], **Require attestation** [`cbb keys`] and **Add without asking** [`cbb admin -alone`]), and
  **About** (7 clicks reveal **Show error details**, also controlled by `ShowErrorDetails` default
  and passed as `CBB_DEBUG=1`).
- **Privilege confirmation (`Admin.swift`):** Runs `cbb` as the regular user first for group
  operations so the service prompts via Touch ID or macOS password confirmation; invokes `osascript`
  (`do shell script … with administrator privileges`) only for operations that require root
  (`update`, `pair`) or when `cbb` exits with code `77` (`needsAdminExit`).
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

Each release packages the Mac app inside the Developer ID-signed and notarized `cbb-X.Y.Z.pkg`. CI builds and tests it ad hoc in
the `test and build (macOS), homebrew, Mac app` job.

## The Windows app

The Windows app (`apps/windows`, binary `cbb-desktop.exe`) is the Mac app's counterpart: a window and an
icon in the notification area, in C# with WinUI 3, for Windows 10 1809 and later. Its screens, their
order and words are those of the Mac app, and the shared logic decides what each shows
([screens](screens.md)).

| Folder | What is there |
|---|---|
| `Core` | The engines, the shared logic, the app's state, its words (`apps/l10n`) and colors. It runs on any system |
| `App/Ui`, `App/Views` | The views, written in C# without XAML |
| `App/Shell` | What only Windows has: the window, the icon, Windows Hello, cards, the camera, printing, notifications |
| `Tests` | The tests. On Linux, Uno Platform draws the views; the app itself does not contain it |

One project gives two apps, and both speak to one interface, `IEngine`:

| | With the service | For the Microsoft Store |
|---|---|---|
| The engine | In the service, over its socket (`ServiceEngine`) | In the app, `cbb_ffi.dll` (`InsideEngine`, `AloneEngine`) |
| Installed by | `install.ps1`, in `app` beside `cbb.exe` | The store, as an MSIX package |
| Works | From the start of the computer | While the app is open, also as the icon alone |
| A change of the group is confirmed by | Windows Hello, or an administrator, as the service asks ([the app API](api.md)) | Windows Hello, by the app |
| Files that came | The service saves them | The app saves them in `CBB` in **Downloads** |
| Updated by | `cbb update` | The store |

The engine says what it can do (`capabilities`), and a view hides the rest, as **Create a group** and
**Restore a group** in a sandbox; no view asks which of the two it runs in. With the engine inside there is no
server of the group on this computer, no paste or quick action from other devices, no TV remote and no command
line.

- **Opening:** the installer starts it at sign-in with `--quiet`, as the icon alone. Started again, or by a
  `cbb://` link, it opens the window of the one that runs. Closing the window leaves the icon; **Quit**
  ends the app.
- **Passwords:** an app that marks what it copies as a password keeps it from the group, and a secret that
  came leaves the clipboard when its time is over (the engine in the app; the service's helper does the
  same beside the service).
- **Errors:** a debug build shows the error's code and text under the message, and seven clicks on the
  version in **Settings** do so in a release build. Each error that was shown is in
  `%LOCALAPPDATA%\cbb\app\log.txt`.
- **Its folder**, `%LOCALAPPDATA%\cbb\app`, or `LocalState` of the package, has the settings, the log and, for a moment,
  files that came. The rights of the user's profile alone close it to the other users of the computer; the app
  sets none of its own.
- **The administrator** is asked through User Account Control for an update and for
  [what the system lets the service reach](bus-group.md#when-the-server-changes). For both the app runs
  the `cbb.exe` in Program Files, and asks Windows itself where that is.
- **The store's version:** `App/Package.appxmanifest` has a name and a publisher for builds of one's own. The
  store gives the real ones when the app is reserved in Partner Center; `build.ps1 -Store -Name NAME
  -Publisher PUBLISHER` writes them into the package, which the store signs.

`sh apps/windows/test.sh` runs the tests on Linux, `build.ps1 -Test` on Windows
([testing](testing.md)). CI does both, in `Windows app (screens and logic)` and `Windows app (build and WinUI)`.

## The Linux app

The Linux app (`apps/linux`, binary `cbb-desktop`) is the Mac app's counterpart: a window and an icon in
the tray, in Rust with GTK 4 and libadwaita, for systems with GTK 4.14 and libadwaita 1.5 (Ubuntu 24.04,
Debian 13, Fedora 40) and later ones. Its screens, their order and words are those of the Mac app, and the
shared logic decides what each shows ([screens](screens.md)).

| Folder | What is there |
|---|---|
| `desk` | The engine's other end, the shared logic, the app's state, its words (`apps/l10n`), colors and files, without a toolkit |
| `desk/src/views` | The views: which lines, buttons and fields a screen has, and in what order; [the app for the terminal](#the-app-for-the-terminal) has the same |
| `apps/linux/src/ui` | The same in GTK's widgets |
| `apps/linux/src/shell` | What the desktop has: the window, the icon, notifications, the camera, printing, opening at sign-in, the update |
| `apps/linux/src/inside` | The engine in the app, its clipboard and its YubiKey (the feature `inside`) |
| `apps/linux/tests` | The tests of the window, on engines of the tests and on a real service |

One project gives two apps, and both speak to one interface, `Engine`:

| | With the service | In a sandbox |
|---|---|---|
| The engine | In the service, over its socket | In the app (`build.sh --inside`) |
| Installed by | `install.sh`, beside `cbb` | [The project's own Flatpak](flatpak.md); no release has one |
| Works | From the start of the computer | While the app is open, also as the icon alone |
| A change of the group is confirmed by | polkit, as the service asks ([the app API](api.md)) | Nothing: the app cannot make a group or be its main device |
| The keys | In the TPM where there is one | In a file, under a key that the desktop's password store keeps; without such a store the file is not encrypted, and the card of this device says so |
| The clipboard under Wayland | The desktop agent's, at all times | While the app's window has the keyboard |
| Updated by | `cbb update` | What installed it |

The engine says what it can do (`capabilities`), and a view hides the rest, as **Create a group** and **Restore a
group** in a sandbox; no view asks which of the two it runs in. With the engine inside there is no server of the group on this computer, no paste or quick action
from other devices, no TV remote and no command line.

- **The icon** (`shell/tray.rs`) is a StatusNotifierItem, which KDE, Xfce, Cinnamon and others show, and GNOME
  with its AppIndicator extension, as Ubuntu has it. Where nothing shows it, closing the window ends the
  app, and the service goes on.
- **Opening:** `cbb-tray.desktop` starts it at sign-in with `--quiet`, as the icon alone. Started again, or by a
  `cbb://` link, it opens the window of the one that runs; `tools.cbb.CBB.desktop` names it for those
  links. **Open at sign-in** writes an entry of the same name with `Hidden=true` for the person.
- **The camera** reads QR codes through GStreamer, which the app loads only then. Without it a code goes in
  as digits or text.
- **An update** replaces the program on the disk. The app goes on as the new one at once when the person
  pressed **Update**, else when nobody uses its window.
- **The administrator** is asked through polkit (`pkexec`) for an update and for
  [what the system lets the service reach](bus-group.md#when-the-server-changes). The app runs only an installed `cbb`
  that nobody but root may change.
- **Errors:** a debug build shows the error's code and text under the message, and seven clicks on the
  version in **Settings** do so in a release build; until **Show error details** is set there, `CBB_DEBUG=1` and `=0` decide. Each error
  that was shown is in `~/.local/state/cbb/app.log`. The app's settings are in `~/.config/cbb/app.json`.
- **A sandbox** has to let in the network, the tray, the downloads folder and logind. [The Flatpak](flatpak.md#what-the-sandbox-lets-in)
  says why each.

`sh apps/linux/test.sh` runs the tests and `sh apps/linux/build.sh OUT` builds the app
([testing](testing.md)); CI does both in `Linux app (amd64)` and `Linux app (arm64)`. The release puts the app
into the `linux/amd64` and `linux/arm64` archives, and `install.sh` installs it where GTK and libadwaita
have what it calls, else it names the packages.

## The app for the terminal

`cbb ui` is the app for computers without a desktop: FreeBSD, OPNsense, OpenWrt, a Linux server, a small
device, or any of them over SSH. It runs in the terminal, on every system but Windows, and is a part of `cbb`
(the crate `console/`, the cargo feature `ui`). The service does all the work, as for the Linux app, and the
screens are the Linux app's own (`desk/src/views`), written in lines instead of widgets
([ratatui](https://ratatui.rs)'s `ratatui-core` and `ratatui-crossterm`).

| File in `console/src` | What it does |
|---|---|
| `layout.rs`, `words.rs` | Puts a page's parts into lines of the terminal's width |
| `stage.rs` | The page on the screen: the keys, the focus, scrolling, the QR code on the whole screen |
| `menu.rs` | The menus |
| `face.rs` | What the terminal can show: colors, Unicode |
| `terminal.rs`, `tasks.rs`, `system.rs` | The terminal itself, the app's tasks, and what a desktop would do |

- **Size.** Every screen works in 80×24. From 110 columns on the card of the chosen device stands beside the
  list, in a narrower terminal it is a page.
- **Keys.** Tab and the arrows move, Enter presses, Space opens the menu of a device, Esc goes back, PgUp and PgDn
  scroll, Ctrl+C ends the app. The last line names those that do something now. A page begins with the focus
  on what it is about, and a question about something that cannot be undone on **Cancel**.
- **Without colors and Unicode** (`NO_COLOR`, a locale that is not UTF-8, `TERM=vt100`) nothing is lost: a
  button stands in brackets, `[ Add a device ]`, one that cannot be pressed now in `( )`, and the chosen device has `*`.
- **A QR code** is drawn in half blocks, black on white in every terminal. Where it has no room beside the text, **Show QR Code**
  puts it alone on the screen.
- **What a terminal has not:** no camera, so a code goes in as digits or text; no printer, so the recovery key is
  written down or put on a YubiKey; a file to send is named by its path; a link is shown to be
  opened elsewhere. What is copied goes to the clipboard of the person's terminal (OSC 52).
- **Rights.** Run by root, or in a rootless install, it asks for no confirmation, as `cbb` does not. For another
  user polkit asks; where there is none the app says to run `sudo cbb ui`. What only the administrator
  [lets the service reach](bus-group.md#when-the-server-changes) root does by itself; another user reads the command to run, as
  `sudo cbb allow internet`.
- **An update** runs `cbb update` in the same terminal, and the app goes on as the new one.
- **Errors** follow the Linux app's rule: the details in a debug build, after seven presses on the version, or with
  `cbb -debug ui` or `CBB_DEBUG`. Each error that was shown is in `~/.local/state/cbb/ui.log`, the settings are in `~/.config/cbb/ui.json`; under
  `sudo` both are in root's home.

`cbb` is about 1.7 MB larger with it. `packaging/mips.sh` builds the routers' `cbb` without (`--no-default-features`);
there `cbb ui` says so.

`cargo test -p cbb-console` draws each example of the shared screens in 80×24 without colors, and presses the keys;
`member/tests/ui_terminal.rs` runs `cbb ui` in a real pseudo-terminal ([testing](testing.md)).

## The tray app

`apps/desktop` (Go, [Wails 3](https://v3.wails.io)) is the window that the Windows and the Linux app replace.
No release carries it.

## Android: the clipboard without taps

Android 10 and later restrict clipboard reads to the app holding input focus (or the default IME),
while clipboard writes are permitted at any time.

**Receiving.** A foreground service (`SyncService.kt`, type `connectedDevice`, with an ongoing
notification) maintains connections to group peers. Incoming copies update `lastReceived` in the background and are written to the Android
clipboard when the app is in the foreground.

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
  not inspect screen fields or perform remote paste (phones do not receive remote paste).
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

- **Joining only:** Start offers only **Join a phone's group**, which shows the TV's QR code and
  eight digits. The TV joins as an ordinary member. Locally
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
Its tests answer as BlueZ on a private D-Bus (`tests/qt/bluetooth`).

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
app therefore uses an app-specific PIN enforced by OP-TEE wherever iPhone uses Face ID:

- **Two tokens (`src/platform/keystore_tee.cpp`):** The member key lives in the QCA-initialized
  token (`"CBB"`, PIN `0000`), so everyday sync and keyboard actions never ask for a PIN. Once
  initialized or in a group, an unresponsive TEE returns an error and retries rather than
  re-initializing the token (which would wipe the member key). The second token in slot `"APP"`
  holds only the secret that seals the [keys of the group owner](bus-owner.md#on-a-phone). It is
  initialized with the user's PIN and an SO PIN that is replaced with an unstored random value once
  the user's PIN succeeds (verified directly against the token rather than clearable app settings).
  Other apps cannot access either token. If the app finds an admin key from an earlier version, it
  deletes it from the member token at the next start and from the PIN token after the next right
  PIN.
- **Folder key (`KeyStore::folderKey`):** The member token also holds a secret key `cbb-folder`,
  never extractable; HMAC-SHA256 under it of a fixed label is the 32-byte key that wraps the
  engine folder's local key (`EngineConfig.folder_key`), so the folder's files alone open
  nothing. The file store of Sailfish OS and Aurora 4 gives no folder key: a key beside the
  folder would guard it no better than the folder's own permissions.
- **PIN rules and prompts (`src/pinrule.h`, `tests/pinrule_test.cpp`):** Required on the main
  device only, before generating or using the secret in the second token (creating a group, adding
  devices, changes of devices and settings, closing the group). An admin phone that is not the main
  device is not asked for it. Making a group and moving it here always ask, also within the 30 seconds after another PIN.
  Leaving asks for none where the PIN is locked or was never set: the engine finds out by itself that the key is gone.
  A new or changed PIN must be 6 to 64 digits and pass
  `pinrule.h` checks rejecting repeats, runs, doubled patterns, 5 or more identical digits, two
  simple segments, palindromes, counting pairs, 6- and 8-digit dates, year-suffix repeats, and 80
  common keypad PINs (existing pre-rule PINs of 4+ characters still unlock their token). The PIN
  dialog advises not to reuse the phone's unlock code. Once handed to OP-TEE, the app wipes its own
  bytes of the PIN (the rule is checked on a copy it wipes too) and clears the dialog's fields; the
  copies Qt Quick keeps of a field's text are out of its reach. The token stays logged in for 30
  seconds from last use and logs out immediately when the app leaves the foreground. **Settings > Change the admin PIN** updates it after verifying the
  current PIN.
- **Wrong PIN lockout:** OP-TEE enforces 7 attempts. The dialog reports remaining tries from token
  flags and the app's counter (saying only that some tries were used if the local counter was lost).
  A seventh wrong PIN locks the admin token permanently, with the owner's secret in it. The engine
  hears that this key is gone, no PIN is asked for it, and the phone cannot change the group.
  Settings reports the lockout; because the lock outlives leaving the group, the phone can be a
  main device again only after CBB is reinstalled.
- **Leaving and file-backed targets:** Leaving deletes the owner's secret if the token is logged
  in; when the PIN's 30 seconds are over, what lies in that token stays there, useless without the
  PIN. Aurora OS 4 and Sailfish OS
  use `src/platform/keystore_file.cpp` (level `file`) and require no PIN; its keys are made through
  the engine's `host.new_device_key` on the app's engine for bug reports, which holds no group key.

## Collections and the order of the tiles

Users can reorder device tiles and organize devices into **collections**—distinct from
"folder" (copied directory) and "group" (sync group):

- **Local only:** Stored by each device's member in `arrangement.json` inside the state directory;
  never sent to other devices or servers. Paired watches display their phone's layout.
- **Single level:** A device belongs to at most one collection, and collections cannot nest.
- **This device:** Always first, and no part of the arrangement: nothing moves it, puts it into a
  collection or moves another device before it.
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
  to 4 device icons, name and online count; tapping opens
  the collection page. Groups with more than 12 devices show search and the **Online**
  filter (flat results, Arrange disabled). **… > Back to the group's order** sends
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
  `arrange.js`): Long press without dragging opens `ArrangePage.qml` with all actions; long press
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
`cbb_engine_close`, running calls on worker threads with Promises, and answers the engine's `owner`
with the HUKS key of the group owner's keys, its `transmit` with the YubiKey of `setCard`, and its
events and log lines on the main thread. The messages are protobuf.js's static code
(`entry/src/main/ets/api`, written by `apps/harmony/api/gen.sh`); `core/Engine.ets` sets each
request's version and ID and turns an error into a `Failure` with its code and details. Every screen whose
logic is [shared](screens.md) takes it from the core: `core/ScreenLogic.ets` calls it, `model/ScreenStore.ets`
keeps what it said, `model/Flows.ets` opens and closes the screens, and `components/` draws them. The stateless
core stays for the keyboard's layouts, QR codes from the camera and the core's version. Its
protocol OS identifier is `harmonyos`. One page, `pages/Main.ets`, holds Start or Home, and everything else opens
over it (`components/Covers.ets`, `model/Places.ets`).

- **Keys (`cpp/keys.cpp`, `ets/core/Keys.ets`):** P-256 keys in HUKS inside the TEE (level
  `hardware`), and the AES key of the [group owner's keys](bus-owner.md#on-a-phone). The owner's
  key requires User Authentication Kit
  (face, fingerprint, or PIN at ATL3) with a 30-second auth timeout (`tokenReuse = 25` s) so
  multi-signature operations prompt once. The key that wraps the engine folder's local key
  (`EngineConfig.folder_key`, `Keys.folderKey`) is 32 random bytes in `${filesDir}/folder-key`,
  sealed with AES-256-GCM by the HUKS key `cbb-folder` that never leaves the TEE. When HUKS has no
  `cbb-folder` any more, a new key takes its place, and the engine gives the reason `key_lost`; a
  file that does not open for another reason is never replaced.
- **Clipboard and Share (`common/Clipboard.ets`, `common/Share.ets`, `shareextability/`,
  `model/ShareQueue.ets`):** Incoming copies write freely while in the foreground (secrets set
  `ShareOption.LOCALDEVICE` and clear on TTL if unchanged). Reading the clipboard uses the system
  `PasteButton` (the app does not request `ohos.permission.READ_PASTEBOARD`). Opening the app uses
  `pasteboard.on('update')` change counts to apply the opening rule; tapping `PasteButton`
  swaps the clipboard. **Share > CBB** (`ShareExtAbility`, `pages/ShareSheet.ets`) queues text
  and links in `${filesDir}/share-queue/` (`ShareQueue.ets`, each item's
  `item.json` written last), as the iPhone's Share extension does; the app sends the queue the next
  time its engine starts, and the sheet says so. Images and files go into the outbox, and the app asks which device gets
  them ([Files](#files-on-phones-and-tablets)). A text waits on the sheet for **Send** or **Send as
  a secret**; the app's shortcut **Send as a secret** (`shortcuts_config.json`, action `secret`)
  swaps the clipboard as the paste button does, its text going as a secret. A copy whose share
  option is not cross-device goes as a secret.
- **QR codes (`common/Scan.ets`, `components/QrView.ets`):** Scan Kit reads the codes of joining devices,
  invitations, and recovery sheets. `QrView.ets` renders QR codes from core modules for **Add a
  device**, **Send an invitation**, and the recovery sheet.
- **Remote paste (`components/PasteForm.ets`):** Sends pasted or typed text (with optional Enter
  and secret flag) and up to 20 picked files (`DocumentViewPicker`) to a device that takes remote paste now, as the command `paste`.
- **YubiKey (`common/YubiKey.ets`):** Connects the engine's card steps to NFC reader mode
  (`ohos.permission.NFC_TAG`, IsoDep, transport `apdu`) and USB-C CCID devices (`usbManager`,
  `setCard` bulk flag, transport `ccid_bulk`) for writing the recovery key and for opening it when the group moves
  (`components/RecoveryView.ets`, `components/MoveView.ets`).
- **Outside the app (`widget/`, `insightintents/`, `model/Live.ets`):** Form Kit home-screen widget
  **Sync clipboard** (`SyncCard.ets`: sync button plus sync-toggle/online-count row), app-icon
  long-press shortcut, Intents Kit (`SyncClipboard` and `ToggleSync`), and Live View (`Live.ets`:
  adding a device, over the internet, and quick-sync result; requires Huawei Live View approval).
  The app's ability is exported, so it turns sync off or on only for a tap that carries the random
  token kept with the widget's state (`common/Widgets.ets`); a sync from anywhere sends only to
  the user's own group, after the system lets the app read the pasteboard.
- **Bluetooth LE keyboard (`model/Keyboard.ets`, `components/KeyboardPage.ets`):** Serves HID over GATT via
  `@kit.ConnectivityKit` (`ble` GATT server and advertising) using core report maps and reports,
  typing the clipboard on `PasteButton` tap. Omits the report-mode LED output characteristic (`2a4d`
  ref `0002`) because HarmonyOS indexes characteristics by UUID alone, while keeping `BOOT_OUTPUT`
  (`2a32`).
- **Background (`entryability/EntryAbility.ets`, `module.json5`):** Requests a
  `MULTI_DEVICE_CONNECTION` continuous task while the member runs, falling back to
  `requestSuspendDelay` if unavailable.
- **Push (`model/Push.ets`):** **Notify me when the app is closed** in the settings is off until the person turns it on.
  Then the app gives the token of Huawei's Push Kit, with the language of the app, to the engine whenever the engine
  runs a group ([`host.push`](api.md#what-the-host-tells)). HarmonyOS [starts a closed app](wake.md#a-device-wakes-a-phone)
  for no push: it shows *New in your group. Open the app.*, which the service sends in that language, and the app takes what
  waits once the person taps it. Why it does not work stands under the switch. When the phone leaves its group,
  Push Kit forgets the token. On phones Huawei offers Push Kit in mainland China only.
- **Notifications and errors (`model/Events.ets`, `core/Errors.ets`, `model/Bugs.ets`):** Posts
  local notifications for 3 event kinds (devices joined/removed, admin changes,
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
- **Actions:** As on Wear OS, the watch changes nothing in the group yet.

## Releasing the Android app

Each release publishes `cbb-X.Y.Z.apk` (`full` flavor), `cbb-fdroid-X.Y.Z.apk` (`fdroid` flavor),
and `cbb-wear-X.Y.Z.apk` (Wear OS), signed with the project's release key, and builds the store bundles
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
  for Wear OS, `firebase-messaging` (`src/full/kotlin/tools/cbb/PushPlatform.kt`) for FCM
  push, and self-update (`BuildConfig.STORE` empty, with installer permissions in
  `src/full/AndroidManifest.xml`).
- **`play` (`cbb-play-X.Y.Z.aab`, for Google Play):** The full build's code (`src/full/kotlin`) and
  services (`src/play/AndroidManifest.xml`) without self-update or installer permissions, which
  Google Play forbids (`BuildConfig.STORE = "com.android.vending"`). Google Play signs it with its
  own key.
- **`fdroid` (`cbb-fdroid-X.Y.Z.apk`):** Contains no Google Play services or Firebase dependencies.
  Uses a no-op `WatchLink` (`src/fdroid/.../WatchLink.kt`), UnifiedPush
  (`org.unifiedpush.android:connector` in `src/fdroid/.../PushPlatform.kt`) for push, and
  `BuildConfig.STORE = "org.fdroid.fdroid"` with no installer permissions. RuStore takes its
  bundle, `cbb-rustore-android-X.Y.Z.aab`, which RuStore signs with its own app signing key.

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
  - Apple String Catalogs (`*.xcstrings`) for iOS, ShareExtension, Watch,
    Widgets, InfoPlist, and macOS.
  - Android XML (`apps/android/app/src/main/res/values*/strings.xml` and `apps/android/wear/...`).
  - Qt translation files (`apps/silica/translations/cbb-<language>.ts`).
  - HarmonyOS resources (`apps/harmony/{entry,wearable}/src/main/resources/*/element/string.json`).
  - Tray app JSON (`apps/desktop/frontend/l10n/<language>.json`).
  - Linux app JSON (`desk/texts/<language>.json`).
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

`go run ./tools/strings -lint` enforces wording in CI:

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

- **Twelve themes** defined in `apps/design/tokens.json`: **Chalkboard** (`board`, default—matching
  the website), **Blueprint**, **Precise**, **Glass**, **Soft**, **Swiss**, **Hardware**,
  **Art Deco**, **Liquid Glass**, **Terminal**, **Retro**, and **Paper**.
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

- `apps/ios/` — iPhone, iPad, Apple Watch, Widgets and ShareExtension
  (SwiftUI). `project.yml` generates `CBB.xcodeproj` via XcodeGen (not committed).
  `apps/ios/CBBKit/` wraps the Rust core; its tests run on Linux as well.
  `project.yml` declares `_cbb._tcp`, which the core searches for through Bonjour, in
  `NSBonjourServices`, with `NSLocalNetworkUsageDescription`.
- `apps/android/` — Gradle project (Kotlin, Compose) containing `kit` (JVM protocol/FFI wrapper),
  `shared` (tokens, glyphs, `WatchState`), `app` (`full` and `fdroid` flavors, phone/tablet/TV), and
  `wear` (Wear OS). Reproducible F-Droid recipe lives in `packaging/fdroid/`.
- `apps/silica/` — Aurora OS 5, Aurora OS 4, and Sailfish OS app (Qt 5.6, Silica QML, C++ over
  `ffi/`), with platform-specific keystore and shell layers in `src/platform/` and per-target RPM
  specs in `packaging/`. Its tests run on the computer, with a stand-in for Silica (`tests/qt`).
- `apps/harmony/` — HarmonyOS 5 and later phone/tablet app (`entry/`) and watch module
  (`wearable/`) in ArkTS/ArkUI over a Node-API C++ wrapper (`entry/src/main/cpp/`), with
  account-free ArkTS checking (`check.sh`) and Node.js logic tests (`nodetest/`).
- `apps/macos/` — macOS menu bar and desktop app (SwiftUI), generated from `project.yml` via
  XcodeGen.
- `apps/linux/` — Linux app (Rust, GTK 4 and libadwaita), a workspace of its own, over `desk/`.
- `console/` — the app for the terminal (`cbb ui`), a part of `cbb`, over `desk/`.
- `apps/desktop/` — the window that the Windows and Linux apps replace (Go, Wails 3), a standalone Go module.
- `apps/design/` — Shared design tokens (`tokens.json`) and master icons (`icon/light.png`,
  `icon/dark.png`, `icon/aurora.svg`, `icon/tray/*.svg`):
  - `go run ./tools/tokens` generates `apps/ios/CBB/Theme/Tokens.swift` (shared with macOS),
    `apps/android/shared/src/main/kotlin/tools/cbb/Tokens.kt`, `apps/desktop/frontend/tokens.js`,
    `desk/src/look/tokens.rs`,
    and HarmonyOS default-theme color resources
    (`apps/harmony/entry/src/main/resources/{base,dark}/element/color.json` and
    `apps/harmony/wearable/src/main/resources/base/element/color.json`).
  - `go run ./tools/icon` generates launcher icons for iOS (light and dark), Apple Watch, macOS,
    Android adaptive foreground, HarmonyOS (app, phone, watch), Windows and Linux; menu bar template SVGs for macOS
    and symbolic SVGs, white/black PNGs, and white/black ICOs in `apps/desktop/trayicon/`, `apps/linux/tray/` and the Windows app; and the
    ZX Spectrum Next logo.
- **YubiKey recovery integration (`host.card`; [protocol.md](protocol.md), section 9, "The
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
    CryptoTokenKit (`TKSmartCardSlotManager`) for USB-C. Where there is no NFC, as on an iPad, the
    texts name the USB-C port alone.
  - **Aurora OS (`Member::send`):** USB-C only, through the system `pcscd` socket, which the core
    opens itself (transport `pcsc`).
- Shared user-facing terminology lives in [the glossary](reference/glossary.md) and
  `apps/l10n/terms.json`; the wire protocol is specified in [protocol.md](protocol.md).
