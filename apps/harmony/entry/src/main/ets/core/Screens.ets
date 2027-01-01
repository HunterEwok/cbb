// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The names of the screens and their buttons, by the rows of docs/scenario.md.
// Written by go run ./tools/screens from screens/names.json; do not edit.

// Move the group to this device.
export class MV {
  static readonly screen: string = 'MV';
  // Try again when nothing began.
  static readonly retry: string = 'MV0.retry';
  // The keys of the group may lie in a file.
  static readonly keysInFile: string = 'MV0.file';
  // The recovery key, scanned or typed.
  static readonly keySheet: string = 'MV1.sheet';
  // The recovery key on a YubiKey.
  static readonly keyCard: string = 'MV1.card';
  // A device stays or is removed.
  static readonly device: string = 'MV4';
  // On with these devices.
  static readonly devicesNext: string = 'MV5';
  // The new key is on a sheet.
  static readonly newKeySaved: string = 'MV6.saved';
  // The new key goes to a YubiKey.
  static readonly newKeyCard: string = 'MV6.card';
  // On without the new key.
  static readonly newKeySkip: string = 'MV6.skip';
  // The move after the devices were shown again.
  static readonly moveAgain: string = 'MV6.again';
  // Leave, with nothing changed.
  static readonly cancel: string = 'MV7';
  // The key that an earlier move made, scanned or typed.
  static readonly earlierSheet: string = 'MV10.sheet';
  // The key that an earlier move made, on a YubiKey.
  static readonly earlierCard: string = 'MV10.card';
}

// Create a group.
export class CR {
  static readonly screen: string = 'CR';
  // Make the keys of the group.
  static readonly create: string = 'CR1';
  // The keys of the group may lie in a file.
  static readonly keysInFile: string = 'CR1.file';
  // Leave, without a group.
  static readonly cancel: string = 'CR1.cancel';
  // The recovery key goes to a YubiKey.
  static readonly keyCard: string = 'CR3';
  // The recovery key is on a sheet.
  static readonly keySaved: string = 'CR4';
  // On without the recovery key.
  static readonly keySkip: string = 'CR5';
}

// Leave the group.
export class LV {
  static readonly screen: string = 'LV';
  // Leave the group.
  static readonly leave: string = 'LV1';
  // Close the group for every device.
  static readonly close: string = 'LV2';
  // Leave the group to the others, without closing it.
  static readonly leaveOpen: string = 'LV7';
}

// Join a group.
export class JN {
  static readonly screen: string = 'JN';
  // Show this device's own code.
  static readonly ownCode: string = 'JN4';
  // Read the code of the main device with the camera.
  static readonly scan: string = 'JN6.scan';
  // The code of the main device, scanned or typed.
  static readonly code: string = 'JN6.code';
  // Show other digits.
  static readonly newDigits: string = 'JN8';
  // Try again.
  static readonly again: string = 'JN10';
}

// Join by an invitation.
export class JI {
  static readonly screen: string = 'JI';
  // Read the invitation with the camera.
  static readonly scan: string = 'JI1.scan';
  // The invitation, scanned, pasted or from a file.
  static readonly code: string = 'JI1.code';
  // Do not join.
  static readonly decline: string = 'JI4';
  // Join by the invitation.
  static readonly join: string = 'JI5';
  // Try again.
  static readonly again: string = 'JI7';
}

// Add a device.
export class AD {
  static readonly screen: string = 'AD';
  // Read the code of the new device with the camera.
  static readonly scan: string = 'AD1';
  // The code or the digits of the new device.
  static readonly code: string = 'AD2';
  // Let the device in.
  static readonly add: string = 'AD3';
  // Do not let it in.
  static readonly refuse: string = 'AD4';
  // Show this device's own code.
  static readonly ownCode: string = 'AD5';
  // Open again.
  static readonly again: string = 'AD8';
  // The network this computer is on is the group's.
  static readonly trust: string = 'AD12';
  // Send the code to the main device.
  static readonly send: string = 'AD13';
}

// Send an invitation.
export class IN {
  static readonly screen: string = 'IN';
  // Let the device in.
  static readonly accept: string = 'IN5';
  // Do not let it in, which ends the invitation.
  static readonly decline: string = 'IN6.decline';
  // Make a new invitation.
  static readonly again: string = 'IN6.again';
}

// Files that came, and files on their way.
export class FL {
  static readonly screen: string = 'FL';
  // Open the files that came.
  static readonly open: string = 'FL1';
  // Save to Files: the files are in the folder that the person chose.
  static readonly saved: string = 'FL2';
  // Save to Photos: the images and videos are there.
  static readonly photos: string = 'FL3';
  // Hand the files to another app.
  static readonly share: string = 'FL4';
  // Delete the files.
  static readonly delete: string = 'FL5';
  // Close the files; they go on waiting.
  static readonly close: string = 'FL6';
  // Send again what did not go.
  static readonly sendAgain: string = 'FL9.again';
  // Do not send it.
  static readonly drop: string = 'FL9.drop';
  // Send the files chosen for a device.
  static readonly send: string = 'FL10';
}

// Choose the device for files that another app shared.
export class SF {
  static readonly screen: string = 'SF';
  // The files go to this device.
  static readonly device: string = 'SF2';
}

// The card of a device.
export class DC {
  static readonly screen: string = 'DC';
  // The device gets a new name.
  static readonly rename: string = 'DC1';
  // Its copies reach no device of the group.
  static readonly mute: string = 'DC2';
  // Its copies reach the group again.
  static readonly unmute: string = 'DC3';
  // Paste on the device: open PS.
  static readonly paste: string = 'DC4';
  // Run a quick action there.
  static readonly action: string = 'DC5';
  // Turn every quick action off there.
  static readonly actionsOff: string = 'DC5.off';
  // Make it an admin.
  static readonly makeAdmin: string = 'DC6';
  // Remove admin rights.
  static readonly takeAdmin: string = 'DC7';
  // Send files to it: the files go with FL10.
  static readonly sendFiles: string = 'DC8';
  // Remove it from the group.
  static readonly remove: string = 'DC12';
  // Cancel what waits for the device.
  static readonly cancel: string = 'DC15';
  // Ask this person again about what the admin brings.
  static readonly askAgain: string = 'DC22';
}

// Paste on a device.
export class PS {
  static readonly screen: string = 'PS';
  // The text goes there.
  static readonly paste: string = 'PS1';
  // The files go there.
  static readonly files: string = 'PS3';
}

// The copies of the group.
export class GC {
  static readonly screen: string = 'GC';
  // The device keeps a copy.
  static readonly keep: string = 'GC1';
  // The device erases its copy.
  static readonly drop: string = 'GC2';
}

// Notices of the group.
export class NT {
  static readonly screen: string = 'NT';
  // The change of the main device was not the person's: the app says what it means and opens LV.
  static readonly notMe: string = 'NT2';
  // Close the notice.
  static readonly close: string = 'NT9';
  // Answer for the new device: open AD.
  static readonly answer: string = 'NT10';
  // Erase the former recovery key from the YubiKey.
  static readonly erase: string = 'NT12.erase';
  // The former recovery key is destroyed, or its YubiKey is gone.
  static readonly gone: string = 'NT12.gone';
  // Move the group here: open MV.
  static readonly move: string = 'NT13';
  // Open DC of the device.
  static readonly device: string = 'NT14';
}

// Home.
export class HM {
  static readonly screen: string = 'HM';
  // Turn CBB off on this device.
  static readonly off: string = 'HM5';
  // Turn CBB on.
  static readonly on: string = 'HM7';
  // Sync over the internet, for the first time.
  static readonly agree: string = 'HM8.yes';
  // Do not sync over the internet.
  static readonly decline: string = 'HM8.no';
  // Turn sync over the internet on.
  static readonly internetOn: string = 'HM9.on';
  // Turn it off.
  static readonly internetOff: string = 'HM9.off';
  // Mute a device from its tile, or unmute it.
  static readonly mute: string = 'HM11';
}

// Why it does not sync.
export class WH {
  static readonly screen: string = 'WH';
  // Turn CBB on.
  static readonly on: string = 'WH1';
  // Turn sync over the internet on.
  static readonly internetOn: string = 'WH2';
  // Open SV.
  static readonly server: string = 'WH3';
  // The network this computer is on is the group's.
  static readonly trust: string = 'WH4';
  // Bring the group back: open MV.
  static readonly restore: string = 'WH6';
  // Update CBB.
  static readonly update: string = 'WH7';
  // Leave the group: open LV.
  static readonly leave: string = 'WH12';
}

// The server of the group.
export class SV {
  static readonly screen: string = 'SV';
  // The link of another server, scanned or pasted.
  static readonly link: string = 'SV2';
  // Back to the project's own server.
  static readonly project: string = 'SV3';
  // The group goes to that server.
  static readonly change: string = 'SV4';
  // The server stays.
  static readonly stay: string = 'SV5';
}
