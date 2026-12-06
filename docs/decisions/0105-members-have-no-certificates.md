<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-105: Members have no certificates

- Status: accepted

## Decision

Members have no certificates: TLS proves the key, and the records alone say who is in the group.
Every system presents the key in one fixed container, a certificate template in which only the key
and the serial taken from it change and whose signature no reader looks at; a raw public key is not
used, since Go and the phones' TLS do not offer it. No server name is sent.
