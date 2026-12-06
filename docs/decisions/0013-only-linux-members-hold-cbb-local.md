<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-13: Only Linux members hold cbb.local

- Status: replaced by [D-53](0053-cbb-local-held-by-ca-member.md)

## Decision

Only Linux members hold `cbb.local`; Macs never hold it (since
[D-46](0046-macs-listen-on-member-port.md) they listen too).
