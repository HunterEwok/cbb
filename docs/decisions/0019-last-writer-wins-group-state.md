<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-19: Last-writer-wins group state

- Status: replaced by [D-85](0085-one-clipboard-rule-and-live-window.md)

## Context

The first version kept that rule in the group state, and a review showed that the group could then
split for good.

## Decision

The group state is last-writer-wins; the protection of copies made during a disconnect applies only
to writing the local clipboard (live window 60 s, rejoin window 30 s).
