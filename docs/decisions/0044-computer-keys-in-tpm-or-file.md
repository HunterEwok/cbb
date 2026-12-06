<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-44: Computer keys in TPM, Secure Enclave or file

- Status: accepted

## Decision

Computers keep their keys in the TPM or the Secure Enclave where they have one, and otherwise in a
file sealed as far as the system allows, shown as such in `cbb status`; keys are renewed on a
schedule.
