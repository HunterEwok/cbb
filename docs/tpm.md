<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Keys in the TPM

For engineers who work on the service, and for whoever reviews it. How `cbb` uses the TPM 2.0 of a
Linux or Windows computer: the commands, the protected session, how a chip is known again, the errors.

The TPM keeps one secret for CBB: the key of the folder with the group's records
([On the bus](bus.md#records-on-a-disk)). The key leaves the chip in a blob that this chip alone opens.
`cbb` speaks with the chip itself, without `cbb-helper` and without a library of the system.

| Part | Does |
|---|---|
| `member/src/tpm/wire.rs` | The TPM's encoding: numbers, and buffers behind their length. |
| `member/src/tpm/session.rs` | The protected session. |
| `member/src/tpm/chip.rs` | The commands, the templates, and which key is the parent. |
| `member/src/tpm/device.rs` | The way to the chip on each system. |
| `member/src/vault.rs` | What goes into the chip, and what into a file. |

The numbers of clauses, tables, and equations are those of the *TPM 2.0 Library Specification*, version
185 of March 2026, with its errata version 1. "P1" is Part 1, Architecture. "P2" is Part 2, Structures.
"P3" is Part 3, Commands. No erratum touches what this page uses.

## What it protects from

| Who | Gets the key |
|---|---|
| Has the disk or a copy of it | No. |
| Has a copy of the disk, and access to the wires | Yes. The blob and the object's password lie on the disk. |
| Listens on the wires between the processor and the chip | No. The key crosses them encrypted. |
| Sits on those wires and sends commands of its own, without the disk | No. The object has a password, which lies on the disk. |
| Sat on them, in the chip's place, when the key was sealed | Yes. That happens once for each group: see [the same chip](#the-same-chip). |
| Has the whole computer, and starts another system from another disk | Yes. The blob is not bound to a state of the system. |
| Is the administrator, or the service's user, while the system runs | Yes. |
| Recorded the wires, and has a quantum computer later | Yes. The session's key agreement is P-256. |

- **The state of the system is not part of the seal.** Bound to it (PCR), the blob would stop opening
  after each update of the firmware or the boot loader, and the device would be out of its group.
- **The service starts without a person**, so no PIN guards the object.

## Commands

| Command | For | Authorized by | In the session |
|---|---|---|---|
| `TPM2_CreatePrimary` (P3 24.1) | Makes the storage root key from the template | The owner's password, empty | No: there is no key yet to protect a session with. |
| `TPM2_ReadPublic` (P3 12.4) | Reads the root key that the system keeps | Nothing | No: the same reason. |
| `TPM2_StartAuthSession` (P3 11.1) | Begins the session | Nothing | It begins here. Only a point and random numbers cross. |
| `TPM2_Create` (P3 12.1) | Seals the key | The session, with the parent's empty password | Yes: the secret and the object's password go in encrypted, and the HMAC guards the answer. |
| `TPM2_Create`, on Windows | Makes the storage key of CBB under the root key that the system keeps | The root key's password, empty | No: that root key is an RSA key, and CBB salts a session with P-256 only. No secret crosses, but the answer brings a public key: see [the same chip](#the-same-chip). |
| `TPM2_Load` (P3 12.2) | Loads the blob | The parent's password, empty | No: the blob is encrypted by the chip and has the chip's own HMAC. |
| `TPM2_Unseal` (P3 12.7) | Gives the key back | The session, with the object's password | Yes: the key comes back encrypted. |
| `TPM2_FlushContext` (P3 28.4) | Forgets an object or the session | Nothing | No: the specification forbids it. |

- **An answer outside the session proves nothing.** Whoever sits on the wires may change it. `cbb`
  takes from such an answer only a handle, a public key, which is held to
  [the Name it keeps](#the-same-chip), the blob of its storage key, and the first nonce, which enters the
  session's key.
- **A Name is computed, never read.** The Name of an object is the hash of its public area (P1 table 9).
  It goes into the HMAC of each command in the session, so the chip refuses the command if the handle
  leads to another object.
- **A public area is compared with its template.** All but the unique part must be equal, byte for byte.
- **A refusal is outside the session too.** So no refusal of a command ever puts the key into a file:
  see [what goes into a file](#errors).

### The objects

All have SHA-256 as the hash of the Name, and the attributes `fixedTPM`, `fixedParent`, `userWithAuth`
and `noDA`: they never leave the chip, and a wrong password does not lock it (P1 16.8.1).

| Object | Kind | More attributes | Password |
|---|---|---|---|
| Storage root key | P-256, AES-128-CFB for its children | `sensitiveDataOrigin`, `restricted`, `decrypt` | Empty |
| Storage key under a root key that the system keeps | The same | The same | Empty |
| The sealed key | `TPM_ALG_KEYEDHASH`, no scheme | None | 32 random bytes |

The root key's template is the shared one of TCG's *Provisioning Guidance* (7.5.1), over template L-2 of
the *EK Credential Profile*. Its unique part is two coordinates of 32 zero bytes. An empty unique part
is valid too, and gives another key.

## The session

One HMAC session for each command that carries the secret: SHA-256, AES-128-CFB, salted, bound to no
object. It authorizes the command, encrypts the secret in it or in the answer, and guards both with an
HMAC. It ends with the command.

### Its keys

| Value | How | Clause |
|---|---|---|
| `KDFa(key, label, U, V)` | HMAC-SHA-256 with `key` over the counter `00000001`, `label`, a zero byte, `U`, `V`, and the length `00000100` (256 bits). One round, 32 bytes. | P1 8.4.10.2, equations 6 to 8 |
| `KDFe(Z, label, U, V)` | SHA-256 over the counter `00000001`, `Z`, `label`, a zero byte, `U`, `V`. One round, 32 bytes. | P1 8.4.10.3, equations 9 to 12 |
| `Z` | The x-coordinate of ECDH between a new P-256 key and the parent's public key | P1 44.7 |
| `salt` | `KDFe(Z, "SECRET", x of the new key, x of the parent)`. The hash is that of the parent's Name. | P1 44.7, equation 63; P1 16.6.13 |
| `sessionKey` | `KDFa(salt, "ATH", first nonceTPM, first nonceCaller)` | P1 16.6.11, equation 23 |
| `sessionValue` | `sessionKey`, then the password of the object that the session authorizes | P1 16.6.5, 18.1 |
| The parameter's key | `KDFa(sessionValue, "CFB", nonceNewer, nonceOlder)`: 16 bytes of the AES key, then 16 of the IV | P1 18.3, equation 32 |

- Every coordinate is 32 bytes long here, with zeros in front of a shorter one.
- The chip gets the new key's public point as `encryptedSalt`: two coordinates, each behind its length
  (P3 11.1.1).
- A password that ends in zero bytes loses them inside the chip (P1 16.6.4.3), so `cbb` never makes one.
- If the upper half of the AES key is zero, `cbb` gives the session up (P1 8.4.10.4). That happens
  once in 2^64 sessions.

### Nonces

| Moment | nonceCaller | nonceTPM |
|---|---|---|
| `TPM2_StartAuthSession` | 16 random bytes of `cbb` | 16 bytes of the chip, in the answer |
| Before the command | 16 new random bytes: the newer one | The chip's last one: the older one |
| In the answer | That of the command: the older one | New, in the answer: the newer one |

- The chip answers with nonces as long as the first one of `cbb` (P1 16.6.3.2). Another length is refused.
- An HMAC and a parameter's key take the newer nonce first, then the older one. The nonces go in
  without their lengths (P1 16.6.6).
- A refused command changes no nonce in the chip (P2 6.6.1), so `cbb` may send the same bytes again.

### The command

1. Take a new nonce. For `TPM2_Create`, encrypt the first parameter, without its length.
2. `cpHash` is SHA-256 over the command code, the Names of its handles, and the parameters as they go
   out, the first one encrypted (P1 15.7, equation 15; P1 18.1).
3. The HMAC, under `sessionValue`, is over `cpHash`, nonceCaller, nonceTPM, and the attributes (P1 16.6.5,
   equation 17).
4. The attributes are `continueSession`, and `decrypt` for `TPM2_Create` or `encrypt` for
   `TPM2_Unseal` (P1 15.6.4). They are named from the chip's side.

The nonce of a second session is never part of the HMAC: there is only one session, the first
(P1 16.6.3.4).

### The answer

In this order, and the first thing that is wrong ends the session:

1. The length in the header is that of the answer. The response code is zero, and the tag is that of
   the command.
2. The parameters and the one authorization fill the answer to its last byte.
3. `rpHash` is SHA-256 over the response code, the command code, and the parameters as they came
   (P1 15.8, equation 16).
4. The HMAC over `rpHash`, the new nonceTPM, nonceCaller and the attributes is right. The comparison
   takes the same time wherever they differ.
5. The attributes are those that were sent.
6. Only then the first parameter of `TPM2_Unseal` is decrypted.

## The parent key

| The chip | Parent | Kept in the record |
|---|---|---|
| Its owner has no password, as on most Linux computers | The root key from the template, made anew at each start | The root key's Name |
| Its owner has a password, and the system keeps a root key at `0x81000001`, as Windows does | A storage key of CBB under that root key | The root key's Name, and the storage key's blob |
| Its owner has a password, and nothing is at `0x81000001` | None: the seal fails | |

- **Why a key of CBB on Windows.** Windows gives the owner a random password and forgets it, and its
  root key is an RSA key. The storage key needs no password of the owner. With it, the session has one
  form on every computer, P-256, and `cbb` needs no RSA for the TPM.
- The object at `0x81000001` must be `fixedTPM`, `restricted` and `decrypt`, with SHA-256 as the hash of its
  Name. Nothing else in it is read; its Name is the hash of its bytes.
- The template comes first. The system's root key is used after `TPM2_CreatePrimary` was refused with
  `TPM_RC_BAD_AUTH` or `TPM_RC_HIERARCHY`. Once `key.json` is there, it says which parent is right.
- **An owner who sets a password later** closes the way to the root key from the template. If the system
  keeps the same root key at `0x81000001`, by its Name, `cbb` opens the key with that one. Else the key
  does not open until the password is gone. It is not lost.

### The same chip

`key.json` keeps the root key's Name beside the blob, 34 bytes. After each start `cbb` compares it with
the Name of the root key that it found. This comes before the session begins and before anything is loaded.

Another Name means that the chip was cleared, that the disk is in another computer, or that the answer
was changed on its way. `cbb` closes the way to the chip and asks once more. If the Name is another one
again, the group on this device cannot be opened:

- The person reads that the security chip of this device does not have the key to its group. If the disk
  was in another computer, it belongs back there. Otherwise the device leaves the group and joins it again.
- CBB erases nothing. With the right chip, the group opens again.

What the Name does not do:

- **It does not prove a real TPM.** The first Name is taken as it comes. Whoever was on the wires at that
  moment, in the chip's place, sees every key that is sealed under it.
- **On Windows it guards less.** The session is salted with the storage key of CBB, not with the root key. The
  answer that brings the storage key can be changed on its way, once: whoever did it has the same as
  at a first sealing in the chip's place. From then on the public part of that key in `key.json`
  is what the session relies on, not the root key.
- **The first time comes again with each group.** A group that is left goes with its `key.json`, and the
  Name in it. `cbb` does not keep the Name for the next one: after a TPM was cleared for a good reason, or a
  mainboard was replaced, the person would be asked about a change that they cannot check.
- **It does not guard the file.** Whoever can write `key.json` can write another Name into it. That gives
  them no key: the blob still opens in the old chip alone.
- **It does not stop whoever runs commands on this computer** as the service's user or the administrator.

## The way to the chip

| System | Way | No TPM | Not allowed |
|---|---|---|---|
| Linux | `/dev/tpmrm0`, the kernel's resource manager | The device file is missing | `EACCES`, `EPERM` |
| Windows | TPM Base Services: `Tbsi_Context_Create`, `Tbsip_Submit_Command` | `TBS_E_TPM_NOT_FOUND`, or a TPM 1.2 | `TBS_E_ACCESS_DENIED` |
| Others | None: they have no `/dev/tpmrm0` | Always | |

- **Never `/dev/tpm0`.** It has no resource manager, and one program there takes the chip from all the
  others. A chip that has only that file counts as missing, and the log says so.
- **Few places in the chip.** `cbb` holds at most two objects and one session at a time. A TPM has room
  for two at least (P1 38.3). It keeps nothing loaded between two uses, and flushes after errors too.
  When the program ends, the kernel and TPM Base Services flush the rest.
- **On Windows** the driver has a fixed list of commands that it lets through. A command that is not on
  it gives an error of TPM Base Services; an error of the chip itself comes in the answer.
- **Sixty seconds.** The chip runs on a thread of its own, and has 60 seconds for one key with all its
  commands. After that the start goes on with an error, never with a key in a file.

## Memory

The key, the object's password, `Z`, the salt, the session's keys, and the plain form of a parameter are
wiped as soon as they are not needed.

- A command is written into a buffer that is as large as the longest command from the start. It never
  moves while it grows, so no copy stays behind.
- `Z` and the new P-256 key wipe themselves (`p256`). The states of SHA-256, HMAC and AES do with the
  feature `zeroize` of their crates, which is on.
- A hash that is a secret is written straight into a buffer that wipes itself.
- The object's password is wiped where the chip's commands use it. The copies made while `key.json` is
  read and written are not: the password lies open in that file.
- The buffers of the kernel, of TPM Base Services and of the chip's driver are out of reach. They get
  only the encrypted form.
- What the compiler puts on the stack or into registers for a moment is not covered.

## Errors

**What goes into a file.** The key lies open in `key.json` only if the system says that there is no TPM,
if the service may not open it, or with `CBB_TPM=off`. The log says which. Everything else is an error.

| What happens | Code | What the details say |
|---|---|---|
| The TPM is gone, or closed to the service, and a record needs it | `records/key` | The path and the system's error |
| Another Name, twice | `records/key_lost` | Both Names |
| The chip refuses the blob (`TPM_RC_INTEGRITY`), and the Name is right | `records/damaged` | The command, and the response code |
| The owner has a password now, and the system does not keep the same root key | `records/key` | The command, and the response code |
| The chip is busy: `TPM_RC_RETRY`, `TPM_RC_YIELDED`, `TPM_RC_TESTING`, `TPM_RC_NV_RATE` | None | The same command goes again after 20 ms, then after twice as long each time, within the 60 seconds |
| No room in the chip: `TPM_RC_OBJECT_MEMORY`, `TPM_RC_SESSION_MEMORY`, and their like | `records/key` | The command, and the response code |
| Any other refusal | `records/key` | The command, and the response code |
| An answer with a wrong HMAC | `records/key` | The command: "the answer was changed on its way" |
| An answer that has no right form | `records/key` | The command, and what is wrong |
| No answer in 60 seconds | `records/key` | The command |

- **A response code is taken apart** (P2 6.6.2): the name of the error, and the number of the handle, the
  parameter or the session it is about. So `0x1df` reads `TPM_RC_INTEGRITY, parameter 1 (0x1df)`. A code
  that `cbb` has no name for is shown as the number. An error of TPM Base Services has its name and number.
- **In a release** the person reads the sentence. The details are in the log.
- **In debug** the details stand under the sentence, and the log has a line for each command: its name,
  its response code, and how long it took. No line has a parameter in it.
- The switch is that of the whole program ([Error messages](reference/errors.md)).

Release:

```text
cbb: This device cannot open its saved group.
```

Debug:

```text
cbb: This device cannot open its saved group.
  details: the key is under tpm: the TPM refused TPM2_CreatePrimary: TPM_RC_BAD_AUTH, session 1 (0x9a2)
```

## Tests

| Test | Shows |
|---|---|
| Known answers | `KDFa`, `KDFe`, the salt, both HMACs and the encryption, with numbers that go-tpm made. AES-CFB with the numbers of NIST SP 800-38A. |
| A software TPM, `swtpm` | Seal, start again, unseal, on a chip without a password of the owner and on one set up as Windows does it, with an RSA root key. |
| Another chip | A blob of one `swtpm` in another; a chip that was cleared; a password of the owner set later, with the same root key kept by the system and without it. Each gives its code. |
| In between | A program between `cbb` and `swtpm` changes each byte of each message, one after another. Each run fails, or ends with the right key. |
| On the wires | Neither the key nor the password is in the traffic. With another password the chip refuses to unseal. |
| No way into a file | Each answer of the chip becomes a refusal, for each code in the table, and silence. The key is never in a file afterwards. |
| No room | A chip with every place taken gives an error, and works once there is room. |
| Memory | An allocator for tests looks into each block that is given back. The key and the password are in none. |
| Any bytes | The fuzz target `tpm` reads any bytes as answers ([Differential fuzzing](differential.md)). |

A test never opens the TPM of the computer it runs on: a test build knows only the address in
`CBB_TPM_SIMULATOR`. CI fails if `swtpm` is missing (`CBB_TPM_REQUIRED`).
