<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-51: Admin CAs in computer-created groups

- Status: accepted

## Decision

In a group a computer creates, only the creating computer (the root) and the members it makes
admins hold CA keys, through the admin CAs of [D-33](0033-several-equal-admin-phones.md) under a
root with path length 1; any device but the root is removed by a record without a new group, and a
lost root is taken over by an admin.
