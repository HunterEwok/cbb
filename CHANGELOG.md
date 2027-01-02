# Changelog

All notable changes to cbb are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- An app hears which devices take files now, and can offer to send some only to those ([docs/api.md](docs/api.md), "Files on
  a phone").
- The first step of the core on the Ciphered Private Bus ([docs/bus.md](docs/bus.md)): the
  core's module `bus` exchanges texts between the devices of a ready group, and the engine of the
  phones and of the computers' service runs on it. What CBB cannot do yet, renaming a device among
  it, answers "CBB cannot do this yet." and says why. A group may have
  3,743 devices: what the main device notes of all of them goes in one message.
- A device keeps its group over a restart and a power cut ([docs/bus.md](docs/bus.md), "Records on a
  disk"): each record is a sealed file, its key under the computer's TPM or Secure Enclave or the
  phone's key store. No computer needs `cbb-helper` for it. The key lies in a file only where there is
  no such hardware or `cbb` may not open the TPM; hardware that fails is an
  error. Records that are damaged or come from another device stop the exchange with their error, and
  the service and the app go on. A device whose security chip does not have the key any more says so,
  and what to do ([docs/tpm.md](docs/tpm.md)). The records stay out of the phones' backups and out of
  Time Machine.
- The devices of a group exchange texts over the local network ([docs/bus.md](docs/bus.md), "Over the
  local network"): each opens port 8764, two devices keep one connection, and a stranger who connects
  hears nothing. Computers find each other by mDNS under a random name that changes at each start
  ([docs/bus.md](docs/bus.md), "Finding each other"). `cbb service`
  has `-port`, `-peer`, `-no-listen` and `-no-mdns` again, and its status names the port.
- Hidden texts, such as passwords, go between the devices of a group
  ([docs/bus-exchange.md](docs/bus-exchange.md)): `cbb copy -hidden`. One lives for a minute, up to 2
  if the group says so, no screen shows it, and a device recognizes it when a clipboard manager offers it again.
- Texts of up to 1 MiB with their formatting go to every device of the group, and files to the one that
  the person names: `cbb send -on DEVICE FILE...`. A computer with a desktop saves them in `CBB` in its
  downloads folder, one without keeps them sealed for `cbb paste -o DIR`, also over a restart. What a broken connection stopped goes on where it was,
  and a long text also comes over a slow line, where nothing is sent twice.
  Images and files that somebody copies stay on that device.
- An app hears how far files are that go to another device or come from it, and `cbb send -on` and `cbb paste -on`
  show it on a terminal ([docs/api.md](docs/api.md), "Files on a phone").
- The iPhone, iPad, Android, HarmonyOS and Aurora OS take files of other devices, and send them, as the Mac does
  ([docs/apps.md](docs/apps.md), "Files on phones and tablets"): cards on the home screen show what came and how far
  what goes is, **Send files** stands on a device's card, and **Share** asks which device gets them. They are saved to
  Files or Photos, shared or deleted; until then CBB keeps them. A notification says that files came, and iOS gives
  half a minute in the background for those on their way. The largest size is a setting on both, one for the local
  network and one for the internet. Why files did not go stands beside them and in the log.
- The app for Aurora OS and Sailfish OS has the screens of the other phones ([docs/screens.md](docs/screens.md)): a group is made,
  moved here to the end, closed and left with the same steps and words, files go to one device and wait for the person, and
  the connection mark on the main screen says why it does not sync. On Aurora OS 4 and Sailfish OS, which keep the keys
  in a file, it says that the phone cannot make a group.
- A new app for Windows, in WinUI 3, in place of the tray app there ([docs/apps.md](docs/apps.md), "The Windows
  app"): the screens, steps and words of the Mac app, the icon in the notification area, and Windows Hello for what changes
  the group. A second version of it for the Microsoft Store carries the engine inside and needs no service and no
  administrator; it syncs while it is open.
- A new app for Linux, in GTK 4 and libadwaita, in place of the tray app there ([docs/apps.md](docs/apps.md), "The Linux
  app"): the screens, steps and words of the Mac app, the icon in the tray, notifications, the camera for QR codes,
  and the system's own question for what changes the group. It needs GTK 4.14 and libadwaita 1.5, and no WebKit. The
  menu opens `cbb:` links with it. Built with the engine inside it runs in a sandbox without the service, and the project builds a
  Flatpak of it ([docs/flatpak.md](docs/flatpak.md)). Where no keyring
  holds the key there, the card of this device says that the keys lie in an unencrypted file.
- An app for the terminal, `cbb ui` ([docs/apps.md](docs/apps.md), "The app for the terminal"), for FreeBSD, OPNsense,
  OpenWrt, servers, small devices and SSH: the screens, steps and words of the other apps in text, by keys instead of a
  mouse, in 80×24, also without colors and Unicode. It shows the QR codes in the terminal, sends files with their
  progress and updates `cbb`. The `cbb` for MIPS routers is built without it.
- Android and HarmonyOS ask for the fingerprint, the face or the screen lock each time the app comes to the front on a phone or a
  tablet, as the iPhone does ([docs/apps.md](docs/apps.md), "Entering the app"). The tile, the widget and sharing a text work without it.
- The iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS show and change the server of the group ([docs/scenario.md](docs/scenario.md), SV): on the main
  device by the link or the QR code that a server of your own prints, after the new server answered. The link opens the
  app too.
- **Copy of the group** in the iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS, on the main device: which devices keep the copy from which the
  recovery key brings the group back, and a warning when none has it as it is now.
- The card of a device in the iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS says why a button cannot be pressed, has **Cancel** while an action
  waits for the device, and **Ask me again about its devices** for an admin whose devices came in without a question.
- The notices in the iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS lead on: erase the used recovery key from a YubiKey, move a group whose owner key
  somebody copied, open the device whose key somebody copied. **Why it does not sync** has a button for each reason that
  one can help with.
- The engine of the phones takes files that another device sends, once the app has a screen for them
  ([docs/api.md](docs/api.md), "Files on a phone"): they wait sealed until the person has them, also over a
  restart and after the phone left its group. The largest copy is a setting on the phones too. The iPhone,
  iPad and Android have the screen, the other phones not yet.
- The programs of one user on a computer follow the same joining ([docs/api.md](docs/api.md), "One process in several
  programs"): each hears every state, may say no and close it. To let a device in takes the system's
  confirmation in a program that did not begin the joining.
- Copies and commands go over the internet: straight where the devices reach each other, and otherwise
  through the server of the group, sealed by the bus and in a wrapper that hides from the
  server who sent them, what they are and how long. Two devices whose straight way ends meet at the server at once. A device that sleeps gets a copy when it wakes up, while the
  copy lives. Files need one local network or a server of your own. A text that the mailbox of a sleeping device does not take says so,
  with both lengths.
- A copy, a command and an offer of files go once: straight, and after 2 seconds without an answer, or at once
  where the device is not there, into its mailbox. Nothing goes again. What is for a device that just started
  waits for its first word. `cbb copy` and the apps do not wait for the other devices: a copy that nobody took
  stays here, and the log says so.
- What is for one phone alone wakes it while its app is closed ([docs/bus-exchange.md](docs/bus-exchange.md#waking-a-device)):
  files, a switch, or a code that its person has to confirm. It waits 5 minutes for the phone, and goes once. The push says
  nothing of what it is for. A copy for everybody wakes nobody. The iPhone app does it, and its Settings say when
  it cannot be set up. An app gives its push token to the engine by `host.push`
  ([docs/api.md](docs/api.md#what-the-host-tells)), in place of the operations `host.push.*` of 0.6.
- The Android app lets the group wake it while it is closed ([docs/apps.md](docs/apps.md), "Notifications"): **Notify me when
  the app is closed** asks for the notification permission, and says why when it could not be set up. A push
  shows *New in your group. Open the app.* or nothing, and starts the connection. Sync of a closed phone is switched
  from Android too, as its mute is.
- The HarmonyOS app has the same switch, over Huawei's Push Kit: a device that needs the phone shows a notification there, and
  the app connects once the person taps it. Huawei offers it in mainland China only. `cbb-wake` has a way to Huawei
  ([docs/wake.md](docs/wake.md)), for which it needs a key of Huawei's (`push-kit-account`).
- The F-Droid app registers for pushes under the public key (VAPID) of the project's push service, which it reads out of the signed
  `keys.json` ([docs/protocol.md](docs/protocol.md)): a UnifiedPush distributor that demands one gives an address, and takes
  posts from that service only.
- The copies of a group stand in the order of one time that its devices agree on: the date of a device
  may be wrong.
- The computers and small devices of a group have a signed release for each other
  ([docs/bus-exchange.md](docs/bus-exchange.md#releases)): `cbb update` takes the archive from a device that has it,
  and downloads it when none does. A computer without a way to the update servers updates from the group too.
- A device on another network joins by an invitation ([docs/bus-joining.md](docs/bus-joining.md#from-another-network)):
  **Send an invitation** in the apps or `cbb invite` on the main device, **Join with an invitation** or
  `cbb pair -invite` on the new one. They meet at the server of the group, which does not learn what it carries. Both show the same
  fingerprint, 30 digits that can be read out over the phone, and the person at the main device decides. An invitation is for one
  device and one hour, or up to a day with `-for`; after a no it is over. A new device reaches the ones that it never
  met over the server, also while the main device is off, if they used the internet when it joined.
- A bug report has no link of CBB in it: invitations, codes and links of servers are cut out.
- The way to a server works with web servers that take only the key exchange P-256 or P-384, or only
  AES-256-GCM.
- A device keeps one connection to a server for everything. It speaks HTTP/2, and has random
  lengths and pauses ([docs/mailbox-client.md](docs/mailbox-client.md#what-a-network-sees)). A text passes long transfers on a
  slow line, and a server or a web server may end a connection without a loss. A network can still tell
  the way from that of a browser, and block it. A web server in front of `cbb-mailbox` has to speak HTTP/2, and every
  app says so when it does not
  ([docs/admin/server.md](docs/admin/server.md#behind-a-web-server)).
- A device that changes its network or wakes up checks its connections at once, in the service on Linux, macOS, Windows
  and FreeBSD, in Docker and on OpenWrt, and in the apps for Android, HarmonyOS and Aurora OS. A copy no longer goes into
  a connection that died with the last network ([docs/mailbox-client.md](docs/mailbox-client.md#another-network)).
- When a device's key was copied, the other devices of its group say so, and `cbb status` says what to
  do ([docs/bus-group.md](docs/bus-group.md#a-key-that-is-copied)). They end their connections to that device, which
  so says that it does not sync.
- When the owner key signed two different states of the group under one number, because it was stolen or because the main
  device runs from an old copy of its files, the devices that see it say so, and `cbb status` says what to do
  ([docs/bus-owner.md](docs/bus-owner.md#two-states-with-one-number)).
- The devices of a group tell each other their system, its version and, on Linux, the MAC address of
  the network card ([docs/bus-exchange.md](docs/bus-exchange.md)), and the apps show them with each
  device.
- The core finds the other devices on the phones too ([docs/bus.md](docs/bus.md), "Finding each
  other"), on the iPhone through the system's Bonjour; the apps' own search is gone. A phone opens its
  port and announces itself only while its app is on the screen and its exchange is on. With its
  exchange off it does nothing on the local network, so the others show it as away.
- The devices of a group recognize each other on a local network before they name themselves
  ([docs/bus.md](docs/bus.md), "The local secret"): by marks in the announcement, new every
  10 minutes, and by a proof inside the connection. A stranger sees that CBB is there and nothing more,
  and a removed device recognizes nobody after a day. TLS between two devices uses X25519MLKEM768
  alone.
- On a network where a computer never met its group it looks for the other devices and connects to
  them, for example to a phone with the app on the screen, with nothing to press. It opens no
  port and announces nothing there, so two such computers do not meet until `cbb network`.
- A device that was away for so long that it cannot follow the group any more says so, and what to do:
  leave the group there, and add the device again.
- New reasons why a device does not sync: the date or time of a device is wrong, an address somebody
  typed is of no device of the group, and this device has not met its group for two weeks or longer.
- The exchange of a device turns off and on again, for good or for a while, and stays so over a
  restart ([docs/bus-group.md](docs/bus-group.md), "The switch"). What is copied there meanwhile stays
  there.
- The Android, HarmonyOS and Aurora OS apps and the window on Linux and Windows have **Remove admin
  rights** on an admin's page, on the main device, as the iPhone and Mac apps do: the device stays in
  the group.
- An admin computer adds a device with the main device out of hand: `cbb pair` there takes the digits or the code of
  the new one, and `cbb pair` on the main device says who forwarded it and asks whether to add it. Nothing is
  accepted without the person there, unless they allowed it. The admin sees how it goes on: the main device is out of
  reach, looks for the new one, asks, and how it ended ([docs/bus-joining.md](docs/bus-joining.md), "An
  admin carries the code"). The new device and the main one have to be on one local network. The iPhone, iPad,
  Mac, Android, HarmonyOS and Aurora OS apps do it too: an admin has **Add a device**, and the main device asks on **Home**, with **Answer**. The other
  apps offer **Add a device** on the main device alone.
- The main device takes in the devices that admins add without a question there, once the group owner allows it with
  `cbb admin -alone on` ([docs/bus-owner.md](docs/bus-owner.md), "The locks of the admins"). It is off by default. The
  main device asks once for each admin, and again after a move of the group; `cbb admin -ask` has it ask about one
  admin again. The key of the group opens for that only with what the admin sends, after its person confirmed it, and
  what ends the group stays closed. An admin
  with its keys in a file is always asked about. The iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS apps have the switch **Add without asking** for
  it in the advanced settings.
- The Mac app opens an invitation's file and takes its QR code with the camera, and opens the link of a joining device's
  code as **Add a device**.
- A new device says what it is and where its key is. The main device shows both with the question whether
  to add it, then on the device's page and in `cbb devices`, as the device's own word
  ([docs/bus-group.md](docs/bus-group.md), "The marks of the devices").
- A device with its keys in a file may be an admin; the apps say first what that means.
- A computer without a TPM or Secure Enclave makes a group only after the person agreed that its keys lie
  in a file: the apps and `cbb new` ask, and scripts say `cbb new -yes -keys-in-file`. A group made before
  this has settings that this version does not read; it says so, and the group is left and made anew.
- `CBB_TPM=off` works in debug builds alone.
- The settings of a group: the main device sets how long copies and hidden texts live (`cbb ttl`) and which
  devices are admins, and gives that to every device ([docs/bus-group.md](docs/bus-group.md)).
- One device tells another what to do: a remote paste of a text, images or files, a quick action, sync
  on or off, mute, and turning remote paste or the quick actions off
  ([docs/bus-group.md](docs/bus-group.md), "Commands"). Any device of the group may, not only an admin.
  A paste or an action never happens twice, and when no answer comes the sender hears that it may have
  happened. A computer tells the others whether its user lets them paste and run actions there, so an
  app offers no more than that (`paste` and `actions` in `Device.actions` and in the state's `can`).
- A device leaves its group by itself: it tells the devices that are connected, which show it, and
  erases its keys and records ([docs/bus-group.md](docs/bus-group.md), "Leaving").
- The main device removes a device from the group (`cbb remove` and **Remove** in the apps;
  [docs/bus-group.md](docs/bus-group.md), "Removing a device"), also one that is off or lost: its list
  has every device of the group, those it has not met since it started too. A connected device hears of it
  at once and erases the group.
- The main device closes the group (`cbb leave -close` and **Close the group** in the apps;
  [docs/bus-group.md](docs/bus-group.md), "Closing the group"), after a question that names the other
  devices. Each of them erases the group when it hears of it. The main device stays in the closed group to
  tell those that were off, until its person leaves it there.
- A main device whose key for closing the group is gone for good, for example because its phone's screen
  lock was removed, leaves the group to the others (`cbb leave -without-closing` and a second question in
  the apps; [docs/bus-group.md](docs/bus-group.md), "When the key for closing is gone"). The question says
  that the others do not hear of it, and names the recovery key first.
- A device that slept through more than 16 changes of the group's owner key waits instead of stopping
  for good ([docs/bus.md](docs/bus.md), "The end of a group and a new owner key"): its app says that the
  group stopped on it, and the log says why.
- A computer and a phone make a group again ([docs/bus-owner.md](docs/bus-owner.md)): `cbb new`, the Mac
  app, the window on Linux and Windows and the phones' apps show the recovery key once and make the group when it is kept, on paper
  or on a YubiKey (`cbb new -yubikey`), or when the person goes on without it. A power cut
  meanwhile leaves no half of a group, and after an error the key stays on the screen to try again. On a
  phone the keys of the group open only after the face, the fingerprint, the passcode or, on Aurora OS,
  the app's PIN; a phone that keeps its keys in a file makes no group. An Apple Watch does not approve
  the changes of a group that its iPhone made yet. `cbb new` asks whether the key is kept; scripts say `-yes`.
- The core moves the group to another device with the recovery key and the copy of the group
  ([docs/bus-owner.md](docs/bus-owner.md), "Moving the group"): that device becomes the main one with a
  new recovery key, the main device before it becomes an ordinary one, and a power cut leaves the group as it was or
  moved. The engine and `cbb recovery` lead the person through it: they see the devices of the group, take
  out those that do not stay, and keep the new recovery key. The list marks the old main device, a computer
  without a TPM or Secure Enclave asks first whether the keys may lie in a file, and `cbb recovery` says when
  no other device answered, so that there may be a newer copy, and at the end when to destroy the used key.
- A main device that is lost right after a move does not split the group ([docs/bus-owner.md](docs/bus-owner.md),
  "When the new host is lost too"): with the recovery keys of both moves another device takes the group
  over, and the devices that went along with the first move follow. `cbb recovery` asks for the second key, or takes
  it with `-again`.
- CBB remembers on which YubiKey and in which slot it put a recovery key. After a move the new key goes into another
  slot, and `cbb recovery -destroy` erases the used one, that slot alone and only while it holds that key, or
  asks whether the sheet is destroyed. `cbb status` says so once another device has the new copy of the group.
- Every main device makes an owner key of its own ([docs/bus-owner.md](docs/bus-owner.md), "The keys of the group
  owner"), and the recovery key confirms it once. A used recovery key is no key of the new main device. Groups made
  before this are left and made anew.
- A device that slept through a removal and then through a move of the group finds the new main device on the home
  network again.
- The phones and computers of a group keep the copy of the group that a move needs
  ([docs/bus-owner.md](docs/bus-owner.md), "The copy of the group"), and no server has one. A change of the
  group is in force at once, also when no other device is on; the main device shows which devices have the newest copy
  (`cbb status`, `cbb group-copy`), and its person may take a device off those that keep one. A device in no
  group, such as a new phone, asks for the copy on the home network with the recovery key alone.
- The owner key of a group is born in the security chip and never leaves it, where the chip can do that: an iPhone and an iPad with
  iOS 26, a Mac with macOS 26, and an Android phone with KeyMint 5 ([docs/bus-owner.md](docs/bus-owner.md), "An owner key born in the
  chip"). Its host confirms each device that an admin adds. On a Mac with nobody at the screen `cbb new -sealed` keeps the
  key sealed on the disk. `cbb status` says where it is. Tried on a Mac with Apple silicon alone.
- The group owner signs the settings of the group: how long copies live, who is an admin and which devices keep a
  copy of the group ([docs/bus-group.md](docs/bus-group.md), "The settings of the group"). Each change of them asks
  for the confirmation of the main device's person.
- `cbb remove` takes several devices out of the group in one change.
- A device joins the group again ([docs/bus-joining.md](docs/bus-joining.md)), in every app and with
  `cbb pair`: the new device shows a QR code and eight digits, the main device scans the code or takes the
  digits, or shows a code of its own for a new device with a camera, and the person there confirms the
  device by its name. After wrong digits the new device shows other ones when its person asks for them. The two find each
  other on the local network. Only the main device adds devices. An Apple Watch joins through its iPhone or by an
  invitation, and does not add a device to a group that its iPhone made yet. A new device stops looking for a main device that does
  not answer to its code for 5 minutes. A computer on a network that is none of the group's says that new
  devices there cannot find it, and **Trust this network** or `cbb network` adds that network. A second
  `cbb pair` ends the first one with the reason.
- A simulation of a group ([docs/testing.md](docs/testing.md), "The simulation"): four devices on the
  real core and the real bus, whose network, clocks, disks and power fail in every way one number
  gives. The same number repeats the run.
- The server with mailboxes ([docs/mailbox.md](docs/mailbox.md)): the program `cbb-mailbox` passes
  the packets of the bus to a device that is connected over the internet, and keeps them for one that sleeps, each as
  long as its sender says. It holds no key of a group, and is not told what a packet belongs to or which device put
  it. A device that connects gets everything that lies there and then what comes,
  and erases what it has taken. What a mailbox may hold is in one settings file, which the server reads
  when it starts ([docs/mailbox-settings.md](docs/mailbox-settings.md)); without a pass a text of 64 KB
  waits for a device. The devices learn the number from the server and do not send more.
- Only whoever has its link may use such a server ([docs/mailbox.md](docs/mailbox.md#whom-a-server-answers)):
  `cbb-mailbox` works without settings, makes a secret path for its link at its first start, and gives
  everybody else the bare answer of any web server. `cbb-mailbox link ADDRESS` prints the link, and
  `cbb-mailbox new-path` has the next start make another. `path = none` opens a server for everybody.
- The engine talks to such a server ([docs/mailbox-client.md](docs/mailbox-client.md)): it checks the
  server's key, or its certificate by the CAs of the system, before it says anything, and
  connects again by itself.
- The devices of a group meet over the internet at one server ([docs/bus-group.md](docs/bus-group.md#the-server-of-the-group)):
  `cbb.tools`, or [one of your own](docs/admin/server.md), which any Linux, macOS, FreeBSD or OpenWrt machine runs, in
  the group or not. `cbb global server LINK` on the main device gives the group its server for all devices at once, and
  the owner confirms it; `-` reads the link, which is a secret, from standard input, and `default` goes back to
  `cbb.tools`. A device that slept through the change comes along. The mailbox of a device at the server before is
  closed, and so is that of a device that leaves the group, so nobody hears that a copy waits where no one looks. `cbb global` and `cbb status` say which server it is
  and why it is out of reach; no device goes to another one by itself. On Linux and Windows `cbb global allow` lets the
  service reach the server as it is now. No computer of a group is a hub any more, and the apps have no marks, actions and settings of one.
- `get.sh --server` installs or updates [a server of your own](docs/admin/server.md) on Linux, macOS, FreeBSD and
  OpenWrt, with the release's signatures checked, and says what to open and how to print its link. Its user reads
  nothing else on the machine. A release has it in archives of its own, `cbb-mailbox-*.tar.gz`.
- A Mac with a camera offers **Scan QR Code** on **Join a group** and **Add a device**; computers
  still show their own code or the window first. The app asks for the camera only then.
- The group's recovery key restores the group on a device in no group, without joining first, with the
  same steps as on a device of the group. The iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS offer it on Start as
  **Restore a group**.
- The iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS move a group to themselves to the end ([docs/scenario.md](docs/scenario.md), "MV"), which
  stopped after the list of devices before. They show the devices of the copy with its date and the former main device,
  then the group's new recovery key, for a sheet or a YubiKey. They take the key of an earlier move too when that main
  device is lost as well. A step that fails says why and can be tried again, and the screen goes on when the service
  on the Mac stopped and is back. **Restore a group** on the iPhone, iPad, Android, HarmonyOS and Aurora OS takes a YubiKey too.
  After the move a notice says how long to keep the recovery key that was used, and when it is no longer needed.
- The logic of the apps' screens begins to move to one place, the crate `screens/`
  ([docs/screens.md](docs/screens.md)): the apps draw what it says, and every screen and button has one name in
  all of them. A defect of it closes the screen and is said, with its cause in the log.
- The Mac writes the recovery key of a new group to a YubiKey, as the phones do ([docs/apps.md](docs/apps.md),
  "The Mac app"). When the service on the Mac stops while it makes, leaves or closes a group, the app says so, and then
  how it ended.
- Apple Watch without its iPhone: with **Sync without iPhone** on and the iPhone out of reach, the
  watch shows the state of its own engine and runs an admin watch's actions, their cancel and
  **Leave the group** on it, signed with the watch's own keys after its passcode.
- The app scenario ([docs/scenario.md](docs/scenario.md)): every screen of every app and the
  console as numbered rows, which the app API and the scenario tests follow. The console `cbb` has a
  command for each row, and tests named by their rows run them against a real group.
- The app's state in the app API (`state.watch`, `state.get`, the event `state_changed`,
  [docs/api.md](docs/api.md#the-apps-state)): one snapshot of the group, its devices, sync over
  the internet, notices, pending actions, what may be pressed and why not, that every client
  draws. It changes only when something does, a device shows offline after 5 seconds without a
  way to it, and an action that waits for another device shows as pending until its outcome
  shows; `intent.cancel` sends its reverse once the device did it. The service keeps one for all
  its clients, and the scenario's rows have tests on the fake engine.
- The Apple Watch's breaks reach the bug reports: the watch hands them to its iPhone, which offers
  the report as for its own.
- The Apple Watch has **Leave the group**: after its passcode, its iPhone removes it from the
  group, and the watch deletes its keys and shows **Join a group** again.
- The Apple Watch is a device of the group of its own, with its own engine and key ([docs/apps.md](docs/apps.md#apple-watch)).
  In no group it shows **Join a group**: a QR code that its own iPhone scans on **Add a device**, and eight digits. **Add
  Apple Watch** in the iPhone's Settings does the same without a code. The iPhone has to be the main device, and asks for Face ID
  at once. In a group whose main device is another one, the watch joins by an invitation that is opened on its iPhone. Near the iPhone the two apps carry the watch's connection, and the watch stays in the group when the
  iPhone leaves it.
- Joining at home, whoever has the camera scans: a computer (`cbb pair` alone, the Mac and tray
  apps) or an iPhone that joins shows its own code, a phone of the group scans it on **Add a
  device** and confirms the device's name, and the device joins; **Show digits** and a window's
  QR code stay for devices that show no code. The Mac and tray apps take a window's pasted link as
  well as its digits, the iPhone and Mac apps open `cbb://` links, and the Linux and OpenWrt
  installers show the code at the end.
- A device that leaves the group by itself tells the devices that are on, signed with its own
  key; they drop it from their lists, pass the word on to the devices that were off, and the apps
  say once "X left the group".
- The installers warn of another `cbb` on `PATH`, such as an old Homebrew copy, that the `cbb`
  command may run instead of the one just installed.
- The nightly backup of cbb.tools is in the repository: the server's copy (`site/deploy/cbb-backup-prepare.sh`,
  `cbb-backup.timer`), the backup computer's pull into restic with a weekly test restore and
  Telegram alerts (`site/deploy/cbb-backup-pull.sh`), and the steps to restore a file or the whole
  server (maintaining, "Backups").
- **Sync without iPhone** on the Apple Watch, on by default: while its iPhone is out of reach the
  watch goes to the group's server over its own Wi-Fi or cellular network, and through the iPhone again once that is in
  reach. When it cannot, it says why. The server needs a certificate of a public CA for it.
- Online means one thing on every device: reached now, through the group or over a link of
  the app's own that wakes the other app, never only by a push. The app API's `host.near` names
  such devices and `Device.near` marks them; an iPhone and its Apple Watch show each other online
  while WatchConnectivity reaches them.
- cbb.tools is watched from inside by Monit (`site/deploy/monit-cbb.conf`): load, memory, disk,
  failed or stopped services and timers, old status files, bursts of traffic, certificates and
  ports. Its alerts, and those of the `monitor` workflow, go to the maintainer's Telegram chat in
  English or Russian (`site/deploy/cbb-alert.sh`). The workflow now runs every hour, checks the
  push service's port too, and fails on a missing signed file. The bot answers `/status` with
  the server's state at that moment (`site/deploy/cbb-alert-bot.sh`). A check alerts once, after
  it fails 3 times in a row, and once when it passes again; a short break sends nothing.
- The documentation is checked for how it is written: `go run ./tools/docs`, in CI, runs Vale
  with Google's developer documentation style and the project's rules (sentences over 40 words,
  "away from home", decisions cited in the text, what was in place of what is) on every page;
  an error fails it, and the warnings are counted until each rule reaches zero. `repocheck`
  holds a page to 500 lines, the longer pages listed with the date by which they are split, and
  a nightly job follows the documentation's links to other sites (lychee).
- `tools/devtpm` gives `cbb` a TPM for development and tests on a machine without one (swtpm
  and `cbb-helper` built with the test hooks), and the Rust tests now keep keys in it and prove
  a member key in a TPM to the group's root through the real helper.
- The group simulator is guided by coverage: a run is either a seed, as before, or a schedule of
  bytes whose head chooses the group's size, its modes and the share of each kind of action and
  fault; libFuzzer searches the schedules (core/fuzz, target `sim`) and keeps those that reach
  new code of the core or a new kind of group state. Pull requests run the kept schedules and
  every seed that ever failed in place of 16 seeds, the nightly job searches for an hour and a half in
  place of 1,000 seeds and says whether the search was enough, and `tools/sim/measure.sh` and
  `go run ./tools/simcov rules` measure what the runs reach (docs/testing.md, "The simulation";
  the generated docs/simulation-rules.md). `repocheck` reads the kept schedules as bytes.
  A schedule also cuts saves between a member's records and its copies, moves clocks to the edge
  of the five-minute allowance, sizes small rooms from its bytes, and signs the recovery key's
  SLH-DSA half with a stand-in (never in a release), which makes a run about three times faster.
- `prcheck` fails a pull request with a commit whose signature GitHub did not verify, which
  main's ruleset would refuse at the merge.
- The core builds for watchOS: `ffi/bind.sh watch` and `watch-sim`, from
  source with a pinned nightly Rust.
- A debug build of an unsigned service on a Mac or Windows (`cargo build` without `--release`)
  lets the app run from Xcode or Visual Studio talk to it with nothing to sign; release builds
  keep checking which program connected.
- A refused command says what to do: when a computer refuses a paste, a quick action, sync,
  mute, every app and `cbb` name the device and the setting to turn on there,
  in the user's language, and the device's own words go to the log (`why` in `result`, the
  catalogue in the error reference).
- The refusing computer's Mac or tray app shows a refusal its user can lift with **Allow**, and
  once as a notification with the same button.
- The Mac and tray apps' Advanced settings have **Paste from other devices** with **Enter and
  line breaks**.
- The main device takes an admin's rights back and keeps the device in the group: **Remove admin
  rights** in the apps, `cbb admin -revoke <name>` on a computer.
- The device list says which actions this device may take on each device now, so the apps show
  only the buttons that work (the app API's `Device.actions`).
- A published release goes on to the stores by itself (`tools/stores`) and puts its build on each
  store's own stage: Google Play's testing track, the App Store's version in App Review (from the
  TestFlight build, with release notes of its own for the Apple apps), RuStore's moderation and
  AppGallery's version filled in, each with every language's texts, screenshots and release notes.
  Release to everyone is one more step, the same for every store and made from that same build:
  the `stores` workflow's `release`, for one store or all of them, with the version code and the
  share typed and a dry run first; `apps/stores.toml` can make it the release's own, store by
  store; a release over all stores runs every store's release dry run first and writes only when
  all pass. The HarmonyOS app goes to AppGallery from the Mac with one command, through the
  HarmonyOS publishing API. `apps/stores.toml` says, for each release, which stores it reaches,
  whether the tool writes there and how the release to everyone goes; the `stores` workflow also
  runs every store's check, page comparison, dry run and first write by hand, with one summary for
  all stores. AppGallery signs in with a Service Account, and Google Play may sign in without a
  key (Workload Identity Federation). Each platform's store pictures are drawn by one command
  (`apps/android/screenshots.sh`, and `apps/ios/screenshots.sh` on a Mac for the iPhone, the iPad
  and the Apple Watch). For the stores without an API, RuStore's Aurora OS card and the Sailfish
  OS stores, the published release makes a checked set to upload by hand: both RPMs, the store
  page in `apps/silica/store` and the form's steps (`stores aurora`, `stores sailfish`).
- The phone apps offer **Send as a secret**: beside **Send** in the Share menu for a text, and in
  the menu of a long press on the app's icon (Aurora OS: in the share menu).
- The apps and `cbb status` show a device that two admins admitted differently: it stays blocked
  until the main device admits it itself, removes it, or removes one of the two admins.
- The push service keeps several connections to Apple's and Google's push services, so pushes
  of different groups never wait on each other; each address has one push with them at a time.
- `exceptions.toml` lists every place that steps around one of the repository's own checks
  (skipped tests, allowed lints, linters turned off, advisories let through, dependencies held
  back, workarounds), each with a reason and a review date; `repocheck` fails on one it does
  not list or whose date has passed.
- CI runs `golangci-lint` (`errcheck`, `errorlint`, `exhaustive`, `bodyclose`, `gosec` G115) on
  the Go code, with every finding fixed; the tests fail on
  a leaked goroutine (`goleak`); and the nightly run mutation-tests the Go readers of network
  and clipboard input with `gremlins`.
- The push service signs its posts to UnifiedPush distributors with a VAPID key (RFC 8292,
  `cbb-push -vapid-key`, kept encrypted by `systemd-creds`), and `keys.json` can list the key's
  public half (`use` `vapid`, `release-sign -vapid`).
- R8 shrinks the Android apps' release builds, renaming and rewriting nothing: the libraries'
  unused code leaves the APKs and bundles, and the unused Conscrypt library is gone: the phone
  app's APK is 44% smaller, the watch's 78%. CI scans the release APKs with MobSF and fails on a
  finding of high severity that `exceptions.toml` does not list; `docs/testing.md` has the app's
  MASVS self-check.
- `cbb-digest`, the collector on `cbb.tools`: it gathers the scheduled GitHub runs, the runs
  the maintainer's machines send with `cbb-digest send`, the crash reports, which it takes
  sealed from `cbb-bug -feed` and opens itself, and the mail to `cbb.tools`; it mails a red run,
  a crash spike or a failing source at once, and once a week a table with an AI service's
  summary, or the table alone when the service does not answer. Mail goes out through a
  Cloudflare Worker (`packaging/cloudflare/digest-mail`).
- A twelfth color theme, **Paper**: dark ink on warm paper, and pale ink on dark. It is in the
  iPhone, iPad, Mac, Android and tray apps.
- On Linux the service tells `cbb` and the app's window from a user's other programs by the label of AppArmor or SELinux
  ([docs/admin/hardening.md](docs/admin/hardening.md#label-cbbs-programs-on-linux)). The installer only logs the others;
  `labels.sh enforce` refuses them the app API, remote pastes and quick actions. Without labels the `cbb` group decides.
  Where the system does not take a change of the labels, the ones of before stay.

### Changed
- The log names each copy by its number ([docs/bus-exchange.md](docs/bus-exchange.md)): which device did not answer
  for it in time, which one answered later, and that a newer copy took its place before its turn. When no device
  said in time that it has a copy, the log says just that.
- The desktop agent of every computer is `cbb` itself: the clipboard, remote paste into
  the desktop's programs, quick actions and the virtual keyboard of `--uinput` no longer need `cbb-helper`, which keeps
  Bluetooth keyboards, TVs and the checks of attestations. The installer's `--no-helper` leaves out the agent
  too, as before.
- On a Mac and on Windows a copy that the agent cannot read, such as a damaged image, is named in its log, and the
  agent goes on with the next one. An image may have up to 50 million pixels, a progressive JPEG up to 40, and a
  transparent GIF goes too.
- On Windows a copy that asks to stay out of the cloud clipboard is not sent to the other devices, as one that asks to
  stay out of the clipboard history.
- On a Mac where the person does not let CBB read what other apps copy, the agent's log says so and where to allow it.
- After a remote paste on Linux, FreeBSD and Windows the clipboard holds again all that it held: an image, files and a
  formatted text too, not only a plain one.
- A remote paste on Linux presses no key until the desktop has the new clipboard; where the desktop does not answer,
  the paste fails with an error and the clipboard stays as it was.
- The HarmonyOS app carries protobuf.js 8 for the API's messages (`apps/harmony/api/gen.sh`), in place of a port of version 7
  from OpenHarmony's registry, and its tests under Node run on the same file.
- Files that come to an Android phone or tablet wait in CBB until the person saves, shares or deletes them, and no longer go
  into the downloads by themselves. It no longer shows the recovery key in Settings: the key is shown once, when the group is made.
- On HarmonyOS files wait in CBB until the person saves, shares or deletes them, where the next copy deleted them before, and the recovery key
  is no longer in Settings: it is shown once, when the group is made. The app opens `cbb://` links, also those that start it.
- On Android each row of device tiles has one height, and cards over the picture of the devices on a tablet scroll with it.
- The documentation keeps what its readers use: the register of decisions, the maintainers' pages and
  the roadmap are gone. [What is planned](docs/planned.md) says what comes next,
  [Releases and their checks](docs/releases.md) how to check a release, and
  [Settings files](docs/reference/config.md) leaves out what only the project's own servers and stores
  read. `tools/repocheck` fails on a decision cited by its number.
- While a code is open, the core hands on to the bus every message of a new device within the limits of the
  door, and the bus alone decides what it takes ([docs/bus-joining.md](docs/bus-joining.md), "The door").
- Joining a group asks nothing about becoming an admin, and no face or finger for it.
- The texts about remote paste and the quick actions say that any device of the group may use
  them while they are on, as it is; they named the admins alone.
- A device's page offers what its computer or phone may do with it: **Remove** and **Rename** no longer
  stand on an admin that is not the main device, where they always failed, and **Rename** stands nowhere
  until it is built. The lifetimes of copies and secrets, and **Send an invitation**, are on the main
  device alone, and a refusal says that only the main device can do it.
- The card **Lost a phone?** stands on the main device and says that only the recovery key moves the
  group to another device; it advised a second admin, which cannot do that.
- In a closed group nothing says any more that sync is on: `cbb status`, `cbb sync` and the apps say that the
  group was closed, and the switches there are off.
- `cbb` says **the main device** where its texts said the group's root, as the apps do.
- The code that adds a device is good for 5 minutes at most, as long as a new device looks for it.
- On Aurora OS 5 the admin PIN is asked on the main device only. Seven wrong PINs lock it for good: the
  phone cannot change the group any more, and can be a main device again only after CBB is reinstalled.
- On a Mac set up with the `.pkg`, `cbb update` updates the app together with the service, by hand
  and by the daily timer, and the app opens itself anew. An app from Homebrew or built from source
  stays with its own tool.
- The guides about the internet, the README, [parity](docs/parity.md) and
  [devices](docs/reference/devices.md) say which release they describe and what the version after it
  does not do yet. In the [scenario](docs/scenario.md) a new device shows eight digits, which are
  typed on a device of the group.
- Settings on the iPhone have one section **Group**, with the lifetimes and **Require attestation**;
  there were two with the same name. The Mac app says "this device" in its sentences too.
- The Apple Watch app has two pages: the first with the iPhone's connection symbol, how many devices
  are online or what is wrong, and two large buttons for CBB and Internet; the second with the
  devices and the rest. Its colours follow the iPhone's theme, light or dark.
- Home on the iPhone and iPad and the Mac's window have two round buttons beside the count of
  devices online, a globe for Internet and a power symbol for CBB, struck through while off, instead
  of the switches **Local network** and **Internet**. Internet keeps its position while CBB is off.
  One symbol at the bottom says how the exchange stands: green
  signal bars, a yellow house while only the local network is on, Wi-Fi in a prohibition sign while
  CBB is off, Wi-Fi with "!" while something is wrong.
- A device's tile on the iPhone, iPad and Mac has no dot: its icon is bright while the device is
  online and dim while it is not. The symbols of its role stand beside the system's name. VoiceOver on
  the Mac says whether the device is online.
- The first start of the phones' apps erases a group of CBB 0.6 without reading it, the keys of that
  group too; the settings stay. The groups are made anew.
- The apps, `cbb`, the installers, the website and the docs no longer call the network where the
  devices meet "home": they say the local network and the internet. **This is my home network**
  is **Trust this network**, and the switch is **Internet** on every platform. The guide's page is
  [Over the internet](docs/guide/over-the-internet.md). `tools/repocheck` refuses the old words in every language.
- The phones' gesture, widget and **Sync clipboard** shortcut only swap the clipboard with the
  group's copy and say "Done." at once; the copy goes to the group in the background (on the
  iPhone for up to 30 seconds), and one not delivered by then goes at the next opening. A text copied while no computer is connected waits on the phone
  instead of failing.
- The Mac's device card stands beside the tiles as a framed panel in the window's own color, no
  longer a lighter pane.
- The iPhone and iPad app shows "Turn on notifications" only while iOS does not let it notify,
  with what Apple and the push service learn, in place of the push switch and the link to iOS's
  settings; push follows iOS's permission, and the app no longer asks for it when it joins.
  "Move the group to this phone" (and "to this Mac") moved into the advanced settings.
- The iPhone, iPad and Mac apps take the recovery key's text in the sheet's grid of four rows of
  four groups: the typing moves on by itself, and a pasted key spreads over every group.
- The switch for sync over the internet is called Internet, and the Apple apps' switch
  for sync on the home network Home network, in every app, `cbb`'s messages, the
  guides and the website.
- The iPhone and iPad app asks for Face ID, Touch ID or the passcode at each opening and shows
  nothing before; the check confirms the next 30 seconds of actions (`host.entered`), and the main
  phone renews the group's keys for sync over the internet with it when they are due.
- The iPhone, iPad, Apple Watch and Mac apps draw the app's state: each revision comes as an
  event, nothing reads the status on a timer, and a device's card waits while the state lists an
  action for it, also in an app opened later. A closed card's action ends in a notice only when
  the device refused it or did not answer.
- The main device starts the group's next server credentials period 14 days before the end of
  the current one (after 21 of its 35 days), so a main phone opened only now and then renews in time.
- The device card on the Mac, iPhone and iPad puts its buttons first, with **More** under them, open
  at first.
- The Mac, iPhone and iPad apps show the group's notices one at a time, each with a close button;
  a closed notice does not show again. **Why it does not sync** is a small symbol at the bottom of
  Home and the Mac window, only while something is wrong.
- The Apple Watch no longer lists the group's latest events under its devices; the logs keep them.
- The iPhone's Settings stop offering the Back Tap shortcut once **Sync clipboard** has run.
- On the iPhone, **Add a device**'s **Show digits** is called **Show QR Code**: it shows both.
- The iPhone's Settings no longer show a **Recovery key** section on the main device: the key is
  shown once, when the group is made, and nothing in Settings acts on it.
- The Mac app's Settings name each color theme under its swatch, as the iPhone app does.
- The Mac app's device details always stand beside the devices: this Mac's when the window
  opens, then the device chosen last; the pane has no close button.
- On the iPhone, iPad and Mac every device tile is as high as the others: its marks are symbols
  in one row, and a legend under the tiles names them; the servers the group uses outside home
  stand small at the bottom of Home, the project's as `cbb.tools` with a seal, another by its
  address and port.
- On the iPhone **Create a group** makes the group and shows its recovery sheet first; Home's **+**,
  in the accent color, opens the camera. **Join a group** offers **Scan QR Code** for a
  computer's window, and the device card's confirmations are alerts of one size.
- Everything is on when a device joins a group, wherever its keys are: remote paste with Enter and the
  text consoles, every quick action, the user's own among them, and sync over the internet, on phones and
  watches too. Each is turned off in the device's Settings; another device still turns them
  off from afar and never on. **Before you join** says so once in every app, with **Don't show
  again**, and `cbb pair` before it joins; the Linux installer writes the polkit rule for every preset.
  An install without root has no consoles and no action that needs that rule. Leaving the group turns remote
  paste and the actions off. Devices already in a group keep their settings.
- `cbb paste-receive` run through the tray app (pkexec) now writes the session's own consent for
  the user who ran it, as under sudo.
- The group no longer picks a level for its admins' keys: every device keeps its keys in the best
  store it has, a device whose keys are in a file is never made an admin,
  and one switch remains, **Require attestation** in the apps (`cbb keys proven|hardware`).
  `cbb admin -allow-file-key`, `cbb keys files`, **Admin keys** and the warning about admins below
  the level are gone, and a group made on a computer without a TPM or Secure Enclave no longer
  starts at `files`; a record that says `files` reads as hardware.

- Every part's coverage floor in CI is 90% of its lines now (`tools/coverage/floor.json`):
  each part reached the target, and a part that falls back fails CI.
- The guide for a lost or stolen device says that any admin removes, freezes and unfreezes another
  admin, and that a freeze, unlike a removal, can be undone.
- Invitations and pairing windows no longer name a kind of device: every device joins as a plain
  member, and the main device makes it an admin later. **Admit it as an
  admin** in the apps, `cbb pair -admin` and `cbb invite -phone` are gone; `cbb invite` writes
  the file and prints the QR code for any device. Every admin can now do the same, whatever keeps
  its key: admit, remove and freeze devices and other admins, and unfreeze them; a watch
  gets the rights of any device. The `admin` capability is gone.
- Remote paste chooses the way itself: the phones lost their **Type it key by key** switch, and
  a computer pastes, then types the text (up to 4 KB) where the focused field did not take the
  paste (macOS, Windows), types at once into a remote desktop or virtual machine window, and
  types a secret only when its paste fails; typed line breaks still need Enter allowed.
- A bug report's log lines are the templates of the lines logged last, without the values put
  into them (`cannot reach <...>: <...>`): every line of the service and the engines is made
  with `cbb_core::said!`, which keeps only its literal for the report, and `tools/repocheck`
  refuses a `format!` handed to a log. The apps no longer send their own lines
  (`EngineBugReport.log` is reserved); the engine adds its own.
- A bug report's error message and details go as templates too: each line the template of the
  sources it was made from, with a cause's type and a panic's place in the code and thread, and
  `<...>` for every value and for a line no template makes.
- The privacy page opens with what the project's servers can see, and the bug report receiver's
  row lists what a report holds and that opened reports may go to an AI service that does not
  train on them, for a summary.
- The bug report receiver's nginx server block (`packaging/linux/nginx-bug.conf`) takes its
  certificate from nginx's ACME module, as `cbb.tools`' other sites do, and answers the ACME
  challenge on port 80; the maintainers' guide gives the steps to set the receiver up from a
  release and where its reports lie.
- A device that was removed, or whose group was closed, erases the group by itself
  ([docs/bus-group.md](docs/bus-group.md#when-the-group-is-over)): the key first, then the rest, and
  only once the record that says so is read back from its disk. The start screen and `cbb status` say
  why, also after a restart, until the device is in a group again.
- Records and commands are signed over their whole message through the key (a watch's key
  sees what it signs), and the core checks each signature an outside key gives before it
  uses it.
- `cbb`, `cbb-helper`, the installers and the tray app choose the language one way: `CBB_LANG`,
  then the locale, then the system's language, then English. `cbb` shows the service's and the
  core's messages and errors in that language too, and no output mixes two languages.
- A rootless install's `cbb` and its service name the control socket in an error by the runtime
  directory (`$XDG_RUNTIME_DIR/cbb/control.sock`) when the session sets none, not by the user's
  number.
- An invitation says the time it is valid until as a date, `2026-12-09 14:00`.
- This device always comes first among the tiles; arranging the tiles no longer moves it. The
  Mac, iPhone and iPad apps label it **This device**.
- The Mac, iPhone, iPad and Apple Watch apps are the reference for every other client
  (docs/apps.md, "The reference apps"): tiles of one height with their role on them, in two sizes
  chosen by the space or fixed in the View menu; two switches, for CBB and for **Internet**; a
  device card that shows only the buttons that work; muting for an hour, 8 hours, until tomorrow or until turned back on; **Why it
  does not sync** on the main screen while something is wrong, no longer in Settings.
- The iPhone's Settings keep **Push notifications** and a link to the iOS notification settings
  on the main page; the switches for each kind of event are among the
  advanced settings. The Mac's settings follow the iPhone's.
- The Mac app is in the Dock and Command-Tab while its window is open; the View menu chooses the
  layout (Command-1 to Command-3) and the tile size, Command-N adds a device, Command-F finds one
  and Delete removes the selected one.
- Every device on the Apple Watch opens its card, with the iPhone's admin actions, which
  the watch asks the iPhone to do.
- On OpenWrt the installer and `cbb update` download with curl, which the install command now
  adds first (`apk add curl`): the system's `uclient-fetch` gives up on GitHub's release
  downloads. Without curl, `get.sh` says so at once. The first install on OpenWrt no longer
  prints "Command failed: Not found".
- The installers of Linux without `cbb-helper` and of OpenWrt now start pairing when the
  device is in no group, reading the six digits from the terminal also under `curl ... | sh`;
  on OpenWrt, which has no `su`, root pairs with `cbb pair -code -name router`.
- The Android build's lint and Gradle plugin tools use fixed releases of Guava, Commons Lang,
  HttpClient, Bouncy Castle, jose4j, JDOM and the Kotlin Gradle plugin, and the CI tools use
  tar 8 and semver 7.8.6. The dependency scan reads the npm packages of the website's checks, the
  CI tools and the HarmonyOS app too, and finds no known vulnerabilities.
- The HarmonyOS app's message generator (`apps/harmony/api`) takes glob 14.0.7 in place of the
  glob 8 that protobufjs-cli 1.3.3 asks for; the generated files are the same.
- The roadmap's 0.7 says when the core's code moves onto the bus (after its gate G2), what the
  admins and the pairing become, and what comes beside it: the reference apps first, the new
  desktop apps and updates that keep the group.
- Tools move to newer releases: zig 0.17.1 and cargo-zigbuild 0.24.1, which link `cbb` for
  FreeBSD, Windows and the routers; grpcio-tools 1.85.4 for the iPhone and Aurora API code;
  swift-crypto 5.4.0; in the ESP32 firmware Rust 1.100 for Xtensa, esp-hal 1.3.0 from crates.io,
  embassy-usb 0.7 and embassy-sync 0.9; reuse 6.3.0, typos 1.52.2 and
  zizmor 1.33.1; CodeQL's actions 4.39.5.
- On Linux the service lets the programs of a user in the socket's group use the app API, as
  the socket's own rules say; the limit is in the threat model.
- A stopped group's members exchange only their records with a peer.
- The Android and Aurora OS apps keep the clipboard they last saw in memory only; after a
  start, the first opening sends what the clipboard holds.
- On Android, only the home screen the user chose opens the Send shortcut without a question.
- The bug report receiver answers 503 past a break's count for the day, so that apps keep the
  report and send it later.
- On the control socket only the user at the screen allows or cancels a bug report.
- A confirmed everyday admin change on a computer lasts 30 seconds instead of five minutes; on
  Linux polkit asks each time and the service keeps the 30 seconds itself.
- An admin prompt shows every field of the request whole, and refuses one that names something
  longer than 64 bytes; on Windows the Windows Hello signature covers the whole request and its
  payload (`cbb confirm v3`, and `message` in `host.admin.confirm`).
- A pairing connection reaches a pairing window, on a phone or a computer, only once its first
  frame came, so one that sends nothing no longer keeps other devices out.
- The admin's answer about a device that used an invitation names that device (its state's
  version in the app API, its fingerprint in the core, its ID on a computer): a late answer no
  longer admits the next device.
- The phones' core forgets the recovery key once the person answered the recovery sheet or the
  change of the main device ended, and keeps it and the YubiKey PIN in memory that is wiped.
- The iPhone's share extension holds no keychain access group: it only queues what it shares
  for the app, and `repocheck` keeps each iPhone bundle to the keychain groups it needs.
- An iPhone that its group removed deletes that group's push keys and secrets when it leaves,
  as Android does: it keeps the group's tag after the group stops listing it.
- The phones send a copy that a password manager marked as a secret: the iPhone reads the
  concealed type, Android the sensitive mark, and Aurora OS KDE's password manager hint.
- The iPhone and Android apps keep the key that wraps their engine folder's local key in the
  keychain or behind a Keystore key (`EngineConfig.folder_key`), so the folder alone opens
  nothing; a key kept in the clear is wrapped at the next start. The iPhone keeps its folders
  out of the device's backups.
- The HarmonyOS and Aurora OS 5 apps wrap their engine folder's local key too: HarmonyOS with a
  key sealed by HUKS, Aurora OS 5 with a key derived inside the app's OP-TEE token.
- The HarmonyOS app commits its `ohpm` lock files, so a build installs the versions and hashes
  they name.
- The iPhone's member key lives in the Secure Enclave, signing without Face ID; a keychain
  key from an earlier version is made again there while the phone is in no group, and a
  simulator's keychain key goes to the group as a key in a file.
- A copy's push notification, which shows its text, goes when the group's copy lifetime ends
  (Android by itself, the iPhone the next time the app runs); the iPhone writes the group's
  copies to its clipboard for this device only, so Universal Clipboard does not carry them, and
  marks a received secret concealed.
- The iPhone and Android apps close the making of a group once its recovery sheet is kept, and
  offer no Remove for the main device, which changes only with the recovery key; the texts that
  said an admin phone moves the group to itself are gone.
- Push on the phones is off until the person turns on **Notify me when the app is closed**,
  whose note now says what the push services learn.
- One confirmation lasts 30 seconds on the phones too: one Face ID on the iPhone, the system's
  prompt on HarmonyOS and the Aurora admin PIN's login. From Android 11 on the main phone asks for each
  change of the group ([docs/bus-owner.md](docs/bus-owner.md#on-a-phone)); Android 10 keeps the 30 seconds,
  and a phone that goes from it to a newer Android keeps its group.
- On Windows the service opens the process at the other end of a control connection when it
  accepts it and holds it while the connection lives, and trusts it only while it runs.
- On a Mac the service's own copy of `cbb` sits in `/Library/Application Support/cbb-bin`;
  an update moves it there.
- Every build uses the Rust that `rust-toolchain.toml` names, and every Cargo run in CI keeps
  `Cargo.lock` (`--locked`); the check's linters install by hash from `.github/tools`, which
  Dependabot updates; the HarmonyOS build fails when `ohpm install` changes a lock file; the
  Android builds resolve every dependency to the versions in their lock files
  (`gradle.lockfile`), and their verification metadata covers the parent POMs and BOMs read
  with an empty Gradle cache.
- Dependencies: rustls 0.23.49, sha2 0.11.3, slh-dsa 0.2.0 (the version the bus pins), hpke
  0.15.3, ml-kem 0.3.8, crypto-bigint 0.7.12, getrandom 0.4.4, serde 1.0.230, libc 0.2.192,
  mdns-sd 0.23.1, x509-cert 0.3.2, if-addrs 0.16.0, socket2 0.6.7, windows 0.101.0 and
  windows-sys 0.101.0 (Rust); Gradle 9.9.4, AndroidX Core 1.20.0, Compose BOM 2026.12.00,
  Firebase BOM 35.3.0, Roborazzi 1.82.0, ZXing 3.6.0 and org.json 20261213 for the Android apps;
  swift-protobuf 1.44.0, whose generator writes the iPhone kit's API types again; protobuf 7.37.1
  and grpcio-tools 1.86.1 for the API generators; cryptography 51.0.1 for the format's test
  vectors; cargo-zigbuild 0.25.1, typos 1.53.0, CodeQL's actions 4.39.7, Gradle's wrapper
  validation 6.5.0 and freebsd-vm 1.6.1.
- The Android app logs every failure it used to drop without a word: Bluetooth keyboard, NFC
  and USB YubiKey, network search, sync mode, keys and the engine's calls.
- CI and the release fetch the Android builds' Maven Central dependencies from Google's mirror of
  it (`.github/actions/maven-mirror`), so Maven Central's limit (status 429) no longer fails a
  build whose Gradle cache is empty. Builds outside CI, F-Droid's too, use Maven Central as before.
- The test bench makes groups and lets devices in as people do now: the question about the recovery
  key, the digits and the two lines, the yes on the main device, and every way in which a joining is
  refused or breaks off. Runs beside each other on one computer leave each other's containers alone,
  and a mistake in the bench fails its case and not the run.
- The test bench checks how devices find each other and stay connected, how remote paste and quick
  actions answer, and how a copy's content lies on the disk, as the group on the bus does it. Its time
  suite runs an ordinary build in containers whose clocks are ahead, behind or changed under the
  running service.
- The test bench checks who may change a group as it is now: the main device alone; any device mutes
  another one or turns its sync off; a removed device erases the group and says why; a device leaves,
  and the main device closes the group. A stolen state, keys in files and a random walk follow the same rules.
  The group moves with its recovery key to a member and to a device in no group, and back.
  An admin takes the code of a new device to the main device.
- The soak ([docs/testing.md](docs/testing.md#soak)) runs its members in containers, each with an address
  of its own, for as long as `SOAK_FOR` says. It shows its progress every 10 minutes, and at the end of
  every hour the whole group must have one copy. The bench's soak (E10) does the same.
- The test bench's list of cases over the internet is that of the servers with mailboxes: a person's own
  and the project's.
- The test bench checks the exchange between devices as it is now: text goes to the group and files to one
  device; a copy goes out once; the server of the group helps a device that sleeps and two that do not see each
  other; hidden texts and commands do not outlive their time.
- `tools/bench/long.sh` starts the bench's long runs with one command each ([docs/testing.md](docs/testing.md#bench-scenarios)):
  it builds the program, goes on without the terminal, shows the log and ends with the result.

### Removed
- The setting that says which kinds of devices may run a quick action: `-by` of `cbb action enable` and
  `cbb action add`, `ActionInfo.by` of the app API, and the refusal `action_not_for_you`. Whoever may
  send commands to a device runs an action that is on there. A list that was set is dropped, so such
  an action is open to all of them: turn off what should not run.
- The condition that a reboot and a shutdown are only for devices with keys in hardware: `-any-key` of
  `cbb action enable` and `cbb action add`, `ActionInfo.any_device` of the app API, and the refusal
  `action_key_in_file`. They run for whoever sends commands, like every other action that is on.
- The words of `cbb status` for ten reasons that nothing gives any more, such as a hub that was not met.
- Freezing an admin and the conflicts of a group's records, which the bus does not have: `cbb freeze`,
  `cbb unfreeze` and `cbb resolve`, **Freeze** and **Unfreeze** in the apps with their mark, notices,
  switch and the filter **Needs attention**, and `admins.freeze`, `admins.thaw`, `admins.resolve`,
  `Device.frozen` and the conflicts of `group.snapshot` in the app API. The main device removes a
  stolen admin, or takes its rights back.
- The bench's time-scaled build (`benchtime`) with `CBB_TEST_SCALE`, `CBB_TEST_CLOCK` and
  `CBB_TEST_CLOCK_FILE`: the program has no time left that it scaled, and the bench sets the clocks of
  its containers itself.
- The engine inside a phone's app asks the app for no signature: `sign` of `cbb_host`, and
  `device_key` and `group_key` of `EngineConfig` ([docs/api.md](docs/api.md), "The engine inside the
  app"). The bus signs with the device's own key.
- The phones' member and engine on the records of 0.6: the C functions `cbb_member_*`,
  `cbb_window_*`, `cbb_joiner_*`, `cbb_invite_*`, `cbb_group_new` and `cbb_piv`, the features of
  `ffi/`, the example `phone-on-linux`, the watch's requests for the tunnel, and the apps' screen
  about a group from before 0.6. A phone makes, joins and changes no group until the bus can.
- The computers' member on the records of 0.6, with its pairing windows, invitations, admins, group
  settings, recovery and sealed copies. A computer makes, joins and changes no group until the bus
  can: these commands answer "CBB cannot do this yet."
- The way over the internet of 0.6: the WireGuard and AmneziaWG tunnel, hubs, the VLESS transport,
  the forwarder `cbb forward` and the blind relay `cbb-relay`, in Rust and in Go, with their
  packages, settings and test hooks. Servers of 0.6 stay on release 0.6.3. A device reaches a server over TLS alone.
- The signed entry points, `entries.json`, in the core, the service and the apps: a group's settings
  say which server it has. The control socket's `entries` and `entries_get`, the core's
  `release_check_entries` and the `entries` of `host.release.check`, `.offer` and `.held` are gone.
  The project goes on signing the file for release 0.6.
- The options that nothing reads any more: `cbb pair -name`, `cbb service -peer`, `-no-listen`,
  `-tunnel-via`, `cbb next link -window` and `-fp`.
- The core's records, joining, copies, commands, push bodies and the rest of the format of 0.6, with
  its page, its model, its simulation and their tools; `docs/protocol.md` keeps the texts and files
  beside the bus. The core keeps what the bus does not do.
- The push service `cbb-push` and its unit, and the phones' push keys. The iPhone app
  has no notification extension any more: a push carries nothing to open.
  The push server of 0.6 stays on release 0.6.3.
- What the apps still showed of the way over the internet of 0.6: **Servers and networks** with
  **Strict networks** and **Blind relay**, the hub's tunnel and forwarder on its card and in the
  texts, the renewal of the servers' credentials, and the reasons under **Why it does not sync**
  that nothing gives any more.
- The admin key, on phones, computers and watches. **Make it an admin** and **Remove admin rights** set
  and take back a mark in the group's settings, which needs only the main device. An app deletes the
  admin key that an earlier version made. An Apple Watch approves nothing for its iPhone yet.
- The app API's `host.group_key`, `Device.offers_admin`, `DevicesAddWatch.watch` and the process
  `watch_sign`, which served the admin key ([docs/api.md](docs/api.md)).
- The last names of the tunnel of 0.6 in the app API ([docs/api.md](docs/api.md)): `obfuscated`,
  `keys_in_file`, `standby`, `period_due` and `period_overdue` of `Away`; `obfuscate_on`,
  `obfuscate_off` and `keep` of `AwayServe`; `AppState.duties`; the pending action `strict_networks`;
  `host.period` and `host.release.update_way`, with the control socket's `update_way`.
- `cbb next link -udp` on the ZX Spectrum Next, which only the tunnel used. The link carries TCP, as
  before.

### Fixed
- On GNOME and KDE the first remote paste after the screen was locked goes in. It failed, and the second one went in.
- On GNOME and KDE a desktop portal that starts slowly no longer keeps the clipboard waiting, and no longer leaves the
  computer without remote paste, or Flatpak apps without copied files, until the next sign-in. The log says why there is no portal.
- The desktop agent on Linux ends at once on the login screen. It kept asking the service, which refused it.
- The sender of a remote paste hears that the other device asks its user to allow pasting, that they did not allow it,
  that nothing there took the paste, or that the window in front runs as administrator. It said only that the device did
  not do it, with a code.
- A program that is slow to take a remote paste gets the sent text on every system: on a busy computer it could paste what
  the clipboard held before. On Linux and FreeBSD the clipboard tells when the program read the text, also beside a
  clipboard manager and on GNOME, which read it too; on Windows and the Mac the text field shows it where CBB can read
  the field.
-- While the devices are arranged on Android, HarmonyOS and Aurora OS, the tile of this device stays where it is, and no
  other goes before it. The apps offered both, and the change was refused.
- Android's notifications about the group are in the language chosen in the app, not in the system's.
- A text or a picture that is gone when an Android phone asks for it says so, instead of an error that nobody can read.
- Making a group, closing it and other work with its signatures no longer end the iPhone app: the threads of Swift's tasks
  have too little stack for the post-quantum signatures, and the phones' library works on a thread of its own now.
- `cbb action enable reboot` and the other presets turn on on a Mac and on Windows: cbb asked there for
  polkit, which only Linux has.
- A computer that joined a group in its app, or in `cbb ui`, presses Enter after a remote paste, as does one where
  **Enter** is turned on in Settings: the user's own consent for it was written only by `cbb pair` and
  `cbb paste-receive` in a terminal.
- An admin whose rights are taken while it asks for the code of a new device says so at once: the question stayed open,
  though the main device would have refused the code.
- With the internet off a device sends nothing to a server: what it copied still went to the mailboxes of devices in
  other networks, sealed as always. Those see now that it is away.
- **Add a device** on the iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS takes the digits of a new device as a keyboard for Arabic, Persian
  or Hindi writes them, and so the iPhone finds the code of its watch by the watch's digits. It said that this was not a
  code of CBB.
- The Mac app no longer fails now and then when a screen with the camera's picture closes, and does not turn the camera on
  when the person allows it after closing the screen. The iPhone and iPad app stops the camera as soon as its picture goes.
- A Mac on which CBB may not use the camera adds and joins devices as one without a camera, instead of an empty place
  where the picture would be. When the person says no to the question for the camera, a struck-out camera stands there, on
  the iPhone and iPad too.
- On the iPhone and iPad a button that cannot be pressed looks so: it is paler, as on the Mac. Its name stays
  readable in the dark, and a name of two lines stands in the middle.
- The iPhone and iPad app says "this device" of the device it runs on, as the Mac app does: on an iPad it spoke of
  "this phone", and told its person to hold a YubiKey to it, which no iPad can read that way. The same texts of the
  other phone apps say "this device" too.
- Creating a group and moving it stand on the app's own background on the iPhone and iPad, as its other sheets do.
- The Hindi and Spanish apps call the button Join a group by one name, on the button and in the hints.
- An iPhone or iPad that changes its network with the app open looks at once whether its connections still live, and sends
  on over the new network without waiting.
- Every app lets any device of the group mute another one, paste on it and run its quick actions, an admin or not, and
  offers each only while that device takes it. A muted iPhone, iPad, Mac or computer ends its own mute.
- A notice on the iPhone, iPad and Mac that stays until its cause is gone has no close button any more and hides no other.
- No app tells its person to run a command in a terminal where the app itself or the other device's app does it, or where
  a command is no help.
- What can be done with a device no longer goes for a moment when its connection drops shorter than five seconds.
- The list of devices on the iPhone, iPad and Mac shows who is the main device and who an admin, as the tiles do, and on
  a large tile of the iPhone and iPad the line under the name is as large as on the Mac.
- A list of release keys (`keys.json`) with an entry that holds no key is refused by `cbb-helper` and the
  project's tools too, as `cbb` and the apps refuse it.
- A device or a server with several addresses is found when somebody else has one of them: `cbb` and the apps
  try each in turn and no longer stay with the first one that takes a connection, and `cbb service -peer` takes
  every address of a name.
- A link to a folder that somebody copies in a file manager brings the whole folder to the group, not an empty
  one. Links inside a copied folder stay out.
- A copy of any kind that a program marked as secret stays on its computer.
- A device that started again gets one connection from each other one: they no longer connect to each of the names that
  it had before.
- A removed device hears of it within a minute also when the connection ends at that moment, and over a line that
  is bad for long as soon as a question and its answer come through, however many devices were removed.
- A copy never covers a newer one in the clipboard, on computers and phones: when two came at the same moment, the older
  one could be written last.
- Two devices that connect while one of them has still to hear of a change of the group see each other as soon as it did,
  and no longer about 10 seconds later over a new connection.
- A device whose network went away shows as offline after 7 seconds of silence, not after 15, and the others
  look for a new way to it at once.
- A change of the group that the owner signed, and whose record did not go onto the disk of the main device, is no
  longer told as not done and then made a minute later: the main device says that it is not finished
  ([docs/bus-group.md](docs/bus-group.md#removing-a-device)). A request for a change of a group that is closing says that the group is
  closed.
- A device whose disk took no record for a moment takes a suspension and the revocation of a key at once, not with
  its next session.
- Two devices exchange also when the name of one of them was lost on its way: the lists show it without a name until
  the next session.
- A main device that hears of the closure of its group while it adds a device says so and ends the joining. It went on
  looking until the time of the code was over.
- Two devices that cannot follow each other any more, because one was away for too long, no longer send each other the same
  messages every minute.
- `cbb next image -tape` stops when the ZX Spectrum Next says so also while the Pi's sound stands still
  and takes nothing more.
- The installers speak Russian on an OpenWrt router too: they did not read that language there and spoke English.
- A device of the group that this device did not meet yet is called offline, not unknown, when a person sends
  something to it. For a name that it never heard `cbb` says that this computer knows no such device, not that the
  group has none.
- The Android app calls a computer whose CBB runs without root by the right words in Hindi and Swahili:
  it said that this was a member "without the main device".
- On the iPhone, the iPad and the Watch the ✕ and the link of the cards on the home screen are as large as
  a finger needs, and on the Mac the ✕ is as large as a pointer needs.
- With the largest text sizes the sidebar of the iPad shows its symbols above the words, so that no name is
  cut off.
- `install.sh` run several times within ten seconds works each time: it clears the start limit of every
  systemd unit that it restarts.
- `uninstall.sh` removes the polkit folders that `install.sh` made under `/etc`.
- `-h`, `-help` and `--help` after any `cbb` command print its usage and do nothing else. `cbb version
  -h` printed the version, `cbb service -h` and `cbb agent -h` failed.
- A command whose output nobody reads any more, as in `cbb new -yes | head`, ends at once with the exit
  code `141`. `cbb` crashed with a report instead.
- With a full disk every app and `cbb` say that the storage of this device is full and what to do; only
  the details had it. For damaged records of the group they say to leave and join again, and `cbb` also
  that the main device takes the group back with its recovery key.
- With `CBB_HOME_CGNAT=1` a computer makes a group, joins one and announces itself in a network of
  `100.64.0.0/10` too. It took and made connections there, but said "this device is on no local
  network".
- When the engine refuses to list a group's tiles, the iPhone, Android and Aurora OS apps write why to
  the log; they showed the devices in the group's order and said nothing.
- What another device did not do is always an error with a code, whatever the command and whenever it
  goes. A refusal could come back as a success with a status when the app sent the command before it
  was told of the device. A command to a device that is not connected says so in every app; the watch
  said that the action was not approved.
- A group that was made or joined right after another one was left or erased could be refused with "CBB
  runs on this device already.", when CBB was starting another program at that moment.
- A text of more than 32 KB reaches a device that sleeps: all of its packets go into the mailbox, and not only the
  first 32. A device that wakes up keeps what half came until it has its mailbox, where the rest may lie.
- The main device rests when it has no copy of the group as it is now, and when the group is closed after a write
  of that copy failed. It looked for one without end, and the processor was busy.
- Of two copies made within one second of each other, the later one stays on every device of a group on
  the bus. When two devices met just then, the earlier one could win on one of them, and the two
  showed different copies.
- Devices of a group on the bus come to rest after two copies of one second are over. Now and then each
  went on telling the others which of the two was last, many times a second.
- A main device that started again finds each device that slept through a change of the group. It knew
  only those that had the group's last secret or the one before.
- Two devices on the bus that connected to each other at the same moment lost both connections now and
  then and were back only 2 seconds later: each answered every message of the other end, and a device
  that said much before it was proven was taken for a stranger.
- Digits that a main device called wrong are used up: it no longer tries them on each new device that
  comes later, whose own digits were lost by that. **Ctrl+C** in `cbb pair` ends the joining at once, not after 30
  seconds.
- Two main devices that begin at one moment go to the new devices in one order, so that one does not use up the digits
  of the other.
- A computer in a large group no longer takes the answers of its own group, or a busy processor, for a flood of mDNS.
  When it does start mDNS again, it keeps its name, so that the others need not connect to it again.
- What the simulation found in the exchange over the bus ([docs/testing.md](docs/testing.md)):
  - A device whose disk is full, or whose device key refuses to sign, when its session ends tries again
    after a minute, then more seldom, at least every ten minutes. It waited for a restart.
  - Two devices hear each other again as soon as the key of one of them, which refused to sign its
    answer to the other, signs again, also when that phone is unlocked for some seconds only. They
    waited for the next session.
  - A device that could not write that it was removed, or that its group is closed, tries again a
    minute later. It stayed in the group for up to a day.
  - A device that hears of its removal while its disk is full keeps that word until there is room.
    Messages of the others took its place.
  - A signature that the person confirms after its session ended does not stop the core.
  - A device that was removed, or whose group was closed, starts and says so. Its start failed.
  - The host of a closed group repeats that it is closed until each device has heard it.
  - A device that slept through 17 to 64 changes of the owner key hears that it has to join again, and
    one that misses them while it is connected shows it at once.
  - A certificate, an answer or the news of a new epoch that was lost comes again within a minute. In
    five cases the device waited for the next session.
  - A copy whose number could not be written no longer keeps the later copies of that device from the
    others after its restart.
  - What a device said earlier and what arrives late no longer turns its exchange off for the others.
  - A device that sent many answers no longer pushes out the one message of the bus without which the other
    device understands nothing of it until the next session.
  - What a new device said of itself is not forgotten when its connection ends.
  - A device that heard two answers in the wrong order asks for the newer settings again.
  - The core sleeps while a message stalls, a newer copy takes the place of one on its way, or the
    disk of the host is full. It kept a processor busy.
- Every app says in its own words that a text is too long, that a newer CBB saved the group, that
  the device is already in a group or in none, and that sync over the internet needs to be allowed
  first, instead of "Something went wrong".
- The iPhone and Android apps ask again for the touch that a YubiKey on USB waits for when it opens
  the recovery key.
- The recovery sheet's date in Russian ended with two dots on the iPhone and Android.
- An Apple Watch no longer shows itself offline: it is always online to itself, and its app asks
  the iPhone for the state as it is now when it opens.
- Turning CBB off and on again on the iPhone or the Mac no longer leaves Internet off.
- On the iPad one press of an arrow key moves the choice by one device. A press could move it twice.
- In a right-to-left language the left arrow goes on to the next tile and the right one goes back, on
  the iPad, Android tablets, HarmonyOS computers and, in Arrange mode, on the Mac and in the tray.
- Every app says "CBB cannot do this yet." for what CBB does not do yet, such as creating a group.
  The iPhone and Android apps said that the computer refused and asked to run `cbb pair` again; the
  others showed a general text.
- A copy that a program writes while another program starts to watch the clipboard gets its answer
  at once; it stayed without one until the next copy.
- Home's header on the iPhone and iPad keeps the count of devices online above the switches at every
  text size and width. It stood beside them where both fitted, so the layout changed between two
  text sizes, and the accessibility audit reported its texts, at random, as clipped.
  At the accessibility text sizes a switch's symbol stands above its name, which ran around it.
- CI writes the Android and Apple apps' messages of the app API again from the schema, as it did
  the Aurora OS and HarmonyOS apps', and fails when the committed files differ; the Android ones
  lacked a field and two comments of the schema.
- A device that leaves its group, or that the group removed, no longer writes the group's file
  again after deleting it, when a record from a device still connected comes at that moment.
- Builds use Go 1.27.5 and golang.org/x/net 0.64.0, which fix excessive CPU use in HTTP/2
  (GO-2026-7052).
- `attest-status` signs Google's revocation list again on every daily run, even unchanged, so
  `attest-status.json` always has about a week left; it signed it again only a day before expiry,
  and the server monitor called the mirror stopped for the last five days of every list.
- `attest-status` follows Google's revocation list when Google takes serial numbers off it, and logs
  them; it stopped until the maintainer ran it by hand, and the signed list ran towards its expiry.
  It still stops when more than half of the last list is gone.
- A computer whose key is in a TPM is proven to the root even when it sends its evidence twice
  at once: the root takes the answer to any credential it sent, not only the last.
- An admin iPhone adds its paired Apple Watch to the group, as the main device does; it said
  "only the main device" with no words of its own.
- A phone that a computer admitted is recorded with the key store it named: one with its keys in
  hardware no longer shows as keeping its keys in a file. A phone that joined so leaves and joins
  again to be recorded right.
- **Join a group** on iPhone and iPad opens the camera at once, as the app's scenario says; the
  phone's own code shows by **Show QR Code**, or at once on a device without a camera.
- `cbb pair` closes the pairing window before it says the device joined, so a second window can
  open at once.
- A device admitted by one admin no longer vanishes from the group when another admin's record
  for it does not count (signed before that admin saw its own grant, or cut by a freeze): the
  record that does not count is passed over and the one that counts admits the device.
- Builds use serde_json 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650).
- The rooms are judged again after they turn records away, until they keep everything the set
  holds: with a root's checkpoint that keeps more than a room, one pass left the set holding a
  record that the rooms would turn away, so a restart could keep less than the live set.
- A device that restarts, or joins, now takes a root's record that makes a key an admin when the
  root's room only has place for it once its next checkpoint counts, and that checkpoint keeps
  the new admin's records: each waited for the other, and the device lost the admin and its
  removals.
- CI's container e2e runs a build for tests, whose root makes the members, with their keys in
  files, admins; a release build refused them as it should.
- On the Apple Watch an action through the iPhone (such as **Remove admin rights**) no longer fails when the link to the iPhone drops for a moment: the watch looks for the
  iPhone for ten seconds instead of trying its own key, which cannot do it. After the iPhone took an
  action the card's buttons wait until it shows, as on the iPhone.
- The Mac app opened by the user shows its window instead of going straight to the menu bar;
  started at sign-in it still stays in the menu bar.
- Adding the Apple Watch no longer fails at once when WatchConnectivity says it is out of reach:
  the iPhone looks for it for 30 seconds, the watch says hello every two seconds while it shows
  its code, and both log where the link stands.
- On the Apple Watch two steps that ask for the passcode at once share one check, as Face ID does
  on the iPhone: a second check cancelled the first. One check counts for 30 seconds, as on
  the iPhone and computers.
- The iPhone's **Show QR Code** under the camera no longer opens an empty screen when a message
  from before was showing: the window opens from the screen itself.
- On the iPhone two steps that need Face ID at once share one check: a second check cancelled
  the first ("Canceled by another authentication"), and adding a device failed.
- The Mac app writes a refusal of remote paste, such as no group yet, to the log once instead of
  every 5 seconds.
- The iPhone and the Apple Watch tell a member key in the Secure Enclave by the key's keychain
  item, so an iPhone that joins with its key there is offered **Make it an admin**.
- After **Make it an admin** and the other device actions on the iPhone and Mac,
  the button stays as **Waiting for … to confirm** until the group's state shows the change, so a
  second press cannot sign it again.
- On the Mac **Leave the group** in Settings closes Settings and shows the start screen.
- The Apple Watch keeps the code it shows on **Join a group** until it is in a group or 10 minutes
  pass, and the iPhone names why it could not add the watch or turn on **Approve with Apple Watch**.
- On the iPhone, Android and the Mac a failed action's message leaves the screen once things stand
  otherwise, instead of staying after its cause went.
- The Apple Watch's row in Settings opens its card; the phone checks that the watch answers before
  asking for Face ID and shows **Waiting for the watch…**; Settings on the iPhone and the Mac shows
  the message of its own changes.
- On the iPhone, iPad and Mac a tile's chips wrap and the tile grows with them, instead of
  running past its edge.
- Leaving the group asks one question in every app. **Leaving the group…** covers the window until
  it is done, instead of the old screen standing still. The Mac and tray apps leave in Settings, as
  the phones do.
- A change asked of a device (admin, freeze, name) shows **Waiting for … to confirm** on its
  card until the device answers, and cannot be sent twice meanwhile, in every app.
- The Mac app, the tray, Aurora and HarmonyOS say an engine's or the service's error in their own
  words, by its code, as the iPhone and Android do, with the English the engine gives in the
  error's details; an iPhone and an Android phone say that a device is not connected instead of a
  general text. `cbb next link` answers in the user's language, and the tray's text for a missing
  pkexec is translated.
- A device that a fork of the root key had stopped now takes the change of root that ends the
  fork from any peer: the peer gave the new root's records without the change's list, so the
  device stayed stopped for good. This held for `cbb` and the phone apps alike.
- A change of root's list that arrives after its records, alone, now counts as a change: the
  device saved it and told its peers only when records came too, so the new root could reach
  some devices late or not at all. `set_add` says `changed` for it too.
- Group simulator: a root lost for good no longer syncs in the quiet phase, nor hands out a
  checkpoint it never stored; a cut save loses only records that never left the device; the
  checks no longer expect a device lost for good to learn its removal, count heads a set keeps
  aside as a fork it holds, refuse a checkpoint that counts without the record its head names (as
  the core has it), compare a device that counts itself out with a reference that never heard of
  its removal, or ask for a notice on a checkpoint of a root the device does not know yet; and the
  stated limits of a root that writes wrong checkpoints are expected
  ([threat model](docs/threat-model.md), "A faulty root").
- Group simulator: with the root lost for good, a removed device that never learned of its
  removal no longer votes for the group's records, and a device whose admission the group
  ignores counts as out; ending a halt makes the new root over a change of root that waits, as
  the writer offers. With a root that writes wrong checkpoints it ranks the newer checkpoint
  first, and expects the stated limits where they apply: a checkpoint that keeps more than one
  room, a member that counted a checkpoint that left nobody in, and records the root alone keeps
  aside.
- Threat model: a fifth limit of a root that writes wrong checkpoints: a new root's checkpoint
  that prunes its own first records leaves a device that takes the change later waiting.
- A device that restarted after a new root had compacted its first records could come back with
  an empty group: the set file did not keep which checkpoints the set had compacted by, and the
  change of root then waited for records nobody had. The set file keeps them now (field 12),
  for `cbb` and the phone apps alike.
- A root that pruned its own record of a fork of its key now halts when a peer hands it the
  pair: with its room of the root full, that record was turned away and the root went on while
  every other device had stopped.
- A device the root removes gets the root's counting checkpoints with its removal, so that a
  full room of the root no longer turns the removal away.
- Group simulator: a device out of the group, removed or not, need not learn it (counted, the
  last copy still goes to the group's readers alone); the person writes a change over one whose
  new root was lost for good; a change that ends a halt in small rooms leaves devices out until
  it fits; an empty group is a legal end; a restart under a root that wrote wrong checkpoints
  may differ in records that count for nothing; and a checkpoint is handed on only once stored.
- Any admin, not only the main device, is offered Remove on another admin and Unfreeze on a frozen
  one, and any admin, a phone included, may be frozen, in every app; the Android, HarmonyOS,
  Aurora and tray apps show these actions from the device list as the Apple apps do, and the freeze
  texts say that an admin unfreezes.
- Windows: a read on the control socket could miss the close of the other end and wait for
  ever, so the clipboard helper stayed on a service that had restarted, a `cbb` command could
  hang on a service that stopped, and the service kept a session of a client that was gone.
  Reads on both sides, in the Go clients and in `cbb`, now look again every second.
- `cbb` says again what to turn on when a device refuses a command with a word of the
  catalogue (remote paste off, Enter not allowed, locked, busy): the service's answer lost the
  word on the control socket, so only the device's own message showed.
- The service's coverage counts the code that the tests run in `cbb` as a separate program
  again: CI copies the tested programs under a name that `cargo llvm-cov` reads.
- The fake engine makes a new group as the real one does: the group runs from the start and the
  recovery sheet comes first, so the HarmonyOS app makes a group on it too.
- HarmonyOS: ticking a device in the "who stays" list of a change of the main device shows the
  list again, instead of failing and ending the change.
- The group simulator knows the writer's refusal of a change of root that does not fit the new
  root's room again; since the refusal's text changed in 0.6 it took that refusal for a failure,
  and the nightly simulation failed on it.
- The Bluetooth keyboard of `cbb-helper` on Linux no longer stops the helper when it closes after
  the system bus connection has ended.
- A remote paste of images or files ends its permission to press keys when the desktop answers,
  as a paste of text does.
- iPad: one press of an arrow key moves the chosen device by one, also while the app is busy;
  a held key no longer moves it again.
- **Admit it as an admin** on the Mac did nothing: the main device now makes the device that
  joins an admin at once, where the group's key level allows it, and the iPhone, the main
  device, has the same switch; the phone's engine no longer answers that it cannot.
- The iPhone and Android said a phone's "this engine cannot do it" as a network failure; they
  now say **This phone cannot do this yet.**
- An admin action the group's rules refuse now says so ("The group does not allow this now."),
  with the rule's words in the error details, instead of asking to pair the computer again.
- The Aurora app shows again that the group removed this phone.
- A remote paste the device refuses because it is locked, no one is at it, Enter is not allowed
  or, on a Mac, the app may not press keys (Accessibility) now tells the sender what to do in
  its language: the paste targets send the catalogue's word with the refusal.
- Russian and Chinese: keys in a security chip are called hardware keys in the apps, `cbb` and the
  guide, as the platforms' own words name them.
- The Mac app checks the answer of sync, mute and unmute sent to another device, and says when
  the device refused it, instead of saying it was done.
- The iPhone sheets for adding a device, recovery, invitations and pasting fill to their edges.
- The Mac app's language menu listed every language twice, and its settings sheet grew past the
  window once the advanced settings were on; the device tiles cut off the row of their marks.
- On a Mac an admin action confirmed each time asks once, with Touch ID or the password: the
  service no longer refuses the confirmation it checks right after the prompt.
- On the iPhone and iPad, the main device and the admins see **Add a device** and the other
  admin buttons again when the app opened before it had read the group.
- A crash report the person allows is sent: the builds carry the bug robot's key, which was
  empty, so every report waited on the device. Linux archives and packages carry `cbb-bug`, the
  receiver, beside `cbb-push`.
- Stricter checks of names, window links, CBOR documents, intros and records from a device the
  group does not know yet, in the core and in the Go helper.
- Stricter checks of what members and the push service take
  from the network, and of what release-sign publishes.
- Files shared to the HarmonyOS app and copies pasted with `cbb paste -o` are written only
  where they belong.
- An Android key attestation proves a key only when the Keystore made it; an imported key, or
  a description that does not say, is a key in hardware.
- The pairing window's code and digits, the joining page and an invitation's QR code stay out of
  screenshots and the recent apps' preview on Android and HarmonyOS, and go blank in the iPhone's
  app switcher; so does the recovery sheet on HarmonyOS.
- On Android, an action that ends takes away only its own permission for the group's key to
  sign, never that of another action still open, as on the iPhone.
- Phones keep dialing the group's devices when the home network says one is gone or announces it
  at another address, and among many devices found prefer those the group's records name, as
  computers do; the Android and iPhone apps keep at most as many found devices as a group has.
- The HarmonyOS app keeps only the group's latest received images or files, deletes them when it
  starts, and deletes them and what the Share menu left to send when the phone leaves the group.
- On HarmonyOS only the app's own widget turns sync off or on; another app that opens CBB with
  that action only opens it.
- The HarmonyOS app's lines in the system log are private there unless error details are on, and
  its QR reader refuses a frame size out of range before it computes with it.
- The Aurora OS app's labels show text as plain text, never as markup, and repocheck keeps it so.
- The Aurora OS app checks a new admin PIN's rule on bytes it wipes, and its PIN dialogs forget
  the PIN once they hand it over.
- The Bluetooth keyboard of Linux computers and the Aurora OS app sends what it types only to a
  paired host and only through BlueZ, and answers no other program on the system bus.
- The Apple TV remote refuses a property list whose count runs past its end.
- The keys helper of Linux computers reads a short line and serves a few connections at a time.
- A session presses Enter after a remote paste, types a line break, or skips the lock check only
  when its user allowed it as that user too: `cbb paste-receive on -enter` and `-no-lock-check`
  write the user's own `paste-consent.json`, which the desktop connector, the tmux and console
  helpers and the Mac app read. Run `cbb paste-receive on` with your flags once after updating.
- A Linux computer's Bluetooth keyboard shows the device that asks to pair and lets it bond only
  on the user's yes, one device each time, authorizes only its HID service and only for that
  device, and `cbb keyboard` lists the paired devices and forgets one (`accept`, `refuse`,
  `forget`).
- A TV's name, from the network or the user, is kept and logged with printable characters only,
  at most 64.
- The Mac, the Mac app and the Aurora OS and HarmonyOS apps read a received image's size first
  and decode none of more than about 48 megapixels for the clipboard.
- FreeBSD: the firewall script rewrites `pf.conf` through a file beside it, never through one in
  `/tmp`, and the service's supervisor keeps its pid file in `/var/run`, root's own.
- Windows: the installer makes the data folder with its narrow access list in the same step, so
  nothing in it is ever open to other users, and removes the old `run` folder without following
  links in it.
- `release-sign` runs only the Secure Enclave script built into it (or the one
  `CBB_RELEASE_SIGN_DIR` names), from a new private folder, and `publish` compares the files GitHub
  serves with those it checked just before and after publishing, deleting a release that changed.
- The release notes install with `get.sh` checked against its SHA-256 before it runs, on macOS
  too, and `release-sign publish` refuses notes that do not pin the `get.sh` it signs.
- The release builds with zig and cargo-zigbuild pinned by hash, with one pinned Rust version
  (`packaging/build.sh`), and checks the Gradle wrapper beside the Android release key.
- Gradle checks every dependency of the Android apps against its SHA-256
  (`verification-metadata.xml`, for the app and for the kit).
- The Apple apps' projects come from XcodeGen pinned by its SHA-256 (`apps/ios/xcodegen.sh`), and
  their builds take exactly the Swift packages the kit's `Package.resolved` names, the ones the
  SBOM lists.
- A published release sends the Android bundle to RuStore's moderation through RuStore's API,
  with the Russian "What's new" of its version.
- Store screenshots of the app on a tablet for RuStore and Google Play, 1920 by 1080, in English
  and Russian, drawn by a test like the phone's.
- The HarmonyOS app pins its AppGallery release certificate: the watch app finds the phone app
  through Wear Engine by it, and the signing script refuses a package signed with another.
- When a record fails while a device is removed or admitted and the person asks for it again, the answer is
  that it is done once it is. It was an error although the device was out. A group also closes while an
  earlier change waits for its records: that one is finished first.
- The main device keeps the locks of the administrators over a restart. It erased them when it started before
  they were there, and asked its person again about each device they add.
- A hidden text that is copied again without the mark stays hidden on the computer that copied it too: `cbb
  paste -terminal` printed it there. A watcher of the clipboard that starts again takes no mark off either.
- In a small group `cbb` takes 1.5 to 2 MiB less memory at rest.
- A file goes on after the network was cut for up to 30 seconds. The device that took it gave up after 15, in
  the moment in which its connection ended.
- A device that comes back at another address gets what is sent to it at once. Its old connection, which ends
  only after some seconds, took it, and the new one could end in its place.
- The main device tries typed digits at every new device in the network before it calls them wrong. With two
  of them it said so at the first one, though the right one was next.
- A new device whose connection broke right after the person let it in is there a few seconds after it is
  back, not after a minute.
- Of two devices that join by digits at the same time in two groups, at least one joins at the first try.
  A device that joins already tells another main device that its digits are of no use to it.
- The documentation, its pictures and the website describe the way over the internet that there is: one
  server of the group with mailboxes, `cbb.tools` or one of your own, over TLS 1.3. The terms at cbb.tools are those of
  that server. The pages say which commands CBB cannot do yet, and
  the parts of release 0.6.3 link to its own pages.
- Two devices that only their servers connect find each other after a start too: each keeps where the other's
  mailbox is, as the other said it, sealed in its record. Before, they met again only after the next change of
  the group.
- A copy that was on its way to a main device which was lost and replaced is given up. The device tried it
  again without end and did nothing else.
- Two devices that connect to each other at one moment and say something to each other keep one connection
  after 2 seconds. It took up to 10.
- The main device says that digits are wrong only after it looked for their device for 5 seconds. With a
  second new device nearby it said so of right digits, before the network had found their device.
- A copy or a command that was on its way while the group changed reaches its devices: it is sealed for the
  new group and goes then. In a large group, right after devices were removed, a copy did not come to some of
  them.
- A Mac and a Windows computer tell the other devices the version of their system, as a computer on Linux and
  a phone do: the page of the device shows "macOS 26.1" or "Windows 11".
- A main device starts again when its disk was full while a device was refused: it refuses that device by
  itself then, and does not ask the person a second time. It did not start any more after the next new device.

## [0.6.3] - 2026-12-01

### Added
- Store screenshots of the Wear OS app for Google Play, in English and Russian, drawn by a test
  like the phone's.
- Store screenshots of the app on Android TV and Google Play's TV banner, in English and
  Russian, drawn by a test like the phone's.
- The Android app runs on 32-bit x86 phones and tablets: the core is built for x86 too, beside
  ARM64, ARMv7 and x86-64. The app leaves out the libraries of other processors, so no store
  offers it to a phone it cannot start on, and every APK and bundle is checked for it.
- Each release sends its Google Play bundles, the phone's and the Wear OS app's, to Google
  Play's internal testing track with the release notes (`tools/playupload`).
- Each release carries the Sailfish OS app's RPMs, `cbb-sailfish-X.Y.Z-armv7hl.rpm` and
  `cbb-sailfish-X.Y.Z-aarch64.rpm`, for Jolla's store and OpenRepos; every Sailfish OS build, in
  CI and in the release, must pass Jolla's store validator first.
- Each release builds the Android app's bundle for AppGallery, `cbb-appgallery-android-X.Y.Z.aab`,
  the F-Droid build for Huawei's phones without Google services, signed with AppGallery's own
  upload key; like the other store bundles it is not a release asset.
- The HarmonyOS app's package name is `tools.cbb.ark`, which AppGallery accepts; it does not take
  the system's or the vendor's names in one.
- `apps/harmony/sign.sh` signs the HarmonyOS app's packages for AppGallery on the maintainer's
  computer, with the certificate and profile AppGallery Connect gives; the key never goes to CI.
- The privacy policy lists what the phone apps may use, each permission with the one feature it
  serves.

### Changed
- RuStore gets the Android app as a bundle, `cbb-rustore-android-X.Y.Z.aab`, signed with
  RuStore's own upload key and published by RuStore with the app signing key it holds, as Google
  Play does; the release no longer carries `cbb-rustore-android-X.Y.Z.apk`. The release fails if
  a store's bundle carries the release key or the other store's.
- `cbb help` is one screen of the commands most people need, grouped by task. `cbb help advanced`
  shows the admins', away-from-home and remote-control commands, `cbb help all` every command a
  person types, and `cbb help COMMAND` one command. The help says "main device" for the group's
  root, as the apps do.
- The installers say nothing about a firewall that is off. With one on, they say in one line that
  CBB allowed itself through it, or, when CBB does not manage its rules, that it blocks CBB and
  what to run. The macOS, Windows and desktop Linux installers no longer print how to join a
  group: the app does that.
- The `aurora` environment, which holds the Aurora OS developer certificate, admits only `main`
  and release tags and needs no approval: a release signs its RPMs without waiting.

### Fixed
- The TV launcher's banner no longer cuts off the left edge of the "C" in "CBB".
- `cbb update` on a copy from Homebrew, winget, Docker or a distribution package names that
  package manager's whole command instead of "its own update command", and `cbb update` in the
  Docker image knows it is there. `cbb status`, the Mac app and the tray app show the same
  command in place of their update button, which ran `cbb update` and changed nothing there.
- Wording in the new firewall lines of the installers, in seven languages, and in the apps'
  "To install it" line in Arabic, Hebrew and Spanish; the Russian Windows installer names the
  allowed network correctly. The install guide says that only macOS and Windows keep allowed
  rules current while the firewall is off; on Linux and FreeBSD the installer removes them.
- `cbb help` fixes: the arguments of `pair -code`, `pair -invite`, `invite -for` and `remote`,
  and `gif` among `cbb copy`'s types.
- The Wear OS app's switches that are on take the theme's colour instead of Wear's own purple,
  and a word too wide for a switch, such as the Russian for "Sync", breaks with a hyphen.
- A pairing window or an invitation that the app closes, or whose `cbb pair` ends, ends at once,
  even while a device is pairing with it.

## [0.6.2] - 2026-12-01

### Fixed
- The Google Play bundles stay out of the release, as meant: they went into 0.6.1's files
  without a line in `SHA256SUMS`, so the published workflow's `release-sign verify` refused the
  release and the Homebrew tap and the signed Docker image stayed on 0.6.0. The release now
  checks that `SHA256SUMS` names every one of its files, and `release-sign publish` makes the
  same check before it publishes.

## [0.6.1] - 2026-11-30

### Added
- The app API's schema: Protobuf messages for every operation, event and error between an
  app and its engine, the Rust types generated from it (`cbb-api`) and contract vectors that
  any client checks against ([the app API](docs/api.md)).
- The app API's dispatcher and fake engine (`cbb-engine`): every engine refuses a malformed or
  too new request the same way, reports a panic as an error of kind `BUG`, and logs every error;
  the fake engine runs an app on a scripted group (`no_group`, `member`, `root`) for tests and
  previews ([the app API](docs/api.md#the-fake-engine)).
- The app API's engine inside the app: `cbb_engine_open`, `cbb_engine_call` and
  `cbb_engine_close` in `ffi/` run the fake engine, or an engine on the core 0.6 that keeps the
  app's keys in the platform's key store through the host's callbacks
  ([the app API](docs/api.md#the-engine-inside-the-app)).
- The app API's engine in the service: `cbb` answers the API on its control and admin sockets
  with the same checks as its JSON requests, and only to CBB's own programs, which it tells by
  the code signature on a Mac and Windows and by where the program lies and who owns it on Linux
  ([the app API](docs/api.md#the-engine-in-the-service)).
- A third Android build, `play`, for Google Play: the full build without the app's own update
  and its installer permissions. The release builds its bundle and the Wear OS app's, signed
  with a Google Play upload key, as the `google-play` workflow artifact, and CI checks that the
  play build asks for no installer permission.
- The Android app asks before "Clipboard sync" is turned on: a dialog, and a card on Home while
  the service is off, say what the accessibility service reads, what it does with it and what
  it never does; Agree opens Android's Accessibility settings, Not now changes nothing.
- Every bundle of the iPhone app carries a privacy manifest (`PrivacyInfo.xcprivacy`), which
  `testflight.sh` checks.
- F-Droid's recipe names the release certificate, and the maintainers' guide covers Google Play
  and RuStore.
- The Aurora OS app shows the made-up group of the store's pictures when started with the URL
  `cbb-showcase:<language>`, and its `Exec` line passes it that URL.
- The Android stores' pictures: four phone screenshots in 9:16 in English and Russian, drawn with
  the App Store's made-up group (`StoreScreenshotsTest`), a feature graphic in the App Store
  artwork's style, and an icon opaque to its edges, as RuStore asks.
- Each release publishes the files for RuStore, named for it: the F-Droid build once more as
  `cbb-rustore-android-X.Y.Z.apk`, and the Aurora OS 5 app's RPMs, signed with the developer
  certificate, as `cbb-rustore-aurora-X.Y.Z-32bit.rpm` and `cbb-rustore-aurora-X.Y.Z-64bit.rpm`.
- While cbb.tools is closed, its privacy policy and troubleshooting guide stay open in every
  language, for the app stores' links.
- The iPhone and Android apps link to the privacy policy, in the app's language, from
  Settings > About; the policy now says what the push service learns, what is kept and how to
  delete it.
- The watch app shows the same made-up group as the iPhone app's `-showcase` in debug builds,
  and the iPhone's Home in every language is pictured for the App Store; the made-up group's
  second phone is an iPhone.

### Changed
- The roadmap plans 0.7's core on the Ciphered Private Bus (CPB): the CBB profile and the host
  adapters on top of it, the service and the apps through the client API, CPB v1 and the profile
  v1 frozen in 0.7 (item 70); the store uploads of item 59 start with 0.6.1.
- The iPhone kit's API generator takes the same pinned Python packages as the Aurora app's
  (protobuf 7.36.2, grpcio-tools 1.85.3, setuptools 84.2.1), and Dependabot now keeps them
  current; the generated Swift is unchanged.
- The Android full and play builds register for FCM by the app's Firebase installation ID:
  `register()` and `unregister()` with the token in `onRegistered`, in place of the token calls
  Firebase 26 deprecates.
- The Android full and play builds take the project's Firebase app from its
  `google-services.json` in the repository through Google's services Gradle plugin and the
  Firebase BoM, in place of four release secrets; the fdroid build takes nothing from them.
- The service hands remote pastes and quick actions only to CBB's own programs, checked as for
  the app API ([the app API](docs/api.md#the-engine-in-the-service)).
- The iPhone app carries its own signed **CBB** shortcut for Back Tap, added from **Settings →
  Add the Back Tap shortcut**: it hands the clipboard to the **Sync clipboard** action, so a
  double tap on the back of the phone sends as well as fetches. The bare **Sync clipboard** App
  Shortcut, which could only fetch, is gone ([the apps](docs/guide/apps.md)).
- The iPhone's Shortcuts action and background refresh wait for a computer as the engine tells,
  instead of asking every quarter or half second.
- The HarmonyOS app and its watch talk to the group only through the app API's engine inside the
  app ([the apps](docs/apps.md#harmonyos)). **Share → CBB** queues what it is given and the app
  sends it the next time it opens, as on the iPhone, instead of starting a member of its own for a
  few seconds.
- Every app files, asks about and posts bug reports the same way, through the app API's
  engine, which keeps what was sent and what the person allowed in its folder
  ([the app API](docs/api.md#bug-reports)). On the phones, **Always allow** and the reports that
  waited to go again start afresh once with this version.
- The app API's engine inside the app voids both histories of a split group for a root phone
  (`admins.resolve`), as the service does. The app API no longer has `devices.rename_self`,
  which `devices.display_name` covers, or `host.unlisten`.
- The Aurora app makes and uses the keys it keeps in a file through the app API's engine.
- CI's advisories job also checks the crates of the core's and the member's fuzz targets,
  which take curve25519-dalek 5.1.0.
- Dependencies: qrcode 0.15.0, bytes 1.12.2, zeroize 1.9.2 and x509-cert 0.3.1 (Rust);
  golang.org/x/net 0.63.0, golang.org/x/vuln 1.10.0 and Wails 3.2.0-nightly.20261123 (Go); the
  Android Gradle plugin 9.5.3, Gradle 9.9.2, CameraX 1.7.0, Compose BOM 2026.11.01 (the Android
  apps now build against API 37.1), Robolectric 4.18.1, the UnifiedPush connector 3.3.6 and
  Conscrypt 2.10.0; swift-crypto 5.1.2; TypeScript 7.0.2 for the HarmonyOS app's tests under
  Node, and protobuf.js 7.6.6 with its command line 1.3.3 for its messages and their tests;
  nanopb 0.4.9.3 for the Aurora app's messages, its runtime and its generator, which runs with
  protobuf 7.36.2 and grpcio-tools 1.85.3; CodeQL's actions 4.39.4 and Scorecard's 2.6.0.
- The HarmonyOS app's tests under Node build its ArkTS with TypeScript 7's `tsc`, which reads
  copies of the `.ets` files as `.ts`; the source maps still name the `.ets` lines.
- The roadmap plans a study of protobuf.js 8 for the HarmonyOS app's API messages (item 72).
- CodeQL analyzes the iPhone app's Swift and the Go files built only on macOS on every pull
  request, so that the ruleset of main finds CodeQL's results for every configuration main has.

- The code builds without warnings and without deprecated APIs, and CI keeps it so: clippy's
  and cargo's warnings, Kotlin's and Swift's warnings and Gradle's deprecations fail the build. The Android
  app's PIN field for a YubiKey is Compose's secure text field, F-Droid's push picks a
  distributor from the app's own screen, and the nightly workflow builds with the next Rust and
  the newest Xcode once a week ([testing](docs/testing.md#warnings)).
### Fixed
- The Android app's opening follows its sync mode, as the iPhone app's does: in the mode send it
  took the group's copy into the clipboard as the app came to the front. Both apps' openings also
  send nothing in the mode receive.
- The release signs the Aurora OS app's RPMs for RuStore again: the release passed the
  environment aurora's certificate to the Aurora build empty, so both RPMs failed to sign.
- The OpenSSF Scorecard score is published again: the scorecard API refused every run since
  23 November, because its job also waited for the Gradle wrapper's check; the wait is a job of
  its own, and a refused score now fails the run.
- F-Droid's recipe names 0.6.1 and removes the full and play builds' Firebase lines before it
  builds, as it does their Google Play services, so that F-Droid's scanner finds none.
- The Android app shows once in the list of apps: the one button without the app's screens
  is now the Send shortcut in the menu of a long press on CBB's icon, which can be dragged to
  the home screen, in place of a second "cbb send" app. Pixel's Quick Tap reaches it as CBB's
  Send shortcut, and the tile, the widget, the notification, Share and the selection menu
  still do.
- Every app's device page says where the device keeps its keys (in a file, in hardware or in
  proven hardware), as the group's records say; only `cbb status` showed it.
- A push to a closed phone app shows the copy's text: the Android and iPhone apps had
  nothing that gave their push vault the sealing secrets and the group's devices, so every
  push read "something new in your group". The app API's `host.push.opening` gives them, and
  the apps write them into the vault whenever they change.
- After joining at home an Android phone no longer stays offline for minutes: it dialed only
  the one address NSD resolved, which could be a link-local IPv6 address that reaches nothing
  without its interface. It now dials every address of the computer, IPv4 first, and leaves
  link-local IPv6 out, as the iPhone app does.
- The log says why a copy, a command or a blob was not taken: it named only the causes below
  the error, so an error without one logged an empty reason.
- A device that joins with its keys in hardware is recorded so from the start: the joiner says
  where it keeps its keys at pairing (format, section 11.2, `store`), and the admitter writes
  `hardware` in its first record when it says so, as the hello says later. Computers with their
  keys in the TPM or the Secure Enclave and phones no longer show "in a file" right after joining.
- On Android the line of the last received copy keeps its text beside Copy, which no longer
  takes the whole width and squeezed the text to one letter a line; the two buttons of the card
  that says the main device changed share the row.
- The phone apps tell what they wrote into the clipboard themselves one way: by the
  clipboard's change mark and the key of what they wrote, as the computers do. The Android
  button no longer calls an image it took from the group unreadable; the iPhone button no longer
  sends the text of an image it took back over it; the HarmonyOS and Aurora OS apps no longer
  read their own image back encoded anew. A clipboard holding something the button does not
  send (files, or another type) stays as it is on every phone, and all four apps say so in the
  same words.
- A phone that joins at home connects at once: the Android and iPhone apps skipped a member that
  announced an open pairing window, so right after joining by a computer's window, whose
  announcement Android reads once, the phone never dialed it until the app restarted. A
  computer of the group is now dialed while its window is open, as `cbb` does; only a phone's
  window, which takes nothing but the device that pairs, is skipped.
- A phone removed from its group can join again: the Android app kept its member key when it
  left, and a group refuses a removed key, so the admitter refused the phone with a bare
  pairing error 6. The Android app now deletes the member key when it leaves, as the other
  apps do, and makes a new one when it opens outside a group with the key a group knew; an
  admitter refuses a removed key before it writes anything, with pairing error 8 (`taken`)
  and a message that says so.
- A computer that stops takes no new connection in its last moments: a member that dialed it
  again just then, through a forwarder, showed it online, and told its phones so, long after
  it had gone. A computer tells its phones only of members whose hello has come, as
  docs/protocol.md says.
- Aurora OS: a device that is not online no longer shows the live dot on its Home tile.
- Android: a theme's name in Settings is no longer broken inside a word ("Chalkboar / d");
  a word wider than its swatch is set smaller to fit.
- A device whose mDNS started again (as when its cache floods) is found again by the members:
  it announces itself only once its old goodbye has expired, instead of within that second,
  when the members only renewed the dying records.
- A computer that joins at home dials the member that admitted it at once when its device ID
  is the lower, instead of waiting for mDNS to find that member.
- A phone with Everywhere on no longer reads "Turn on Everywhere" while no device is connected:
  "Why it does not sync" on the iPhone, Android, Aurora OS and HarmonyOS apps takes the
  member's own away-from-home state. A device with Everywhere on that has not met the group's
  hub at home yet says so (`hub_not_met`) instead of "the group has no hub", and a hub nobody
  has reached yet says that devices reach it after meeting it at home with Everywhere on.
- Every phone shows a device a connected computer reaches as online: the core marks it online,
  and through that computer, for the iPhone, Android, Aurora OS and HarmonyOS apps alike. Before,
  only Android did, so the iPhone showed another phone at home, which no phone connects to
  directly, as offline.

## [0.6.0] - 2026-11-27

In short, for 0.6: every computer and small device runs one `cbb` in Rust on the same core as
the phones' apps, with the Go helper beside it on computers; the group's signed records are
new (version 2, in one strict form of CBOR) and a phone can be the group's root; there are
apps for the iPhone, Android, Aurora OS and HarmonyOS, the Mac, and a tray app for Linux and
Windows; devices sync away from home through a hub, a forwarder or a blind relay; releases are
signed and `cbb update` installs them. As with 0.5, a device works in a group with devices of its own release: keep every device on
the same release ([versions and compatibility](docs/reference/compatibility.md)); a group made
with 0.5 is set up again once. The details follow.

### Added
- The README shows the project's OpenSSF Best Practices badge (passing).
- The two release roots pinned in `cbb`, the phone apps and `get.sh` carry both their
  halves, ES256 and SLH-DSA-SHA2-128s, so a release's `keys.json` is checked with both
  signatures of a root.
- The revocation mirror on cbb.tools runs from `site/deploy/cbb-attest.service` and its daily
  timer, with the status key's two halves as credentials, as the channel key's are.
- An admin phone makes an admin computer of the group a hub, and freezes a stolen one: the
  device page of the iPhone, Android, HarmonyOS and Aurora apps offers "Make it a hub" and
  "Freeze". ffi's manage action `hub` sends the computer a `hub` command with the project's
  forwarder or one named, as `cbb global hub -on` does on an admin computer
  ([core API](docs/core-api.md), [apps](docs/apps.md)).
- The Aurora and HarmonyOS apps' Home shows that the group removed this phone, with Leave, as
  the iPhone and Android apps do; the HarmonyOS app also shows the member's notices and that the
  main device changed, with "This wasn't me", and Aurora's "OK" on that card is kept by the
  member (`root_change_seen`), so it does not come back when the app starts again
  ([apps](docs/apps.md), "Notices").
- The Mac app's and the tray app's Settings, under the advanced ones, have the group's settings the phones have:
  "Copy lifetime" and "Secret lifetime" for an admin (`cbb ttl`) and "Admin keys" on the main
  device (`cbb keys`), which warns before keys in files. Moving the group to the computer
  lists who stays, each device ticked but the old main device, and takes the key from the
  sheet or from a YubiKey with its PIN (`cbb recovery -leave … -yubikey`).
- The Mac app and the tray app show the member's notices about the group under the alerts, as
  the phones do, with Hide where a notice may be hidden: `cbb status` carries them
  (`notices`), and the control socket's `dismiss` hides one without the administrator. Their
  start window has "Join with an invitation", which runs `cbb pair -invite - -app FILE` and
  shows this computer's key fingerprint while it waits; `cbb pair -invite` writes the
  fingerprint into the app's file with `-app` ([apps](docs/apps.md), [CLI](docs/reference/cli.md)).
- The platform parity table has a HarmonyOS column, lists the group's notices and cards where
  it listed the alerts card of 0.5, shows the phones' remote invitations and Aurora's relay,
  and lists the group management of the Mac and tray apps ([parity](docs/parity.md)).
- Small fixes from a review of the apps' screens: the HarmonyOS app shows "Show error details"
  only after seven taps on the version, as the other phones do; the "+" menu's item that opens
  the pairing window is "Add a device" (it said "Scan a code"); the Android TV's start screen
  says to type a pairing window's six digits, since nothing draws a code on the TV; and the
  setting of which keys may be admins is "Admin keys" in every phone app.
- The Aurora app has the blind relay page the other phones have (Settings, "Blind relay"):
  where the phone stands at the group's relay, and on the root the relay's address and key,
  set after what a relay learns, and "Renew the group's keys for sync away from home" while
  they are due or expired. Its device list now marks a muted device and names devices in the
  notices by their names, which it looked up under a wrong field.
- On the iPhone and iPad, "Move the group to this phone" shows why a step failed (a key that
  does not fit, a YubiKey refused) in its own sheet, and the iPad's sidebar offers it on a
  phone that is not the main device. The iPad and Android tablets show the last copy that came,
  with Copy, as the phones do.
- The apps' plan describes the phones' invitation screen as it is: it warns to join only an
  invitation one asked for, since an invitation of 0.6 names no group, hub or expiry before
  the phone joins ([apps](docs/apps.md)).
- Muting from a device's page is the same on the four phones, as on the iPhone: "Unmute" for a
  muted device, else "Mute" for a connected one, which asks how long (15 minutes, an hour,
  8 hours or until an admin unmutes it). The Aurora and HarmonyOS apps no longer show the mutes
  and Unmute at once.
- The apps' words follow a termbase, `apps/l10n/terms.json`, and `go run ./tools/strings -lint`
  checks them in CI: a translation names each concept the English names by the termbase's word,
  Vale's rules (the termbase's banned words, one-character ellipses, the language's quotes) pass
  on every language, and one English text has one translation ([apps](docs/apps.md), "Words in the apps").
- The Mac App Store build and offering the iPhone app in France are planned for 0.7 (roadmap 43).
- CodeQL's Kotlin analysis keeps Gradle and its dependencies in the Actions cache, as the Android
  jobs do, so Maven Central's limit (status 429) no longer stops it.
- The iPhone and iPad test of Home's cards about the group shows them with no device tiles under them (`-showcaseNoDevices`), since Xcode's audit counts the tiles' text running past the screen's edge as clipped; a unit test checks how a notice names a device.
- The away-from-home tests give their hubs UDP ports from below the systems' ephemeral ranges,
  so a tunnel's socket cannot take a stopped hub's port before the hub starts again.
- docs/format.md: the wire format of 0.6 byte by byte, written from the core's tables: the CBOR
  profile, keys, envelopes, every record, statement, command, grant, credential, message and copy,
  pairing, the key container, the ceilings and the registries. The code's "format section N"
  citations name its sections.
- ffi's group of 0.6 names its key level and how long a copy and a secret live (`key_level`,
  `ttl_ms`, `secret_ttl_ms`), and the manage action `ttl` sets them from a phone. All four
  phone apps show both to admins in Settings, "Copy lifetime" and "Secret lifetime", and Home's
  last received line goes when the copy's own lifetime runs out.
- The root's "Make it an admin" shows in all four phone apps for a device that offered the
  phone an admin key when it paired (the group view's `offers_admin`), and a secret leaves the
  phone's clipboard when the lifetime its sender stamped runs out.
- Right after a group is made the root phone offers where to save its recovery key: "Write on
  a sheet", which shows the sheet and prints it or saves it with the system's own tools, with
  the warning that a saved file is the group's key, and "Write to YubiKey", which waits for the
  key plugged in or held to the phone, then asks its PIN and writes it (no touch is needed to
  write; the key asks for one when it is used). Both are allowed, and
  leaving without either asks first.
- A phone in a group of 0.6 changes the group's root to itself with the recovery key, from
  the sheet's QR code or text or from the secret a YubiKey opens, after showing who stays
  (the manage actions `change_preview` and `change_root`, as `cbb recovery` on a computer);
  the root phone seals the sheet's secret onto a YubiKey through the core (`cbb_piv`'s
  `seal` and `open`, each naming the group). Restoring a group on a new phone that is in no group yet
  comes with 0.7. Every phone app has the screen ("Move the group to this phone"):
  the iPhone, Android and HarmonyOS apps take the sheet or a YubiKey over NFC and seal the
  sheet onto a YubiKey; the
  Aurora app takes the sheet or a YubiKey on USB-C. The iPhone and Android kits' own PIV code and their restore
  on the Start screen are gone: the core speaks PIV for them.
  `cbb_piv` also reaches a YubiKey plugged into the phone's USB-C port: with the transport
  `ccid_bulk` the app only moves the bytes of the key's CCID interface and the core frames
  each APDU (`member/src/piv/ccid.rs`). The Android and HarmonyOS apps take a YubiKey
  plugged into USB-C as well as one held to NFC, whichever comes first; the iPhone app takes
  one plugged in when iOS shows it through CryptoTokenKit, and otherwise stays with NFC. The
  Aurora app reaches a YubiKey plugged into USB-C through the system's pcscd, the core being its
  client (`cbb_piv`'s transport `pcsc`).
- A phone's member in a group of 0.6 answers the tiles to draw and the person's order of them
  (`view`, `arrange`, kept in `arrangement.json`, with why's reasons as the view's warnings),
  and the group's notices from its records, one of which the person may hide (`notices`,
  `dismiss`). It tells its app of each change of the records (event `state`), of each new
  notice (`notice`) and of a change of root (`root_changed`, again at each start until the
  app answers `root_change_seen`), so every phone shows that the main device changed.
  The kits' calls that nothing in 0.6 answers are gone: `served`, `caller`,
  `key_made` with the event `need_key`, `recovery_saved`, and the iPhone kit's member ports for
  a tunnel and a relay.
- A phone's member in a group of 0.6 registers for push as a computer's member takes it:
  it keeps the signed entry points, reads its face toward the push service from them
  (`push_face`), sends its registration, message `push`, to every member it connects to
  (`push`), and hands the app each `push-renew` (`push_renewals`). `member/tests/phone_push.rs`
  runs it end to end with the phone on Linux, two computers and the push service.
- A phone in a group of 0.6 sends the attestation of its own member key that its app made to
  each peer (`evidence` on the 0.6 member, message `evidence`, t 19), as a computer sends its
  TPM's, so a root records an Android phone's keys as proven again
  (`TestFFIPhoneOwnEvidence`).
- In a group of 0.6 the root phone can add a watch with the key the watch made and a member
  key nobody keeps (the manage action `add_watch`); the watch shows the group but
  signs nothing from the wrist, and the Apple Watch, Wear OS and HarmonyOS apps say that its
  emergency actions come with 0.7 instead of offering them.
- A phone that is the root of a group of 0.6 checks the Android phones' attestations in the
  core again and records what they show when its app hands it the root key, with the
  revocation list its app fetched (`attest_status`, `attest` and the manage action `attest`
  on the 0.6 member; docs/protocol.md, "Evidence on the records of 0.6").
- The phones' kits read the group as the 0.6 member gives it: its state, its notices, the
  "who stays" list before a change of root, and the events of a change of root and of a key
  the member asks for (`GroupState`, `Notice`, `ChangePreview` in both kits, checked against
  `testdata/interop/member-group.json`); "Why it does not sync" in every app says the reasons of
  the 0.6 records: two admins in conflict, two histories of the root, a recovery key used twice,
  a change of root arriving, a stuck checkpoint, a device that disagrees about the root, no
  secrets or nothing sent here, and a copy waiting for its sender.
- The iPhone and Android apps show the member's notices about the group on Home, move the
  group's main device to the phone with the recovery key and the "who stays" list the core
  writes, and show on every device that the main device changed, with "This wasn't me"
  ([phone apps](docs/apps.md), "Changing the main device"); the Aurora app shows the notices
  and the change too.
- A change of the main device in a group that already has 256 devices asks to leave one device
  out, since the new main device's own phone would be the 257th; before, it failed with a
  message about the writer's own records.
- A phone of 0.6 opens a home window (`cbb_window_new`, docs/core-api.md): it shows six digits
  and a QR code with its addresses, key hash, window ID and the digits; a device that proves the
  digits is admitted by its root or admin key under the core's admission rules and gets the
  Welcome, with nobody asked; three wrong codes close the window, one success closes it too
  (`ffi/src/window.rs`, `ffi/src/pair06.rs`).
- A computer of 0.6 tells each phone connected to it the other members it reaches, so a
  phone away from home shows the members behind its hub as online
  ([protocol](docs/protocol.md), section 4, "Reach").
- The iPhone and Android apps of 0.6 run sync away from home and the link to the group's
  relay through the Live member, with the same cards as before; the root phone sets the
  group's relay, which every device meets at, on HarmonyOS too; the root phone renews the group's server credentials with
  its root key when the app opens ([phone apps](docs/apps.md), "Screens").
- A new phone joins a group of 0.6 by a window's QR code, or by the six digits its person types
  (the window found by mDNS) (`cbb_joiner_new`): it dials the member whose key the code names,
  proves the digits, and the checked set is kept in the app's folder before the member hears it
  was (`ffi/src/joiner.rs`). The iPhone's and Android's
  kits open the window and join by it (`CorePairing.Window`, `CorePairing.Joiner`).
- A phone's member of 0.6 carries out the commands an admin sends it that the records let
  through, as the service does: mute, unmute and the sync mode, kept and sent in its next hello,
  with a `sync` event for the app; it follows the button's rule (`waiting`, `took`, `sends`).
- A phone of 0.6 offers its admin key when it joins (`cbb_joiner_new_admin`), for the root to
  make it an admin later; a root phone keeps the key a device offered through its window, lets a
  computer that can be a hub be one, mutes, unmutes, turns the sync of another device off and
  on and sends it pastes by command, and as the root sets the key level and makes admins
  (`cbb_member_manage`).
- A phone of 0.6 copies images and files to the group and fetches the group's (`copy_media`,
  `fetch`), on the service's media of 0.6.
- A phone makes a new group of 0.6 (`cbb_group_new` with the app's folder, `ffi/src/found.rs`):
  its root key signs its own record, the set is kept for the member, and the recovery sheet goes
  to the app once (`CorePairing.newGroup06` in both kits). The phone's member of 0.6 answers
  `group`, the state the apps show (the group, its root, the phone's place, the devices).
- The Android and iPhone apps pair on 0.6: "Add a device" makes a group of 0.6 on a phone without one
  (its recovery sheet shown once) and opens the pairing window with its QR code, announced by
  NSD or Bonjour; "Add a device" shows the window's six digits under the code;
  "Join a group" scans a window's code, or takes the six digits typed, finds the window by NSD or
  Bonjour and dials it; nobody is asked ([phone apps](docs/apps.md), "Screens"). The device list comes from the member.
- The Aurora and HarmonyOS apps pair on 0.6 too: "Create a group" makes a group of 0.6 and shows
  its recovery sheet once, "Add a device" opens the pairing window, which the core announces by
  mDNS, and "Join a group" takes the six digits the window shows and finds that window on the home
  network (or dials a window's code, pasted on Aurora, scanned on HarmonyOS); nobody is asked. The 0.6
  recovery sheet's answer carries its QR code's modules for the apps to draw.
- `release-sign -push ADDRESS=KEY.pem` lists the project's push service's key in `keys.json`
  (use `push`), as `-relay` and `-forwarder` list theirs: the members show the service a face
  only once a `keys.json` names it, since no pin of it is built in. Two such pins may stand
  under one name while the key changes.
- The member's push sender is tested end to end on the records of 0.6: members of a group, a
  push service with a fake platform, and a device that registers, goes away and gets one
  body for a copy and one for a removal, each opened under its registration.
- `cbb status -relay` prints the group as a blind relay of your own lists it, for
  `cbb relay -group`: its root key and the two halves of its recovery key in hex (public keys
  only); the status's `relay_group` carries the same line.
- The relay takes devices of 0.6 by their own protocol, `cbb-relay/3`, on the same port: a
  certificate of the server key alone, the format's messages and the period's server
  credentials only, so it sees no record and no device ID; `-group` names a group of 0.6 by its
  root and recovery keys. It speaks `cbb-relay/3` alone: the registration of 0.5
  (`cbb-relay/2`), with its JSON claim, member certificates and the records it kept, is gone,
  and so is the Go relay client (`internal/relay` keeps only the settings of a link); the
  nightly fuzz target `relay_wire` (`member/fuzz`) reads the relay's new messages in place of
  Go's `FuzzRelayWire`.
- A device's link to the relay (`member/src/relay.rs`, and the phones' `cbb_tunnel_relay`)
  registers by `cbb-relay/3` only, with its server key for the period and the period's server
  credentials (`faces::ForRelay` on a computer), a fresh WireGuard key each time; until the
  members' credential lists the device it waits and says why. `relay_start` no longer takes a
  member certificate, device ID, tunnel key or records, `relay_set_records` is gone, and
  `cbb_tunnel_relay_credentials` takes the period's server credentials of 0.6.
- A hub registers with its forwarder by `cbb-forward/3` only (`member/src/forward.rs`, and the
  phones' `cbb_tunnel_register`): a certificate of its server key for the forwarder's face, the
  face's hubs' credential alone and the format's messages (t 80 to 84), so the forwarder sees
  no record, no device ID and no period credential. A hub without such a credential does not
  dial and its status says it waits for it; a hub of a group of 0.5 stays so. The JSON claim,
  member certificates and records are gone, `hub_set_records` with them, and
  `cbb_tunnel_hub_credentials` takes the face's hubs' credential (an envelope).
- The forwarder (`cbb forward`) serves hubs of 0.6 alone, by `cbb-forward/3`: it takes the
  certificate of a hub's server key alone and its group's hubs' credential alone, checks it as
  before (live, listing the key, the first period key for the tag, no older version) and keeps
  nothing else of a group. Registering with member certificates, an admin's signature and the
  group's records is gone, with the records it kept in memory; `TestRegistrationKeepsNoRecords`
  and the tests of the credentials take the place of their tests. It reads the format with a
  package of its own, `internal/blind` (the CBOR profile, frames, ES256 envelopes and server
  credentials), held to the Rust core by `testdata/format`; the nightly run fuzzes it
  (`FuzzCredential`) and the registration (`FuzzRegister`). A hub refuses a `forward/seen` not
  in the address's one written form.
- The list of refused groups (`refused-groups` of `cbb forward` and `cbb relay`) names a
  period of 0.6 by its tag of 32 hex characters (`period TAG`).
- Draft format: field 15 of a `settings` record, the group's servers, is now at most 16
  `[kind, endpoint, pin]` (the pin of the server's TLS key in place of the key), each kind and
  endpoint once; a kind not known is kept and passed over. The user's own relay becomes this
  group setting, which the root signs. The core, gen.py's vectors (with refusals of a
  server twice, a key in place of a pin, a short pin, kind 0 and an empty endpoint) and the Go
  check agree; FROZEN (draft) is written again.
- In a group of 0.6, `cbb global relay` on the root signs the group's relay in its settings,
  in place of the relays named before (`default` leaves the project's alone), and every member
  shows the group's relays a face after the project's servers. A device that is not the root
  is refused; an admin asking the root, and meeting at the relay, are still moving to 0.6. A
  settings record the core API writes keeps the group's servers. `cbb global relay` takes
  several `address -key KEY`, up to 16, which only the root of a group of 0.6 takes.
- A member of 0.6 sends push: it keeps the phones' registrations (message `push`, in
  `push.cbor`, across a restart), asks a phone to register again when the service found its
  registration stale, forgets a removed or frozen device's, and wakes a phone that is not
  connected for a copy it made or, with the `hub` right, received, under the group's face
  toward the push service, the previous period's face kept until it expires for the
  registrations under it. A hub (else the root's or an admin's device) wakes the phones for a
  device that joined or was removed and a change of root, with the first 16 bytes of the
  record's ID as the event's ID, so that every sender gives the same.
- Sync away from home starts moving to 0.6, the device's side first: `cbb global`, `cbb
  global on` and `cbb global off` work in a group of 0.6. On each member connection with a
  device the records make a hub, a device where it is on sends `tunnel` with its own key toward
  that hub and the tag of the pre-shared key exported from that connection, and keeps the hub's
  offer that comes back in `result` (hub key, endpoints with each forwarder face's key, next
  key, obfuscation, VLESS) in `tunnel.json` with the keys it sent. Obfuscation without its key
  protects no headers, and the member takes every obfuscation the format takes (up to 128 junk
  packets of up to 1280 bytes, paddings up to 1280). The `result` with a hub's offer is numbered by
  `hubkey::offer_id`, a hash of the tag, never the tag itself. A member takes `tunnel` from any current member of the group, and the
  hubs' own message only from a device that may be a hub. Away from home the device dials the
  hubs it met through the tunnel, under its own key toward each hub, trying the pre-shared
  keys of its connections with it one at a time (the confirmed one first) over every way of
  the hub at once: its own key, each forwarder face's key, and its next key. A hub's tunnel
  holds several pre-shared keys of a client (up to 6) and answers a handshake under each, the
  client's data then showing which one fits. A hub of 0.6 keeps each client's key toward it
  and the pre-shared keys it confirmed (`held` in `tunnel.json`), answers with its offer, and
  serves its tunnel to them, keeping a client's tunnel up as its keys change; the key a
  handshake took is noted at both ends. `cbb global hub` works on a device the records make a
  hub, and the hub registers with its forwarder under the hubs' credential of the forwarder's
  face, taking the forwarder's VLESS settings into its offer. `cbb status` and `cbb global`
  on a group of 0.6 show sync away from home, and on a hub its forwarder: where it is, whether
  it registered there, and why not.
  An `away-off` command turns sync away from home off on a member of 0.6.
  The hubs of 0.6 serve in one order from the records (`State::hub_order` in the core), the
  root's hubs record in the user's order first; a hub stands by while a hub above it serves
  and says so in `hubs` (t 16), and serves again a minute after losing it. The hubs record
  keeps the user's order instead of sorting it.
  `cbb global hub -on DEVICE`, `cbb global hub off [-on DEVICE]` and `cbb global move DEVICE`
  work on 0.6 by a `hub` command; a hub that stops tells its clients connected that it moved,
  and they take the next hub in the order.
  `cbb global relay default` on the root of a group of 0.6 writes the project's relay into
  the group's settings, by name with its key's pin, and `cbb global relay off` removes every
  relay: a group meets at a relay only once the root chose one.
  A member of 0.6 with sync away from home on meets the group at the root's relay under the
  period's credentials of its face, and the relay joins it to the devices it reaches no other
  way; `cbb global` shows the relay.
  `cbb invite` works on a hub of a group of 0.6: the invitation (`cbb://join#...`) carries a
  guest path with the hub's key, its addresses and a one-time guest key, for a computer, or a
  phone with `-phone`. The guest reaches only the hub's guest address `fd00:cbc::1` inside
  the tunnel, where it pairs; the admin confirms the device by its name and key fingerprint
  before its record is written. `cbb pair -invite` joins by it, and the new member reaches the
  hub through the guest tunnel until the hub's offer comes, then with its own key.
  An admin that is not the hub makes the invitation through a hub of the group (`-hub`, or
  the first of the hub order connected): the hub lets the guest in and passes its pairing to
  the admin's window in `guest` messages.
- The phone apps join a group of 0.6 from afar by a remote invitation (`cbb://join#...`):
  the phone dials the hub through the invitation's guest tunnel, shows its fingerprint for the
  inviting admin to compare, and its member reaches the hub through that tunnel until the hub's
  offer comes. An admin phone of 0.6 invites a computer or a phone, on itself as the group's
  hub or through a hub, and admits by the core's rules once the person confirms the
  fingerprint; an admin phone serves as the group's hub with the same hub as the computers.
- A member of 0.6 keeps the group's server credentials (`member/src/faces.rs`): the root
  starts each period with a fresh tag and period key, every member signs its own server key
  for it, derived from a secret of its own, the root lists the hubs, admins and members, and
  members pass them on in message `member-credentials`.
- The core writes server credentials of 0.6 (`blind::credential::Credential::sign`), the
  inverse of their reader, checked against the format's vectors.
- The core's entry point works on the group of 0.6 (`set_` calls, docs/core-api.md "The group
  (records v3)"): the records v3 kept in one set file pinned to the device, read, added to and
  written, with the root's and admins' keys signing where the device keeps them, the change of
  root by the recovery sheet with the list of who stays, and where a peer's key stands.
- The core reads the member connection's own messages of 0.6 (`hello`, `ping`, `bye`, `have`,
  `release`, `entries`, `get`, `missing`, `reach`, `evidence`) and the new message `want`
  (t 30), by which a member asks a peer for the records and the list its set names and lacks.
- The core runs one pairing session of 0.6 at each end (`join::session`): the joiner's and the
  member's steps from message 64 to the Welcome and message 68, by an invitation (a QR code's,
  or a home window's six digits), for `member/` and the phones alike; `member/` runs it over the
  core's TLS of `cbb-pair/3` (`member/src/join.rs`), ready for the service's switch to 0.6.
- `member/` keeps its sealing keys of 0.6 by epoch in `epochs.json`, each sealed under the
  device's local key, holds the group's keys statements and passes them on in message `keys`,
  and seals, checks, opens and judges copies of 0.6 on the core (`member/src/sealed.rs`),
  ready for the service's switch to 0.6.
- `member/` sends and takes commands of 0.6 on the core (`member/src/commands.rs`), their orders
  sealed to the receiver, with every signer's counter kept across restarts in `commands.cbor`.
- `member/` has its member connection of 0.6 (`member/src/mesh.rs`): members over TLS by key
  exchange records, keys statements, copies, commands and their results, built beside the
  connection of 0.5 until the service switches to it. It carries copies with images or files
  too: the origin seals their bytes into a blob under the copy's blob key and serves it, and a
  reader fetches it a range at a time (`get`, chunk frames, `missing`), checks it whole and
  opens it. Its member port takes members (`cbb/4`, by their standing in the records) and
  devices that pair (`cbb-pair/3`, to the open pairing window) alike.
- The core seals and opens a copy's blob of 0.6 (`copies::seal_media`, `copies::blob`): the
  parts' bytes in segments of 64 KiB under the blob key, which comes from the copy key alone,
  their size and SHA-256 signed in the copy's header and checked whole before they open. Such
  a copy sealed again for a reader keeps its copy key, so that its blob still opens.
- `cbb new` makes a group on the records of 0.6 (`member/src/founding.rs`): the root key in
  the TPM or the Secure Enclave where it can be, a recovery key whose sheet `cbb new` shows
  once (four lines and a QR code) and nothing keeps, and this computer's record under the
  root. `cbb pair` on the root or an admin opens a pairing window on the member port, and
  `cbb pair -code [ADDRESS]` on a new computer joins it: no code is typed, both computers show
  one and the person types `yes` on each when they match.
- Why a device does not sync knows the group of 0.6 (`cbb_core::why::group_facts`): new
  reasons `recovery_fork`, `root_two_histories`, `admins_conflict`, `owner_disagrees` and
  `nothing_here` (stop), `no_secrets_here`, `change_arriving` and `checkpoint_stuck` (warn) and
  `copy_waits` (info); a record or setting this version cannot follow is `newer` at the level
  stop. `cbb status` says each. The reasons of 0.5's certificates and claims, `taken_over`,
  `cert_expired` and `cert_ending`, are gone.
- On the member connection of 0.6, a member that answers a peer's `have` sends its own `have`
  once for each hello of the peer's when the digests still differ, so that a record written
  while two members are connected reaches the other one, and of two connections that two
  members dial to each other at once both keep the one the lower device ID dialed.
- The service runs a device whose group is kept on the records of 0.6 (`group.cbor`) on the
  member of 0.6 (`member/src/service/on_live.rs`): the clipboard watchers, `cbb copy` and
  `cbb paste`, status, devices, the tiles, sync, muting this device, leaving, and removing,
  renaming, freezing and thawing a device, the hubs and the window for incoming copies. Every
  other operation answers that it is not on the records of 0.6 yet, with that as its cause
  in debug mode, until its part moves over. mDNS publishes the group tag of 0.6, the first
  8 bytes of the group ID.
- `cbb keys` sets the group's key level on the records of 0.6, on its root, whose own keys
  must meet it, and names the admins and hubs below it; status shows the level.
- `cbb admin` makes a computer an admin on the records of 0.6 with the admin key it offered,
  with its proof over the pairing session, when it paired with the root, which keeps the key
  by device (`offered.json`); the computer need not be connected, and one that another admin
  admitted is told to pair with the root first. A group whose root
  keeps its key in a file starts at the key level `files`; a member with the cap `hub` may be
  one of the main hubs: the root gives it the right when it admits it, or when it names it a
  hub after an admin admitted it. On a group of 0.6 a frozen admin computer is
  told so, the root's device is not renamed, removed or frozen by an admin, and freezing twice
  or thawing what is not frozen is an error, as before.
- A computer's pairing window of 0.6 announces `f`, the hex of its member key's hash, beside
  `p=1` by mDNS, as a phone's window does, so that a new device that browses for it dials the
  one window and checks its key (docs/protocol.md, section 3).
- On the records of 0.6 the service copies, fetches and pastes images and files
  (`cbb copy FILE`, a watcher's copied image, `cbb paste -o`, a copy from the group written to
  the watchers that take it, and remote paste of the group's copy), keeps and passes on the
  signed entry points and release (`entries`, `entries_get`, `release`, `release_held`,
  `release_get`, `release_file`), and starts with the cache of the copies' blobs empty, as
  the old member does. A member of 0.6 is no hub yet, so it wants no archives and has no way
  to update away from home.
- The service sends and carries out commands on the records of 0.6
  (`member/src/service/on_live/orders.rs`): muting another device and ending its mute, its
  sync, remote paste, quick actions, turning remote paste or the quick actions off there or on
  every device, and sync away from home off, signed by the root or an admin key; the receiver
  checks its user's switches as before and answers refused or failed with why.
- A phone's app runs the member of 0.6 when its data directory holds the group's `group.cbor`
  (`ffi/src/member/live.rs`): the member key signs through the app's callback, the clipboard,
  the devices, sync, the mute, why, and removing, renaming, freezing and thawing a device
  with the app's admin or root key. Every other operation answers that it is not on the
  records of 0.6 yet, with that as its cause in debug mode, until its part moves over.
- `member/` runs a member of 0.6 for the service (`member/src/live.rs`): the member connection
  and the clipboard state together, a copy from the group written when the rule says so.
  Discovery finds, dials and takes peers for it and for the member of 0.5 alike, through one
  trait (`discovery::Peers`).
- `member/` joins a group at home on the records of 0.6 (`member/src/joining.rs`): it dials a
  member's pairing window, and once both persons confirm the code keeps the set the Welcome
  brought before it says so.
- `member/` admits a device that pairs with it at home on the records of 0.6
  (`member/src/admitting.rs`): once both persons confirm the code, it writes the device's
  record with its root or admin key, keeps the device's first keys statement and sends the
  Welcome.
- `member/` shows the group's devices from the records of 0.6 and the hellos of the devices
  connected (`member/src/roster.rs`), which the member connection of 0.6 now keeps.
- `member/` reads and writes the orders of every command type of 0.6 (`member/src/orders.rs`),
  checked against the type's rows before they are sealed.
- `member/` writes the group's records of 0.6 as root or admin (`member/src/writers.rs`):
  removing, freezing, thawing and renaming a device, the window for incoming copies, the hubs
  and the settings, kept and passed on through the member connection of 0.6 (`Mesh::write`).
- `member/` keeps its clipboard state of 0.6 (`member/src/board.rs`): sync on or off, an
  admin's mute, its own copies going out once and the group's copies judged by the core's rule
  of incoming copies, standing where the clipboard engine of 0.5 stands until the switch.
- A model of the record rules of 0.6 in Quint, written from the rules rather than the code
  (`docs/model/records-v3.qnt`); its scenarios run on the core in
  `core/tests/records_model.rs`.
- A change of root in 0.6 counts only the last root ("the last root only"): after it, nothing an
  earlier root or its admins signed counts or takes room, and the new root carries the group
  over as its own records (every device but those the person leaves out, the settings, hubs,
  copies and freezes), with no list and no removal. Before signing, the app can show every
  device with what the change does to it, and a sleeper can take the change from a replaced
  root's new phone it does not know yet, which gives it nothing else.
- An admin keeps its rights across a change of root while asleep, once: its acknowledgement
  carries a spare admin key, which the new root names in its place with the same powers.
- A change of root can be written past one that is still arriving, when the person chooses not
  to sync first: the newer change applies by itself, and the one still arriving never counts.
- The 0.6 recovery sheet in the Rust core (`cbb_core::sheet`): the 32-byte recovery secret as
  4 lines of 16 characters with a check on each line and one on the whole sheet, so a typing
  mistake is told apart from a sheet of another group, and as a QR code with the Group ID;
  both carry a version, and a later one says the sheet needs a newer cbb.
- The 0.6 recovery secret on a YubiKey 5 (firmware 5.3 or later): sealed to a P-256 key the
  card makes in the first empty retired PIV slot from 95 down to 82, which needs the PIN and a
  touch for every use, and kept in that slot's certificate object, in a certificate whose name
  carries the group's tag (`cbb_core::sheet::yubikey`, the card's commands in `cbb`), so one
  card holds the recovery keys of several groups and the group's slot is found without the
  PIN. cbb never overwrites anything on the card: a slot that holds a key or a certificate is
  never touched, and every retired slot in use stops it before the first write. The card's
  management key is used as the card keeps it and never changed: a PIN-protected one quietly,
  the factory one as it is, any other typed. An empty slot's answer 6A88, which
  YubiKey firmware gives, reads as empty. `cbb recovery -yubikey` on a group of 0.6 opens it
  after the PIN and a touch, on the one card with cbb's recovery key (another card is never
  asked for the PIN), checks it against the group's recovery key and changes the root with
  it, as from the sheet.
- One table of the format's bounds (`cbb_core::bounds`, `testdata/format/bounds.json`): each
  limit with its value, whether a later version may change it, the widest case it allows and
  the rule that refuses one more. Tests keep it complete: every number of the format is in it,
  every bound is reached by a test and refused in the vectors, and the Go check reads the same
  table.
- docs/protocol.md describes the 0.6 wire: its registries carry the table of bounds, and a test
  checks the table and every bound the text names against the core's registry.
- Push to a phone whose app is closed, in the core's 0.6 format: a phone's registration with
  each member of each group (message `push`, a token of its platform's push service and a push
  key of its own per group), the body a member seals to it (one size per platform, a reduced
  copy whose origin the phone checks, or a hint that something waits; every sender of one
  body makes the same bytes, so the push service drops a repeat), the one send key a phone
  keeps per token and the slot it draws per group, whose signature the push service checks so
  that only the newest registration of each group gets through and a token's key is confirmed
  only by a challenge the platform carried to the phone, the message that asks a phone to
  register again (`push-renew`), and the messages between a member and the
  project's push service (`cbb-push/1`), which sees tokens, times and one size, never a group
  or content (`cbb_core::push`, vectors in `testdata/format/push.json`). The push service
  `cbb-push` (APNs, FCM's HTTP v1 and UnifiedPush, `packaging/linux/cbb-push.service`), the member's sender, and the
  phones' calls `push_key`, `push_limits`, `push_registration` and `push_open` (error code 18,
  `push`). The iPhone and iPad app registers for push (a switch in Settings, on by default)
  and opens each notification in an extension that holds what opens a body and a copy (the
  push keys, the send key, the sealing secrets of the epochs in the group's window) and nothing
  that signs a record; a copy's text shows with a Copy button, a secret never. It registers
  again only when what it says changed, names the group's face toward the push service in each
  registration, and turns push off in a group it leaves. The Android app does the same, its push vault sealed
  under an Android Keystore key: the full build through FCM (Firebase's identifiers given at
  build time), the F-Droid build through UnifiedPush. HarmonyOS and Aurora follow.
- `cbb-forward version` prints the forwarder's version, as `cbb-helper version` does.
- Every release file carries two signatures, ES256 and SLH-DSA-SHA2-128s (FIPS 205), and
  every program from 0.6 takes a file only with both, with no switch to turn either off
  (docs/protocol.md, section 16, "Two signatures"): a release stays trusted when a quantum
  computer breaks P-256. Files list their signatures (`sigs`) and `keys.json` names each
  half's algorithm (`alg`); unknown algorithms are passed over, so later versions can add
  one. Each key's post-quantum half sits beside its P-256 half, sealed with the maintainer's passphrase and then encrypted with `age` to the
  same YubiKey or Secure Enclave, or as an encrypted credential on cbb.tools
  (`release-sign pq-new`, and `pq-check` to prove a pair). A release cannot be made while a pinned root lacks a half: `release-sign
  publish` refuses and the release workflow checks the roots before it builds anything. The phone kits check
  release files through the Rust core (`release_check`, `release_check_status`,
  `release_check_entries`, and `release_named` for the version a channel file names), which
  pins the roots and takes each file's bytes as they were fetched: the kits read nothing of a
  release file. Every reader, `get.sh` and `get.ps1` among them, takes a file only as one
  envelope in the canonical form of signed bodies with exactly its members, so all of them take
  and refuse the same shapes; members keep and pass on the release and the entry points as the
  bytes that came, and the installers check every key of `keys.json`, whatever its use. `get.sh` checks the SLH-DSA
  signatures where OpenSSL 3.5 or later is installed and says which it checked; `get.ps1`
  checks ES256 and says so.
- The Rust core wipes the secrets it holds when it lets them go, prints none in `Debug` or
  an error, and compares every mark and confirmation tag in constant time; the C library
  wipes each answer as it is given back (docs/core-api.md, "Secrets"). Timing tests of the
  marks and the pairing confirmation run on demand.
- The CI measures what each part of the core costs in a small device's flash (`tools/size`,
  for the ESP32-C6's RISC-V): X.509 and P-256, JSON, the group's records, sealing, a copy,
  pairing, the member TLS and the core's whole entry point, each against today's baseline,
  failing when the whole grows more than 10% (docs/testing.md, "Firmware size").
- Sealing is checked against the vector of draft-ietf-hpke-pq-05 for X-Wing with
  HKDF-SHA256 and ChaCha20-Poly1305, in Go and the Rust core.
- The iPad has a Home of its own (docs/apps.md, "Big screens"): a sidebar with the group's
  line and its switches, the devices' sections (all, needs attention, each collection) and the
  settings' parts, the devices as tiles with the chosen one's card beside them, Command-1 to 9,
  the arrows and Escape, a tile's menu that pastes and mutes, and text, pictures or files
  dropped on a tile pasted on that device. A narrow window keeps the phone's page. The app is
  no longer offered on a Mac or a Vision Pro as an iPad app.
- Android tablets, foldables and wide windows get the iPad's Home: the sidebar (standing in
  landscape, sliding in from the edge in portrait) with the devices' sections and the parts of
  Settings, the tiles with the chosen device's details beside them, Ctrl+1 to 9, Ctrl+N,
  Ctrl+F, the arrows and Esc, a right click for a tile's menu (which now also pastes on the
  device and mutes it), and text, pictures or files dropped on a tile pasted there or beside
  the tiles sent to the group. It starts from 600 dp instead of 720. An Android device
  without its keys in secure hardware or without a strong fingerprint or face sensor says so
  before it makes a group, restores one or takes one handed over.
- The Aurora app on a tablet, or a phone turned on its side, shows the chosen device's card
  beside the tiles, and on the widest screens a sidebar with all devices, the ones that need
  attention, each collection and Settings. Making or restoring a group on Aurora says that
  its keys, behind the app's PIN and no fingerprint, guard the group less well than a phone's.
- HarmonyOS tablets and open foldables get the same Home: the sidebar (standing from 1040 vp,
  sliding in behind ☰ below) with the devices' sections and the parts of Settings, the
  chosen tile outlined beside its details, Ctrl+1 to 9, Ctrl+, Ctrl+N, the arrows and Esc, a
  right click for a tile's menu, and drops on a tile pasted there or beside the tiles sent to
  the group. A HarmonyOS device without a strong fingerprint or face sensor says so before it
  makes a group, restores one or takes one over.
- The app for HarmonyOS 5 and later (`apps/harmony`), in development: ArkTS around the same
  Rust core as the Aurora app, through a Node-API module (`libcbb_napi.so`), with the keys in
  HUKS and the admin key behind the user's face, fingerprint or PIN. It has the other phones'
  screens: a new group, joining by QR code or by an invitation, always as a member (the root makes a phone an
  admin later from its device page, with the admin key its hellos offer), restoring, Home
  with the tiles, the devices and the admin's actions, adding a device with Scan Kit,
  invitations, the recovery key and the takeover, the arrangement, the notifications, and
  why it does not sync; it sends with the system's Paste button and from the Share menu
  without opening (a share extension, as on the iPhone), pastes
  a text, pictures or files on another device as an admin, acts as a Bluetooth keyboard in
  the lab (HID over GATT), which also types an admin's remote paste, and the member runs on
  in the background as a continuous task (docs/apps.md, "HarmonyOS"). Its watch app
  (`apps/harmony/wearable`, HarmonyOS 5 watches) shows the devices, sync, Everywhere and
  the latest events through the phone over Wear Engine, and turns sync and Everywhere on or
  off (docs/apps.md, "HarmonyOS watches"); the root makes it an admin with a key in its HUKS,
  and it freezes, removes and turns things off from the wrist, signing on the watch each
  record or command it checked (manage `add_watch` and `watch_actions`,
  `cbb_member_manage_watch`, `ExternalKey::sign_data`; the core's `add_watch`,
  `watch_actions` and `Change::Freeze`). The phone can be the group's hub or meet the
  group at a blind relay, and the root phone signs the periods of the group's server keys
  and records what the Android phones' attestations show, with Google's revocation list
  (`cbb_core::attest`, Android Key Attestation in the core, checked against Go's vectors;
  the ops `attest_status`, `attest` and the manage action `attest`). It puts the recovery key
  on a YubiKey over NFC and restores the group with one, the core speaking PIV for it
  (`cbb_piv`, `cbb_member_manage_card`, and `cbb_restore`'s `card`), as for any app without
  a PIV of its own. Outside the app it has the home-screen widget "Sync clipboard", a
  shortcut on its icon, the intents SyncClipboard and ToggleSync, and Live View for adding a
  device and for sync away from home, as the iPhone's widget, App Intents and Live
  Activities. On a tablet or an open foldable its Home shows the devices on orbits, as
  tiles or a list, with a device's details beside them.
  `cbb_member_manage` signs a remote paste (`paste`, `paste_off`), `actions_off`,
  `away_off`, `action`, `freeze` and a period of the
  server keys (`period`) for the apps that sign through the core, and `cbb_member_servers`
  makes the phone member serve the group's servers itself (the ops `hub`, `hub_off`,
  `relay`, `servers`). The
  protocol names its system `harmonyos`, a phone's system like `ios`, `android`, `aurora`
  and `sailfish` (docs/protocol.md, section 6), and a bug report may name it as its app.
  `ffi/bind.sh harmony` builds the core for it with OpenHarmony's native SDK
  (`ffi/ohos-sdk.sh`); `apps/harmony/check.sh` compiles and lints its ArkTS with
  OpenHarmony's compiler, the abilities, intents and widgets as well as the pages; `tools/strings` writes its strings from `apps/l10n`,
  `tools/tokens` its colours and `tools/icon` its icons, the watch's too. CI's `HarmonyOS app` job builds and links the native module and
  runs the check.
- `tools/prcheck` and its workflow check every pull request's commits for authors,
  committers and co-authors outside a short list of known addresses, and its title and
  description, which become the squash commit's message, for links to assistant
  conversations and model names.
- The Aurora app asks for a PIN of its own before its root or admin key signs, since Aurora OS
  gives an app neither its authentication service nor the fingerprint. The key moves to a
  second token of the app in the TEE, whose PIN the user chooses (at least four digits) and
  the TEE checks; seven wrong PINs lock it for good. The member key stays where it was, so
  sync needs no PIN. Settings change the PIN.
- The Aurora app pastes on another device, as the iPhone and Android apps do: "Paste on it…" in
  an admin's menu on a device's page sends a text (or the clipboard's), pasted or typed, with
  Enter after it if asked, or a picture or files that the device pastes with its paste keys. It
  signs the paste command with the admin key in the core (`cbb_member_manage` action `paste`).
  The iPhone and Android apps paste on Aurora phones too, which type the text on their
  Bluetooth keyboard's device.
- Ten themes in every app, each a full set of tokens (faces, corners, lines, material, grid,
  colours for dark and light) from `apps/design/tokens.json`: Blueprint, the new default,
  Precise, Glass (the look until now), Soft, Swiss, Hardware, Art Deco, Liquid Glass,
  Terminal and Retro. They replace the ten accent colours; the default is one field of the
  tokens. A theme draws only the app's own surfaces, the system's controls stay the
  system's. The setting is `theme` (it was `color`), and the watches get the theme's name.
- Chalkboard, the website's look, is an eleventh theme and the default: chalk on slate over
  felt in the dark, graphite on pale slate over sand-coloured cloth in the light, with walnut
  lines. Blueprint stays one of the themes.
- A small mute button in the corner of every device tile on the iPhone, Android, Aurora, the
  Mac and the tray app: on the device's own tile it turns sync off or on, on another
  device's an admin mutes it for the group or unmutes it; a long press or a right click
  picks the time. The tile shows the new state at once and never leaves the list while
  the command goes out.
- The 0.6 format's vectors have a manifest (`testdata/format/FROZEN`) and CI's `format` job:
  every vector must match it, `gen.py` must write the same bytes and the Go reader must take
  them; once the format is declared frozen, a listed vector changes only in a commit that
  counts a format break, at most one before 1.0 (`tools/formatfreeze`).
- A generator of groups of records v3 from a fixed seed (`cbb_core::groupgen`, feature
  `testkit`): about 5, 100 and 1000 records, and a group at the format's ceilings (the set's
  4096 units filled, 256 devices, the root and the admins at their ceilings, two changes of root,
  checkpoints with gaps). `core/tests/ceilings.rs` measures the evaluation and a member's set
  on them, in time and in peak memory, against a budget.
- Time in tests: the core's rules of days walked with a moved clock (`core/src/longrules.rs`:
  the weekly key change with a sleeping device, a guarded leaf's 35 days, a clock set back, a
  change of root by the recovery key that waits for no clock), and the Rust service's running time moved by the tests as its wall
  clock already was (`CBB_TEST_AHEAD_FILE`'s second number, `testClock.run`); every read of
  the wall clock in the service goes through `uptime::wall_ms()`, which `tools/repocheck`
  enforces (docs/testing.md, "Time").
- Power loss in tests: a member's saved state cut at every byte of every save, through the
  flash store and in the service's state files, must come back whole and act on nothing
  twice (docs/testing.md, "Power loss"). The service removes the temporary files a write cut
  short left behind, once they are an hour old.
- A simulation of a whole group in one process (`core/src/sim`): 3 to 12 members on a network
  that drops, duplicates, reorders and splits, with crashes, moved clocks, changes of root, forks
  and members off for days, all from one seed; after the network goes quiet every member must
  hold the same records and show each copy once, and a removed member must open nothing sealed
  after its removal. A failure prints a one-line replay; the nightly run takes a thousand fresh
  seeds (docs/testing.md, "The simulation").
- Recovery drills that run by themselves (`tools/e2e/drills.sh`): the root lost and taken back
  with the recovery key, a new phone restoring the group, a device restored from yesterday's
  backup getting back in, a removed device restored from an older backup staying out.
- Soak stands (`tools/soak/soak.sh`): a small group runs for days, its members killed at random
  moments, a calm stand and one under load (bursts, texts at the limit, files, eight members)
  side by side, with one line a day of what arrived, how fast, and the members' memory and open
  files, and a pass or fail line at the end; seven days on a release candidate are a release
  condition (docs/testing.md, "Soak").
- A sheet of the dangerous screens (`CBB_DANGEROUS_SHEET`, docs/testing.md): every screen of the
  tray app and the Android app where a person decides something the group's safety depends on, in all eight
  languages, as one HTML file to read before a release.
- The apps are tested in all eight languages and for every reader (docs/testing.md, "The
  apps' languages, accessibility and screenshots"): the tray app, Android, the iPhone and the
  Mac in zh, en, es, ru, ar, sw, he and hi, Arabic and Hebrew from right to left; every text
  of every app translated with its placeholders; screen reader names, contrast, large text and
  the keyboard; screenshot regressions of the tray window and the Android screens. Go's
  coverage floor is 80%, with new tests of cbb-helper's keyboard and TV remote.
- The forwarder and the relay refuse the groups their operator lists after an abuse report:
  `refused-groups` next to the key (or `-refused FILE`), one group tag a line, read again
  within ten seconds of a change; a listed group is refused at registration and its devices
  already there are dropped, while every other group goes on. A broken list keeps the one
  before, and so does a file missing at one reading only. The terms of the public servers say
  so, in every language.
- The monitor watches the traffic of cbb.tools: `cbb-traffic.timer` on the server publishes
  the totals of the last 24 hours at `/status/traffic.json`, and the monitor fails past 1 TB
  or when the file stops changing (docs/relay-budget.md, "Money and traffic").
- "Why it does not sync" in the advanced settings of the iPhone, Android, Aurora, Mac and tray
  apps: one sentence on why this device does not sync and what to do, then the other reasons.
  The Rust core decides them (`cbb_core::why`, the core's call `why`, the phone member's `why`,
  `why` in a computer's status), the apps say them in eight languages, and `cbb status` prints
  the first that stops sync.
  The apps word them with the interface's names (base, connection server, backup server,
  owner, trusted device), and on a computer that has not met its group on this network the
  tray and Mac apps offer the button "This is my home network" instead of a command.
- A panic stops at the core's C functions: a call that breaks answers code 5 `panic` with
  what broke and where, and a panic in one of the phone's member threads becomes a `panic`
  event, on which the iPhone, Android and Aurora apps start the member again
  (docs/core-api.md, "Panics"). `cbb_test_panic` lets each wrapper's tests check it.
- Bug reports (docs/core-api.md, "Bug reports"): the core builds a short anonymous report of
  a break, filters out addresses, codes, keys, invitations, names and home folders, seals it
  to the robot's key and keeps the app's state: one report for each break and version, at
  most five waiting for seven days, "Always allow" offered after the second time, and the
  version that fixes a break (`bug_report`, `bug_allow`, `bug_sent`, `bug_pending`). Nothing
  is sent until the robot's key is in the build. `cbb-bug` takes the reports at
  bug.cbb.tools behind nginx (`packaging/linux/nginx-bug.conf`, `cbb-bug.service`), with a
  body limit of twice the largest report, checked by a test, and daily caps per break;
  `cbb-bug keygen` makes the robot's key and `cbb-bug read` opens the reports.
  The phones' apps ask after a member's panic; on a computer a panic of `cbb` leaves
  `panic.json` in the state folder, its status says `bug`, and the Mac and tray apps ask
  (`bug`, `bug_allow`, `bug_cancel`). In debug mode the apps show what broke and ask nothing.
- The installers and uninstallers (`get.sh`, `get.ps1`, Linux, rootless, macOS, FreeBSD,
  OpenWrt and Windows) speak the user's language: Arabic, Chinese, English, Hebrew, Hindi,
  Russian, Spanish or Swahili, from the system's locale (`LANGUAGE`, `LC_ALL`, `LC_MESSAGES`,
  `LANG`, a Mac's preferred languages, Windows' display language), or `CBB_LANG`. The
  release's `get.sh` and `get.ps1` carry their translations. The desktop entries have their
  comments in these languages too.
- Remote invitations on every device: any admin makes one, on the group's hub or through a
  hub it is connected to, which lets the guest in and passes the pairing to the admin's
  window (`guest` messages, docs/protocol.md, section 12, "Through the hub"). The invitation
  is a QR code first, with its text or file as the fallback: the iPhone, Android and Aurora
  apps show it from Send an invitation, and the Mac and tray apps through `cbb invite -app`,
  which they run as the administrator (`TestInviteApp`). A phone far from the group joins
  with Join with an invitation on its Start screen: it scans the QR code, or takes the text
  or the file, and the invitation waits to be joined or declined; joined, the phone shows the
  fingerprint the admin compares (`TestFFIJoinInvite`, `TestFFIInviteThroughHub`). An
  invitation carries the hub's way over VLESS with XHTTP (`x`), for a network that lets no
  UDP through. The hub keeps the guest for a day after it admitted the device, and the device
  keeps the invitation and offers its own tunnel key again until the hub answers, after a
  restart too, so a device that starts late or loses its network after the join still gets
  through.
- The Aurora app's root sets how long a claim to take the group over waits and which keys an
  admin may keep, hands the group to an admin (its claim then takes effect at once), and makes
  or removes the group's recovery key, whose sheet it shows once. The core builds and signs
  these records (`cbb_core::root`, `cbb_member_manage`'s `takeover_delay`, `key_level`,
  `hand_over`, `make_recovery` and `remove_recovery`, and the member's `root_view`).
- The Android app's root asks the core for these records too: the key level, the recovery key
  as a sheet and on a YubiKey (`recovery_for`) and its removal go through the kit's
  `CoreMember`, and the Kotlin kit no longer builds them itself. The iPhone app does the same through
  the Swift kit's `CoreMember`.
- A new Aurora phone restores the group from its recovery sheet: Start's "Restore with a recovery
  sheet" reads the sheet's QR code, finds a phone or a computer of the group on the network,
  checks the records it sends, and claims the group with the sheet's key for a new root key in
  the TEE; the phone becomes the root once the group's delay passes, unless the root cancels.
  The core does the restoring for any app whose keys it does not hold (`cbb_restore`,
  `cbb_member_manage`'s `recover_with_sheet`, `cbb_lite::restore`).
- Nightly fuzzing reaches the Rust service: the control socket's messages, which cbb-helper's
  channel uses too, and the ZX Spectrum Next's frames (`member/fuzz`), and the forwarder's
  VLESS and XHTTP answers in the core (`vless`); Miri checks the phones' C functions and
  AddressSanitizer the service's tests.
- Nightly mutation testing of the control socket's messages, the pairing window, the server
  credentials and the seals of the copies fails on a mutant the tests let live that
  `tools/mutants/missed.txt` does not name; new tests catch the ones that mattered.
- CI tests the promise that from 0.6 on a device of version N works in one group with N-1:
  `tools/e2e/previous.sh` downloads the previous release's `cbb` (0.6.0 or later, checked
  against its SHA256SUMS), and TestPreviousRelease joins it and this build to one group, syncs
  both ways, has it take a later device's record and its own removal. It skips until 0.6.0
  is out.
- The bench's fleet holds `cbb` to budgets on the small devices (E12): capped as a
  Raspberry Pi Zero and as a router, its memory at rest and after 200 copies, its CPU at rest,
  the time a copy takes to arrive and its peak stay under fixed limits, each also a metric for
  `-baseline`.
- A release carries its build provenance as `provenance.intoto.jsonl`, the same signed
  attestation GitHub keeps, for checking a release without GitHub's API; `release-sign`
  leaves it out of `release.json`, as it describes the files and no attestation covers it.
- CI checks the Android build's `gradle-wrapper.jar` against the checksums of Gradle's own
  releases (`gradle/actions/wrapper-validation`).
- The blind relay is in Rust: `cbb-relay` is built with `cbb` from `member/src/relayd`, with
  the Go relay's flags, key file, wire format and an open relay's budget with the same limits
  and caps, and runs as its own systemd service as before. The Go relay's tests that check it
  from outside run against it (`CBB_TEST_RUST_RELAY`), and those that look inside it are
  ported beside it.
- The bench's time-scaled build of the Rust `cbb` (`cargo build --release --bin cbb
  --features benchtime`, never released), as the Go one's: certificates, renewals, credential periods and
  the hub key's handover run 100000 times faster, and `CBB_TEST_CLOCK` moves the wall clock.
- The ZX Spectrum Next shows the group's latest image: `.cbb show` asks the lite member on the
  Pi (`cbb next image`), which fits the PNG or JPEG to Layer 2 in 320×256 with 256 colours or
  640×256 with 16, whichever shows it closer, with dithering from the Next's 512 colours; the
  Next shows it column by column as it arrives and gives the screen back on a key.
  `.cbb speed` (`cbb next speed`, `speed-in`) finds the fastest speed of the Pi's line that
  keeps 80K whole each way, from 2M down a step at a time. `.cbb install` and `update` go the
  same way: the site's files through the ESP from 460800, and the Pi's `cbb` from 921600, down
  to the first speed that brings them whole; the Next's UART divisor is rounded, not cut.
  The Next checks the files' SHA-256 in assembly, some five times faster than in C.
  `.cbb leave` gives the Pi's service a second to end first, calls the Pi's `cbb` by its
  path, and says when the Pi keeps its keys instead of saying it left.
  The install fetches the Pi's `cbb` gzipped (`cbb.gz`, under half the bytes), which the Pi
  unpacks, and asks the site for 56K at a time instead of 8K. `.cbb net on` no longer waits out a second
  of silence after each step.
  `.cbb show -tape` loads it as a real tape instead, from the Pi's sound through EAR, with
  the cassette's stripes on the border (some 8 minutes).
  While the network runs, the driver shows each new image of the group by itself over the
  program in front, which it freezes until a key and then gives its screen back.
- The iPhone and Android apps give a device two minutes to join instead of 30 seconds, so a
  slow one (the ZX Next, which gets the group's records through its ESP) confirms in time.
- Taking the group over is in the Rust core (`cbb_core::takeover`), each signature through the
  app's or the service's key: the claim from a lost root, as the admin the root handed the
  group to, or with the recovery key; where it stands; the new root's certificate and records
  once it took effect; and new admin CAs from the new root. The Rust `cbb` service takes the
  group over through it, `cbb_member_manage` offers it to the phones' apps, and the Aurora app
  takes a lost root's group over from the root's page, its admin key in the TEE becoming the
  new root (`TestFFIPhoneTakeover`).
- The tiles' order and collections are in the Rust core (`cbb_core::arrange`, checked against
  the same vectors as the tray app and the kits), and the Aurora app has them: a long press on
  a tile or a row moves it, puts it into a collection or a new one and takes it out, a drag
  carries a tile over the others, a
  collection's tile shows how many of its devices are online and opens its page, and the
  pull-down menu has New collection… and Back to the group's order.
- The Aurora app can be a Bluetooth keyboard: as the Linux computer, it registers the HID over
  GATT service with the phone's BlueZ, and types the clipboard into a TV, a tablet or a
  computer paired with it, in the device's layout (US or Russian) and at 10, 20 or 40
  characters a second. The reports come from the core's new `keyboard` call. It takes remote
  pastes too, typed there once the phone's user turned remote paste on (Aurora lets no app type
  into another); the phone's member checks and opens a command for the app with the new
  member call `check_command`.
- The Aurora app puts one received image in Pictures/CBB and one video in Videos/CBB, an album
  in the gallery; other files still go to Downloads/CBB.
- The Rust `cbb` takes the group commands of the command line, with the Go cbb's words and
  exit codes (2 for a wrong use): `new`, `remove`, `rename`, `takeover -delay`, `ttl`,
  `keys`, `global hubs`, `freeze`, `unfreeze`, `admin`, `resolve`, `handover`, `mute`,
  `unmute`, `config` and `network`; `TestRustCommandLine` runs them against Rust services.
  Its `cbb status` prints what the Go cbb's does, with the devices' table, and the Rust
  service tells when this device's certificate ends.
  In a group, its `cbb pair` opens a pairing window or, with `-qr`, admits the device that
  shows a code, and `cbb invite` writes a remote invitation and asks before it admits.
  `cbb copy FILE...` sends files and folders (or with `-type` one image or HTML), `cbb paste -o
  DIR` saves the clipboard's images or files, and `cbb paste -on DEVICE` pastes text, files or
  the group's current copy on another device, as the Go cbb's do.
  `cbb sync -on DEVICE`, `cbb action -on DEVICE NAME`, `cbb action off -on DEVICE|-all` and
  `cbb paste-receive off -on DEVICE|-all` act on other devices from an admin, and `cbb sync`
  says until when sync is off as the Go cbb does.
  `cbb keyboard` and `cbb remote` (the Bluetooth keyboard and a TV's remote) work from the
  Rust cbb too, and `cbb recovery` claims the group with the recovery key or its YubiKey.
  `cbb global` does all that the Go cbb's does: `hub` (with `-on`, `-forward-only`, `off`,
  `-keep`, `-away-on` and the hub's port in the firewall), `move`, `relay`, `allow`, `entries`,
  and it lets the service reach the group's servers through the system's limit (the systemd
  drop-in, the Windows Firewall rule); the Rust service's status names those servers.
  `cbb forward` and `cbb relay` run `cbb-forward` and `cbb-relay`, Go programs of their own
  beside `cbb`, in its place, so that their systemd units keep them apart from the service and
  from the keys of `cbb-helper`. An unknown command exits with 2, as in the Go cbb, `cbb help`
  lists the commands as the Go cbb's does, and `cbb install` runs the Windows installer beside it.
  `cbb mute` and `cbb unmute` go through the administrator's socket, as in the Go service, and
  a command that does not reach a device names why.
- The Go service's tests run on the Rust service (`CBB_TEST_RUST_SERVICE` names its
  binary): a Linux member with the default settings is then the Rust service, which finds
  the others by mDNS, beside Go services that answer by mDNS too. The Rust service now
  answers as Go's does where they differed: `cbb devices` lists what Go's lists (where
  each device keeps its keys, its system and version, its mode and mute, last seen, may
  be a hub); status names claims to take the group over and conflicts; a damaged
  identity.json keeps the service running without its group, saying so and taking only
  `cbb leave`; the root records what a computer's hello says (its system, its keys in
  hardware or a rootless install); an admin signs again what the root's resolve voided,
  from the log `signed.json` that Go keeps too; a copy over the limit says so in status;
  `cbb pair` with a code alone admits the computer that waits to join; a remote
  invitation joins through the service; the root leaves only alone; a joiner waits 2 s
  for a second pairing window, as Go's. A takeover finishes as soon as its claim takes
  effect, the old root presents its earlier certificate until the members follow, learns
  of the takeover over a connection that carries records only, keeps its root key and
  undoes the takeover by removing the admin; a hub fetches the group's current copy for
  the devices away from home even with sync off, serves through its tunnel only what is
  within its limit away from home, and a fetch that no peer gives is tried again; the
  copies' cache starts empty, as Go's. A
  client tries a hub's current and next key at once; a restarted tunnel link starts at a
  random port, not one the hub still holds; `cbb devices` marks the hubs; a device that
  joined by address dials it again until it finds a hub; after a thaw, or a record that
  may change the root, the members not connected are dialed at once, and a full member
  dials one with a lower device ID that has not dialed it for 30 s, as Go's; when two
  members dial each other at once, both keep the connection the lower device ID dialed; a
  hub that moves to another device offers itself to no member meanwhile; a member whose
  mDNS name got a conflict suffix is still found; `cbb global hub` serves at once on a hub
  with no hub above it; a client keeps its link to a hub whose new offer only adds the
  hub's next key; an admin CA goes again on a member's next connection; a device spaces the
  changes of its mDNS registration, so a pairing window closed and opened again for the
  next device does not rename it.
- The Docker e2e (tools/e2e/e2e.sh) runs the Rust service too, with cbb-helper beside it
  and the Go cbb's commands against its socket, in CI's e2e job: the Rust service
  answers status in no group, and joins with a code (`join`: the member whose pairing
  window is announced by mDNS, or the address given, or it listens, announced, for a
  computer that types the code it shows). CI's upgrade job moves three members of a
  group from the Go service to the Rust one, one at a time on the same state, and they
  keep their group and keep syncing (tools/e2e/upgrade.sh with the Go cbb's commands).
- The release archives carry `cbb-helper` beside `cbb`, and the installers (Linux, rootless,
  macOS, FreeBSD, Windows, Homebrew) install it there, owned by root where `cbb` is, and
  remove it again; CI checks that each archive and installer has it. OpenWrt and the
  container image go without it. The release builds it with the release's version (a
  release `cbb` takes only a helper of its own release) and the Rust core, signs it with
  Authenticode on Windows and with the Developer ID on macOS (identifier
  `tools.cbb.helper`), notarizes it, puts it universal in the `.pkg`, and the Go bill of
  materials lists its modules.
- A new device shows a code, and a computer of the group types it: a device that listens to
  join announces itself by mDNS (TXT `j=1` and its fingerprint, docs/protocol.md sections 3
  and 6), and `cbb pair -qr` takes the six digits as well as the QR code's text, finds the
  device that waits and admits it (`TestJoinByShownCode`). The lite member, the iPhone, the
  Android phone and the Aurora phone announce themselves the same way while they wait, and
  the phones show the six digits under their QR code (`cbb_join_announce` for Aurora).
- Remote paste carries images and files (docs/design.md, "Remote paste"): `cbb paste -on
  DEVICE FILE...` (`-image` for one PNG, JPEG or GIF as an image, `-copy` for the group's current
  copy) copies them to the group and signs a `paste` command of kind `media` that names the
  copy. The receiver fetches it, its desktop connector writes it into the clipboard (an image,
  or files as a file manager copies them) and presses the paste keys, on X11, Wayland, GNOME
  and KDE (the portal or the uinput helper) and Windows, so a chat such as Telegram gets the
  picture; tmux and text consoles refuse it. The Go and the Rust member take it, and only a
  copy sealed to the sender too (docs/protocol.md, section 15). The Mac app pastes it with
  Cmd+V, the Android app takes an image through its accessibility service, and both phones'
  "Paste on…" send a picture or files.
- GIF images, animated ones too, are carried as `image/gif`: the clipboards of Linux,
  Windows (the registered `GIF` format), the Mac (`com.compuserve.gif`) and the phones read
  and write them as they are, and a receiver offers the first frame as PNG next to it for
  the programs that take no GIF.
- `cbb-helper`, the Go helper of the Rust program `cbb` (docs/design.md, "The service and its
  helper"): `cbb` starts it as its child, talks to it only over the pipes it inherits, logs
  its hello and starts it again when it stops. It starts only a helper that no other user
  can change, of its own release, with only the environment it needs. On a Mac the Rust
  `cbb` keeps its keys in the Secure Enclave itself, without the helper. It does nothing else yet; the steps that make
  the Rust `cbb` every computer's service hand it what needs Go.
- The Rust `cbb` keeps its device key in the TPM, or a Mac's Secure Enclave, through
  `cbb-helper`, as the Go member does: `cbb pair` makes it there, `identity.json` keeps the
  hardware's blob, and every signature goes through the helper (`TestAloneTPM`, on swtpm).
  The Rust `cbb` signs with a key on a YubiKey itself after its PIN, and the helper seals
  secrets (`seal`, `unseal`): the Rust `cbb` keeps `seal.json` and `tunnel.json` sealed by
  the hardware, and reads and writes a Go hub's `tunnel.json` as Go does
  (`testdata/interop/tunnel-state.json`).
- The Rust `cbb` service makes a group and is its root (`cbb new`), as the Go service does:
  it admits a computer by the QR code that computer shows (`cbb pair -qr`), and removes,
  renames, freezes and unfreezes devices, makes a computer an admin, sets the key level and
  voids two histories (`cbb remove`, `rename`, `freeze`, `unfreeze`, `admin`, `keys`,
  `resolve`), each through the unchanged Go command line (`TestAloneRoot`). It presents itself
  as a full member when its device record says so. A member the records remove or freeze
  now gets those records before its connection closes. `cbb pair` on it opens a pairing
  window with a code, which a computer joins as it joins a Go root (`TestAloneRootWindow`). It
  also sets the takeover delay and how long a copy lives, hands the group to
  an admin, and mutes and unmutes a device (`cbb takeover -delay`, `ttl`, `handover`,
  `mute -on`, `unmute -on`). With the capability `admin` (`-caps`, on by default), it is a
  computer's service in a Go computer's group: it offers an admin key, becomes an admin when
  the root makes it one, and takes the group over from a lost root with `cbb takeover`,
  becoming the root once the claim takes effect and giving the other admins admin CAs from
  the new root (`TestAloneTakeover`). Any of its members
  claims the group with the recovery key (`cbb recovery`, the sheet's text or QR code, or
  `-yubikey` with the key on a YubiKey through cbb-helper) when the root is lost
  (`TestAloneRecovery`). An admin Rust service is the group's hub (`cbb global hub`, with
  the addresses away from home and `-port`): it admits each member's tunnel key from its
  hello, offers itself to them, serves the WireGuard tunnel (AmneziaWG when obfuscated) on
  its UDP port, and takes the members' connections through it as Go's hub does; `cbb global
  hub off` moves its clients to the next hub and retires it (`TestAloneHub`). With other
  hubs it shares its clients and offer, takes theirs, waits as the client of a hub above it
  that serves, serves when that hub is gone and gives way when it is back
  (`TestAloneHubs`, beside a Go hub). It moves the hub to another computer, makes one a hub
  and stops one with signed hub commands (`cbb global move`, `hub -on`, `hub off -on`), and
  carries out the same commands from a Go admin or a phone (`TestAloneHubCommands`). A Rust
  hub registers with its forwarder (`-forwarder`, `-forwarder-key`, or `default` for the
  project's) and its clients reach it through it (`TestAloneHubForwarder`), over VLESS with
  XHTTP too (`-vless`, `TestAloneHubVLESS`). It also signs the
  table of main hubs (`cbb global hubs`) and turns sync away from home off on another device
  (`cbb global off -on`), and makes a computer a hub that only passes copies on
  (`hub -on DEVICE -forward-only`), which a Rust member can be too (`TestAloneForwardOnly`).
  It keeps the known networks as Go does (`networks.json`, `cbb network`, the interfaces it
  keeps quiet on in `cbb status`), publishing itself and taking connections on the member
  port only there (`TestAloneNetwork`). It keeps the group's server credentials as Go does
  (`credentials.json`, `server-keys.json`): it takes and passes on those its peers send,
  signs its server key for each period, and as the root starts the periods and signs the
  hubs' and the members' credentials. It meets the group at a blind relay (`cbb global
  relay`, with the relay's key or `default` for the project's), registering there with those
  credentials once they list it, and syncs through it with the members it reaches no other
  way (`TestAloneRelay`, and `TestAloneRelayRoot` as the group's root). It follows the
  project's relay as Go does: it takes the signed lists from its peers and its control socket, fetches
  newer ones through the relay's address when the relay refuses it, and moves to the next
  address the lists or DNS give when the relay is gone (`TestAloneRelayProject`). A Rust hub
  registers with its forwarder with the group's hubs' credential, and serves its clients
  with a new key in each period of the credentials (`TestAloneHubCredential`). A Rust hub
  makes remote invitations (`invite`, with the admin's confirmation of each device that uses
  one, `TestAloneInvite`), and the Rust member joins with one (`cbb pair -invite`), offering
  its own tunnel key through the guest tunnel once it joined (`TestAloneJoinInvite`). An admin
  Rust service pastes on another device, runs its quick actions and turns either off there,
  one device or all (`cbb paste -on`, `cbb action NAME -on`, `cbb action off -on`/`-all`,
  `cbb paste-receive off -on`/`-all`, `TestAloneAdminCommands`). The Rust service has every
  preset the Go service has (lock, sleep, shutdown and the keyboard's layout too) and its
  user's own actions (`cbb action add`, `remove`), which CBB's agent runs in the user's
  session, as it runs the presets on a Mac and Windows (`TestAloneOwnActions`); the uinput
  helper presses a remote paste's keys for it with a one-time grant (`TestAloneKeysGrant`).
  The Rust service is a Bluetooth keyboard and a TV's remote through cbb-helper, which runs
  the Go service's code for both (`internal/peripheral`): `cbb keyboard`, `cbb remote`, their
  status, the remote pastes the user sends there, and the quick action `keyboard-layout`
  (`TestAlonePeripherals`). The Rust service passes the group's signed release on as the Go
  service does: it keeps the newest that checks out, names it in its hello, sends it to the
  computers that hold an older one, shows it in status, and serves the archives that cbb
  update installed to its peers (`release`, `release-held`, `release-file`, `release-get`,
  `release-want`, `TestAloneRelease`, `TestAloneReleaseArchives`). The Rust `cbb update` hands
  the service the release and the archive it installed, downloads on a hub the archives the
  members update from, and installs from the group when no update server answers.
  The Rust service builds for Windows: its control sockets are AF_UNIX sockets there too, in
  a folder whose access list lets in the system, administrators, the user who started it and
  the group `cbb`, and it tells a client's user and session by the socket's peer, as the Go
  service does; CI checks it for Windows, macOS and FreeBSD. Under Windows' service manager
  the Rust service reports itself running, stops on a stop request or at shutdown, ends with
  an error of its own when it fails so that its recovery actions start it again, and logs to
  `ProgramData\cbb\logs\service.log`; started by launchd on a Mac, to
  `/Library/Logs/cbb/service.log`; both move to `.1` past 1 MiB, as the Go service's logs.
  The Rust `cbb agent` links the session's clipboard with the service through cbb-helper,
  which runs the Go agent's code (`internal/agent`: Wayland and X11, the Mac's and Windows'
  pasteboard, Windows' remote paste target, the session's quick actions) and ends with it
  (`TestAloneAgent`).
  `cbb service` in Rust takes `-state` and `-socket` after the command too, as launchd's plist,
  FreeBSD's rc script and OpenWrt's init script pass them, and `-user`: started as root, it
  opens the mDNS sockets and then runs as that user, as the Go service does for FreeBSD
  (`TestAloneServiceFlags`).
- A request to the Rust service while it is still starting waits for it rather than hearing
  that the device is in no group.
- A request that comes while the Rust service is still reading its group's files hears that
  they do not open as soon as that is known, rather than that the device is still starting
  (`TestBrokenGroupFiles`).
- A starting hub keeps the requests for its offer that come before it serves and answers
  them once it does, so its first clients take the offer with the keys for the forwarder's
  period (`TestHubKeyRotation`).
- A hub notes where in its tunnel a connection to its own ports comes from before it makes
  the connection, not after: a guest's connection through an invitation's tunnel could be
  taken first and was then closed, so joining by an invitation through a slow hub, such as a
  phone, could fail with "the handshake with the member failed". The relay closes a
  connection to its tunnel port that the hub did not make at once, with no wait.
- Sync away from home no longer keeps showing that the hub does not answer through the
  tunnel once the hub is connected by another way.
- The Rust member no longer can deadlock when a renewed certificate and new records come at
  once (seen in `TestAloneTakeover`).
- A pairing window closed while it sent its Welcome now ends when that attempt ends, also when
  the attempt fails, in Go and in Rust; an invitation cancelled at that moment no longer
  crashes the Go service.
- The Rust `cbb` service takes images and files as the Go service does: `cbb copy FILE`, a
  desktop agent's copied image, `cbb paste -o` and the agent's fetch (`copy-media`,
  `copied-media`, `paste-media`), and `cbb config max-copy` and `max-copy-away`. It keeps and
  serves the content of media copies, and gives a watcher that takes them the copy whole; the
  Go command line and agent work against it unchanged (`TestAloneClients`).
- The lite member speaks AmneziaWG to a hub that hides its tunnel (member/src/awg.rs, around
  GotaTun's WireGuard): it keeps the group's settings from the hub's offer and syncs away from
  home through the obfuscated hub instead of staying at home (`TestAloneMemberAwayObfuscated`
  against the Go hub's amneziawg-go).
- The lite member reaches a hub over VLESS with XHTTP (member/src/vless.rs, cbb_core::vless):
  HTTPS to the forwarder's site, its certificate checked against the system's CA certificates
  or `SSL_CERT_FILE` (RSA and P-384 added to the core's TLS provider for that), HTTP/1.1
  packet-up requests, its UDP addresses tried first only with AmneziaWG
  (`TestAloneMemberAwayXHTTP` against the Go forwarder behind a web server).
- The phones' tunnel in Rust (ffi/, `cbb_tunnel`, feature `tunnel`): the lite member's
  WireGuard with AmneziaWG and VLESS with XHTTP behind a loopback port, for the iPhone and
  Android apps (`TestRustPhoneTunnel` against the Go hub); the phone
  as the group's hub (`hub_start`, `TestRustPhoneHub` with Go clients, which reach only the
  app's member listener: `TestRustPhoneHubReachesOnlyTheMemberListener`), its remote invitations
  with a guest tunnel to the pairing window (`hub_invite`, `TestRustPhoneHubInvite`), and its
  registration with the forwarder, signed by the app's member key (`cbb_tunnel_register`,
  `TestRustPhoneHubForwarder` against the Go forwarder), inside VLESS with XHTTP when the
  forwarder's TCP port does not answer, through the way its last answer gave, then the
  project's ways in (`hub_set_project_ways`, `TestRustPhoneHubOverXHTTP`), and its link to the blind relay
  (`cbb_tunnel_relay`, `TestRustPhoneRelay` against the Go relay and Go members), with the
  group's server credentials in place of the member certificate once the period lists the
  phone (`cbb_tunnel_relay_credentials`, `TestRustPhoneRelayCredentials`). Both apps run it
  through their kits (`RustTunnels`, `RustHubTunnels` and `RustRelayLinks` in Swift,
  `RustTunnel` in Kotlin), with `set_endpoint`, `new_obfuscation` and `new_vless_id`; it is
  built into the core's library, so neither app's build needs Go any more.
- CI's job "go test with the Rust core" runs the whole Go suite as the release builds are
  made, with the core as WebAssembly (`-tags cbbwasm`), so that what ships is what is tested.
- The phones' member in the Rust core, for the iPhone and Android apps to move onto from
  their own Swift and Kotlin nodes, as the Aurora app runs it (docs/core-api.md, "The
  member"): `cbb_member_call` in `ffi/` takes addresses the app finds itself (Bonjour,
  NSD, the tunnel's loopback port), listens as the group's hub while the app is in the front,
  pauses in the background, sends images and files and fetches and opens them, sends the
  commands, records, certificates, admin CAs, tunnel offers, hub shares and credentials an
  admin's app signed, passes commands on to the devices behind it, and shows each peer as its
  hello presents it; the button's rule is the core's too. `cbb_member_copy` and
  `cbb_member_peers` gave way to it, and the Aurora app calls it.
- The member's events and calls for what the phones' apps answer themselves: an event for
  each peer whose hello it took, with the certificate chain the handshake checked (to renew
  it, send it its admin CA, answer its tunnel key as the hub), one for the tunnel offers of
  the root and the admins, and one for each command for the phone itself other than `mute`
  and `unmute`, which the member carries out, that the app answers with `answer` within ten
  seconds; `tunnel_key`, `evidence`, `disconnect` and
  `served` (how far the peers read a copy's images or files). A hub command's result keeps
  the new hub's offer through a phone that passes it back, and a phone sends a command for a
  device it is not connected to through an admin phone that is, as the hub. A phone's member
  port is of a kind: on the home network every address, for the hub's tunnel and a blind
  relay's calls the loopback address only, and a relay's call is served only when the app
  names its caller (the `caller` event and op) and its certificate names that device. The
  credentials and a hub's share go to one peer when the app says so (`to`, `except`); a
  command a phone passes on goes out once until it expires; a phone takes tunnel offers and
  hub shares only from a device that may be a hub, by its chain.
- The bench's fleet checks the copies sealed end to end: through a hub that only passes them
  on, text and a 20 MB file arrive both ways and neither its memory nor its disk ever holds them in
  the clear (S25), a paste command passes through it sealed (S26), making and stopping such a
  hub (W43), and a device that joins never reads the copy made before it (Y36); the forge
  looks for a text in a service's memory (`forge memscan`).
- The bench's fleet checks muting: `cbb mute` and `cbb unmute` on the device, across a restart
  and with `-for` (M8), an admin's `cbb mute -on` against the device's own user, a second
  admin and its time, a device that cannot be reached and two admins one after the other
  (M9), and `cbb ttl` with its bounds and rights, and a device cut off that writes a late
  secret only while it lives (M10).
- The bench's fleet checks that the ways out carry only cbb: a hostile client with a member's
  keys reaches neither the internet nor the hub's home network nor its loopback, directly or
  through the forwarder (W44), and a hub that has only HTTPS registers inside VLESS (W45).
  The VLESS case (W34) brings its client home for the hub's new offer, as AmneziaWG, which
  VLESS turns on, needs.
- The bench's time suite checks a forwarder whose VLESS runs over XHTTP behind its site's web
  server (W46) and `cbb update` asking the mirror on its server only inside VLESS (W47); in
  the time-scaled build alone the clients of XHTTP trust the CA in `CBB_TEST_XHTTP_CA`. The
  fleet checks the project's relay followed from the signed lists, through a new key and a
  move (W48), and the phone suite a computer the phone made an admin admitting a computer,
  the hub marked in the phone's list and a computer behind it online.
- The bench repeats a suite and keeps a run's numbers: `-repeat N` runs the fleet, time or
  phone suite N times and lists in `flaky.txt` the cases that both passed and failed, each
  still a failure of the run; the load cases (E1, E2, E4, E10) record their times and memory
  in `metrics.json`, and `-baseline FILE` fails a run whose number is worse than an earlier
  run's by more than `-baseline-slack` (a quarter) and its unit's noise. docs/testing.md
  keeps the tests known to fail now and then, with their rate and state. The catalogue has
  cases for capabilities (D18), a code shown by the joining device (G44), GIF images (O16),
  the phones' gallery (O17), remote paste of images and files (T21), the ZX Next's image
  (H16), the two buttons (A18), the Aurora app's later pages (A19), the eight languages, and
  the upgrade from 0.5, whose group is set up again (I26), apart from the upgrades from 0.6
  on, which keep it (I6, I7).
- `testbench coverage` counts apart the cases the harness runs in full, where its suites
  cover every kind of place the case names, and lists the others with what they lack.
- Muting a device (design.md, "Muting a device"): `cbb mute [-for DURATION]` keeps the
  group's copies out of this device for a while, its own still going out, and an admin's
  `cbb mute -on DEVICE` keeps a device's copies from the whole group, with the signed
  commands `mute` and `unmute` (docs/protocol.md, section 15) that computers and lite members
  take; any admin ends it, the last command counts, and the hello says a device is muted so
  the devices list shows it. Admin records may now name the commands `mute` and `unmute`; an
  admin made earlier signs them once the root signs its record again.
- The Mac and tray apps' quick switch beside "Fetch": a click keeps the group's copies out of
  this computer or takes them again, its menu (holding it in the tray app) for a time; on an
  admin a device's page mutes it for the group or unmutes it, and a muted device says so.
- The same switch under the iPhone and Android apps' button: a tap keeps the group's copies
  out of the phone or takes them again, a long press for a time; on an admin phone a device's
  page mutes it for the group or unmutes it. The phones take `mute` and `unmute` commands, and
  the phone kits sign them and read the hello's mute.
- The same switch at the top of the Aurora app's main page, with a long press for a time; the
  app takes an admin's `mute` and `unmute` (ffi's `pause_receiving` and `muted` operations
  and the `mute` event) and says when an admin muted the phone.
- The Aurora app's chosen language now also sets numbers and dates, Arabic and Hebrew lay its
  pages out from the right, and two messages missing from its translations are translated.
- The Aurora app shows the group's devices as tiles or as a list (its pull-down menu switches
  them), each with a live dot, its system and its mark (this phone, root, admin, frozen), and a
  tap opens the device's page. Its new Settings page picks the language for the next start,
  holds what the main page showed about the app, the key and the group, and seven taps on the
  version show the switch for error details. ffi's `cbb_member_devices` lists the devices.
- The Rust core admits devices as the phone kits and Go do: `cbb_core::issue` makes member
  certificates, admin CAs and a group's root with a key it never holds, `cbb_core::admit` is
  the admitting side of pairing (dialing a joiner that shows its QR code, confirming the code
  first, the Welcome and the device record), and ffi's `cbb_admit_*` hand it to the Aurora
  app; `TestFFIJoinerAdmin` has an admin phone admit a Go computer.
- An admin Aurora phone adds a device to the group: "Add a device" in the pull-down menu opens
  the camera, which reads the code the device shows when it joins (ffi's `cbb_qr_read`),
  or takes the code's pasted text, and the phone dials the device and admits it.
- The Aurora app's cover shows whether the phone takes copies, the devices it reaches and the
  last copy, and sends the clipboard or pauses from its actions; the app notifies of the
  group's events as the other phones do, each kind with a switch in Settings, and takes a
  text shared to it from the system's share menu as the phone's copy.
- The Aurora app makes a group of its own ("Make a group" in the pull-down menu): the phone
  becomes the group's root, its root key in the TEE, adds devices as the root and makes a phone
  that joins as an admin one; the Rust core makes the group (`cbb_group_new`).
- An admin Aurora phone acts on a device from its page: removes it, renames it, unfreezes a
  frozen admin, mutes it for an hour or until unmuted and unmutes it, and as the root makes a
  computer an admin, each confirmed first; the Rust core signs the record or the command with
  the admin key (`cbb_member_manage`). An admin Aurora phone also renews the member
  certificates that are due, the connected devices' and its own.
- The Aurora app shows the group's alerts card on its main page, as the other phones do (what
  the group's records stop and why), and on the group's root offers the decision, confirmed
  first: void both histories, cancel a claim or remove one of two admins; the Rust core gives
  the alerts (the member's `alerts` op) and signs the decision.
- The Aurora app follows the one button's rule (a Sync button on its main page, its menu and
  its cover): a copy from another device that waits comes to the phone, otherwise what the
  phone copied goes to the group, by the core's rule. It sends and takes images and files: the
  clipboard's image, images and files shared to it from the system's share menu, and what
  other devices share, saved in Downloads/CBB (one image into the clipboard too).
- The Aurora app syncs away from home as the other phones do (a switch in Settings, off until
  turned on): its hellos offer the group's hubs a tunnel key, it keeps their offers, and when
  no hub is at home it reaches the first that answers through the hub's WireGuard, AmneziaWG
  or VLESS tunnel, the lite member's in the Rust core (the member's `away` and `away_status`
  ops); `TestFFIPhoneAway` syncs it with a Go hub through the tunnel.
- The group sets how long a copy and a secret live, in a signed `copies` record that the root
  or any admin signs: a copy 5 minutes by default, from a minute to an hour, and a secret a
  minute by default, from 5 seconds to a minute (`cbb ttl`, Settings on the phones;
  docs/protocol.md, section 10, "The copies setting"); `cbb ttl` without a value shows them.
  Every device stamps the lifetime on each copy it makes, as the copy's own `ttl` in
  milliseconds, so the whole group keeps the same, and past it a copy is gone.
- The first build of the app for Aurora OS 5 (`apps/silica`, armv7hl and aarch64): it shows
  the Rust core it links and keeps the phone's P-256 key in its own OP-TEE token, initialized
  once through Aurora's QCA keystore and used through PKCS#11 after that. It joins a group
  by its QR code: the phone listens, a phone or a computer of the group scans the code and
  dials in, and the phone keeps its certificate and the group's records. Then it syncs as a
  member: it dials the members it finds, puts what they send into the clipboard (a secret
  leaves it when its time is up) and sends what the user copied when the app comes to the
  front or from the pull-down menu, since Aurora lets no app read the clipboard in the
  background. The main page shows the members connected and the last copy; "Leave the group"
  deletes the membership and the phone's keys, so the phone joins again as a new
  device with a new key, and removing its old record does not take the new one along.
- The same app as packages for Aurora OS 4 (armv7hl) and Sailfish OS (`harbour-cbb`,
  armv7hl and aarch64, not yet tested on a phone), which keep the phone's key in a file
  that only the app reads (level 3) and say so in their hello; CI builds all five packages.
  The app speaks Chinese, Spanish, Russian, Arabic, Swahili, Hebrew and Hindi besides English.
- The core makes a P-256 device key and signs a digest with it (`new_device_key`,
  `sign_digest`, docs/core-api.md), for a phone that keeps its key in a file.
- The Aurora app's launcher icon in the style of Aurora's own system icons: a dark teal tile
  with the clipboard and the key with circuit traces (`apps/design/icon/aurora.svg`).
- `aurora` and `sailfish` are systems of phones with the app in the pairing, the hello and
  the device records (docs/protocol.md): every member admits them as phones and shows
  "Aurora OS" and "Sailfish OS".
- An admin with `admit`, a computer included, admits a phone that offers no admin key as a member
  (docs/protocol.md, section 10, "Who signs what"); only the root makes a phone an admin.
- `cbb pair -qr` on the group's root or an admin, on Linux, Windows and macOS alike, admits a
  device that shows a QR code and waits, such as the Aurora phone: it reads the code's text
  and dials the device. With `-admin`, on the root, a phone that asks to be an admin becomes
  one. The Mac app and the tray app do it from "Add a device" ("Admit by QR code"): paste the
  code's text or open a picture of it, and on the root choose to admit it as an admin.
- The Aurora app joins as an admin when the user asks ("Join a group as an admin"): it makes a
  second key, the admin key, in its OP-TEE token (in a file on Sailfish OS and Aurora 4),
  offers it with its proof, and keeps the admin CA the root issues for it; the main page says
  whether the phone is an admin. The app keeps a certificate an admin renewed, and a new root,
  in its own file.
- The Rust core joins a phone by its QR code with a key it does not hold, such as the Aurora
  app's key in OP-TEE: ffi's `cbb_join_*` functions run the pairing inside the core's TLS
  and ask the app to sign; a test joins them to a computer's group.
- ffi's `cbb_member_*` functions run the lite member's node inside a phone's app with the
  app's key, as a phone: it dials the members it finds and syncs with them; a test joins it to
  a computer's group and syncs both ways. The lite member's program is now a library with a
  main.
- End-to-end encryption of every copy: the device that copies seals each copy, its
  text, images and files, with a key of its own, wraps that key for every device of the group
  that reads copies (X-Wing: X25519 with ML-KEM-768) and signs the copy with its member key.
  Every device checks the signature, so no device in between can read, change or forge a copy:
  not a hub that only passes copies on, a forwarder or a blind relay. Images and files travel
  as one sealed blob in 64 KiB segments, and the members serve only sealed blobs. What passing
  a copy on needs stays outside the seal (the sender, the time, the readers, the size in
  steps), and docs/guide/privacy.md says so. The member protocol is `cbb/3`; a device on an
  older 0.6 build no longer syncs with one on this build. The Go service, both phone apps (the
  Swift and the Kotlin kits through the Rust core), the share extension and the lite member all
  seal and open copies; a device that joins reads copies from the next one on.
- Two kinds of hub, chosen when a device is made one: a hub that reads the copies, which is an
  admin under the group's key level, or a hub that only passes them on (`forward_only` in its
  device record), which can be any computer of the group but a rootless install, needs no
  hardware keys and has no copy sealed to it. `cbb global hub -on DEVICE -forward-only`, the
  phone apps, the Mac app and the tray app offer both; `cbb status` and the apps' device pages
  show it. The key levels now concern the root and the admins only.
- Every device's page in the Mac app and the tray app has a line for the hub: "Make it a
  hub" on this computer even with sync away from home off, which it then turns on in the
  same step after its question (`cbb global hub -away-on`); "This is the group's hub" with
  "Stop being the hub" on a hub, for this computer or, on an admin, for another device; and,
  on a device that can never be a hub (a phone outside its own app, a lite member, a watch,
  a computer without root, one that is no admin), the line dimmed with the reason.
  `cbb global hub off [-on DEVICE] [-yes]` stops a hub: its clients go to the next hub, and
  the devices that keep its offer forget it; without another hub it asks first.
- The lite member starts pairing as soon as it is installed: when it runs in no group and the
  installer's output is a terminal, `get.sh --lite` and the Linux and OpenWrt `install.sh` run
  `cbb pair` at the end and show the QR code, since small devices often have no keyboard.
  An update or a reinstall that keeps the group skips it, `--no-pair` (or `CBB_PAIR=no`)
  skips it for a scripted install, and Ctrl+C stops only the pairing. The Nano ESP32 starts
  pairing by itself, once each boot, when its Wi-Fi is up and it is in no group.
- Leaving the group: `sudo cbb leave` on a computer or a lite member deletes the
  device's keys and the group's files, keeps CBB and its settings, turns remote paste and the
  quick actions off, and lets it join this group or another one with `cbb pair`; before, the
  only way was to uninstall with `--purge` and install again. The group's root leaves only
  when it is alone. `cbb status` tells a removed device to leave, and a device whose group
  file is damaged leaves too. The iPhone, Android, the tray app and the Mac app have a
  "Leave the group" button, which a removed phone offers on Home; the phone's watch deletes
  its admin key with it.
- Updates on networks that block GitHub and the mirror: a device that syncs away from home
  over VLESS reaches `dl.cbb.tools` inside VLESS, through its hub's forwarder, which lets
  registered groups reach only the mirror on its own server (`cbb forward -vless-mirror`);
  when no update server answers, `cbb update` takes the signed release its group passed to
  the service, and the archive from the members, checking both as it checks a download. A
  hub's `cbb update` downloads the archives its group's members install, as their hellos
  name them, so that devices behind AmneziaWG get them inside the group's tunnel.
- A hub of a forwarder that runs VLESS registers inside VLESS when TCP to the forwarder does
  not answer, and then sends its own packets that way too, for a hub on a network that lets
  only HTTPS through. The forwarder gives each group an XHTTP path of its own, derived from
  its key and the group, and carries the group's packets only on it; the built-in path
  serves only the registrations.
- Signed entry points: `entries.json`, signed by the project beside `keys.json`, lists the
  ways in to the project's forwarders, so that a blocked one is replaced without a release.
  `cbb update` fetches it, the members pass it to each other, and `cbb global entries export`
  and `import` carry it as a string or QR code; every device checks the signature, wherever
  it came from. `release-sign entries` signs it, and `extend`, `take`, `due` and `mirror`
  keep it. The iPhone and Android take the list
  from the computers of their group and keep it, and a phone that is the hub registers with
  the project's forwarder over VLESS through the ways it names, then through the built-in
  ones. The lite member takes the list and passes it on. A hub of the project's forwarder
  that does not register and holds no list that has not expired says so in `cbb global`,
  the tray app, the Mac app and the phones, with where to get a new one.
- The website has the terms of the project's forwarder and relay at `cbb.tools` (Terms of the
  public servers, in every language of the site, linked from every page's footer): open to
  every group, free, as is without a promise of uptime, shared by the budget, and where to
  report abuse (abuse@cbb.tools).
- `cbb global relay default` meets the group at the project's open relay on `cbb.tools:8765`,
  whose address and key cbb knows. Its keys come from the signed `keys.json` (`use` `relay`,
  `release-sign renew -relay`) and its address from `entries.json` (`relays`), the built-in
  key only when they name none, so the relay changes its key, the old and new one listed
  side by side, or moves, without a release. A device that fails to register there fetches
  the newest lists from the mirror on the relay's server and tries again at once, without
  asking; status shows the reason, the whole error as its detail. The project's forwarder's
  keys are taken from the newest `keys.json` with the entry points as well.
- The `monitor` workflow watches `cbb.tools` from outside every six hours: the websites and
  their certificates, the forwarder's and the relay's ports, and the expiry of the signed files devices fetch
  (`go run ./tools/monitor`).
- The mirror of the releases at `dl.cbb.tools`, which `cbb update`, the installers, the
  Android app and the lite member fall back to when GitHub does not answer: `release-sign
  mirror` on cbb.tools takes every hour the newest `keys.json` and `stable.json` that check
  out, the release they name and the `min_from` of each, checks every file as a device does
  before it serves it, and unpacks the ZX Spectrum Next's files of the newest checked
  release for `.cbb install`.
- cbb for macOS is signed with the project's Developer ID and notarized by Apple, so that
  Gatekeeper opens it without a warning; it runs under the hardened runtime, and CI checks
  that every build still loads the Rust core there.
- The Mac app is in the releases: `cbb-X.Y.Z.pkg` installs CBB.app in the menu bar and the
  service, both for Apple silicon and Intel, signed with the Developer ID and notarized;
  `uninstall.sh` removes the app as well.
- Each release sends the iPhone app, with its watch app, to TestFlight, signed for the App
  Store.
- The desktop apps show the QR code for joining a phone's group: on a computer in no group,
  **Join a phone's group** in the tray app (Windows, Linux) and the Mac app runs `cbb pair
  -app` as the administrator and shows the code, its text and the time left, without a
  terminal; Cancel ends the wait. `cbb pair -app FILE` writes the code into a file the app
  made and stops when the file is removed.
- **Make it a hub** for an admin computer of the group, in both phone apps, the Mac app and the
  tray app, and `cbb global hub -on DEVICE` on an admin computer: the admin signs a `hub`
  command, and the computer becomes a hub of the group as well, reached through the project's
  forwarder (or the phone's own) or at the addresses given, while the sender stays what it is.
  A computer that is no admin yet becomes one first on the root phone; sync away from home must
  be on there already, since only its own user turns it on. The desktop apps also make their
  own computer a hub. `cbb status` lists `may_hub` for the devices the records let be hubs.
- Every app marks the group's hubs: "hub" in the device list of both phones, and "The group's
  hub" (or "in use now", for the one this device reaches) on a device's page in all four apps;
  a phone's "Away from home" names the hub it is connected to. A device knows a hub by the
  offer it keeps, so it marks them once sync away from home is on there. `cbb status` lists
  `hub` for them.
- **How the hub's tunnel hides** in every app that can be a hub: WireGuard, AmneziaWG or VLESS,
  and its forwarder (the project's at cbb.tools or your own), on this computer's page in the
  tray app and the Mac app and under "This phone as the hub" on both phones. The computers
  run `cbb global hub -keep`, new: it keeps the hub's addresses, port and forwarder where the
  command gives none. A phone hub makes its AmneziaWG settings and VLESS user ID with the new
  `new_obfuscation` and `new_vless_id` of the phones' tunnel, keeps them in its state, starts its
  tunnel with them and registers with its forwarder over VLESS when asked.
- **VLESS over XHTTP behind a web server**, in place of REALITY (see Removed): `cbb forward -vless-xhttp
  cbb.tools` listens on the loopback address (`-vless-listen`, default `127.0.0.1:3276`) and
  the site's web server, which ends the TLS with the site's own certificate, passes it one
  path (`-vless-path`, or one made at random and kept in the key file; the forwarder prints
  it at start). The forwarder tells a registering hub its transport, and the hub's offer
  carries `transport`, the site's name, the web server's port and `path`; `cbb` and the
  phones' tunnel speak it with Chrome's TLS fingerprint and XHTTP's `packet-up` mode, and
  check the site's certificate against the public CAs. A client that does not know a
  transport stays at home; docs/admin/self-hosting.md has the nginx location.
- **VLESS comes with AmneziaWG, and UDP goes first.** A hub that sets VLESS (`cbb global hub
  -vless`, or VLESS in the apps) speaks AmneziaWG too, and its clients, `cbb` and both
  phones, try the hub's endpoints in AmneziaWG over UDP first and VLESS after them, keeping
  to the way that worked; they never send plain WireGuard where VLESS is set. Inside VLESS,
  AmneziaWG hides WireGuard's fixed packet sizes from what the TLS shows. The XHTTP client
  reuses its HTTP connections as Xray's own configuration does by default (dropped after a
  random number of requests and seconds; before, one connection carried everything for
  ever) and spaces its uploads 10 to 50 ms apart at random instead of a fixed 30 ms.
- Beside the forwarder, every app's hub settings link the terms of the project's servers
  (`https://cbb.tools/?p=terms.html`, in the reader's language); the phones show the link
  while the hub uses the project's forwarder.
- `.cbb install` and `.cbb update` on the ZX Spectrum Next (0.5.0): after
  `.http -h cbb.tools -u /zxnext -f CBB`, `../CBB install` fetches `CBB.DRV` and the
  Pi's lite member from cbb.tools through the ESP8266 into `/cbb`, with a line of progress,
  SPACE to stop and a resumed download, checks each file against the site's list (size and
  CRC-32, MD5 on the Pi), and copies the Pi's `cbb` over the UART to `/NextPi/nextpi`. Each
  release carries the files for the site as `cbb-zxnext.tar.gz`
  (`packaging/zxnext/site.sh`). It fills the screen while it works: the logo on the left (drawn
  by `tools/icon` as Spectrum artists draw, two colours a cell and dithered shades, and shown
  as a screen loads from tape), each file's state
  and progress bar on the right, the messages under them; and installs `CBB.DRV` itself through the driver API, as `.install` does;
  `.cbb net on` does the same after a reset, so `.install` is no longer needed. Not yet run
  on a real Next. The logo and the usage text with the install screen and SHA-256, the
  install, `.cbb net`, and `.cbb paste`, `copy`, `text` and `pair` sit in three pages of the
  dot command's own, which NextZXOS allocates for it while it runs; `make` fails when any
  part keeps less than 1K free, or MAIN less than 3K for the stack and growth
  (`apps/zxnext/budget.sh`, README.md, "Memory"), or when a function shares its address
  with its own static data, which z88dk does in a page that holds code and data, and which
  reset the Next as `.cbb install` started its download (`apps/zxnext/mapcheck.sh`).
  Its printf and scanf carry only the conversions the code uses (`apps/zxnext/formats.sh`).
  Its stack is just below 0xE000 and no longer at the top of memory, in the window the
  pages show in; `.cbb -d` ends with how much of the stack was never used. It copies
  `CBB.DRV`'s bank through its own window at 0xE000 and no longer through BASIC's at
  0x6000, and it sets only its own bits of NextReg 0xA0. `.cbb install`'s messages stay in
  rows 18 to 21 and scroll only there, and it reads a file from the first byte of its body
  (a stray line end made every download one byte off). A site without the files is told at
  once (`cbb.tools has no such file`) instead of after five tries, and SPACE while it
  connects stops it instead of blaming the Wi-Fi. It runs at 28 MHz and puts BASIC's speed
  back after: at 3.5 MHz the site's answers overflowed the UART and no download got
  through. It stays under 64K (a CBB of exactly 64K reset a real Next), so paste, copy,
  text and pair share the page of `.cbb net`. The Pi says it is ready for its cbb with
  `printf 'CBBGO\r\n'`: after `stty raw` its `echo` ends the line without the CR that
  `.cbb` waits for. The install screen's rows are CBB.DRV, SERVICE (fetching the Pi's cbb)
  and TO PI (sending it), then the total. It fetches at 230400 baud instead of 115200
  in ranges of 8K (about twice as fast; 460800 overflowed the UART on the played Next) and puts the ESP
  back at 115200 after, and finds the ESP at any of its three speeds. It sends the Pi its cbb at
  460800 baud (`stty` on the Pi for the copy, then back), at 115200 when the Pi's tty does not take
  that speed or the copy comes damaged. `.cbb net on` finds a computer of the group by itself
  (an mDNS question through the ESP, which the members answer to it alone), and `.cbb net on
  HOST` names one: the port 8764 and `-serve 8764:8764` are the defaults. `.cbb uninstall`
  removes, after a Y, what `.cbb install` and `.cbb net` put anywhere: the network and
  `CBB.DRV`, the Pi's cbb and its group, and the files in `/cbb`. `.cbb pair` always goes
  through the ESP, with the default settings when there are none. The ESP stays in CIPMUX=1 with a
  server after the network, which its firmware keeps until it restarts: finding a computer
  asks on connection 4 in that mode, and `.cbb install` restarts the ESP (`AT+RST`) when it
  refuses CIPMUX=0. `.cbb pair CODE` joins with the code of `cbb pair` on a computer
  of the group, without the phone app: the link joins through the ESP (`cbb next link
  -join`) to the computer whose pairing window is open. Finding a computer restarts the ESP
  once when it refuses the question (a computer can keep a connection to its server after
  `.cbb net off`), and `.cbb pair`, `paste`, `copy` and `text` stop a running network
  themselves and start it again after. `.cbb install` stops a running network
  itself and starts the network when it is done, and `.cbb update` starts it again when it ran
  before. `.cbb pair` stops the Pi's service while `cbb next pair` waits on the member port the
  phone reaches (a network started after the install had it there, and the phone got the
  service's certificate), and `cbb next link` starts the service again whenever it stopped.
  `.cbb pair` shows only the QR code and SCAN, THEN PRESS ANY KEY until a key, then clears
  the screen for the rest. `.cbb leave` runs `cbb leave -yes` on the Pi, which forgets its group, so that `.cbb pair` joins again, the same group
  or another one. `.cbb pair` says first when the Pi is in a group already, which `cbb next pair` refuses
  out of sight, and `.cbb uninstall` tells how to erase `/cbb/CBB`, which NextZXOS keeps
  while it runs.
  `.cbb net off` restarts the ESP, so that NextZXOS's
  `.http` finds it as it expects. Remote paste on the Next is on after `.cbb install`, Enter too, and the
  install says so; `.cbb paste-receive on [-enter] | off` changes it, and `.cbb net on`
  hands it to the service on the Pi (`cbb next link -paste`). `make test` runs the real `CBB` on a
  played Next (`apps/zxnext/drvtest`: the Z80N, NextZXOS's calls, the ROM, the ESP with
  cbb.tools, NextPi's shell): a clean install and the run after it, no Wi-Fi, a 404, a
  silent Pi, a Pi without the fast speed, finding a computer, uninstalling, a closed connection, SPACE, the usage and a paste, each failed on what would
  go wrong on a real Next (README.md, "Testing on a played Next").
  `.cbb paste`, `copy` and `text` no longer stop a running network: `CBB.DRV` 0.2 carries
  them to the Pi in frames of their own (calls 7 and 8, a 1 KB ring for the answers), and
  `cbb next link` runs their `cbb next paste` or `copy`, and nothing else, as NextPi's shell
  would; with an older driver they stop it as before. `CBB` lives in `C:/DOT`, so `.cbb`
  runs from any folder (`CD "C:/DOT"`, `.http -h cbb.tools -u /zxnext -f CBB`,
  `.cbb install`); everything else stays in `/cbb`. `.cbb update` says when there are no
  updates, and with a newer `CBB` on the site installs it and its files (checked against the
  site's list) and puts it in place of itself, closing the file NextZXOS keeps open for it;
  `.cbb net on` then starts the network with the new one. `.cbb install` adds `.cbb net on`
  to `C:/NEXTZXOS/AUTOEXEC.BAS` as its last line, so the network starts at power-on: there
  `.cbb net on` returns at once and the driver starts the link itself once NextPi's shell is
  up (its call 9), so BASIC never waits for the Pi; `.cbb uninstall` takes the line out. `.cbb uninstall` leaves `C:/DOT/CBB` for the user to
  erase. The rarer commands (`paste`, `copy`, `text`, `leave`, `uninstall`,
  `paste-receive`) are in `/cbb/CBB.OVL`, read into a page NextZXOS allocates on their
  first call and checked against the stamp `CBB` carries (`apps/zxnext/ovl.sh`), so `CBB`
  stays under 64K with room to grow; `.cbb install` fetches it with the other files.
  After the first install, a Pi in no group goes on to pair at once with its QR code.
- A computer is the remote of an Apple TV too: `sudo cbb remote add -appletv ADDRESS` pairs
  with the four-digit PIN the TV shows, and `cbb remote type` and the remote pastes sent there
  set the text of the field open on it at once, through the Companion protocol of Apple's own
  remote (`internal/tvremote/appletv`), with no key presses. The TV must allow access to
  everyone on the same network. Tested on an Apple TV 4K (tvOS 27.2).
- A Mac with a Secure Enclave (Apple silicon or the T2 chip) keeps its member, admin and server
  keys there (`internal/sekey`, through Security.framework): the service, a LaunchDaemon, makes
  them without a keychain and keeps only the enclave's encrypted copy, which opens on no other
  Mac. `CBB_TPM=off` keeps new keys in a file, and a Mac that joined earlier keeps its file until
  it joins again.
- A computer or a lite member updated from 0.5 leaves its old group at its first start, since
  0.6 does not read records of version 1: the group's files go into `before-0.6` in the state
  directory, the settings stay, and `cbb status` says that the group is set up again. Until now
  the root saw only itself and the others waited for it without a word.
- CI updates members of the last published release to the build under test, one at a time
  (`tools/e2e/upgrade.sh`): from 0.6 on the group, its devices and sync must survive; from 0.5,
  each member leaves the old group and a new one works.
- Each release carries software bills of materials in CycloneDX 1.6 JSON, listed in
  `SHA256SUMS` and the signed `release.json`: the Go programs' modules, the lite member's crates,
  the phones' Rust core, the iPhone kit's Swift packages and the Android apps' Maven modules,
  made by `tools/sbom`; the Docker image carries its own as an attestation in the registry.
- The group's key level is a setting: `cbb keys proven|hardware|files` on a root computer
  sets which devices may be the group's root, an admin or a hub, and `cbb keys` and `cbb
  status` show it. `cbb admin`, `cbb hubs` and a hub's own tunnel check it; a group whose
  root key is in a file starts at `files`, and its root cannot set a level its own key does
  not pass (docs/guide/keys.md, "The three levels").
- The phone apps set the group's key level too: Settings, Admin keys, on the root phone.
  "Make it an admin" checks it, and making a computer whose keys are in a file an admin,
  after the warning, moves the group to keys in files too. A phone that takes the group
  over keeps the old root's takeover delay and key level.
- A Windows PC with a TPM 2.0 keeps its new member, admin and tunnel keys in it, as a Linux
  computer does, through TPM Base Services and under the storage root key Windows keeps;
  sync away from home and an invitation then ask no consent for keys in files there. Not
  yet tested on a real PC.
- A phone joins a computer's group: `cbb pair` on the group's root admits a phone that types
  its code, and makes it an admin at once with the admin key it offers, so that `cbb handover`
  can give it the group (docs/protocol.md, section 6, "A phone joins a computer's group"). Both
  phones' kits dial that window and check the root's Welcome (`PairingJoiner.join`), and both
  apps' Start screen has "My group was made on a computer", where the user types that code.
- When the group's root hands the group to a phone (`cbb handover`), the phone's Home shows "The
  group is yours to take": one tap and Face ID or the screen lock make it the root at once, and
  the computer stays in the group. The core's `group_view` names that admin key
  (`handed_to`, docs/core-api.md).
- A new phone restores the group with the recovery sheet: both apps' Start screen has "I have
  the group's recovery sheet", which scans its QR code, takes the group's records from a
  computer of the group, checks them and claims the group with the recovery key; the phone is
  the root once the group's wait ends, unless the root phone cancels the claim. A computer now
  sends the group's first root in its hello to a device no record names (`group_ca`,
  docs/protocol.md, section 10), and both kits restore with `Restore`.
- The phone kits put the group's recovery key on a YubiKey and restore with it (`Piv`, Kotlin
  and Swift): the card makes the key in the first free retired PIV slot with the PIN and a
  touch before each signature, the root's admin CA for it goes into the slot, and a new phone
  finds it there and has the card sign its member certificate and its claim
  (`Restore.onCard`). Making the key needs a YubiKey with firmware 5.7 or later, whose factory
  management key is AES; an older one keeps the sheet. Both apps do it over NFC: Settings,
  "Recovery key", "Put it on a YubiKey", and "Use a YubiKey instead" on the restore screen; on
  the iPhone through Core NFC, which waits for the Apple developer account's entitlement.
- `cbb recovery -yubikey`: the recovery key on a YubiKey claims the group from a computer. The
  YubiKey signs the claim after its PIN; the key stays on it, in a retired PIV slot whose
  certificate is the key's admin CA (docs/protocol.md, section 10). PC/SC without cgo on
  Linux and FreeBSD (`pcscd`), WinSCard on Windows, the PCSC framework on a Mac.
- `cbb recovery`: when every phone with the group is lost, any computer of the group claims it
  with the recovery key typed from the sheet (or its QR code's text) and becomes the root after
  the group's wait, unless the root phone cancels the claim. `cbb handover NAME`, on the root,
  lets an admin, as a new phone, take the group over at once.
- The recovery sheet's format in the Rust core: a QR code with the recovery key, its admin CA
  and the group's tag, and the key as text in groups of four with a check group, which the core
  makes and reads (`recovery_sheet`, `read_recovery_sheet`; docs/protocol.md, section 10). The
  phones' kits make the group's recovery key with its admin CA and `recovery` record, and remove
  it.
- The Android app makes the group's recovery key on the root phone (Settings, "Recovery key"):
  it shows the sheet once, out of screenshots, prints it or saves it as a PDF through Android's
  printing, and makes a new key or removes it.
- The iPhone app makes the recovery key: Settings, "Recovery key" on the root phone, after Face
  ID. Its sheet shows once, to print or save as a PDF, and the phone forgets the key when it
  closes; a new key replaces the old one, and the key can be removed.
- The quick action `keyboard-layout` switches the layout a Linux computer's Bluetooth keyboard
  types in to the next one (`us`, `ru`), for when the device it types on switched its own; the
  apps show it as "Switch the keyboard's layout" once the computer's user turns it on.
- A Linux computer's Bluetooth keyboard advertises itself as "CBB" and the
  computer's name, and when a device it typed on forgot it (BlueZ 5.82 or later tells why the
  link dropped), it forgets that device's old pairing too, so the two can pair again.
- The project's forwarder at `cbb.tools:8764` is built in: `cbb global hub` without
  addresses, or with `-forwarder default` (also for `cbb global move`), goes through it, and a
  phone that is the hub uses it unless the user saves their own; nobody types its address or
  key. `keys.json` may list its keys (`use` `forwarder`, `release-sign -forwarder`), whose pins
  then take the built-in one's place, so a new key reaches the hubs without a release and
  both are accepted while it changes.
- The tray app comes with the release: the Windows installer puts it in Program Files, starts
  it at every sign-in and adds CBB to the Start menu; on Linux (x86-64 and
  ARM64) the installer adds it with an autostart entry and a menu entry when the desktop has
  GTK 4 and WebKitGTK 6.0, and names the packages otherwise. The uninstallers remove it.
- `.pibridge`, a test tool for the ZX Spectrum Next (`apps/zxnext`): it opens NextPi's shell
  to a computer on the home network through the Next's ESP8266, so a test can drive the Pi
  without typing on the Next, even on a Pi Zero without a radio. It carries the shell in the
  clear, for a test bench only, and counts the times a UART's receive buffer filled up. It
  passes bytes through rings in both directions, so the Pi's long output arrives whole. It
  remembers the computer's address, and the computer can replace a file in its folder while
  it runs, checked by CRC-32, so a test needs no card taken out.
- `cbb next link` on the lite member: a network through the ZX Spectrum Next's ESP8266 for a
  Pi without a radio. It runs at NextPi's shell on the Pi's UART, exchanges frames with a
  driver on the Next, drives the ESP's stock AT firmware inside them, and leads the lite
  member's connections through the ESP to a member at home, and the ESP's own connections
  (a phone that syncs or admits it) to the lite member; the TLS stays on the Pi. The Next's
  clock sets the Pi's. The link is a remote paste target too (`next`): an admin's paste is
  typed on the Next, 50 characters a second. With `-udp` it also leads a local UDP port to
  the hub or a forwarder, and `cbb run -tunnel-via` sends the tunnel of sync away from home
  there, so the Pi syncs away from home through the ESP.
- `CBB.DRV`, a NextZXOS driver for the ZX Spectrum Next (`apps/zxnext/drv`): on every
  frame's interrupt it passes bytes between the ESP8266 and the Pi in `cbb next link`'s
  frames and types the characters the Pi sends, while any program runs; a host test runs
  its code in a Z80 emulator.
- `.cbb net on`, `off` and `.cbb net` on the ZX Spectrum Next: start `cbb next link` at
  NextPi's shell with the settings kept in `/cbb/NET.CFG` and turn `CBB.DRV` on once the link
  says it runs, stop both, and show how they stand (`-d`: the last dropped frame and the last
  bytes from the Pi; `cbb next link -trace` logs the ESP's lines). Run on a real Next: the
  Pi dials a computer and takes connections through the ESP. With them, `.cbb join` joins
  the group through the ESP: the QR code names the ESP's address, and the network runs under it.
- A `handover` record: the group's root hands the group to an admin, whose claim then takes
  effect at once instead of after the delay, for moving the root to a new phone or from a
  computer to a phone. A `recovery` record carries the recovery key's admin CA (`cert`), so a
  computer of the group claims with the key alone; a device holding the recovery key gets a
  connection that carries records only, to bring its claim (docs/protocol.md, section 10).
- A single-colour glyph for the Mac's menu bar and the tray on Windows and Linux: the app icon's
  clipboard and key, in three states (no group, in a group, another device online). `tools/icon`
  makes the Mac's template images, the symbolic SVGs for Linux and white and black ICOs for
  Windows from the drawings in `apps/design/icon/tray`.
- The phones seal their commands too: a paste, a mode, an action or a hub command to a device
  whose record has a key for sealed messages carries its orders sealed to that key, through
  the core's new `seal_command` (docs/core-api.md). A computer or a lite member sends its key
  in its pairing info, so a phone records it as it admits the device, and keeps it when it
  signs the record again; the core's devices list gives it (`seal`). A receiver whose record
  has a key refuses a paste in the open (docs/protocol.md, section 15, "Sealed commands").
- The phones have keys for sealed messages of their own: a secret in the keychain, or under a
  key of the Android Keystore, whose public key (the core's new `seal_public`) goes in the
  phone's device record when it makes a group or joins one, so the commands for a phone come
  sealed too. The core's `group_command` opens them with the secret, and refuses a paste in the
  open for a device whose record has a key, for the phones as for the members.
- The apps show what stops the group: the phones on Home, the Mac app and the tray app above
  the devices, in a card that says what is stopped, why, and who decides (a claim to take the
  group over with the time left, two admins acting against each other, a key that signed
  two histories, a newer version of the records). On the group's root the card offers the
  way out: cancel a claim by removing its device, remove one of two admins, or void both
  histories (`cbb resolve`). The phone kits read it from the state (`GroupAlerts`).
- A key that signed two histories signs nothing until the group's root resolves them; once
  the root voids both branches, the key goes on from the record below the fork, and what it
  signs counts (docs/protocol.md, section 10, "Going on after two histories").
- `cbb resolve`: on the group's root computer, voids both histories of every key that signed
  two; the admin computer whose key it was signs again by itself what it signed since its
  last backup (`signed.json` in the state directory keeps its log).
- Before a record its user asks for, a computer waits up to 10 seconds for another member's
  records, so that one brought back from a backup does not sign a number it signed already.
- The phone's Send or receive says where a text went or came from and that it is ready to
  paste ("Ready to paste: “…” from Mac.lan", "Sent to Mac.lan"), with a tap in the hand while
  the app is in front; the Shortcuts action (Back Tap) shows its progress while it connects,
  and with Live Activities the Dynamic Island says so.
- `apps/ios/device.sh` installs the iPhone app and its watch app on your own phone and watch,
  signed by a free Personal Team (an Apple ID in Xcode, no developer account), with a bundle
  identifier of its own; CONTRIBUTING.md, "The iPhone app on your own phone".
- The Mac app and the tray app list the device they run on too, first and marked as this
  Mac or this computer, as the phones do, and count it in "N of M online".
- The Apple Watch and Wear OS apps list their phone too, first and marked as the watch's
  phone, as the phone's own list has it.
- The Apple Watch app and the Mac app have the app's icon (`tools/icon` draws them too); before,
  watchOS and macOS showed an empty one.
- The key-level setting's format: the root's `settings` record may carry `key_level`
  (`proven`, `hardware` or `files`; docs/protocol.md, section 10), and the group's state carries it, in
  Go and the Rust core alike. The apps' setting and its checks come later.
- The computers apply the group's stop when its records show a likely thief (docs/protocol.md,
  section 10, "Stopping the exchange"): while two admins act against each other, two claims
  or a disputed claim wait, or a key signed two histories, their connections carry records
  only, or no secret leaves them, until the group's root decides. `cbb status` says what
  stops, why, and what ends it, and shows the claims to take the group over with the time
  left.
- A recovery key for a group whose phones are all lost (docs/records-v2.md, "The recovery
  key"): the root names an offline admin key in a `recovery` record, and that key may only
  claim the group, waiting the delay the root set for admins and cancelled the same ways. The
  state names it in `recovery`; Go and the Rust core agree on shared vectors. The apps make
  the key later.
- The core's entry point reads a remote invitation (`read_invite`, docs/core-api.md): the
  invitation, or the stable reason it is refused, for the phones to use later.
- Sealed commands: a computer seals a command's orders (a paste's text, a hub's keys, a mode
  or an action) to the receiver's key when its device record has one, so that the members
  in between see only who sent it to whom; the receiver opens them with its own secret
  (`v` `2`, docs/protocol.md, section 15, "Sealed commands"), in Go and the Rust core, on
  shared vectors (`testdata/interop/go-sealed-commands.json`). The lite member keeps a key
  too (`seal.json`), offers it in its hello and opens the commands sealed to it.
- Each computer makes a key for sealed messages (`seal.json`, in the TPM where there is one)
  and offers it in its hello; a root computer puts it in the device records, the first step
  to commands sealed for their receiver (docs/protocol.md, section 15).
- The group's main hubs in a table the root signs, or an admin that may be a hub (`cbb hubs`,
  a `hubs` record, docs/records-v2.md, "The hubs table"): they serve first, in the user's
  order, before the hubs the records give, in Go and the Rust core alike.
- `cbb version` of the lite member names the Rust core it was built with: its version, the
  ABI of its entry point and, in a release, the commit it was built from.
- The Rust core evaluates a record set at the limit with about a third of the memory it took
  (1.7 MB instead of 4.7 MB for 1033 records on a 64-bit computer), for the ESP32, and a test
  holds the peak to eight times the records' size.
- The Rust core's entry point answers for a member's record set (`group_add`, `group_view`,
  `group_command` and the other `group_` calls, docs/core-api.md, "The record set"), so the
  phones keep the records file and ask the core instead of applying the group's rules
  themselves.
- Commands, server credentials and release files are read through the Rust core's
  `parse_body` (docs/core-api.md, "Signed bodies") by Go in the release builds and by the
  phone apps, so every program takes exactly the same bodies.
- The Rust core's entry point checks a peer's member certificates (`check_member`, docs/core-api.md),
  for the TLS verify callbacks of the computers and the phones, and gives the same answer as Go's
  crypto/tls on shared vectors (`testdata/interop/member-chains.json`). The lite member now takes
  a peer's admin CA wherever the peer puts it in its chain, as Go does.
- Limits on a group's record set, the same in Go and the Rust core (docs/records-v2.md,
  "Limits"): 1024 records, 1 MiB, 256 devices, 64 admin keys and 16 roots on the path.
  Records past a limit count for nothing, with the reason `limit`; the set is never refused,
  the root's records go first, and the root's checkpoint brings a set back under the limits.
  The Rust core checks a signer's chain in one pass instead of once per record.
- The nightly `cargo fuzz` run covers the Rust core's entry point (`api`), starting from
  requests for each operation built from the interop vectors.
- The remote invitation is read the same way by Go and the Rust core (`cbb_core::invite`),
  checked on shared vectors (`testdata/interop/invites.json`). Its JSON must now be in the
  strict form of signed bodies with exactly the fields of docs/protocol.md section 12. A
  refusal names one reason, the same in both. The obfuscation's ranges are read only as
  `min-max` in plain decimal.
- Encryption of a message for one device, for the sealed commands of 0.6: HPKE with
  X-Wing (ML-KEM-768 and X25519, so it holds against a quantum computer as well),
  HKDF-SHA256 and ChaCha20-Poly1305, in Go (`internal/seal`) and in the Rust core
  (`cbb_core::seal`), checked on shared vectors (`testdata/interop/seal-go.json`,
  `seal-rust.json`). The Rust core needs Rust 1.87.
- Nightly mutation testing of the records' rules (`cargo mutants` on the Rust core,
  `gremlins` on Go's `internal/authority`): every change to the code that no test notices is
  listed in the run (docs/testing.md, "Mutation testing").
- CI's `model` job runs the scenarios of the Quint model of the record rules of 0.6
  (`docs/model/records-v3.qnt`) in four parts; its two slowest scenarios and the random runs
  of its promises run on a server.
- The Rust core (`cbb_core`) and the phones' bindings (`ffi/`) may not panic outside
  their tests: clippy refuses unwrap, expect, indexing that can fail and arithmetic that can
  overflow there, and the core forbids unsafe code; the few places that cannot fail say why.
  Property tests (`core/tests/props.rs`, proptest) feed the parsers random bytes and
  check that the state of a record set does not depend on the records' order or on
  duplicates.
- CI checks the workflows with zizmor (template injection, tokens left to later steps, wide
  permissions, cache poisoning) and the lite member's and the ESP32 firmware's crates with
  cargo-deny: each under a license that fits the AGPL-3.0 (`deny.toml`), from crates.io
  or the pinned esp-hal commit only.
- CI measures the tests' coverage of the Go service (across packages, with the desktop
  clipboards and the e2e), the lite member, the Swift kit and the Kotlin kit, prints it in
  the run's summary, and fails when a part falls below its floor (`tools/coverage`,
  docs/testing.md, "Coverage"). The tray app is measured too: its Go code (`go-tray`) and,
  from the browser's own count under its window's tests, its scripts (`js-tray`, LCOV). So
  are the Aurora app's code that needs no screen, tested on desktop Qt 5 with gcov
  (`cpp-aurora`), and the HarmonyOS phone's and watch's ArkTS, whose ohosTest suite also runs
  under Node with the real core behind the native module (`ets-harmony`,
  `ets-harmony-watch`), and what the Android phone app shares with its Wear OS app
  (`kotlin-watch`).
- The bench's desktop suite runs on the Linux member alone too: the primary selection kept
  out of the group (Y26), HTML and a PNG image copied on Linux and arriving with their types
  (O4, O1), the session's kind and a copy from an X11 program under Wayland (H1), the keys
  helper's refusals (T15), the console's tmux on a new virtual terminal (H4), keys in the
  TPM in the hub's device list (K13) and files through the Flatpak portals (O12); with
  `-disruptive` it locks, puts to sleep and restarts the computers through the quick actions
  (Q3, I18, H7) and turns a Mac's application firewall on (H8). CI's OpenWrt job checks the UCI memory limit, procd's
  respawn and sysupgrade's keep list (I23, H9), and its FreeBSD VM the ipfw rules and
  pfSense's refusal to open ports (H10).
- The bench's fleet runs a lite member on another subnet behind a router with avahi, found
  through the mDNS reflector and reached with `-peer` (D9), a member with a router's memory
  passing a 90 MiB copy on (O14), and a soak for `-soak-for` with a fault every hour (E10).
- `release-sign verify` checks SHA256SUMS against the files and the signed manifest and
  prints the manifest's Docker image; the published workflow checks every published release
  with it, each file's build attestation, and the image's digest on ghcr.io (I22).
- The bench's fleet runs dial-back (D11), what a
  stranger learns (S21), the forwarder's hub rule (W30) and fuzzing for `-fuzz-for` (S20).
- The bench's fleet runs the key-file warnings (K11), the join matrix (G41, Y6) and, in a
  systemd container, `cbb update` from a test feed signed by `tools/release-sign`: the install,
  every refusal, a rollback and the update method (I8 to I11), and `get.sh` against the same
  feed, each refusal named (I3), and in a group of two the second member taking the archive
  from the first, with the timer turned on and off (I12).
- The bench's fleet runs install.sh's options against a bare nftables firewall (I2), uninstall
  with and without `--purge` checked against what was there before (I4), an upgrade in a group
  one member at a time (I6) and the previous release installed over the new state (I7).
- The bench's fleet checks the content cache: a part readable only by the service, gone
  10 minutes after its copy is replaced, and none after a restart (O9).
- The bench's fleet runs the lite member (`-cbb-lite FILE`) joined to full members: `cbb watch`
  and `watch -0`, the ZX Next's frames (U9), and a copy of a file giving it only the text that
  goes with it (O6), its `cbb update -check` against a feed signed with test keys (S22), and
  `get.sh --lite` installing it from such a feed (I1).
- The bench's fleet checks the fetch limits of a part's holder with the forge: chunks padded to
  16 KiB, a get over 1 MiB dropped, and too many gets at once closing the connection (O15).
- The bench's fleet plays the phone that scans a computer's QR code: the computer listens only
  during `cbb pair`, and only for the certificate and code in the QR code (G17).
- The bench's fleet relays a join between two TLS sessions with the forge: the join fails, the
  window loses one guess, and the joiner then joins directly (G8).
- The bench's time suite runs the hub's key renewed each credential period, with a client
  away from home taking the next key ahead and one off across the switch (W12).
- The bench's fleet runs install.sh again over an install (I5), the unit's sandbox score and
  TPM device (I20), the ufw rules install.sh adds and removes (S12), `get.sh --lite` over an
  old `cbb-lite` (I26), the hub's addresses allowed only while a join by invitation runs
  (G15), the invitation file as a secret (S7), a removed client reaching no one (S6) and the
  lite member's options (H5).
- The bench's fleet runs the lite member as a client of the hub's tunnel: plain WireGuard
  away from home, and an obfuscated hub's offer refused, so it stays at home (W17); and
  members beside avahi-daemon, which keeps working, ignoring another group's member (D1);
  and what the wire shows: nothing of the group in the clear on the internet's router while
  an away client syncs, and at home only TLS 1.3 with no copied text in the clear (S1, S2), and
  nothing sent anywhere but to the servers once the tunnel breaks (S9); and the forwarder and the relay, with
  `CBB_DEBUG=1`, keeping only their keys, state and log, none of which names the group, a device,
  an address or a copy (S18, but for `systemd-analyze`); and the away client's
  `max-copy-away`, a file within it arriving through the hub and one over it staying at home (O10). The fleet also checks that a
  text sent as a secret stays one when sent again without the mark, and that the sender
  remembers 4096 secrets (Y34); and that a failed step of install.sh or
  uninstall.sh ends them with its exit status and says so, or with `CBB_ERROR_DETAILS=1` shows
  every command (I25, Linux). The forge's invitation to a missing hub names a group, as
  invitations must now.
- The bench's fleet checks the system's limit on a computer that install.sh set up (W2,
  Linux): joined away from home by invitation, its unit lets the service reach exactly the
  hub and the forwarder; once the hub's address changes, `cbb global` and `cbb status` say so
  and nothing goes to the new address until `sudo cbb global allow`. The bench now deletes
  each release feed it builds, close to 1 GiB a run, when the scenario ends. A member
  limited to its home interface (`CBB_INTERFACES`, as on OpenWrt) refuses member TLS from a
  second network with no firewall, even one it takes as its group's (D10).
- The bench has a `desktop` suite for the Macs and Windows PCs with their own clipboards: a
  text the service writes late is not sent back, not even when a clipboard history offers it
  again 10 s later, and `cbb copy` of the text already held is still a copy (Y24, Y25); a
  password manager's mark keeps the text on the computer, also when put back without it
  (Y31); a received secret carries the marks and is gone after its minute (Y32).
  `setup-windows.ps1` registers a third task that runs the bench's scripts in the signed-in
  session, and lets only that user, administrators and the system write to its folder.
- The bench's `desktop` suite pastes and types from the root into a window on Windows: the
  text arrives exactly, 1 MiB pasted and 4 KiB typed, the clipboard's own text comes back and
  nothing is copied to the group (T3, T5); a secret paste is in no log (T11); the log of
  pastes names each one without its text (T12).
- The bench's `desktop` suite also checks each device's log, the Windows and Mac services'
  logs rotated past 1 MiB (I21); `cbb copy` on purpose in every mode (M2); one Linux agent per
  session and a restarted one (H2); tmux's copy and paste keys (H3); and a large copy's
  progress in `cbb status` (O13).
- CI runs the tray app's window in a headless Chrome or Edge against its real Go side: the
  colours and layouts, collections, Russian, error details and the admin actions (A5, A8,
  A9, A15, A16, U12); the bench's coverage counts such CI tests as `ci`. XCUITest drives
  the iPhone app's screens before a group on the simulator and the Mac app's window with no
  service, and Robolectric the Android app's screens (A2, A4, A14).
- The bench's time suite checks certificates near the end of the group CA: a new member's
  certificate ends with the CA, and neither it nor the root's is renewed past it (K5).
- The bench's fleet and time suites take `-coverdir DIR`, where containers running a `cbb` built
  with `-cover` write which code the cases ran.
- `docs/protocol.md` gives the exact rule for a signed body: each rule of the strict form has
  a name, the order of the checks is written down, and section 10 has a table of every
  record field with its JSON type, the types that need it and its values; section 15 says
  the same for commands. `testdata/interop/strict-generated.json`, which Go's
  `TestStrictGenerated` writes from these tables, holds some 2000 bodies of records, commands
  and manifests with the verdict and the rule each one tests; Go, the lite member and both
  phone kits read it, and the Go test fails when the file is not what the tables give.
- `testdata/interop/strict-files.json`, written by Go's `TestStrictGeneratedFiles` the same
  way, holds some 1500 bodies of server credentials and release files; all four
  implementations read it.
- `testdata/interop/strict-mutants-1.json` and `-2.json` hold 485 record bodies changed byte by
  byte from valid ones, each with the verdict of the tables; all four implementations read
  them.
- Differential fuzzing (`docs/differential.md`): `tools/difffuzz` changes the bodies of the
  interop vectors and their record sets at random from a seed, each of Go, the lite member and
  both phone kits writes its verdict on every case, and the `differential` job of CI fails on
  any case they read differently. A nightly workflow runs it with a fresh seed and more
  cases, and the native fuzz targets of the readers of network input: Go's `FuzzRecordBody`,
  `FuzzCommand`, `FuzzRelayWire` and `FuzzForwardWire`, and the lite core's `cargo fuzz`
  targets.
- The two text diagrams of `docs/design.md` (the system context and the containers) are
  pictures now, drawn by `tools/diagrams` like the others, with a light and a dark theme.
- On the website the pictures of the documentation are drawn in chalk on a board in a walnut
  frame, like every other picture of the site, in every language, and are drawn in once as
  they come into view. The files in `docs/images` are unchanged, so GitHub shows them as before.
- The users' guides (`docs/guide`), the lab among them, in Chinese, Hindi, Spanish, Russian, Arabic, Swahili and
  Hebrew, opening inside the website's own layout with its header and language menu, with
  the text inside their pictures translated; the index's descriptions are translated too.
  Every other page of the documentation stays English and opens on GitHub from the index.
  `site check -strict` and `site docs-sync` keep the translations in step with the pages.
- The website's code signing policy (`/code-signing.html`), which SignPath Foundation asks
  for: who signs the Windows programs and who approves it, linked from the download page and
  from every page's footer. The privacy page now says what the programs send outside the
  group and who is responsible for the policy.
- The project's release root keys: two P-256 keys made on two YubiKeys, with the PIN and a
  touch for every signature, in `internal/release/roots` with Yubico's attestation that
  they were made on the keys. `get.sh`, `get.ps1`, `cbb update`, the lite member's
  `cbb update` and the Android app's own update now check releases against them; a release
  before 0.6 has no signed files, so a new `get.sh` or `get.ps1` installs one only with
  `CBB_VERIFY=skip`.
- `release-sign publish`: one command on the maintainer's Mac signs a release and publishes
  it (the draft's attestations checked, `keys.json` kept or signed again by a root,
  `release.json` and `stable.json` signed, all of it checked under the pinned roots). The
  release workflow now leaves a draft, and the new `published` workflow updates the Homebrew
  tap once the release is published.
- The current `keys.json` and `stable.json` live in the repository's branch `channel`, as a
  published release takes no new files: `get.sh`, `get.ps1`, `cbb update`, the lite member and
  the Android app read them there, and `get.sh` and `get.ps1` install the release
  `stable.json` names. A channel key on cbb.tools (`use` `channel` in `keys.json`, which signs
  channel files only) renews `stable.json` every week (`release-sign extend`), and the daily
  `channel` workflow checks it, commits it to the branch, and opens an issue when
  `keys.json` or `stable.json` is close to its expiry.
- `get.sh` and `get.ps1` take only release keys for `release.json`, no longer every key of
  `keys.json`.
- The release keys on the two YubiKeys (PIV slot 83) with their attestations, in
  `internal/release/roots/release-keys.pem`, checked by `TestReleaseKeysAttested`.
- docs/own-build.md: what ties a build to this project's releases, and how a fork or a
  build of one's own uses its own roots and addresses; `TestProjectAddresses` checks that
  every copy of the project's addresses matches `internal/update`.
- SteamOS: `install.sh` (and so `get.sh`) puts CBB in `/opt/cbb`
  on a Steam Deck, whose system files each update replaces, and lists its files in `/etc`
  in SteamOS's keep list, so the install and the device's group survive SteamOS updates;
  cbb update keeps its folder in `/opt/cbb-update` there. Not yet run on a real
  Steam Deck.
- Rootless installs on Linux: `get.sh --rootless` and `install.sh --rootless`, run
  without `sudo`, install the full member for one user as systemd user units, with its
  files in the user's home. Its hello and device record say `rootless`, and it is never the
  group's root, an admin or a hub, not even after a warning: the service refuses the keys,
  the root and the phones refuse to make it an admin, and `cbb status` and the phones'
  device pages show it. The lite member installs this way too (`get.sh --lite --rootless`),
  without the text console target and the reboot action, which need root.
- The roadmap plans Apple Vision Pro (item 40).
- The model of the device tiles' own order and collections, for the apps' Arrange mode
  that follows: the same rules in the tray app (Go), the Android kit (Kotlin) and the
  Swift kit, checked against shared vectors in `testdata/arrangement`. It is kept on each
  installation and never sent to the group.
- The iPhone and iPad app arranges the devices: Arrange devices in the "…" menu or
  Arrange on a long press, then drag the tiles, drop a device on a collection to put it
  in, or use the same changes in each tile's menu and VoiceOver's actions. A collection
  is a tile with its devices' icons and how many are online, a section in the list, and
  a page of its own. With more than 12 devices Home has a search and the filters Online
  and Needs attention.
- The Android app arranges the devices the same way: Arrange devices in the ⇅ menu or
  Arrange on a long press; in Arrange mode a long press drags a tile to where it is
  dropped, each tile has a ⋮ menu with every change, and TalkBack has the moves as
  actions.
- The tray app arranges the devices too: the ⇅ button turns Arrange mode on, where the
  tiles and rows are dragged, a right click or a tile's ⋮ button opens its menu, and Alt
  with the arrow keys moves the focused tile. A collection opens its own page; the
  arrangement is kept in `desktop.json`.
- The Mac app arranges the devices as well, with the Swift kit's model: Arrange devices
  in the toolbar, drag and drop, the same changes in each tile's right-click menu and
  VoiceOver's actions, and Option with the arrow keys for the focused tile.
- The Apple Watch and the Wear OS watch list their phone's devices in its order: those
  in no collection, then a section for each collection.
- The Android app can act as a Bluetooth keyboard (Settings, Bluetooth keyboard): it types
  the clipboard, or remote pastes when the user sends them there, into a paired TV,
  tablet, console or computer, which needs nothing installed. The user picks the device,
  its layout (English (US) or Russian, the Nano ESP32's key tables) and the speed. A text
  with characters the layout cannot type is refused, and the app names them. A phone whose
  maker left the HID Device profile out says it cannot act as a keyboard.
- `cbb keyboard` makes a Linux computer a Bluetooth LE keyboard (HID over GATT through
  BlueZ) for a TV, tablet or computer near it: `pair` makes it discoverable for two minutes,
  `type` types a text there, and `on -pastes` sends remote pastes there. It uses the same
  layouts as the phone and the Nano.
- `cbb remote` makes a computer the remote of a TV on the home network, so that it types a
  text, or the group's remote pastes when the user sends them there, into the field open
  on the TV. An Android TV or a Google TV pairs once with the code it shows (the Android TV
  Remote v2 protocol of the Google TV app, its certificate pinned); a Roku is taken only
  with `-consent`, as its External Control Protocol is plain HTTP. A TV is reached only on
  the home network, and the errors say which TV failed and why: no text field open, the TV
  reset, or the Roku's "Control by mobile apps" off. Not yet tried on a real TV.
- iPad: keyboard shortcuts (Command-R sends or fetches, Command-N adds a device,
  Command-comma opens Settings, Escape closes a device's details), and CI runs the app's
  tests on an iPad simulator as well as an iPhone one. The iPad's Settings no longer speak
  of a paired Apple Watch.
- The Android app's F-Droid build, `cbb-fdroid-X.Y.Z.apk` in each release: the
  same app without Google Play services, so without the Wear OS watch, and without its own
  update, which F-Droid does. It builds reproducibly, as F-Droid needs to publish our signed
  APK, and CI checks it; the recipe for fdroiddata and the store texts are in the repository
  (docs/apps.md, "F-Droid"). The Android apps' version is now in
  `apps/android/version.properties`.
- `cbb update` installs the newest signed release on a computer installed with `get.sh`,
  `get.ps1` or a release archive (Linux, OpenWrt, FreeBSD, macOS, Windows): it checks
  `keys.json`, `stable.json` and `release.json`, the archive and the programs in it, runs the
  new release's own installer, and puts the previous programs back when the service does
  not report the new version within a minute; automatic updates then skip that version.
  `-check` only says whether there is one, `-to VERSION` takes a release's `min_from`, and
  a copy from Homebrew, winget, Docker or a package gets its tool's command. Updates come
  from GitHub, else `dl.cbb.tools`, or a mirror set with `cbb update -mirror`; each check
  sends no version, system or group data. On Windows the new programs must carry the
  installed ones' Authenticode signer once they have one.
- Automatic updates: the installers ask once (`--auto-update on|off`, `-AutoUpdate`,
  `CBB_AUTO_UPDATE`), and `cbb update -auto on|off` changes it; a systemd timer, a launchd
  job, a scheduled task as SYSTEM or cron on OpenWrt and FreeBSD checks once a day. The
  installers record how the program was installed, and the uninstallers remove the timer
  and cbb update's folder.
- The group passes the newest signed release around (docs/protocol.md, section 16, "In the
  group"): `cbb update` hands the files it checked to the service, members send them to
  peers whose hello names an older one, and each member checks them as a download is
  checked. `cbb status` says when a newer release is out and lists each device's version,
  marking the older ones; the tray app offers "Update to X", which runs `cbb update` as the
  administrator. The archives pass through the group too: a member keeps the archive it
  installed and serves it, and `cbb update` takes it from the group before downloading.
- The lite member's `cbb update` on Linux and OpenWrt, as the full member's: the signed
  files checked with `core/`, the download through the system's curl, wget or
  uclient-fetch, the archive's installer, the rollback, `-check`, `-auto on|off` and
  `-mirror`; its installer now asks about automatic updates too.
- The Android app updates itself when it was installed from a release's APK (docs/apps.md,
  "Updates"): Settings checks for a newer release and installs it through the system's
  installer after checking the signed release files, the APK's hash and its signing
  certificate; "Update automatically" does this once a day. A copy from a store is left to
  the store.
- The Nano ESP32's USB port as a keyboard (`usb keyboard` on its console): a boot keyboard
  and a serial port for the console on the chip's OTG controller, `type TEXT` with the
  layout active on the host (`layout us` or `ru`) at a set rate (only in a build with the
  feature `console-type`, which the default firmware leaves out), and `flash` to restart into
  download mode. A text with characters the layout cannot type is refused, naming them. The
  layouts' key tables are in the protocol core (`cbb_core::keyboard`). Remote paste through
  the keyboard follows the board's sync.
- The Nano ESP32 as a Bluetooth LE keyboard (`ble on` on its console): HID over GATT with
  trouble-host beside Wi-Fi, for TVs, tablets, phones and computers that take BLE
  keyboards. `ble pair` makes it discoverable for two minutes; it keeps up to four paired
  hosts in flash under an address made from its Bluetooth MAC, types only on a paired host
  over an encrypted link, and `ble forget` forgets them. `type` goes to a connected
  Bluetooth host first, else the USB keyboard.
- The Android app on a TV (Android TV, Google TV, Fire OS; docs/apps.md, "Android TV"):
  a launcher banner, every control on the D-pad with a visible focus ring, and no touch
  screen or camera needed. A TV joins a phone's group by the QR code it shows, as a member
  without an admin key, says `tv` in its hello, starts receive only and takes remote
  pastes. A paste that the system's stopped accessibility service could not make says so.
- The `watch` role for a watch's admin key (docs/protocol.md, section 10, rule 8), in Go,
  the lite member and both phone kits, with interop vectors: a watch freezes admin
  computers, removes ordinary devices and signs only the commands that turn things off and
  quick actions; it never admits devices, removes an admin, takes the group over or acts as
  a hub. Any admin can freeze a watch; removing one takes the root or an admin phone.
  The root phone makes its Apple Watch or Wear OS watch an admin in Settings: the watch
  makes the key in its Secure Enclave or Keystore, only with a passcode (and wrist detection
  on the Apple Watch), and the key works only while the watch is unlocked.
- Emergency actions on an admin watch: a device on the watch opens what the watch may do to
  it (freeze an admin computer, remove an ordinary device, turn remote paste, quick actions
  or sync away from home off, run a quick action marked for a watch). The phone builds what
  the watch signs, the watch checks it, asks for a tap and signs it, and the phone carries
  it into the group.
- The `away-off` command turns sync away from home off on a member (`cbb global off -on
  DEVICE` on an admin computer); turning it on stays each device's own decision.
- Quick actions take `watch` in `-by`, for actions a watch may run.
- The bench's catalogue for 0.6: 287 cases in one line each,
  by area, with where each runs (real devices, a fleet of containers, a time-scaled build,
  a test release feed, UI automation, a person) and what it still needs; and every function
  of the product with its cases. `testbench coverage` counts
  how many functions have a case, how many run by themselves and how many the harness runs
  today; `testbench all` runs every suite in turn and ends with that table.
- The bench's `faults` suite: a bad network at the hub, a blocked member port, a hung and a
  stopped service, a damaged `identity.json`, each taken back by a timer on the device;
  every error it expects is checked with `CBB_DEBUG=0` and `1`.
- The bench's devices with `os = "netns"`: a second full member on a Linux host in a network
  namespace of its own, whose only way out is a SOCKS5 proxy through tun2socks, such as a
  VPN's local inbound, so that one server tests sync away from home both directly and
  through the VPN (`tools/bench/setup-netns.sh`).
- The bench's `fleet` suite: full members in containers on the controller, thrown away after
  each run, for the cases that need many devices or would harm the real ones: the pairing
  window, admins and their limits, freezing, removal, a takeover, two groups side by side,
  network splits, the modes, junk on the member port, restarts, remote paste into root's
  tmux with each refusal and its reason, and up to 32 members.
- The bench's time-scaled build (`go build -tags benchtime`, never released): certificates,
  their renewal and the server credentials' periods run 100000 times faster, and
  `CBB_TEST_CLOCK` moves a member's clock. The `time` suite runs it in the fleet: renewal,
  new periods, and a certificate that ends while no admin is on; at the real pace
  (`CBB_TEST_SCALE=1`), members whose clocks are in 1970, hours, days or years ahead.
- The iPhone app asks iOS for background app refresh: now and then iOS runs it for a few
  seconds, and it hears of the group's events then, without being opened. Push
  notifications follow with the Apple developer account.
- Hardened systemd units for the servers, `cbb-forward.service` and `cbb-relay.service`, in
  the Linux archive; docs/admin/self-hosting.md installs them and says what the server
  keeps, what its hosting provider sees, and what a system VPN on a device hides.
- BRAND.md: which builds are official and how to check them, what belongs to the project
  (the icon, `cbb.tools`, the release keys), what anyone may do without asking, and what a
  build with changes should not do; it names the other projects called CBB.
- A commercial license is available without the AGPL's obligations; ask with the new
  **Commercial license** issue form.
- The text of docs/protocol.md is under CC BY 4.0, so anyone may write a compatible
  implementation under any license.

- Signed releases: `keys.json`, `release.json` and `stable.json` describe each release and
  are signed by release keys that two offline root keys certify (docs/protocol.md, section
  16). `tools/release-sign` makes and signs them with a key in a file, on a YubiKey or in
  the Mac's Secure Enclave, and `get.sh` and `get.ps1` check them before they install, once
  the project's root keys are pinned (`CBB_VERIFY=skip` installs unchecked).
- Where a device keeps its keys: hellos say `key_store` and device records `store`, a file
  or hardware, and `cbb status` shows it in a KEYS column (docs/protocol.md, section 17).
- The Android app makes its keys with an attestation challenge, so the Keystore can later
  prove that they live in its hardware.
- The website for cbb.tools (`site/`, built by `tools/site`): the start page, download, and
  security and privacy, in English, Chinese, Hindi, Spanish, Russian, Arabic, Swahili and Hebrew
  (right to left for Arabic and Hebrew). It presents the two kinds of group, with a
  computer at its heart and phones only, and says why it recommends a computer. "/"
  picks the visitor's language by the language they picked before, their country (a local
  DB-IP database on the server, nothing logged) and their browser; English otherwise.
  The start page leads with "One clipboard to rule them all" and what it does, then the
  platforms, a comparison with sending yourself a message and one with Apple's Universal
  Clipboard, Windows clipboard sync, KDE Connect and Pushbullet, platform by platform (from
  their makers' pages, dated), three steps to start with a board each, uses and questions; every page ends with a
  next step, and a phone keeps a "Download" button at the bottom of the screen. A dark and a
  light theme, following the system or the reader's choice in the header; the download page
  puts the reader's system first, and every command has a copy button. Short CSS-only
  motion (the hero's chalk is drawn in on load, every other board's drawing, table or
  commands as it first comes into view; then a little living chalk: a spark runs along the
  main board's wire and back, the steps' arrow, command and camera move, the groups' links and
  our row in the tables are gone over again, a cursor blinks after each command, and the
  chalk's grain shifts as in a hand-drawn film; each movement eases in and out), off for those who ask for less motion; one small
  script of its own, and every page works without it. A link's picture in each language; a
  print style. Error pages (404, 5xx) in the visitor's language, Open Graph, canonical and
  hreflang links, `sitemap.xml`, `robots.txt` and schema.org data for search engines. nginx with its ACME module serves it over
  HTTP/2 and HTTP/1.1 (`site/deploy`), and CI checks every translation. Visits are counted
  by GoatCounter on the same server, without cookies and without storing addresses. Until the
  launch the site is closed: everyone sees "the website opens soon", and a secret link opens
  the whole site in the owner's browsers. CI validates its HTML and runs Lighthouse on it;
  the download page takes the latest version from this changelog; TLS 1.2 and 1.3 only,
  pre-compressed files, a long-cached stylesheet and script, preloaded fonts, `security.txt` and a web manifest.
  The design is art deco: gold lines and glass panes on dark wool felt, like the cloth of a
  billiard table. The pictures (a computer and a phone joined through the key, and each kind
  of group as devices around its heart, a desktop with its system unit among them; the three
  steps: the phone downloading the app, the computer's one command, the phone's camera
  framing the computer's QR code) and the tables are drawn in chalk on black school
  boards with a faint grid, in frames of old walnut; rough.js draws the lines once
  (`site/chalk.js`) and `site/textures.py` makes the wood and the felt. On a phone: a
  sideways menu, the languages in a sheet from the bottom, a docked download button, and the
  servers' table as a list. The download page writes the commands for Linux, Mac and
  Windows on one board, and the whole command for the lite member. The fonts (Forum, Jost, IBM Plex Mono and Caveat, under the OFL)
  are served by the site itself, so nginx allows `font-src 'self'`. The text under the
  centred headings spans the page's width.
- Proven keys: a phone sends the attestation of its member key in an `evidence` message,
  and the group's root checks the Android Key Attestation chain (both Google roots, the
  phone's verified boot) and records the device's keys as `proven`, which `cbb status`
  shows as "proven hardware" (docs/protocol.md, section 17, "Evidence").
- Revoked attestations: a mirror on cbb.tools signs Google's revocation list of Android
  attestation keys every day (`attest-status.json`, with a status key that `keys.json`
  certifies only for it), and the group's root, a computer or a phone, takes it and records a
  phone whose chain was revoked as only in hardware (docs/protocol.md, section 17).
- Keys in the TPM: a Linux computer with a TPM 2.0 makes its member and admin keys in it
  when it joins a group, the identity file keeps only the TPM's blob, and the device counts
  as hardware (`internal/tpmkey`, docs/protocol.md, section 17). The installer lets the
  service reach `/dev/tpmrm0`; `CBB_TPM=off` keeps new keys in a file. The TPM seals the
  WireGuard key of sync away from home too, and a key already in `tunnel.json` moves in.
- Proven TPM keys: a computer whose TPM holds its maker's certificate proves its member key
  to the group's root (`TPM2_Certify` by an attestation key, credential activation), and the
  root records it as proven hardware (docs/protocol.md, section 17, "TPM evidence"). The
  makers' certificates ship in `internal/attest/tpmroots`.
- The guide "Keys and attestation" (docs/guide/keys.md): where each device keeps its keys,
  how Android phones prove it, and the three key levels.
- Remote paste, the protocol and the service (design.md, "Remote paste"): an admin signs a
  `paste` command (`cbb paste -on DEVICE`, from standard input or the clipboard, with
  `-type`, `-enter` and `-secret`), and a member whose user turned it on (`cbb
  paste-receive on`, with `-enter` and `-console` as separate switches) hands the cleaned
  text to a watcher that offers to paste, within one a second and 30 a minute per sender,
  and keeps a log of the last 100 pastes without their texts. Any admin turns it off on a
  member or on all (`cbb paste-receive off -on DEVICE`, `-all`) (docs/protocol.md,
  sections 8 and 15).
- Remote paste targets on Linux: the desktop connector of an X11 session pastes through
  the clipboard and Shift+Insert, or types with XTEST in any layout, and refuses while the
  session is locked or the screen saver is on; in tmux, `cbb paste-helper tmux`, which
  cbb.conf starts, pastes into the active pane of the client used last, and
  refuses when no one is attached. On Wayland compositors with virtual keyboards (sway,
  Hyprland, labwc), the desktop connector pastes through data-control and Shift+Insert, or
  types any character through a keymap of its own; it also refuses while swaylock or
  another locker runs. On the text console, `cbb paste-helper console`, which `install.sh
  --console` runs as the `cbb-console` unit with `CAP_SYS_ADMIN` alone, types
  into the active console where a user is logged in. A text with a line break goes to tmux,
  a console or the keys only when the user allowed Enter, since it would run there.
- Remote paste on GNOME and KDE: the desktop connector presses the keys through the
  RemoteDesktop portal (the ei protocol, `internal/ei`). The first paste opens the portal's
  dialog on the device and is refused until the user allows it; the portal's restore token
  keeps the consent. It pastes and presses Enter, and refuses typing, whose keys would follow
  the user's layout. In a Wayland session the X11 connector of XWayland uses it too, since
  XTEST's keys reach only X11 programs there.
- `install.sh --uinput` (and `get.sh --uinput`) adds the uinput helper, `cbb paste-helper
  uinput` in the `cbb-uinput` unit: a virtual keyboard that presses only
  Shift+Insert and Enter for the desktop connector of the session on the screen, so that
  remote paste works on GNOME and KDE without the portal's dialog. It presses them only for
  a remote paste that the service took under the paste switches and handed to that
  session, asking the service for each, only for the user of the active graphical session,
  and never on a login or lock screen; its socket is open to the service's group only.
- Remote paste on Windows: the clipboard agent pastes into the window with the focus
  through the clipboard and Ctrl+V, or types any character with SendInput's Unicode keys.
  It refuses on the lock screen and under an administrator prompt, and when the window with
  the focus runs as administrator, since Windows drops keys sent to it.
- Remote paste on a Mac, through the Mac app, which macOS lets press keys once its user
  allows it in Accessibility: it pastes through the pasteboard and Cmd+V, marked so the
  agent does not sync it, and gives the pasteboard its items back, or types with Unicode key
  events. It refuses on the lock screen and while Secure Keyboard Entry or a password field
  holds the keyboard. Without the app, a Mac says it needs it. The app's Settings show
  whether it may press keys.
- "Paste on it…" in the iPhone and Android apps: an admin phone puts a text where a
  computer's focus is, pasted or typed, with Enter or as a secret if asked, after Face ID or
  the fingerprint.
- Remote paste onto an Android phone: once its user turns it on in Settings, an admin's paste
  goes into the focused text field of another app through the accessibility service, pasted
  or typed, with Enter from Android 11. It refuses while the phone is locked, keeps a log of
  the last pastes without their text, and names the sender in a notification.
- Remote paste onto the lite member: `sudo cbb paste-receive on` there lets the group's admins
  put a text into the tmux pane in use, and with `-console` into the active text console,
  through `cbb paste-helper tmux|console`, with the full member's rules, limits and log.
  `install.sh --console` now installs the console helper's unit for the lite member too.
- Commands reach a member this one is not connected to: a member connected to it, such as
  the hub, passes a `mode`, `paste`, `paste-off`, `action` or `actions-off` command on and its
  result back.
- Quick actions on the computers (docs/protocol.md, section 15): `cbb action -on DEVICE NAME`
  on an admin runs a preset on another device, `lock`, `sleep`, `reboot`, `shutdown` (both a
  minute later), `cancel-shutdown` or `restart`, and the command carries only its name. Each
  is off until the device's own user runs `sudo cbb action enable NAME`, which says what it
  allows, may limit it to the root, admin phones or admin computers, and on Linux writes the
  polkit rule for logind that it needs, and nothing more. Reboot and shutdown take only admins
  whose keys are in hardware unless the user allows keys in files. Limits per sender and a log
  of the last 100, as for remote paste; `cbb action off -on DEVICE` or `-all` turns them off
  from afar. Linux runs them through logind; a Mac and Windows through the agent of the user
  signed in (`pmset` and loginwindow's Apple events on a Mac, where the minute before a
  reboot is the agent's; `LockWorkStation`, `SetSuspendState` and `InitiateSystemShutdownEx`
  on Windows, which warns the users signed in).
- Quick actions of the user's own: `sudo cbb action add NAME [-by KINDS] -- PROGRAM ARGS`
  on a computer adds an action that runs PROGRAM, by its full path and with those arguments
  only, as the user signed in, through the agent; only its exit status goes back, and it
  must end within 15 s. `cbb action remove NAME` takes it away.
- Quick actions on the phones: a member's hello names the actions that are on there
  (`actions`), and an admin phone shows them on the page of a computer or a lite member, runs
  one at a tap (reboot and shut down ask again) and turns them all off. The Swift and Kotlin
  kits sign and check `action` and `actions-off` commands, with cross test vectors from Go.
- Quick actions on the lite member: `reboot` (a minute later, through `shutdown -r +1` and a
  polkit rule), `cancel-shutdown` and `restart`, each off until `sudo cbb action enable
  NAME` there; its hello names the ones that are on, and `core/` checks action commands
  and their signers against Go's vectors.
- Images and files, the first step (design.md, "Images and files"; docs/protocol.md,
  section 4): a `media` event carries a manifest of the copy's parts with their sizes and
  SHA-256, and members fetch the content with `get` from one that serves it, in binary
  chunks padded to 16 KiB that go only while no event waits. The service keeps what it holds
  in a cache in its state directory (the current copy, older ones for 10 minutes, nothing
  after a restart) and fetches a copy its mode takes, from the origin first, up to its limit:
  `cbb config max-copy` (100 MiB) and `max-copy-away` (25 MiB), at most 1 GiB. `cbb copy
  FILE...` sends files and folders (links left out, names made safe for every system), `cbb
  copy -type png FILE` an image, and `cbb paste -o DIR` saves them, never over a file and
  never executable; `cbb status` shows a fetch in progress. Until the desktop connectors
  take images and files, they, the lite member and the phones get only the copy's text, and
  the Swift and Kotlin kits and `core/` check manifests against Go's vectors.
- Images in the desktop connectors (design.md, "Images and files", step 2): a PNG or JPEG
  copied on Wayland, X11, a Mac or Windows goes to the group, and a received image is
  written there as the image with its text next to it. Wayland and X11 offer and read
  `image/png` and `image/jpeg` (large ones in INCR pieces on X11); the Mac reads PNG, JPEG
  and TIFF (sent as PNG) and writes the image and a TIFF; Windows reads the registered `PNG`
  format, `CF_DIBV5` and `CF_DIB` (converted to PNG) and writes PNG and `CF_DIBV5`. A
  clipboard with a text and an image is sent as text, and files are left out until the next
  step. On the control socket a watcher asks for images with `images`, gets a `write` of
  kind `media` once the copy is in the cache, and reports its own with `copied-media`
  (docs/protocol.md, section 8).
- Files and folders in the desktop connectors (design.md, "Images and files", step 3):
  files copied in a file manager go to the group, and a received copy is saved in the
  user's cache, a folder for each copy readable only by the user and removed 10 minutes
  after a newer copy, and put into the clipboard as copied files. Wayland and X11 read and
  write `text/uri-list` and `x-special/gnome-copied-files` with the paths as text, and
  offer written files to Flatpak apps through the FileTransfer portal; the Mac reads and
  writes file URLs, as the Finder copies them; Windows reads and writes `CF_HDROP`, with the
  drop effect that makes Explorer copy them. A cut is taken as a copy. Received files carry
  the quarantine mark on a Mac and the Mark of the Web on Windows, also those `cbb paste -o`
  saves, and nothing is made executable. A watch request asks for files with `files`.
- Content in the phones' kits (design.md, "Images and files", step 4): the Swift and Kotlin
  kits speak `get`, `missing` and the binary chunks, serve the parts of the phone's own copies
  from a store, and fetch a received copy's parts from the members that serve them, its
  origin first, checking the hash; their hellos then say `media`. `testdata/interop/content.json`
  holds Go's frames for them, and the Go test that plays the phone sends a picture each way.
- Images and files on the phones (design.md, "Images and files", step 4; apps.md): the button
  sends an image on the clipboard as PNG or JPEG (HEIC and other formats converted) and
  fetches a computer's image, which also comes by itself as a text does (on the iPhone while
  the app runs, to this phone only); the button saves received files in Downloads on Android
  and in the app's folder in Files on the iPhone. Share sends images and files: up to 100 MiB
  on Android, 50 MB from the iPhone's share extension, which stays until a computer fetched
  them.
- Images and files away from home (design.md, "Images and files", step 5): the hub that
  serves fetches each copy of the group within its limit away from home, also in a mode that
  keeps its own clipboard out, and serves it to the members that reach only it, both ways.
  Through its tunnel it serves only copies within that limit (`cbb config max-copy-away`),
  so the hub's limit caps its whole star; a larger copy stays at home and the hub logs it.
- Formatted text in the desktop connectors (design.md, "Images and files", step 6): text
  copied with its formatting in a browser or an office program on Wayland, X11, a Mac or
  Windows (`text/html`, `public.html`, `HTML Format`) is pasted with it on the other
  computers, and as plain text on the phones and the lite member. A secret's formatting is
  never read; formatted text over 8 MiB, or with a text over 256 KiB, goes as its text alone.
  A watch request asks for it with `html` (docs/protocol.md, section 8).
- Server credentials (docs/protocol.md, section 18). The group lives in periods
  of about 30 days: a computer that is the group's root signs, inside the group, a fresh tag
  for the servers and a fresh period key, every member signs a fresh server key with its
  member key (both in the TPM where there is one), and the period key signs the hubs' and
  the members' credentials: hashes of the server keys, padded to 4, 8, 16 or more entries,
  with a version and an expiry. A removal or a takeover starts a new period at once. A hub
  registers with its forwarder, and a device with its relay, with these credentials and a
  certificate of its server key, so the servers no longer see the group's records, roots,
  device IDs, names or dates, and cannot link a group or a device from one month to the
  next. The relay knows the devices by pseudonyms, the hashes of their server keys, gets a
  fresh WireGuard key at each registration, and drops a device a newer members' credential
  leaves out; a relay that serves a fixed list of groups also sees the period credential and
  the group's roots. Devices and phones that do not sign credentials yet register as before.
  The lite member's core and the phones' kits read and check the credentials with the same
  vectors. Both phone apps keep them, pass them on, and sign their server keys; a root phone
  signs a new period while the user's last Face ID or fingerprint lasts, and the lists with a
  period key in the Secure Enclave or the Keystore. Once the members' credential lists a
  phone's server key, the phone registers with a relay by the credentials too, under its
  pseudonym (`cbb_tunnel_relay_credentials`).
- The hub takes a new WireGuard key, new AmneziaWG settings and a new VLESS user ID for its
  clients with each period of the server credentials (docs/protocol.md, section 11, "The
  hub's key"): its offers always give the next ones ahead of time, and when a new period
  comes the hub serves with them at once and registers again with its forwarder under it,
  staying under the old period until then, so the forwarder cannot link the group's traffic
  from one month to the next by any of these three (the hub's address and port, which it sees
  with every packet, stay as the network gives them). The forwarder makes a group's XHTTP path
  from its VLESS user ID, so the hub knows the next path too; a hub whose user ID the forwarder
  already holds for another group takes a new one. The lite member and both phone apps try a
  hub with its next key and settings too, so one that was away when the hub moved on still
  reaches it; the phone kits take next settings only to the same forwarder, with the path made
  for the next user ID, and obfuscation the tunnel accepts.
- The test bench resets a Windows device itself: `uninstall.ps1 -Purge`, a check that it left
  nothing, and `install.ps1` from the build's zip, so a Windows VM needs no snapshot.
- FreeBSD: release archives for amd64 and arm64, `get.sh` and an installer with an rc.d
  script that runs the service through daemon(8), and the firewall rules with consent in a
  pf anchor of their own or an ipfw rule set; a CI job runs the Go tests and the installer
  in a FreeBSD 15.1 virtual machine. FreeBSD's uptime clock and system version show in the
  hello; OPNsense and pfSense say they are routers.
- Routers: `CBB_INTERFACES` limits mDNS, the member port and a listening join to the named
  interfaces, so a router never answers on its internet side, even with a private address
  there or its firewall opened by mistake. On OpenWrt the control socket is in `/var/run`,
  the state in `/etc/cbb/state` and the device's form is a router. Release
  archives for mips and mipsle (softfloat), whose tests a CI job runs under qemu-mips
  (big-endian).
- OpenWrt 25.12 and later: `get.sh` installs the full member on a router (`uclient-fetch`,
  mips or mipsle by the package architecture) with a procd service that runs as its own
  user without capabilities, only on the devices of the zones in
  `/etc/config/cbb` (`lan` by default), and starts once NTP has set the clock.
  Its firewall rules are its own procd data, which fw4 loads while it runs, so
  `/etc/config/firewall` is never changed; `cbb global hub` opens the hub's port on `wan`
  this way. sysupgrade keeps the keys and the program. A CI job installs it on OpenWrt
  booted in QEMU.
- OpenWrt package feed: each release can carry `openwrt-feed.tar.gz`, apk packages per Go
  architecture with an index signed by the project's feed key, for
  `cbb.tools/openwrt/<arch>/packages.adb`, so that `apk upgrade` keeps the program current.
- The lite member on OpenWrt (ARM64, ARMv7, x86-64, and MIPS and MIPSel without sync away
  from home, since its WireGuard library needs 64-bit atomics): `get.sh --lite` installs it with the
  same procd service, which runs `cbb run`. The lite member takes `CBB_INTERFACES` too, for
  mDNS, the member port and the QR code's addresses, and its defaults on OpenWrt are
  `/etc/cbb/state` and `/var/run/cbb/control.sock`.
- The test bench takes OpenWrt routers and FreeBSD computers as devices under test.
- The desktop connector on FreeBSD: the clipboard of X11 and Wayland desktops, and remote
  paste through XTEST or the virtual keyboard, from `cbb agent`, which XDG autostart starts
  at login. The lock check reads the processes with ps there and knows KDE's lock screen;
  GNOME's takes no keys without logind.
- FreeBSD: the service opens its mDNS sockets as root and then runs as its user
  (`cbb service -user`), so it shares port 5353 with avahi; when another program still
  holds the port, the error names it.
- OPNsense: the installer adds a plugin hook that names the service's pf anchor in
  OPNsense's ruleset and lists the service under System > Diagnostics > Services. pfSense,
  unsupported: the installer prints the rules to add and starts the service through
  `cbb.sh`.
- In a group of 0.6 a hub registers with a forwarder of the group's own: the root gives each
  forwarder its hub commands name, and its own hub's, a face of its own, whose hubs'
  credential lists the hubs of its `hubs` record; and a hub serves with a key of its own for
  each period of its forwarder's face, as in 0.5.
- In a group of 0.6 the root makes a computer a hub that only passes the copies on (`cbb
  global hub -on DEVICE -forward-only`): its record keeps the right to be a hub and loses
  those to read, send and paste secrets, and the hubs record names it; such a hub refuses to
  copy or paste.

### Changed
- The user guide's pages are rewritten to one standard: each is a tutorial, a how-to or an
  explanation, says what the program does today, and its facts were checked against the code.
  So are the reference (commands, settings, errors, limits, devices, glossary), the
  administrators' pages, the README, the docs' map, the apps' page, the shorter engineering
  pages, the design, the protocol and the wire format; the administrators' pages set a blind
  relay once, on the main device, and say that every device of a group runs the same release.
  The wire format now gives the CBOR element ceiling as 65 535, takes a second signature on
  keys statements, commands and grants, and says a phone sends `push` to a member.
  The core's API page gives every C function, member event, admin action and operation
  with its fields as the code has them; an admin action's `public` is the key's uncompressed
  point.
  The testing page and the roadmap say what is built today; the roadmap's items keep their
  numbers and move to Done or Partly done where the code has them; the rest of the 0.6 core
  (Waves 6 and 7, item 70) is planned for 0.7.
  The maintainers' guide and the audit plan follow the current workflows, keys and servers;
  the limits page gives `stable.json` its 14 days and `attest-status.json` its 8.
  The test bench's pages name the commands and suites `tools/bench` has, the root changed only
  with the recovery key, and the timeouts and thresholds the code uses.
  The guide's Russian, Spanish, Chinese, Arabic, Hebrew, Hindi and Swahili translations follow
  the current English pages.
  The website's words in those seven languages follow its current English pages.
- The website says what 0.6 does: a computer at home is the hub and phones are never one, a
  group of phones meets at a relay, a computer joins by the six digits the phone shows, the
  main device moves only with the recovery key, the iPhone app comes in 0.7 and the HarmonyOS
  app waits for AppGallery. It adds the recovery key, admins, signed updates, copy lifetimes,
  watches, the lab, FreeBSD and OpenWrt, compares with LocalSend too and adds servers and
  terminals to the comparison; the pictures of the steps and of a group of phones show this.
  The guide's and the design's diagrams show the six-digit code, the main device, the Rust
  service with its Go helper, and the Aurora and HarmonyOS apps.
- The apps say hub, forwarder and relay where they said base, connection server and backup
  server, and the termbase holds the hub and turns the old words away.
- The phone apps' accessibility test keeps the element tree with its picture when the audit
  reports an issue it ties to no element, so CI's log shows what was on the screen.
- "How it works" explains first what happens to a copy, then the group, its keys and the
  ways away from home, in the apps' terms and without the commands' flags, which the guides
  and the reference keep. The pictures say a hub is a computer or router at home and that
  a blind relay is your own or the project's; the privacy page lists what the push service
  and the platforms' push services see, and the design and the apps' page describe the
  prompt notifications as built.
- The roadmap: sync away from home by consent (item 58) is planned for 0.7, the check that
  the ways out carry only cbb (item 61) is done, its tests listed in the maintainers' guide,
  and long runs as a condition of a release have their own number (item 71).
- CI splits a job into parts only where the parts finish sooner, and asks for at most five
  macOS machines at once, so none of its macOS jobs waits for another: the phone kit's macOS
  tests, the iPhone's libraries with the latest Rust and the macOS check that a release build
  ignores the test hooks run in the job `test and build (macOS), homebrew, Mac app`, the check
  on the programs that job already built for the archives; the Quint model runs in one job,
  when the core or the model changes; the service tests run in three parts, not seven; the
  Rust workspace's tests in two, not four; and the Kotlin kit's tests in the Android app's job.
- A device writing to a full room checks which removals every admin has acknowledged in one
  pass over its records instead of two passes for each removal and admin: the core's tests at
  the room's limits run minutes faster, and so does each write on a device near them.
- The Go tests of mDNS, the desktop connector, the paste targets, the Bluetooth keyboard and
  the forwarder wait for the event they check rather than for a time: a fake clock, timers the
  tests fire and a signal when the forwarder's state changes take the place of sleeps and
  polling, and the mDNS tests take a fraction of a second instead of 48 s.
- The VLESS tests open each stream once and wait for it to end rather than trying again after a
  pause: the tries had hidden that a group's fifth stream to the mirror is refused while its four
  before are still ending, and the tests now wait for those to end.
- The desktop connector's tests wait for events: a copy another program makes after ours shows
  that ours did not come back as a change (the X server and the compositor keep the order), a
  sync with the compositor that it took the connector's requests, a pipe that xterm or foot
  writes to, the window's map and the end of the portal's keyboard connection; the portal's
  dialog takes its wait from a hook the test fires.
- The desktop window's tests wait for the page to change or for its calls to the app to end, not
  for a time or by asking again: a check that something did not happen looks once no call is
  under way, and the invitation's tests wait for the stand-in for cbb to write the device.
- The release signs the iPhone app's notification extension for TestFlight with its own App Store
  profile (App ID `tools.cbb.push`, App Group `group.tools.cbb.push`); without it the archive
  stopped.
- The tunnel's test of clients reaching the hub no longer expects nothing from the hub before
  the first connection: a client sends its first keepalive as it starts, and the hub's answer to
  that handshake may come first (seen on macOS).
- The desktop window's dialogs for joining with an invitation, inviting a device and moving the
  group here no longer take the close event left over from their last use for the user's answer:
  opened again at once after a join ended, the join dialog ignored its OK, and a new invitation
  could be cancelled by the close of the one before.
- `cbb forward` stops on SIGINT or SIGTERM from before it says it listens; a signal right after
  that line ended it without its clean stop.
- The Bluetooth keyboard stops being visible at the end of its time, not just after.
- More of cbb's tests wait for what they check rather than for a time: the push service's tests
  hold a send with the fake platform and wait for it to arrive there, and wait for the push
  sender to be done with a body (`Sender::wait_handled`); the remote commands' tests move the
  member's clock past its limit of one a second (`CBB_TEST_AHEAD_FILE`) instead of sleeping; and
  the download's test checks that a tool past the limit is stopped, which before checked
  nothing.
- The mesh's tests prove that a copy is not taken again, or an older one is dropped, by a copy
  made after the connection opened that must come first, and that a reach is kept by a key sent
  after it, instead of 300 or 500 ms of silence; the phone kits' tests of calls while the member
  stops wait until every caller has made a call rather than 20 ms.
- The HarmonyOS watch's tests wait for the watch's answer itself rather than one turn of Node's
  event loop, and the control socket's test of a connection within its limit reads it without
  waiting instead of 100 ms.
- The Android app's test of the mode send waits until the copy has reached the phone, which then
  leaves its clipboard alone, instead of 10 seconds.
- The hub's tests under a flood start the client once the flood is under way (the hub asks a
  stranger for a cookie, or the garbage has gone out) rather than after half a second; the
  tunnel's race test checks that each connection is through with a byte sent back before it
  ends the link; and the relay's test of its stop no longer waits 300 ms before the stop.
- CodeQL takes macOS runners only when it has something new to analyze: the release takes
  `main`'s passed analysis of the iPhone app for the tagged commit instead of running it again, a
  newer push to `main` cancels the app's analysis still running for an older one, and the Go
  files only macOS builds compile are analyzed after a merge only when the merge changed them
  (and weekly).
- The VLESS tests tell a refused client from an accepted one by the web server's own events:
  the stream it closed, the site it served for a wrong path or the TLS handshake it failed,
  instead of a second without an answer for each refusal.
- The service tests of remote paste, quick actions, peripherals, the keyboard and the TV remote
  move the member's clock past its limit of one a second (`CBB_TEST_AHEAD_FILE`) instead of
  sleeping a second.
- The core's tests of a lost root with a full room evaluate the records once after each change
  of the root rather than once for each device they look for: the longest of them takes
  seconds, not minutes.
- Tests that did the same slow work again take less time: the release files' tests sign each
  body under each SLH-DSA key once and read the interop vectors from their file rather than
  making them anew, the VLESS tests wait for the packets that must not come back at the same
  time, the image budget's test writes its large PNGs row by row, and the macOS CI job builds
  `cbb` once for its archives, Homebrew's formula and the .pkg. The simulator's library for the
  iPhone app's tests builds without link-time optimization.
- On a pull request the iPhone app's CodeQL analysis starts with the other CI jobs and takes
  the first free macOS runner, instead of waiting for the iPhone app's jobs to finish.
- On a pull request CodeQL analyzes the Go files for macOS alone in CI's macOS job, which builds
  Go on macOS anyway, instead of on a macOS runner of its own: a pull request takes four macOS
  runners at most, not five. `codeql.yml` still analyzes them on main and weekly.
- CI builds the Linux, FreeBSD and Windows targets in one job (`build (Linux, FreeBSD,
  Windows)`) instead of two: the halves of 10 and 14 minutes finished long before the longest
  jobs, so the split took a second runner for no time saved.
- The project's full name is Connect Beyond Borders, everywhere it is written: the apps, the
  stores, the website and the documentation. The short name CBB and the command `cbb` stay.
- CI's Rust tests run their two longest tests, the power cut at every byte of every save and
  the record sets' differential check, in two different parts: the hash of their names had put
  both into the first part, which ran minutes after the others.
- The apps call the group's root the main device on every screen, in every language, and a
  move by the recovery key "moving the group" rather than taking it over. The Russian
  strings drop their colloquial words for an admin, the relay, the forwarder, joining a group
  and hardware for the termbase's, and a YubiKey is held to the phone, not pressed on it, for
  NFC; a text the platforms show alike reads alike on all of them.
- The Mac and the tray app call the recovery by the phones' name: "Move the group to this
  Mac" (or "this computer"), and say that the device becomes the group's main device, not
  its root.
- CI installs the Python packages of the format vectors' generator from
  `testdata/format/requirements.txt`, pinned by hash, and Dependabot keeps them current.
- A phone's one button swaps instead of picking a direction: what the phone's
  clipboard holds goes to the group and the group's copy comes into the clipboard; an empty
  clipboard, or one holding the group's copy, only takes. Opening the app (a start or a return
  from the background, not from the system's own windows or a turn of the screen) swaps
  nothing: a clipboard changed since the app last saw it goes out (the iPhone's change count;
  a stored hash on Android and Aurora; the pasteboard's change events on HarmonyOS, where a
  changed one waits for the paste button), otherwise the group's copy comes in. While the app
  is on the screen every copy of the group is written to the clipboard however old; in the
  background none is. Home shows the last copy that came, from which device and its text (a
  secret without it), with Copy. The core's `cbb_member::button` and ffi's ops `swap` and
  `opened` replace `waiting` and `sends`; `took` stays.
- On Android the accessibility button or gesture (the floating button, the swipe with two
  fingers, or both volume keys held) is the one button on every phone, whoever made it, once
  "Clipboard sync" is on: it swaps the clipboard with the group's copy, as the
  tile and the widget do.
- The bench's phone suite runs on a Mac or Windows with Docker Desktop too: the relay to the
  phone's pairing window listens on the loopback there, which the members reach as
  host.docker.internal, since the fleet network's gateway is inside Docker Desktop's VM.
- A computer or small device writes whatever becomes the group's current copy while it lives:
  its clipboard always equals the group's buffer; a copy made before the current one changes
  nothing ([design](docs/design.md), "Sync model").
- A copy carries its lifetime as plain milliseconds, which its sender takes from the group's
  `copies` record (`ttl_ms` for a copy, `secret_ttl_ms` for a secret), and readers judge it by
  that; `cbb incoming` and the live window are gone, and `cbb ttl` sets both lifetimes.
- The root's own device may be a hub, a phone root without an admin key too, first among the
  phones in the hub order ([protocol](docs/protocol.md), section 11, "Several hubs").
- The coverage check's format gate counts a Rust test marked `// refuses: <rule>` for a rule
  whose refusal depends on what the reader holds; every format rule now has a refused
  vector or such a test, new tests among them for a copy dated past the last wall time, a
  payload that does not open, and saved counters and marks of another shape.
- The desktop app and the Mac app pair as 0.6 does: + opens a pairing window and shows its six
  digits and QR code (`cbb pair -app FILE` in a group writes them for it), and Join a group
  takes a window's six digits (`cbb pair -code`); `cbb pair -qr` says it is gone.
- The installers pair a device in no group by a pairing window's six digits (`cbb pair -code`)
  instead of the QR code of 0.5, and their closing lines say so in every language.
- The protocol's tunnel keys (section 11) and the design's hub describe sync away from home
  on the records of 0.6: the `tunnel` and `hubs` messages, the offer's table, the hubs'
  order, stopping a hub, the hub's key per period, obfuscation and VLESS as 0.6 carries them;
  the messages of 0.5 stay described only for the phones' member until it moves.
- On the records of 0.6 a hub that moves (`cbb global move`) keeps serving its clients away
  from home until the new hub serves and then for up to 5 minutes, while they meet the new
  hub at home or at the group's relay and take its offer there; only then does it tell them
  it moved. A client away with neither home nor a relay loses the hub until it meets the new
  one. The new hub listens on the port of the address it is given.
- The cleaning of a remote paste's text and its refusal of nothing but control characters are
  in the core (`cbb_core::remotepaste`), so that `cbb` and the phones' apps share them.
- The 0.6 format's `hub` command no longer carries its clients (field 12, retired and refused):
  a client gives each hub its key by message `tunnel`, and the pre-shared key is never sent.
- The 0.6 format's `hub` command lists each forwarder as its address with its pin (field 11), so
  the root signs which key a hub takes there and no hub trusts a forwarder on first use; message
  `credentials` (t 11) always names the server its credentials are for by pin and address
  (fields 4 and 5; without field 4 it is refused): the group shows each server a face of its own
  (A-55), made by the root for the project's relay, forwarder and push service. The vectors are written
  again (draft).
- The rule of the group's key level and its messages are in the core
  (`cbb_core::keylevel`), so that `cbb` and the phones' apps share one.
- On the records of 0.6 the group's root changes only with its recovery key: `cbb takeover`,
  `cbb takeover -delay` and `cbb handover` answer so and point to `cbb recovery`.
- `cbb recovery` on a group of 0.6 makes this computer the group's root at once with the
  recovery sheet: a change of root (rule 33) with a new root key, after which the service
  restarts to sign with that key. Every device stays but those named with `-leave NAME`, such
  as a lost root, which the group then refuses; it shows who stays and asks once first. The recovery key on a YubiKey answers
  that it is not on the records of 0.6 yet.
- At home a new device dials the admin's pairing window; one that waits for the group to dial
  it is gone in 0.6, and `cbb pair -qr` on a group of 0.6 says to open the window with
  `cbb pair` instead.
- A home pairing of 0.6 is a home window: an invitation that lives only at the admin, with a
  random ID and six random digits from which its secret comes. The admin shows the digits and a
  QR code that carries them with the ID; the new device scans it, or finds the window by mDNS
  and takes the digits its person types. The digits are CPace's password, so nobody compares
  codes on two screens; a wrong digit spends one of three tries, and one success closes the
  window. Messages 64, 65 and 66 carry CPace alone: the short code's commitment and nonces are
  retired and refused (docs/protocol.md, "Pairing in 0.6").
- The member protocol is `cbb/4` and pairing `cbb-pair/3`, named once in the Rust core
  (`cbb_core::alpn`) and taken by the Go service and both phone kits. A device offers every
  name it speaks, the highest first; a peer's unknown names are ignored, and a device with no
  common name is told the other one runs another version of cbb.
- Members and phones read an address in one spelling before they order it or keep it as a
  home address.
- The phone apps hold their keys and data tighter. iPhone: "Sync clipboard" from Siri or a
  shortcut and the Control Center switch run only on an unlocked phone, and the shortcut's
  answer names the device a copy came from but not the copy; the root and admin keys sign
  without asking only in the minutes after Face ID while the app stays at the front; the
  group's file and the recovery sheet state their file protection. Android: the share sheet
  and the clipboard read only what another app's provider hands over; the questions before
  sending hide windows drawn over them and ignore taps through them; nothing of the app goes
  into a backup or a transfer to a new phone; the Quick Settings tile asks to unlock first;
  the launch extra `ShowErrorDetails` counts in debug builds only (the switch in Settings
  stays); a release build does not sign with a group key that a debug build made without the
  screen lock. A remote invitation's pairing window on a phone hub takes only the connections
  its hub made for the invitation (docs/protocol.md, section 12). Aurora: the join QR code's
  text reaches the log in debug builds only. The core's C functions all stop a panic, and
  `cbb_qr_read` refuses a frame size that overflows before it reads the frame.
- The Aurora app's admin PIN is at least six digits and none easy to guess (repeats, runs,
  short patterns, palindromes, dates, common keypad PINs), checked as it is typed and by the key store;
  a PIN set before still works. The admin token itself says whether its SO PIN was made
  random, and the tries left come from its flags, so clearing the app's data neither stops
  the PIN working nor shows a full seven tries.
- `cbb` and `cbb-helper` build reproducibly: `packaging/build.sh` names the crates' sources
  from `/cargo`, the nightly workflow builds both twice in two folders and compares
  (`.github/reproducible.sh`), and `docs/own-build.md`, "Checking a release", says how
  to check a release against its tag.
- CI runs `site check -strict`: a guide page changed without its translations (and
  `site docs-sync`) fails the pull request.
- The build scripts of `cbb` in Rust (`build.sh`, `mips.sh`, `notices.sh`) moved from
  `member/packaging/` to `packaging/`, beside the installers and archives of the same program.
- Versions and compatibility (`docs/reference/compatibility.md`): which releases work
  together in one group, how to update a group, and what an older device does with something
  newer.
- The notes for coding agents are in `AGENTS.md`, short and pointing to the documents
  instead of repeating them; `CLAUDE.md` only includes it.
- Copied code may sit in a `third_party` directory beside the code that uses it, and
  `tools/repocheck` asks each copied directory for its `README.md` as well as its `LICENSE`.
- The documentation, the website's index and the command line's messages no longer speak of
  a "lite member" or a "full member": every computer and small device runs the one `cbb`, and
  a small device usually without `cbb-helper` beside it. `member/README.md` is now "`cbb` on
  small devices", the command reference's section "Without cbb-helper" replaces "The lite
  member", and pages that set the two programs apart (the device table, the design's routers,
  the protocol's notes on what one of them lacked) say what holds now. `tools/repocheck`
  refuses the old words outside the changelog and the decisions.
- A member does not write to its clipboard a copy made before it last started, whatever its
  age: the rule of incoming copies takes the clock mark saved before the start.
- The core wipes device keys, a secret's text and a copy's key from memory once it is done
  with them, and the service writes no core dump; on Linux other processes of its user cannot
  read its memory.
- Pairing codes are drawn with every code equally likely, and a device that listens for a
  join stops taking an address's connections after three failed attempts from it.
- Channel files (`stable.json`) are signed for 14 days instead of 30, and cbb.tools renews
  them twice a week; the reminders and the monitor warn 5 days before the end.
- Builds for tests only never ship: the tests' hooks (`CBB_TEST_*`, the test clock among them)
  are read only by a `cbb` built with the feature `testhooks` and a `cbb-helper` built with
  the tag `testhooks`; `CBB_STANDBY_GRACE`, `CBB_UP_CHECK` and `CBB_HUB_KEY_AHEAD` are now
  `CBB_TEST_STANDBY_GRACE`, `CBB_TEST_UP_CHECK` and `CBB_TEST_HUB_KEY_AHEAD`, hooks too; a
  release's `cbb` checks updates only against its pinned roots, whatever `CBB_RELEASE_DIR`
  and `CBB_RELEASE_ROOTS` say. A test build does not compile in the release workflow, names
  itself in `cbb version` and is refused by the release workflow, as is a Go program built
  with the tag `benchtime` or `testhooks`.
- The Mac app's Settings are a sheet on its window, as the tray app's dialog, instead of a
  window of their own; "Settings…" in the menu bar item and Command-comma open the window
  with them.
- A phone joins a group with one button, "Join a group", on the iPhone and Android: it always
  joins as a member, and "Join as an admin" is gone. The root makes it an admin later from the
  phone's device page ("Make it an admin"), on a root phone, in the Mac app and the tray, and
  with `cbb admin` on a root computer, with the admin key the phone's hellos now offer (made
  without a prompt; none on a TV). The phone takes its admin CA from the root's admin message
  once it names its key, its device and the current root. The root refuses an admin key that
  the records already name for another device or a root (docs/protocol.md, section 10,
  "Admins").
- The Aurora app has one "Join a group" button too. Joining makes the admin key behind the
  admin PIN (cancelling joins without it, and Settings' "Get ready to be an admin" makes it
  later), the member's hellos offer it, and the root's device page has "Make an admin" for
  phones; the member checks the admin CA of the root's admin message (`take_admin_ca`) before
  the app keeps it.
- The hub and the open relay share their tunnels' connections: the hub holds at most 1024
  at once and 8 for each client, half-open ones included, and the relay's tunnel holds the
  devices' watches, their calls by group and by the address, network and provider each end
  registered from, and connections being opened by the same sources; every client keeps its
  first two connections whatever the others hold, and a connection the app ended is cut when
  the client takes nothing of it for 10 s (docs/relay-budget.md). The relay raises its limit
  of open files at start, holds no more tunnel connections than it allows and logs both;
  its unit and the server compose file allow 65536. A hub checks a
  handshake's `mac1` before its key exchange, asks for a cookie when many key exchanges come
  at once, and shares them each second by network, wide network and provider, with a part
  kept for its clients' rekeys, shared by address and network. A relay gives a registration's setup and each request one
  deadline for the whole exchange. AmneziaWG junk stays within the settings' bounds.
- A phone that is the group's hub registers with its forwarder by the period's hubs'
  credential once that lists its server key, as a computer's hub does (`cbb_tunnel_hub_credentials`),
  so the forwarder learns neither the phone nor the group; until then it registers with its
  member certificate and the records.
- A phone's port for a call it dialed through a relay takes connections of its own user only,
  and the relay's tunnel port closes connections it did not make without holding up the
  others.
- Updates, bug reports and releases are hardened: the updater makes its work folder anew
  unless it is its own and closed to others, and unpacks the archive as root's files; bug
  reports filter more (addresses and host names inside a word, names in any case and as host
  names, words in other scripts) and send a panic's kind and place without the values in its
  message; `bug.cbb.tools` keeps 30 days of reports, answers 503 when full so the apps send
  later, gives each IPv6 /64 and /48 a share of the day and limits each /64's rate; the Docker image gets its version, and `latest` only for a
  newer release, after the release is signed with the offline key, and `release-sign publish` takes the image only
  with the release workflow's attestation; OpenWrt's init script writes the interface list to
  `/var/run/cbb.interfaces`; `get.ps1` downloads into a folder only administrators may change;
  a kept revocation list of Android attestations still counts after a restart once it ran out;
  test roots in `CBB_RELEASE_ROOTS` are taken only from a file others cannot change. The
  cryptography page lists the sealed messages (HPKE with X-Wing) and their keys.
- The variables the end-to-end tests set to change whom `cbb` and `cbb-helper` trust or their
  clock (`CBB_RELEASE_ROOTS`, `CBB_HELPER`, `CBB_TEST_AHEAD_FILE`, `CBB_TEST_ATTEST_ROOTS`,
  `CBB_TEST_TPM_ROOTS`, `CBB_TEST_BLUEZ`) are read only by a build with the test hooks, which
  says so in `cbb version` and its log; a release reads none of them.
- The README leads with what Connect Beyond Borders is in one sentence, sums up its status in
  three lines (the full table moved to docs/parity.md, "On real devices") and lists what it
  also does. The keyboards, the TV remotes, the Nano ESP32 and the ZX Spectrum Next are on
  a page of their own, [the lab](docs/guide/lab.md): experiments, not what 1.0 promises.
- Away from home, the computers that are the group's root or admins come before the phones in
  the order of hubs: a Mac or PC no longer keeps reaching for a phone whose app is
  closed while a computer could serve.
- The apps' strings have one source, `apps/l10n/<language>.json`, from which `tools/strings`
  writes the String Catalogs of the iPhone, Watch and Mac apps, Android's `strings.xml`, the
  Aurora app's Qt translations and the tray's texts; a text the apps share is translated once,
  and `tools/repocheck` fails when a catalog drifts from the source, a translation is missing
  or its format directives differ from the English.
- One archive for each system and architecture: small Linux devices install from
  `cbb-linux-<arch>.tar.gz` like any computer, and `get.sh` and `install.sh` decide what goes in.
  `--no-helper` leaves `cbb-helper` out, for a device that needs none of what it does (keys in
  a TPM, the desktop's clipboard and keys, Bluetooth); a device installed without it stays so
  on later runs and updates, and one installed with it, which the helper may hold the keys
  of, is never left without it. Without the helper the systemd unit gets no address limit,
  whose BPF maps fail on small boards, and the installer pairs at once, as on OpenWrt, which
  always runs `cbb` alone. `cbb update` takes the system's archive, `cbb version` no longer
  names a kind of member, and the crate is `cbb-member`.
- The test bench follows the one archive: the inventory has no `linux-lite` any more, a small
  board is `os = "linux"` (the example's device `small`), and `peer = true` marks a Linux device
  in another subnet, which the bench tells the hub's address with `-peer` and which joins at the
  address `cbb pair` prints. Every Linux device joins as the service's user; I1 runs
  `get.sh --no-helper`; the hub moves and sync away from home skip only a container and a MIPS
  build, which has no tunnel; the quick reset keeps the installer's drop-ins.
- The tunnel's disguise on a hub is now "Strict networks", two switches in the tray, Mac,
  iPhone and Android apps: networks that block VPNs (AmneziaWG) and networks that let only the
  web through (VLESS, which needs the first).
- The apps' settings are simpler: making a device the hub and the hub's tunnel show only with
  the advanced settings on (the hub is chosen by itself), and the Bluetooth keyboard sits in a
  "Lab" section of the advanced settings on Android and Aurora, beside the other things that
  work but are no promise of 1.0. Aurora gets the advanced settings switch, and the tray app
  keeps it on between launches.
- The member keeps the user's order of the device tiles and their collections, in
-- A hub hides its tunnel by default: it speaks AmneziaWG and, at a forwarder, asks for VLESS,
  so sync away from home works on networks that block WireGuard without a setting.
  `cbb global hub -no-vless` turns VLESS off and `-no-obfuscate` with it plain WireGuard;
  `-obfuscate` and `-vless` are gone, and the control socket's `obfuscate` and `vless`
  became `obfuscate_off` and `vless_off`. A forwarder without VLESS registers such a hub for
  UDP alone instead of refusing it.

 The member keeps the user's order of the device tiles and their collections, in
  `arrangement.json` in its state folder, and answers `view` with the tiles ready to draw
  and `arrange` with the user's change (docs/apps.md, "What the member shows"). The iPhone,
  Android, Aurora, Mac and tray apps only draw it: none keeps an order in its settings or
  applies the rules itself, and the core's stateless `arrange` call is gone. The order kept
  by an earlier version is not carried over. The kits' and the tray app's copies of the
  rules and their vector tests go with them; the core's tests, and the tray window's
  stand-in service, keep checking `testdata/arrangement/vectors.json`.
- One list of operations for the phones' member and the computers' control socket
  (docs/core-api.md, "The member's operations"): the same names and bodies on both. Every control
  message is the core's envelope, a request `{"op", "args"}` and an answer `{"ok"}` or
  `{"error", "detail"}`. The operations are named in snake case (`copy_media`, `paste_on`,
  `action_set`, `key_level`, ...); `revoke`, `admin`, `takeover`, `recovery` and `handover` are
  `remove`, `make_admin`, `take_over`, `recover` and `hand_over`. An admin's operation names its
  device in `device` (`rename` takes the new name in `name`, `make_admin` the warning's consent in
  `allow_file_key`), `sync` takes `on` and answers `{sync_off, sync_off_ms, muted, muted_ms}` as
  the new `muted` does, `copy` on a phone takes `kind` instead of `secret`, the phone's
  `devices` answers the socket's devices (`id`, `mode`), and its own mute is `set_mute`. The
  commands of `cbb` keep their names.
- The bench's fleet runs its small devices with the same `cbb` as its computers, as the
  service alone (`-cbb-lite` is gone, `-coverdir` takes the Rust `cbb`'s coverage too), and its
  D3 case checks whom the members dial: one with a higher device ID at once, one with
  a lower ID that publishes `r=listen` at once and one with a lower ID that dials only after
  the fallback, in place of the old check that no one dials a member with `r=lite`.
- CI counts the Rust service's coverage with Go's tests of it as well (`rust-service`).
- A role gives no rights: any admin with `admit` admits a phone without an admin key.
- 0.6 promises what 0.5 did: a device works in a group with devices of its own release, and
  the format may still change before 0.7, where the promise of one release back starts (docs/design.md, "Versions in one group"). SUPPORT.md says
  what keeps a group working if the maintainer is gone.
- Admin actions no longer ask for the password every time. The user confirms them
  with the system's own prompt, checked by the service: Touch ID or the password on a Mac,
  polkit on Linux (with the fingerprint where it is set up), Windows Hello on Windows. One
  confirmation lasts five minutes for the group's everyday changes; making, leaving, taking
  over or handing on a group, making a device an admin, admitting a device, joining a group,
  a hub and sync away from home, taking remote pastes, and pairing a Bluetooth keyboard or a
  TV's remote ask each time; muting the computer itself, or ending a mute it set, asks nothing
  of the user surely at its screen. Each prompt names the action and its device,
  a user has one prompt at a time, and a cancelled one makes the next wait. On a Mac each
  action confirmed each time has a right of its own whose prompt the installer writes; on
  Windows the service shows the action in the user's session, and the Windows Hello key signs
  it. The installers
  write the rights on a Mac and the polkit actions on Linux (`cbb confirm-setup`); on Windows
  only an administrator of the PC confirms, checked at every confirmation, and
  `cbb confirm-key -remove SID` removes a user's key. `cbb` run without `sudo` does the same,
  and the apps fall back to the administrator's prompt where nothing else confirms. On
  Android the app's own fingerprint, face or PIN prompt lets a new admin key sign for five
  minutes, never on a locked phone; the group's root key, and keys made before, keep asking
  for each signature.
- `cbb pair -invite` takes the invitation from its file, or with `-` its text pasted on
  standard input, never on the command line; `cbb remote code` reads the TV's code from
  standard input.
- A user's own quick action runs in the user's session only as that user set it:
  `cbb action add` also writes the command to `own-actions.json` in the user's settings, as
  that user also under `sudo`, and the agent refuses any other. Own actions added before need `cbb action add` again.
- Files that `cbb paste -o` saves, and those the Mac app fetches for a remote paste, carry the
  quarantine mark on a Mac and the Mark of the Web on Windows, as the Go member's did.
- The release archives for Linux, FreeBSD, macOS and Windows carry `cbb` in Rust, with the Go
  programs `cbb-helper`, `cbb-forward` and `cbb-relay` beside it; the routers' MIPS archives carry
  `cbb` alone. The installers put the servers beside `cbb`, and `cbbw.exe` is the Rust program
  without a console window. `cbb version` names the lite member only when no `cbb-helper` is
  beside `cbb`.
- The Rust `cbb update` updates every system the release builds for: it downloads the archive
  of its system (the lite member's only when no `cbb-helper` is beside `cbb`), runs that
  system's installer, puts the helper and the servers back with `cbb` when the new release
  does not start, checks on Windows that the new programs carry the installed ones'
  Authenticode signer and runs from a copy outside Program Files, and its daily timer is
  launchd on a Mac, cron on FreeBSD and a scheduled task on Windows.
- The Rust service refuses the group's keys in a container unless `CBB_KEYS_IN_FILE=yes`, as
  the Go service does, and `cbb pair -code` without an address hands the code to the running
  service. The Docker image carries the Rust `cbb` with the Go programs beside it, and the
  systemd units of `cbb-forward` and `cbb-relay` run those programs, which the Homebrew
  formula installs too.
- The roles `full` and `lite` are one role, `member`, with capabilities (docs/protocol.md
  section 4, "Capabilities"): `admin` (it can hold an admin key), `dials` (it dials other
  members) and `hub` (it may be chosen as the hub), in its hello (`caps`), its device record
  and its pairing Info. Of two members that dial, the lower device ID dials and the other
  does after 30 s; a member that does not dial publishes `r=listen` in place of `r=lite`, and
  every member dials it. Computers, Raspberry Pis and routers have all three; the Rust `cbb`
  takes `-caps` (all three by default, `admin,dials` for the ZX Next's Pi), and an ESP32 has
  none. The apps show "Member" and decide what a device can do from its capabilities. Groups
  set up during development whose records name `full` or `lite` are set up again: no release
  carried those records. The ZX Next's `.cbb net on` looks for a computer past the members
  with `r=listen`, as it did past `r=lite`.
- The Android and iPhone apps put one received image or video, and an image the button
  fetches, where the gallery shows it, as the Aurora app does: the album "CBB" (Pictures/CBB or
  Movies/CBB) on Android, Photos on the iPhone (Recents, as it asks only to add photos).
  Other files still go to Downloads/CBB on Android and to Files on the iPhone.
- Building the Rust crates needs Rust 1.95 or later: `core` and `embassy` declared 1.87, which
  no build checked, and CI now checks the workspace on 1.95.
- The tile of the device an app runs on comes first by default, and moves as the other tiles
  do, into a collection too (docs/apps.md, "Collections and the order of the tiles"), on Aurora
  too, where the core's arrangement follows the same rule. A tile's system and its mark ("this
  phone", "hub", "muted") take two lines where one is too narrow, and Aurora shows two tiles
  in a row, as the other phones do, so neither is cut.
- The tray app on Linux and Windows has the house (sync) and the globe (Everywhere, sync away
  from home) in its window's header and as check marks in the tray menu, with a timer to turn
  sync off for; the bottom bar with Send and Fetch is gone, and an update shows as a card.
  In no group the window is the start window (Create a group, Join a group, Recovery key) and
  opens by itself; + takes the six digits the new device shows; the device card shows one
  line with More beside; tiles move by a drag and open their menu when held; Settings has the
  language, "Open at sign-in" and "Advanced settings", and error details after seven taps on
  the version.
- The Mac app works as the tray app does: the house and the globe in the window's header and
  as check marks in the menu bar item, with a timer to turn sync off for; no Send or Fetch,
  and the orbit's centre is this Mac; an update shows as a card and in the menu. In no group
  the window is the start window (Create a group, Join a group, Recovery key); joining shows
  the QR code with the six digits, and + takes them; the device card shows its badges, one
  line, the house and mute, the rest under More; Settings has the appearance as icons, the
  colour, the language, "Open at sign-in", "Advanced settings" and error details after seven
  clicks on the version.
- The iPhone app has the house and the globe beside how many devices are online, and no
  send button: what was copied goes out as the app opens, after a note at the first Home
  that sends the user to Settings to allow pasting from other apps; the system's paste
  button stays only when iOS refuses the clipboard. "+" scans the new device's code or sends
  an invitation; "Lost a phone?" is a card closed once. The Start screen has Create a group,
  Join a group and Restore with the recovery key. Settings have the look in a row, the
  advanced settings behind a switch and tips instead of long texts ("Copy lifetime",
  "Security level", "Tunnel disguise", "Blind relay"); the globe on Home replaces the away
  switch there. A device's card shows its badges, one line, the house, a row of icons and
  the rest under More. The phone's sync off replaces its pause of receiving and may last for
  a time; a phone that joins syncs at once. The Apple Watch has the house beside the globe.
- The Android app does the same: the house and the globe beside how many devices are online,
  no send button (what was copied goes out once each time the app comes to the front, with a
  small button only when that failed), "+" for a code or an invitation, "⋯" for the view,
  arranging and Settings, the orbit's centre this phone, the Start screen with Create a
  group, Join a group and Restore with the recovery key, Settings with the look in a row, the
  advanced ones behind a switch and tips that close once instead of long texts, and the
  device's card with its badges, one line, the house, a row of icons and the rest under
  More. Wear OS has the house beside the globe.
- The house outside the app: the Quick Settings tile on Android and the Control Center control
  on the iPhone turn sync on the phone on or off with one tap, lit while it is on and grey
  while it is off; on Android a long press opens the app. The tile no longer
  sends; the home-screen widgets still do.
- The Rust `cbb` speaks the locale's language when the project has it (Chinese, Spanish,
  Russian, Arabic, Swahili, Hebrew, Hindi; English otherwise): its help, its questions and what
  `status`, `sync`, `global`, `pair` and `leave` print (`member/l10n/`, every text checked
  in every language by a test). `cbb pair` names the phones' + and Scan a code.
- The iPhone, Apple Watch, Android, Wear OS, Mac and tray apps in Chinese, Spanish, Arabic,
  Swahili, Hebrew and Hindi as well as English and Russian, all of them in Settings'
  language choice where the app has one; Arabic and Hebrew right to left, the tray app too.
  The new translations wait for a native speaker's reading before a release.
- The Aurora app too: the house and the globe beside how many devices are online (the globe
  asks first and moves out of Settings), no Sync button or menu item, the Start screen with
  Create a group and the two Join buttons, Leave the group in Settings, "Lost phone?" on the
  one admin until closed, and the device's page with its marks, one line, the house (an
  admin turns another device's through the core's new `sync_on` and `sync_off`) and the rest
  under More. The core's `devices` names each connected device's sync, version and MAC.
- One switch, sync, replaces the four sync modes and the device's own "not listening" switch
  (design.md, "Sync on and off"): on by default, so a device that joins syncs at once; off,
  for a time or until turned on, the clipboard is the device's own, both ways. `cbb sync [on
  | off [-for DURATION]]` on every computer and the lite member, on the control socket
  without the administrator; `cbb sync -on DEVICE on|off` on an admin, with the signed `mode`
  command. The state lives in `sync.json`; hellos and the `mode` command carry only `shared`
  and `own`; `cbb mute` and `cbb unmute` are an admin's only, with `-on`. The Mac app, the
  tray app and the Aurora app show the same switch; the core's copy rule and
  `copy_verdict` lose the pause, and ffi's `pause_receiving` and `mode` become `sync`; the phones' kits have `setSync`.
- The Rust code is one workspace at the top of the repository: the core in `core/`, the
  member's program `cbb` in `member/`, and `ffi/`, `embassy/`, `esp32/`, `ring-shim/` and
  `wasm/` beside them, instead of all under `lite/`. Nothing changes for an installed member.
- The Android and iPhone apps take the group over through their member in the Rust core, as
  the Aurora app does (ffi's `cbb_member_manage`: `root_ca`, `take_over`, `take_handed_over`,
  `recover`, `finish_takeover`): from a lost root phone, when the root hands the group over,
  and with the recovery key, on a YubiKey too. The kits no longer sign the claim and the new
  root's records themselves (`PhoneGroup.takeOver`, `takeHandedOver`, `finishTakeOver` are
  gone; `CoreMember.claim` and `finishTakeover` take their place).
- The Android and iPhone apps make their group, admit a phone or a computer and join another
  phone's group through the Rust core's admission (ffi's `cbb_group_new`, `cbb_admit_*`
  and `cbb_join_*`, each kit's `CorePairing`), as the Aurora app does, in place of the kits'
  own pairing code for these. Their Start screens have two buttons, as protocol.md section 6
  says: "Join" ("I already use CBB on another phone" on the iPhone), which any admin of the
  group can answer, and "Join as an admin", which offers an admin key and only the root phone
  can answer. Joining a computer's group by dialing it and the hub's remote invitations stay
  on the kits' pairing for now.
- The iPhone and Android apps sync through the phones' member in the Rust core, as
  the Aurora app does, in place of their own Swift and Kotlin nodes: one implementation of
  the member protocol, the clipboard rule and the button for every phone. The apps still
  find the computers themselves (Bonjour, NSD) and hand their addresses in, keep their keys,
  pairing and the records they sign, run the tunnel and the relay, whose loopback ports they
  hand in, and answer the member's events; the phone as the hub listens on one member port
  for the tunnel, the relay and the home network. The member pauses while the app is in the
  background, and the iPhone's background refresh resumes it for its pass; the iPhone's
  share sends through a member of its own and waits until a computer fetched what it
  shared. `ffi/bind.sh` builds every library with the member. The cross tests against
  Go play the phone through the kits' `CoreMember` (`cbb-interop`, `InteropMain`).
- The Go service seals and opens copies through the Rust core in the release builds
  (`seal_copy_to` and `open_copy`, docs/core-api.md), as the phones and the lite member do,
  so that every member reads and writes sealed copies with the same code; a build without
  the core keeps Go's code, which the vectors and a cross test keep the same. The blob's
  segments stay in Go.
- The rule of incoming copies (whether the group's copy goes into the clipboard: the mode,
  a pause, a secret's time, the live window) is one function of the core
  (`cbb_core::rule`, `copy_verdict`), which the lite member's engine and the Go service ask,
  pinned by `testdata/interop/copy-verdicts.json`.
- Every device follows one clipboard rule: a copy from another device goes into the
  clipboard while it is live, counted from when it was copied in durations, never by the
  sender's clock; after that it is gone and the device keeps what it copied itself. A
  computer that wakes or starts no longer takes an old copy of the group (the 30-second
  rejoin window is gone). A phone's button takes a copy that waits for it and otherwise
  sends what the phone copied, however old, unless it is the group's text already; it reads
  the phone's clipboard only to send. On the iPhone it is the system's Paste button, so iOS
  does not ask, and the "CBB: sync" shortcut takes its text from Shortcuts' "Get Clipboard".
- A copy from a device the group removed, or one a taken-over root admitted, is dropped,
  also when it was not written yet.
- A copy's manifest of images or files is read by the rules of signed bodies in their canonical
  form everywhere: no member its table does not name, no null (a folder's `size` and `sha256`
  are absent), names in their exact case and each once. Go reads it with
  `clip.ParseManifest`, which asks the Rust core first in the release builds, the core reads it
  for the lite member and the phones, and the differential run now fails on a manifest the
  four implementations read differently instead of only printing it (docs/protocol.md,
  section 4, "Media"; roadmap item 42).
- The README and the guides say exactly who can read the copies: the devices of the group
  that read copies, each copy sealed to them end to end (see Added), and what the devices that
  pass a copy on still see; the README has a trust model ("Who can read what"), the
  step `sudo cbb mode shared`, a comparison with similar tools and their weak points, and a
  way to check the installer against `SHA256SUMS` before running it. The website's first
  screen says "Copy on one device, paste on another", and its translations are corrected.
- Android's automatic sending ("Clipboard sync") leaves a copy marked sensitive
  (`android.content.extra.IS_SENSITIVE`, as password managers and the app's received secrets
  mark it) on the phone, as the computers leave the password managers' marks; the button still
  sends it.
- A phone with the app joins a computer's group as an admin only through `cbb pair -admin`
  on the group's root, which first says what an admin may do; a plain `cbb pair` and an
  invitation refuse a phone that asks to be an admin, and the apps name the new command.
  The service logs an admission as an admin with its powers.
- A phone that joins with an admin key proves it holds the key: the pairing's first frame
  carries `admin_proof`, the key's signature over the connection's session ID, which the root
  computer and an admin phone check before they make an admin CA (docs/protocol.md, section
  6); the root computer also refuses an admin key its records name already. On Android the
  proof asks for the fingerprint or the screen lock once more.
- `cbb recovery` reads the recovery key without showing it, and takes the key's admin CA only
  as a root of the group issued it.
- `cbb pair -app` opens the app's file once, refusing a link, and writes through that handle.
- The iPhone app deletes the recovery sheet's PDF when it goes to the background and at
  launch, and hides the sheet in the app switcher; the Android app keeps the restore screen
  out of screenshots and the recent apps.
- docs/protocol.md section 10 and the lost device guide describe the two takeover cases that
  only the old root ends in 0.6.
- An Apple TV added without `-name` (`cbb remote add -appletv`) takes the name it announces on
  the home network, the one in its Settings, instead of its address.
- On Android the root and admin keys sign once per authentication: each signature asks for
  the fingerprint, the face or the screen lock in a prompt that carries it (BiometricPrompt
  with a CryptoObject), instead of for a short time after one. Adding the first
  computer asks five times, each further one twice, every other action once, and each
  prompt says which signature it is ("Signature 2 of 5"). What the app
  signed in the background meanwhile (computers' renewals, the root's record of
  what an attestation shows, the next period of the server credentials) now waits for the
  app to open and asks there. A fingerprint or face added later keeps the keys; on Android 10
  they need one. Keys made by earlier builds are refused with a message to set the group up
  again.
- The project's name is now Connect Beyond Borders, short CBB: "CBB" under the icons, in the
  Start menu, the tray, the menu bar and the messages of `cbb`, the services and the
  installers; the full name in the docs and on the site, and "CBB: Connect Beyond Borders" in the stores. The apps' identifiers
  start with `tools.cbb` (the Android app and the watch `tools.cbb`, the iPhone app
  `tools.cbb`, the Mac app `tools.cbb.mac`), so the apps install anew. Every other technical
  name follows: the repository `HunterEwok/cbb` and its Go module, the service `cbb.service`
  (`tools.cbb` on macOS), the user `cbb` (`_cbb` on macOS and FreeBSD), the directories
  (`/etc/cbb`, `/var/lib/cbb`, `/opt/cbb` and the others), the release archives
  (`cbb-linux-amd64.tar.gz` and the others), the Homebrew formula and the OpenWrt package
  `cbb`, the protocol's names (`_cbb._tcp`, the ALPN protocols, the `cbb://` links
  and QR codes, the signature labels), the Swift package `CBBKit` and the Kotlin package
  `tools.cbb`. An install of 0.5 is not moved: remove it with its own uninstaller, with
  `--purge`, before installing 0.6, since that uninstaller also removes `/usr/local/bin/cbb`;
  then remove its service account and its polkit rule in `/etc/polkit-1` by hand.
- What earlier versions left behind is gone, as nothing before 0.6 is read: the installers no
  longer remove or move installs under earlier names, `get.sh` no longer finds the lite
  member's archives of 0.4 and earlier, members refuse the event `via` `iphone`, the tunnel
  states of a single hub (`to_hub`, phones' state versions 1 to 4) and a forwarder's entries
  without an expiry are not read, the phones no longer carry the old single theme over, and a
  phone's missing sync mode file means `own`.
- The lite member joins a group with `cbb pair`, as a full member in no group does, instead of
  `cbb join` (`cbb pair -code` for the code of a full member, `cbb next pair` for the ZX
  Spectrum Next); `cbb join` is gone. The Next's dot command is `.cbb pair` (0.4.0) and the
  ESP32 board's console command `pair`, so joining is `pair` everywhere.
- One name for each command on every member, with no old names kept: the lite member runs
  its service with `cbb service`, as a full member does (its systemd unit and the OpenWrt
  init script too; `cbb run` is gone); `cbb remove NAME` removes a device, the word the
  apps use (`cbb revoke` is gone; the tray app and the Mac app call it); the group's main
  hubs are set with `cbb global hubs`, next to `cbb global hub` (`cbb hubs` is gone); and
  a takeover's wait with `cbb takeover -delay DURATION` (`cbb takeover-delay` is gone).

- Every release build of `cbb`, and CI's builds of each platform, run the group's rules in
  the Rust core (WebAssembly under wazero, on every system and architecture), as the phones
  and the lite member do; until now they ran Go's own rules, which only the tests use now.
  `cbb version` names the rules it runs, and the archives' notices list the core's crates.
- Dependencies: der 0.8.3 for the lite member and the firmware, goldmark 1.8.6 (the website),
  coder/websocket 1.8.15 (the tray app), the Android Gradle plugin 9.5.0 and Robolectric 4.17.
  godbus stays at 5.1.0, as 5.2 panics on a message with an array of file descriptors, and
  trouble-host at 0.7, as 0.8 needs a bt-hci that esp-radio does not implement yet; Dependabot
  skips only those versions and proposes the next ones.
- The Mac app lives in the menu bar only, as the tray app does on Windows and Linux: no Dock
  icon, no window at launch (the menu opens it), and it starts at login unless Settings turns
  that off. The menu bar and the tray show a single-colour glyph in three states, drawn
  white or black to suit the menu bar, the taskbar or the panel.
- `cbb global` no longer repeats that the device keeps its keys in files each time it
  shows the status; `cbb global on` says it once, when the user agrees.
- Remote paste on the phones: with the text left empty, Paste sends what the phone's
  clipboard holds, and the button that put the clipboard in the field is gone.
- On a Mac the service and the agent write their own logs, as on Windows:
  `/Library/Logs/cbb/service.log` and `~/Library/Logs/cbb/agent.log`,
  each line after the time, each moved to `.1` at 1 MiB, so a log no longer grows without
  end; the agent's log is new.
- The protocol's section 10 now specifies the group records of version 2 (docs/protocol.md,
  from "Records" to "The state", and the records' canonical form in Conventions, "Signed
  bodies"), in place of version 1's rules; docs/records-v2.md keeps why the records changed
  and how the implementations are tested.
- Both phone apps link the Rust core, the group's rules every member shares: the Swift and
  Kotlin kits call its C functions (`ffi/include/cbb_core.h`) instead of generated
  bindings, and building the Android app, F-Droid's build included, needs the Rust of
  `cbb.rust` in `apps/android/gradle.properties` with cargo-ndk.
- One form for each thing on the wire (docs/protocol.md, Conventions), with the next ALPN
  version of every channel: `cbb/2`, `cbb-pair/2`,
  `cbb-forward/2` and `cbb-relay/2`, so members, forwarders and relays
  of 0.5 and of this version do not connect to each other.
  - One framing: the registrations at a forwarder and a relay and the requests inside a
    relay's tunnel are a 4-byte length and JSON, as the member protocol and pairing are,
    instead of JSON lines (Go's `internal/frame`).
  - One fingerprint: SHA-256 of a key's SubjectPublicKeyInfo in standard base64, as a
    record's key hash, for the join QR code, the confirmation of a joining device, a
    forwarder's or relay's key (`cbb forward` prints it without `sha256:`; set it again on
    the hubs) and a device's pseudonym at a relay.
  - Bytes in standard base64 everywhere: an invitation's text and a relay's call tickets too.
    Identifiers, file digests and the REALITY short ID stay in hex.
- The hello says what a member supports in `features` (now `media`, in place of the `media`
  flag) instead of relying on its version, and the rules for members before 0.6 are gone: a
  tunnel key comes with its preshared key or is ignored.
- The pairing's Welcome carries no CA key any more (`group_ca_key`, `phone_ca` and
  `phone_ca_key` are gone, docs/protocol.md, section 6): no device gets one by joining, in
  Go, the lite member and both phone kits.
- The group's records are of version 2 (docs/records-v2.md) on the computers and the lite
  member: each record names its signer and follows that signer's previous one, the Rust
  core decides what a set says, and the old records are refused. A group of an earlier
  version is not carried over: set it up again. The root decides how long a claim to the
  group waits, 72 hours by default (`cbb takeover-delay`), a new member takes the waits its
  admitting member counted from the Welcome, and `cbb upgrade` is gone. A device whose
  record has not reached a member yet gets a connection that carries records only, until
  the records let it in.
- The iPhone and Android apps keep their group's records of version 2 and ask the Rust core
  what they say (`group_add`, `group_view`, `group_command`), instead of applying the group's
  rules in Swift and Kotlin. Taking a group over is a claim that waits as long as the root
  decided: the app finishes it by itself once the wait is over, with Face ID or the
  fingerprint, and the root's phone may cancel it or change the wait. A new member takes the waits counted so far from the Welcome.
- Remote paste on Linux and FreeBSD takes nothing where the device cannot tell whether its
  session is locked (no logind, `loginctl` failing or saying nothing): earlier it pasted
  there. The device's user may allow pastes without that check with
  `cbb paste-receive on -no-lock-check`, on a computer and on the lite member; `cbb
  paste-receive` shows the switch. A locker that runs still stops a paste either way.
- The Android app's root and admin keys sign for 30 seconds after the fingerprint, the face
  or the screen lock, not five minutes; keys made by earlier versions keep their window,
  and the app asks again after 25 seconds either way.
- A remote paste with a line break needs the device user's leave for Enter on every target
  of a computer and of the lite member, a desktop session too: a shell or console window
  there may take the paste without bracketing it. Without that leave such a paste is
  refused with a reason that says how to send it.
- The documentation's pictures are laid out better: in the forwarder picture the home side
  moves right and the hub's line has room for its label; in the hub picture the hub's neighbours
  hang on one trunk; in the group and without-app pictures the branch stands close to the root.
- On the website the rectangles of the documentation's pictures keep their top corners (the
  site's cut-corner pane style had been applied to them), and the cards of the at-home picture
  no longer overlap in Russian and Swahili: the picture widens to hold them.
- On the website the columns of a documentation table are sized by what is in them, and a
  heading wraps only where it must, not at its middle.

- A member keeps nothing of a peer's cancel of a part it neither queued nor serves for that
  peer (docs/protocol.md, section 4).

- The content cache counts what fetches that stopped short left toward twice the device's
  limit, and deletes it 10 minutes after no copy needs it, as it deletes the parts of
  replaced copies.

- Remote pastes and quick actions go only to a paste target or an agent of the user at the
  screen: the service reads the user at the other end of the control socket from the
  system, gives the console target only to root, the desktop and the actions only to the
  user of an active session, and tmux to a user with a session; where the system does not
  tell who is at the screen, as without logind, it takes no `secret` paste. The same in the
  lite member (docs/protocol.md, section 8).

- Signed release files: a channel file's and `attest-status.json`'s `seq` is compared only
  with the files taken under the same `keys.json`, so a new `keys.json` lets it start again;
  a `seq` more than 65 536 above the one taken, and a file signed more than a day ahead of
  the device's clock, are refused; members pass a release on by its `keys.json` first
  (`release_keys_seq` in the hello), and `release-sign take` refuses a renewed channel file
  more than 16 past the branch's. The same in Go, the lite member and both phone kits
  (docs/protocol.md, section 16).

- The website's chalk is written about 30% faster (a board in about a second) and moves more
  smoothly: the chalk filter is on each table cell and on a drawing's moving parts apart, the
  panes under living boards are tinted rather than blurred, the underline grows by a
  transform, and the chalk's grain holds still while a board is drawn or the page scrolls.

- A member refuses an event more than 7 days ahead of its own wall clock, whatever events it
  took before, in Go, the lite member and both phone kits (docs/protocol.md, section 5).

- A device is an admin, and an admin has its role and store, only by a `device` record a
  root's own key signed, in Go, the lite member and both phone kits; a removed admin's records
  no longer decide the name of a device it admitted (docs/protocol.md, section 10). An admin
  that the root never made one is no longer listed as an admin, a hub or a command's signer.

- The member port holds at most 32 connections to the iPhone endpoints and the profile at a
  time, 4 from one address, and closes one idle for 30 s.

- A device bounds what it reads from a relay's watch: a note's length, the list of devices
  online, the calls it answers at once, and the form of a call's name and ticket
  (docs/protocol.md, section 14).

- The forwarder counts the handshakes that come over VLESS as one network against its
  budget of checks, as it counts any other network's.

- The forwarder checks a hub's registration under the root its member certificate verified
  to, which names the group, not under the first self-signed certificate the hub
  presented.

- Every member reads the bodies of records and commands in one strict form of JSON: exact
  lower-case member names, none twice, valid UTF-8, no null, integers only, the common
  fields required, base64 in its one form (docs/protocol.md, Conventions, "Signed bodies").
  The lite member and both phone kits check a record's fields as the Go member does, and a
  folder in a manifest has no hash, not even an empty one, in every implementation; the
  vectors in `testdata/interop/strict.json` hold them to one verdict.

- The relay bounds the registrations being set up by the address and the network they come
  from (16 and 64 of its 256), and counts the requests inside the tunnels apart from them,
  at most 16 of each device's (docs/protocol.md, section 14).

- The Android app is signed with a new release key from 0.6 on. Android installs an update
  only with the same key, so an APK of 0.3 to 0.5 has to be uninstalled before 0.6 is
  installed (the phone then joins its group again).
- The keys that sign releases (Android, Windows, the OpenWrt feed, the Homebrew tap) are
  secrets of the environment `release`, which only release tags and `main` may use, instead
  of repository secrets that any branch's workflow could read.
- CI runs only the jobs of the parts a pull request changes (`.github/ci-changes.sh`), so a
  pull request of documentation no longer builds the phone apps, the lite member and the
  firmware, and one brought up to date with main runs again only the jobs of its own parts.
- The documentation is arranged by reader: the guide for users, `docs/admin/` for running
  servers (`self-hosting.md` moved there from `docs/reference/`), the reference, and the
  pages for engineers and maintainers, each part with its own table in `docs/README.md`.
  New reference pages: `config.md`, every settings file and every `CBB_*` variable (moved
  out of `cli.md`, with the ones it lacked: `CBB_TPM`, `CBB_ADMIN_SOCKET`, the installers'
  `CBB_VERIFY` and `CBB_ATTESTATION`, the test variables); `limits.md`, every size, rate,
  timeout and lifetime; `errors.md`, how each part shows errors and the switch that shows
  their details; and `glossary.md`.
  New guide pages for what 0.6 adds: images, files and formatted text; remote paste; quick
  actions; what to do when a device is lost or stolen; keyboards and TVs (the Android app,
  `cbb keyboard`, the Nano ESP32 and `cbb remote`, side by side); and privacy, one table of
  everyone outside the group who sees something, from the home network to the update
  check, and how to avoid it. `docs/admin/routers.md` is for OpenWrt, OPNsense and FreeBSD:
  what the installers set up, the networks the service answers on, the firewall and how to
  check it. `limits.md` has the keyboards' and TVs' limits.
  `devices.md` says what 0.6 devices do: images and files, remote paste, quick actions, keys
  in the TPM, FreeBSD and OpenWrt.
- `tools/repocheck` also checks that every `CBB_*` variable the code, the installers and the
  systemd units read is in `docs/reference/config.md`, that every page below `docs/` is
  reached from `docs/README.md`, that no page calls something "planned for" a version
  that is out already, that every subcommand of `cbb` with flags of its own and each of
  its flags is in `docs/reference/cli.md`, and that every port the code listens on by
  default is in the ports table of `docs/reference/devices.md`. The pages for users and
  administrators may not tell the reader something is easy ("simply", "easily") or call
  the product `cbb` outside code, links and quotes, and every field of the
  control socket's header must be in section 8 of `docs/protocol.md`. Against a base, it
  also reports a test that skips where it did not, and counts the Swift tests of the Xcode
  projects' test targets too.
- A fresh read of docs/protocol.md against the code fixed the length of CPace's channel
  identifier (88 bytes, not 83), and added what an implementation needs and could not find:
  the forwarder's and relay's framing (JSON lines, at most 1 MiB), the TLS parameters every
  implementation must support (X25519, TLS_AES_128_GCM_SHA256, ECDSA P-256), the records'
  8 KiB limit, encodings and validity, the exact digest of the record IDs, the device
  record's `kind` and `proof`, the attestation challenge's group tag, AmneziaWG's sizes and
  where its header protection is defined, the registration ID's 64 bits, the missing message
  and control header fields, and the hub exception for phones. docs/cryptography.md says
  which keys do leave a device, the member certificates' real lifetime on phones (2 years,
  in limits.md too) and the
  invitation secret; the threat model says which WireGuard keys a hub admits.
- docs/design.md follows arc42: goals and constraints, context, solution strategy, building
  blocks, runtime, deployment, crosscutting concepts, decisions, quality requirements, risks
  and glossary. The threats have a model of their own (`docs/threat-model.md`,
  STRIDE, with the defence and the code for each). The design no longer describes the 0.2
  group, where Linux members held the CA keys, and says what 0.5 and 0.6 built: the Mac as
  a hub, the phones away from home, the server credentials in both phone kits, the project's
  forwarder at `cbb.tools`.
- The designs that are built are in docs/design.md: quick
  actions, secure updates, watches, what the servers learn, the phone hub's steps, OpenWrt,
  Docker and FreeBSD. The roadmap keeps what comes next, its items sorted into done, partly
  done and next, under the same numbers.
- docs/protocol.md is normative: BCP 14 keywords (RFC 2119, RFC 8174) mark what an
  implementation must do to interoperate and to keep the group safe, the edition and its
  rule for changes are stated, the registries of every name in use are in section 19
  (ALPN IDs, exporter labels, certificate names, messages, values, addresses), and the
  security considerations in section 20. Stale notes about design.md's line numbers are
  gone.
- The documentation is on the website too, at `cbb.tools/docs/`: `tools/site` renders every
  page of `docs/` and the few it links to with goldmark, keeps GitHub's anchors, sends
  links to the code to GitHub, and lists the pages in the sitemap; the site's "Docs" link
  leads there.
- New pages: docs/cryptography.md (every primitive, library and key, with its size,
  lifetime and storage), docs/testing.md (the test levels, the interop vectors, the cross
  tests, the bench), docs/admin/upgrade-and-backup.md and docs/admin/hardening.md. The
  command reference lists `cbb global move`.
- `cbb forward` keeps no file per group any more, and deletes those earlier versions kept:
  only `forward-state.json`, which holds, under a keyed hash of each period's tag,
  the version of its newest credential and a hash of its period key (`-state`, `none` for
  memory only). It refuses an older credential or another period key, also after a restart;
  records from older hubs and from phones' groups stay in memory only.
- `cbb forward` and `cbb relay` log no address and no WireGuard key: an error from the network
  or from WireGuard, and with `CBB_DEBUG=1` WireGuard's own messages, are logged without
  them.
- The control socket asks for buffers of 1 MiB each way. On a Mac a Unix socket has 8 KiB,
  so `cbb copy` of large files and the connectors' images woke both sides a hundred times for
  each MiB.
- A computer whose keys sit in a file becomes an admin only when the user allows it: `cbb
  admin -allow-file-key NAME`, and the phones' "Make it an admin" dialog warns what that
  means. `cbb new` warns that the root key is a file.
- `get.ps1` no longer stops in Windows PowerShell 5.1 when `gh` is installed but not signed
  in.
- A copy of files whose names, as a receiver writes the names Windows reserves (`COM0` as
  `COM0_`), would grow past 255 bytes, or whose paths would become one or go through a file,
  is refused by every member when it arrives, instead of failing as it is written.
- When the root signed two own device records at the same time, the phones take the one
  with the greater record ID as its own device, as the computers and the lite member do, so
  every member agrees which device holds the root and whether it is a phone or a computer.
- VLESS over XHTTP takes uploads of at most 32 KiB and keeps at most 8 of a session until
  its client opens it, and the site's nginx location limits the requests of each address
  (docs/relay-budget.md, "XHTTP"; site/README.md and docs/admin/self-hosting.md give the
  lines). The forwarder's unit sets `GOMEMLIMIT` and `MemoryMax`.
- `cbb next link` drops an ESP block that names no link of its own or is longer than the
  ESP sends.
- A computer that is the group's root says its keys are in a file, whatever its TPM or
  Secure Enclave holds, since its group CA key is a file; `cbb new` starts its group at the
  level files, `cbb keys hardware` is refused there, and `cbb new` says why this
  computer's own key went to a file when its TPM failed (docs/guide/keys.md).
- `install.sh` on Linux and FreeBSD refuses an existing account or group named `cbb` that an
  earlier install did not make. `uninstall.sh` removes the quick actions' polkit rule, and
  with `--purge` the service's account too.
- The keyboard's host list takes the signal that a host forgot its pairing only from BlueZ.
- The tray app on Linux uses godbus 5.1.0, as the service does, in place of the 5.2.2 that
  Wails asks for.
- On Windows, an image written to the clipboard frees its decoded pixels before the PNG is
  made, so the memory it takes stays within the count of the image budget.
- `.cbb install` on the ZX Spectrum Next installs only the `CBB.DRV` and the Pi's `cbb` that
  its `CBB` was built with: `CBB` carries their size and SHA-256, the Next checks the driver,
  and the Pi checks its `cbb` with `sha256sum`. The site's `LIST` now gives SHA-256 instead of
  MD5, and `.cbb update` only tells of a newer `CBB`, which is fetched as at the start. A
  `CBB` copied from the signed release needs no trust in the network
  (apps/zxnext/README.md, "Install"). `.cbb pair` refuses settings too long for its command.

### Removed
- The phone kits' `Discovery.withKnown`, which no app called: the apps dial the members
  that browsing finds.
- The core's helpers for bytes (hex, SHA-256, base64 for JSON, random bytes) are in
  `core/src/bytes.rs`, no longer among the certificates' code, and two functions nothing
  called (`member_chain`, and `self_signed_by` apart from `self_signed`) are gone.
- The phone as the hub: a hub is a computer, a router or a board, never a phone, not even the
  root's. The core makes no phone, watch or leaf a hub, the
  phones' member refuses a hub command and serves no tunnel, the root names no forwarder for a
  phone, and the iPhone, Android and HarmonyOS apps drop "This phone as the hub" and Home's
  note about it; HarmonyOS's page of it becomes "Blind relay". An admin phone still makes a
  computer a hub. A group without a computer meets at a blind relay.
- The remote invitation of 0.5 (`cbb://invite#`): its readers in the core (`cbb_core::invite`)
  and in Go (`internal/invite`) and their vectors (`testdata/interop/invites.json`); `cbb pair
  -invite` and the apps take the invitation of 0.6 alone, and `docs/protocol.md`, section 12,
  describes it alone.
- The recovery sheet of 0.5 (`cbb://recover?`, with its admin CA): the core's
  `cbb_core::recovery` and its entries `recovery_sheet` and `read_recovery_sheet`, the kits'
  calls of them and their vectors (`testdata/interop/recovery-sheet.json`). The sheet of 0.6
  is the core's `cbb_core::sheet`, which refuses one of 0.5 as earlier.
- The JSON commands of 0.5 (`cbb_core::command`, with their sealing of `v` `2`): the core's
  `parse_body` kind `command` and its entry `seal_command`, the kit's `sealCommand`, the
  vectors (`testdata/interop/go-sealed-commands.json` and the commands of `strict.json` and
  `strict-generated-*.json`) and the field list of `tools/difffuzz`'s verdicts.
  `docs/protocol.md`, section 15, describes the commands of 0.6 alone ([format](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/format.md),
  section 6), and the `command` fuzz target reads them.
- The core's calls for the copies of 0.5 that no program called: `open_copy`, `seal_segment`,
  `open_segment`, `copy_verdict` and `seal_public`, the kit's `sealPublic`, and the error codes
  `command` (15) and `copy` (17), which stay unused.
- The sync engine of 0.5 and its copies: the core's `cbb_core::clip::Engine`, the sealed
  copies of `cbb_core::copy` and the JSON member frames of `cbb_core::wire` (hello, event,
  get, guest), with Go's reference copies of them (`internal/clip`'s sealed copies, events and
  rule, `internal/hlc` and `internal/seal`) and their vectors (`copies-go.json`,
  `copies-rust.json`, `member.json`, `swift-member.json`). The board of 0.6 and
  `cbb_core::copies` keep and seal the group's copies; `seal-go.json` stays as a fixed vector
  of Go's `crypto/hpke` that the core opens.
- The core's TLS configurations for the members of 0.5, on the group's certificates
  (`member_client`, `member_server`, `member_or_pair_server`, `restore_client`,
  `pair_admitter`, the external pairing configurations and `check_member`); members of 0.6
  speak TLS by key (`cbb_core::tls::bykey`).
- 27 app strings no screen showed any more (58 string resources of Android and HarmonyOS),
  among them the alerts and recovery-key dialogs of 0.5 and the Mac's admission note about
  the takeover delay.
- Remote paste onto the phones until 0.7: the member of 0.6 hands a phone no paste, so the
  Android, Aurora and HarmonyOS apps no longer offer the switches "Let the group's admins
  paste" and "Let a paste press Enter", the log of pastes or the keyboard's "Type remote
  pastes there", and the admin apps offer "Paste on it" for computers only. The phones still
  send remote pastes to computers.
- The specification of the records of 0.5 (`docs/records-v2.md`, and the part of
  `docs/protocol.md`, section 10, that described them); section 10 now gives for the records of
  0.6 who signs what, the admins and watches, the hubs table, the copies setting, voiding two
  histories, stopping the exchange and the state; section 18 describes the server credentials
  of 0.6 (faces, server keys derived for each, message `credentials`) in place of the JSON ones.
- The takeover claims of 0.5 from the status and the apps: `cbb status`, the computer and Mac
  apps no longer have lines for an admin's claim to take the group over, and `control.Status`
  has no `claims` or `taken_over_by`; the apps say no reason `taken_over`, `cert_expired` or
  `cert_ending`, which the core of 0.6 never gives.
- The rest of the core's code of 0.5: the records of version 2 and their rules
  (`cbb_core::authority`, `group`), the pairing of 0.5 (`cbb_core::pair`), the server
  credentials on those records (`cbb_core::credential`), the JSON operations on them
  (`evaluate`, `evaluate_saved`, `canonical_body`, `check_body`, `canonicalize`,
  `check_member`, with the error codes `strict` and `rollback`), their fuzz targets
  (`record_body`, `credential`), their kinds in the differential run and their vectors.
- The ESP32 firmware's pairing of 0.5 (its `pair` command and the crate `embassy/` with
  `esp32-on-linux`): it could join only a group of 0.5; the board joins a group of 0.6 in 0.7.
- The core's signing of the records of 0.5 (`cbb_core::admit`, `manage`, `root`, `takeover`,
  `pair_session`): making a group with a group CA, admitting into it, the root's settings and
  handover, the claims, and an admin's records on version 2.
- The core's `group_` calls on a records file of version 2 (`group_add`, `group_view`,
  `group_command` and the rest); the group of 0.6 has its `set_` calls.
- `cbb`'s join of 0.5 as a device that listens (`pair::listen`, `pair::join`), its mDNS
  announcement (`j=1`) and its search for one by the code alone; `cbb` joins through a
  pairing window.
- Go's reader of the join QR code of 0.5 (`internal/phone`) and the bench's case of a
  computer that listens for the phone (G17), with the forge's `qr:` case.
- The bench's cases that played a member of 0.5 with its copied state: forged commands and
  records (S17, S23, T8, G31, G32), the admin CA (K14), renewals (K3), the fetch limits (O15),
  a relayed join (G8), another system in the hello (G35), an event sent again (Y15) and fuzzed
  member frames (S20); the cases stay in the catalogue until the bench plays a member of 0.6.
- Go's records of 0.5: `internal/authority`, and in `internal/group` the group CA, the
  identity file, records, commands, copies' checks, server credentials, member TLS and the
  secret for sealed commands, with their tests, the nightly's fuzz targets and mutation run
  on them and Go's side of the differential run. `internal/group` keeps the keys and the
  names Go's parts share.
- The ESP32 firmware does not join groups of 0.6 yet: it joins only as a device that waits for the phone to dial it, which 0.6 has no more; it moves to 0.6, joining by a pairing window, in 0.7.
- The Android app's and kit's code of 0.5: the credentials, commands, takeover,
  renewals, proofs, sealing and joining of a computer, with their tests and the kit's
  interop player (`InteropMain`, `interopScript`). A phone with a group from before 0.6
  shows a screen that says so and offers Leave, which alone deletes the old files; it never
  deletes them by itself.
- Making and removing the recovery key on the Android root phone: on a group of 0.6 the key is
  part of the group's ID and its sheet is shown once when the group is made, so Settings only
  says so; a lost sheet means a new group.
- The HarmonyOS app's code of 0.5: the certificates and admin CAs it kept, commands
  for the phone, alerts and their decisions, the takeover and handing the group over, the
  takeover delay, the user's own forwarder and relay, making and removing the recovery key, the
  key for sealed messages and the servers' keys in HUKS, with `cbb_member_servers` and its
  keys callback in ffi. A group from before 0.6 opens a page that says a new group is needed
  and offers Leave, which alone deletes its files, now with `epochs.json` among them.
- The Aurora app's code of 0.5: the member certificate, admin CA, group CA and roots it
  kept in `member.json` with the records beside it, the member's renewals, the admin CA's
  check, the admin key offered in hellos ("Get ready to be an admin"), alerts and their
  decisions, the takeover, handing the group over and the takeover delay, and the key for
  sealed messages. A group from before 0.6 opens Home on a card that says a new group is
  needed and offers Leave, which alone deletes its files.
- `cbb`'s member of a group made before 0.6: the service runs only the member of 0.6,
  and a state folder with a group made before 0.6 (its `identity.json` or `records.json`, and
  no `group.cbor`) moves aside into `before-0.6` at the start, as on the phones. Gone with it:
  the node of 0.5 and its JSON wire, the pairing window of 0.5, the server credentials, the
  signed-records log and the secret for sealed commands of 0.5 (`credentials.json`,
  `server-keys.json`, `signed.json`, `seal.json`, which `cbb leave` still deletes), the old
  member's tunnel, hub, shared hub list, guest tunnels and relay meeting, and its takeover.
  `cbb pair` in no group no longer shows a QR code and waits for the group to dial it
  (`-app`, `-port` and `-addr` say to join a pairing window by its six digits instead),
  nor does `cbb next pair`; the Next joins through `cbb next link` and a window's six digits.
  A panic before the start is reported again from the member of 0.6.
- The phones' member of a group made before 0.6: `cbb_member_start` runs only the
  member of 0.6 and answers a folder without `group.cbor` that its group was made before 0.6
  and a new one is needed; the node of 0.5 behind it, its events `identity`, `message`,
  `peer`, `tunnel`, `command` and `caller`, its operations (`served`, `caller`, `answer`,
  `check_command`, `offer_admin_key`, `take_admin_ca`, `disconnect`, `records`, `alerts`,
  `joined_by_invite`, `servers`, `relay`, `add_records`, `command`, `send_cert`,
  `send_admin_ca`, `send_hubs`, `send_credentials`) and its watch signing are gone from ffi.
  `cbb_group_new` makes only a group of 0.6 (the request names `dir`), `cbb_invite_new` only
  the member of 0.6's invitation, and `cbb_member_servers` answers that the member of 0.6
  serves the servers itself, until the HarmonyOS app drops it. The example `phone-on-linux`
  drops `-new-group`, the member of 0.5 and `SERVERS`.
- The phones' restore of a group made before 0.6 through the core: `cbb_restore`,
  `cbb_member_manage_card`, the manage action `recover_with_sheet` and `cbb_piv`'s `make`,
  `put`, `issue` and `sign`, with the Aurora and HarmonyOS apps' restore screens and the
  HarmonyOS app's "Put it on a YubiKey" of a group of 0.5. On 0.6 a phone in the group changes
  the root with the recovery key, and restoring on a new phone comes with 0.7.

- The phone apps' join by the phone's own QR code (the phone listened and the group's device
  scanned it and dialed in) and their old "Add a device" screen that scanned such a code: every
  phone app joins and adds at home through the pairing window ([phone apps](docs/apps.md),
  "Screens"). A remote invitation and a restore keep their screens.
- Sync away from home in a group made before 0.6: `cbb` refuses `away`, `hub`, `invite` from
  afar and an invitation of such a group, and says to start a group of 0.6. In a
  group of 0.6 a hub that serves with new settings (a new forwarder) starts again with them,
  a member that turns away on while connected gets the hub's offer within 15 s, `away -off
  -on` drops the connection through the tunnel, `-tunnel-via` is followed, and `status`
  shows a hub standing by. Its tests are the 0.6 ones in `member/tests/away_live.rs` and
  `away_hubs.rs`.
- The phone apps' own tunnel, hub and relay link for a group made before 0.6: such a
  phone syncs at home only and invites through a hub of the group; the phones' tunnel library
  (`cbb_tunnel*` and the example `tunnel-on-linux`), the kits' tunnel, phone hub and
  invitation window, and moving the hub to a computer or making one a hub from a phone go
  with it. In a group of 0.6 the Live member runs sync away from home, the hub and the relay
  on the phones as before. The forwarder's check from a network that blocks WireGuard is
  `TestAwayThroughRealForwarder`, between two Rust `cbb`. The kits' `sendTunnel` and
  `setTunnelKey` and the 0.5 member's `send_tunnel` and `tunnel_key` in ffi, which no app
  called after that, are gone too.
- The blind relay's server in Go (`internal/relay`): the relay is `cbb-relay`, in Rust, alone.
  What stays of the package is a device's side in Go, with which the tests of
  `internal/relay`, `internal/tunnel` and `internal/service` check `cbb-relay` from outside;
  its tests that looked inside the Go server are the Rust relay's own (`member/src/relayd`).
- The lite member's archives (`cbb-lite-linux-*`), their release jobs and unit, `get.sh
  --lite`, and OpenWrt's `memlimit` setting (`GOMEMLIMIT`, which only the Go service read).
- The Rust core as WebAssembly in the Go programs (`internal/core`, `wasm/`, wazero and the
  build tags `cbbwasm` and `cbbcore`): `cbb-helper` and `cbb-forward` run Go's own rules,
  which the interop vectors and the differential run keep the same as the core's. The Mac's
  `cbb` and `cbb-helper` are signed with no entitlement at all, since nothing compiles code
  at run time any more.

- The Go packages that only the Go service used: `internal/update`, `internal/piv`,
  `internal/tmuxpaste`, `internal/consolepaste`, `internal/sysinfo`, `internal/uptime` and
  `internal/steamos`, whose work the Rust `cbb` does and tests, and the functions no Go
  program calls any more. `TestProjectAddresses` now compares the copies of the update
  servers' addresses with `member/src/update.rs`.

- `tools/repocheck` refuses the names of what the project removed for good (the core as
  WebAssembly and its build tags, the phones' tunnel in Go, the Go packages the Rust `cbb`
  replaced) outside the changelog, the decisions and the list of removed tests.
- VLESS with REALITY: `cbb forward -vless-site` is gone, with the REALITY key, the Go
  client and `cbb-helper`'s way for it. VLESS runs over XHTTP behind the web server of the
  forwarder's own site, on every member and phone. A forwarder started with `-vless-site`
  stops with an error, and a client refuses an older forwarder's REALITY offer and stays at
  home; move such a forwarder behind a web server (docs/admin/self-hosting.md). The
  forwarder's key file may keep its old `CBB REALITY KEY` block, which nothing reads.

- The Go command line `cmd/cbb` and the Go service in it: `cbb` is the Rust program on every
  member, with `cbb-helper` beside it on computers. Its tests run on the Rust `cbb`
  (`member/tests/cli_commands.rs`, the service tests in `internal/service`).

- The way in for an iPhone without the app: every phone now joins through its app,
  with a key of its own. Gone with it are the iPhone shortcut and its token, `cbb pair
  -phone` and `-new-token`, the configuration profile and its pages, the iPhone CA and the
  `cbb.local` certificate, the shared address `cbb.local` with `cbb holder` and the TXT key
  `h`, the `phone_ca` message and hello field, and the record role `shortcut`. The member
  port now takes TLS alone. A group a computer created keeps working; an iPhone that used
  the shortcut joins it with the app ("My group was made on a computer").
- The Rust core's reader of group records of version 1 (`records`): commands now live in
  `command`, and the interop vectors of version 1 (`go-*.json` for records, commands, hubs
  and credentials) give way to the `v2-*.json` vectors of the same cases.
- The record vectors of version 1 in `testdata/interop/strict-generated.json`: the vectors now
  hold bodies of version 2 for every record type, each field against its row in protocol.md
  section 10, the canonical form and the sizes, and Go and the Rust core must read each alike.
  They are written to `strict-generated-1.json`, `-2.json` and so on, each under a megabyte,
  and every reader takes all of them.
- What was left of groups made before 0.4, whose group CA certified no admin CAs and whose
  key every Linux and Windows member held: such a group went with records of version 1, so a
  computer now leaves it at its first start, as it leaves a group of 0.5, even without a
  records file, and no code path treats any member as a holder of the group's key.

### Fixed
- `tools/e2e/drills.sh` runs the phone's recovery drills again (`TestFFIPhoneChangeRoot`,
  `TestFFIPhoneYubiKey`); it named a test that no longer exists and so ran none of them.
- `cbb global on`, `cbb global hub -away-on` and `cbb global relay` warn that the device's keys
  sit in files only where they do; a device with its keys in a TPM or the Secure Enclave is
  told what sync away from home does, without that warning.
- The test bench (`tools/bench`) runs today's commands again: `cbb sync` for the sync mode,
  `cbb status` for the devices, `cbb remove` instead of revoke, and the recovery key for a
  change of root. G26 takes the root with `cbb recovery` and the sheet that `cbb new` showed,
  G27 checks that `cbb takeover`, `cbb takeover -delay` and `cbb handover` are refused with a
  pointer to `cbb recovery`, the random walk (G40) changes the root the same way, and the
  control-socket case expects the refusal of `remove`, the operation it sends.
- `cbb takeover`, `cbb takeover -delay` and `cbb handover` print only the service's answer,
  which points to the recovery key, and no longer a claim that waits; a recovery the service
  did not finish says so. `cbb`'s help shows that `cbb remote code` reads the TV's code from
  standard input, and the container's README joins a group with `cbb pair -code` and names the
  forwarding-only hub.
- The privacy page says the apps send no bug reports in this version: the key that seals
  them is not in the build yet.
- The release builds the iPhone app for TestFlight with Xcode 27.2 and the iOS 27 SDK, as
  App Store Connect asks of every upload from April 2027; it was built with the iOS 26.5 SDK.
- The iPhone app, its extensions and its watch app carry the release's version and build number
  in their Info.plist, which Xcode 27 no longer fills in by itself, and `testflight.sh` checks
  every bundle in the archive before it signs and sends it. The Mac app
  carries them too, and the release checks it after the build.
- The iPhone app's settings read the version row out as one, "Version" and its number.
- The installer's Chinese and Arabic messages name the `--no-helper` option, and the
  Simplified Chinese texts of the apps, `cbb`, the website and the guide use one word for
  each thing after a review; the Chinese diagrams' purple labels fit their text.
- No text still points to what 0.6 removed: `cbb` suggests the recovery key, not a takeover,
  when the root is the only admin; the Aurora app asks to save the recovery key when a group
  is made; the Android and HarmonyOS apps no longer mention remote paste onto the phone.
- The iPad's UI test of the sidebar waits up to 20 seconds for the chosen tile to show as
  chosen: one read of the screen's accessibility tree takes 4 to 12 seconds on CI's small
  machine, so 5 seconds ran out while the next tile already stood chosen.
- On an iPhone at the accessibility text sizes the count of devices online stands above the
  sync switches, set by the text size rather than by what fits, so the layout does not
  change while the text grows.
- A device installed without root can no longer be made a hub that only passes copies on:
  `cbb` refused it as a trusted hub only, while every program of its user can take its keys.
- `cbb-helper` stops at once while the service has taken its connection but not yet
  answered its watch request: stopping closes the connection from the moment it is open,
  not only after the answer.
- On an iPad, a device chosen with the arrow keys reads as selected to VoiceOver, as one
  chosen by a tap does: the screen tells it that it changed.
- A published pre-release gets its Docker image's version tag and its release check:
  `published.yml` waited for a `stable.json` that names it, which no pre-release has, and
  checked the error GitHub answered in its place. It now checks a pre-release by name
  (`release-sign verify -pinned`) with the branch `channel`'s `keys.json`.
- The FreeBSD job runs its Go tests without asynchronous preemption: in its machine on
  the runners' Intel processors Go's preemption signal slowed SHA-256's SHA-NI instructions
  100 times for the rest of each process, and the release tests took minutes instead of
  seconds.
- The interface texts in Arabic, Chinese, Hebrew, Hindi, Russian, Spanish and Swahili, read
  line by line in the apps, `cbb` and the website: one word for each term, mistranslations,
  missing words and punctuation (900 strings).
- The documentation describes how things are, without dates and notes of how they came to
  be; the README's quick start pairs with the six-digit code, and the Mac app's Sparkle notes
  say that the app is in the release's `.pkg`.
- A release's draft is made again when its CHANGELOG section is long: GitHub refuses notes
  over 125,000 characters, so `packaging/release-notes.sh` gives a section over 60,000
  only its opening summary and a link to CHANGELOG.md, and CI checks the notes stay under
  90,000.
- The test that one paste helper runs for each tmux server no longer fails when another test
  starts a process just as it frees the lock (that process holds the lock until its exec): it
  waits for the lock to come free with a blocking flock.
- The VLESS client makes one Xray instance at a time: each sets Xray's process-wide system
  dialer, and two dialed together wrote it at once.
- The iPad's UI tests in CI fail less by chance: the sidebar test finds the next tile before
  the arrow key rather than after it, when the search could outlast its wait on CI's small
  machine, and a test whose app XCTest never saw start is run again like the other launch
  failures.
- The iPhone app no longer asks the system for its Live Activities on the main thread at every
  refresh: it reads them once, off the main thread, and keeps the list itself.
- The preview of who stays after a change of root with the recovery key works in the iPhone,
  Android and Aurora apps: the member took that step, which signs nothing, only with a key, as
  HarmonyOS's app sent an empty one; ffi's manage now takes a step without `public`.
- The iPhone app's Home no longer draws its device list again every two seconds when nothing
  changed: the refresh sets only what differs.
- The push service keeps APNs' or FCM's answer when the platform closes the connection right
  after it: a failed acknowledgement only ends the connection, and the notification is not
  posted a second time.
- A home pairing window's five minutes count from the moment it opens, not from after `cbb
  pair` hears of it: a slow machine no longer gives the window a few seconds more.
- The desktop app no longer hangs when, with error details on, it shows the report of the
  service's last crash.
- The iPhone and iPad app shows its card about a group from before 0.6 and the main device's
  mark in the device's details in the phone's language, not always in English.
- A device that refuses or fails a command cleans its reason before it answers, so a reason
  with a line break or over 256 bytes reaches the sender instead of being dropped.
- OpenSSF Scorecard waits for `android-wrapper.yml`'s check of `gradle-wrapper.jar` on the
  same commit before it looks: both start on a push to `main`, and Scorecard counted the jar as
  unchecked while the check still ran. The format's checker and the copy of amneziawg-go
  require `golang.org/x/crypto` v0.59.0, as the root module does, where they still named
  v0.58.0, which OSV lists for its old `openpgp` package (unused here).
- The tray app's Add a device dialog closes by itself when the device joins after it was
  cancelled and opened again at once; the first close used to end the new pairing window.
- The iPhone, Android, HarmonyOS and Aurora apps join with a remote invitation of 0.6
  (`cbb://join#`, from `cbb invite` or an admin phone): their screen read only the invitation
  of 0.5 and said the text was no invitation. The screen no longer shows a group, a hub or an
  expiry, which the invitation of 0.6 does not carry, and refuses an invitation made for
  another kind of device.
- A computer joining from afar with `cbb join` no longer waits five minutes and gives up when
  the admin answers at once: it forgot an answer that came before it had written down that it
  was joining.
- The ESP32 firmware builds again without the `board` feature.
- The computer and Mac apps say that a recovery by the group's recovery key makes the computer
  the group's root at once, as it does on 0.6, and no longer that the claim waits for the
  group's takeover delay.
- A member that is given the revocation list of Android attestations it already holds no
  longer takes it as a new one on the second time: it wrote the list again, said it took it
  and checked its peers' evidence again for nothing.
- A hub of sync away from home now answers the devices that were connected to it before it
  served, as soon as it serves: their `tunnel` waited for its next round, 15 s later, so they
  learned of a new hub, or of the hub a move went to, that much later or not before the old
  hub stopped.
- A device that leaves its group no longer finds its list of known networks
  (`networks.json`) written again right after the leave deleted it: the list stops being
  written once the member stops, before the group's files go.
- The iPhone app's theme swatches in Settings are laid out all at once, so none is left
  undrawn while its name is on screen (the accessibility audit of `testLanguages`).
- A restart of the service no longer leaves it unreachable for a few seconds where the
  system starts the new process before the old one has stopped (procd on OpenWrt): the new
  one waits up to 15 seconds for the old one to go instead of stopping with "another cbb
  service runs", and the old one, stopping late, no longer removes the new one's control
  socket.
- A phone stops dialing a device the group removed, although its app still finds it on the
  network; it looks again every 30 seconds, in case the records bring the device back.
- The op `current` gives a phone's app the copy's images or files and its lifetime, so the
  app fetches files a computer copied even when the board did not write the copy, and hides
  "Last received" when the copy's own lifetime ends.
- The group a phone's app shows marks a device that offered an admin key when it paired
  (`offers_admin`), which the root's "Make it an admin" needs.
- The bench's phone suite runs under Docker Desktop on macOS and Windows (its relay to the
  phone listens on the loopback, which the members reach as host.docker.internal), and the
  members reach the UDP ports the app holds open, such as the tunnel of a hub on the phone,
  through the emulator console's `redir` and a UDP relay. Its quick actions test checks the
  core's answer that this build does not run them on the records of 0.6.
- A hub's message that reached a member before the records naming its sender a hub waits for
  those records instead of being dropped, so a member that met a hub early still uses it.
- A member seals its current copy again to a device that became a reader after the copy was
  made (its keys statement or record came later, as after a change of root), so that device
  gets the copy too.
- A device added after another one now reaches it: each device sends its intro, its own
  record and the records that prove it up to the root, as its first message to a member, and a
  device whose key the peer does not know yet gets through once its intro checks. Before, a
  phone that joined first refused a computer added later through a phone root, which never
  meets it, and never learned of that computer.
- The service test of an admin turning another device's sync waits for that device's keys
  statement, not only its connection: a command sealed before the statement arrived was
  refused, and the test failed now and then.
- A hub reached only through its forwarder no longer asks to open its UDP port to the internet
  or lets its service take that port from any address: the forwarder's endpoint, which the
  status lists among the hub's, no longer counts as an address of the hub's own.
- The Android app says so when it could not ask for the fingerprint, face or screen lock
  because it was not on the screen; it said the computer could not be reached.
- "Create a group" on the iPhone and Android apps keeps the new group's pairing window open:
  the app went Home as soon as the group was made, which closed the window the Start screen
  had just opened, so no device could join. The phone now goes Home when the window ends.
- The Swift kit's tests cover its 0.6 code: the records' levels, a hello's device, manifests
  and names, notices and the list of a change of root, the reasons why a phone does not sync,
  the home network's addresses, the keychain signer and the root phone's away calls; code
  nothing calls any more went (the keychain identity of 0.5's TLS, sealing a command, a
  manifest's and a signed body's own check).
- The Kotlin kit is back above its coverage floor: code of 0.5 that nothing calls any more
  went (its DER writer and reader, the blob's sealing and opening, a result's reason
  cleaner), and tests cover the member's values, manifests, names, keys and the group file.
- The Android emulator tests admit a computer as a group of 0.6 does: the phone opens its
  pairing window and the computer joins with the text of its QR code (`cbb pair -code`),
  which the bench's helper lets the members reach (`adb forward` and a relay on the
  fleet's gateway); they waited for the QR code of 0.5 that a computer no longer shows. The six
  digits alone need the window's mDNS announcement, which the emulator's network does not
  pass to the members. Their waits
  let Compose run each round: the screens' effects run on the test rule's dispatcher, and a
  bare sleep held the window that "Create a group" opens until the wait had failed. They
  take Espresso 3.7, whose touches work on Android 17 too. The emulator's network passes no
  mDNS, so after a computer joins the test hands the phone the computer's address, which a
  debuggable build alone takes, as NSD would at home.
- CI's differential run compares Go, the Rust core and the Kotlin kit: the iPhone kit's
  verdict test went with its own readers, and the run failed looking for its output.
  The Android emulator test of the phone as a hub checks the hub at home only, the
  invitation it serves and the home network, as a group of 0.6 has them; it no longer
  compiled against the app, whose forwarder setting is the root's now.
- The HarmonyOS app builds with DevEco Studio 6.1.1: it called Wear Engine and Live View
  as declarations of our own said, not as the SDK does (no phone category, success as
  `COMMUNICATION_SUCCESS`, the receiver unregistered with its device, a Live View's
  `primary` under `liveViewData`); `apps/harmony/check/` follows the SDK now. The core's
  library moved to `apps/harmony/core/`, which hvigor's clean leaves alone, and DevEco's
  Previewer takes a stand-in for the native module (`entry/src/mock/`), so the pages show
  there as on a phone in no group; a module that did not load is a broken build, not a crash.
- The HarmonyOS app's buttons take its own colours: filled with the accent when they lead,
  the accent's text on a light surface otherwise, in place of the system's blue and pale grey
  that were hard to read on the app's beige and dark pages.
- The Aurora app keeps the core's own words when a YubiKey refuses: they go to the error's
  details (shown in a debug build or with `CBB_ERROR_DETAILS=1`, logged always) under the
  message in the user's words, which had replaced them and left the step unknown.
- A device that joins with six digits no longer dials a member whose pairing window just
  closed: mDNS may still serve that member's old announcement for a moment, and the browse
  now drops a device whose newer announcement shows no window, or that leaves.
- On the records of 0.6 a hub's status gives its UDP port and whether it hides its tunnel, a
  hub that stands by names the hub above it that it uses, `cbb devices` marks as hubs the
  devices this one knows serve and gives each its place in the group's order of hubs
  (`hub_rank`), a hub forgets the tunnel keys of a device the group removes, a hub whose
  forwarder holds its VLESS user ID for another group takes a new one, and stopping a device
  that is no hub says so rather than that it is the group's last hub. The Go tests of the hubs
  name them with `cbb global hubs` first and read the tunnel's keys of 0.6 (`toward`, `held`).
- On the records of 0.6 a computer in a container offers no admin key when it pairs unless its
  user set `CBB_KEYS_IN_FILE=yes`, `cbb devices` lists a frozen admin as no admin until the
  freeze ends, as the core counts it, and a home pairing window counts its five minutes in the
  device's running time from end to end, so a wall clock set while it is open no longer ends
  it. A build for tests checks the sealing keys as often as `CBB_TEST_RENEW_EVERY` says.
- On the records of 0.6 a device away from home names as its hub, in `cbb global` and `cbb
  status`, the one its tunnel uses, else the first hub in the group's order it is connected to
  by any way, rather than the first offer it took.
- On the records of 0.6 a hub's offer carries the AmneziaWG settings and the VLESS way that go
  with its next key (offer fields 10 `next-obfuscation` and 11 `next-vless`, docs/protocol.md
  section 11), so a client that was away across the hub's change of period reaches it with the
  new settings and user ID, as before 0.6; a forwarder's endpoint that the hub serves under its
  own key moves to the next key with it. The format's vectors and the Go reader carry them.
- On the records of 0.6 an admin computer that removes another admin, or unfreezes one, hears
  that only the group's root does it, and its freeze of an admin names that admin's key alone,
  as the core counts an admin's freeze, rather than a record that would not count.
- On the records of 0.6 the copy a member sends as a connection opens is one it made sealed
  again to that peer by the records as they are then, and a member that takes records refusing
  a peer, removed or frozen, ends that connection before it sends anything more, so a refused
  device gets no records at all.
- On the records of 0.6 a copy made while no other member was connected, or before a new device
  knew any reader's keys, reaches the others once they meet, as on 0.5: each member sends its
  current copy as a connection opens. The new root thaws a device that a change of root carried
  over frozen. The Go tests of the takeover now take the group over with the recovery key
  (`cbb recovery`), and check that a takeover, a handover or a removal of the root without it is
  refused.
- On the records of 0.6 a pairing window closes when its `cbb pair` ends and counts its five
  minutes in the computer's running time, and `cbb pair` prints the QR code's text, which a
  computer that cannot find the window by mDNS types instead of the six digits; a device that
  joined at an address dials it at once when discovery finds none of the group.
- On the records of 0.6 `cbb copy`, of a text or of files, reaches this device's own clipboard
  again, as well as the group, unless the clipboard holds that text already.
- On the records of 0.6 a device that joins dials the member it joined through only when no
  connection came by the time the fallback dial would come, so that two members keep one
  connection between them; each member logs the address it is connected at and when it takes
  newer entry points from a peer.
- On the records of 0.6: a device's hello goes to the members connected again when it changes
  (a mute, sync off, a quick action), and the mute in it says the time left, not its end;
  only an admin ends a mute an admin set, and on the control socket only an admin mutes
  itself; the members end their connections with a device the records refuse now, such as
  one just removed, which need not learn why; the group's last copy, made on a device removed
  since, is dropped.
- On the records of 0.6 images and files reach a device away from home through its hub
  again: a hub serving fetches the blob of each copy it does not write itself within its limit
  away from home (`cbb config max-copy-away`), and serves through its tunnel only blobs within
  that limit.
- On the records of 0.6 a hub fetches the release archives its group's devices update from
  again (control operation `release_want`), as with 0.5: a computer that `cbb update` updates
  names its archive in its hello's `device` map, and the hub's `cbb update` downloads the ones
  it does not hold whole and serves them to the group. On the records of 0.6 a member that
  takes a newer signed release or entry points passes them to the members connected at once,
  not only to one that connects later; `cbb status` shows the release held and the update it
  offers; and `cbb update` fetches an archive from a member that holds it (`get`, t 13) instead
  of saying it is not done yet.
- Proven keys work on the records of 0.6 as with 0.5: a computer with a TPM sends its
  evidence (t 19, the data of docs/protocol.md, section 17, "Evidence on the records of
  0.6") and answers the root's credential; the root checks an Android chain or a TPM's
  evidence through its helper, records the device as `store` 4 (`proven`) with its `proof`,
  and as `hardware` again when the revocation list names a certificate of its chain. Only
  the root records; a rootless device is never recorded as proven.
- On the records of 0.6 `cbb global relay` on an admin says that only the group's root sets
  the group's relay, instead of "not done yet"; `cbb leave` sees a group of 0.6 and deletes
  its push registrations, server faces and secret as well; the root's leave with other
  devices says to remove them first.
- On the records of 0.6 `cbb update` reaches the mirror away from home through the hub's
  VLESS settings again (control operation `update_way`), as with 0.5: a hub's own
  forwarder's with the group's VLESS user ID, else the hub the member goes through or tries
  first.
- The member of 0.6 sends the phones the push events `own_record` (to the phone whose record
  changed) and `stopped` (once, when the group's records stop it), and keeps the push
  service's previous face across a restart, so a phone registered in the period before still
  gets its pushes until that face expires.
- `cbb resolve` works on the records of 0.6: the root voids both histories of every key that
  signed two, and the admin computer whose key it was signs again by itself what its log
  (`signed-records.json`) says it signed; the core's writer then goes on below the fork
  instead of after a voided record, and `cbb status` lists the conflicts again.
- On the records of 0.6 a small device's own command (`device`) sent to a computer or a Pi is
  refused with "this device has no command NAME" instead of an error that it is not done yet.
- A pairing window on 0.6 no longer reports a failed try for a connection that ended before
  it tried a code, such as one that dialed before the window opened and found another
  window's key; the window's next word is then the device that pairs.
- On the records of 0.6 a member's hello says where its keys live again, and the group's root
  records it: a member whose record says `file` while its key is in a TPM or the Secure
  Enclave gets `hardware`, and a rootless install gets `rootless` without an admin key, so a
  member with its key in the hardware becomes an admin without the warning about keys in
  files.
- A hub moved before its own tunnel served no longer says it serves once that tunnel starts,
  and a hub that says it stopped leaves no minute of grace behind: the new hub of `cbb global
  move` serves at once instead of standing by.
- `cbb recovery` refuses a second claim on the device that just became the root, in the
  moment before it restarts with its new root key, instead of making another root.
- The Rust member's takeover and recovery tests run on the records of 0.6: an admin is made
  with the key it offered the root, a takeover, a claim's delay and a handover are refused
  with the way to `cbb recovery`, and recovery takes the sheet that `cbb new` showed.
- On the records of 0.6 a join with an invitation whose hub does not answer through the
  guest tunnel (an invitation used up, a hub that is off) ends within about 20 seconds with
  why, instead of waiting minutes for an admin that cannot be reached.
- On the records of 0.6 the project's relay is met where the newest signed entry points put
  it and with the keys the newest keys.json names, so that a move or a new key there needs no
  new settings from the root; a link that keeps failing fetches the signed lists again from
  the relay's server, and newer entry points or keys give the group's devices their faces at
  once rather than at the next period.
- A member of 0.6 no longer holds up its status while the link to a relay it leaves ends.
- The ZX Spectrum Next's `.cbb pair CODE` joins a group of 0.6: it passes the home window's
  ID and member key from mDNS to the Pi's `cbb next link` (`-window`, `-fp`), which joins
  with the six digits through the Next's ESP.
- On the records of 0.6 `cbb pair` right after `cbb new` waits for the new group to start
  instead of answering that the device is still starting, and a pairing window that opens
  right after another closed announces its own ID by mDNS, not the closed one's.
- On the records of 0.6 a record that an admin writes reaches the root on a connection the two
  keep: the admin sends its `have` again whenever its set changed since its last one, as the
  root sends no new hello when only the admin wrote.
- On the records of 0.6 a change of root reaches a member on a connection it keeps: on a
  `have` the member asks for the list the change waits for and what its records name, as it
  does on a `hello`, which a peer that wrote nothing new does not send.
- A Linux service that does not run as root no longer tries to write polkit's actions in
  `/usr/share/polkit-1/actions` at every start and log the refusal: it leaves them to the
  installer (`cbb confirm-setup`) and says once, at start, when they are not set up for its
  user.
- An admin phone pastes pictures and files on a device again: the iPhone and Android kits
  sign the paste command of kind `media` that names the group's copy, which they refused to
  build before.
- Members given each other's addresses with `-peer` no longer reconnect to each other
  several times a second: a member dialed a member it was connected to every second, and
  when the member with the lower device ID did, its new connection replaced the old one on
  the other side while it dropped the new one itself, so both ended. A member now remembers
  which member it found at an address and leaves it alone while it is connected, and a
  dialer keeps or drops its new connection by the same rule as the side that accepts it. A
  member on one machine also took the address a dual-stack listener shows for 127.0.0.1
  (`::ffff:127.0.0.1`) for one at home, so its dials to the loopback address replaced that
  connection as a tunnel's would.
- A root that got a member's key evidence over two connections at once signed two records
  with the same number, which stopped the group as two histories of the root's key; a
  member signs its records one at a time now.
- `cbb pair -code ADDRESS` while the service runs joins through the service, as `cbb pair
  -code` does, so the device takes the service's `-name` and capabilities (or those `cbb pair
  -name` and `-caps` give); it joined by itself, under the computer's host name.
- A hub that started serving in place of one above it ended its first clients' connections
  a moment later, when it made its key for the next period, and those clients then tried the
  hub above, which may be off, before it again. The hub makes those keys before it listens,
  and only a hub that serves reconnects its members for a new offer.
- In Settings on the iPhone, the theme swatches grow with the text size as their names do,
  and no theme's name in Hindi reads as clipped to the accessibility checks.
- The Aurora app renamed and handed the group over to no device, and named no sender of a
  remote paste: its pages read a device's ID from a field the core's list does not have. An
  Aurora phone refuses a paste of pictures or files, which its Bluetooth keyboard cannot type,
  in place of typing the copy's ID.
- Pairing and the member port hold up better on a busy home network: the member port
  limits connections in their handshake per device as well as in all, and closes one that
  sends nothing for 3 s; a pairing connection with no window open is answered after one small
  frame; a pairing window counts only attempts that tried a code against its three, takes no
  more guesses from one device once it is one short of closing, and lets an attempt that sends
  nothing give way to the next; a device that listens to join takes no more attempts from a
  device whose attempts keep ending without a code, gives a dialing member 10 s to prove the
  code, and lets an attempt that proved nothing give way to the next (the Nano ESP32 has the
  10 s too); a device's addresses count as one only within a global IPv6 /64, never the home
  network's shared ones;
  `cbb pair` with the six digits alone admits only when one device waits to join, and stops at
  its first attempt; a device that joins by an invitation joins only the group the invitation
  names (computers and phones); a connection that carries records only takes small frames;
  commands run a few at a time per connection, and a command that fails badly frees its
  place; the mDNS cache is checked ten times a second and starts again empty when it grows
  past 1024 records or mDNS stops answering, pausing longer each time while that goes on; the
  addresses of a connected member are kept as they are, new addresses never push out all
  those known, and a goodbye by mDNS no longer stops dialing a device of the group
  (docs/protocol.md, sections 4, 6 and 12).
- A pairing code is drawn so that every code is as likely as any other; an admin key at
  pairing must be new to the group's device keys, every root's key (the group CA's too) and
  the recovery key; an admission
  whose Welcome cannot be sent adds no device record.
- The tray app runs `pkexec` and Windows PowerShell from the system's own folders, never by
  their names; the service's `panic.json` is readable by the service alone.
- A Rust `cbb` that started looking for its group by mDNS just after another device asked a
  member for its TXT record could find that member without one, take it for another group's
  and never dial it. It now asks the members for their records again, a little later each
  time, until that member's TXT comes.
- A manifest whose SHA-256 is base64 with bits after its last byte is refused by the Go
  reader too, as by the Rust core and the kits, so every member reads it alike. The nightly
  run's unstable tests run against the Rust service with its helper, and cargo fuzz starts
  a target with no seed from an empty corpus.
- Quotation marks in a few texts: the Android app showed a backslash before them in Arabic,
  Spanish, Hebrew, Hindi and Swahili, and dropped them in English; the Mac app showed the
  backslash in the same languages on its pairing screen.
- Builds use Go 1.27.4, which fixes a crash of an HTTP/1 server in the standard library
  (GO-2026-6859), and rustix 1.1.6 (RUSTSEC-2026-0486).
- The blind relay in Rust keeps the watches of every device it registers: it passed at most 32
  connections through its tunnel at once, all groups together, so from the 33rd device on the
  watches ended and the devices registered again and again. It passes up to 8192 now (the
  `streams` limit).
- A hub, and the relay, answer every connection a burst of them opens at once: past the four
  sockets it kept listening, a connection found the port closed and ended at once.
- A connection through the tunnel to a hub or a relay ends on the far side at once when the
  local side closes or breaks; the far side held it until its timeout, some 30 seconds.
- Muting or unmuting a device, and turning sync away from home on or off or making a device a
  hub, no longer drops its connections, so the device no longer vanishes from the others for
  a moment: it tells its peers in a new `presence` message (docs/protocol.md, section 4,
  "Presence"). A device that refuses to let a phone join as an admin, or to admit while its
  admin key is frozen, now says so in its log as well as to the app.
- The Mac app's Settings fit their width: the language menu, sized to fit with its label,
  widened every row to some 600 points in a 460-point window and cut the rows' ends off on
  both sides. A build's long version is one line cut in the middle, whole on hover; the tray
  app's wraps instead of reaching past its dialog.
- The tray window in Arabic and Hebrew sets the tiles, rows, menus and a card's values from
  the right, as it does the rest of the window.
- The Ruby colour in the dark appearance is a shade lighter (#FF6681), so that its badges
  keep WCAG AA contrast on the tray window's tiles.
- The Android app's Settings in the dark appearance show the title, "Update automatically" and
  "Version" in the palette's text colour; they were near black on the dark background. At the
  largest font size the colour names take as many lines as they need, and the round buttons'
  symbols stay inside their circles.
- The Android app's back button points right in Arabic and Hebrew, where it stands on the right.
- The Mac app's notices (the service not answering, a removed Mac) show their title and text in
  the theme's text colour, for contrast on every theme, and VoiceOver reads a notice by its title.
- The iPhone app's Start screen scrolls at the largest text sizes and in the longer languages
  instead of cutting off its name, tagline and buttons, and "Restore with the recovery key" is
  44 points tall and the screen's width to touch, in the other buttons' medium weight, at
  which its Hindi line is no longer reported as clipped. "Connect Beyond Borders" under the name
  is bold at the title 3 size, large text, whose contrast over the background's glow is
  enough. Settings put as many colour swatches in a
  row as their names fit at the text size, so a long colour name breaks between words instead
  of being cut off. On an iPad, Settings opened from the Start screen cover the whole
  screen instead of a sheet whose lower edge cut the list's rows in view.
- A tunnel's loopback port on Linux takes a client on a dual-stack socket, as Java's on a system
  with IPv6: its user is looked up in the kernel's IPv6 table too, by its IPv4-mapped address,
  where before it was refused at once.
- The tunnel to the hub of a lite member or a phone stays on the way over VLESS when
  WireGuard renews its keys. Once a session was two minutes old the link took the hub for
  silent and moved on to the next endpoint at once, a blocked UDP port when only VLESS gets
  through, and the tunnel went quiet for 15 to 20 seconds every two minutes; a copy sent then
  was lost. The wait at an endpoint now counts from the rekey or from when the hub was last
  heard.
- A joining device's connection through the tunnel no longer drops after 30 quiet seconds,
  as while an invitation waits for the admin's answer: the tunnel's TCP sends a keep-alive
  every 10 seconds.
- A device removed from the group while it was not connected hears that it was removed: on its
  next connection with any member it gets the records that remove it, and its status says so.
  Until now every member refused it before it could hear, so it kept saying it was in the group.
- On Android, pressing the button while the app was still sending as it opened no longer loses
  what the button did: the sync as the app opened, ending later, cleared its message.
- A member started with `-no-listen` dials the members it finds at once, also those with a
  lower device ID: it waited 30 s for them to dial it, which they cannot.
- The Rust member cleans the reason of a command's result before it shows or passes it on,
  as the Go service did: control characters become spaces and it is cut to 256 bytes.
- A release's `winget-manifest.zip` has its line in `SHA256SUMS`, which `release-sign verify`
  and `mirror` ask of every file in `release.json`; it was written after the sums.
- The copy of amneziawg-go requires only what its packages import, at the versions the root
  module selects: the module's own `go.mod` named older versions that never reach the build,
  and scanners that read every `go.mod` (OpenSSF Scorecard) took them for ours. The firmware's
  OSV-Scanner exceptions sit beside `esp32/Cargo.lock`, where Scorecard's run reads them, and
  the stale one for block-buffer, which no longer matches, is gone.
- OpenSSF Scorecard sees the Android app's `gradle-wrapper.jar` checked: the check runs on each
  push to `main` as well (`android-wrapper.yml`), since Scorecard wants a successful run of it on
  `main`'s latest commit and `ci.yml`'s runs are on pull requests. The core's test of a salt of
  the wrong length takes a real salt a byte short and a byte long, not a run of zeros, and
  `cbb`'s test of a wrong YubiKey management key takes the factory key with one byte changed.
  The YubiKey's factory management key is made from Yubico's rule (the bytes 1 to 8 three
  times) in one place, which the example phone's fake card uses too, not written out twice.
- A member removed from the group while it was still answering the hello of the connection that
  removed it hears that it was removed: when its own writing failed first, as the other end hung
  up, it dropped the records it had already read, and every later connection was refused.
- Members on a computer with several network interfaces (Docker's bridges, a VPN) connect to each
  other again: one could be found by mDNS only at a link-local address heard on another interface,
  and its dial then hung on that interface until the connection timed out, while the addresses
  mDNS brought next waited for the backoff. A member's own link-local addresses are dialed through
  the interface that has them, a TCP connect waits at most 5 seconds, new addresses are dialed at
  once, and the log tells why a member cannot be reached and when mDNS publishing changes.
- A member that booted less than a minute ago no longer writes an old copy from the group to
  its clipboard as if it had just been made: the age of a copy counted at most the time since
  the boot.
- `cbb pair` out of a group waits for the phone on the running service's port, the one its
  firewall rule opens (on OpenWrt the port in `/etc/config/cbb`), not on the default one.
- `cbb action`, run by a user, no longer fails on the polkit rule when the actions that are
  on need no right.
- The Rust service fetches a file or a release archive once when two requests want it at the
  same time; the second waited on chunks the first had taken and could fail.
- A lite member away from home reaches a hub that answers only one of its ways, as over VLESS
  when its UDP port is blocked: a tunnel link that ended before the hub answered left the next
  one to start at the same dead endpoint, and a dial gave up just as a link moved on to the
  next, so the member never got through. The next link now starts at the endpoint after it.
- A hub whose hellos go to its forwarder over VLESS registers again when the forwarder sees
  none of them for 20 seconds. The local way carries the hellos in one flow, and a flow whose
  first request over XHTTP got no answer carried nothing for as long as the hub kept sending.
- A file or an image from the group reaches a phone whose Downloads has no `CBB` folder yet:
  the member makes the folder, where it failed with "No such file or directory" on Aurora.
- When a joining phone refused the code an admin typed, the admin's side of the core's
  admission said only that pairing failed; it now says the code was wrong, as the other
  failures of a wrong code do.
- The Rust service no longer renames itself in mDNS ("ID (2)") when its pairing window
  opens or closes, which kept the other members from finding it: the registration is
  updated in place rather than taken back and made again.
- A pairing window opened by an admin moments after it became one no longer fails as a
  wrong code: each attempt binds the pairing to the certificate its handshake presented,
  not to the one from when the window opened.
- On a big-endian router (MIPS) a known network is told by its gateway again: the gateway's
  address in `/proc/net/route` was read with its bytes reversed, in Go and in Rust, so it never
  matched the ARP table.
- A peer that sent a certificate the member refuses, as a device of another group dialing a
  lite member or a phone's member, brought its process down: after the handshake failed, the
  core's TLS session asked rustls for its alert with an empty buffer while rustls still
  pointed into the bytes it had kept, and rustls panicked. The session now hands it the bytes
  it kept, only while it has records queued.
- Every member checks the role of a copy's origin when it takes the copy: one from a hub that
  only passes copies on is dropped, as docs/protocol.md section 11 says, in Go and in the Rust
  core that the lite member and the phones use.
- The forwarder charges a hub's registration over VLESS to the hub's own address, as it does
  a direct one, and the uploads that XHTTP holds before a client opens its session to the
  client's network and to all sources together; the web server in front names the client's
  address in `X-Real-IP` (docs/relay-budget.md, "XHTTP"; add the line to an existing nginx
  location).
- The ZX Spectrum Next hands the Pi its user's remote paste setting once after each
  `.cbb paste-receive`, so that an admin's `paste-off` stays off when the network starts
  again; `.cbb install` no longer turns remote paste on: it is off until the Next's user
  turns it on.
- The Mac's installer package keeps its files for the service in a folder that only root
  may change, `/Library/Application Support/cbb-package`, and its script checks that before
  it installs them.
- `packaging/macos/pkg.sh` builds on macOS 27, whose `pkgbuild --analyze` leaves out
  `BundleIsRelocatable`, and keeps the checkout's provenance attribute out of the payload.
- `.cbb update` on the ZX Spectrum Next takes a newer `CBB` and its files only from a list
  signed with the release key (`zxnext.json`, which `release-sign publish` signs and the
  mirror serves as `zxnext/SIGNED`), checked by the Pi's `cbb` against its pinned roots
  (`cbb next check-list`), and no longer from the site's plain list. It now needs the Pi to
  answer. docs/threat-model.md says what the first `.http` download trusts.
- The iPhone and Android apps' button no longer sends a text the phone sent before over the
  image or files it shared since: it compares the clipboard with what the phone itself sent
  or took last, besides the group's copy (design.md, "The one button").
- A hub that only passes the copies on now passes images and files on too: it fetched no
  blob, since it reads no copy, and the members fetched it from each other forever.
- The devices take the offers and shares of a hub that only passes the copies on, as its
  record allows (the core's `hub_peer`): computers and lite members ignored them, so a client
  away kept only what the hub before it had passed on.
- `cbb status` says which devices are hubs, and which of them only pass the copies on, as
  the apps' device pages do.
- A phone that is the hub while its app is open no longer dials itself: its browser found
  its own announcement and the phone kept a second connection to its own device ID.
- The Android emulator check of files from a computer waits for the computer's files to
  reach the phone before it presses the button; pressed earlier, the button sent the
  phone's older clipboard text, which then won over the files.
- The iPhone app no longer freezes while iOS asks whether it may paste: it reads the
  clipboard off the main thread, for the remote paste sheet's empty field and for a sync
  that reads the clipboard itself, so iOS stops reporting a hang of the app.
- Away from home, the iPhone app no longer misses a hub's new offer, or sync away from home
  turned on or off, that comes while it connects or serves a connection instead of waiting:
  it tries again at once, as the Android app does since 0.6, instead of after its next wait,
  up to 30 seconds.
- An unfrozen admin computer connects again at once: the members that refused
  it dial it as soon as the unfreeze, or a record that changes the group's root, reaches
  them. Until now it waited for its next try, up to 30 seconds after many refusals.
- The iPhone and Android apps no longer give up on a device that does not take the connection
  yet, as the ZX Next does for a moment after it shows its QR code: they dial it again every
  two seconds for twenty, saying "The device is not ready yet. Trying again (2)…" with the count, without a
  second Face ID or fingerprint, instead of showing an error that only leaving the scanner
  cleared.
- Away from home, the phone apps showed the devices behind the hub as offline, although
  pastes and other commands reached them through it. A computer now tells the phones
  connected to it which members it reaches (`reach`, docs/protocol.md section 4), and the
  apps show those as online through the hub.
- A phone as the hub could not register with its forwarder: the registration dialed through
  the service's list of allowed addresses, which only the service on a computer fills, so the
  phone refused the forwarder's public address as "outside the home network". The hub's
  registration now takes the addresses it may dial from its settings: the service's list on
  a computer, and only the forwarder's own address on a phone.
- cbb for macOS, signed with the hardened runtime (the release's Developer ID build, and
  `packaging/macos/sign.sh`), was killed by macOS 27 as soon as it loaded the Rust core,
  so `cbb version` and the installer failed: wazero's compiled code needs executable memory
  that no signature covers. cbb is now signed with the one entitlement that allows it.
- The Android app could still show sync away from home as connected for a moment after it was
  turned off; it now shows it off at once.
- On an X11 desktop cbb could crash now and then while it opened another connection to the X
  server or first used XTEST or the screen saver extension: xgb's extensions write tables that
  every connection reads. Each extension now starts once, before any connection takes events.
- A remote paste to Windows was refused with "not at the screen" though the agent ran in the
  session at the console: the service, as NT SERVICE\cbb, may not list the sessions, and now
  asks for the console's session first. A refusal names the target's session, or what the
  system did not tell about its user.
- The service logs why this device's keys are in a file when the machine has a TPM: the TPM
  that did not open, or the error of the key it did not make. Until now a TPM that failed left
  the keys in a file without a word.
- `cbb pair` on a member that is not an admin says that the device is in a group already
  before it names where to add more devices; it read as if the device had to join first.
- An unknown command prints one line that points to `cbb help` instead of the whole help,
  and `cbb cbb status`, the name typed twice after a path to `cbb.exe`, says to drop it.
- `cbb pair` draws its QR code in the console that Windows PowerShell 5.1 and cmd open in:
  it turns on the console's escape sequences, which only Windows Terminal had on, so the
  code came out as `←[97;107m▀` text. Its note on a firewall in the way names Windows
  Firewall there, not ufw or firewalld.
- `cbb next link` on the Next's Pi starts the lite member's service when none runs, pointed at
  its ports, once the Next's clock has set the Pi's: NextPi starts nothing at boot, and after the
  Next was switched off the Pi stayed out of the group until the service was started by hand.
- `cbb next link` dials `-to` at most every ten minutes while the hub answers through its
  tunnel: away from home each dial of the unreachable `-to` held the ESP for its whole try, and
  the tunnel's member connection, silent meanwhile, timed out and connected again.
- `.cbb` (0.4.2) takes the ESP8266 out of a transparent connection before it gives up on it:
  after a `.pibridge` whose connection ended, `.cbb net on` said the ESP did not answer AT
  until the Next was switched off and on.
- Sync away from home on the phones tries each of the hub's keys at each of its addresses: a
  hub that offered its next key besides the one it serves with, at two addresses (at home and
  at its forwarder), was tried with its key now only at home and through the forwarder only
  with the next key, so a phone away from home never reached it. The phones also start a new
  tunnel when the hub does not answer through the old one, whose sockets iOS may have taken
  back while the app was in the background.
- `.cbb` on the ZX Spectrum Next (0.4.1) runs the ESP8266's UART at 19200 while the network
  runs, and puts it back at 115200 on `.cbb net off`: at 115200 a burst from the ESP, such as a
  phone's TLS hello under `.cbb pair`, overflowed the Next's receive buffer faster than the
  driver hands the Pi its bytes, and the phone's pairing timed out.
- `.pibridge` (0.4.3) refuses to start while `CBB.DRV` runs the network: the driver took the
  ESP's bytes before the bridge saw them, and an update through the bridge stopped at its first
  block.
- `cbb next link` lets the ESP's connections take turns, a block of at most 512 bytes each,
  instead of sending in the order the bytes came: a burst to the phone held back the lite
  member's pings to the computer it dials for so long that the computer closed the connection.
  A datagram of `-udp` goes in one block, whole.
- `cbb next link` times each wait for the ESP's answer on its own: it timed a whole stretch of
  busy traffic, took more than 10 seconds of it for a silent ESP and set it up again, and after
  that took the ESP's refusal of `AT+CIPMUX=1` while connections were open as not ready, so it
  dialed nothing more.
- `cbb next link` waits longer between dials of a `-to` it cannot reach (5 s, doubling to a
  minute), and gives a dial 30 seconds: away from home each dial of the home address held the
  ESP for seconds, and the tunnel's datagrams waited behind it. A restart of the ESP's setup now
  fails what waited for it, the tunnel's dial included, instead of leaving it waiting for good,
  and a dial of a slot the ESP still holds goes on for UDP and starts again for TCP.

- The Rust core, and so the phones and the lite member, took no checkpoint record over 8 KiB,
  while Go took them up to 64 KiB as protocol.md says; it takes them now.
- A new root after a takeover signs the old root's settings again, so the group keeps its
  takeover delay and key level instead of falling back to the defaults.
- On Android, "This is my home network" says so when the phone is on no Wi-Fi or Ethernet
  network, instead of doing nothing.
- Android: making the phone's first group on a new install no longer fails while saving the
  phone's sync mode, whose folder did not exist yet.
- Android: the phone's first group on a new install now gets its key for sealed messages;
  the secret was saved before its folder existed, so the commands for the phone came in the
  open.
- Android: the phone stays the hub while its app is open when one of the app's screens stops
  after the next one started, as a finished screen may: the app counted as in the background
  and the hub stopped.
- Android: a camera that does not start on the add-device screen (none at the back, or held
  by another app) no longer ends the app; it says so, and the QR code's text still works.
- A member away from home whose hub ends the connection through the tunnel at once waits
  before it tries again, as after a try that got no answer, instead of trying again at
  once: each try came from a new UDP port, so a few seconds of it used up the forwarder's
  16 client addresses for the group, and every member of the group was shut out there for
  minutes. The phone's hub logs why a connection through its tunnel ended at once.
- Android: a computer away from home now gets through the phone's hub, and a computer with
  the phone's invitation reaches its pairing window: the kit's member listener and invitation
  window listened on Android's loopback address, ::1, while the tunnel joins each connection
  to 127.0.0.1, so every one was refused. The hub also starts its tunnel again when its
  member listener comes back on another port.
- The lite member's hint when its service cannot be reached names `cbb run` where there is no
  systemd (NextPi on the ZX Spectrum Next), not `systemctl`.
- The phones show where the hub can move while it has no forwarder yet, and ask for the
  forwarder first, instead of hiding the choice.
- A remote paste to a Mac answers in time when the Mac's clipboard holds what Universal
  Clipboard brought from another Apple device: the app no longer reads it to put it back,
  which fetched it from that device first, and it no longer naps while it pastes.
- `cbb global` says "for 1 device", not "1 devices".
- The iPhone app shows why a computer refused a remote paste under the text, where the
  keyboard no longer hides it.
- The Mac app shows "Allowed" for remote paste once Accessibility allows it, without
  a restart, and "Allow…" opens System Settings again after the leave was taken back.
- On Windows the service names the user of the agent, so it gives it remote pastes and quick
  actions: the service's own account could not look up another user's process, and every
  agent was a user the system does not name.
- The iPhone app shows the group's notifications (a device joined, was removed, and the
  others) while it is open too: iOS dropped them there.
- `cbb keyboard` on a computer in no group said it cannot be a Bluetooth keyboard, though
  the keyboard ran: the status left the keyboard out without a group. `cbb keyboard on
  -layout us` works in the usage's order too, with the flags after the verb.
- The tray app's buttons draw their icons in the middle: they were text symbols, which
  Windows takes from fallback fonts that set them off centre.
- A computer takes member connections to its IPv6 link-local address: it closed them at once,
  as from a network it had not met its group on, so a phone that reached it that way (as
  iOS often does) never connected. The log now says when it closes a connection for that.
- The Mac and Windows installers no longer tell a device already in a group to join one
  after an update.
- A watcher the service refuses (a paste target or the quick actions offered by a user the
  system does not name) is logged once in 10 minutes instead of at each try, every 2 seconds;
  on Windows the line says what the system did not tell.
- A computer's log no longer fills with a line each time a phone's system ends the app's
  connection in the background (a reset or a close by the peer); with `CBB_DEBUG=1` the log
  still has them, and a failed handshake is logged as before.
- The phone app finds the computers again when iOS stopped its browsing: on the first launch,
  where it browses before the user allows the local network, and in the background. A browser
  that waits or fails starts again (after 1 s, doubling to 30 s), and the app browses again
  when it comes back to the front without a computer connected.
- The tray app keeps the last of quick changes in its settings: two changes close together
  could leave the earlier one in `desktop.json`.
- The tray app no longer hangs when the service does not answer, and opened while the
  service is not running it says so instead of showing an empty window.
- On Linux the tray item is named CBB instead of Wails.
- The Mac and iPhone apps take ShowErrorDetails given as YES or NO text, as a launch argument gives it;
  before, such a value was ignored.
- A computer that signs two group records in one pass, or at the same moment, gives them
  consecutive numbers: before, both could take one number, which reads as two histories of
  the signer and, for the root, stops the group.
- A member that ends its connections after saying goodbye, as after `cbb global off -on`
  turned sync away from home off there, no longer resets them: it stops sending and reads
  what the other device still sends before it closes. A reset could make the admin lose the
  command's result and report that the device closed the connection before it answered.
- install.sh no longer fails with ufw on a computer whose kernel has no IPv6
  (`ipv6.disable=1`) or whose ufw has `IPV6=no`: the firewall rules it lists, prints and
  adds then name the IPv4 home networks only.
- A relay on Windows told to listen on any free port no longer gives up when
  the ports the system hands out fall in a range Windows reserves for the other protocol; it
  takes turns picking the UDP port first and the TCP port first.
- The pairing window issues a joiner's certificate by the time-scaled build's clock, as the
  renewals do, so the bench can check a join near the end of the group CA (K5); a release
  build is unchanged.
- The lite member no longer stops the download tool after it has finished, so a download
  the tool ends a moment after its output stands.
- A replaced image's or file's parts leave the cache 10 minutes after the copy that replaced
  them even when no further copy comes; the service sweeps the cache every minute instead of
  only on the next copy.
- Uninstalling on Linux also removes what the installer created and nothing else uses
  any more: an `/etc/tmux.conf` left with only blank lines and an empty `/etc/xdg/autostart`.
- A JPEG pasted on Windows stays within the image memory bound: the PNG that goes on the
  clipboard with it is made from the bitmap once the decoded pixels are dropped, in one
  buffer, and the bound counts it.
- The roots a group knows are found from two sides until they settle (docs/protocol.md,
  section 10, rule 2), in every implementation. A root that an admin phone hands the group
  to counts only when no root that may count removes that phone, so a removal by a new root
  holds whichever phone's record made that root known. Where two admin phones hand the
  group to roots that would remove each other's phone, neither root counts and both phones
  are removed. More cases in `testdata/interop/go-removed-admins.json`, which Go checks in
  every order, and the differential corpus gives every record set in other orders too.
- A connection through the hub's tunnel that closes right after it opens no longer stops
  the relay or a hub: the tunnel keeps each connection's addresses from when it was set up,
  on a computer and in the phones' tunnel, and drops one that is gone before it is taken.
- A copy of files may hold the other device names of Windows (`COM0`, `LPT0`, `COM` or `LPT`
  with a superscript digit, `CONIN$`, `CONOUT$`, and these with spaces before the dot): a
  computer writes them with `_` after the name's base, and every program gives its own
  names that form before it sends them. The names Windows reserves are compared alike on
  every member (docs/protocol.md, section 4; `testdata/interop/media-names.json`).
- The lite member's updater asks the next update server when the first one's files are
  out of date, as the full member's does, and stops only at a signature that fails or at
  files older than ones it has seen.
- The open relay and the forwarder count what one IPv6 provider (a /32) holds, as they count
  a wide network: registrations (1024), credential versions (4096), records (16 MiB),
  setups and requests being read, and the setups and record checks paid by the second; the
  forwarder forgets the records of groups that are away from the provider that holds the
  most (docs/relay-budget.md). An IPv4 /16 is its own provider.
- The memory a received JPEG takes on a Windows member is counted as image/jpeg uses it: a
  progressive JPEG's coefficients for every block, the black plane of a four-component one
  and the image an unusual layout or CMYK is converted to, from the frame header before any
  pixel is read, so the 384 MiB bound holds for every JPEG.
- The Kotlin kit reads P-256 keys (in server credentials, release keys and certificates)
  exactly as the other implementations do; `strict-files.json` has vectors for it.
- The forwarder counts only the groups that are away against the 32 MiB it keeps of their
  authority records, and past it forgets from the wide network that holds the most of them
  (docs/relay-budget.md), so the records of a group that is away outlast the groups of other
  networks.
- Release files are read alike by every program that checks them. Go read a file entry
  without `size` as 0; Go, the lite member and `get.sh` took a key whose `use` is empty as a
  release key; the lite member took a key with a compressed point; the Swift kit took a
  channel, a name or a hash with a line break after it. All of these are refused now, and a
  server credential's key with a compressed point too. `get.sh` and `get.ps1` refuse a body
  with a member name in upper case, a `null`, a field written twice or no `time_ms`, as the
  programs do, and `get.sh` no longer takes a status key whose name holds a brace for a
  release key; `get.ps1` compares names and hashes in their case. `release-sign drill
  -fault` makes such files for the installers' tests.
- Server credentials and release files are read in the strict form of signed bodies, as
  records and commands are, in Go, the lite member and both phone kits: a credential before
  its signature is checked. A release file without `time_ms` or another field its table does
  not call optional is refused everywhere; Go and the Android kit read a missing `time_ms` as
  0, and the Android kit took a `time_ms` of any type in `release.json`.
- The lite member and both phone apps check a hub command's order as Go does: a forwarder with an
  address and a key or an address at least, at most 8 addresses and 256 clients, each client
  a device ID once with keys of 32 bytes.
- On Windows the service makes the admin socket's directory before the control socket's, and
  makes it again at each start unless the system, the administrators or the service owns it,
  so no other user can own the directory of the admin socket.
- On Linux a remote paste to the desktop, and a quick action, go only to a user with an
  active graphical session (X11 or Wayland), no longer to one signed in over SSH alone or to a
  user's service manager; tmux still takes a user with any session. The same on the lite
  member.
- After a long outage two members find each other again within seconds both ways: the
  one that lost the other earlier sent its quick browse queries while it was off the
  network and could wait minutes for the next one. A member now announces itself once when
  it finds a member it did not have.
- A pre-release tag (`vX.Y.Z-rc.N`) gets its notes from CHANGELOG's *Unreleased*; it
  failed at the end of the release for want of a section of its own.
- The forwarder bounds what it remembers of the groups that registered with records and are
  gone: 32 MiB in all, the group kept least recently forgotten first and the records of a
  group that is registered now never. It refuses a registration whose authority records
  come to more than 256 KiB, rather than keep part of them; a group that registers again no
  longer costs time in proportion to the square of its records. Hubs see the refusal as an
  ordinary one; nothing else on the wire changes.
- The forwarder keeps what it remembers of a group's credentials until the newest one has
  expired, instead of forgetting the oldest group when its table fills: a period tag new to
  the table is refused when the table, or 256 entries of one network, are full, and the
  table is written to its state file a moment after a change (and when the forwarder
  stops), no longer under the lock of every registration. State files from earlier versions
  are read as before.
- A relay counts the requests being read in its tunnels by group and by the address and
  network the devices registered from, besides by device, waits 5 s instead of 15 s for a
  request line, and charges the registrations an address and a network start by the
  second. An open relay verifies a group's records once and keeps the verified set, keeps
  at most 256 KiB of records for one group and 128 MiB in all, and refuses a registration
  past those rather than keep part of its records. Devices see the new refusals as
  ordinary ones; nothing on the wire changes.
- Every member refuses a command signed at a negative `time_ms`, as it already refused
  such release files; the iPhone app no longer stops on one.
- The phone apps keep the peer's cancels only of the parts they queue or serve, as the
  service does.
- The lite member gives the TLS handshake on its ports 10 s in all, not 10 s for each read.
- A relay that refuses a registration is left as it was: it keeps nothing of the refused
  device's group, period or records, and keeps a period's key and versions while a group's
  devices change under a newer members' credential.
- The open relay and the forwarder keep one budget (docs/relay-budget.md, `internal/budget`):
  what each source starts and holds is charged to its address, its network (/24, /64) and its
  wide network (/16, /48), each with a cap, and what is full refuses the new. Registrations
  are bounded at 256 from one wide network, setups being set up at 128, requests read in a
  relay's tunnels at 64; a forwarder keeps at most 1024 credential versions from one wide
  network, and both servers at most 1 MiB of authority records from one network and 4 MiB
  from one wide network. A client over VLESS reaches only its own group's hub, and a
  client's next handshake from an address that has a session is checked against its group
  first; neither spends the budget for handshakes to unknown groups. The forwarder keeps
  every signer's copy of a record its hub sends, as a group's records do, and a refused
  registration no longer drops the group's earlier one. Hubs and devices see the new
  refusals as ordinary ones; nothing on the wire changes.
- A root record that an admin phone signs counts only while no known root's own key, and no
  other admin phone that is not removed itself, has revoked that admin phone, so a removed
  admin phone hands the group to nobody, whichever root or admin removed it. Known roots
  are found in rounds, and a removal found in one stays, so the result does not depend on
  the order of the records (docs/protocol.md, section 10, rule 2). The same on computers,
  the lite member and both phones, checked against `testdata/interop/go-removed-admins.json`.
- Every member reads a group's records alike in all implementations: a body signed by more
  than one signer is kept under each signer, so what a device makes of the records no longer
  depends on whose copy came first, and the records digest of the hello covers each record's
  signer too (docs/protocol.md, section 10). Until every member of a group runs this
  version, members of both kinds send each other their records at each connection. The lite
  member refuses a body whose `kind` or `proof` is not a string, and the phone kits a body
  over 8 KiB, as the Go member already did.
- A channel or status file may raise its `seq` at most 65 536 on a fresh device or under a
  newer `keys.json` too, as it already could over a `seq` taken, and a signed release file
  with a negative `time_ms` is refused, so a file's lifetime is always measured right. On
  computers, the lite member and both phones; files the project signs are unaffected.
- The control sockets take at most 64 open connections from one user and close one that
  sends no request within 30 seconds, and read a request's payload as it arrives, on computers
  and the lite member.
- The lite member dials at most 64 members found by browsing and remembers at most 64 found
  at home; its tunnel's local port takes only its own user's connections, 32 at most, and it
  refuses a hub offer with a key of zeros or a port 0, as Go does.
- The lite member's tmux helper keeps its log private (0600) and bounded at 1 MiB, and names
  its lock as the Go helper does, so that the two never run for one tmux server.
- On Windows the service moves aside whatever another user put in the place of the admin
  socket's directory, a junction or a file included, instead of removing it, makes the
  directory with its narrow access list from the start, and checks and narrows it through one
  handle. A folder or file in the place of the control socket is moved aside too, so it no
  longer keeps the service from starting.
- The Windows installer moves aside a data folder in ProgramData that is a link or that
  neither the administrators nor the system owns, instead of resetting what is inside it.
- A paste typed on a Bluetooth keyboard or a Roku after its answer stops once remote paste is
  turned off or the sender's command no longer holds, and each takes one text at a time.
- A computer whose member key is in a TPM opens a credential only from the group's root and
  one at a time, so other members cannot keep its TPM busy.
- An EK certificate counts only in the form of TCG's EK profile: no CA, a key for decrypting,
  the EK purpose when it names purposes and the TPM's maker in its alternative name.
- The tray app on Linux runs only a `cbb` that root owns and no one else may change, never
  one found on `PATH`, and on Windows finds Program Files from the system, not from the
  environment. When neither place holds such a `cbb`, it runs nothing as root and says to
  install it again or to use `sudo cbb` in a terminal.
- `CBB_ROOTLESS` set to anything but `1` no longer hides a rootless install from the Go
  commands, and a linked `~/.local` or `~/.local/bin` is resolved as the lite member does.
- `cbb update` takes a release name from the channel file, and a version asked for, only when
  it is a version, before it builds an address from it, on computers and the lite member. The
  lite member's downloads stop after 30 minutes and write no more than their limit to the
  disk with wget and uclient-fetch too, and curl takes the address as it is.
- A hub tells the group's other hubs of a client it admits at once, not only when it starts
  or stops serving, so a client that met only that hub reaches another one once it is off.
- `get.sh` and `get.ps1` install a release only when its `release.json` is one for the
  channel they follow, as `cbb update` already checked, and the Android app's own update
  keeps the highest version it has seen, so its channel never goes back below it.
- The website's `/preview` takes a key of 16 to 128 letters, digits, `-` and `_` only, sets
  no cookie for any other, and answers at most a few requests a minute from one address.
  The site's nginx configuration parses again, and CI's `website` job checks it with
  `nginx -t` in nginx's image (`.github/nginx-check.sh`).
- The lite member keeps a full member's own quick actions when it saves the shared
  `actions.json` and offers only its presets, and counts KDE's lock screen as locked, as
  computers do.
- Both phones answer a command to turn remote paste or quick actions off as done when they
  have none to turn off, and refuse a quick action or a paste they cannot take with the
  right reason, not one about the hub.
- `docs/protocol.md` says which operations the lite member's control socket leaves out, and
  that it gives a desktop watcher no grant for the uinput helper; `docs/design.md` no longer
  lists the Nano ESP32 as a remote paste target, and the limits per sender are named as
  such.
- Both phones admit a joining computer as computers do: its name must be printable (no
  format, private-use or invisible characters), it must send one certificate, and its key
  must be a P-256 key.
- Both phones send their records in messages of about 1 MiB, as computers do, so a large
  set no longer fails to reach a member that is behind.
- The iPhone checks the protocol a TLS handshake agreed on and turns session tickets and
  resumption off, as the other members do.
- Both phones dial at most 64 members found on the network at once, and take a hub's offer
  only with keys that are not all zeros and endpoints with a port, as computers do.
- The iPhone compares the paths of a copied folder byte for byte, so names in NFC and NFD
  are two files, as on the other members; `strict.json` has these manifests now.
- A phone that is the hub shares a client it admits with the group's other hubs at once, as
  a computer does.
- The phone kits run CPace's low-order vectors, as Go and the lite member do.
- Every frame of the member protocol holds only integers written as in signed bodies, members
  a reader does not know included: a frame with `-0`, a fraction or an exponent is no message on
  computers, the lite member and both phones alike, where some took `-0` for 0 before.
- A session counts as at the screen for remote paste and quick actions only on a seat or when
  logind says it is not remote, on computers and the lite member.
- The lock check names logind's own session (`auto`) when `XDG_SESSION_ID` is not set.
- The tray app on Windows doubles every kind of single quote in what it hands PowerShell.
- The lite member takes the key store `rootless` in device records, as the others do.
- A relay goes by a device's whole certificate chain against the group's records, as members
  do: it refuses and drops a device whose admin was removed, unless the removal keeps it.
- A command whose signer's device the receiver's records do not show may not name in `by` a
  device they do show, and the limits on pastes and actions and the logs then count its
  signing key, with the log entry marked unverified. The same on computers, the lite member
  and both phones.
- A command's `by` must be a device ID and, when the receiver's records show which device
  holds the signing key, that device; the limits on pastes and actions from one device and
  the logs then count the device that signed. The same on computers, the lite member and
  both phones. A member from before still takes a command whose `by` names another device;
  no current sender writes one.
- The release workflow run by hand from `main` builds the OpenWrt feed: it named the
  package's version after the branch, which apk refuses.
- A forwarder keeps the handshake budgets of clients that come over VLESS apart for each
  group's VLESS user ID, which its side of VLESS now tells it, so the clients of one group no
  longer use up those of the other groups. Its tables of sources and networks drop the entry
  used least recently when full, instead of refusing new clients. Clients and hubs need no
  change.
- Every member reads a record, a command and a media manifest with a number written `-0`
  alike: all refuse it, as they refuse a fraction or an exponent, where before Go and the
  Android kit took it for 0 and the lite member refused it. The phone kits also refuse such
  numbers in the other messages they read, as the lite member does. A member from before still takes `-0` in a
  body that a current member refuses; no current signer writes one.
- Checking an Android key attestation (Go, the iPhone app's kit and the Android kit) now
  requires every certificate that signs another one in the chain to be a CA that may sign
  certificates, with a path length that fits, and takes the Remote Key Provisioning mark only
  from such a certificate. Real Keystore chains are unchanged; a chain in which a key's own
  leaf certificate signs another certificate now proves nothing. A root running an older
  version keeps accepting such chains until it is updated.
- A command's result is shown with its reason cut to 256 bytes and its control characters
  made spaces, on computers and both phones, so it always shows as plain text.
- A content chunk whose length field is 2^31 or more is refused on the 32-bit builds
  (Raspberry Pi 2 and 3, Pi Zero, mipsle routers, 386) as it already was on 64-bit ones,
  instead of ending the program.
- A received PNG or JPEG is decoded on a Windows member only when it takes at most 384 MiB
  decoded and as the clipboard's bitmap together, which holds a 48-megapixel photo, counted
  from its header (and a PNG's transparency) before any pixel is read; it was 2^28 pixels,
  which a small file could fill with gigabytes. A PNG is also turned into
  the clipboard's bitmap by copying rows, not pixel by pixel. A bitmap on the Windows
  clipboard with a header of 41 to 55 bytes and color masks is refused instead of ending
  the agent.
- The lite member writes its state files through a temporary file with a random name that
  must not exist yet, and removes it when the write fails; `attest-status` gives up on
  Google's list after 30 s instead of waiting for it without end.
- A copied file's name made fit for every system no longer comes out one byte over the
  255-byte limit when it is that long, Windows reserves its base and it ends in a dot; a
  valid name of 255 bytes stays as it is. The same on computers and both phones.
- An admin's command for a device it is not connected to, such as a remote paste, now goes
  only through the group's hubs (the root and the admins), not through every member, on
  computers and both phone apps.
- A device that restarts no longer carries out again a command it took just before the
  restart: computers, phones and the lite member refuse a command signed before they
  started, and the reason asks the sender to send it again.
- A pairing window or an invitation on an admin failed every joiner with "wrong code" once
  the admin's certificates changed while it was open, as when the root sends a new admin
  its admin CA again right after making it an admin; the window now presents the
  certificate it opened with.
- Removing an admin, or taking the group over from a lost root, no longer cuts off the
  devices whose certificates it had only renewed: the revocation keeps every listed device,
  not just those it admitted, on computers, phones and the lite member alike. A member no
  longer takes a renewed certificate from a removed admin or an old root.
- Taking the group over from a lost root no longer cuts off the devices that an admin
  removed earlier had admitted: their certificates hold through that admin's CA, which the
  takeover now keeps under the old root, on computers and phones alike.
- An admin computer made by one root takes the group over from the next root correctly:
  after a takeover the new root gives every other admin computer a new admin CA for the
  same key and records it under itself. Before, the second takeover split the group's roots
  and the records of the root in between, such as a new name, stopped counting. `cbb
  takeover` refuses on an admin that has not met the current root since.
- A member that was off or cut off while an admin took the group over follows the new root
  when it meets only that root afterwards: the new root presents the member certificate it
  had before the takeover, which the member still trusts, until that certificate is due for
  renewal. Before, such a member could not verify the new root and stayed apart.
- Members find each other again soon after one was off the network for a couple of minutes
  without a change to its interfaces, as when a firewall dropped its packets: the member that
  lost another asks for the service again from 1 s, doubling, and no longer lists the lost
  member's PTR record as a known answer, which kept it from answering. Before, they could stay
  apart for up to an hour. The bench's random walk (G40) found it.
- An admin computer that the lost root had frozen, and the new root unfroze, gets its admin
  CA from the new root and can take the group over in turn: an admin CA that comes before
  the records that make it valid is kept and taken once they are in. Before, it was dropped,
  and `cbb takeover` on that admin refused. `cbb status` on a frozen admin says it is
  frozen, not removed.
- `cbb status` on an admin computer, and on a device an admin admitted, no longer says the
  device was removed from the group: it checked the device's certificate without the admin
  CA that issued it.
- `cbb invite` stopped with Ctrl+C deletes its invitation file, as it says it does; it was
  left on the disk. `cbb pair -invite` given up with Ctrl+C takes back its leave to reach
  the hub's addresses.
- A device whose third wrong attempt closes an invitation's window hears so at once; it
  waited minutes, because the hub dropped its guest tunnel before the answer passed.
- A second device using an invitation that was used hears that its pairing window is
  closed, not "tls: internal error".
- The installers and `cbb update` keep a `CBB_INTERFACES` line set by hand in
  `cbb.env` (Linux, macOS, FreeBSD) or in the service's registry environment
  (Windows); before, the next install or update dropped it, and the service then answered
  on every interface again.
- The forwarder's drop-in for VLESS on port 443 also sets `PrivateUsers=no`: inside the
  unit's own user namespace the capability did not cover the host's network, so the bind
  was refused (docs/admin/self-hosting.md).
- A computer that comes back after its hub moved on to its key for the new period reaches
  the hub at once: it tries the hub's old key and the next one together instead of waiting
  10 seconds for the old key's handshake first, and keeps that link when the hub's new offer
  names the key it already uses, instead of starting it again at once, which the hub refused
  as too soon after the last handshake and cost another 5 seconds. The hub starts its tunnel
  with the new key before its state names it.
- A computer away from home reaches its hub over a slow way, such as VLESS on a busy
  machine: a try goes on while the hub keeps answering, for up to a minute, and ends after
  10 seconds without a word from it, instead of being dropped and started over with a new
  handshake that took as long again.
- An image or file fetched again after a fetch that gave up no longer gives up itself on a
  slow link: the pieces the peer still sends for the first fetch now count as the peer
  sending, so only a peer that sends nothing for 15 seconds ends a fetch.
- The Android app's dependencies take Guava 33.7.2, which fixes GHSA-xxph-c9ww-hj94 in the
  33.3.1 that CameraX and Media3 bring in.
- `cbb revoke`, `takeover`, `freeze` and `unfreeze` with `-h` print their usage
  instead of asking the service about a device named `-h`.
- The TV remote's errors name `cbb remote add`, the command that adds a TV, instead of
  `cbb tv add`, which does not exist.
- A device that registers with its relay again, after the group's credentials changed, no
  longer stays off the relay for up to 25 seconds: a dial or an answer it was waiting on
  ends with the old registration instead of at its timeout, and the device says in its log
  that it registers again.
- `cbb status` says when this device's certificate has ended, or ends within 30 days with no
  admin to renew it; before, a member whose certificate ended while no admin was on was
  refused by the group with no word why. When the certificate has ended by this device's
  clock, it names that date too, in case the clock is wrong.
- A root computer that an admin took the group over from while it was away could not undo
  the takeover, as docs/design.md says it does: the others refused its connections, so its
  removal of that admin reached no one, and it gave up its root key when it heard of the
  takeover. Full members now exchange records, and nothing else, with such an old root; it
  keeps its root key, `cbb status` there names the admin that took over, and
  `cbb revoke` of that admin, before or after it heard, undoes the takeover
  (docs/protocol.md, section 10). Going back to the group's first root no longer crashes
  the service.
- `cbb pair` on a new computer, with two pairing windows open on the network, could try the
  code on whichever window answered first, a wrong code there that counts toward closing it,
  when the other answered a moment later. It now listens two more seconds after finding one
  window and, with two, asks for the address that `cbb pair` showed.
- `cbb paste-receive on -enter` and `on -console`, as the usage and the refusals say, stopped
  with the usage on a full member: the flags were taken only before `on`. Both orders work
  now.
- A device whose clock was more than 7 days ahead, and then set right, had its copies
  refused by the group until real time caught up with the clock it had: its saved clock
  mark kept it ahead. At the next start of the service, a full or lite member now drops
  such a mark and goes by its clock.
- After `cbb takeover` the new root could not admit a computer: the joiner refused the
  member certificate it still had from its admin CA. The new root now issues its own
  certificate from the new root at once. A pairing that fails a certificate check shows
  the check's own words only with `CBB_DEBUG=1`.
- `cbb revoke` names the device it refuses to remove, and `cbb pair -code` asks for the
  code only on a terminal.
- With the service stopped, `cbb` said "not running" followed by the system's error
  (`dial unix …: connect: no such file or directory`) in a release build. It now says how
  to start the service, and shows the system's error under it only with `CBB_DEBUG=1`.
- A fetch of an image or a file could wait for ever when the peer dropped its ranges, as
  after it answered that it did not hold the part yet: a fetch that gets nothing for 15
  seconds now gives up and asks again, a fetch that ends cancels the ranges still asked
  for, and a chunk that comes after its fetch ended no longer blocks the connection.
- A phone's fetch of an image or a file no longer waits for ever on a device that stopped
  sending: after 15 seconds without any of the part it gives up, and on "missing" or a stall
  it cancels what it asked for, as computers now do.
- The iPhone's member key and its certificate are readable while the phone is locked, once
  it was unlocked after starting, so that sync works in the background; the root and admin
  keys still sign only while it is unlocked, after Face ID. Keys made before keep the old
  setting.
- `cbb status` away from home could show a peer at the relay by its pseudonym instead of
  its device, when the credential that names it came after the relay reported it online:
  the names are now mapped each time the status is asked for.

## [0.5.0] - 2026-10-26

### Added

- `cbb global relay default` meets the group at the project's open relay on `cbb.tools:8765`,
  whose address and key cbb knows.
- The bench's `phone` suite: the Android app on an emulator in a group with members of the
  fleet, driven by instrumented tests (`apps/android/app/src/androidTest`) through a helper
  that runs cbb on the members: the phone makes its own group, admits computers, syncs both
  ways, pastes on a computer, runs a quick action, notifies of the group's events, sends from
  the tile and the widget, shares files, takes a computer's secret, syncs through a
  computer hub's tunnel and is the hub itself at a forwarder. CI's new `Android app on an emulator` job runs it.
- An open blind relay: `cbb relay -open` serves every group that registers, as the project's
  relay at `cbb.tools` will, within limits that keep groups nobody vouches for from filling
  it: 4096 groups, 16 registrations from one address and 64 from one network, and 1 MiB a
  second of copying for each group. It forgets a group once its last device leaves.
- The blind relay on the phones, Android and the iPhone: under **Blind relay** in Settings,
  the relay's address and key, as `cbb relay` prints them. The app first says what the relay
  learns and asks; then the phone meets the group's devices there while it syncs, dialing
  and answering through `mobile/cbbtun`. A call reaches the phone's member listener only
  when the device's certificate names the device the relay announced for that connection,
  so the relay cannot pose as another member.
- The phone as the group's hub while its app is open, on Android and the iPhone: on from the
  start in a group made on the phone, and a switch in Settings on a root or admin phone. At
  home the other phones, TVs and lite members connect to it; it takes them and publishes
  itself (`r=phone`) only on the home networks it remembers. With a forwarder set in
  Settings (its address and key, as `cbb forward` prints them) it registers there by its
  member key, and devices away from home reach it. On Android it may keep running in the
  foreground service. The computers and the lite member do not dial a phone that publishes
  itself, since it dials them.
- Remote invitations from a phone that is the hub: Settings makes one for an hour while the
  hub is registered with its forwarder, shares its file, and asks whether to admit the
  device that uses it, by its fingerprint, which `cbb pair -invite` shows too
  (docs/protocol.md, section 12).
- Moving the hub to an admin computer: `cbb global move DEVICE` on a computer that is the
  hub, and "Move the hub to a computer" in Settings on a phone that is the hub, which
  suggests a computer that is always on and makes it an admin first if it is not one. The
  old hub hands over its clients' keys in a signed command and passes the new hub's offer to
  its connected clients, so devices far away follow without coming home; the old hub then
  becomes a client. An admin phone that takes the group over from a lost root phone that was
  the hub becomes the hub (docs/protocol.md, section 11).
- Several hubs: the root and every admin with a hub set up are the group's hubs, in an order
  every device takes from the records (phones first, then the root, then by device ID).
  Each device keeps every hub's offer and, away from home, uses the first that answers,
  trying the ones above again every 5 minutes. Each device offers its own preshared key, and
  the hubs share their clients and pass each other's offers on, so any hub can serve any
  device. A computer that is a hub serves only while no hub above it answers and is that
  hub's client otherwise; a phone that is the hub does not yet give way (docs/protocol.md,
  section 11, "Several hubs"). In `cbb`, the lite member and both phone apps.
- A client away from home tries a phone hub at least every 5 s, since it is there only while
  its app is open; a computer hub is still tried up to every 30 s. In `cbb`, the lite member
  and both phone apps.
- Docker: an image of the full service for a NAS or a home server, built from scratch with
  only `cbb` in it, for amd64, arm64 and armv7; it runs as its own user without
  capabilities, on a read-only root file system, with its state in one volume. Compose files
  run it as an always-on member at home or as a forwarder or relay on a server
  (packaging/docker). Each release publishes it as `ghcr.io/hunterewok/cbb` with a
  build provenance attestation and gives its digest in the release notes.
- Sync modes on the computers: `cbb mode own|shared|receive|send` sets what moves between a
  computer's clipboard and the group. A computer that makes or joins a group from now on
  keeps its own clipboard (own): its copies stay on it and the group's do not come, while
  `cbb copy` and the phones still send to the group and `cbb paste` prints the group's
  text. Computers that joined before keep sharing. `cbb status` shows the mode, and each
  computer's hello reports it for the devices list.
- An admin sets the sync mode of another computer with `cbb mode -on DEVICE MODE`: a
  command signed by the admin's key, which the computer checks against the group's records,
  takes once and only within 30 s (docs/protocol.md, section 15). The phone kits read the
  mode in the hellos and send such commands.
- The apps show each connected computer's sync mode. The Mac app and the tray app set this
  computer's mode in Settings and, on an admin, another computer's from its details; an
  admin iPhone or Android phone sets a computer's mode from its page, after Face ID or the
  fingerprint, and says if the computer refused.
- Sync modes on the phones and the lite member. Each phone sets its own mode on its page in
  the devices list, and an admin phone sets any connected device's; Android's foreground
  service writes the group's copies to the clipboard only in a mode that receives, and its
  accessibility service sends copies by itself only in one that sends. The iPhone, in a mode
  that receives, now writes a group copy from the last 45 s to the pasteboard while the app
  is open; this includes phones that joined before, which share. The lite member keeps its
  mode in the file `mode` (`sudo cbb mode own|shared|receive|send`), starts in own when it
  joins, and `cbb paste` there prints the group's text in a mode that does not receive.
  Phones and the lite member take an admin's `mode` command, checked as the computers check
  it, and refuse `hub` commands. The interop vectors gain `go-commands.json`.
- The phone's side of the phone as the hub, not yet in the apps: `mobile/cbbtun`
  runs the group's hub in the app's process (`StartHub`), leads the clients' connections to
  the kit's member listener and registers with the forwarder (`Register`). A phone hub
  registers with its member key, without Face ID, when the group's records make that key
  the root's or an admin's; the forwarder now takes such a registration
  (docs/protocol.md, section 13). Both phone kits listen for member connections
  (`MemberListener`) and, as the hub, admit a client by the tunnel key its hello offers and
  answer with the offer (`PhoneHub`).
- The hardware bench takes a member in a container (`os = "docker"` in its inventory),
  reached by `docker exec` on its host. It joins as an ordinary member and never makes the
  group, whose CA keys stay off a container; `full` checks that it runs locked down as
  `compose.home.yaml` sets it, and that a crash, a restart and a new container from the
  same volume keep its group, its mode and its sync.
  `tools/bench/setup-docker.sh` prepares the container's host and starts a container of the
  build under test.

### Changed

- On a Linux desktop that starts `graphical-session.target` (GNOME, KDE Plasma) the desktop
  agent runs as the user unit `cbb-agent.service`, which the installer starts
  again in each running session after an update: the clipboard links again without logging
  out and in. Other desktops keep the autostart entry, and a lock keeps it to one agent a
  session.
- A member in the Docker image holds none of the group's keys: `cbb new`, `cbb upgrade` and
  `cbb takeover` refuse there, and it offers no admin key, so the root cannot make it an
  admin and it cannot be the hub, since its keys would be in a file in the volume. The
  refusal says how to allow it anyway: `CBB_KEYS_IN_FILE=yes` in the container's
  environment.
- The home compose file names its container `cbb`, so `docker exec -it
  cbb cbb pair` works as the documentation says.

- `cbb global relay` first says what a relay learns (which devices are online and from
  where, which talk, when and how much) and asks you to type yes, or takes `-yes`; the
  service takes a relay only with that consent. Where sync away from home is off, it turns
  it on as well, after the same warning about keys in files as `cbb global on`. The design
  no longer keeps the relay to self-hosting only.
- The lite member's release archives are named like the full member's, and `get.sh --lite`
  takes those names.
- What people read calls the project CBB: the installers' and `cbb`'s messages,
  the Windows service, its firewall rules and its entry in Settings, Apps (an update renames
  the service), the systemd units' and the desktop entry's descriptions, the iPhone profile
  and the release notes. Commands, paths and the service's and the group's names stay as
  they were.
- The documentation for users is rewritten in plain words, under `docs/guide` and
  `docs/reference`: the quick start begins with the phone app as the group's root and then
  suggests making an always-on computer an admin and the hub; "How it works" draws every
  way the devices connect (at home, through the hub, through a forwarder, a blind relay,
  networks that block VPNs), in SVG pictures of one style with a light and a dark theme,
  drawn by `tools/diagrams`; new pages cover installing, sync away from home, AmneziaWG and
  VLESS, the devices, ports and files, and running one's own forwarder or relay. Text for
  readers says CBB; commands, paths and packages keep their names.

### Fixed

- `cbb pair -invite` was always refused: it sent the join, which changes the group, on the
  regular control socket instead of the admin socket, so joining by invitation from away
  did not work at all.
- `cbb status` lists each device's sync mode (`MODE`: both, send or receive).
- The lite member's `cbb join -code` returns only once its service has the group, so a
  command right after it no longer finds the device in no group.
- The Linux and macOS installers wait up to ten seconds for the service to answer before
  their final `cbb status`, which no longer says the service is not running on a clean
  install.
- The Linux `uninstall.sh` stops the desktop agents running in users' sessions too.
- After `cbb pair -invite` the service keeps the invitation's addresses until it knows the
  group's servers; it lost them at once, and could then reach neither the hub nor the
  forwarder. `cbb global on` really waits for the hub's addresses now: it asked again on a
  connection the service had already answered.
- `cbb global off` asks first on a device that reaches its hub only through the tunnel
  (`-yes` for scripts): its new keys reach the hub only on the home network, so it syncs
  again only once it is at home. `cbb global` says so while it waits for the hub.
- A hub that gives way to a hub above it, as an admin computer does when the root is the
  hub again after the hub moved to the admin, first passes the higher hub's offer on to its
  clients and waits for those far from home to leave; they knew only its own offer, and were
  cut off. `cbb global` on a hub that stands by says it is the higher hub's client, not that
  it is the hub with a forwarder it does not run.
- On a Mac, a `cbb` built without cgo, which has no pasteboard, says so in `cbb version` and
  `cbb status`, and the installer refuses it; its agent only exited, over and over.
- The lite member says that a user outside the `cbb` group must join it, not
  that the service may not be running; its unit keeps the service's memory out of swap
  (`MemorySwapMax=0`), as the full member's does.
- Moving the hub could leave a device far from home without a hub: the old hub stopped its
  tunnel two seconds after it queued the new hub's offer, whether or not the offer had gone
  out. It now says goodbye after the offer on each connection through its tunnel, waits up
  to ten seconds for those connections to end, and only then stops the tunnel.
- A member that got a takeover's root record before the records that make its signer an
  admin kept trusting the old root until it restarted; it now checks the roots after every
  record that can change them. A member admitted by an admin computer no longer logs that
  it was removed from the group when records arrive.
- Security: a forwarder keeps a group's authority records after the group's registration
  ends, and writes the roots, removals and freezes among them (never a device's name) to
  `groups` next to its key (`cbb forward -records`), so an admin the group removed can no
  longer register as its hub with the records from before while the group's own hub is
  away or after the forwarder restarted.
- Privacy: the authority records a hub shows its forwarder, and a device its relay, no
  longer carry the records of devices the root admitted directly, with their names and
  systems; only the root's own device and the devices it made admins (their demotions
  included) are named.
- Security: the lite member on Linux takes crypto-bigint 0.7.6 and ctutils 0.4.5, whose
  arithmetic and comparisons no longer branch on secrets on some compilers and CPUs
  (RUSTSEC-2026-0387, RUSTSEC-2026-0385); the Nano ESP32 firmware had them already. CI now
  checks the lite member's crates, the Android apps' libraries and the tray app's Go module
  against the OSV advisories on every change.
- Android: a certificate with a length field near 2 GiB no longer slips past the DER
  reader's bounds check and throws an unexpected error instead of being refused. Both phone
  kits now test their certificate checks with thousands of randomly damaged certificates.
- iPhone kit: a key whose algorithm identifiers are damaged is refused, as Go and the
  Android kit refuse it; swift-crypto on Linux read the key's point without checking them.

## [0.4.1] - 2026-10-25

### Fixed

- Releases carry `winget-manifest.zip`: the release workflow writes it before it
  publishes the release, since an immutable release takes no files afterwards (0.4.0 went
  out without it).
- The release notes name the Wear OS app's APK, `cbb-wear-X.Y.Z.apk`, in the
  install steps and the file table.

## [0.4.0] - 2026-10-25

### Added

- Wear OS: an app that shows the group's devices and their live dots, the latest events and
  the switch for sync away from home, through the paired Android phone (the Wearable Data
  Layer of Google Play services); each release carries its signed APK.
- Linux and Windows: a tray app over the cbb service (Wails), the twin of the Mac app: the
  devices as tiles, a list or orbits, a device's details, send and fetch, sync away from
  home, and the group's changes after the administrator's password (pkexec, UAC).
- Mac: an app (SwiftUI) over the cbb service, a window and a menu bar item in the Glass
  design: the devices as tiles, a list or orbits, a device's details beside them, send and
  fetch, sync away from home, and renaming, removing, freezing and making admins after the
  administrator's password.
- Android: notifications of the group's events, as on the iPhone, each with a switch in
  Settings; the background service hears of them at once.
- Android: the Glass design of the iPhone app: ten colours and a Dark, Light or System theme
  (Material You stays a choice), one page with every device as tiles or a list, a device's
  own page with its type, system and version, CBB version, MAC address and
  role, and on tablets and foldables the orbits with the details beside them. The app's
  name on the home screen is CBB.
- iPhone: notifications of the group's events (a device joined or was removed, became an
  admin, was frozen or unfrozen, the group was taken over, the hub does not answer away from
  home), each with a switch in Settings.
- Apple Watch: an app that shows the group's devices and their live dots, the latest events
  and the switch for sync away from home, through the paired iPhone.
- iPad: the app runs on the iPad as a phone of the group. Its Home shows the devices on orbits
  around it (or as tiles or a list), with a device's details in a pane beside them; the
  same layout serves the inner screen of a foldable iPhone, whose strip at the right edge
  takes the toolbar in landscape.
- iPhone: a Live Activity in the Dynamic Island while a device is added and while the phone
  syncs away from home, and the result of a sync for a moment; it never shows what was
  copied.
- A member's hello says what its device is (docs/protocol.md, section 4, "Device"): its form
  (laptop, desktop, phone, tablet, board, console, server and others), its system's version,
  its own version and, on computers and boards, the MAC address of its network card. The
  iPhone app shows them on a device's page and picks its icon by the form; `cbb devices`'s
  socket answer carries them too.
- The Android and iPhone apps keep the home network addresses from the QR code of each
  computer they add, and dial a computer there while mDNS does not find it, so a member in
  another subnet (an IoT VLAN, for example) syncs with the phone too.
- winget: each release writes the manifest of `HunterEwok.cbb`, and `cbb install`
  installs the service from the copy that winget unpacked. The release signs the Windows
  programs with Authenticode when its secrets hold a certificate.
- ZX Spectrum Next: `.cbb text -s` and `.cbb copy -s` send a secret, through the lite
  member's `cbb next copy -secret`.
- iPhone: Share → CBB sends a text or a link to the computers at once (a share
  extension), and a Control Center control and a home-screen widget "Sync clipboard".
  Android: the home-screen widget "Send clipboard".
- Rename a device: `cbb rename NAME NEW-NAME` on an admin computer, and Rename in the Devices
  list of an admin phone (both apps). An admin signs a new device record with the name.
- Both apps: seven taps on the version in Settings show the switch "Show error details",
  without `adb` or Xcode.
- `cbb status` warns when members at home could not connect to this computer and sync only
  because it dials them back: a firewall here drops the member port.
- `cbb global hub` at the hub's own address lists the firewall rule for its UDP port and asks
  before it opens it (ufw, firewalld, Windows Firewall; the commands for the others);
  `-firewall yes` opens it without asking, `-firewall no` prints the commands. The port
  closes again when the device stops being a hub reached at its own address.
- `--home-cgnat on` for the installers (`-HomeCgnat on` on Windows, `CBB_HOME_CGNAT=1`)
  counts 100.64.0.0/10 as the home network for a home network on the carrier-grade NAT
  range: in the service, the firewall rules, the systemd unit's address limit and the
  Windows outbound rule. By default that range stays outside the home network.

- The Mac installer takes `--port N` like the Linux one, kept in
  `/etc/cbb/cbb.env`, and `get.sh` passes it on a Mac too.
- `CBB_ERROR_DETAILS=1` for the Linux and macOS installers, uninstallers and `get.sh`: they
  show every command as it runs. Without it a failure says it failed, with its exit status.
- [docs/parity.md](docs/parity.md): what each computer, phone and lite device can do, the
  gaps between devices of one class and the plan to close them.
- Sync away from home on the lite member: `cbb global on` (with the warning about keys in
  files) offers its tunnel key to the group's hub at home and keeps the hub's offer; away from
  home, or on another subnet, it reaches the hub through the group's WireGuard tunnel, with
  GotaTun's WireGuard and smoltcp's TCP in `cbb`, no TUN device and no root. Plain WireGuard
  only: a hub that hides its tunnel (`-obfuscate`, `-vless`) keeps a lite member at home.
- VLESS with REALITY for networks that block WireGuard and AmneziaWG alike: `cbb forward
  -vless-site www.example.com` also takes VLESS on TCP 443, borrowing that site's TLS, and
  `cbb global hub -forwarder ... -vless` has the hub's clients reach the forwarder only that
  way, inside what looks like HTTPS to the site. The group's WireGuard and member TLS go
  inside it unchanged. Xray-core runs in `cbb` and in the phones' tunnel (`mobile/cbbtun`),
  so both apps take the way over VLESS from the hub's offer too.
- `cbb upgrade`, once on a Linux or Windows member of a group made before this version,
  gives the group a root, that member: the old CA keys are revoked and the other members
  delete their copies when they hear of it, so every device but the root can then be
  removed by a record. No device pairs again; the iPhone CA is replaced, so iPhones that
  use the shortcut pair again. `cbb status` marks the computers that may still hold the old
  keys until they connect.
- `cbb takeover NAME` on an admin computer takes the group over from its lost root
  computer, as an admin phone does in a phone's group: the admin becomes the root, the
  lost root is removed, every other device stays, and the iPhone CA is replaced, so iPhones
  that use the shortcut pair again. After admitting a device, `cbb pair` on a root without
  another admin suggests making one.
- Obfuscation for networks that block WireGuard: `cbb global hub -obfuscate` makes the group's
  tunnel speak AmneziaWG, with junk packets before each handshake, random padding, random
  message types and encrypted headers, so nothing on the wire looks like WireGuard. The hub
  makes the group's settings and gives them to its clients with its offer at home and in
  remote invitations; both phone apps use them too. An obfuscated hub can use a forwarder:
  it gives the forwarder the group's settings when it registers. Not yet on the lite member.
- Sync away from home in the iPhone app, as in the Android app: a switch in Settings, the
  key and the hub's offer in the keychain (this device only), and the same in-process
  tunnel while the app runs. Building the app now needs Go for `Cbbtun.xcframework`.
- Sync away from home in the Android app: a switch in Settings makes the phone's WireGuard
  key, offers it to the group's hub on the next connection at home, and keeps the hub's
  answer. While the hub is not found on the home network, the phone reaches it through the
  tunnel in the app's own process, with the same member TLS as at home, trying the hub's
  addresses in turn; without the tunnel there is no connection. Off by default; turning it
  off forgets the key. Building the app now needs Go for the tunnel.
- The first firmware for the Arduino Nano ESP32 (`esp32/`, Rust on the ESP32-S3): a
  console on its USB port sets the Wi-Fi network up, the board joins it and takes an
  address by DHCP, joins a group by the phone (`join` prints the link to paste into the
  app, and the phone pairs with the board over TLS 1.3 as with the lite member's `cbb join`), and keeps
  its settings and identity in flash in two slots, so a power cut while saving keeps the
  last good copy (`cbb_core::store`); its `selftest` makes keys and
  certificates with the chip's true random number generator and runs a TLS 1.3 handshake
  of the protocol core on the chip. CI types on the console and runs the self-test in
  Espressif's QEMU. Syncing comes next; not yet run on a real board.
- The Nano ESP32's network code on Linux: the pairing moved to the crate `embassy/`,
  which the firmware and the program `esp32-on-linux` share; `esp32-on-linux` runs it on
  embassy-net over a TAP interface instead of the chip's Wi-Fi, and CI's
  `TestEmbassyJoiner` has a Go member admit it by the phone, as the board joins.
- A forwarder for hubs that the computers cannot reach directly, for example behind
  carrier-grade NAT: `cbb forward` runs it on a server with a public address, and
  `cbb global hub -forwarder ADDRESS:PORT -forwarder-key KEY` registers the hub there with its
  member certificate and its WireGuard key. It holds no keys, passes each encrypted packet
  only to its own group's hub, routes by WireGuard's `mac1` so nothing on the wire tells
  groups apart, limits each group, and writes nothing about the groups, not even to its
  log. `cbb global` on the hub shows the registration.
- A blind relay for a group without a computer to be its hub: `cbb relay -group TAG` runs it
  on a server you run, and `cbb global relay ADDRESS:PORT -key KEY` on each computer meets the
  group's other computers there away from home. It holds none of the group's keys: each
  computer registers with its member certificate and gets its own WireGuard tunnel to the
  relay, which joins two computers' member connections end to end, so it sees who talks
  and when but cannot read the clipboard or pose as a device. It serves only the groups it
  is given and writes nothing about them. `cbb global` shows the link.
- `.cbb`, a dot command for the ZX Spectrum Next (`apps/zxnext`, C for z88dk): with
  the lite member on the Next's own Raspberry Pi it pastes the group's text to the screen or a
  file, sends a file or words, and joins by drawing the QR code for the phone app. Not yet
  run on a real Next.
- iPhone: a new look, "Glass", in ten colours (Terminal, Midnight, Amber, Ocean, Teal,
  Coral, Rose, Lime, Graphite, Ruby), each dark and light. Home shows every device of the
  group as tiles or a list with its icon, system and live dot; a device opens its own page
  with a summary and its actions. The earlier theme carries over.

### Changed

- With `cbb global on`, a computer's service no longer reaches the whole internet: only the
  home network and its group's own hub, forwarder and relay. The program refuses everything
  else on every system, a client's WireGuard socket sends only to its hub, and on Linux and
  Windows the systemd drop-in and the outbound Windows Firewall rule list exactly those
  addresses. `cbb global hub` and `cbb global relay` now run with `sudo` or as administrator
  on those systems, and the new `cbb global allow` follows the hub's addresses when they
  change; `cbb global` and `cbb status` say when it is needed. A hub reached at its own
  address answers its clients anywhere on its UDP port only (on Linux by the program alone).
- The installers no longer open firewall ports without asking. They find the firewall
  (ufw, firewalld, nftables or iptables on Linux, the macOS application firewall, Windows
  Firewall), list each rule cbb needs with its protocol, port, source and
  purpose, and ask `Add these rules now? [y/N]`. Yes adds them and keeps them current on
  every update; No, the default and the answer when there is no terminal, adds none and
  prints the exact commands. The answer is kept for updates. `--express` (`-Express`,
  `CBB_FIREWALL=express`) adds them without asking and reports what it added;
  `--no-firewall` now also works on a Mac and prints the commands too.
- The lite member and the ESP32 firmware use x25519-dalek 3 (on curve25519-dalek 5) and
  base64 0.23. Dependabot updates the firmware's lock file in the same pull request as the
  lite member's, so the firmware's locked build keeps passing.
- The lite member's stand-in for ring (`ring-shim/`) uses chacha20poly1305 0.11, the
  version its TLS uses. smoltcp stays at 0.13, the version embassy-net 0.9 builds on: two
  copies of smoltcp share the `managed` crate's features and do not build together, so
  Dependabot leaves its minor versions alone until embassy-net moves.
- The lite member dials no address outside the home network: `-peer` names a member at
  home, and away from home the device reaches the group only through the tunnel.
- The lite member's command is `cbb`, as on a full member, with the same paths, user and
  service (`/usr/local/bin/cbb`, `/var/lib/cbb`, `cbb.service`);
  `cbb version` says which member a device runs, and the commands of a full member answer
  that this is the lite member. Its archive (`cbb-lite-linux-*`) carries the same Linux
  `install.sh` and `uninstall.sh` as a full member's, and `get.sh --lite` installs it.
  The installer moves an install from before the rename to the new names, keeping the
  device in its group, and refuses to put one kind of member over the other.
- `cbb away` is now `cbb global`, with the same subcommands (`on`, `off`, `hub`, `relay`):
  it turns on sync over the internet, beyond the home network.
- A computer that creates a group is now its root, as a phone is in its own group: only it
  and the admins it makes hold CA keys, and the computers that join get only their
  certificates, the Mac, Linux and Windows alike. `cbb admin NAME` on the root makes a
  connected computer an admin, which then admits and removes devices and serves the iPhone
  shortcut with the group's iPhone CA. Any device but the root is removed with
  `cbb revoke` and the group stays; removing an admin replaces the iPhone CA, so the
  iPhones that use the shortcut pair again. A Mac can create a group and be an admin.
  Groups made before keep working as they were until `cbb upgrade`.
- `cbb new` creates a group on a computer, and `cbb pair` does the rest by the device's
  state: in no group it joins one (it shows a QR code for the phone and also takes a
  typed code, `cbb pair -code` reads one from standard input), in a group it admits a
  device. `cbb join` is gone, and `cbb pair` no longer creates a group by itself.
- One `get.sh` installs on Linux and on a Mac: it picks the archive for the system and the
  architecture, checks it against `SHA256SUMS` and runs that system's `install.sh`. On a
  Mac, `install.sh` keeps `uninstall.sh` in `/usr/local/share/cbb`, as on Linux,
  so every platform has the same three: get, install and uninstall.
- `cbb desktop` is gone: `cbb agent` links the clipboard on every desktop, the Mac's, the
  Windows one and a Linux desktop's (Wayland or X11), and the Linux autostart entry runs it.
- The tunnel for sync away from home now runs on amneziawg-go, the AmneziaWG fork of
  wireguard-go, in `cbb` and in the phones' tunnel. Until a group switches obfuscation on
  it speaks plain WireGuard, the same on the wire as before.
- A hub's hellos to its forwarder are masked, so that they look like random bytes of a
  random length; a forwarder and a hub of this version are needed together.

### Fixed

- Security: a new device trusts only the roots that the group's records lead to. The Welcome
  carries the records of that path, and every member (Go, both phone kits, the lite member)
  refuses a certificate whose chain no root on the path signed, so an admin can no longer
  slip a root of its own into a device it admits and keep access after the group's root
  removes it. The roots a member trusts follow the records by content, not by count.
- Security: an admin can no longer fill the record set to block its own removal. A record
  signed under a root that can never be known (one a computer's admin names in a phone's
  group) is dropped, every signer (admin CAs and roots' own keys alike) is limited to 1024
  records, signatures are checked before the limits, and a full set still takes 1024 more
  records from the own key of a root on the path.
- Security: a device can no longer join twice under one device ID and leave a second key
  behind that removing it misses. The admitting member refuses an ID that the records or a
  connected member already have (new pairing error `taken`), the devices list shows a device
  while any of its keys stands, `cbb revoke`, `cbb takeover` and the apps' Remove revoke
  every key of the device, and a peer counts as the root only with the root's own key.
- Security: the lite member takes a tunnel offer only from the group's root or an admin, by
  its records and the key of its certificate, rather than from any member whose hello says
  `full`. It keeps the first hub until sync away from home is turned off and on again, and
  ignores an offer that does not decode instead of dropping the hub. The phone apps check
  the hub's key the same way.
- Security: the phone apps check each computer's certificate chain against the group's
  records when it connects, and close the connection as soon as new records remove it. A
  removed device is now dropped by its key, not only because its ID left the list.
- Security: a member refuses an event more than 7 days ahead of its clock (Go, the lite
  member and both phone kits), so a device with a wrong date or a removed member can no
  longer hold the group's clocks at the year 9999 and keep every later copy from winning. A
  clock that reads before 2026 refuses nothing, for boards that have not set their time.
- Security: an mDNS announcement of the hub on a foreign network no longer turns off sync
  away from home (Go, the lite member and both apps). A member found by discovery counts as
  on this network for 30 s; after that only a connection to it keeps the tunnel and the
  relay closed.
- Security: the iPhone shortcut's pairing page no longer shows the profile's fingerprint,
  which comes over plain HTTP and could be changed on the way; it sends the user to the
  terminal of `cbb pair -phone`, which now spells out where to compare it.
- Security: a device on the home network can no longer hold a pairing window busy. The
  joiner's first message must come within 10 s (a slow board computes its CPace message
  first), and after 5 attempts from one address that ended before they counted, the window
  answers it `busy`.
- Security (Android): other apps can no longer fetch the group's latest copy by opening the
  app's send activity. The tile, the widget and the notification open one that is not
  exported; Share, the selection menu and "cbb send" open another that asks first unless the
  home screen or the system opened it. "Always allow" now holds for one app only ("Always
  for this app"), and Settings lists those apps; the old switch for every app is gone.
- Security (Android): a secret is cleared from the clipboard after its minute while the
  app is in the background too, unless the app learned of a change since.
- Security: `get.sh` and `get.ps1` check the archive's build provenance attestation with
  `gh attestation verify` when the GitHub CLI is there and signed in, since `SHA256SUMS`
  comes from the same release; `CBB_ATTESTATION=require` refuses to install without it.
- Security: a computer publishes itself by mDNS and takes connections on the member port only
  on networks where it met its group (created or joined it, opened a pairing window, or
  connected to a member there), told by their addresses and the gateway's link-layer
  address. In a café or a hotel it only looks for the members, so its host label and group
  tag no longer follow a laptop around. `cbb status` says where it keeps quiet, and
  `sudo cbb network` takes the current network as known, as at home after a new router. An
  updated computer takes the networks it is on at the update as known.
- Security: only the group's root or an admin can register the group on a forwarder. The hub
  signs the registration with its root or admin CA key, and sends the group's authority
  records with it. The forwarder and the relay keep those records in memory and refuse a hub
  or device that the records remove or freeze, so a removed device can no longer push the
  real hub out or hold a relay slot.
- Security: a forwarder takes at most 16 registrations from one address and 64 from one
  network (/24 or /64), and gives each network a sixteenth of the budget for checking
  handshakes against the groups, so a few hosts can no longer fill it or use up the budget.
- Security: membership in the `cbb` group gives the clipboard only. The service
  takes what changes the group (`new`, `pair`, `invite`, `revoke`, `rename`, `admin`,
  `takeover`, `upgrade`, `freeze`, `unfreeze`, the holder setting, `global` on, off and hub)
  only on a new admin socket next to the control socket, which only root reaches (on Windows
  administrators): run those commands with `sudo`, or from a terminal opened as
  administrator. The lite member does the same for `cbb global on|off`.
- Security: tmux's paste key no longer types control characters, a second line or a secret
  into the terminal. It runs the new `cbb paste -terminal` (full and lite member), which drops
  the control characters of C0 but tab and line feed, DEL and those of C1, keeps only the
  first line unless `-lines`, leaves out the last line feed, and refuses a secret unless
  `-secret`.
- An update without a terminal over an installation from before the firewall question no
  longer removes the firewall rules it had added: rules that are there without a kept answer
  count as an earlier Yes (Linux, macOS, Windows), and with no terminal and no answer nothing
  is added or removed. `cbb global` returns only once a service it restarted answers again.
- An update no longer leaves an earlier version's limit in place: the Linux drop-in that let a
  member with `cbb global on` reach every address, or a Windows outbound rule written for
  other servers. The installers run `cbb global allow` once the service answers, and
  `cbb status` names such a limit instead of "the home network only". `cbb global on` says
  when the group's servers are not known yet and `sudo cbb global allow` is needed once
  they are. A second `cbb pair` says how to close the window that is still open.
- The phones' one button no longer puts the computers' older text over a clipboard it could
  not read (paste not allowed, or not text): it leaves the clipboard as it is and says so,
  with the details in debug builds.
- The phones' one button waits up to 5 seconds for a computer to connect before it says none
  is: back from the background, the dropped connections take a moment to come back.
- A used remote invitation no longer reaches the hub: its guest tunnel goes as soon as the new
  device's member connection through it ends after the hub answered its tunnel key (at most
  2 minutes after the admission, as before), and the hub refuses a second pairing through it.
- On Linux the service's memory, which holds secrets, never goes to swap (`MemorySwapMax=0`).
- When a device away from home gets no answer through the tunnel, `cbb global` says that the hub
  or the forwarder on the way may be down, not only the hub.
- Security: on Android, a text from Share or the selection menu is sent only after the user
  allows it, with "Allow" or "Always allow"; any app can hand over a text, so without a
  question an app could send whatever it liked to the computers. Settings turns the question
  back on.

- Security: on a Mac with Homebrew, the service, which holds the group's keys, no longer runs
  the binary under Homebrew's prefix, which the user and their programs may replace.
  `install.sh --in-place` copies it to `/Library/Application Support/cbb/bin`,
  where only root can change it; the agent and `cbb` in PATH still run Homebrew's. Running
  `install.sh` again after `brew upgrade` refreshes the copy, as before.

- Security: any admin, a computer included, can freeze another admin computer, as one that
  was stolen: `cbb freeze <name>`. From then on nothing the frozen admin signs counts beyond
  what it did before, its connections are refused, and it is no admin until the root or an
  admin phone unfreezes it ("Unfreeze" in Devices, `cbb unfreeze` on a root computer) or
  removes it. Nobody freezes the root or an admin phone. Every member (Go, the phone apps,
  the lite member) follows the new `freeze` and `thaw` records; docs/design.md, "Who may
  remove an admin", says why freezing was chosen.

- Security: an admin computer, whose admin key sits in a file, can remove ordinary devices
  but no longer the root or another admin, and cannot hand a phone's group to a new root;
  only the root and admin phones can. `cbb takeover` from a lost root computer still works,
  but counts only while the old root's own records leave that admin standing: a root that
  is still in use undoes it by removing the admin, and a frozen admin does not take over. Nothing an admin signs after it was removed counts,
  and each admin signs at most 1024 records. Every member (Go, the phone apps, the lite
  member) enforces this from the records alone (docs/protocol.md, section 10).

- Security: the iPhone shortcut's token only syncs. `POST /admit` and the shortcut
  "cbb: add a computer" are gone, so a copied token can no longer add a computer
  (which on Linux got the group's keys); computers join through the phone apps or
  `cbb pair`. `cbb pair -phone -new-token` revokes every shortcut's token and pairs the
  iPhone with a new one.

- Security: only the group's root or an admin can be the hub for sync away from home. A
  member, phone or computer, ignores tunnel offers from any other device, and once it keeps
  a hub's offer it ignores other hubs until sync away from home is turned off and on again,
  so a member cannot point the others' tunnels at itself.

- Security: the lite member makes its control socket in a private directory and narrows it there
  before moving it into place, so nobody can connect in the moment before its mode is set,
  whatever the umask. Dependabot also watches the lite member's crates and the Android
  app's Gradle dependencies.

- Security: handshakes to unknown groups cost the forwarder at most a fixed number of group
  checks a second (`Limits.ScanRate`), whatever their source addresses, so a flood of forged
  handshakes cannot hold up the other groups.

- Security: a member's certificate is checked against the issuer that actually signed it.
  Before, the revocation check and the admin check looked at the second certificate a peer
  presented, so extra certificates in a chain could get a removed admin's devices back in
  and make an ordinary member count as an admin. Fixed in Go, the phone kits and the lite
  member; the member protocol now passes on only the chain the handshake verified.

- A hub on a host without IPv6 could listen on a random UDP port instead of its own and
  then hear no client: wireguard-go's socket reported port 0 there, and the device's next
  rebind, which its own "up" event can cause while it starts, took any free port.

- A data race in the tunnel's WireGuard timers when a peer stops, as when a hub closes: a
  timer that fired at that moment cleared its state outside its lock. cbb now
  builds with a copy of amneziawg-go that clears it under the lock
  (`internal/third_party/amneziawg-go`).
- Sync away from home works on Linux: the service's unit lets it reach only the home network,
  so a hub could not register with its forwarder and a computer away from home could not reach
  its hub. `sudo cbb global on` (and `sudo cbb pair -invite`) now add a systemd drop-in that lets
  the service reach the internet, and `sudo cbb global off` removes it; until then `cbb global`
  says what is missing.
- Every computer keeps the service on the home network until sync away from home is on: the
  service refuses its own connections outside the home network (`internal/netguard`), as the
  member port already refused connections from there. On Windows the installer adds an
  outbound block rule of Windows Firewall for the service (`cbb-home-only`) as
  well, which `cbb global on` and `cbb pair -invite`, run as administrator, lift, and `cbb global
  off` puts back, as `sudo` does on Linux. A Mac gets the system's own limit with the Mac
  app's Network Extension later.
- `cbb global hub -forwarder` and `cbb global relay` take a server's name as well as its address.
- A device whose group file is damaged says so: the service keeps running without its group,
  `cbb status` and every other command explain what is wrong and how to recover (with the
  underlying error in a debug build or with `CBB_DEBUG=1`), and nothing writes over the file.
  Before, the service only restarted every few seconds and `cbb status` said it was not running.
- The service's log no longer says `<nil>` for a member connection that closed in order.
- A removed device learns that it was removed: the member that revokes it sends it the
  revocation before it closes the connection, and `cbb status` on the removed device says so.
  Until now the device never got the record and still showed its group's devices.
- The desktop connectors (the Mac's and Windows's agent, `cbb desktop` on Linux) take the
  first texts soon after the device joins a group. While the service turned them down for
  being in no group, they waited up to 30 seconds between tries, and the texts that came
  meanwhile reached the clipboard late; now they ask again every 2 seconds, and log it once.
- Installing again on Windows no longer fails now and then with "cbbw.exe is being used by
  another process": the installer waits for the old agent to exit, and tries the copy again
  while an agent the last install started is still starting.
- Installing again on a Mac, as after `brew upgrade`, no longer fails now and then with
  "Bootstrap failed: 5: Input/output error": the installer waits for launchd to let the
  old service go before starting it.
- Stopping a tunnel for sync away from home while a packet comes in no longer races in
  WireGuard's network stack, which could crash the service: the peers stop first.

## [0.3.0] - 2026-10-24

### Changed

- The Mac is a full member like the Linux and Windows computers (docs/design.md): it
  no longer publishes `r=mac`, and of two computers the one with the lower device ID dials;
  when it has not connected for 30 seconds, the other dials too, and of two connections the
  one the lower ID dialed stays. `cbb-lite` dials the Macs as it dials every computer. A Mac
  still does not admit devices.
- Which computer holds `cbb.local`: one without a battery comes first and a
  laptop only when no other is on, then the lowest device ID; the computers publish their
  priority in the TXT key `h`. `cbb holder auto|first|fallback|never` changes the guess, and
  `cbb status` says how this computer takes part.
- `cbb away hub` and the quick start say that the hub need not stay on: while it is off,
  nothing syncs away from home, and at home the devices sync without it.
- A device's system is separate from its role (docs/design.md): device records and
  hellos carry `os` (`linux`, `windows`, `macos`, `ios`, `android`, `none`), and the roles
  are `full`, `phone`, `lite` and `shortcut`. A Windows PC now shows as Windows, not Linux;
  an admin re-signs the record of a full member whose hello names another system. Records
  with the old roles `linux` and `mac` read as `full`, `iphone` as `shortcut`. Not
  compatible with 0.3 members: update every device of a group together.
- `cbb devices` is folded into `cbb status`, which shows this device's system and role and
  then the group's devices with their systems, roles and admins; `cbb-lite devices` the same.
  The apps' Devices screens show each device's system.
- A computer that joins at an address (`cbb join -code ADDRESS`, as through an SSH
  forward or a VPN of your own) now connects to the member that admitted it at that
  address and syncs at once, and so meets the hub to sync away from home, where before it
  synced only once it was on the home network.

- A Mac now takes connections on the member port and publishes itself on mDNS with
  `r=mac`, so phones, other Macs and lite members reach it with no Linux member on; it
  still dials the Linux and lite members itself, so a firewall that blocks incoming
  connections never cuts it off from them. `install.sh` lists the service in the macOS
  application firewall (`CBB_FIREWALL=no` leaves the firewall alone) and `uninstall.sh`
  takes it away. Linux members and `cbb-lite` no longer dial a Mac; update `cbb-lite`
  together with the Macs.

- The lite member's TLS is in its protocol core and needs no operating system, the first
  step to a lite member on the ESP32: rustls without the standard library, with a small
  crypto provider of RustCrypto code (TLS 1.3, ChaCha20-Poly1305 or AES-128-GCM, X25519,
  ECDSA P-256) in place of ring, a TLS session that does no I/O, and the pairing's TLS
  exporter derived from the connection's key log. `cbb-lite` on Linux uses it, so it no
  longer builds C code, and CI builds the core for the ESP32-C6 and the ESP32-S3.

- An event sent from a phone has `via` `phone` (the app, iPhone or Android, or the iPhone
  shortcut), where it had `iphone`; members still take `iphone`. The control socket takes
  and reports `phone` too. Names that belong to the shortcut, for an iPhone without the
  app, keep the word: the iPhone CA, the `iphone` token role, `to_iphone` and `from_iphone`.

- **The command is now `cbb`.** Everything is renamed: the
  repository, the binary (`/usr/local/bin/cbb`), the service (`cbb.service`, on
  macOS `tools.cbb`), the user and group, the directories, the
  environment variables (`CBB_PORT` and the others), and the protocol's names
  (`_cbb._tcp`, `cbb.local`, the ALPN protocols, the QR code
  scheme, the signature labels). It does not reach 0.2.0: the installers remove the earlier install,
  with its keys, its user and its firewall rules, and each device pairs again.

- Members accept a group CA with path length 1, the root that the phone app creates for its
  group, so that it can certify admin phones later (docs/protocol.md, sections 9 and 10).
- The phone app logs every error it shows, and a debug build (or the `ShowErrorDetails`
  default) puts the error itself under the message, to find out what failed.
- In the iOS simulator the app keeps its root and admin keys in the keychain, since the
  simulator cannot make a Secure Enclave key that needs Face ID.
- `cbb join` names the app's "Connect a new device" and prints the QR code's text
  as well, to paste into the app on a phone without a camera.
- The Linux installer opens cbb's ports from the home network on every run, not only
  from `get.sh`, so an update fixes a firewall turned on after the first install: in ufw as
  before, and now in firewalld too (a `cbb` service and rules for the home network);
  under a bare nftables or iptables setup that drops input it prints the commands.
  `CBB_FIREWALL=no` leaves the firewall alone. `cbb join` names the firewall
  when the phone cannot connect.
- cbb needs one TCP port, 8764: a listening `cbb join` waits on it (the
  computer is in no group yet), and the iPhone shortcut's HTTPS and the profile moved there
  from 8765 and 8766; the member port tells the connections apart by their first bytes.
  Installed shortcuts stop working: run `cbb pair -phone` and add the new one from
  its page.
- The Linux installer keeps track of the firewall rules it adds and removes them before
  adding new ones, so a changed port leaves nothing open; it never touches other rules.
- The phone app's Start screen says what to do in plain words: "Connect a new device" (a
  computer or another phone) and "I already use cbb on another phone". Its buttons
  and cards use Liquid Glass from iOS 26, with materials before.

### Added

- `cbb-lite next paste|copy|join` for the ZX Spectrum Next: on the Next's own Raspberry Pi,
  `cbb-lite` answers the Next's `.cbb` dot command over the internal UART in frames its
  Z80 reads (CR lines, the Spectrum character set, length and CRC-32, a QR code as hex
  rows for the phone to scan); see member/README.md.
- Releases carry the lite member: `cbb-lite-linux-amd64.tar.gz`, `-arm64` and `-armv6`,
  static builds, each with the systemd unit and the licenses of the crates it is built from
  (`THIRD_PARTY_NOTICES`).

- Sync away from home for computers, off by default. `cbb away on` turns it on after a
  warning that the device keeps its keys in files; `cbb away hub address:port` makes an
  always-on computer the group's hub, which takes the others through the group's own
  WireGuard tunnel, in user space inside `cbb`, with member TLS inside it. A member uses the
  tunnel only when the hub is not on its network; `cbb away` and `cbb status` show the
  state and what went wrong (with the underlying error in a development build or with
  `CBB_DEBUG=1`); `cbb away off` forgets the keys.

- The first part of remote invitations: a pairing window can take an invitation's 128-bit
  secret in place of the six-digit code, live up to a day, and ask its admin to confirm the
  device (name, system, key fingerprint) before it admits it; an invited device never gets
  the CA keys.

- Remote invitations for computers: `cbb invite` on the group's hub writes an invitation
  file (`.cbbinvite`, valid for an hour, at most a day, for one device) and asks you to
  confirm the device that uses it; `cbb join -invite FILE` joins from any network through a
  one-time guest key that reaches only the hub's pairing, then syncs through the hub with
  its own tunnel key. The hub's peers now change without resetting the sessions of the
  clients that stay.

- Homebrew, on macOS and Linux (x86-64, ARM64):
  `brew install hunterewok/tap/cbb`. The formula installs the
  release archive as it is, so it needs no Apple signing, and the release workflow updates
  the tap after each release (`packaging/homebrew/formula.sh`, docs/maintaining.md). On a
  Mac, `install.sh --in-place` runs the service and the agent from Homebrew's binary, so a
  `brew upgrade` followed by the same command updates them.

- `packaging/macos/uninstall.sh` removes cbb from a Mac, keeping its keys unless
  `--purge`.

- **Windows 10 (1809 or later) and 11, x86-64 and ARM64.** The service runs as a Windows
  service under its own virtual account and listens like a Linux member; the agent
  (`cbbw.exe agent`, started with every sign-in) links the clipboard, skips and writes the
  marks that password managers and the clipboard history use, and turns CR LF into LF.
  `get.ps1` installs a release (`irm .../get.ps1 | iex` as administrator), `install.ps1`
  takes `-Port N` and `-NoFirewall` and allows TCP 8764 and mDNS from the local network in
  Windows Firewall, and Settings, Apps, Uninstall (`uninstall.ps1`, `-Purge` for the keys)
  removes it with exactly those rules. The installers name the step that failed and the
  system's message; `-Details` or `CBB_ERROR_DETAILS=1` adds the full error. The service
  logs to `ProgramData\cbb\logs`, the agent to
  `LocalAppData\cbb\agent.log`.
- **The lite member, `cbb-lite`, in Rust** (`lite/`): a small member for weak Linux devices
  (a Raspberry Pi, a router) that joins a phone group by QR code (or a computer group with
  the code from `cbb pair`) and never holds CA keys. It dials the computers, and publishes
  itself in mDNS (TXT `r=lite`) and listens on the member port, so that a phone syncs with it
  directly, with no computer on; Linux members leave it to dial them. `copy`, `paste`,
  `status`, `devices` and `watch` work as in `cbb`. Its errors
  show their details with `-debug` or `CBB_DEBUG=1`, and in a debug build. CI builds it for 64-bit
  Raspberry Pis and, statically, for the ARMv6 Pi Zero W. Its protocol core, `core/`,
  needs no operating system (no_std, RustCrypto), for a lite member on the ESP32 later.
- A joiner can say it is a lite member (`"role":"lite"` in its pairing Info): Go members
  send it no CA keys and list it with role `lite`.
- The Android app is started in `apps/android`: a Gradle build with the protocol core in
  Kotlin (`kit`, no Android dependencies) and a Compose app, built and tested in CI. The kit
  has CPace over X25519 (tested with the vectors of RFC 7748 and the CPace draft), the group's
  certificates, the member and pairing messages, the join QR code and the signed records; it
  reads the Go and Swift vectors in `testdata/interop`, and Go checks the records it signs.
  It also has the sync engine, the member node, pairing in both directions and the phone's
  group (making admins, renewals, removal, the takeover); Go checks its renewals, admin CAs
  and `root` records. An Android phone joins with `os` `android` and an admin phone admits it
  as a phone, and both kits record a lite member (`"role":"lite"` in its Info) with role `lite`.
  TLS 1.3 comes from Conscrypt (bundled in the app), with ALPN and the exporter: in CI, Go
  pairs with the Kotlin kit over plain TCP and over TLS, and syncs with it as a member.
  The app keeps its keys in the Android Keystore (StrongBox where the phone has it): the
  member key signs TLS in the background, and the root and admin keys sign only for five
  minutes after the fingerprint, the face or the screen lock.
  It finds the computers with NsdManager and keeps a connection to each (the kit's
  `MemberDialer`), and reads QR codes with CameraX and ZXing, without Google Play services.
  Its screens follow the iPhone app's: Start with the one-time "This phone is ready" note,
  joining another phone's group by showing a QR code, Home with the Send-or-fetch button and
  the computers' live dots, Devices (remove, make a computer an admin, take the group over
  from a lost root phone), Add a device (the camera or pasted text) and Settings; the four
  themes of `apps/design/tokens.json` (`tools/tokens` now writes Kotlin too) and Material
  You, in English and Russian. The app asks for the local network permission Android 17
  needs.
  While there is a group a foreground service keeps the connections, and what a computer
  copies lands on the phone's clipboard by itself. The phone's copies go with one tap: the
  Quick Settings tile "Send clipboard", the notification's Send button, Share and the
  selection menu, and a "cbb send" launcher entry for Quick Tap or a back-tap app; or with
  none, with the accessibility service "Send my copies by themselves", which notices a copy
  and takes the input focus for a moment to read the clipboard (Settings explains it and
  opens the system's page).
  The app has its icon, and a release carries `cbb-X.Y.Z.apk`, signed with the
  project's release key (docs/apps.md, "Releasing the Android app").

- A new app icon, a clipboard with a key: light, and dark in the system's dark mode
  (iOS 18 and later).
- The phone app's "Sync clipboard" action, in Shortcuts and Spotlight without setting
  anything up: Back Tap or the Action button sends or fetches by the Home button's rule
  without opening the app, and says what it did.
- `install.sh --port N` (and `get.sh --port N`) moves the member port from 8764; it is kept
  in `/etc/cbb/cbb.env` as `CBB_PORT` for later updates, and the
  installer says to allow it in other firewalls. The phone app needs no setting.
- `uninstall.sh`, installed to `/usr/local/share/cbb`, removes cbb and the
  firewall rules its installer added; `--purge` also deletes the device's keys.
- The phone app's language can be chosen in the app (System, English, Russian), in Settings
  and, when the system's language has no translation, on the Start screen; Settings, with
  the theme, opens from the Start screen too.
- At the first launch the phone app makes its own key and says once that the phone is
  ready and that the next step is to connect a device.
- Groundwork for a second admin phone: members accept a member certificate issued by an
  admin CA under the phone's root, keep that CA with their identity, send it in member
  handshakes and take it from a pairing Welcome; the phone app makes admin CAs, verifies
  such chains and reads and signs records through an admin CA (docs/protocol.md, section 10).
- The phone app asks for Face ID (or the passcode) before it signs with the group's key in
  the Secure Enclave, once per action: adding a computer, removing a device, renewing its
  own certificate. It renews the computers' certificates only while that check lasts.
- The phone app's icon, drawn by `tools/icon` from the design tokens.
- The phone kit lets a second phone join a phone group: it listens and shows a join QR code,
  an admin phone scans it, and the root makes the new phone an admin with an admin CA for
  the admin key it sent. Admin phones admit and renew through their admin CA, and removing
  an admin phone keeps the devices it admitted (docs/protocol.md, sections 6 and 10).
- The phone app joins another phone's group: "Join another phone's group" on the Start
  screen shows a QR code, the other phone scans it with +, and the new phone becomes an
  admin. The Devices screen marks the admin phones and lets only admins remove devices.
- Members accept `root` records, which hand a phone group to a new root when the root phone
  is lost: they trust the new root next to the earlier ones, keep it with their identity,
  take renewals from it and refuse anything the old root's key signs after the handover
  (docs/protocol.md, section 10).
- Any admin phone renews the certificates of the group's devices, also those another admin
  admitted, as after that admin was removed: the `cert` message carries the admin CA that
  issued the new certificate, and members take it as their new issuer (docs/protocol.md,
  section 10).
- The phone app removes a lost phone that made the group: on an admin phone, Remove on that
  phone takes the group over with a new key in the Secure Enclave, and the computers and the
  other phones follow it.
- A computer can be an admin of a phone group: it keeps an admin key and offers it to the
  root phone, which can certify it as an admin CA. An admin computer admits computers with
  `cbb pair`, removes devices with `cbb revoke` and renews certificates from
  its admin CA; it never removes the root phone (docs/protocol.md, section 10, "A computer
  as admin").
- The phone app makes a computer an admin: on the root phone, "Make it an admin" on a
  computer's row in Devices asks for Face ID, sends the computer its admin CA and lists it
  as an admin; a computer that missed it gets it when it connects again.

### Fixed

- The release archives now carry `THIRD_PARTY_NOTICES`, the licenses of the Go modules,
  the copied CPace code and Go itself that `cbb` is built from, as their licenses require.
- A `cbb away` request still running while the service stops no longer starts the hub or
  the tunnel again after the stop.
- `cbb-lite version` and its status show the release's version, taken from the tag; it
  said 0.1.0 whatever the release.
- Adding a device in the phone app no longer hangs when the computer does not answer: a
  connection gives up after 5 s and its TLS handshake after 10 s, the pairing after 30 s,
  IPv4 addresses come first, leaving the sheet cancels it, and the message names the
  computer's firewall as a likely cause.
- The phone app could not sign its TLS handshake with its own key (PRIVATE_KEY_OPERATION_FAILED):
  the keychain kept the key's public half under the same label, and the identity paired
  the certificate with it. Only the private key is stored now, and stale public keys are
  removed. When every address of a device fails, the app reports the most telling failure,
  such as a failed handshake, rather than the last timeout.

## [0.2.0] - 2026-10-21

### Added

- A quick start, [docs/guide/quickstart.md](docs/guide/quickstart.md): install with one command, make
  the group, add the iPhone and the other computers.
- The devices list: `cbb devices` shows every device of the group with its role, an
  admin mark and when this member last saw it; `cbb revoke <name or ID>` removes a
  Mac, a phone or an iPhone's shortcut from the group. Members keep signed device and
  revocation records, give them to each other, and refuse removed devices at once; a removed
  iPhone's token stops working. A Linux member records the devices it admits, and the
  members of an existing group when it meets them. Removing a Linux member is not supported
  yet. See section 10 of [docs/protocol.md](docs/protocol.md).

### Fixed

- `cbb pair` and the installers told the new computer to run `cbb join`, which
  now shows a QR code for the phone; for the code they show, it is `cbb join -code`.

## [0.1.1] - 2026-10-21

The first release. The tag v0.1.0 was made, but its release build failed on the macOS
archives, so it has no release.

### Added

- Repository scaffolding: license (AGPL-3.0-only), security policy, contributing rules,
  code of conduct, issue forms and repository settings.
- Design document: [docs/design.md](docs/design.md).
- The `cbb` command: `service` runs the service; `pair` and `join` admit a computer to
  the group with a six-digit code; `copy` and `paste` use the group's clipboard; `status`
  shows the group and the connected members.
- The service: the group's certificates, pairing, mDNS discovery (publishing on Linux,
  browsing on a Mac), member connections and the sync engine, and a local control socket.
- The connector package, which links a desktop clipboard to the service.
- Linux desktops: `cbb desktop` links the session's clipboard, through Wayland
  data-control or X11 (XWayland on GNOME), started by an XDG autostart entry.
- Linux packaging: a hardened systemd unit, the service user, a tmux configuration, an
  optional tmux start on the text console, and `packaging/linux/install.sh`.
- macOS: `cbb agent` links the pasteboard (secrets stay on the Mac and carry the
  concealed marker); the service runs as a LaunchDaemon and the agent as a LaunchAgent,
  installed by `packaging/macos/install.sh`.
- iPhone: `cbb pair -phone` on the member that holds `cbb.local` serves the
  profile with the iPhone CA and a pairing page that issues the shortcut's token; the
  shortcut's `/sync` sends the iPhone's text to the group or brings a recent copy back.
  `pair -phone` shows a QR code of a page that walks through the steps; the shortcut,
  generated from the code and signed on a Mac, asks for the six-digit code on its first run
  and keeps its token.
- The phone as the main device: `cbb pair -phone` on a Linux machine in no group
  creates the group, and `cbb join` listens and shows a QR code (a `cbb://join`
  URL with its code, addresses and certificate fingerprint) that the shortcut "cbb:
  add a computer" scans; the Linux member then dials the computer, so no announcement and
  no multicast are needed, and a device that does not know the code learns nothing from a
  try. `cbb join -code` keeps the code from `cbb pair`.
- Certificate renewal: a Linux member renews its own certificates and, with a new `cert`
  message, those of the members it is connected to, months before they expire.
- The member protocol accepts the roles `phone` (the phone apps) and `lite` (a lite member),
  which connect like a Mac.
- Releases from a version tag: archives for Linux and macOS, `SHA256SUMS` and build
  provenance attestations; `get.sh` installs the latest release on Linux in one command,
  checks it, and opens cbb's ports in ufw for the home network only. The member port
  is 8764 and a listening join 8767 when they are free.
- Linux members without the CA keys, for groups whose root will be the phone: a welcome
  without them makes such a member, which syncs but admits nobody and never holds
  `cbb.local`.
- The start of the phone app: `apps/ios/CBBKit`, a Swift package with CPace (checked
  against the draft's test vectors), the pairing frames and the join QR code, tested on
  Linux and macOS against vectors from the Go side in `testdata/interop/`.
- CBBKit admits a computer as the phone will: it dials, confirms the code first and
  issues the computer's certificate; a Go test runs it against the Go joiner.
- Protocol specification: [docs/protocol.md](docs/protocol.md); the plan for the phone apps:
  [docs/apps.md](docs/apps.md).
- CI: formatting, vet, staticcheck, govulncheck, actionlint and repository rules; tests on Linux and
  macOS; builds for Linux (x86-64, ARM64, ARMv7, ARMv6) and macOS (ARM64, x86-64).

### Fixed

- The release build packs the macOS archives with `packaging/macos`; CI now builds every
  release archive on each pull request with the same script, `packaging/archive.sh`.

[Unreleased]: https://github.com/HunterEwok/cbb/compare/v0.6.3...HEAD
[0.6.3]: https://github.com/HunterEwok/cbb/compare/v0.6.2...v0.6.3
[0.6.2]: https://github.com/HunterEwok/cbb/compare/v0.6.1...v0.6.2
[0.6.1]: https://github.com/HunterEwok/cbb/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/HunterEwok/cbb/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/HunterEwok/cbb/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/HunterEwok/cbb/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/HunterEwok/cbb/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/HunterEwok/cbb/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/HunterEwok/cbb/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/HunterEwok/cbb/releases/tag/v0.1.1
