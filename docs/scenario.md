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

The scenario has 16 screens. A screen's code starts its row numbers.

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
| PS | Paste on a device | DC | admins, for devices that take remote paste |
| WH | Why it does not sync | HM, while CBB is off or there is a reason | everyone |
| SE | Settings | ST, HM | everyone |
| AV | Advanced settings | SE | everyone; some rows by rights |
| MV | Move the group to this device | AV, ST | a device with a hardware key that is not the main device, or in no group |
| LV | Leave the group | SE | everyone |
| NT | Group notices | over HM | everyone |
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
device, admin, muted); the "+" button for the main device and admins.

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
| WH3 | Reason "the server does not answer" | The text; with "Internet" off, the switch |
| WH4 | Reason "a new network" (computer) | "Trust this network", confirmed by the system |
| WH6 | Reason "the group stopped, the main device decides" | On the main device the action that decides; on others the text |
| WH7 | Reason "an update is needed" | The update button, where the system allows it |
| WH12 | Reason "this device was away for too long" | The text: leave the group here, and add this device again |
| WH11 | Reason "the group was closed" (main device) | The text: leave the group here when the others have all been on |
| WH8 | A reason went | Its line goes; when the last one goes, the screen closes to HM and the symbol on HM goes |
| WH9 | "Show error details" is on | Under each reason its code and detail |
| WH10 | Close | HM |

### SE. Settings

Shows: look (light, dark, theme), language, "Turn on notifications" (only while the system does
not allow them), the watch (with a paired watch), on the iPhone "Add the Back Tap shortcut" until
the shortcut first runs, the "Advanced settings" switch, "Leave the group", About.

| Row | Press or event | What happens |
|---|---|---|
| SE1 | Look or theme | Changes at once, kept on the device |
| SE2 | Language | Changes at once |
| SE3 | "Turn on notifications" | The system's permission prompt; once allowed, the item goes. If the person refused before, the system's settings open on CBB's page. Notifications turn off in the system's settings; then the item shows again, and the engine takes the device off the push list by itself |
| SE4 | "Approve with Apple Watch" | Human confirmation; the watch may approve; on failure one line with the reason |
| SE6 | "Advanced settings" on | AV appears |
| SE7 | "Leave the group" | LV |
| SE8 | Seven taps on the version | "Show error details" appears |
| SE9 | "Show error details" | Under each error message its code and original text |
| SE10 | Close | HM or ST |
| SE11 | "Add the Back Tap shortcut" (iPhone) | The system's share sheet hands the shortcut to the Shortcuts app; the line under it names the way to Back Tap in the system's settings. The gesture works as OS1: with the app open silently, with the app closed with the banner "Done" |

### AV. Advanced settings

Shows: "Notify me when" (a switch per kind of event); on a computer "Paste from other devices"
with "Enter and line breaks", "Quick actions"; on the main device "Group" (copy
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
| MV6 | The new key is kept, or left without | Human confirmation; this device becomes the main device; HM with the new rights and buttons, the list of devices with the request to check it, and one line on the recovery key that was used: keep it until another phone or computer of the group has the new copy, then destroy it. When the group changed meanwhile, the devices are shown again with the reason, and "Make this device the main device" (on the iPhone "Make this phone the main device") under them does the same; the new key stays as it is |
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

### OS. Outside the app

Shows: what the system offers: a widget, a shortcut, a quick settings tile, Share, a long press on
the app icon.

| Row | Press or event | What happens |
|---|---|---|
| OS1 | The widget, the "Sync clipboard" shortcut or a gesture that runs it | The device's clipboard and the group's copy swap places at once, without opening Home; a short "Done", nothing more. The copy goes to the group in the background; one not delivered by then goes at the next opening, background wake or push |
| OS2 | The quick settings tile | As "Local network" (HM5, HM7) |
| OS3 | Share, then CBB: "Send" | Text, a link, images or files go to the group |
| OS4 | Share, then CBB: "Send as secret" | The same, as a secret |
| OS5 | Long press on the icon: "Send as secret" | The clipboard goes as a secret |
| OS6 | Any of OS1 to OS5 without a group | ST opens |
| OS7 | A push about a group event the person must know: a new main device, the group stopped, this device removed | Shows; a tap opens the screen the event belongs to. Every other event comes silently |
| OS8 | A copy for the group while this phone is not connected | A silent push wakes the app in the background; nothing shows; the copy is ready for the next OS1 or opening |
| OS9 | The device is on another network, or woke up | Nothing shows. The app tells the engine (`host.network`), which checks its connections and makes new ones, so the next copy does not go into a dead one |

## Common states

These rules hold on every screen and are not repeated in the tables.

- **Entering the app.** On a phone the app asks for a face, a finger or the device's passcode at
  every open; without it no screen shows. The same check is the human confirmation for the next
  30 seconds. The widget, Share and shortcuts do not open the app and work without the entry. A
  computer has no entry: signing in to the system takes its place. A watch uses the watch's
  passcode.
- **Human confirmation.** An action of the main device or an admin asks for a face, a finger, a
  passcode or a PIN once. A refusal changes nothing and gives one line with the reason.
- **Waiting.** An action that needs another device's answer shows "Waiting for NAME…" from the
  moment it is sent until the answer, at most 30 seconds: then the line "NAME did not answer" and
  the earlier state. The buttons for that device are disabled meanwhile, except "Cancel". One
  exception: muting changes the view at once and returns on refusal.
- **Outcome.** Success shows as the new state, without a message, except for actions that leave no
  visible trace (paste, quick action): there a short "Done".
- **A device's refusal.** One line says what is off on NAME and where to turn it on there. The
  device's own words go to the log.
- **Error.** One line in plain words with the next step, no blocking window. In debug mode its code
  and original text show under it ([errors](reference/errors.md)).
- **Stale message.** An error message leaves the screen when what it depended on changed.
- **Push.** Every device of the group sends pushes the same way, phones too; only a device that
  is not connected to the sender gets one, and none says that it came online. A copy and most
  events go silently (OS8); only OS7 shows.
- **Online.** A device is online when it is seen or can be reached now through any channel.
  Reachable only by push means offline. "Offline" is set 5 seconds after the last path is lost;
  "online" at once.
- **Fixed point.** When nothing happens, the screen does not change: no blinking, no "updating"
  counters, no message appearing again.
- **Secret screens.** The recovery key, the add window and the invitation are hidden from
  screenshots and the recent apps list, where the system allows it.

### Actions with waiting

One list for all screens. Each such action lives in the engine's state as an intent: sent, waiting
for the answer, cancelling, outcome or reason. The app only shows it.

| Action | Rows | Reverse | "Cancel" |
|---|---|---|---|
| Rename | DC1 | Restore the earlier name | yes |
| Make it an admin | DC6 | Take back admin rights | yes |
| Take back admin rights | DC7 | Make it an admin | yes |
| Remove from the group | DC12 | none: the device joins again | no |
| Paste on a device | PS1, PS2 | none | no |
| Quick action, restart, shut down | DC5 | none | no |
| Mute, unmute | HM11, DC2, DC3 | the opposite | not needed: the view changes at once |

Without a reverse, the waiting ends by itself within 30 seconds. A new action with waiting enters
this table first.

## Kinds of devices

One scenario; the kind of device changes only the layout and which branches exist.

| Kind | Layout | What differs |
|---|---|---|
| Phone | Screens one after another, DC and SE as sheets | The whole scenario; has OS |
| Tablet | A sidebar, tiles, the card beside them | As a phone |
| Computer | One window: tiles and an always open card; a symbol in the menu bar or tray | Creates a group only with a hardware key; AV has paste and quick actions; the system confirms, not the app's biometrics |
| Watch | Two pages: the connection symbol (HM22), the count of devices online or the reason, and the two switches; then the device list, the card, "Settings" at the bottom | No CR, IN, MV, PS, AV; JN shows its own code and eight digits, which the paired phone, when it is the main device, scans or takes typed on AD; admin actions are confirmed with the watch's passcode; "Settings" holds "Sync without iPhone", on by default and used only while the phone is out of reach; a switch turned out of the phone's reach waits and goes once the phone is in reach, with one line "No network: it goes as soon as there is one", never an error |
| Small device and server | No screen, the console `cbb` | The same steps as commands: JN by code or digits, LV, the state of HM and WH as text; no actions on others with a key in a file |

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
