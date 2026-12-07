<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-116: Core time constants

- Status: accepted

## Decision

The core's time constants: sealing keys a week (`keystore::WEEK_MS`), a period renewed at 30 days
and lasting 35 (`PERIOD_RENEW_MS`, `PERIOD_LIFETIME_MS` in `member/src/faces.rs`), and 35 days for
a silent device or admin (`copies::STATEMENT_MAX_AGE_MS`, which `beacon::MAX_AGE_MS` and
`records::set::ADMIN_SILENCE_MS` follow); no second number for admins, and no early key rotation on
a removal or a change of root, since each copy is sealed per reader. Reasons and sources: protocol
section 19, "Why the time constants have these values".
