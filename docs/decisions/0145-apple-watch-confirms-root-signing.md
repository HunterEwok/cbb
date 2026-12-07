<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-145: Apple Watch confirms root signing

- Status: partly replaced by [D-156](0156-watch-passcode-for-each-action.md)
- Decided: the owner, 2026-12-05

## Context

Probes on an iPhone and an Apple Watch Ultra proved both ways for one signature (near in under half
a second, away over cellular in about a second, the phone locked).

## Decision

A person's Apple Watch confirms what its iPhone signs as the group's root, near the phone and away
from it (the owner, 2026-12-05): the iPhone makes its root key in the Secure Enclave to open by an
application password (`SecAccessControlCreateFlags` `.privateKeyUsage` and `.applicationPassword`,
kept after the first unlock on this device only), a random 32-byte password that it keeps itself in
a keychain item opened by Face ID and hands its watch when it adds it, which keeps it in its own
keychain while unlocked on this device only. Every change still goes out signed by the one root
key, and a person confirms each: on the phone by Face ID, or on the wrist, where the watch shows
what it confirms and sends the password with the action and a counter higher than any before
(sealed to the phone's key when it goes through a server); the phone signs that action alone, even
locked and with its app closed.

Near the phone the watch sends it over WatchConnectivity, which wakes the phone's app. Away from
the phone, a watch with its own cellular link is to send it through the push service (the
project's, or an installation's own, [D-147](0147-project-servers-in-build-settings-only.md)), the
watch holding no push keys, to the phone's notification service extension, which signs today nothing
(threat model, row 32): how it may is decided before that part is built. An admin phone's admin key
works the same way. A watch without its own cellular link takes the same ways through any iPhone of
the group near it, which only carries what the watch sealed and needs no rights; with no iPhone
near it confirms nothing. When the root is a Mac, the watch confirms the same way and the message
reaches the Mac's service through an iPhone of the group or the watch's own network
([D-146](0146-watch-reaches-group-over-https.md)), with no push, since the Mac is always reachable
and its service signs while the Mac is locked; whether its root key opens by the same application
password is decided after a probe on a Mac.

## Consequences

A key made before cannot change its access rule: the root makes a new root key through its recovery
key, an admin phone a new admin key ([D-141](0141-new-admin-key-and-removed-leave.md)). Apple only
for now: Android's keystore and HarmonyOS's HUKS bind a key to the lock screen or biometrics, not
to an app's password; other watches are studied later.

## Ruled out

Ruled out: Apple's companion access (an iPhone app gets only a Mac as its companion, never the
watch, and a Mac only while unlocked), iPhone Mirroring, a second root key on the watch (a group
has one root writer), a key opened by Face ID or the password (the password only adds to Face ID),
the watch as the group's root, and commands granted one by one to the watch's key.
