<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-36: Computer as admin on request

- Status: accepted

## Decision

A computer can be an admin of a phone group, with an admin key in a file that the root phone
certifies on request, never by default: admitting from a terminal is worth a key outside a Secure
Enclave only to a user who asks for it.
