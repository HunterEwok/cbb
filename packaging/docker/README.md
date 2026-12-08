<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The Connect Beyond Borders image

The full service in a container, for machines that are always on but have no desktop: a
NAS, a home server, or a rented server for a forwarder or a relay. The design is in
[docs/design.md](../../docs/design.md#docker).

The image is built `FROM scratch`: the static `cbb` of a release, which carries its own
certificate roots, a user (65532) and its two directories. It runs as that user, needs no
capabilities, no `/dev/net/tun` and no `--privileged` (the tunnel runs in the process), and
works with a read-only root file system. Its state is one volume, `/var/lib/cbb`.

Each release publishes it as `ghcr.io/hunterewok/cbb`, tagged with its
version and `latest`, with a build provenance attestation; the release notes give its
digest. The version and `latest` move to an image only after the release is signed with the
offline release key, by the digest the signed `release.json` names; until then the build
waits as `VERSION-unsigned`, which nothing should run.
Pin it by that digest, `image: ghcr.io/hunterewok/cbb@sha256:...`, and
check it with `gh attestation verify oci://ghcr.io/hunterewok/cbb@sha256:...
--repo HunterEwok/cbb`.

## On the local network

[compose.home.yaml](compose.home.yaml) runs it as an always-on member with the host's
network, since mDNS and the member port must be on the local network:

```sh
docker compose -f compose.home.yaml up -d
docker compose -f compose.home.yaml exec cbb cbb pair
```

The container is named `cbb`, so `docker exec -it cbb cbb pair` works too. It draws the
container's code: scan it with **Add a device** on an iPhone of the group, and the container
finds the window the phone opens for it on the local network. To use digits instead, open a
pairing window on the group's main device or an admin (`cbb pair` there, or **Show digits** in
the app) and run `cbb pair -code` here. Join it as an ordinary member: the keys that admit devices belong
on the devices you hold, not on a server. The container cannot change the host's firewall;
let the local network reach TCP 8764 (or `CBB_PORT`) and UDP 5353.

On a NAS, give the container the host's network (Synology Container Manager and QNAP
Container Station call it "host", Unraid "Host", TrueNAS's apps "Host Network") and a
folder or volume for `/var/lib/cbb` that user 65532 may write; then run
`cbb pair` in its terminal.

### Keys

The container keeps its keys in a file in its volume, where anyone who copies the volume
has them. So it holds none of the keys that admit and remove devices: `cbb new` there
refuses to make a group, and it offers no admin key, so the root cannot make it an admin
(the image sets `CBB_CONTAINER`). Make the group on the phone or on a computer you hold.

It can still pass copies on for sync over the internet without reading them: on the main device,
`sudo cbb global hub -on NAME -forward-only` makes it a forwarding-only hub. It is never a full
hub, which has to be an admin: its keys are in a file in its volume, and no root makes such a key
an admin's.

## On a server

[compose.server.yaml](compose.server.yaml) runs a forwarder (`cbb forward`) with its ports
published, or with the command changed, a blind relay of your own groups (`cbb relay`).
Neither holds any group's keys; the forwarder's own key stays in the volume:

```sh
docker compose -f compose.server.yaml exec forward cbb forward -show-key
```

## Building it

```sh
rust=$(sh packaging/build.sh linux/amd64)
mkdir -p bin-amd64 && cp "$rust/cbb" "$rust/cbb-relay" bin-amd64/
for p in cbb-helper cbb-forward; do
	CGO_ENABLED=0 GOARCH=amd64 go build -trimpath -o "bin-amd64/$p" "./cmd/$p"
done
sh packaging/docker/context.sh build amd64=bin-amd64/cbb
docker build -t cbb build
sh tools/e2e/docker.sh cbb     # two containers pair and sync
```

`context.sh` takes `amd64`, `arm64` and `armv7` binaries; `docker build --platform` picks
the one for the platform.
