<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The owner of a group

For engineers who work on the core. A group on the [Ciphered Private Bus](bus.md) belongs to its
*group owner*, a person. Their owner key signs every change of the group; the host keeps it and
signs nothing without the person. The calls are in `core/src/bus/group.rs`, their use on a computer or a phone
in `engine/src/cpb/process.rs`.

## The keys of the group owner

| Key | Does | Kept |
|---|---|---|
| Owner key | Signs every change of the group | On the host, sealed, in the record `Owner` |
| Recovery key, which the bus calls the next owner key | Moves the group to another host, ends the group | By the person alone, on paper or a YubiKey |
| Closure: a message and no key | Ends the group for every device | On the host, beside the owner key |

All owner keys are ML-DSA-87, and 32 random bytes make each of them.

- **The closure is signed at the creation.** Only the recovery key can sign it, and the host has that key
  for the length of the creation alone. So the host can close the group later without asking for
  the sheet.
- **The record `Owner`** (`engine/src/cpb/owner.rs`) is sealed like every record, and what is in it once
  more under a random key of its own. That key is wrapped by what wraps the
  [key of the folder](bus.md#records-on-a-disk): the TPM or the Secure Enclave of the computer. On a phone
  it is wrapped by a [key of its own](#on-a-phone). The start
  of the group opens the outer seal only. The inner one opens for one change that the person confirmed.
- **A computer without such hardware** has both keys in files that only the service and the system's administrator
  read, as `keys_in` in the [status](core-api.md) says. That needs the direct consent of the person, asked
  before anything is made: `create_group` without `keys_in_file` answers `group/keys_in_file`, and the app
  asks and opens it again with the consent. `change_root` asks for the same consent. One call in the engine decides it
  (`owner_vault` in `engine/src/cpb/owner.rs`): it tries whether hardware seals a key. In a container
  `CBB_KEYS_IN_FILE=yes` is that consent, and without it the service makes no group; without root it makes none
  at all.

## Making a group

The app API opens the process `create_group` ([app API](api.md#processes)); `cbb new` and every app use it. The bus finishes its whole work before the person sees anything:

1. A new device key and the two owner keys are made.
2. The owner key signs a group with this device as its host and only member. Its sessions last a day at
   most. The bus calls the group `CBB`; nobody sees that name.
3. The recovery key signs the closure.
4. The person sees the recovery key: the text and the QR code of the
   [sheet](protocol.md#the-recovery-sheet).
5. The person says what they did with it, and the group *stands*: its records are ready, and the host
   starts.

| The person | The group |
|---|---|
| kept the sheet (`saved`) | stands |
| put the key on a YubiKey (`card`) | stands once the YubiKey has it; after an error the key shows again |
| goes on without the key (`skip`) | stands, and the notice `recovery_not_saved` stays |
| closes the process, or the service or the app ends | is erased |

**A group that is only begun** leaves nothing. The key of its folder is in memory alone until it
stands, and `key.json` says that the folder is erased. So after a power cut at any record the next
start finds a group that stands or none, and removes the rest. Why the group before it ended
stays in `key.json` until the new one stands.

**After an error** there is no group yet, and the process waits for the same answer again. So an app keeps
the sheet on the screen with the error under it, and takes it away only with the answer that made the
group, with `process/unknown`, or when the person leaves without a group.

One group is made at a time; a second `create_group` ends the first one, unless a YubiKey waits for its
touch: then it is refused until that ended.

| Code | When |
|---|---|
| `group/already` | This device is in a group. |
| `group/unsigned` | A key of the group owner did not sign. Nothing changed. |
| `group/keys_in_file` | No hardware here keeps the keys of the group owner, and the person has not agreed to a file. Nothing was made. |
| `group/keys` | This device keeps no such keys: a container without `CBB_KEYS_IN_FILE=yes`, a service without root, or a phone without hardware for them. |
| `owner/declined` | The person did not confirm on the phone. Nothing changed. |
| `records/key` | The hardware did not answer now; it can be tried again. |
| `records/key_lost` | The hardware does not have the key of the owner's keys any more. |
| `bus/record`, `records/files` | The disk refused a record. |
| `recovery/card` | The YubiKey did not take the key; the details say why. |
| `process/unknown` | The process is over, or another one took its place. |
| `process/answer` | The process waits for something else. |
| `process/busy` | An answer is being carried out: the YubiKey waits for its touch. |

## On a phone

The app gives the engine one more key of the system's hardware, which serves only after the person
confirms. The engine asks for it by `cbb_host.owner` (`ffi/include/cbb_core.h`), to seal and to open 32
bytes: the random key inside the record `Owner`.

- **Before the group exists** the engine seals these bytes, opens them at once and compares
  (`ffi/src/engine/owner.rs`). A key that would not open later never comes to own a group.
- **One confirmation** does for 30 seconds, so making a group asks once. The opened bytes are not
  kept for that time: each change of the group opens them again.
- **A person who declines** is no error of the key: the app says so quietly, and nothing changed.
- **A new key comes with each sealing**, in place of the one before. The app makes none by itself: the
  engine asks for a sealing only once it knows that the phone is in no group, so the key of a group that
  runs stays.
- **While a group runs, the new key lives beside the old one.** So it has to be when the owner key changes
  or the group [moves here](#moving-the-group): the old one goes once the new state of the group is on
  the disk, and a new one that was not needed goes at once. No app does either yet.
- **No key in a file.** Aurora OS 4, Sailfish OS, an Android device whose Keystore has no secure hardware
  and the iPhone simulator make no group (`group/keys`) and can only join one. A debug build for Android
  may, for the emulator.
- **The app in the background** goes on: the sheet is there when the person comes back. An app that the
  system ends before the person's answer leaves no group.

| System | The key | Confirms |
|---|---|---|
| iPhone, iPad | P-256 in the Secure Enclave, ECIES with AES-GCM (`OwnerKey.swift`) | Face ID, Touch ID or the passcode |
| Android | AES-256-GCM in the Keystore, in StrongBox when there is one (`OwnerKey.kt`) | Fingerprint, face or the screen lock |
| HarmonyOS | AES-256-GCM in HUKS (`cpp/keys.cpp`) | Face, fingerprint or the lock screen password |
| Aurora OS 5 | A secret for HMAC-SHA256 in OP-TEE; `src/ownerseal.h` seals with it | The [app's PIN](apps.md#the-admin-pin-on-aurora) |

A key that is gone cannot be made again: the engine then says `records/key_lost`, and the group needs its
recovery key. Without one the phone can only
[leave the group to the others](bus-group.md#when-the-key-for-closing-is-gone). What the makers of the systems say about it:

| Change on the phone | iPhone, iPad | Android | HarmonyOS | Aurora OS 5 |
|---|---|---|---|---|
| A new face or fingerprint | stays | stays | stays | nothing changes |
| Another passcode or screen lock | stays | stays | stays | nothing changes |
| No passcode or screen lock any more | serves nobody until there is one again | gone, also when an administrator resets it | gone | nothing changes |
| Seven wrong PINs of the app | | | | gone: its token is locked for good |

## Moving the group

With the recovery key and the copy of the group another device becomes the host: a member, or a device that was
in no group. `core/src/bus/moving.rs` does it, and the process `change_root` (`engine/src/cpb/moving.rs`)
leads the person through it. `cbb recovery` opens that process. Nothing brings the copy to another device
yet, so it [answers `bus/not_built`](#not-built).

A computer without hardware for the keys asks first whether they may lie in a file, as at
[a new group](#the-keys-of-the-group-owner) (`keys_in_file` in `change_root`).

1. The person types the recovery key or holds a YubiKey that has it (`need_key`). `look` checks the key
   with each copy that is found, and the newest good one counts.
2. They see the devices of the group, when the copy was made and who had it (`preview`), and take out the
   devices they do not want (`leave_out`). The list marks the former host (`main`), which stays unless they
   take it out: most often it is the lost device, so an app shows it unticked. `confirm` names the version
   of the list they saw. The list says also when this device knows of a later state of the group than the
   copy has (`older`): a device removed since then may be in it again.
3. They keep a new recovery key, which is good for nothing yet (`show_recovery`): on the sheet, on a YubiKey,
   or they go on without it. Whoever shows it says that the old key is to be destroyed after the move.
4. The vault asks for its [confirmation](#on-a-phone). The member that runs on this device stops, so
   that nothing changes its records.
5. `Offer::take` signs for exactly the devices the person saw, and `Moved::keep` writes the records.
   The device starts from its disk, which alone says whether it is the host now or what it was.

Until step 4 the device goes on as it is, and closing the process forgets both keys. After an error the
person sees the list again and keeps the new recovery key they have. A list that changed meanwhile is
shown anew, and signed only after another `confirm`.

**What is signed.** The group knows only the recovery key as the next owner key. So that one becomes the
owner key for a moment and names a new owner key, which takes over at once and names the new recovery
key. Then come the list of devices, and the closure signed by the new recovery key. The old recovery
key opens nothing after that. It still opens a copy from before the move, so a copy is passed over when a
later one beside it says that its recovery key was used.

**When it is approved.** The group owner may never approve two different successors of one key
(`goals.md` of the bus, assumption 1). By its `format.md`, 11.3 and 11.4, an approval is made when what is
signed lies in storage that outlives a power cut; a signature that is gone before that leaves nothing
behind. CBB signs everything in a core aside, whose records are in memory and which has no way to the
network. Until `keep` nothing signed is on the disk, in the log or in an error, so a move that ends early
approved nothing, and the recovery key stays good. With `keep` the move is approved.

- **One write.** The records of the bus, the sealed owner key with the closure, the local secrets, the
  settings and the new copy of the group take the place of the old records in one step
  ([Records on a disk](bus.md#records-on-a-disk)). A power cut leaves all the old ones or all the new
  ones.
- **The copy of the group.** The bus asks after each change whether the new copy is saved. The core aside says yes
  for the ones in between: only the last one is ever used, and it has all the changes in it.
- **Records that changed** since the signing are refused (`move/changed`): the move is made anew from
  the present ones and never put over them.
- **The start counter** of the host is higher than that of the member and of the core aside, so no
  session number comes twice.
- **The former host** hears of the move from the new one, becomes a member, and deletes its copy of the
  group and its owner key, the key first. All devices of the moved group may send to all.
- **On the local network** the new host finds a device that slept through the move by its
  [return key](bus.md#the-local-secret). The host has such a key for itself too, for the time when it is a
  member.

**What a move cannot do.** The new host has the changes of the owner key that are in the copy and those it made. A
device that misses an older one cannot follow, and is added again. A former host that is taken out while
it is off, or sleeps through more than 16 changes of the owner key, goes on as the host of the old group,
alone or with devices that were taken out too. Two devices that each keep a move made with the same
recovery key divide the group for good: so the person destroys the old key once the move is done.

| Code | When |
|---|---|
| `recovery/sheet` | What was typed or scanned is no recovery key; the message says where it is wrong. |
| `move/no_copy` | There is no copy of the group for this recovery key. |
| `move/going` | Another call came while the device changes. The caller tries again. |
| `move/host` | This device is the host. One that lost its owner key leaves the group, and another device takes it over. |
| `move/key` | The recovery key is not the one of this copy: of another group, or from before a move. |
| `move/removed` | The group owner took this device out. It leaves the group first. |
| `move/other` | The copy is of another group, or this device cannot get from its state to that of the copy. |
| `move/damaged` | The copy does not read, or a signature in it does not hold. |
| `move/changed` | The group or the records changed after the person saw the list. |
| `group/keys_in_file`, `group/keys` | As at [a new group](#making-a-group): no hardware here for the keys, or no such keys on this device. |

## Not built

Each of these calls answers `bus/not_built` ("CBB cannot do this yet."), its cause says why, and nothing
changes. Once CBB does it, its line leaves this table.

| Call | Why |
|---|---|
| Another name for a device | The bus lets the group owner name a device only when it is admitted. |
| Moving the group | No other device has [a copy of the group](#not-kept-elsewhere-yet) yet. |

## Not kept elsewhere yet

The recovery key moves the group with a copy of the group's state. The bus gives that copy at each
change, and the host keeps it in the record `GroupCopy`. No other place has it, so a group whose host is
lost cannot be moved: its person makes a new one. CBB is not released before the copy is
[kept elsewhere](bus.md#not-built).

## Tests

- `core/tests/create.rs`: a new group on the real bus, a cut at every record, an owner that does not
  sign, and where the keys are and are not.
- `core/tests/moving.rs`: the group moves to a member and to a device that was in none; each refusal, a
  cut and a failure at the write, a host that changed the group meanwhile, and what the former host keeps.
- `engine/tests/create.rs`: the process, each answer, and a cut at every step.
- `engine/tests/moving.rs`: the same of the move, with devices that talk over real connections;
  `moving/many.rs` moves a group again and again [in any trouble](testing.md#the-simulation).
- `ffi/src/engine/phone/tests.rs`: a phone whose key seals, declines, fails or is lost.
- Each app has tests of its own key and of the sheet that stays after an error.
- `core/tests/simulation.rs`: groups made, moved and living [in any trouble](testing.md#the-simulation).
