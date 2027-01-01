<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The app scenario

For developers of every Connect Beyond Borders app and of the console `cbb`: what a person sees
and does on any device, screen by screen. The app API ([api.md](api.md)) follows from this page,
and the apps only draw what it says. How each app is built is in [App specification](apps.md);
what each platform may do differently is in [Platform parity](parity.md).

## Rules

- **One scenario on every platform.** Screens are named by what they do, not by iPhone, Android or
  the tray. A platform chooses its native form (a sheet, a window, a page), never the contents or
  their order.
- **The screen draws the engine's state.** Everything a screen shows comes in one snapshot of the
  state. The app computes nothing and polls nothing.
- **A button is an engine action.** For every button the engine says whether it may be pressed
  and, if not, why. The reason is a code; its text comes from the shared catalogue
  (`apps/l10n`).
- **The engine shows the waiting.** After a press the button shows "Waiting for NAME…" until the
  device answers. The outcome or the error arrives in the state. The engine also runs a cancel:
  the app only asks for it.
- **Differences only through capabilities.** A branch depends on what the device can do (camera,
  hardware key, kind of device), never on the platform's name.
- **Extensions by request.** A platform adds something of its own only when it cannot do
  otherwise or its system requires it. The request names the scenario row, and the difference is
  recorded in [Platform parity](parity.md).
- **Words from the glossary.** One name on every platform: "This device", "Main device", "Local network", "Internet" ([glossary](reference/glossary.md)). Buttons name an action and never ask
  the person a question.
- **The console is an implementation too.** The console `cbb` follows the same scenario with the
  same row numbers: each row has a command, and the scenario tests run on it as well.
- **The reason only on request.** When sync does not work, Home shows only a small symbol. The
  explanation opens only when the person taps it; Settings has no such screen, on every platform.

What holds on every screen (the entry into the app, waiting, errors, online) and how the kinds of devices differ is in
[What every screen has in common](scenario-common.md).

Rows are numbered by the screen's code and a number, for example **HM4**. The API, the tests and
requests for differences refer to these numbers. A number that was removed is never used again.

## Capabilities

Branches depend only on these capabilities. The device tells the engine about them at start, and
the screen reads them from the state.

| Capability | What it changes | Who has it |
|---|---|---|
| Kind: phone, tablet, computer, watch, small device | The layout; the same on every kind | everyone |
| Screen | Without one, the scenario runs in the console `cbb` with the same steps | not small devices or servers |
| Camera | Phones and tablets open the camera at once on JN and AD; their own code by "Show QR Code". Every other kind, a computer among them, shows its own code (JN) or the window (AD) at once, and has "Scan QR Code" only when a camera physically exists | phones, tablets, some computers |
| Hardware key with human confirmation | May create a group or become the main device | Secure Enclave, Android Keystore with biometrics, HUKS, TPM, YubiKey |
| Key in a file | A computer makes a group only after the person agreed to a file (CR1), a phone makes none; "Make it an admin" says what such a key means before the yes | Linux without a TPM, Aurora OS 4, Sailfish OS |
| Remote paste and quick actions | The device card has "Paste on NAME" and actions | computers, small devices |
| Own internet access | Without it: works through its paired device | watches without their own network |
| Clipboard in the background | Without it: sync when the app opens and with one tap from outside | phones |
| Push notifications | The notifications item in Settings | phones, watches |

## Screens

The scenario has 20 screens. A screen's code starts its row numbers.

| Code | Screen | Opens from | Who sees it |
|---|---|---|---|
| ST | Start | launch without a group | everyone |
| CR | Create a group | ST | devices with a hardware key |
| JN | Join | ST | everyone |
| JI | Join by invitation | ST, a link, a file | everyone |
| HM | Home | launch in a group | everyone |
| AD | Add a device | HM, a notice | the main device; admins, whose codes go to it |
| IN | Send an invitation | HM | the main device |
| DC | Device card | HM | everyone; actions by rights |
| FL | Files | HM, a notification | phones and tablets, for what comes; who sends, for what goes |
| SF | Send files | Share | phones and tablets |
| PS | Paste on a device | DC | admins, for devices that take remote paste |
| WH | Why it does not sync | HM, while CBB is off or there is a reason | everyone |
| SE | Settings | ST, HM | everyone |
| AV | Advanced settings | SE | everyone; some rows by rights |
| MV | Move the group to this device | AV, ST | a device with a hardware key that is not the main device, or in no group |
| LV | Leave the group | SE | everyone |
| NT | Group notices | over HM | everyone |
| GC | Copies of the group | SE | the main device |
| SV | Server | SE, WH, a link | everyone; the main device changes it |
| OS | Outside the app | the system: widget, shortcut, Share | phones, watches |

## Screens and rows

Each screen is described the same way: what it shows, then numbered rows "press or event: what
happens".

### ST. Start

Shows: the name, three actions, a small "Restore a group", the settings button. If the device was removed from its group,
or the group was closed, one line says so at the top, also after a restart.

| Row | Press or event | What happens |
|---|---|---|
| ST1 | Launch, no group | ST opens |
| ST2 | Launch, in a group | HM opens |
| ST3 | "Create a group" | CR. The button exists only with a hardware key |
| ST4 | "Join a group" | JN, after the "Before you join" sheet |
| ST5 | "Join with an invitation" | JI, after the "Before you join" sheet |
| ST6 | Settings | SE, only look, language and About |
| ST7 | A join or invitation link opened | JN or JI with the code filled in |
| ST9 | "Restore a group" | MV in no group: the recovery key, without joining the group first (MV9) |

### CR. Create a group

Shows, step by step: human confirmation, the recovery key, done.

| Row | Press or event | What happens |
|---|---|---|
| CR1 | The screen opens | The system asks for a face, a finger or a passcode; the engine makes the main device's key. A computer without hardware for it asks first: "Keep the group's keys in a file?", and "Cancel" leads back to ST |
| CR2 | Confirmation refused | Back to ST, no group, one line with the reason |
| CR3 | The key is made | The recovery key, shown once: a QR code and the text as a grid of four rows of four groups of four characters, the same grid it is typed into later (MV1). "Write on a sheet" and, with a YubiKey, "Write to YubiKey" |
| CR4 | "Done", then "I kept it" | The group is made, HM opens |
| CR5 | Close before CR4 | A warning that the key will not be shown again; on agreement the group is made without a saved key, and HM keeps a notice |
| CR6 | The group is made, on HM | Nothing is offered and nothing opens by itself. The "+" button is highlighted once, until its first press or until the app closes, and never again |
| CR7 | CBB stopped between CR3 and CR4 | Back to ST, no group; one line says to destroy the recovery key and begin again |

### JN. Join

Shows: on a phone or tablet, the camera at once, a field for a link, and "Show QR Code",
which opens the device's own code (a QR code and eight digits); on every other kind of device the own
code at once, with "Scan QR Code" only when a camera exists. Before the screen, once, the "Before you join" sheet: from the join on, everything is
allowed on this device, and each permission turns off in Settings.

| Row | Press or event | What happens |
|---|---|---|
| JN1 | Sheet: "Continue" | JN opens |
| JN2 | Sheet: "Cancel" | Back to ST |
| JN3 | Sheet: "Don't show again" | The sheet no longer appears on this device |
| JN4 | The screen opens on a device that is no phone or tablet, or without a camera, or "Show QR Code" | The own code shows (a QR code and eight digits), and from now on the main device can find this one. On a phone or tablet with a camera, before the press, no code shows and nobody finds the device |
| JN5 | The main device scanned the code | "Confirm on the main device", and after "Add" there JN9 |
| JN6 | "Scan QR Code" | The camera; the main device's code leads to JN5 |
| JN7 | The eight digits were typed on the main device | As JN5 |
| JN8 | Other digits were typed on the main device, or their time is over | One line with the reason in place of the digits, and "Show new digits", which alone shows other ones; the QR code stays |
| JN9 | The join succeeded | HM; the device is a member, everything allowed |
| JN10 | The main device said no, is out of reach for two minutes, or did not answer to its code for five | One line with the reason; "Try again" shows a new code |
| JN11 | Back | ST, nothing written |

### JI. Join by invitation

Shows: how to get the invitation, then the confirmation, then the key's fingerprint.

| Row | Press or event | What happens |
|---|---|---|
| JI1 | Scan, paste text or open a file | The invitation is read |
| JI2 | The text is no invitation, or its time is over | One line with the reason; the screen stays. JN takes an invitation too, and goes on with JI3 |
| JI3 | The invitation is read | "Join only with an invitation you asked for": "Join" and "Decline" |
| JI4 | "Decline" | ST, nothing sent |
| JI5 | "Join" | "Joining…" and the key's fingerprint, to read to the one who invited. It waits for a main device that sleeps, until the invitation ends |
| JI6 | The person at the main device accepted | HM |
| JI7 | They refused, the invitation is over or used, or the server does not answer | One line with the reason of its own for each, and "Try again": with the same invitation when only the server did not answer, else with another one |

### HM. Home

Shows, top to bottom: how many devices are online and two switches beside it, the globe for
"Internet" and the power symbol for CBB on this device, each only on or off, struck through while
off; one group notice, if any; the last copy received; the devices as tiles, this
device first, a tile's icon bright while the device is online and dim while it is not; at the
bottom the connection symbol, always, a legend that names only the marks the tiles show (main
device, admin, muted); the "+" button for the main device and admins. Files that came and files on
their way stand over the devices (FL).

| Row | Press or event | What happens |
|---|---|---|
| HM1 | The app opens or comes back | The clipboard changed since last time: the copy goes to the group. It did not: the group's current copy is taken |
| HM2 | A copy arrives while the app is open | The copy is on the clipboard; the last-copy line is updated |
| HM3 | "Copy" on the last-copy line | The copy is on the clipboard |
| HM4 | The copy's lifetime ends | The last-copy line goes; a secret is always hidden |
| HM5 | CBB off | Sync is off until the person turns it on, over the internet too; "Internet" keeps its position and is disabled |
| HM7 | CBB on | Sync is on; "Internet" is as it was and can be pressed |
| HM8 | "Internet" on for the first time | One consent question; "Yes" turns it on, "No" leaves it off |
| HM9 | "Internet" on or off | The state changes; if connecting fails, the connection symbol shows trouble |
| HM10 | Tap on a tile | DC of that device |
| HM11 | Corner of another device's tile (admin) | Mute or unmute; the tile shows the new state at once and returns on refusal |
| HM13 | "+" | AD |
| HM14 | "+", menu: "Send an invitation" (main device) | IN |
| HM15 | The connection symbol while CBB is off or something is wrong | WH; in the other two states it is no button |
| HM16 | Settings | SE |
| HM17 | Close a group notice | It no longer shows on this device; the next one shows |
| HM18 | A device comes online or goes | The tile's icon and the count change; "offline" after a delay, without blinking |
| HM19 | The group stopped | One card over the tiles with the reason and one action |
| HM20 | Tiles reordered, sets | The order and the sets are kept; this device does not move |
| HM22 | The exchange changes | The connection symbol is one of four, in this order: CBB is off (Wi-Fi in a red prohibition sign); a reason of WH that stops or warns (Wi-Fi with a red "!"); "Internet" is off (a yellow house); else all is well (green signal bars) |

### AD. Add a device

Shows: on a phone or tablet with a camera, the camera at once and "Show QR Code"; on every other
kind of device, or without a camera, the window at once with a QR code, and "Scan
QR Code" only when a camera exists. A field takes the eight digits that the new device shows: digits
go only this way, never from the group to the new device. The window lives 5 minutes.

An admin starts adding a device, and the person at the main device decides (AD13 to AD21). The screen of an admin
shows no code of its own, only the camera, the field and "The code goes to MAIN: confirm the device there." Only the
main device sends invitations.

| Row | Press or event | What happens |
|---|---|---|
| AD1 | The screen opens on a phone or tablet with a camera, or "Scan QR Code" | The camera is open |
| AD2 | The joining device's code is scanned, or its eight digits typed | "Looking for the device…", then "Add NAME?" and under it what the device says of itself: its kind and where its key is |
| AD3 | "Add" | Human confirmation, then "Waiting for NAME…" |
| AD4 | "Cancel" in AD2 | The new device hears that it was refused; the camera again, or without one "Open again" |
| AD5 | "Show QR Code", or no camera | The window: QR code, time left |
| AD6 | The device joined | "NAME joined", the screen closes to HM, the tile is there |
| AD7 | The digits are not those of the new device | One line: they do not match, press "Show new digits" on the new device; the field takes the next ones |
| AD8 | The window's time ran out | The window closes, "Open again" |
| AD9 | Human confirmation refused | One line with the reason; the screen stays |
| AD10 | Close | The window closes, HM |
| AD11 | A code not from CBB, or of another group | One line with the reason; the camera stays |
| AD12 | As AD5, on a computer that is on a network that is none of the group's | One line that new devices there cannot find it, and "Trust this network", after which another code shows. On no other network, no code shows |
| AD13 | Admin: the code of a new device is scanned, or its digits typed | Human confirmation at once, then the code goes to the main device. Not confirmed, or the device has nothing to ask with (no screen lock): one line with the reason and "Send the code"; the code went nowhere |
| AD14 | Admin: the main device is not connected | "Open CBB on MAIN."; the code goes once it is there, within 5 minutes |
| AD15 | Admin: the main device has the code | "MAIN is looking for the new device…", then "Confirm NAME on MAIN." |
| AD16 | Admin: the person at the main device added it | As AD6 |
| AD17 | Admin: they said no, the time ran out, the digits are others, or a device is being added there already | One line with the reason; another code can be given at once. For every trouble with the network the line is the same, after the 5 minutes |
| AD18 | Admin: close | HM. The code stays with the main device; AD opened again shows how it stands |
| AD19 | Main device: an admin's new device asks | A notice, "NAME asks to join the group. Forwarded by ADMIN.", with "Answer", which opens AD with the question; so does "+" |
| AD20 | Main device: that question | "Add NAME?", "Forwarded by ADMIN", and what the device says of itself; "Add" as AD3. "Don't add" tells the new device and the admin, then HM. Where a yes also lets the next devices of that admin in without a question, a line says so |
| AD21 | Main device: close that question | HM; the notice stays until the 5 minutes are over |
| AD22 | The code of the paired watch is scanned, or its digits typed, or "Add Apple Watch" pressed in SE, on a phone that is the main device | "Waiting for the watch…", then human confirmation at once, as AD3: whoever gave the code has answered already |
| AD23 | The code of a watch that is not this phone's own, or the phone is not the main device | One line with the reason; the screen stays |
| AD24 | Admin: its rights are taken while the screen is open | One line that only the main device and admins add devices; the camera and the field go |

### IN. Send an invitation

Shows: the invitation's QR code, "Share file", a lifetime of one hour. "Internet" must be on, and the
server of the group connected.

| Row | Press or event | What happens |
|---|---|---|
| IN1 | The screen opens, the server connected | The invitation is made and shown. With a server of the group's own: one line that its secret path is in it |
| IN2 | The screen opens, "Internet" off or no server | One line with the reason and what to do; no invitation |
| IN3 | "Share" | The system's sheet with the invitation file |
| IN4 | A device arrives with the invitation | Its name, kind and key fingerprint, and "Accept NAME?", until the person answers |
| IN5 | "Accept" | Human confirmation; the device is in the group, HM |
| IN6 | "Decline" | The device is refused and the invitation is over: one line that says so, and "Try again" for a new one |
| IN7 | Time runs out, or close | The invitation is void, HM |

### DC. Device card

Shows: the symbol, the name, online or not, marks (This device, Main device, Admin,
Muted until…), one line "system, version, where the keys are". Below, the buttons the engine
allows for this device now; an action that is possible but waits for something is grey with the
reason. Under the buttons, "More": kind, role, MAC, copies, over the internet, last online,
device ID.

Renaming, removing and the admin rights are on the main device alone; other devices do not show these
buttons.

| Row | Press or event | What happens |
|---|---|---|
| DC1 | "Rename" (main device) | A name field; after confirmation "Waiting for NAME…", then the new name |
| DC2 | "Mute" | Menu: for an hour, for 8 hours, until tomorrow, until I turn it on; the "Muted until…" mark at once |
| DC3 | "Unmute" | The mark goes at once; on refusal it returns with the reason |
| DC4 | "Paste on NAME" | PS |
| DC5 | A quick action from the list | Human confirmation; restart and shut down ask twice; "Waiting for NAME…", then "Done" or the reason |
| DC6 | "Make it an admin" (main device) | Of a device with its key in a file, a line that whoever copies the file can act as this admin. Human confirmation, "Waiting for NAME…", then the "Admin" mark and "Remove admin rights" |
| DC7 | "Remove admin rights" | The same, the other way |
| DC8 | "Send files" | A menu: photos and videos, or files and folders. What the person chooses goes to NAME, which saves it, without another question (FL10). The button shows for a device that takes files |
| DC12 | "Remove from the group" (main device) | One question, human confirmation; the tile goes, the card closes to HM |
| DC13 | The device refused | Instead of "Waiting…" one line: what is off on NAME and where to turn it on there |
| DC14 | The device did not answer in time | Instead of "Waiting…" the line "NAME did not answer", the state as before |
| DC15 | While "Waiting…" runs | The card's buttons are disabled, except "Cancel"; the action cannot be repeated. "Cancel" exists when the action has a reverse and this device may do it |
| DC16 | The device went offline | Actions that need its answer are grey with the reason "offline" |
| DC17 | Tap on the device ID | The ID is copied |
| DC18 | The card of this device | No actions on another device, and no "Local network" switch: there is one, at the top of Home. |
| DC19 | Close | HM |
| DC20 | "Cancel" while waiting | The waiting ends at once; the card shows the earlier state and "Cancelling…". If the device did carry out the action, the engine sends the reverse by itself; if it did not within 30 seconds, it sends nothing. The mark goes when the earlier state is confirmed |
| DC21 | The reverse after a cancel failed | "Cancelling…" goes; the card shows what is true, with one line giving the reason; the reverse button is available |
| DC22 | "Ask again" (main device, on an admin whose devices come in without a question) | Human confirmation; the main device asks about the next device that this admin brings |

### FL. Files

Shows, on HM: a card for files that came, "Files from NAME" with how many they are and how large; a card for
files on their way, here or to another device, with how far they are; a card for files that did not go,
with the reason. A card that is pressed opens the files: a list with their pictures and the buttons
below it.

| Row | Press or event | What happens |
|---|---|---|
| FL1 | Tap on "Files from NAME", or on the notification | The files open |
| FL2 | "Save to Files" | The system asks where. Once they are there, CBB keeps them no longer and the screen closes. Who leaves the system's sheet loses nothing |
| FL3 | "Save to Photos" | The same with the photo library. The button shows where all files are images or videos |
| FL4 | "Share" | The system's sheet. The files stay until they are saved or deleted |
| FL5 | "Delete" | One question; then the files are gone |
| FL6 | Close | The files go on waiting, also over a new start of the app |
| FL7 | Files come | Their card shows; a notification says so while the app is not open |
| FL8 | Files are on their way | The card with the name and how far they are; it goes once they are there |
| FL9 | The other device did not take them, or went away | The card says why, with "Send again" and "Do not send" |
| FL10 | Files chosen on DC, or dropped on a tile | They go to that device; several lots can be on their way at once. On a tile of a device that takes remote paste they are pasted instead (PS3) |

### SF. Send files

Shows: what was shared (names, how many, how large) and the devices that take files; one that is
offline is grey with the reason.

| Row | Press or event | What happens |
|---|---|---|
| SF1 | CBB opens after images or files were shared to it (OS3) | The screen opens, once for each time the person shared |
| SF2 | A device | The files go there (FL8), and the screen closes |
| SF3 | "Do not send" | The files are erased |
| SF4 | A device comes online or goes | The list changes at once |

### PS. Paste on a device

Shows: a text field (empty means "take the clipboard"), switches "With Enter" and "As a secret",
a choice of images and files, the "Paste" button.

| Row | Press or event | What happens |
|---|---|---|
| PS1 | "Paste" with text | Human confirmation, "Waiting for NAME…", then "Pasted" |
| PS2 | "Paste" with an empty field | This device's clipboard text is taken |
| PS3 | Images or files chosen | They go instead of the text, up to 100 MB; the progress shows |
| PS4 | The device refused | One line: what is off on NAME and where to turn it on (paste, Enter, console) |
| PS5 | The device is locked or did not answer | One line with the reason; the text stays in the field |
| PS6 | Close | DC |

### WH. Why it does not sync

Shows: the main reason large with one action, the other reasons smaller below. The engine makes
the list and its order. The screen exists only while there is a reason of level "stop" or
"warning".

| Row | Press or event | What happens |
|---|---|---|
| WH1 | Reason "sync is off" | "Turn on", then HM7 |
| WH2 | Reason "nobody on this network" | "Turn on Internet", then HM8 |
| WH3 | Reason "the server does not answer" | The text; for a server of the group's own its address, and "Server": SV |
| WH4 | Reason "a new network" (computer) | "Trust this network", confirmed by the system |
| WH6 | Reason "the group's data on this device is damaged" (main device) | "Bring the group back": MV with the recovery key. On another device the text and "Leave the group" (WH12) |
| WH7 | Reason "an update is needed" | The update button, where the system allows it |
| WH12 | Reason "this device was away for too long" | The text: leave the group here, and add this device again; "Leave the group": LV |
| WH11 | Reason "the group was closed" (main device) | The text: leave the group here when the others have all been on |
| WH8 | A reason went | Its line goes; when the last one goes, the screen closes to HM and the symbol on HM goes |
| WH9 | "Show error details" is on | Under each reason its code and detail |
| WH13 | On a watch that its phone is not near | Its way over the internet comes first, as it has no other: that the internet is off for it, or why the server does not answer, also that its certificate is none that the watch takes. While it connects, no reason says that it meets nobody |
| WH10 | Close | HM |

### SE. Settings

Shows: look (light, dark, theme), language, "Turn on notifications" (only while the system does
not allow them), the watch (with a paired watch), on the iPhone "Add the Back Tap shortcut" until
the shortcut first runs, the "Advanced settings" switch, "Leave the group", About.

| Row | Press or event | What happens |
|---|---|---|
| SE1 | Look or theme | Changes at once, kept on the device |
| SE2 | Language | Changes at once |
| SE3 | "Turn on notifications" | The system's permission prompt; once allowed, the item goes. If the person refused before, the system's settings open on CBB's page. Notifications turn off in the system's settings; then the item shows again, and the group no longer wakes this phone |
| SE4 | "Approve with Apple Watch" | Human confirmation; the watch may approve; on failure one line with the reason |
| SE6 | "Advanced settings" on | AV appears |
| SE7 | "Leave the group" | LV |
| SE8 | Seven taps on the version | "Show error details" appears |
| SE9 | "Show error details" | Under each error message its code and original text |
| SE10 | Close | HM or ST |
| SE11 | "Add the Back Tap shortcut" (iPhone) | The system's share sheet hands the shortcut to the Shortcuts app; the line under it names the way to Back Tap in the system's settings. The gesture works as OS1: with the app open silently, with the app closed with the banner "Done" |

### AV. Advanced settings

Shows: "Notify me when" (a switch per kind of event); on a computer "Paste from other devices"
with "Enter and line breaks", "Quick actions"; "Size of files" (on the local network, over the
internet); on the main device "Group" (copy
lifetime, secret lifetime, "Require attestation") and "Admins" ("Add without asking"); "Move the group to
this device" (a device with a hardware key that is not the main device).

| Row | Press or event | What happens |
|---|---|---|
| AV1 | An event switch | Kept on the device |
| AV2 | "Paste from other devices" (computer) | The system confirms; the switch changes; on a Mac also the Accessibility prompt |
| AV3 | "Quick actions" (computer) | The list of actions with switches; "Turn all off" |
| AV5 | Copy lifetime, secret lifetime | Human confirmation; the new value for the whole group |
| AV6 | "Require attestation" | Human confirmation; when the group's rules refuse, one line with the reason |
| AV7 | "Add without asking" | Human confirmation; the devices that admins bring join without AD there. The main device asks once about each admin. Not for an admin with its keys in a file, and not where the owner key is in the chip: the switch is off with the reason under it |
| AV8 | "Size of files": "On the local network", "Over the internet" | The most that this device sends or takes at once, from 25 MB to 1 GB. Kept on the device; a refusal is said under the row |
| AV12 | "Move the group to this device" | MV |

### MV. Move the group to this device

Shows, step by step: the recovery key, the devices after the move, the new recovery key, the
confirmation. Opened from ST in no group, it restores the group on this device (MV9).

| Row | Press or event | What happens |
|---|---|---|
| MV0 | The screen opens | The key is asked for (MV1). A computer without hardware for the group's keys asks first whether they may lie in a file, as CR does. When nothing begins, one line with the reason and "Try again". When the engine stops on the way, the screen says so and goes on where it was once the engine is back; if the engine forgot the steps, it says that the group did not move and begins again |
| MV1 | Scan the sheet, type the text, or hold a YubiKey to the phone. The text goes into the same grid as on the sheet: four rows of four groups of four characters. The cursor moves to the next group by itself, letters become capitals, and a key pasted from the clipboard as one line into any cell spreads over all groups, with spaces, line breaks or none | The recovery key is taken |
| MV2 | The key does not fit | One line with the reason; the step stays |
| MV3 | The key is taken | "Looking for a copy of the group…", then the devices in the newest copy, with the time it was made and the device that had it. Each stays or is removed; the old main device is not marked. This device is in the list without a choice, also when it was in no group. When a device in reach knows of a later state of the group, a warning says that a removed device may be in the list again. No copy: one line with the reason and what to turn on, the step stays |
| MV4 | Mark or unmark a device | The device is removed or stays in the same operation |
| MV5 | "Continue" under the devices | The group's new recovery key, as in CR, with "Print", a YubiKey and "Leave without saving". Nothing is written yet |
| MV6 | The new key is kept, or left without | Human confirmation; this device becomes the main device; HM with the new rights and buttons, the list of devices with the request to check it, and one line on the recovery key that was used: keep it until another phone or computer of the group has the new copy, then destroy it. When the group changed meanwhile, the devices are shown again with the reason, and "Make this device the main device" (on the iPhone "Make this device the main device") under them does the same; the new key stays as it is |
| MV7 | Cancel at any step before the confirmation | AV or ST, both keys forgotten, nothing written |
| MV8 | The move reaches any other device of the group | The engine hands the app the whole state anew, not a change: who is the main device, who are admins, which devices remain, what each may press. Every open screen redraws at once, without a restart; running waits close with a reason; one group notice says the main device is now NAME. A device that was offline gets the same at its first contact |
| MV9 | In no group (ST9) | The same steps. The other devices get MV8. A watch cannot restore: it has no local network of its own |
| MV10 | "Add an earlier key" under the devices | For a main device that is lost after it took the group over with this very key: the recovery key that it made then is taken as in MV1, and the move goes on from there. The devices that it added are not in the list |

### LV. Leave the group

Shows: one question, then "Leaving the group…" or "Closing the group…" over the whole screen.

| Row | Press or event | What happens |
|---|---|---|
| LV1 | A plain device: "Leave" | The group's keys and files are deleted, the look settings stay; ST |
| LV2 | The main device, others present: "Close the group" | The question names them and says that the group ends for every device. After it, human confirmation; the devices that are on erase the group at once; this one stays in the closed group, and HM shows "The group was closed." with "Leave the group" |
| LV3 | The main device of a closed group: "Leave the group" | The question warns that devices that were off learn of the closing only from this device; then as LV1 |
| LV4 | Leaving or closing failed | One line with the reason; the group stays. When the closing waits only for its record, the line says that CBB finishes it by itself |
| LV5 | Cancel | SE |
| LV6 | The main device removed this one, or closed the group | This device erases the group by itself; ST shows "This device was removed from the group. It can join a group again." or "The group was closed. This device can join a group again." |
| LV7 | The main device's key for closing is gone for good | A second question: the group cannot be closed; with the recovery key another device goes on as the main one (left out when nobody kept that key); the others, by name, do not hear of the leaving and keep the group. "Leave without closing", then as LV1 |

### NT. Group notices

Shows: one notice at a time on HM, each with a close button. Dangerous ones (a stop) do
not close while their cause remains.

| Row | Press or event | What happens |
|---|---|---|
| NT1 | The main device changed | The notice names the new one and the old one; "It wasn't me" |
| NT2 | "It wasn't me" | The explanation: someone has the recovery key; "Leave the group", then LV |
| NT3 | A device left the group by itself | "NAME left the group", closable |
| NT4 | A computer refused a command because of its own switch | On that computer a notice with "Allow"; it turns the switch on after the system confirms |
| NT6 | A change of the main device is still arriving | A notice without a close button; it goes by itself |
| NT7 | This is the main device | Once "Lost your phone?": only the recovery key moves the group, so keep it apart from this device; a link to the guide, closable |
| NT8 | A device refused or did not answer, and the action's screen is closed | A notice with the device's name and the reason, closable. On success nothing shows: the tile shows the new state |
| NT9 | Close | It no longer shows on this device |
| NT10 | An admin brought a new device (main device) | "NAME asks to join the group. Forwarded by ADMIN", "Answer": AD asks about it. It goes with the answer, or once its time is over |
| NT11 | The group moved here, and no other device has its new copy | "Save the former recovery key too"; no button. It goes once another device has the copy |
| NT12 | Another device has the new copy, and a former recovery key still acts for the group | It names the device. For a sheet "The sheet is destroyed"; for a YubiKey its number, "Erase from the YubiKey" and "This YubiKey is gone". It stays until the person presses one |
| NT13 | Two main devices act for the group | The explanation, "Move the group": MV. It stays until one of them is left |
| NT14 | The key of a device was copied | "Another device uses the key of NAME too", "Open the device": DC, to remove it. It stays until then |
| NT15 | Nobody kept the recovery key (main device) | What is lost with this device, closable |
| NT16 | The group moved to a device with its key in the security chip | Each new device needs the person's yes from now on, closable |

### GC. Copies of the group

Shows, on the main device: each phone and computer of the group with its copy, "up to date", "out of
date" or "none", and a switch "Keep a copy". With the recovery key a copy brings the group back when
the main device is lost.

| Row | Press or event | What happens |
|---|---|---|
| GC1 | "Keep a copy" on | Human confirmation; the device gets a copy when it is on |
| GC2 | "Keep a copy" off | Human confirmation; the device erases its copy |
| GC3 | No other device has the present copy | The warning: if this device is lost, nothing brings the group back |
| GC4 | Nobody kept the recovery key | The text: the group has no recovery key, so a copy brings nothing back |

### SV. Server

Shows: the server of the group, "cbb.tools" or an address; whether it is connected, or why not; for
a link with a secret path the line that whoever knows the link can use the server.

| Row | Press or event | What happens |
|---|---|---|
| SV1 | The screen opens on a device that is not the main one | The same, and the line that the main device changes the server |
| SV2 | "Scan the QR code" or "Paste the link" (main device) | SV4 with the address; text that is no link of a server is refused with the reason |
| SV3 | "Back to cbb.tools" (main device with a server of its own) | SV4 |
| SV4 | "Change the server" | It says first that every device of the group goes there, one that is off once it meets the group. Human confirmation; then the new server, or why the group stays with the old one |
| SV5 | "Cancel" | Nothing changes |
| SV6 | A link `cbb://server?…` from the system | On the main device SV4; on another one SV1. The link alone changes nothing |

### OS. Outside the app

Shows: what the system offers: a widget, a shortcut, a quick settings tile, Share, a long press on
the app icon.

| Row | Press or event | What happens |
|---|---|---|
| OS1 | The widget, the "Sync clipboard" shortcut or a gesture that runs it | The device's clipboard and the group's copy swap places at once, without opening Home; a short "Done", nothing more. The copy goes to the group in the background; one not delivered by then goes at the next opening or background wake |
| OS2 | The quick settings tile | As "Local network" (HM5, HM7) |
| OS3 | Share, then CBB: "Send" | Text or a link goes to the group. Images and files go to one device: CBB keeps them and says to open it, where the person chooses the device (SF1) |
| OS4 | Share, then CBB: "Send as secret" | A text or a link, as a secret |
| OS5 | Long press on the icon: "Send as secret" | The clipboard goes as a secret |
| OS6 | Any of OS1 to OS5 without a group | ST opens |
| OS7 | The app is closed, and a device of the group needs this phone: files or pictures for it, a switch of it, a new device to confirm on the main device | One phrase shows, the same for all: "New in your group. Open the app." A tap opens the app, which takes what waits for it ([when a phone is woken](bus-exchange.md#waking-a-device)) |
| OS8 | A copy for the group, or an event of it, while this phone is not connected | Nothing wakes the phone and nothing shows. The next OS1 or opening takes the copy, unless it has expired, and shows the event |
| OS9 | The device is on another network, or woke up | Nothing shows. The app tells the engine (`host.network`), which checks its connections and makes new ones, so the next copy does not go into a dead one |

## The console

The console `cbb` runs the rows with commands ([cli](reference/cli.md)).

| Rows | Command |
|---|---|
| CR | `cbb new` (the recovery key as the grid, CR3) |
| JN, AD | `cbb pair` on the new device and on the main device or an admin, `cbb pair -code` |
| IN | `cbb invite`, `cbb pair -invite` |
| HM, WH | `cbb status` (devices, online, why it does not sync) |
| HM switches | `cbb sync on` / `off`, `cbb global on` / `off` |
| DC1 | `cbb rename NAME NEW-NAME` |
| DC2, DC3 | `cbb mute -on NAME`, `cbb unmute -on NAME` |
| DC4, PS | `cbb paste -on NAME` |
| DC5 | `cbb action -on NAME ACTION` |
| DC6, DC7 | `cbb admin NAME`, `cbb admin -revoke NAME` |
| DC12 | `cbb remove NAME...` |
| SE, AV | `cbb config`, `cbb ttl`, `cbb keys`, `cbb paste-receive`, `cbb action` |
| MV | `cbb recovery` |
| LV | `cbb leave`, `cbb leave -close`, `cbb leave -without-closing` |
