<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# A server of your own

For whoever wants the devices of a group to meet over the internet at a machine of their own.

A group uses one server. Without a word from you it is `cbb.tools`, the one of the project. Your own does the same two
things: it passes the packets between devices that are connected, and keeps them up to an hour for one that sleeps. It
holds no key of the group and reads nothing ([Privacy](../guide/privacy.md)). Images and files go over your own server;
`cbb.tools` carries texts and commands.

## What it needs

- A machine that is always on: Linux, macOS, FreeBSD or OpenWrt. It may be one that also runs `cbb`, or one that is in
  no group. Windows runs no server.
- An address on the internet: a public one of its own, or one TCP port that your router forwards to it. The port is
  8765.
- Little else: with its default settings it takes at most 64 MiB of memory for what is on its way, and 4 GiB of the
  disk ([Settings](../mailbox-settings.md)).

## Install it

```sh
curl -fsSL https://github.com/HunterEwok/cbb/releases/latest/download/get.sh | sudo sh -s -- --server
```

On FreeBSD and OpenWrt run it as root, without `sudo`. It checks the release's signatures, installs the program
`cbb-mailbox` with a user of its own that reads nothing else on the machine, and starts it now and with each start of
the machine. At its first start the server makes its key and the secret path of its link. It works without settings;
[Settings](../mailbox-settings.md) has them all, and [its files and logs](../reference/devices.md#files-and-logs) says
where they are.

- **Update it** with the same command: the link and the settings stay. The server does not update itself, so do it when
  a release says so.
- **Remove it** with the command that the installation prints. The key and the link stay for a new installation, and go
  with `--purge`.
- **On a router** with OpenWrt it keeps at most 16 MiB on the flash and takes 16 MiB of memory. There is none for
  routers with MIPS.

## Give the group its link

```sh
sudo cbb-mailbox link mail.example.org
```

`mail.example.org` stands for the name or the address under which the internet reaches the machine, with `:PORT` where
the router forwards another port. The command prints one line, `cbb://server?…`. **The link is a secret**: whoever has it
may use the room of your server, though it reads nothing there.

On the main device of the group:

```sh
sudo cbb global server -
```

It asks for the link, tries the server, and asks for the owner's confirmation. The other devices hear of the server
from the group and need nothing. `cbb global` says which server the group has and whether this device reaches it.

- **A link in the command itself**, `cbb global server LINK`, shows for a moment to the other users of that computer.
- **On Linux and Windows** the system lets the service of `cbb` reach the group's server and no other. After a change
  each of these computers says so, and `sudo cbb global allow` there takes the new one.
- **A main device that is a phone** cannot take the link: its app has no screen for it yet.
- **If your server does not answer**, `cbb global` and `cbb status` say so. The group does not go to another server by
  itself.
- **Inside your home** the public address may not lead back to the machine: some routers do not pass such connections.
  The devices there reach each other over the local network all the same.
- **Back to the project's server:** `sudo cbb global server default`.

## The port

Open one TCP port, 8765 or the one of the setting `listen`: in the firewall of the machine, and in the router if the
machine is behind one. Neither the installation nor the server changes a firewall. On OpenWrt alone the port is open
from the internet while the server runs, unless the server stands behind a web server.

## Behind a web server

On a machine with a web site and a certificate of a public CA, the server can stand behind that site on port 443. In
its settings, `/etc/cbb-mailbox.conf`, on FreeBSD `/usr/local/etc/cbb-mailbox.conf`:

```text
listen = 127.0.0.1:8765
client-header = X-Real-IP
```

And in the site's `server` block of nginx, with the path from the link in place of `PATH`:

```text
http2 on;
keepalive_requests 1000000;
keepalive_time 1d;

location ^~ /PATH/cbb/1/ {
    proxy_pass http://127.0.0.1:8765;
    proxy_http_version 1.1;
    proxy_set_header Connection "";
    proxy_set_header Host $host;
    proxy_set_header X-Real-IP $remote_addr;
    proxy_buffering off;
    proxy_request_buffering off;
    proxy_read_timeout 1h;
    client_max_body_size 1m;
    access_log off;
}
```

- **The site has to speak HTTP/2**, or the devices say that the server speaks none. nginx before 1.25.1 has
  `listen 443 ssl http2;` instead of the first line.
- **The two lines after it** let a connection live for a day. Without them nginx ends each one after an hour or 1,000
  requests: the devices go on over a new one and lose nothing, but connect more often.

Keep the server's own port closed to the internet: the server takes a device's address from that header, and whoever
comes past nginx could write any address there. On OpenWrt no rule opens the port with this setting.

Whoever asks for anything else hears from nginx and your site alone. The certificate's key type does not matter to the
devices, and the link has no `fp`.

**An Apple Watch needs this.** Its system takes no certificate that a server made itself, so a watch syncs by itself
only with a server whose certificate is of a public CA, such as Let's Encrypt. With another one it says so, and syncs
near its iPhone.

## What an outsider sees

- **Who connects without the path** gets the bare answer that any web server gives, and learns nothing about CBB.
- **The server looks like a web site only behind a real one**, on port 443 with a certificate of a public CA. With the
  key it made itself, a look from outside tells that this is no web site. The path then keeps strangers out and hides
  nothing.
- **The path is in no log**, of the server or of a device; `cbb global` and a bug report say only that there is one.
  Do not log it in a web server in front either: `access_log off` above.
- **The devices can be told from visitors of a web site.** Requests have random lengths, but the first message of a
  connection is no browser's, and the connection stays open for days. A network can block by that, or by the address of
  your server.

## A new path

After a device was lost or removed, it still knows the path and could fill the room of your server.

```sh
sudo cbb-mailbox new-path
sudo cbb-mailbox link mail.example.org
```

Between the two start the server again:

| System | Command |
|---|---|
| Linux | `sudo systemctl restart cbb-mailbox` |
| macOS | `sudo launchctl kickstart -k system/tools.cbb.mailbox` |
| FreeBSD | `service cbb_mailbox restart` |
| OpenWrt | `/etc/init.d/cbb-mailbox restart` |

Give the group the new link as before. The old path goes on working, so that devices that sleep hear of the change.
When they all have been on line, delete `path.old` from the server's folder and start the server again.

## Move it to another machine

Stop the server, copy its folder and `cbb-mailbox.conf` to the new machine, start it there, and point the name or the
router's port there. With the same key, path and name the link stays the same, and no device needs anything. What
waited in the mailboxes is lost: a start erases them.

Without the old folder the new server has another link: give it to the group once.

A device that sleeps through a change of server finds the group again if the old server is still there when it wakes,
or when it meets another device of the group on the local network. So leave the old one on for some days.

## See also

- [Settings of the server](../mailbox-settings.md), [its format](../mailbox.md), and
  [its files and logs](../reference/devices.md#files-and-logs)
- [`cbb global`](../reference/cli.md) and [the errors](../reference/errors.md)
