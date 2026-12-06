<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-107: Small device grants

- Status: partly replaced by [D-112](0112-ordinary-and-guarded-small-devices.md)

## Decision

A small device keeps the root's key and a short grant signed by the root in place of the records:
who may command it and with which classes, at most four devices it seals to, and the peers it talks
to, which are the only ones. A grant lasts about 35 days of the device's own running time, after
which it runs no dangerous command. It uses the members' TLS rather than a lighter channel of its
own; about 512 KB for the part of cbb is an aim, not a limit.
