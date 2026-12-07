<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-100: Strict CBOR for messages and records

- Status: partly replaced by [D-131](0131-preliminary-0-6-format-and-promises.md)

## Decision

In 0.6 the messages and the records move from JSON to one strict subset of CBOR, in which every
value has exactly one encoding; JSON stays for local settings, the control socket and the release
files. Everything that touches the core and the protocol is finished in 0.6, before the format
freezes ([D-92](0092-compatibility-from-0-6-on.md)), rather than spread over later versions.
