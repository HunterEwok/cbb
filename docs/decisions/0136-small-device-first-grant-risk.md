<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-136: Small device first grant risk

- Status: accepted
- Decided: the owner, 2026-12-02

## Decision

In 0.6 a small device without a grant takes its first grant from any admin its root admitted with
`admit`, even one removed since, since a leaf keeps no removals; the risk is written down rather
than closed (the owner, 2026-12-02), because leaves are not shipped in 0.6 and their format is
preliminary. Guarded leaves take only the root's grants.

## Consequences

0.7 closes it: a guarded leaf hears the root always and an admin only with a witness's signature on
the leaf's count, and the admin's `commands` mask reaches the leaf with it (threat-model, "Residual
risks").
