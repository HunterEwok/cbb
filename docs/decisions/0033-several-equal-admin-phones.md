<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-33: Several equal admin phones

- Status: accepted

## Decision

Several equal admin phones: a root CA with path length 1 certifies an admin CA per phone, each key
in its own Secure Enclave or StrongBox, instead of one CA key copied between phones or backed up to
a cloud. Only the root makes admins; a remaining admin becomes the root with a signed root record.
