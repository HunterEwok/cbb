<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Settings and environment variables

For users, administrators, and developers looking up the settings that Connect Beyond Borders
reads from a settings file or environment variable. Commands and flags are in
[Command reference](cli.md); paths for keys, state, and logs are in
[Devices, ports and files](devices.md#files-and-logs).

Installers and `cbb` commands write most settings files automatically. Edit them by hand only when
no command or installer option exists (such as `CBB_INTERFACES`, which installers and `cbb update`
preserve).

Test hooks (`CBB_TEST_*`, `CBB_TPM_SIMULATOR`, `CBB_HELPER`, and in `cbb` itself
`CBB_RELEASE_DIR` and `CBB_RELEASE_ROOTS`) are read only by test builds (`cbb` with feature
`testhooks`, `cbb-helper` with build tag `testhooks`, and Go test binaries).
Release builds ignore them.

## Settings files

| File | Systems | Managed by | Contents |
|---|---|---|---|
| `/etc/cbb/cbb.env` | Linux (system install), macOS | Installers (`--port`, `--home-cgnat`); `CBB_INTERFACES` by hand | `KEY=value` lines (`CBB_PORT`, `CBB_HOME_CGNAT`, `CBB_INTERFACES`). Passed to systemd on Linux and read directly by the service on both systems. |
| `~/.config/cbb/cbb.env` | Linux (rootless install) | `install.sh --rootless` (`--port`, `--home-cgnat`); `CBB_INTERFACES` by hand | Same `KEY=value` format as `/etc/cbb/cbb.env`, for a rootless user service. |
| `/usr/local/etc/cbb/cbb.env` | FreeBSD, OPNsense | Installer (`--port`, `--home-cgnat`); `CBB_INTERFACES` by hand | Same `KEY=value` format as `/etc/cbb/cbb.env`; passed by rc.d. |
| `HKLM\SYSTEM\CurrentControlSet\Services\cbb` (`Environment` multi-string value) | Windows | `install.ps1` (`-Port`, `-HomeCgnat`); `CBB_INTERFACES` by hand (preserved by `install.ps1`) | Same `NAME=value` entries as `cbb.env`. |
| `/etc/config/cbb` | OpenWrt | Package/installer, then you (UCI) | `port`, firewall `zone` list (translated into `CBB_INTERFACES`), and `wait_ntp` (delay start until NTP sets the clock). Apply changes with `/etc/init.d/cbb reload`. |

Group settings (sync mode, remote paste, quick actions, the server of the group, copy lifetimes, key level,
and sync over the internet) live in the state directory and are modified through `cbb` commands or
the apps.

## Environment variables

A variable set in the process environment takes precedence over the same key in a settings file.

### Runtime and service

| Variable | Read by | Meaning |
|---|---|---|
| `CBB_CONTAINER` | Service | Set by the Docker image (`docker`): marks the service as running in a container with file-backed keys, preventing `cbb new` unless `CBB_KEYS_IN_FILE=yes`. |
| `CBB_DEBUG` | `cbb`, service, tray app | In `cbb`, `1`/`true`/`yes` shows underlying error details and `0`/`false`/`no` hides them (overrides build default; overridden by `-debug`). In the service environment, `1` also logs every step of the bus ([On the bus](../bus.md)). The Mac and tray apps pass `CBB_DEBUG` to `cbb` according to their **Show error details** setting. In `cbb-mailbox` and `cbb-wake` `1` puts the cause of an error into the answer too, and `0` does not. An engine of the app API reports the same mode in `engine.hello` unless the app gives its own ([the app API](../api.md#errors-and-logs)). |
| `CBB_HOME_CGNAT` | Service, installers | `1` treats `100.64.0.0/10` (carrier-grade NAT range) as part of the local network in the service's checks, firewall rules and outbound network limits (`cgnat.conf` on Linux, Windows Firewall rule). Unset or `0` treats it as external. Managed with `--home-cgnat on\|off` (`-HomeCgnat on\|off` on Windows). |
| `CBB_INTERFACES` | Service, installers | Comma- or space-separated network interface names (for example `br-lan,br-iot`): the service uses mDNS and takes connections of the group only there. Unset or empty uses all interfaces. Set automatically from UCI zones on OpenWrt. |
| `CBB_KEYS_IN_FILE` | Service (in a container) | `yes` is the consent that a container (`CBB_CONTAINER` set) creates a group with its keys in files inside its volume. |
| `CBB_PORT` | Service, installers | Member TCP port (`8764` by default, range `1024`–`65535`). Change with `--port N` (`-Port N` on Windows) so installers update the settings file and firewall rules. |
| `CBB_ROOTLESS` | `cbb` on Linux | `1` (set by rootless systemd user units) switches `cbb` to user-owned paths (`$XDG_RUNTIME_DIR/cbb`, `~/.config/cbb`, `~/.local/state/cbb`) and prevents the device from acting as main device or admin. Unset, running `cbb` from `~/.local/bin` enables rootless mode automatically. |
| `CBB_SOCKET` | `cbb`, Mac app | Override the control socket path. |
| `CBB_STATE` | `cbb` | Override the state directory path. |
| `NO_COLOR` | `cbb ui` | Any value but an empty one: the app in the terminal uses no colors. |

### Installers and updates

| Variable | Read by | Meaning |
|---|---|---|
| `CBB_ATTESTATION` | `get.sh`, `get.ps1` | `require` fails installation unless GitHub build provenance attestation verifies (requires authenticated `gh`); `skip` skips attestation verification. Unset verifies when `gh` is signed in. |
| `CBB_AUTO_UPDATE` | Installers | `on` or `off` sets daily automatic updates (`--auto-update`, `-AutoUpdate`); unset prompts once. Change later with `cbb update -auto`. |
| `CBB_ERROR_DETAILS` | `get.sh`, `get.ps1`, all `install.*` and `uninstall.*` scripts | `1` enables shell command tracing (`set -x`) in POSIX scripts and full PowerShell error records (same as `-Details`) in Windows scripts. |
| `CBB_FIREWALL` | `get.sh`, Linux/macOS/FreeBSD `install.sh`, Windows `get.ps1`/`install.ps1` | `express` adds firewall rules without prompting (`--express`/`-Express`); `no` adds no rules and prints commands (`--no-firewall`/`-NoFirewall`); unset prompts. |
| `CBB_INSTALL_METHOD` | Installers | Installation source recorded via `cbb update -installed-by`: `get` (default), `brew`, `winget`, `docker`, or `package`. |
| `CBB_LANG` | `cbb`, `cbb-helper`, `cbb-digest`'s mails, the tray app, `get.sh`, `get.ps1`, all `install.*` and `uninstall.*` scripts | The language of messages: `ar`, `en`, `es`, `he`, `hi`, `ru`, `sw`, or `zh`. Unset follows the locale, then the system's language, then English ([cli](cli.md), "Sockets, permissions, and language"). The tray app passes its own language to the `cbb` it runs. |
| `CBB_PAIR` | `get.sh`, Linux and OpenWrt `install.sh` | `no` skips automatic pairing at the end of installation on devices without `cbb-helper` (same as `--no-pair`). |
| `CBB_UPDATE_FROM`, `CBB_UPDATE_PARENT` | `cbb update`, Windows `install.ps1` | Internal variables set by `cbb update` on Windows when running from a temporary copy so `install.ps1` renames instead of terminating the running updater process. Do not set by hand. |
| `CBB_UPDATING` | Installers | Internal variable set by `cbb update` while invoking the new release's installer so interactive update prompts are skipped. |
| `CBB_VERIFY` | `get.sh`, `get.ps1` | `skip` bypasses verifying signed release metadata (`keys.json`, `stable.json`, `release.json`). Unset stops installation if verification cannot run. |
| `CBB_VERSION` | `get.sh`, `get.ps1`, Rust build | Release tag to install (such as `v0.6.0`) instead of the latest release. During builds, passes the release version string to `cargo build`. |

### Tests, builds, and development

These variables do not affect standard installations. See
[Contributing](../../CONTRIBUTING.md#development) for how development and test workflows use them.

| Variable | Read by | Meaning |
|---|---|---|
| `CBB_API_WRITE` | `cbb-api` tests (`api/tests/schema.rs`, `api/tests/vectors.rs`) | Any value writes the generated Rust types (`api/src/v1.rs`) and the contract vectors (`testdata/api/vectors.json`) from the schema instead of checking them ([the app API](../api.md)). |
| `CBB_ARCH` | Rust `cbb` build (`packaging/build.sh`) | Release archive architecture name (`amd64`, `arm64`, `armv7`, `armv6`, `mips`, `mipsle`) used by `cbb update`. |
| `CBB_BENCH_SEED` | Bench random walk (G40) | Seed for replaying a bench random walk. |
| `CBB_BIN` | Linux app tests | The `cbb` that they start as the service, in place of `target/debug/cbb`. |
| `CBB_BUNDLE_ID` | `apps/ios/device.sh` | Bundle identifier for local iOS device builds (`dev.<team>.cbb` by default). |
| `CBB_SCREEN_PICTURES` | Android unit tests | Folder for the pictures of each screen and page that `ExamplesTest` and `PagesTest` draw; none are made when unset. |
| `CBB_DANGEROUS_SHEET` | Tray window tests, Android unit tests | Output directory for multilingual confirmation-screen sheets (`TestWindow/dangerous screens`, `DangerousScreensTest`); skipped when unset. |
| `CBB_DERIVED` | `apps/ios/device.sh` | DerivedData directory for local iOS device builds (`/tmp/cbb-device.noindex` by default). |
| `CBB_DEVICE` | `apps/ios/device.sh` | Target iPhone identifier when multiple devices are connected. |
| `CBB_EXAMPLES` | Linux app tests | Names of `screens/examples`, separated by spaces: only these are drawn. |
| `CBB_FAKE_HELPER` | `cbb` unit tests | Causes the test binary to act as a fake `cbb-helper` for IPC tests. |
| `CBB_FAKE_HELPER_MODE` | `cbb` fault tests (`member/tests/helper_faults.rs`) | Selects fake helper behavior (`crash`, `silent`, `garbage`, `hang`, `die-on-call`, or `serve`). |
| `CBB_FAKE_OWNER_KEY`, `CBB_FAKE_OWNER_KEY_FOLDER` | `cbb` unit tests | What the test binary does as a stand-in for `cbb-owner-key`, and the folder where it writes the requests down. |
| `CBB_FFI_LIB` | Aurora and HarmonyOS host tests (`apps/silica/tests/qt/run.sh`, `apps/harmony/nodetest/run.sh`) | Path to a prebuilt host `libcbb_ffi.a` instead of rebuilding with Cargo. |
| `CBB_FULL_SIZE` | `cbb-core` record tests | `1` runs record tests at full production size limits. |
| `CBB_HELPER` | `cbb` (`testhooks` build only) | Path to `cbb-helper` binary instead of the binary beside `cbb` (empty string disables helper). Subject to the same ownership check as the default helper. Ignored in release builds. |
| `CBB_IMAGE`, `CBB_PREVIEW` | `cbb` image preview test | Input PNG/JPEG path (`CBB_IMAGE`) and output preview PNG path (`CBB_PREVIEW`) for inspecting `cbb next image` conversion (`cargo test -p cbb-member preview`); without them the test converts a gradient of its own. |
| `CBB_JS_COVERAGE` | Tray window tests | Output LCOV path for frontend JavaScript coverage (`tools/coverage` row `js-tray`). |
| `CBB_LOCK_CHILD`, `CBB_MDNS_CHILD` | Go tests | Internal markers set for child test processes. Do not set by hand. |
| `CBB_MAP` | ZX Spectrum Next `drvtest` `run` example | Path to `cbb.map` (`apps/zxnext/build/cbb.map`) for overlay page lookup ([apps/zxnext/README.md](../../apps/zxnext/README.md#testing-on-a-played-next)). |
| `CBB_NFC` | `apps/ios/device.sh` | `1` signs local iOS builds with `Nfc.entitlements` for YubiKey NFC support. |
| `CBB_OS_RELEASE` | Linux `install.sh` | Alternate `/etc/os-release` path for testing (for example simulating `ID=steamos`). |
| `CBB_PF_CONF` | FreeBSD firewall script | Alternate `pf.conf` path instead of `/etc/pf.conf` for testing. |
| `CBB_PICTURES` | `ExamplesUITests`, `ScreenPicturesTests` (iPhone, iPad, Mac), Linux app tests | `1` leaves a picture of every step of the shared screens, not only of one that fails; the Linux app takes a folder for them. Give it to `xcodebuild` as `TEST_RUNNER_CBB_PICTURES`. |
| `CBB_PI` | ZX Spectrum Next `drvtest` install tests | Alternate Pi binary path in place of `build/PIBRIDGE`. |
| `CBB_PUSH_LIVE_AT` | Live test of Huawei's Push Kit | `IP:PORT` of a tunnel to Huawei's server, for a network that reaches it only so. |
| `CBB_PUSH_LIVE_ROOTS` | Live tests of the push platforms | CA certificate bundle for checking Apple's sandbox APNs server and Huawei's. |
| `CBB_RELEASE_BUILD` | Release workflow Rust build | `1` causes compilation to fail if any test-only feature (`testhooks`, `fuzzing`) is enabled. |
| `CBB_RELEASE_DIR` | `get.sh`, `get.ps1`, `cbb update` (`testhooks` build only) | Local directory supplying release files instead of downloading over the network. Ignored by release builds of `cbb`. |
| `CBB_RELEASE_PQ_DIR` | `tools/release-sign` | Directory holding age-encrypted post-quantum halves of hardware release keys (`~/.config/cbb-release/pq` by default). |
| `CBB_RELEASE_ROOTS` | `get.sh`, `get.ps1`, `cbb` (`testhooks` build only) | Alternate release root keys file used with `CBB_RELEASE_DIR`. Ignored by release builds of `cbb`. |
| `CBB_RELEASE_SIGN_DIR` | unset | Folder of `tools/release-sign`'s sources, whose `se.swift` then runs; unset, the copy built into the program runs. |
| `CBB_RELEASE_TAG` | `internal/release` tests | Set by release workflows so `TestPinnedRootsComplete` requires both signature halves on every pinned root key. |
| `CBB_SCREENS_WRITE` | `cbb-screens` tests (`screens/tests/examples.rs`) | Any value writes what the shared logic of the screens asks and shows into its examples (`screens/examples/`) instead of checking them ([The shared screens](../screens.md)). |
| `CBB_SCREENSHOT_OUT` | Tray window tests | Directory for saving failed screenshot diffs (`cbb-screenshots` in the system temp dir by default). |
| `CBB_SE_TEST` | macOS tests (`member/src/sekey.rs`, `internal/sekey`) | `1` permits tests to create keys in the Mac Secure Enclave. |
| `CBB_MOVES_FIRST`, `CBB_MOVES_RUNS` | `cbb-engine` tests | The first number and how many runs of a group that [moves through the engine](../testing.md#the-simulation) (from 1, 3 runs by default). |
| `CBB_SIM_DISTANT` | `cbb-core` simulation | Repeats the run of devices far from each other with this number. |
| `CBB_SIM_INVITED` | `cbb-core` simulation | Repeats the run of devices with an invitation with this number. |
| `CBB_SIM_FIRST`, `CBB_SIM_RUNS` | `cbb-core` simulation | The first number and how many runs the [simulation](../testing.md#the-simulation) makes (from 1, 40 runs by default). |
| `CBB_SIM_MADE` | `cbb-core` simulation | Repeats the run of a new group with this number. |
| `CBB_SIM_JOINED` | `cbb-core` simulation | Repeats the run of devices that join with this number. |
| `CBB_SIM_MOVED` | `cbb-core` simulation | Repeats the run of a group that moves with this number. |
| `CBB_SIM_RUN` | `cbb-core` simulation | Repeats the run with this number and, if it fails, shows every message and the logs. |
| `CBB_SOURCE` | Rust core build | Commit identifier reported by the core's `version` call ([The core's entry point](../core-api.md)). |
| `CBB_TEAM` | `apps/ios/device.sh` | 10-character Apple Team ID for signing local iOS builds (defaults to Xcode's signed-in Personal Team). |
| `CBB_TEST_ACTIONS` | `cbb` (`testhooks` build only) | Directory simulating quick actions (`refuse-NAME` refuses an action; other presets log to `ran`). Ignored in release builds. |
| `CBB_TEST_ACTION_DELAY_MS` | `cbb agent` on a Mac (`testhooks` build only) | Milliseconds before a restart or shutdown instead of a minute. Ignored in release builds. |
| `CBB_TEST_AGENT_MUTEX` | `cbb agent` on Windows (`testhooks` build only) | Name of the mutex that keeps one agent in a session, so that a test's agent runs beside the session's own. Ignored in release builds. |
| `CBB_TEST_AHEAD_FILE` | `cbb` (`testhooks` build only) | File holding wall-clock offset in milliseconds, re-read dynamically during tests. Ignored in release builds. |
| `CBB_TEST_APPLETV_NAME` | `cbb-helper` (`testhooks` build only) | Static Apple TV mDNS name used in tests instead of live browsing. Ignored in release builds. |
| `CBB_TEST_ATTEST_ROOTS` | `cbb-helper` (`testhooks` build only) | PEM file replacing Google's Android key attestation root certificates. Ignored in release builds. |
| `CBB_TEST_AVAHI` | Go tests of mDNS and of the service | Enables tests that require a running `avahi-daemon`. |
| `CBB_TEST_BLUEZ` | `cbb-helper` on Linux (`testhooks` build only) | D-Bus address of a mock BlueZ daemon (`bluetest`) instead of the system bus. Ignored in release builds. |
| `CBB_TEST_BROWSER` | The tests of the Linux app (`apps/linux/test.sh`) | File where the tests' own browser writes the link that it got. |
| `CBB_TEST_CLIPBOARD` | The tests of `cbb agent` on Windows (`member/tests/agent`, `member/src/agent/tests`) | `1` permits tests to overwrite the live Windows clipboard, and to open a window that takes the focus. |
| `CBB_TEST_GROUP` | `cbb` (`testhooks` build only) | `host`, `one` or `two` opens the service as that device of the ready-made group of `testdata/bus`: a service in no group gets that device's records in its state folder, and later starts go on from them. Ignored in release builds. |
| `CBB_TEST_IPV6` | `cbb` tests | `1` fails IPv6 tests instead of skipping when IPv6 loopback is unavailable. |
| `CBB_TEST_KEYS_SOCKET` | `cbb` on Linux (`testhooks` build only) | Socket of the keys helper (`cbb paste-helper uinput`), used by it and by the agent instead of `/run/cbb-keys/keys`. Ignored in release builds. |
| `CBB_TEST_MDNS_USERS` | Go mDNS tests | Enables root-only multi-user mDNS session tests. |
| `CBB_TEST_PASTEBOARD` | `cbb agent` on a Mac (`testhooks` build only) | Name of a pasteboard of the tests' own instead of the general one. Ignored in release builds. |
| `CBB_TEST_RUN_AS` | `cbb` unit tests (`sys::tests::gives_up_root`) | Internal marker for the unprivileged child process in privilege-drop tests. |
| `CBB_TEST_RUST_SERVICE` | Go end-to-end tests (`internal/service`) | Path to the `cbb` binary, a `testhooks` build with `cbb-helper` and `cbb-mailbox` beside it, that the tests start. |
| `CBB_TEST_MAILBOX` | The same tests | Path to the `cbb-mailbox` that they start, where it is not beside that `cbb`. |
| `CBB_TEST_STATUS_URL` | `cbb-helper` (`testhooks` build only) | Base URL overriding `https://cbb.tools/attest/` for attestation status-list tests. Ignored in release builds. |
| `CBB_TEST_STOPS_IN` | tests of the engine (`engine/tests/disk.rs`) | Internal marker for the child process that ends without cleaning up: the folder of the group it leaves files in. |
| `CBB_TEST_TOOLS` | `cbb agent` on a Mac (`testhooks` build only) | Directory of `pmset` and `osascript` instead of `/usr/bin`. Ignored in release builds. |
| `CBB_TEST_TPM_ROOTS` | `cbb-helper` (`testhooks` build only) | PEM file replacing built-in TPM manufacturer root certificates for EK verification. Ignored in release builds. |
| `CBB_TEST_UINPUT` | the keys helper's tests (`member/src/uinput/tests.rs`) | `1` fails tests instead of skipping when `/dev/uinput` is absent. |
| `CBB_TEST_X11` | Go end-to-end tests (`internal/service`) | Runs the test of `cbb agent` against a live X11 server. |
| `CBB_TPM` | `cbb` (debug and `testhooks` builds) and `cbb-helper` (`testhooks` build only) | `off` makes new keys in files instead of a TPM 2.0 or a Mac's Secure Enclave; hardware keys that are there stay there. Any other build ignores it, and `cbb` says so in its log. |
| `CBB_TPM_REQUIRED` | TPM tests of `cbb` and Go | Fails TPM tests instead of skipping when `swtpm` is missing. |
| `CBB_TPM_SIMULATOR` | `cbb` and `cbb-helper` (`testhooks` builds) and Go tests | `host:port` of a TPM simulator command port (platform port is `port + 1`). Ignored in release builds. |
| `CBB_UI_BROWSER` | Tray window tests | Path to Chrome, Chromium, or Edge binary for running tray UI tests. |
| `CBB_UNLINKED` | ZX Spectrum Next simulated SD card | Directory where files deleted by `.cbb` are backed up for inspection. |
| `CBB_UPDATE_SCREENSHOTS` | Tray window tests | Any non-empty value regenerates reference screenshots in `apps/desktop/testdata/screenshots`. |
| `CBB_UPDATE_VECTORS` | `cbb-core` keyboard tests | `1` regenerates keyboard layout test vectors (`cargo test -p cbb-core keyboard`). |
| `CBB_VERDICTS` | Cross-implementation verdict tests | Path to a `tools/difffuzz gen` corpus ([Differential fuzzing](../differential.md)). |
| `CBB_VERDICTS_OUT` | Cross-implementation verdict tests | Output file path for verdict results (one line per case). |
| `CBB_WATCH_TOOLCHAIN` | `ffi/bind.sh watch`, `watch-sim` | Rust toolchain that builds the Apple Watch's core from source (the nightly the script pins by default; watchOS is a tier 3 target). |
| `CBB_WRITE_GROUP_OF_FOUR` | `cbb-core` tests | `1` has `core/tests/group_of_four.rs` write the [test group](../../testdata/bus/README.md#the-test-group) anew instead of comparing it. |
