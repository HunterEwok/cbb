<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-75: Servers learn little and hold almost nothing

- Status: accepted

## Decision

Servers learn as little as can be kept from them: the forwarder keeps on disk only a hash of each
group's tag with the version of its newest credential
([D-67](0067-server-credentials-instead-of-group-records.md)), the relay holds pseudonyms rather
than device IDs, the credentials' lists are padded, and each device talks to the servers with its
own key renewed every 30 days and signed by the root, so a server cannot link a device across
renewals. No transparency report or warrant canary: the defence is that the servers hold almost
nothing.
