// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone's keys in HUKS, HarmonyOS's keystore, P-256 keys that never
// leave its TEE (the level "hardware" of docs/apps.md, "Key levels"): the
// member key, the phone's device key in its group, which signs without
// asking. Besides, an AES key that the keys of the group owner are sealed to,
// which opens only after the user's face, fingerprint or PIN; the consent
// lasts half a minute, so that an action that uses it several times asks once.
#pragma once

#include <cstddef>
#include <cstdint>
#include <functional>
#include <string>
#include <vector>

namespace keys {

// What a failed call says: message is for the user, details for the log
// and, in debug mode, under the message.
struct Failure {
    std::string message;
    std::string details;
    bool failed() const { return !message.empty() || !details.empty(); }
};

struct Key {
    std::vector<uint8_t> point; // the public key, uncompressed (65 bytes)
    bool created = false;       // made by this call
};

// Finds the member key, making it the first time. Blocks; call it off the
// main thread.
bool ensure(Key *key, Failure *failure);

// Deletes the keys when the phone leaves its group (D-83); a missing key is
// no failure.
bool forget(Failure *failure);

// Deletes the key of an admin that this phone may keep from an earlier
// version: nothing uses it. A missing key is no failure.
bool dropAdmin(Failure *failure);

// Asks the user for the key of the group owner: given a challenge (empty,
// since the consent is by time), it answers the auth token that User
// Authentication Kit gave, or an empty token when the user declined. It is
// called on the engine's thread and blocks until the app answers.
using AuthFn = std::function<std::vector<uint8_t>(const std::vector<uint8_t> &challenge, std::string *why)>;
void setAuth(AuthFn auth);

// What came of owner: the numbers are what cbb_owner_key_fn answers.
enum class Owner : int32_t { Done = 0, Declined = 1, Lost = 2, Failed = 3 };

// Seals the key in to the key of the group owner's keys (docs/bus-owner.md,
// "On a phone"), or opens what it sealed, after the user confirmed: an AES key
// in HUKS that serves only after the user's face, fingerprint or PIN. Sealing
// makes a new one in place of the one before, so only the engine calls it.
// outLen says how much out holds, and then how much it got;
// details says why it failed. Blocks until the user answered.
Owner owner(bool open, const uint8_t *in, size_t inLen, uint8_t *out, size_t *outLen, std::string *details);

// The key that wraps the engine folder's local key (EngineConfig.folder_key,
// 32 bytes): kept in the file at path, sealed (AES-256-GCM) by a HUKS key
// that never leaves the TEE, so that the folder alone, as a backup or a copy
// of the phone's files carries it, opens nothing. Made the first time,
// and once HUKS has lost the file's key; a file that does not open for another
// reason is a failure, never replaced by a new key. Blocks.
bool folderKey(const std::string &path, std::vector<uint8_t> *key, Failure *failure);

} // namespace keys
