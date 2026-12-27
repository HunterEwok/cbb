<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The servers' budget

For engineers and security reviewers: how the project's servers bound what strangers can make them allocate or
compute, how their traffic is watched, and how reports of abuse are handled.

A server serves any group without accounts, so every state and unit of work is charged to its source, at several
levels of the network at once. The numbers for the [server with mailboxes](mailbox.md#shares-of-a-source) are in [its
settings](mailbox-settings.md). The project's servers still run the forwarder and the blind relay of release 0.6.3, whose
numbers are in [that release's budget](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/relay-budget.md).

## Payers

Every source IP address pays at each prefix level below, and in a cap over all sources:

| Level | IPv4 | IPv6 | Represents |
|---|---|---|---|
| Address | `/32` | `/128` | Single host |
| Network | `/24` | `/64` | Single home or office |
| Wide network | `/16` | `/48` | Single site or ISP customer allocation |
| Provider | (same `/16`) | `/32` | Single IPv6 provider (an IPv4 `/16` is its own provider and pays once) |
| All | — | — | All sources combined |

A charge is checked against every level of its source at once, and rejected without charging anything if one of them
would exceed its cap.

## Accounting rules

1. **Reject new work when full.** The server never evicts an existing group or source to make room.
2. **Rejections leave no state.** A refused request stores nothing and leaves everybody else untouched.
3. **Caps resist horizontal spreading.** More capacity takes more wide networks, not more addresses within one, and
   over IPv6 more providers, not more `/48` prefixes inside one `/32`.
4. **Idle state expires.**

## Money and traffic

The project's servers run on a fixed-price rented server at `cbb.tools` alongside
the website and release mirror. Traffic does not increase the monthly bill, but sustained high
transfer triggers a hosting-provider bandwidth throttle (200 Mbit/s when the 24-hour total exceeds
~2 TB on the current plan), which would slow every group, the website, and the mirror.

Traffic is monitored publicly without recording per-group or per-IP data:

- `site/deploy/cbb-traffic.timer` (`site/README.md`, "The server", step 8) samples the network
  interface every 15 minutes and publishes rolling 24-hour totals at
  `https://cbb.tools/status/traffic.json`.
- The `monitor` workflow (`.github/workflows/monitor.yml`) alerts the maintainer if
  24-hour traffic exceeds 1 TB (half the throttle threshold) or if `traffic.json` is more than 2
  hours old.

Response order when the check alerts:

1. **Check for abuse from one source**: Inspect provider metrics and firewall counters; if a source
   loads the servers intentionally, block it at its network or provider level per the
   [terms](https://cbb.tools/en/terms.html) ("What is not allowed").
2. **Scale for legitimate growth**: Upgrade the server plan, or lower the `relay-speed` of the
   [settings](mailbox-settings.md).
3. **Never add a total byte cap**: the shares of a source and the speed of a mailbox already keep one user from
   taking the room of another, and a quota would stop active groups.

## Abuse reports

Abuse reports go to `abuse@cbb.tools` ([terms](https://cbb.tools/en/terms.html), "Reports and
changes"). Because the servers inspect no clipboard content, keep no traffic logs, and store no
group names, little can be refused. The server with mailboxes knows no tag of a group: a source that abuses it is blocked
at its network. The forwarder and the relay of release 0.6.3 refuse the reported group tag:

- `cbb forward` and `cbb relay` read `refused-groups` beside their key file (or the path passed to
  `-refused`; `-refused none` disables). Each line lists a 16-hex-character group tag (from
  `cbb status`) or `period TAG` (a 32-hex-character period tag for credential-based registrations;
  [protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 18). Comments begin with `#`, and trailing text after a tag
  is ignored.
- Servers reload the file within 10 s without restarting. Listed groups are refused at registration
  with a message citing the operator's terms, and their active registrations are dropped. Invalid
  syntax or unreadable files fail startup (preventing silent bypass) and retain the previous list
  on reload. A file missing on one reload keeps the previous list (safe across atomic editor saves)
  and clears the list if missing on two consecutive reloads.
- Removing a tag lets the group register again immediately.
- Reports must include the group or period tag shown by a device in that group. Groups using
  rotating server credentials present a new period tag each 35-day period by design, so a
  `period TAG` refusal lasts until that period ends.
- Refused tags and abuse reports remain private with the maintainer and are never committed to the
  repository.
