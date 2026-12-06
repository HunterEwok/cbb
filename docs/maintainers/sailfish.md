<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Sailfish OS stores

For maintainers. Sailfish OS stores.

Each release carries the Sailfish OS app as `cbb-sailfish-X.Y.Z-armv7hl.rpm` and
`cbb-sailfish-X.Y.Z-aarch64.rpm` (the release's `sailfish` job, `apps/silica/ci.sh` with
`SYSTEM=sailfish`), unsigned, after Harbour's own validator passed them (`HARBOUR=1`, which runs
the Platform SDK's `rpmvalidation` on each RPM and fails the job on an error):

- **Jolla Store**: upload both RPMs at [Jolla Harbour](https://harbour.jolla.com) ("Add app",
  with the Jolla account; no separate developer account). Jolla checks each version by hand and
  signs what it publishes. Its rules allow only the system libraries on Harbour's list, so the
  package carries the Rust core inside it and requires nothing of its own (`harbour-cbb.spec`).
- **OpenRepos** ([openrepos.net](https://openrepos.net)) and **Chum**: the same RPMs, as the
  community stores take them.

The published release puts both RPMs, the en-US page and the steps in one set
([The sets to upload by hand](stores.md#the-sets-to-upload-by-hand)) while `apps/stores.toml` has
`sailfish` on.
