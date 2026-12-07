<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-155: Watch joins as a device without a camera

- Status: accepted
- Decided: the owner, 2026-12-07

## Decision

The watch joins and admits as any device without a camera (the owner, 2026-12-07). A watch in no
group shows **Join a group**, a QR code `cbb://watch?n=<name>&c=<nonce>` with 16 random bytes kept
until the watch is in a group or 10 minutes pass, drawn by the core (`cbb_qr_make`: watchOS has no QR code filter); the
iPhone it is paired with scans it on **Add a device**, asks "Add <name>?" and adds the watch over
WatchConnectivity as **Add Apple Watch** does, sending the nonce, and the watch makes its key only
while it shows that code, so a scan of another watch says that only its own iPhone adds it. A watch
has no window to dial, so this is the one way in. To admit, a watch that approves its iPhone's
actions ([D-145](0145-apple-watch-confirms-root-signing.md)) shows **Add a device**: after its
passcode it asks the iPhone near it to open a window with the iPhone's key, opened by the password
the watch keeps, and shows the window's QR code and six digits while the iPhone keeps the window
open; the new device scans the code or asks for the digits, and leaving the screen closes the
window. The watch never listens or dials itself.
