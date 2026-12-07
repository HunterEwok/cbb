<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-70: Offline and strict key attestation

- Status: accepted

## Decision

Attestation checked without asking anyone (Android chains, a TPM whose maker's certificate is on
the chip) marks a key "proven" at the default level too, since nothing leaves the group. The strict
level ([D-66](0066-group-key-level.md)) also accepts App Attest for Apple devices, noted as weaker
because it proves the app and not the key, accepts only Android chains issued through Remote Key
Provisioning, and only there asks Intel or AMD for a TPM's certificate. Google's list of revoked
attestation keys is fetched by `cbb.tools` once a day and served signed, so no device asks Google.
Relocked custom systems such as GrapheneOS count as hardware.
