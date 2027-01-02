// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The names of the screens and their buttons, by the rows of docs/scenario.md.
// Written by go run ./tools/screens from screens/names.json; do not edit.

#pragma once

namespace Screen {

// Move the group to this device.
namespace MV {
const char name[] = "MV";
// Try again when nothing began.
const char retry[] = "MV0.retry";
// The keys of the group may lie in a file.
const char keysInFile[] = "MV0.file";
// The recovery key, scanned or typed.
const char keySheet[] = "MV1.sheet";
// The recovery key on a YubiKey.
const char keyCard[] = "MV1.card";
// A device stays or is removed.
const char device[] = "MV4";
// On with these devices.
const char devicesNext[] = "MV5";
// The new key is on a sheet.
const char newKeySaved[] = "MV6.saved";
// The new key goes to a YubiKey.
const char newKeyCard[] = "MV6.card";
// On without the new key.
const char newKeySkip[] = "MV6.skip";
// The move after the devices were shown again.
const char moveAgain[] = "MV6.again";
// Leave, with nothing changed.
const char cancel[] = "MV7";
// The key that an earlier move made, scanned or typed.
const char earlierSheet[] = "MV10.sheet";
// The key that an earlier move made, on a YubiKey.
const char earlierCard[] = "MV10.card";
} // namespace MV

// Create a group.
namespace CR {
const char name[] = "CR";
// Make the keys of the group.
const char create[] = "CR1";
// The keys of the group may lie in a file.
const char keysInFile[] = "CR1.file";
// Leave, without a group.
const char cancel[] = "CR1.cancel";
// The recovery key goes to a YubiKey.
const char keyCard[] = "CR3";
// The recovery key is on a sheet.
const char keySaved[] = "CR4";
// On without the recovery key.
const char keySkip[] = "CR5";
} // namespace CR

// Leave the group.
namespace LV {
const char name[] = "LV";
// Leave the group.
const char leave[] = "LV1";
// Close the group for every device.
const char close[] = "LV2";
// Leave the group to the others, without closing it.
const char leaveOpen[] = "LV7";
} // namespace LV

// Join a group.
namespace JN {
const char name[] = "JN";
// Show this device's own code.
const char ownCode[] = "JN4";
// Read the code of the main device with the camera.
const char scan[] = "JN6.scan";
// The code of the main device, scanned or typed.
const char code[] = "JN6.code";
// Show other digits.
const char newDigits[] = "JN8";
// Try again.
const char again[] = "JN10";
} // namespace JN

// Join by an invitation.
namespace JI {
const char name[] = "JI";
// Read the invitation with the camera.
const char scan[] = "JI1.scan";
// The invitation, scanned, pasted or from a file.
const char code[] = "JI1.code";
// Do not join.
const char decline[] = "JI4";
// Join by the invitation.
const char join[] = "JI5";
// Try again.
const char again[] = "JI7";
} // namespace JI

// Add a device.
namespace AD {
const char name[] = "AD";
// Read the code of the new device with the camera.
const char scan[] = "AD1";
// The code or the digits of the new device.
const char code[] = "AD2";
// Let the device in.
const char add[] = "AD3";
// Do not let it in.
const char refuse[] = "AD4";
// Show this device's own code.
const char ownCode[] = "AD5";
// Open again.
const char again[] = "AD8";
// The network this computer is on is the group's.
const char trust[] = "AD12";
// Send the code to the main device.
const char send[] = "AD13";
} // namespace AD

// Send an invitation.
namespace IN {
const char name[] = "IN";
// Let the device in.
const char accept[] = "IN5";
// Do not let it in, which ends the invitation.
const char decline[] = "IN6.decline";
// Make a new invitation.
const char again[] = "IN6.again";
} // namespace IN

// Files that came, and files on their way.
namespace FL {
const char name[] = "FL";
// Open the files that came.
const char open[] = "FL1";
// Save to Files: the files are in the folder that the person chose.
const char saved[] = "FL2";
// Save to Photos: the images and videos are there.
const char photos[] = "FL3";
// Hand the files to another app.
const char share[] = "FL4";
// Delete the files.
const char delete_[] = "FL5";
// Close the files; they go on waiting.
const char close[] = "FL6";
// Send again what did not go.
const char sendAgain[] = "FL9.again";
// Do not send it.
const char drop[] = "FL9.drop";
// Send the files chosen for a device.
const char send[] = "FL10";
} // namespace FL

// Choose the device for files that another app shared.
namespace SF {
const char name[] = "SF";
// The files go to this device.
const char device[] = "SF2";
} // namespace SF

// The card of a device.
namespace DC {
const char name[] = "DC";
// The device gets a new name.
const char rename[] = "DC1";
// Its copies reach no device of the group.
const char mute[] = "DC2";
// Its copies reach the group again.
const char unmute[] = "DC3";
// Paste on the device: open PS.
const char paste[] = "DC4";
// Run a quick action there.
const char action[] = "DC5";
// Turn every quick action off there.
const char actionsOff[] = "DC5.off";
// Make it an admin.
const char makeAdmin[] = "DC6";
// Remove admin rights.
const char takeAdmin[] = "DC7";
// Send files to it: the files go with FL10.
const char sendFiles[] = "DC8";
// Remove it from the group.
const char remove[] = "DC12";
// Cancel what waits for the device.
const char cancel[] = "DC15";
// Ask this person again about what the admin brings.
const char askAgain[] = "DC22";
} // namespace DC

// Paste on a device.
namespace PS {
const char name[] = "PS";
// The text goes there.
const char paste[] = "PS1";
// The files go there.
const char files[] = "PS3";
} // namespace PS

// The copies of the group.
namespace GC {
const char name[] = "GC";
// The device keeps a copy.
const char keep[] = "GC1";
// The device erases its copy.
const char drop[] = "GC2";
} // namespace GC

// Notices of the group.
namespace NT {
const char name[] = "NT";
// The change of the main device was not the person's: the app says what it means and opens LV.
const char notMe[] = "NT2";
// Close the notice.
const char close[] = "NT9";
// Answer for the new device: open AD.
const char answer[] = "NT10";
// Erase the former recovery key from the YubiKey.
const char erase[] = "NT12.erase";
// The former recovery key is destroyed, or its YubiKey is gone.
const char gone[] = "NT12.gone";
// Move the group here: open MV.
const char move[] = "NT13";
// Open DC of the device.
const char device[] = "NT14";
} // namespace NT

// Home.
namespace HM {
const char name[] = "HM";
// Turn CBB off on this device.
const char off[] = "HM5";
// Turn CBB on.
const char on[] = "HM7";
// Sync over the internet, for the first time.
const char agree[] = "HM8.yes";
// Do not sync over the internet.
const char decline[] = "HM8.no";
// Turn sync over the internet on.
const char internetOn[] = "HM9.on";
// Turn it off.
const char internetOff[] = "HM9.off";
// Mute a device from its tile, or unmute it.
const char mute[] = "HM11";
} // namespace HM

// Why it does not sync.
namespace WH {
const char name[] = "WH";
// Turn CBB on.
const char on[] = "WH1";
// Turn sync over the internet on.
const char internetOn[] = "WH2";
// Open SV.
const char server[] = "WH3";
// The network this computer is on is the group's.
const char trust[] = "WH4";
// Bring the group back: open MV.
const char restore[] = "WH6";
// Update CBB.
const char update[] = "WH7";
// Leave the group: open LV.
const char leave[] = "WH12";
} // namespace WH

// The server of the group.
namespace SV {
const char name[] = "SV";
// The link of another server, scanned or pasted.
const char link[] = "SV2";
// Back to the project's own server.
const char project[] = "SV3";
// The group goes to that server.
const char change[] = "SV4";
// The server stays.
const char stay[] = "SV5";
} // namespace SV

} // namespace Screen
