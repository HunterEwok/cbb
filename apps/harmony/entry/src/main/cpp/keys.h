// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone's keys in HUKS, HarmonyOS's keystore, P-256 keys that never
// leave its TEE (the level "hardware" of docs/apps.md, "Key levels"): the
// member key, the phone's device key in its group, which signs without
// asking, and the admin key (the root's key in a group the phone made, or
// the admin key the root certified), which signs only after the user's face,
// fingerprint or PIN, once for each action, as the iPhone's Secure Enclave
// key does: the consent lasts half a minute, so that an action that signs
// several times asks once. Besides, an AES key that the keys of the group
// owner are sealed to, which asks in the same way.
#pragma once

#include <cstddef>
#include <cstdint>
#include <functional>
#include <string>
#include <vector>

namespace keys {

enum class Which { Member, Admin };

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

// Finds the key, making it the first time. Blocks; call it off the main thread.
bool ensure(Which which, Key *key, Failure *failure);

// Deletes the keys when the phone leaves its group (D-83); a missing key is
// no failure.
bool forget(Failure *failure);

// Deletes the one key which, as when the group's root took the admin key
// back and the phone makes a new one (D-141).
bool drop(Which which, Failure *failure);

// Asks the user for the admin key: given a challenge (empty for the admin
// key, whose consent is by time), it answers the auth token that User
// Authentication Kit gave, or an empty token when the user declined. It is
// called on the signing thread and blocks until the app answers.
using AuthFn = std::function<std::vector<uint8_t>(const std::vector<uint8_t> &challenge, std::string *why)>;
void setAuth(AuthFn auth);

// Makes the key that the keys of the group owner are sealed to
// (docs/bus-owner.md, "On a phone"), for a new group or one that moves here:
// an AES key in HUKS that serves only after the user's face, fingerprint or
// PIN. One left from an earlier group goes. Blocks.
bool makeOwner(Failure *failure);

// What came of owner: the numbers are what cbb_owner_key_fn answers.
enum class Owner : int32_t { Done = 0, Declined = 1, Lost = 2, Failed = 3 };

// Seals the key in to makeOwner's key, or opens what it sealed, after the
// user confirmed. outLen says how much out holds, and then how much it got;
// details says why it failed. Blocks until the user answered.
Owner owner(bool open, const uint8_t *in, size_t inLen, uint8_t *out, size_t *outLen, std::string *details);

// The key that wraps the engine folder's local key (EngineConfig.folder_key,
// 32 bytes): kept in the file at path, sealed (AES-256-GCM) by a HUKS key
// that never leaves the TEE, so that the folder alone, as a backup or a copy
// of the phone's files carries it, opens nothing. Made the first time,
// and once HUKS has lost the file's key; a file that does not open for another
// reason is a failure, never replaced by a new key. Blocks.
bool folderKey(const std::string &path, std::vector<uint8_t> *key, Failure *failure);

// Signs a SHA-256 digest (32 bytes) with the key: ECDSA P-256 in DER, at
// most 72 bytes. Blocks, for the admin key until the user answered.
bool sign(Which which, const uint8_t *digest, std::vector<uint8_t> *der, Failure *failure);

// The cbb_sign_fn of each key for the core (ffi/include/cbb_core.h); ctx is
// ignored.
int32_t signMember(void *ctx, const uint8_t *digest, uint8_t *sig, size_t *sigLen);
int32_t signAdmin(void *ctx, const uint8_t *digest, uint8_t *sig, size_t *sigLen);

} // namespace keys
