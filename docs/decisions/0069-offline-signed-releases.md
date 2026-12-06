<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-69: Offline-signed releases

- Status: accepted

## Decision

Releases are signed with the project's own keys, never in CI: two offline root keys (on two
hardware keys) certify a release key in the Secure Enclave of the owner's Mac, all P-256 in the
records' envelope; each release has a signed manifest of its files and a signed channel pointer
with an expiry; a program accepts only a version above the highest it has seen; CI builds a draft
that is published only after the owner signs; GitHub Releases is the source and `dl.cbb.tools` a
mirror, and members pass the signed manifest and archives to each other.
