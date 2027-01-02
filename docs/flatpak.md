<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The Flatpak of the Linux app

For those who build or check the project's own Flatpak. It holds the [Linux app](apps.md#the-linux-app) with the
engine inside it, for a system where nothing may be installed beside it. No release carries it yet.

The manifest here, `packaging/flatpak/tools.cbb.CBB.yml`, is the project's own. It is not meant for Flathub: Flathub
takes only a manifest that a person wrote, without the help of AI, and this one is not.

## What it cannot do

The app in the sandbox has no service behind it, and the service needs rights that a sandbox does not give. So it
does not:

- create a group, or take one over with its recovery key. It joins a group that exists;
- work before the person signs in and after they quit the app. While it is open, also as the icon alone, it shares
  the clipboard;
- notice under Wayland what the person copies while another window is active;
- take a paste or a quick action from another device, or work as a TV remote;
- serve the group over the internet;
- keep its keys in the TPM. They are in a file, under a key that the desktop's password store keeps;
- have the command `cbb`.

The app hides what its engine cannot do, and the description for the stores,
`packaging/linux/tools.cbb.CBB.metainfo.xml`, says the same.

## Build it

You need Flatpak, flatpak-builder 1.4 or later, git and the Rust of `rust-toolchain.toml`.

```sh
sudo apt-get install flatpak flatpak-builder
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
sh packaging/flatpak/build.sh --install-deps dist
flatpak install --user dist/tools.cbb.CBB.flatpak
flatpak run tools.cbb.CBB
```

`--install-deps` gets the runtime, the SDK and the Rust extension from Flathub, about 2 GB the first time. Then:

1. `build.sh` takes the files of the working copy and has `cargo vendor` put the crates beside them, each checked
   against its hash in `apps/linux/Cargo.lock`. This is the only step with a network.
2. flatpak-builder builds without a network. `packaging/flatpak/install.sh` runs inside: it builds the app
   (`apps/linux/build.sh --inside`) and installs it with its entry in the menu, its icon, its description, and its
   license with the notices of the crates.

`install.sh` works as well with the crates that `flatpak-cargo-generator` lists, which puts them in the same place. It
takes the version from `CBB_VERSION`, and without that from the newest release in the description. `repocheck` holds
that release equal to the last one in the changelog.

## What the sandbox lets in

Each permission opens one thing that the app does. What the desktop's portals do needs none: the camera, opening at
sign-in, the secret for the key file, opening a link, choosing a file, notifications.

| Permission | Why |
|---|---|
| `--share=network` | The devices of the group talk to each other over the local network, and to the server over the internet. |
| `--socket=wayland` | The window and the clipboard under Wayland. |
| `--socket=fallback-x11`, `--share=ipc` | The same on a desktop with X11; its pictures go through shared memory. |
| `--device=dri` | GTK draws with the graphics card. |
| `--filesystem=xdg-download` | Received files go to **Downloads** by themselves, as in the other apps; a portal would ask about each of them. |
| `--talk-name=org.kde.StatusNotifierWatcher` | The icon in the panel. The app shares the clipboard with its window closed, and the icon says so and opens it. |
| `--system-talk-name=org.freedesktop.login1` | logind says when the computer goes to sleep and wakes, and the app ends its connections and makes them again. No portal says that. |

It has no access to the home folder, to USB devices or to the smart card service.

## Check it

```sh
appstreamcli validate packaging/linux/tools.cbb.CBB.metainfo.xml
desktop-file-validate packaging/linux/tools.cbb.CBB.desktop
sh packaging/flatpak/test.sh dist/tools.cbb.CBB.flatpak
```

`test.sh` installs the Flatpak for this user, opens it in a screen and on buses of its own, and looks that the window
is there, that the icon found its way to the panel, and that nobody else can read the engine's folder. It removes the
Flatpak and its data afterwards. CI runs all of this in the job `Flatpak`.
