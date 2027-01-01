<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The owner of a group

For engineers who work on the core. A group on the [Ciphered Private Bus](bus.md) belongs to its
*group owner*, a person. Their owner key signs every change of the group; the host keeps it and
signs nothing without the person. Another host has another owner key, and the recovery key begins its time. The calls are in `core/src/bus/group.rs`, their use on a computer or a phone
in `engine/src/cpb/process.rs`.

## The keys of the group owner

| Key | Does | Kept |
|---|---|---|
| Owner key | Signs every change of the group, from its creation or its last move to the next one: the bus calls that time an epoch | On the host: [in its chip](#an-owner-key-born-in-the-chip), or sealed in the record `Owner` |
| Recovery key | Moves the group to another host, where it confirms the owner key of the new epoch, once; signs the closure | By the person alone, on paper or a YubiKey |
| The first confirming key | Confirms the owner key of a new group, and nothing else | In memory, for the length of the creation |
| Closure: a message and no key | Ends the group for every device | On the host, beside the owner key |

All these keys are ML-DSA-87, and 32 random bytes make each of them that is not born in a chip.

- **Every epoch has an owner key of its own.** Each group state carries the confirmation of the key that signed
  it, so a device needs nothing else to check it. The bus takes no second owner key in one epoch. The recovery
  key never becomes the owner key.
- **The first confirming key goes at once.** Otherwise a key that confirmed an owner key is kept until a copy of
  the group is outside the host, for the case that the host is lost. A new group has its host alone: no device
  could have such a copy, and the person makes a new group instead.
- **The closure is signed at the creation.** Only the recovery key can sign it, and the host has that key for
  the length of the creation alone. So the host can close the group later without asking for the sheet.
- **The record `Owner`** (`engine/src/cpb/owner.rs`) is sealed like every record, and what is in it once more
  under a random key of its own. That key is wrapped by what wraps the [key of the
  folder](bus.md#records-on-a-disk): the TPM or the Secure Enclave of the computer. On a phone it is wrapped by
  a [key of its own](#on-a-phone). The start of the group opens the outer seal only. The inner one opens for one
  change that the person confirmed. Under that random key lie the closure and one key more, and only that one
  opens the owner key. So who gets the inner key can sign a change and cannot end the group: this is all that
  the [lock of an admin](#the-locks-of-the-admins) holds.
- **A computer without such hardware** has both keys in files that only the service and the system's administrator
  read, as `keys_in` in the [status](core-api.md) says. That needs the direct consent of the person, asked
  before anything is made: `create_group` without `keys_in_file` answers `group/keys_in_file`, and the app
  asks and opens it again with the consent. `change_root` asks for the same consent. One call in the engine decides it
  (`owner_vault` in `engine/src/cpb/owner.rs`): it tries whether hardware seals a key. In a container
  `CBB_KEYS_IN_FILE=yes` is that consent, and without it the service makes no group; without root it makes none
  at all.

## Making a group

The app API opens the process `create_group` ([app API](api.md#processes)); `cbb new` and every app use it. The
bus finishes its whole work before the person sees anything:

1. A new device key is made, and the three keys of the group owner.
2. The recovery key proves that it exists, and the first confirming key confirms the owner key. That one signs a group
   with this device as its host and only member. Its sessions last a day at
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
| `owner/declined` | The person did not confirm. Nothing changed. |
| `owner/chip` | The security chip did not make a key or did not sign now; it can be tried again. |
| `owner/asking` | The question about another change is on the screen, or several were declined in a row. |
| `owner/nobody` | A Mac: nobody is at its screen with CBB running, and the [owner key in its chip](#an-owner-key-born-in-the-chip) is confirmed there. |
| `owner/other_person` | A Mac: another user than the one who made the group is at the screen. |
| `records/key` | The hardware did not answer now; it can be tried again. |
| `records/key_lost` | The hardware does not have the key of the owner's keys any more. |
| `records/full` | The disk has no room for a record. |
| `bus/record`, `records/files` | The disk refused a record for another reason. |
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
- **Making a group asks once**, and so does each change of it: the opened bytes are not kept, so every change
  opens them again. On an iPhone, HarmonyOS, Aurora OS and Android 10 one confirmation does for the changes of the next 30 seconds.
  From Android 11 on the Keystore asks for each operation of its own (`Authenticator.kt`).
- **To seal asks nobody** on an iPhone, which takes a public key for it, and from Android 11 on. There the app
  draws the AES key, seals with it, gives it to the Keystore, which only opens with it and never lets it out, and erases it. The
  bytes that it seals are in the app's memory at that moment too. Android 11 takes no key into StrongBox, so a phone that has one makes
  the key there and asks once more when a group is made.
- **A phone that went from Android 10 to a newer one** keeps its group (`OwnerKeys.kt`). The first change there opens the
  old key once more and seals the same bytes to a new key that asks for each operation. The old one goes once the new one has
  opened them, so a phone that stops on the way always has one that does.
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
| Android | AES-256-GCM in the Keystore, in StrongBox when there is one (`OwnerKeys.kt`) | Fingerprint, face or the screen lock |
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

## An owner key born in the chip

Some security chips make keys of ML-DSA-87 themselves. There the owner key is born in the chip and never leaves it,
so nobody can copy it, not with the whole disk and not with a changed program. The other keys of the group owner
stay 32 random bytes: the recovery key has to go on paper, and the closure is a message.

| System | The key | Confirms |
|---|---|---|
| iPhone, iPad with iOS 26 | Secure Enclave (`ChipOwnerKey.swift`) | Face ID, Touch ID or the passcode |
| Mac with macOS 26 | Secure Enclave, through the program `cbb-owner-key` | Touch ID, Apple Watch or the password |
| Android with KeyMint 5 | Keystore, in StrongBox or else in the TEE (`ChipOwnerKey.kt`) | Fingerprint, face or the screen lock |
| HarmonyOS, Aurora OS, Linux, Windows | None: HUKS, OP-TEE and the TPM do not know ML-DSA | |

- **The way is chosen once**, when a group is made or moves here (`new_owner` in `engine/src/cpb/chip.rs`), and a sealed
  key never goes into the chip later. The version of a system does not say what its chip can, so the engine asks
  for a key. Is there none, or does its first signature not hold, the group gets a sealed owner key as above, and the log says
  why. A chip that fails this once is an error (`owner/chip`), and no group is made.
- **A key is lost** (`records/key_lost`) only when the chip says so. A Mac and an iPhone do not always say it: there a trial key,
  which asks nobody, has to sign while the owner key does not. Everything else can be tried again (`owner/chip`).
- **`owner_key`** in the [status](core-api.md) and in the group's snapshot says `chip`, `sealed` or `file`.
- **The record `Owner`** then has what the chip knows its key by, the public key, and the closure, sealed as always.
- **One question at a time.** The bus names the bytes to sign, and the group goes on while the person looks at the question. Another
  change waits its turn. A person who declines changed nothing (`owner/declined`).
- **A confirmation** does for 30 seconds of changes on an iPhone and a Mac. Making and moving a group ask anew each time, and on an
  iPhone that one also seals the closure. Android asks for each signature, and once more when a group is made or moves here: there the
  key of the closure opens for the first time.
- **The chip cannot tell what it signs.** The question says what the program tells it. So a changed program on the host can have another
  change signed than the one the person reads, but only while they confirm.
- **Admins add nothing alone.** A lock opens a key that is on the disk, and here is none. `admins.alone` answers
  `admins/chip_key`. When a group with that setting moves here, the signature that begins the epoch
  turns it off, and the notice `admins_chip_key` says so.
- **Keys that no record names** are erased (`keep_only`): at the start, after a group ended, and after a making that was not finished.

### On a Mac

The service has no screen, and Apple gives such keys to Swift alone. So three programs do it:

1. The service (`member/src/service/chip.rs`) sends a request to `cbb agent` of the person at the screen, down a
   connection that the agent opened with the operation `owner_key`. The service checks the signature of the program at the other end.
2. The agent (`member/src/ownerkey.rs`) starts `cbb-owner-key` and puts the question in the language of the session.
3. `cbb-owner-key` (`apps/macos/OwnerKey`) asks, signs, and ends by itself 30 seconds after a confirmation. It has no network and no
   files. The request is four bytes of length and JSON of at most 128 KiB, both ways.

- **The key belongs to the person who made the group.** Its record has their user ID, and nobody else is asked
  (`owner/other_person`).
- **Making and moving a group ask twice**: the service asks whether this program may do it, as for every
  [admin action](design.md#confirming-admin-actions), and then the chip. The service cannot tell whether a public key comes from a chip, so
  without the first question any program in the session could begin a group with a key of its own.
- **A change asks once.** The chip's question takes the place of the system's prompt, also for an administrator: `sudo` does not get
  around it.
- **Nobody at the screen**, as over SSH: `owner/nobody`, and nothing is made. `cbb new -sealed` and `cbb recovery -sealed` keep the
  owner key sealed on such a computer; the program never chooses that by itself.

## The locks of the admins

A host can be in another room while an admin [adds a device](bus-joining.md#an-admin-carries-the-code). The group
owner may let it take in what its admins bring without asking the person there (`admins.alone`, `cbb admin -alone on`).
It is off until then, and it is a [setting of the group](bus-group.md#the-settings-of-the-group). The bus
signs only what the group owner approves and leaves it to the application how the owner key asks for that
(`api.md` of the bus, 5.4); here the person approves the device at the admin.

The owner key stays one. The inner key of the record `Owner`, which opens the owner key and not the closure, gets one more *lock* for each admin
(`engine/src/cpb/locks.rs`): it is sealed under a secret of the admin, and that once more under a key that the
hardware of the host wraps and gives back without a person. It takes both to open it.

- **The secret** is 32 random bytes. The admin makes it when it first brings a code with the setting on, keeps it in the record
  `admin-secret` under the key of its system that asks for a face, a finger or the screen lock, and sends it with the
  code. The host has it in memory for that one device and writes it nowhere.
- **The first device of each admin** is a question at the host as before (`then_alone` in `confirm`). The person's yes
  opens the owner key, and at that moment the host makes the lock from the secret that came with the code. From then
  on the devices of this admin come in alone.
- **One place says what the host signs for an admin**: `ForAdmin` in `locks.rs`. It takes in the device whose code
  the admin brought, and nothing else. Every other change takes the person at the host.
- **When a lock does not open**, because the admin has another secret or the hardware does not answer, the person at the host is asked,
  and their yes makes the lock anew. The log says why.
- **A lock goes without a key and without a question** (`core/src/bus/locks.rs`): with `admins.ask_again` (`cbb admin -ask`), when the
  setting is turned off, and by itself when the device is no admin any more, is removed, or its key is
  [copied](bus-group.md#a-key-that-is-copied). The admin erases its secret then too.
- **An admin with its key in a file** gets no lock: each device it brings is a question at the host.
- **The locks stay behind when the group moves.** They hold a key of the former host's record, and its hardware. The new
  host asks once about each admin again.

What a lock opens is the whole owner key, so the device of such an admin is to be kept as safe as the host. What follows
from that is in the [threat model](threat-model.md).

## The copy of the group

A new host needs what the group owner has signed. The bus gives that as the *copy of the group* at each change
(`format.md` of the bus, 11.5) and leaves it to the application where the copy is kept. CBB keeps it on the devices
of the group and nowhere else: no server and no cloud has one.

- **What is in it.** The bus's copy, which one it is, when it was made, the
  [settings](bus-group.md#the-settings-of-the-group) that belong to it, a public key made from the recovery
  key, the names of the last 16 recovery keys that moved the group, and for each key on a YubiKey the serial number,
  the slot and the hash of the slot's public key. No private key, but with the settings the
  [cards of the mailboxes](bus-exchange.md#over-a-server), so it lies sealed in the record `kept-copy`.
- **Who keeps it.** Every phone and computer of the group, unless the person takes it off the list on the
  host (`members.keep_copy`, `cbb group-copy -off`): then the device erases its copy. A watch and a small device
  have no room for it. A device that leaves the group or is removed erases it with everything else.
- **A change waits for nobody.** It is in force once the host has the copy with it on its own disk, also when no
  other device is on. `Member::renew_copy` then makes the record.
- **On its way** it is an ordinary content: each device says in its [state](bus-exchange.md#the-state-of-a-device) which
  copy it keeps, and the host which one it has. A device with an older one fetches that by its SHA-256 as it
  does [files](bus-exchange.md#files-and-long-texts), writes it and says its state anew. A device that was off gets
  the present one when it meets the host.
- **Who has the present one** the host shows (`group_copy` of each device in `devices.list`, `cbb status`). If the host
  is lost before any device has it, the last change is lost with it: a device removed by that change is in the
  list again after a move.

### For a device outside the group

A new phone has no copy, and the group's own messages do not reach it. So **a phone or a computer of the group
that keeps one has to be on in the same local network**. The new device asks every place with CBB there
([mDNS](bus.md#finding-each-other)), whatever its group, on a TLS connection of its own with the ALPN `cbb-copy/1`
(`core/src/bus/group_copy.rs`, `engine/src/cpb/lan/copies.rs`, `member/src/nearby.rs`):

1. It sends 32 bytes, the *name* of the recovery key: the SHA-256 of the public key that HKDF-SHA256 makes from
   the seed of the recovery key, for this use alone.
2. A device whose copy has that public key answers with its copy, sealed to it with
   HPKE (X-Wing, HKDF-SHA256, ChaCha20-Poly1305; `core/src/seal.rs`) and bound to this TLS connection. Beside the copy it gives its name, the state of
   the group and the settings that it knows now, and its present [local secret](bus.md#the-local-secret), by which
   the other devices find the new host.
3. A device that knows the name as that of a used recovery key proves so and gives nothing. Any other one closes the
   connection without a word.

The newest copy wins, and the later state that somebody names makes the list `older`. A device of the group takes
part in the same search, with its own copy among those found:

- **It asks first whom it knows**: the devices it has a connection with, and the places it has found (`Lan::places`).
- **It never asks itself.** The search lasts 3 seconds once another device answered with a copy or with the word that the key was
  used, and 10 seconds before that; a place that was asked has the time to answer. Its own copy makes the search no shorter.
- **Nobody else answered** (`alone` in `preview`): the person hears that there may be a newer copy. When the key is a
  used one, going on [splits the group](#when-the-new-host-is-lost-too).

- **The seal hides** the names of the devices and the local secret, and proves nothing about who sent it. The bus
  checks every signature in the copy, so a false one is refused (`move/damaged`, `move/key`).
- **Who listens on the network** sees that a device asks for a copy, and about how long the answer is.
- **Who asks without the recovery key** gets nothing it can read. A former device of the group that kept the public
  key can have such answers made: one at a time and ten in a minute (`Times::copies`).

### Moves that a device has not heard of

- **Older copy.** A copy from before the last change can hold a device that was removed since. When a device that knows
  the later state is on in the same network, the list says so (`older`). When none is, nothing can say it,
  and the list says that nobody answered (`alone`): so the person looks at the list of devices after every move, and removes what does not belong.
- **Used recovery key.** Together with a copy from before the move it makes a group that goes on alone. Each device
  that knows of the move answers that the key is used, and the move ends (`move/used`).

## Moving the group

With the recovery key and the copy of the group another device becomes the host: a member, or a device that was
in no group. `core/src/bus/moving.rs` does it, and the process `change_root` (`engine/src/cpb/moving.rs`)
leads the person through it. `cbb recovery`, the iPhone, iPad and Mac apps open that process. The other
apps have no screens for its last steps yet ([the apps](apps.md#changing-the-main-device)).

A computer without hardware for the keys asks first whether they may lie in a file, as at
[a new group](#the-keys-of-the-group-owner) (`keys_in_file` in `change_root`).

1. The person types the recovery key or holds a YubiKey that has it (`need_key`). `look` checks the key
   with [each copy that is found](#for-a-device-outside-the-group), and the newest good one counts. A YubiKey with
   several keys: the person names the slot (`slot` of `card`).
2. They see the devices of the group, when the copy was made and who had it (`preview`), and take out the
   devices they do not want (`leave_out`). The list marks the former host (`main`), which stays unless they
   take it out: a screen names it, and says that a lost or stolen device has to be taken out. `confirm` names the version
   of the list they saw. The list says also when this device knows of a later state of the group than the
   copy has (`older`): a device removed since then may be in it again; and when no other device answered (`alone`).
   Whoever leads the person asks here whether [the key moved the group before](#when-the-new-host-is-lost-too).
3. They keep a new recovery key, which is good for nothing yet (`show_recovery`): on the sheet, on a YubiKey,
   in another slot than the old one, or they go on without it.
4. The vault asks for its [confirmation](#on-a-phone). The member that runs on this device stops, so
   that nothing changes its records.
5. `Offer::take` signs for exactly the devices the person saw, and `Moved::keep` writes the records.
   The device starts from its disk, which alone says whether it is the host now or what it was.

Until step 4 the device goes on as it is, and closing the process forgets both keys. After an error the
person sees the list again and keeps the new recovery key they have. A list that changed meanwhile is
shown anew, and signed only after another `confirm`.

**What is signed.** The recovery key signs one *owner key update*, which begins the next epoch and names the new recovery
key. It confirms the new owner key, which this device made a moment ago. The owner key signs the list of devices, and the
new recovery key signs the closure.

**When the used key goes.** The used recovery key is nowhere on the new host. The person destroys the sheet, but not at
once: until another phone or
computer of the group has the new [copy](#the-copy-of-the-group), it is needed to replace a new host that is lost.
The host says which one holds:

| Notice | When | The person |
|---|---|---|
| `last_recovery_key` | No other phone or computer has the new copy yet. In a group without another one it does not appear. | Keeps the used key |
| `former_recovery_key/…`, one for each key | One has it, named in `name`. For a key on a YubiKey also `yubikey`, its serial number, and `slot`. | Destroys the sheet and closes the notice, or has the key [erased from the YubiKey](protocol.md#erasing-a-used-recovery-key) (`recovery.erase`). `cbb recovery -destroy` does both. |

### When the new host is lost too

When a device of the group has its copy, the new recovery key moves the group as always. Before that only the old copies are
left, so the move is made again with the used key. The bus knows an owner key update by the two recovery keys
in it: the second move has to begin with the same update, and for that it needs the recovery key which the lost host made.

- **Both keys.** At the list of devices the person gives that one too (`sheet` or `card` again; `again` in `preview`).
  The move is then two updates: the one of the lost host, and one more that names a new recovery key.
  When several hosts were lost in a row, the person gives the key of each in turn. The devices that know a lost host
  follow, and so does that host when it is found.
- **Why one more.** The lost host may have had its owner key confirmed by the used recovery key, and one key confirms one
  owner key only: a device that saw the first takes no other in that epoch. So the epoch of the lost host gets no
  group state here, and the owner key of this device is of the next one. The update more is not needed when the lost host
  signed nothing; nobody can know that, and it does no harm. The bus leaves it to the application, because it lets the
  new host change the group only after the copy is saved elsewhere. CBB does not wait for that
  ([a change waits for nobody](#the-copy-of-the-group)), so it repeats the move this way.
- **The program cannot know** whether there was such a move, so it asks. Without the key it makes a second group: the
  devices that heard of the first move do not follow, say `not_met` after 3 days, and are added again. If one of them
  is on in the same network, the move ends before that (`move/used`).
- **Which device.** One that heard of the lost host cannot go back to the old copy (`move/other`). The group goes to
  one that was off since before, or to a new one.
- **What the lost host changed** is in no old copy. The devices it let in are not in the list and are added again; one
  that it removed is in it.

**After the move the person looks at the list of devices again**, whatever the copy said of its age: a device
that was removed while nobody here heard of it is in the group again, and is removed again.

**When it is approved.** The group owner may never sign two different updates with one recovery key, nor confirm two
owner keys with it (`goals.md` of the bus, assumption 1). By its `format.md`, 11.3 and 11.4, an approval is made when what is
signed lies in storage that outlives a power cut; a signature that is gone before that leaves nothing
behind. CBB signs everything in a core aside, whose records are in memory and which has no way to the
network. Until `keep` nothing signed is on the disk, in the log or in an error, so a move that ends early
approved nothing, and the recovery key stays good. With `keep` the move is approved.

- **One write.** The records of the bus, the sealed owner key with the closure, the local secrets, the
  settings and the new copy of the group take the place of the old records in one step
  ([Records on a disk](bus.md#records-on-a-disk)). A power cut leaves all the old ones or all the new
  ones.
- **The new owner key** gets to the disk in that one step, with the group that it signed. Without it nobody could change
  the group in this epoch.
- **The copy of the group.** The bus asks after each update whether the new copy is saved. The core aside says yes
  for the ones in between: only the last one is ever used, and it has all the changes in it.
- **The recovery key in memory.** Its seed and the private key made from it are overwritten once the process
  ends, whichever way.
- **Records that changed** since the signing are refused (`move/changed`): the move is made anew from
  the present ones and never put over them.
- **The start counter** of the host is higher than that of the member and of the core aside, so no
  session number comes twice.
- **The former host** hears of the move from the new one, becomes a member, and deletes its copy of the
  group and its owner key, the key first. All devices of the moved group may send to all.
- **On the local network** the new host finds a device that slept through the move by its
  [return key](bus.md#the-local-secret). The host has such a key for itself too, for the time when it is a
  member.

**What a move cannot do.** The new host has the owner key updates that are in the copy and those it made. A
device that misses an older one cannot follow, and is added again. A former host that is taken out while
it is off hears of it when it meets the new one, as any removed device. It goes on as the host of the old group,
alone or with devices that were taken out too, when it sleeps through more than 16 moves, or
comes when the new host no longer takes [the former local secret](bus.md#the-local-secret). Two devices that each keep a move made with the same
recovery key divide the group for good: so the person destroys the old key once
[it is of no use](#moving-the-group).

| Code | When |
|---|---|
| `recovery/sheet` | What was typed or scanned is no recovery key; the message says where it is wrong. |
| `move/no_copy` | No device in reach has a copy of the group for this recovery key. |
| `move/used` | The recovery key moved the group before, and a device here has the newer copy. |
| `move/same_key` | The same recovery key twice for [a move that is made again](#when-the-new-host-is-lost-too). |
| `move/going` | Another call came while the device changes. The caller tries again. |
| `move/host` | This device is the host. One that lost its owner key leaves the group, and another device takes it over. |
| `move/key` | The recovery key is not the one of this copy: of another group, or from before a move. |
| `move/removed` | The group owner took this device out. It leaves the group first. |
| `move/other` | The copy is of another group, or this device cannot get from its state to that of the copy. |
| `move/damaged` | The copy does not read, or a signature in it does not hold. |
| `move/changed` | The group or the records changed after the person saw the list. |
| `group/keys_in_file`, `group/keys` | As at [a new group](#making-a-group): no hardware here for the keys, or no such keys on this device. |

## Two states with one number

The owner key signs each state of the group once, and every state has its own number. When a device sees another
state than the one it has, with the same number and the signature of the same owner key, the key is stolen, or the main
device runs from an old copy of its records and signed anew what it had signed before.

- **The device** keeps the state it has and goes on with the others. The log has the moment, the notice
  `group_conflict` and `cbb status` tell the person. The bus says it once, so `core/src/bus/known.rs` keeps it over a
  restart.
- **The person** [moves the group](#moving-the-group) to another device with the recovery key. That makes a new owner
  key, and the notice goes with the old one. If somebody else could have got into the former main device, they leave it
  out in the same step.

## Not built

Each of these calls answers `bus/not_built` ("CBB cannot do this yet."), its cause says why, and nothing
changes. Once CBB does it, its line leaves this table.

| Call | Why |
|---|---|
| Another name for a device | The bus lets the group owner name a device only when it is admitted. |

## Tests

- `core/tests/create.rs`: a new group on the real bus, a cut at every record, an owner that does not
  sign, and where the keys are and are not.
- `core/tests/moving.rs`: the group moves to a member and to a device that was in none; each refusal, a
  cut and a failure at the write, a host that changed the group meanwhile, and what the former host keeps.
- `engine/tests/create.rs`: the process, each answer, and a cut at every step.
- `core/tests/copies.rs`: who has the copy and when; `core/src/bus/group_copy.rs`: its form, its keys and the
  answers. `engine/tests/others_off.rs`: changes while the other devices are off.
- `engine/tests/moving.rs`: the same of the move, with devices that talk over real connections;
  `moving/many.rs` moves a group again and again [in any trouble](testing.md#the-simulation).
- `core/tests/carried/locks.rs` and `engine/tests/joining/locks.rs`: who has a lock, what opens it and when it goes.
- `ffi/src/engine/phone/tests.rs`: a phone whose key seals, declines, fails or is lost.
- `engine/tests/moving/in_chip.rs` and `ffi/src/engine/phone/tests/chip.rs`: groups whose owner key is in a chip;
  `member/src/service/chip/tests.rs` and `member/src/ownerkey/tests.rs`: the way to it on a Mac.
- Each app has tests of its own key and of the sheet that stays after an error.
- `core/tests/simulation.rs`: groups made, moved and living [in any trouble](testing.md#the-simulation).
