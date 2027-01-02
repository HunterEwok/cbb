// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The names of the screens and their buttons, by the rows of docs/scenario.md.
// Written by go run ./tools/screens from screens/names.json; do not edit.

.pragma library

// Move the group to this device.
var MV = {
    screen: "MV",
    // Try again when nothing began.
    retry: "MV0.retry",
    // The keys of the group may lie in a file.
    keysInFile: "MV0.file",
    // The recovery key, scanned or typed.
    keySheet: "MV1.sheet",
    // The recovery key on a YubiKey.
    keyCard: "MV1.card",
    // A device stays or is removed.
    device: "MV4",
    // On with these devices.
    devicesNext: "MV5",
    // The new key is on a sheet.
    newKeySaved: "MV6.saved",
    // The new key goes to a YubiKey.
    newKeyCard: "MV6.card",
    // On without the new key.
    newKeySkip: "MV6.skip",
    // The move after the devices were shown again.
    moveAgain: "MV6.again",
    // Leave, with nothing changed.
    cancel: "MV7",
    // The key that an earlier move made, scanned or typed.
    earlierSheet: "MV10.sheet",
    // The key that an earlier move made, on a YubiKey.
    earlierCard: "MV10.card"
}

// Create a group.
var CR = {
    screen: "CR",
    // Make the keys of the group.
    create: "CR1",
    // The keys of the group may lie in a file.
    keysInFile: "CR1.file",
    // Leave, without a group.
    cancel: "CR1.cancel",
    // The recovery key goes to a YubiKey.
    keyCard: "CR3",
    // The recovery key is on a sheet.
    keySaved: "CR4",
    // On without the recovery key.
    keySkip: "CR5"
}

// Leave the group.
var LV = {
    screen: "LV",
    // Leave the group.
    leave: "LV1",
    // Close the group for every device.
    close: "LV2",
    // Leave the group to the others, without closing it.
    leaveOpen: "LV7"
}

// Join a group.
var JN = {
    screen: "JN",
    // Show this device's own code.
    ownCode: "JN4",
    // Read the code of the main device with the camera.
    scan: "JN6.scan",
    // The code of the main device, scanned or typed.
    code: "JN6.code",
    // Show other digits.
    newDigits: "JN8",
    // Try again.
    again: "JN10"
}

// Join by an invitation.
var JI = {
    screen: "JI",
    // Read the invitation with the camera.
    scan: "JI1.scan",
    // The invitation, scanned, pasted or from a file.
    code: "JI1.code",
    // Do not join.
    decline: "JI4",
    // Join by the invitation.
    join: "JI5",
    // Try again.
    again: "JI7"
}

// Add a device.
var AD = {
    screen: "AD",
    // Read the code of the new device with the camera.
    scan: "AD1",
    // The code or the digits of the new device.
    code: "AD2",
    // Let the device in.
    add: "AD3",
    // Do not let it in.
    refuse: "AD4",
    // Show this device's own code.
    ownCode: "AD5",
    // Open again.
    again: "AD8",
    // The network this computer is on is the group's.
    trust: "AD12",
    // Send the code to the main device.
    send: "AD13"
}

// Send an invitation.
var IN = {
    screen: "IN",
    // Let the device in.
    accept: "IN5",
    // Do not let it in, which ends the invitation.
    decline: "IN6.decline",
    // Make a new invitation.
    again: "IN6.again"
}

// Files that came, and files on their way.
var FL = {
    screen: "FL",
    // Open the files that came.
    open: "FL1",
    // Save to Files: the files are in the folder that the person chose.
    saved: "FL2",
    // Save to Photos: the images and videos are there.
    photos: "FL3",
    // Hand the files to another app.
    share: "FL4",
    // Delete the files.
    delete: "FL5",
    // Close the files; they go on waiting.
    close: "FL6",
    // Send again what did not go.
    sendAgain: "FL9.again",
    // Do not send it.
    drop: "FL9.drop",
    // Send the files chosen for a device.
    send: "FL10"
}

// Choose the device for files that another app shared.
var SF = {
    screen: "SF",
    // The files go to this device.
    device: "SF2"
}

// The card of a device.
var DC = {
    screen: "DC",
    // The device gets a new name.
    rename: "DC1",
    // Its copies reach no device of the group.
    mute: "DC2",
    // Its copies reach the group again.
    unmute: "DC3",
    // Paste on the device: open PS.
    paste: "DC4",
    // Run a quick action there.
    action: "DC5",
    // Turn every quick action off there.
    actionsOff: "DC5.off",
    // Make it an admin.
    makeAdmin: "DC6",
    // Remove admin rights.
    takeAdmin: "DC7",
    // Send files to it: the files go with FL10.
    sendFiles: "DC8",
    // Remove it from the group.
    remove: "DC12",
    // Cancel what waits for the device.
    cancel: "DC15",
    // Ask this person again about what the admin brings.
    askAgain: "DC22"
}

// Paste on a device.
var PS = {
    screen: "PS",
    // The text goes there.
    paste: "PS1",
    // The files go there.
    files: "PS3"
}

// The copies of the group.
var GC = {
    screen: "GC",
    // The device keeps a copy.
    keep: "GC1",
    // The device erases its copy.
    drop: "GC2"
}

// Notices of the group.
var NT = {
    screen: "NT",
    // The change of the main device was not the person's: the app says what it means and opens LV.
    notMe: "NT2",
    // Close the notice.
    close: "NT9",
    // Answer for the new device: open AD.
    answer: "NT10",
    // Erase the former recovery key from the YubiKey.
    erase: "NT12.erase",
    // The former recovery key is destroyed, or its YubiKey is gone.
    gone: "NT12.gone",
    // Move the group here: open MV.
    move: "NT13",
    // Open DC of the device.
    device: "NT14"
}

// Home.
var HM = {
    screen: "HM",
    // Turn CBB off on this device.
    off: "HM5",
    // Turn CBB on.
    on: "HM7",
    // Sync over the internet, for the first time.
    agree: "HM8.yes",
    // Do not sync over the internet.
    decline: "HM8.no",
    // Turn sync over the internet on.
    internetOn: "HM9.on",
    // Turn it off.
    internetOff: "HM9.off",
    // Mute a device from its tile, or unmute it.
    mute: "HM11"
}

// Why it does not sync.
var WH = {
    screen: "WH",
    // Turn CBB on.
    on: "WH1",
    // Turn sync over the internet on.
    internetOn: "WH2",
    // Open SV.
    server: "WH3",
    // The network this computer is on is the group's.
    trust: "WH4",
    // Bring the group back: open MV.
    restore: "WH6",
    // Update CBB.
    update: "WH7",
    // Leave the group: open LV.
    leave: "WH12"
}

// The server of the group.
var SV = {
    screen: "SV",
    // The link of another server, scanned or pasted.
    link: "SV2",
    // Back to the project's own server.
    project: "SV3",
    // The group goes to that server.
    change: "SV4",
    // The server stays.
    stay: "SV5"
}
