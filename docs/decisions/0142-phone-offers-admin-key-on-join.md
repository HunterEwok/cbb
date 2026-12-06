<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-142: Phone offers admin key on join

- Status: accepted
- Decided: the owner, 2026-12-04

## Decision

A phone offers the root its admin key as it joins and whenever it may be an admin and is none, and
"Admit it as an admin" works (the owner, 2026-12-04): the app hands its admin key to the engine
(`host.group_key`) before it joins, unlocked once by Face ID or the fingerprint, and the joiner
offers it over the pairing as a computer offers its own; the engine also signs the key's
`admin-offer` then and keeps it in the member's folder (`admin-offer`), so that a root that did not
admit the phone gets it on the phone's own connection with no second prompt. A member phone hands
its key with `HostGroupKey.offer`; a key the root took back answers `admin/taken_back`, and the app
deletes it and makes a new one, whose offer waits for its person (`admin/locked`) and is asked for
once while the app is in front. A root that opened its window with **Admit it as an admin** (the
service's `admins`, `AddDevice.admin` on a root phone) makes the device that joined an admin at once
with that key, where the group's key level allows it; otherwise the device joins as a member and
the window's answer says why. A person who declines the prompt joins all the same, offering nothing
yet.

## Consequences

HarmonyOS asks at each signature, so its phone offers after it joins; Aurora's admin key needs its
PIN, so a member that never chose one has none to offer.

## Ruled out

Ruled out: offering whatever key the app hands over (the root key of a change of root would be
offered), and asking at every start until the person allows it.
