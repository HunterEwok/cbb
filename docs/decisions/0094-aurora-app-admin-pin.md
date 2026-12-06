<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-94: Aurora app admin PIN

- Status: accepted

## Decision

The Aurora app asks for a PIN of its own before its root or admin key signs, in place of the
system's confirmation, which Aurora OS 5.1.5 gives no regular app (its authentication service is
outside the app's sandbox, and there is no API for the fingerprint: a probe on the R570E, and Open
Mobile Platform's answer of 2026-11-09). The key sits in a second OP-TEE token of the app (the slot
"APP"), whose user PIN the user chooses, at least four digits, and the TEE checks; seven wrong PINs
lock it for good, since its SO PIN is random and kept nowhere, and the phone then stays a member.
The member key stays in the token QCA makes, so sync needs no PIN. The app wipes the PIN once the
TEE has it and keeps the token logged in for five minutes after its last use, as long as the iPhone
app trusts one Face ID, while it is on the screen; renewals go only then.

## Ruled out

Ruled out: no confirmation at all, a PIN only the app checks, a PUK to unlock the key, and the
routes Open Mobile Platform suggested (a partner agreement as a company, EBS, Gosuslugi, Max), which
do not fit a free app without accounts.
