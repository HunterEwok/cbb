<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Server

For maintainers. Watching cbb.tools, an abuse report and ways out carry only cbb.

## Watching cbb.tools

Updates, the attestation revocation mirror, the forwarder, the open blind relay, and the push
service depend on `cbb.tools`. Two watches send their alerts to the maintainer's Telegram chat
with [`site/deploy/cbb-alert.sh`](../../site/deploy/cbb-alert.sh), in English or Russian: one
from inside the server, one from outside, which also notices the server gone as a whole.

From inside, Monit with [`site/deploy/monit-cbb.conf`](../../site/deploy/monit-cbb.conf)
(installed as in [site/README.md](../../site/README.md), "The server", step 9) checks every two
minutes the load, memory, swap and disk, the `cbb-*` and nginx units (a failed timer's run
included), the age of `traffic.json` and `attest-status.json`, a burst of traffic over 25 MB/s
for ten minutes, the certificates, and the ports 8764, 8765 and 8767. `sudo monit summary` shows the state, and `/status` to the bot
([`site/deploy/cbb-alert-bot.sh`](../../site/deploy/cbb-alert-bot.sh)) sends a summary of it.

From outside, [`.github/workflows/monitor.yml`](../../.github/workflows/monitor.yml) runs
`go run ./tools/monitor` every hour from GitHub Actions. It sends an alert when its result
changes and once a day while it fails (secrets `CBB_ALERT_TOKEN` and `CBB_ALERT_CHAT`,
repository variable `CBB_ALERT_LANG`), and a failed run mails the maintainer too. A check
fails when:

- `https://cbb.tools/` or `https://dl.cbb.tools/` fails over HTTPS, or its TLS certificate expires
  within 14 days (nginx's built-in ACME module in `site/deploy/nginx.conf` renews certificates
  automatically; check `/var/log/nginx/error.log` and reload nginx if renewal stalled).
- The forwarder (`cbb.tools:8764`), the open blind relay (`cbb.tools:8765`), or the push service
  (`cbb.tools:8767`) refuses a TCP connection (UDP cannot be probed externally without group
  keys).
- A served signed file is missing or approaches expiry: `cbb.tools/channel/keys.json` or
  `dl.cbb.tools/keys.json` within **21 days** (run `release-sign renew -new-keys` or check
  `cbb-mirror.timer`), `cbb.tools/channel/stable.json` or `dl.cbb.tools/stable.json` within
  **5 days** (check `cbb-channel.timer` or `cbb-mirror.timer`), or
  `cbb.tools/attest/attest-status.json` within **5 days** (check `cbb-attest.service`: it stops
  when Google's list drops serial numbers that the last list revoked, until the maintainer runs it
  once with `-allow-drop`).
- Rolling 24-hour traffic in `https://cbb.tools/status/traffic.json` exceeds 1 TB (half the
  hosting plan's 2 TB throttle threshold) or the file is older than 2 hours (`cbb-traffic.timer`
  stopped). See [The servers' budget: money and traffic](../relay-budget.md#money-and-traffic) for
  the response order.

Server rebuild
procedures, configuration backups, and user communication templates live in the maintainer's
private runbook outside the repository.

### An abuse report

Handle abuse reports sent to `abuse@cbb.tools` as defined in
[The servers' budget: abuse reports](../relay-budget.md#abuse-reports):

1. If the report is a security vulnerability rather than server abuse, follow
   [SECURITY.md](../../SECURITY.md) instead.
2. If the report does not include a group tag or period tag, reply that the servers keep no logs,
   IP addresses, or clipboard content and request the group tag (16 hex characters from `cbb status`)
   or period tag (`period TAG`, 32 hex characters).
3. When the report includes a valid tag, append it with the date to `refused-groups` beside the
   forwarder and relay keys on `cbb.tools`:

   ```sh
   echo "TAG  # YYYY-MM-DD, report of DATE" | sudo tee -a /var/lib/cbb-forward/refused-groups
   echo "TAG  # YYYY-MM-DD, report of DATE" | sudo tee -a /var/lib/cbb-relay/refused-groups
   ```

   Both services reload the file within 10 seconds and drop active registrations for the tag. An
   invalid line keeps the previous list active and logs a warning (`journalctl -u cbb-forward`,
   `journalctl -u cbb-relay`). Removing the line admits the group again immediately.
4. Reply to the reporter confirming the group is refused and noting that the servers hold no logs,
   addresses, or content.
5. For deliberate traffic floods against the servers, block the offending source at the firewall,
   network, or hosting-provider level per the service terms.

## Ways out carry only cbb

The forwarder, VLESS over XHTTP, the blind relay, and the release mirror on `cbb.tools` must never
act as a general-purpose proxy to arbitrary destinations:

- The forwarder relays only WireGuard packets between a registered hub and its clients.
- VLESS routes every outbound connection only to the forwarder, its registration listener, or the
  local release mirror, ignoring the client's requested destination.
- A hub's in-process network stack opens only the member port and forwards nothing else.

Automated tests verify these invariants by dialing arbitrary TCP/UDP IPv4, IPv6, hostname, and
loopback targets and asserting failure:

- VLESS over XHTTP: `internal/vless/onlycbb_test.go`.
- Hub tunnel: `internal/tunnel/onlycbb_test.go` and `member/src/hub.rs`
  (`a_client_reaches_only_the_member_listener`).
- Blind relay: `member/src/nettest/relayd.rs` (`a_dial_reaches_no_address`).
- `cbb` tunnel: `member/src/tunnel.rs` (`link_reaches_nothing_from_the_tunnel`).
- Forwarder packet routing: `internal/forward` (`FuzzForwardWire`).

After any server configuration change on `cbb.tools`, run this read-only audit and record the
output in the private runbook:

1. Verify kernel forwarding and NAT are off and no tunnel interfaces exist:
   - `sysctl net.ipv4.ip_forward net.ipv6.conf.all.forwarding` both return `0`.
   - `iptables -S` and `ip6tables -S` show `FORWARD DROP`.
   - `iptables -t nat -S` and `ip6tables -t nat -S` have no rules.
   - `ip -br link` shows no `wg` or `tun` interface.
2. Verify every `proxy_pass` in `/etc/nginx` targets loopback only, and no `stream` block exists.
3. Verify `cbb-forward` runs without `-vless-mirror`, or points `-vless-mirror` only at the loopback
   `dl.cbb.tools` server serving `/*.json` and `/vX.Y.Z/*` (404 for all other paths).
4. Verify no unexpected proxy or subscription service listens on any public address beyond the
   ports permitted in `ufw status`.
