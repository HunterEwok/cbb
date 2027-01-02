<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Privacy: who sees what

For anyone who wants to know what data leaves their devices, what every server and platform can
observe, and how to limit or turn off each exposure.

Connect Beyond Borders works without an account or any personal details, and everything your
devices send each other is end-to-end encrypted. There is no cloud clipboard storage and no
analytics telemetry. When your devices connect over the internet through our servers, those
servers see only your IP address, the times and sizes of your traffic, and random names of
mailboxes. If you turn on notifications, our push service also gets your phone's push
token; if you send us crash reports, each carries your app version, device model and an
anonymized log. The table below lists every case.

## What happens to your copies

Every copy is encrypted end to end before it leaves the device where you copied it, for each other device of
your group on its own. The Ciphered Private Bus does that with keys of today and
post-quantum ones, and proves to each device which device sent the copy. On the local network it travels inside a
**TLS 1.3** connection as well.

No server, network, internet provider, or intermediate device without a reading key can read,
alter, or forge a copy. A removed device receives no future copies. A device that joined, or that was started,
after you copied something does not get that copy.

## What the server in between sees

Your devices send copies straight to each other. Where that is not possible, they go over the
[server](over-the-internet.md) of your group: `cbb.tools`, or one of your own. It passes sealed packets on, or keeps them
for a device that sleeps until the copy expires. It sees:

- **The address** of each device that connects, and when it is connected.
- **How many packets** a mailbox gets, when, and how long they may lie there. All packets have one size, and
  the number is rounded up to 1, 2, 4 and so on up to 64, so a short word and a password look the same.
- **Which mailboxes belong together.** It can work that out from the addresses and the times.

It is not told which device sent something, or whether it is a text, a hidden text, a file or a command, and it never sees
anything of the content. From the time and the amount it can guess: a long row of packets looks like a file.

The server keeps no log of all that, and `cbb.tools` runs the same program as a server of your own.

## Opt-in exceptions

Certain features involve channels outside Connect Beyond Borders' end-to-end seal. Each requires
your explicit choice:

- **Roku TV remote (`cbb remote add -roku -consent`):** Roku's External Control Protocol uses
  unencrypted HTTP on the local network. Do not send passwords to a Roku
  ([Keyboards and TVs](keyboards-and-tvs.md#a-computer-as-the-tvs-remote)).
- **Paired watches (Apple Watch, Wear OS, HarmonyOS watch):** A watch communicates with its paired
  phone over the operating system's own encrypted phone-watch channel (WatchConnectivity, Wearable
  Data Layer, or Wear Engine) and displays device status, events, and switches rather than your
  clipboard contents. An Apple Watch is a device of your group: while its app is open it gets the group's copies, end-to-end
  encrypted, shows none of them and keeps none on its disk. When its iPhone is out of reach, it connects to your group's
  server itself.
- **Bluetooth and USB keyboards:** Text typed through a phone, Linux computer, or Arduino Nano
  ESP32 keyboard travels over Bluetooth or USB directly to the paired target device.

## Everyone outside your group

When syncing over the internet is off, the background service communicates only on the local network.
When syncing over the internet is on, the service communicates only with your local network and the
server of your group (enforced in code on every OS and by system firewall/sandbox
rules on Linux and Windows).

The table below lists every party outside your group that can observe any traffic or metadata:

| Party | What they can see | How to avoid or limit it |
|---|---|---|
| **Other devices on the local network** | mDNS broadcasts showing that devices run Connect Beyond Borders, and their port, under a random name that changes at each start; which local IP addresses connect and how much data moves. Never device names or clipboard contents | Computers announce themselves only on trusted networks; on unfamiliar Wi-Fi they only ask whether your devices are near |
| **Other networks** (café, hotel, mobile operator, ISP) | An encrypted HTTPS connection (TLS 1.3) to the server of your group: its address and port, timing and traffic volume. It can be told from that of a browser ([Networks that block connections](blocked-networks.md)) | Run a system VPN on your device to hide destinations and timing |
| **Project push service** (`cbb.tools`) | Your phone's push token (on HarmonyOS its language too), the IP address of the device that wakes it, when, and whether the phone shows a notification. The request holds nothing of your copies and names neither your group nor a device, and the service keeps no list of phones | Off until you turn on **Push notifications** (iPhone) or **Notify me when the app is closed** (Android, HarmonyOS) in phone **Settings** |
| **Phone push platforms** (Apple APNs, Google FCM, Huawei Push Kit, or your UnifiedPush distributor such as ntfy) | That a push notification was sent to Connect Beyond Borders on your phone, and when. It holds nothing of your copies or your group | Off until you turn on **Push notifications** (iPhone) or **Notify me when the app is closed** (Android, HarmonyOS) in phone **Settings**; or use the F-Droid Android build with your own UnifiedPush server instead of Google FCM |
| **Update servers** (GitHub Releases, `raw.githubusercontent.com`, `dl.cbb.tools`, and `cbb.tools/openwrt` for the OpenWrt feed) | Your IP address and that you checked for or downloaded a Connect Beyond Borders release; nothing about your group or copies. The F-Droid app reads the push service's public key from `dl.cbb.tools`, at most once a day, while **Notify me when the app is closed** is on | Turn off automatic updates (`sudo cbb update -auto off`, or in Android **Settings > About**), or point updates to your own HTTPS mirror (`sudo cbb update -mirror https://...`) |
| **Project attestation mirror** (`cbb.tools`) | Your IP address when the main device fetches the daily signed copy of Google's Android attestation revocation list (`https://cbb.tools/attest/`) | The same public files are served to everyone; mirroring avoids contacting Google directly |
| **Project bug report receiver** (`https://bug.cbb.tools/`) | Only after a crash **and** your **Allow** (or **Always allow**): your IP address, app version, crash fingerprint, and a report sealed to the maintainer's robot. The report holds the error's kind, code and place in the code, the app's version and build, the system and its version, the device model and processor type, the day, and the app's recent log, anonymized. It never holds clipboard text, files, keys, pairing codes, device names, or IP addresses, and you can read it under **Technical details** before you allow it. The maintainer may send opened reports to an AI service to summarize them, only to one that does not train on them | Tap **Cancel** on the crash prompt; nothing is sent without your consent |
| **App stores and package managers** (Apple App Store / TestFlight, Google Play, F-Droid, Homebrew, winget) | That you installed or updated Connect Beyond Borders, as with any app from that store | Install signed release archives or APKs directly from GitHub Releases |
| **Website analytics** (`cbb.tools`) | Page views when you browse `cbb.tools` in a web browser, counted by a self-hosted GoatCounter instance with no cookies and no third-party sharing | The apps and background service never load website pages or analytics |

Logs stay local on each device. Enabling error details (`CBB_DEBUG=1` or **Show error details** in
app settings) adds underlying error details locally and never sends them anywhere automatically.

## More detail

- What a server keeps: [The server with mailboxes](../mailbox.md).
- What the forwarder and the blind relay of release 0.6.3 see:
  [its own page](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/guide/privacy.md).
- Threats defended against and residual risks:
  [Threat model](../threat-model.md).
