<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# What every screen has in common

For developers of every Connect Beyond Borders app: the states that no screen of
[the app scenario](scenario.md) repeats, the actions that wait for another device, and how the kinds of devices differ.
The rows, such as HM11, are on that page.

## Common states

These rules hold on every screen and are not repeated in the tables of the scenario.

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
