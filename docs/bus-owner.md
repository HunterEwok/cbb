<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The owner of a group

For engineers who work on the core. A group on the [Ciphered Private Bus](bus.md) belongs to its
*group owner*, a person. Their owner key signs every change of the group; the host keeps it and
signs nothing without the person. The calls are in `core/src/bus/group.rs`, their use on a computer in
`engine/src/cpb/process.rs`.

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
  [key of the folder](bus.md#records-on-a-disk): the TPM or the Secure Enclave of the computer. The start
  of the group opens the outer seal only. The inner one opens for one change that the person confirmed.
- **Without such hardware** both keys lie in files that only the service and the system's administrator
  read, as `keys_in` in the [status](core-api.md) says. In a container the service makes a group only
  with `CBB_KEYS_IN_FILE=yes`, and never without root.

## Making a group

The app API opens the process `create_group` ([app API](api.md#processes)); `cbb new` and the apps on a
computer use it. The bus finishes its whole work before the person sees anything:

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
| closes the process, or the service stops | is erased |

**A group that is only begun** leaves nothing. The key of its folder is in memory alone until it
stands, and `key.json` says that the folder is erased. So after a power cut at any record the next
start finds a group that stands or none, and removes the rest. Why the group before it ended
stays in `key.json` until the new one stands.

One group is made at a time; a second `create_group` ends the first one, unless a YubiKey waits for its
touch: then it is refused until that ended.

| Code | When |
|---|---|
| `group/already` | This device is in a group. |
| `group/unsigned` | A key of the group owner did not sign. Nothing changed. |
| `group/keys` | A computer does not keep the keys here: a container without `CBB_KEYS_IN_FILE=yes`, or a service without root. |
| `bus/record`, `records/files` | The disk refused a record. |
| `recovery/card` | The YubiKey did not take the key; the details say why. |
| `process/unknown` | The process is over, or another one took its place. |
| `process/answer` | The process waits for something else. |
| `process/busy` | An answer is being carried out: the YubiKey waits for its touch. |

## Not built

Each other call has its final form in `core/src/bus/group.rs` and answers
`bus/not_built` ("CBB cannot do this yet."); the cause names the function of the bus it will call.
CBB does nothing in its place. Once a call has its body, its line leaves this table.

| Call | Function of the bus |
|---|---|
| `join`: a new device shows its code or digits, or takes the host's code | `cpb_core_start_bootstrapping` |
| `make_code`, `take_code`: the host's side of the same | `cpb_core_issue_bootstrapping_code` |
| `admit`, `remove`: a change that the group owner signs | `cpb_core_approve_draft` |
| `rename`: another name for a device | none: the bus lets the group owner name a device only when it is admitted |
| `close`: the group ends for everybody | `cpb_core_sign_group_closure` |
| `move_here`: another host, with the recovery key and the copy of the group | `cpb_core_take_group_copy` |

## Not kept elsewhere yet

The recovery key moves the group with a copy of the group's state. The bus gives that copy at each
change, and the host keeps it in the record `GroupCopy`. No other place has it, so a group whose host is
lost cannot be moved yet: its person makes a new one. CBB is not released before the copy is
[kept elsewhere](bus.md#not-built).

## Tests

- `core/tests/create.rs`: a new group on the real bus, a cut at every record, an owner that does not
  sign, and where the keys are and are not.
- `engine/tests/create.rs`: the process, each answer, and a cut at every step.
- `core/tests/simulation.rs`: groups made and living [in any trouble](testing.md#the-simulation).
