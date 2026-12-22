<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-160: The core stands on the Ciphered Private Bus

- Status: accepted
- Decided: the owner, 2026-12-22

## Decision

CBB has three levels (the owner, 2026-12-22). The Ciphered Private Bus (CPB) is the trusted base:
devices, keys, sessions, rights and transfers. CBB's own core is the second level: it does only what
the bus cannot do, and it alone calls the bus. The apps are the third level and talk to the core.

The bus is taken as it is. CBB reports errors of the bus and may propose a serious improvement; what
does not fit the bus leaves CBB. Every group uses one cipher suite, `0x0003`, in which all
signatures are post-quantum.

Code that the bus replaces is deleted in the change that brings its replacement. No second core runs
beside the new one, and nothing is kept for groups of older versions. The work goes into `main`, and
0.6 has no more releases.

## Consequences

The core (`core/`, [On the bus](../bus.md)) is the second level, and its module `bus` alone calls the
bus. The bus is pinned to a commit of its repository. No device makes or joins a group until the bus
creates groups and admits devices. A release between these steps is not possible from `main`.

## Ruled out

Two engines side by side behind a build option; the core of 0.6 kept as a reference for tests; the
C interface of the bus; requests to the bus for small changes.
