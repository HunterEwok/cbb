<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Distribution

For maintainers. Homebrew, winget, the OpenWrt feed, the ZX Spectrum Next's files and the mirror.

## Homebrew

The Homebrew tap lives at [HunterEwok/homebrew-tap](https://github.com/HunterEwok/homebrew-tap)
with formula `Formula/cbb.rb` (`brew install hunterewok/tap/cbb`). After each stable release
publication (not pre-releases), `.github/workflows/published.yml` verifies the published release
files under the pinned roots, generates `Formula/cbb.rb` with `packaging/homebrew/formula.sh` from
`SHA256SUMS`, and pushes it to the tap's `main` branch. CI's `buildmac` job verifies formula
installation on every pull request.

One-time setup:

- [x] Create public repository `HunterEwok/homebrew-tap` (empty).
- [x] Generate an SSH key pair: `ssh-keygen -t ed25519 -N '' -C homebrew-tap -f homebrew-tap`.
- [x] Add `homebrew-tap.pub` to `HunterEwok/homebrew-tap` under **Settings → Deploy keys → Add
  deploy key** with **Allow write access**.
- [ ] Store the private key (`homebrew-tap`) in the `release` environment as
  `CBB_HOMEBREW_TAP_KEY`, then delete both local key files (a lost key is replaced by generating a
  new pair).

To verify the deploy key without a release, trigger **Actions → published → Run workflow** from
`main`; the `homebrew` job runs `git push --dry-run` against the tap. Without
`CBB_HOMEBREW_TAP_KEY`, the release still succeeds with a warning; you can update the tap manually
by running `sh packaging/homebrew/formula.sh vX.Y.Z SHA256SUMS` and committing `Formula/cbb.rb`.

## winget

The package `HunterEwok.cbb` installs the Windows release zip as winget's portable `cbb` command
(users then run `cbb install` in an administrator terminal). For each non-prerelease tag, the
`release-files` job in `.github/workflows/release.yml` runs `packaging/winget/manifest.sh` against
`SHA256SUMS` and packages the three YAML manifests into `winget-manifest.zip`, which the `release`
job attaches to the draft release. CI's `packaging` job checks `manifest.sh` on every pull request.

After each stable release, submit the manifest to
[microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) from a Windows PC:

1. Unpack `winget-manifest.zip` into a local folder.
2. Validate and test-install the manifest:

   ```powershell
   winget validate --manifest <folder>
   winget install --manifest <folder>
   ```

3. Submit the pull request (`manifests/h/HunterEwok/cbb/<version>`):

   ```powershell
   wingetcreate submit <folder>
   ```

## The OpenWrt feed

The `openwrt-feed` job in `.github/workflows/release.yml` wraps each Linux release archive into a
`noarch` apk package for OpenWrt 25.12 and later (`packaging/openwrt/feed.sh`, run inside the
pinned `alpine:3.23` image because OpenWrt's own `apk` omits `mkpkg` and `mkndx`), creates one feed
per Go architecture, signs each `packages.adb` index with an ECDSA P-256 key, and attaches
`openwrt-feed.tar.gz` (`<arch>/packages.adb`, `<arch>/cbb-<version>.apk`, and public key `cbb.pem`)
to the release. CI's `OpenWrt` job builds, installs, and removes a feed signed with a test key on
every pull request.

One-time setup:

- [ ] Generate the feed key: `openssl ecparam -name prime256v1 -genkey -noout -out feed.pem`.
- [ ] Store `feed.pem` in the `release` environment as `CBB_OPENWRT_FEED_KEY` and keep an encrypted
  offline backup (rotating the key requires routers to fetch the new public key).

Publishing a feed after a release:

Because `CBB_OPENWRT_FEED_KEY` lives in CI, deploy `openwrt-feed.tar.gz` only from a published,
offline-signed release—never from a draft:

1. Download the published release files and verify them with `release-sign verify` under the pinned
   roots (using `keys.json` and `stable.json` from the `channel` branch, or `keys.json` with
   `-pinned` for a pre-release).
2. Unpack the verified `openwrt-feed.tar.gz` into the site's `openwrt/` directory on `cbb.tools`
   (served at `https://cbb.tools/openwrt/<arch>/packages.adb`).

Without `CBB_OPENWRT_FEED_KEY`, the release still succeeds with a warning and omits the feed.

## The ZX Spectrum Next's files

The `zxnext` job in `.github/workflows/release.yml` extracts the ARMv6 `cbb` binary for the
Raspberry Pi Zero from `cbb-linux-armv6.tar.gz`, builds `.cbb` (`CBB`), its overlay (`CBB.OVL`),
its driver (`CBB.DRV`), and `CBBPI.GZ` with the SHA-256 hashes of the overlay, driver, and Pi `cbb`
embedded inside `CBB` (`make PI_CBB=...`, `apps/zxnext/pins.sh`, `ovl.sh`), and lays them out with
`packaging/zxnext/site.sh` into `cbb-zxnext.tar.gz`. The archive holds `zxnext/` with five files
(`CBB`, `CBB.OVL`, `CBB.DRV`, `cbb`, and `cbb.gz`) plus `LIST` (name, size, CRC-32, and SHA-256 per
file). All files must come from one build; `.cbb install` refuses files whose hashes do not match
those embedded in `CBB`.

`release-sign publish` signs the same list as `zxnext.json` ([Protocol](../protocol.md), section
16) and uploads it with the release. On every run, `release-sign mirror` writes `zxnext/SIGNED`
(the current `keys.json` followed by `zxnext.json`, one JSON object per line), which `.cbb update`
verifies on the attached Pi before accepting a newer `CBB`.

Because NextZXOS's `.http` and the ESP8266 do not support TLS, `site/deploy/nginx.conf` serves
`/zxnext` and `/zxnext/` over plain HTTP on port 80 while keeping the HTTPS redirect inside
`location /` (a server-level `return 301` would preempt the `/zxnext` locations):

```nginx
location = /zxnext { alias /srv/cbb.tools/zxnext/CBB; default_type application/octet-stream; }
location /zxnext/ { root /srv/cbb.tools; default_type application/octet-stream; }
```

`/srv/cbb.tools/zxnext` lives outside `www` so website deploys leave it untouched. Do not copy
files there manually: `cbb-mirror.timer` ([The mirror](#the-mirror)) unpacks verified releases
automatically. The initial `.http -h cbb.tools -u /zxnext -f CBB` download trusts the network;
`.cbb install` guards against download corruption, and `.cbb update` verifies signatures against
pinned roots ([Threat model](../threat-model.md)).

## The mirror

`https://dl.cbb.tools/` mirrors releases on `cbb.tools` using the layout in
[Protocol](../protocol.md), section 16, "Where the files are": `keys.json`, `stable.json`, and
`entries.json` at the root, and each release's files plus `release.json` under `vX.Y.Z/`.
`cbb update`, installers, the Android app, and small devices fall back to the mirror when GitHub is
unreachable; every client verifies signatures locally, so the mirror is untrusted.

An hourly systemd timer (`site/deploy/cbb-mirror.service` and `site/deploy/cbb-mirror.timer`, user
`cbb-mirror`, holding no keys) runs `release-sign mirror`. Each run:

1. Fetches `keys.json`, `stable.json`, and `entries.json` from the `channel` branch,
   `/srv/cbb.tools/channel`, and the mirror itself, keeping the newest verified files so the mirror
   never rolls back.
2. Downloads the release named in `stable.json` and recursively any older release referenced by
   `min_from`, verifies every file against `release.json`, moves verified directories into place,
   and updates the top-level JSON files last. Previously mirrored releases remain on disk for
   devices upgrading across `min_from` steps.
3. With `-zxnext /srv/cbb.tools/zxnext`, unpacks the newest verified `cbb-zxnext.tar.gz` (writing
   `LIST` last) and refreshes `zxnext/SIGNED`.

Because pre-releases are not listed in `stable.json`, mirror a pre-release manually after
`release-sign publish`:

```sh
sudo -u cbb-mirror release-sign mirror -out /srv/dl.cbb.tools -zxnext /srv/cbb.tools/zxnext -version X.Y.Z-rc.N
```

One-time setup on `cbb.tools`:

- [x] Create a DNS `A` record for `dl.cbb.tools` pointing to the server (DNS only).
- [x] Install `release-sign` (`GOOS=linux GOARCH=amd64 go build ./tools/release-sign`) at
  `/usr/local/bin/release-sign`, create the system user, and prepare directories:

  ```sh
  useradd --system --no-create-home --shell /usr/sbin/nologin cbb-mirror
  install -d -o cbb-mirror -g cbb-mirror -m 755 /srv/dl.cbb.tools /srv/cbb.tools/zxnext
  ```

- [x] Merge the `dl.cbb.tools` server blocks and `/zxnext` locations from `site/deploy/nginx.conf`
  into the live nginx configuration, verify with `nginx -t`, and run `systemctl reload nginx` (the
  ACME module obtains the certificate automatically).
- [x] Install `cbb-mirror.service` and `cbb-mirror.timer` in `/etc/systemd/system/`, run
  `systemctl daemon-reload`, and run `systemctl enable --now cbb-mirror.timer`. Verify with
  `systemctl start cbb-mirror` and `journalctl -u cbb-mirror`.
