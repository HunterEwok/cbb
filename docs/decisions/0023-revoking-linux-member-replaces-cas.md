<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-23: Revoking Linux member replaces both CAs

- Status: replaced by [D-51](0051-admin-cas-in-computer-created-groups.md)

## Decision

Revoking a Linux member replaces both CAs, because it holds their keys; members that were off still
trust the old CA until they pair again, and iPhones delete the old profile.
