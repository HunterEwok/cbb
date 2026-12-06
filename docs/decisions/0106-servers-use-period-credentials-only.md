<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-106: Servers use period credentials only

- Status: accepted
- Decided: the owner, 2026-11-20

## Decision

A forwarder and a relay take a device by its period's credentials only; registering with the
group's records is gone, so a server never sees a root, a record or a device ID. Neither server
speaks the protocol of 0.5 beside its own (one ALPN each): 0.5 has no users to keep (the owner,
2026-11-20).

## Consequences

When the root stays away longer than a period lasts, sync away from home stops until it returns,
rather than fall back to a way that shows the group to the server. In 0.6 the Go forwarder reads
the format's profile, frames, envelopes and credentials with a reader of its own, `internal/blind`,
held to the Rust core by the vectors of `testdata/format` and fuzzed on the nightly run
(`testdata/format/check` shares no code with it); 0.7 moves these rules to one Rust implementation.
