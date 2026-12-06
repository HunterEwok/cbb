<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-58: Images and files use text protection

- Status: partly replaced by [D-84](0084-end-to-end-sealed-copies.md)

## Decision

Images and files have the protection of text: member TLS at home, and away from home only the
group's tunnel with member TLS inside it; no further layer is needed, since only group members ever
hold the plaintext.
