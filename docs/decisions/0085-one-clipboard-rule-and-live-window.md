<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-85: One clipboard rule and live window

- Status: accepted

## Decision

Every device follows one clipboard rule: a copy from another device goes into the clipboard while
it is live, for the group's live window after it was copied (one minute by default, 5 seconds to an
hour, set by the root or any admin in a signed `copies` record), counted in durations; once it has
passed, the copy is gone and the device's own copy of any age is what its button sends.

## Consequences

There is no rejoin window and no separate fetch, and a copy from a removed device is dropped even
before it is written.
