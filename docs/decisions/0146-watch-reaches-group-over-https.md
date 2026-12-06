<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-146: Watch reaches group over HTTPS

- Status: accepted
- Decided: the owner, 2026-12-05

## Context

A probe on an Apple Watch Ultra showed what it may use: TCP and UDP on 127.0.0.1, so the member's
tunnel (GotaTun, AmneziaWG) runs on the watch as it is; URLSession's streamed download and uploads,
about a second each on the watch's own Wi-Fi or cellular network, which the system wakes for a
request and lets sleep a few seconds to a minute after; nothing to the internet but URLSession, so
the watch's XHTTP goes through the app's web (`cbb_member_set_web`) and its AmneziaWG only inside
VLESS, and a group whose hub has no forwarder with VLESS is out of a lone watch's reach.

## Decision

A watch reaches its group away from its phone over HTTPS through a forwarder, only when its person
turns on its own network in the watch's app, which is off by default (the owner, 2026-12-05):
watchOS gives an app no sockets but HTTPS (TN3135), so the watch speaks XHTTP to a hub through a
forwarder the group's records name (the project's or anyone's, never an address built in), reads
the records and sends records and commands its own key signed; a push from the push service tells
it when to read again. It needs a member key of its own on the watch, named in the root's record:
the watch makes it in its Secure Enclave when its phone adds it, signing without its person after
the first unlock, as an iPhone's member key does, and the root's `device` record names it, so the
watch's device ID comes from it (the owner, 2026-12-05); a watch added before has none and is added
again to use its own network.

The watch joins as any device does, through the hub, never through its phone alone (the owner,
2026-12-05): it shows a QR code of its key and a one-time code, a phone of the group scans it, and
the phone makes a remote invitation for the watch that carries, beside the guest path, the hub's
way through its forwarder over VLESS; its own iPhone hands it the invitation over
WatchConnectivity, and the watch joins through the hub over its own network. That way's VLESS user
ID is the group's, not one-time, which a watch's invitation therefore carries as it carries the
obfuscation settings (A-46). With it off the watch reaches the group only through its phone, and
with it on too while the phone is in reach: the watch uses its own Wi-Fi or cellular network only
when its phone is not, and goes back to the phone once it is (the owner, 2026-12-05).

## Ruled out

Ruled out: WatchConnectivity, which carries app data only within range of the phone; a mailbox
server of a new kind; push alone, which carries no records.
