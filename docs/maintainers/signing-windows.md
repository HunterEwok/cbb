<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Signing for Windows

For maintainers. Signing for Windows.

When `CBB_WINDOWS_CERT_BASE64` and `CBB_WINDOWS_CERT_PASSWORD` are set in the `release`
environment, `.github/workflows/release.yml` signs all six Windows executables (`cbb.exe`,
`cbbw.exe`, `cbb-desktop.exe`, `cbb-helper.exe`, `cbb-forward.exe`, and `cbb-relay.exe`) with
Authenticode (`osslsigncode`, SHA-256, timestamped via `http://timestamp.digicert.com`). Without
these secrets, the binaries stay unsigned and SmartScreen warns on first launch. Once installed
binaries are signed, `cbb update` on Windows accepts only updates from the same signer.

One-time setup:

- [ ] Obtain an OV code-signing certificate exportable as PKCS#12 (`.pfx`).
- [ ] Add `CBB_WINDOWS_CERT_BASE64` (`base64 -w0 cert.pfx`) and `CBB_WINDOWS_CERT_PASSWORD` to the
  `release` environment.

To test signing without a release, trigger `release.yml` manually from `main` with an empty tag
input.
