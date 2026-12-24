<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Releases and their checks

For anyone who wants to check a release by hand, or to know what GitHub checks before one. The
installers and `cbb update` check the signatures themselves
([Installing](guide/install.md#checking-a-download)).

## Check a release yourself

A release is signed twice, with an ECDSA P-256 key and with a post-quantum SLH-DSA key. The public
halves of the root keys are in
[`internal/release/roots/roots.pem`](../internal/release/roots/roots.pem). No signing key is on
GitHub. [Protocol](protocol.md), section 16, describes the signed files.

You need Go, the [GitHub CLI](https://cli.github.com/) and a copy of this repository.

1. Download the newest release and the two files that lead to it:

   ```sh
   gh release download --repo HunterEwok/cbb --dir release
   curl -fsSo release/keys.json https://cbb.tools/channel/keys.json
   curl -fsSo release/stable.json https://cbb.tools/channel/stable.json
   ```

2. Check the signatures, and every file against the signed list:

   ```sh
   go run ./tools/release-sign verify release
   ```

   The command names the version and the number of files that check out. On any difference it stops
   with an error.

3. Check that GitHub built a file from this repository:

   ```sh
   gh attestation verify release/cbb-linux-amd64.tar.gz --repo HunterEwok/cbb
   ```

To build a release yourself and compare it, see [Your own build and your own keys](own-build.md).

## Checks on GitHub

Every change comes as a pull request, and `main` takes only signed commits. The checks run for the
parts that a change touches:

| Workflow | What it does |
|---|---|
| [`ci.yml`](../.github/workflows/ci.yml) | Builds every program and app, runs the tests and the linters, and looks for known vulnerabilities. |
| [`prcheck.yml`](../.github/workflows/prcheck.yml) | Checks the authors, the signatures and the description of a pull request. |
| [`nightly.yml`](../.github/workflows/nightly.yml) | Every night: fuzzing, mutation tests, memory checks, and two builds that must be equal. |
| [`release.yml`](../.github/workflows/release.yml) | On a release tag: builds the files and attests where they come from. The signatures are added outside GitHub. |

[Testing](testing.md) describes the tests, and [Contributing](../CONTRIBUTING.md#development) the
commands to run them.
