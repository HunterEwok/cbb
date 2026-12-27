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

## Start it

The server is the program `cbb-mailbox`, and it works without settings:

```sh
cargo build --release -p cbb-mailbox
sudo install -m 755 target/release/cbb-mailbox /usr/local/bin/
```

Run it as a user of its own that owns the folder `/var/lib/cbb-mailbox` and nothing else. At its first start it makes
its key and the secret path of its link there. On Linux it then closes itself to every other file.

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
- **If your server does not answer**, `cbb global` and `cbb status` say so. The group does not go to another server by
  itself.
- **Inside your home** the public address may not lead back to the machine: some routers do not pass such connections.
  The devices there reach each other over the local network all the same.
- **Back to the project's server:** `sudo cbb global server default`.

## The port

Open one TCP port, 8765 or the one of the setting `listen`: in the firewall of the machine, and in the router if the
machine is behind one. `cbb-mailbox` changes no firewall.

## Behind a web server

On a machine with a web site and a certificate of a public CA, the server can stand behind that site on port 443. In
`/etc/cbb-mailbox.conf`:

```text
listen = 127.0.0.1:8765
client-header = X-Real-IP
```

And in the site's `server` block of nginx, with the path from the link in place of `PATH`:

```text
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

Whoever asks for anything else hears from nginx and your site alone. The certificate's key type does not matter to the
devices, and the link has no `fp`.

## What an outsider sees

- **Who connects without the path** gets the bare answer that any web server gives, and learns nothing about CBB.
- **The server looks like a web site only behind a real one**, on port 443 with a certificate of a public CA. With the
  key it made itself, a look from outside tells that this is no web site. The path then keeps strangers out and hides
  nothing.
- **The path is in no log**, of the server or of a device; `cbb global` and a bug report say only that there is one.
  Do not log it in a web server in front either: `access_log off` above.

## A new path

After a device was lost or removed, it still knows the path and could fill the room of your server.

```sh
sudo cbb-mailbox new-path      # then start the server again
sudo cbb-mailbox link mail.example.org
```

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
