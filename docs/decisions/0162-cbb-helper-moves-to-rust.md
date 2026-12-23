<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-162: cbb-helper moves to Rust, step by step

- Status: accepted
- Decided: the owner, 2026-12-23

## Decision

What `cbb-helper` does moves into `cbb`, in this order, until nothing is left of it: the hardware that
keeps the key of the group's records, the attestation, the desktops, the TVs and the Bluetooth keyboard.
A part leaves Go in the same change that brings it in Rust. Nothing new is written in Go, and nothing
moves there from Rust.

## Consequences

The first part is done: `cbb` seals that key with the TPM ([Keys in the TPM](../tpm.md)) and the Secure
Enclave itself, so a computer without the helper keeps it in its hardware too.

- The commands and the session with the TPM are our own code on the cryptography that `cbb` has already.
  `cbb` stays one file, without a library of the system.
- The session is reviewed by somebody outside before a release has it.

## Ruled out

- `tss-esapi`: it needs a library in C on the computer.
- `tpm2-protocol`: it takes over the encoding, which is easy to test, not the session, for 11,577 lines
  of one author.
- The key store of Windows (CNG) for this key: another way there than on Linux, with other errors.
