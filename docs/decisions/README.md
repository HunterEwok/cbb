<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Architecture decisions

For engineers. Every decision that shapes Connect Beyond Borders has its own page here, numbered
once and never renumbered (D-1, D-2 and so on). A decision says why: what was chosen, what was
ruled out, and what follows. What holds now is in the [design](../design.md), the
[protocol](../protocol.md) and the other pages; they do not cite decisions, and a decision links
to the section it shaped. This page is the register.

## How a decision is recorded

A decision is recorded when it closes a choice between real options, or when going back on
it would cost a migration. The pull request that makes it:

1. adds a page `NNNN-short-title.md` with the next free number: the heading `# D-N: Title`, the
   lines `- Status: accepted` and `- Decided: who, date`, then `## Decision`, and where they
   help `## Context`, `## Ruled out` and `## Consequences`, with a link to each section of the
   design or the protocol it changed;
2. adds a row below with the same number, title and status;
3. changes the design, the protocol and the other pages to describe what now holds, without
   naming the decision;
4. when it replaces an earlier one, sets that page's status and its row to `replaced by D-N`
   and moves the row to "Replaced decisions" below; when it replaces only a part, the row
   stays where it is with the status `partly replaced by D-N`.

A decision page is never deleted, and its decision is never reworded; only its status changes.
To read why the architecture is as it is, read the decisions in force; the replaced ones are
its history. `tools/repocheck` checks the register: every number once, each row's page exists
with the same number, title and status, every page has a row, and every `replaced by` row is
among the replaced decisions and names a decision that exists.

## Decisions in force

| ID | Decision | Status |
|---|---|---|
| [D-1](0001-agpl-license-and-no-code-contributions.md) | AGPL-3.0-only license and no code contributions | accepted |
| [D-3](0003-group-of-equal-members.md) | Group of equal members | accepted |
| [D-4](0004-own-tls-instead-of-vpn.md) | Own TLS instead of overlay VPN | accepted |
| [D-5](0005-home-network-and-away-tunnel.md) | Home network and away tunnel | accepted |
| [D-6](0006-mac-linux-sync-and-iphone-button.md) | Mac, Linux sync and iPhone button | partly replaced by [D-128](0128-phone-button-swaps-clipboards.md) |
| [D-7](0007-console-without-a-desktop.md) | Console without a desktop | accepted |
| [D-8](0008-repository-in-english-only.md) | Repository in English only | accepted |
| [D-9](0009-computer-pairing-with-cpace.md) | Computer pairing with CPace | accepted |
| [D-11](0011-one-advertised-port.md) | One advertised port | partly replaced by [D-80](0080-every-phone-joins-through-its-app.md) |
| [D-12](0012-own-mdns-responder-on-linux.md) | Own mDNS responder on Linux | accepted |
| [D-14](0014-hybrid-clock-and-event-age.md) | Hybrid clock and event age | accepted |
| [D-15](0015-macos-launchdaemon-and-pasteboard-agent.md) | macOS LaunchDaemon and pasteboard LaunchAgent | accepted |
| [D-16](0016-desktop-clipboard-in-pure-go.md) | Desktop clipboard in pure Go | accepted |
| [D-17](0017-console-paste-single-line-default.md) | Console paste single-line default | accepted |
| [D-18](0018-secrets-restricted-by-control-socket.md) | Secrets restricted by control socket | accepted |
| [D-21](0021-own-clipboard-text-apart-from-group.md) | Own clipboard text apart from group state | accepted |
| [D-22](0022-secret-travels-in-hello-as-mark.md) | Secret travels in hello as mark | accepted |
| [D-24](0024-local-durations-count-sleep.md) | Local durations count sleep | accepted |
| [D-25](0025-hybrid-clock-mark-ahead.md) | Hybrid clock mark ahead | accepted |
| [D-27](0027-engine-remembers-secrets-for-12-hours.md) | Engine remembers secrets for 12 hours | accepted |
| [D-28](0028-watchers-and-deliberate-actions.md) | Watchers and deliberate actions | accepted |
| [D-29](0029-certificates-checked-against-group-ca-start.md) | Certificates checked against group CA start | accepted |
| [D-30](0030-pairing-inside-tls-with-channel-binding.md) | Pairing inside TLS with channel binding | accepted |
| [D-31](0031-mdns-responder-does-not-probe.md) | mDNS responder does not probe names | partly replaced by [D-80](0080-every-phone-joins-through-its-app.md) |
| [D-32](0032-mac-browses-with-own-mdns-code.md) | Mac browses with own mDNS code | accepted |
| [D-33](0033-several-equal-admin-phones.md) | Several equal admin phones | accepted |
| [D-34](0034-signed-records-for-devices-and-revocations.md) | Signed records for devices and revocations | accepted |
| [D-35](0035-revoking-admin-keeps-admitted-devices.md) | Revoking an admin keeps admitted devices | accepted |
| [D-36](0036-computer-as-admin-on-request.md) | Computer as admin on request | accepted |
| [D-37](0037-windows-service-and-clipboard-agent.md) | Windows service and clipboard agent | accepted |
| [D-38](0038-wireguard-star-tunnel-away-from-home.md) | WireGuard star tunnel away from home | accepted |
| [D-39](0039-forwarder-for-carrier-grade-nat.md) | Forwarder for carrier-grade NAT | partly replaced by [D-75](0075-servers-hold-almost-nothing.md) |
| [D-40](0040-blocked-networks-amneziawg-and-vless.md) | Blocked networks with AmneziaWG and VLESS | partly replaced by [D-87](0087-phones-run-rust-tunnel.md) |
| [D-41](0041-phones-keep-tunnel-inside-app.md) | Phones keep tunnel inside the app | accepted |
| [D-42](0042-esp32-stays-on-home-network.md) | ESP32 stays on the home network | accepted |
| [D-43](0043-joining-away-from-the-group.md) | Joining away from the group | accepted |
| [D-44](0044-computer-keys-in-tpm-or-file.md) | Computer keys in TPM, Secure Enclave or file | accepted |
| [D-45](0045-sync-away-from-home-by-user.md) | Sync away from home turned on by user | partly replaced by [D-82](0082-sync-away-from-home-consent.md) |
| [D-47](0047-optional-offline-key-attestation.md) | Optional offline key attestation | accepted |
| [D-48](0048-zx-spectrum-next-through-raspberry-pi.md) | ZX Spectrum Next through its Raspberry Pi | accepted |
| [D-49](0049-no-gateway-or-plain-tier.md) | No gateway or plain tier | accepted |
| [D-50](0050-operating-system-apart-from-role.md) | Operating system apart from role | partly replaced by [D-89](0089-one-member-role-with-capabilities.md) |
| [D-51](0051-admin-cas-in-computer-created-groups.md) | Admin CAs in computer-created groups | accepted |
| [D-52](0052-groups-upgraded-in-place.md) | Groups upgraded in place | accepted |
| [D-54](0054-admin-remote-paste.md) | Admin remote paste | accepted |
| [D-55](0055-each-device-has-one-sync-switch.md) | Each device has one sync switch | accepted |
| [D-56](0056-syncing-images-files-and-folders.md) | Syncing images, files and folders | accepted |
| [D-57](0057-large-content-fetched-outside-events.md) | Large content fetched outside events | accepted |
| [D-58](0058-images-and-files-protection.md) | Images and files use text protection | partly replaced by [D-84](0084-end-to-end-sealed-copies.md) |
| [D-59](0059-remote-paste-is-opt-in.md) | Remote paste is opt-in on each device | partly replaced by [D-152](0152-everything-on-when-a-device-joins.md) |
| [D-61](0061-service-reaches-only-group-servers.md) | Service reaches only group servers | accepted |
| [D-62](0062-separate-control-and-admin-sockets.md) | Separate control and admin sockets | accepted |
| [D-63](0063-mdns-publishing-only-on-group-networks.md) | mDNS publishing only on group networks | accepted |
| [D-65](0065-several-hubs-in-user-order.md) | Several hubs in user order | partly replaced by [D-96](0096-computers-before-phones-as-hubs.md) |
| [D-66](0066-group-key-level.md) | Group key level | partly replaced by [D-151](0151-best-key-store-and-no-file-key-admins.md) |
| [D-67](0067-server-credentials-instead-of-group-records.md) | Server credentials instead of group records | accepted |
| [D-68](0068-open-blind-relay-at-cbb-tools.md) | Open blind relay at cbb.tools | accepted |
| [D-69](0069-offline-signed-releases.md) | Offline-signed releases | accepted |
| [D-70](0070-offline-and-strict-key-attestation.md) | Offline and strict key attestation | accepted |
| [D-71](0071-quick-actions-on-device-itself.md) | Quick actions turned on on device itself | partly replaced by [D-152](0152-everything-on-when-a-device-joins.md) |
| [D-72](0072-collections-belong-to-each-app.md) | Collections belong to each app installation | accepted |
| [D-73](0073-no-iphone-hub-network-extension.md) | No iPhone hub as Network Extension | accepted |
| [D-74](0074-encrypted-iphone-push-notifications.md) | Encrypted iPhone push notifications | accepted |
| [D-75](0075-servers-hold-almost-nothing.md) | Servers learn little and hold almost nothing | accepted |
| [D-76](0076-official-builds-by-release-signatures.md) | Official builds told apart by release signatures | accepted |
| [D-77](0077-protocol-document-under-cc-by.md) | Protocol document under CC BY 4.0 | accepted |
| [D-78](0078-no-app-store-additional-permission.md) | No additional permission for app stores | accepted |
| [D-79](0079-rootless-linux-install.md) | Rootless Linux install | accepted |
| [D-80](0080-every-phone-joins-through-its-app.md) | Every phone joins through its app | accepted |
| [D-81](0081-remote-paste-on-zx-spectrum-next.md) | Remote paste on ZX Spectrum Next | accepted |
| [D-82](0082-sync-away-from-home-consent.md) | Consent once for sync away from home | partly replaced by [D-152](0152-everything-on-when-a-device-joins.md) |
| [D-83](0083-device-leaves-group-by-itself.md) | Device leaves its group by itself | partly replaced by [D-153](0153-device-that-leaves-goes-from-every-list.md) |
| [D-84](0084-end-to-end-sealed-copies.md) | End-to-end sealed copies | accepted |
| [D-85](0085-one-clipboard-rule-and-live-window.md) | One clipboard rule and live window | accepted |
| [D-86](0086-phones-run-rust-core-member.md) | Phones run the Rust core member | accepted |
| [D-87](0087-phones-run-rust-tunnel.md) | Phones run the Rust tunnel | accepted |
| [D-88](0088-computers-run-rust-cbb-service.md) | Computers run the Rust cbb service | accepted |
| [D-89](0089-one-member-role-with-capabilities.md) | One member role with capabilities | accepted |
| [D-90](0090-rights-from-admin-key-alone.md) | Rights come from admin key alone | accepted |
| [D-91](0091-vless-xhttp-transport-only.md) | VLESS uses XHTTP transport only | accepted |
| [D-92](0092-compatibility-from-0-6-on.md) | Compatibility from 0.6 on | partly replaced by [D-131](0131-preliminary-0-6-format-and-promises.md) |
| [D-93](0093-go-programs-without-rust-core.md) | Go programs carry no Rust core | accepted |
| [D-94](0094-aurora-app-admin-pin.md) | Aurora app admin PIN | accepted |
| [D-95](0095-phone-joins-as-member-first.md) | Phone joins as member first | accepted |
| [D-96](0096-computers-before-phones-as-hubs.md) | Computers before phones as hubs | accepted |
| [D-97](0097-system-prompt-for-admin-actions.md) | System prompt for admin actions | accepted |
| [D-100](0100-strict-cbor-for-messages-and-records.md) | Strict CBOR for messages and records | partly replaced by [D-131](0131-preliminary-0-6-format-and-promises.md) |
| [D-101](0101-device-and-group-ids-from-keys.md) | Device and group IDs from keys | accepted |
| [D-102](0102-admin-admission-never-widens-rights.md) | Admin admission never widens rights | partly replaced by [D-112](0112-ordinary-and-guarded-small-devices.md) |
| [D-103](0103-conflicting-takeover-claims-stop-group.md) | Conflicting takeover claims stop the group | accepted |
| [D-104](0104-record-set-ceilings-and-working-limits.md) | Record set ceilings and working limits | partly replaced by [D-113](0113-record-set-ceilings-without-working-limits.md) |
| [D-105](0105-members-have-no-certificates.md) | Members have no certificates | accepted |
| [D-106](0106-servers-use-period-credentials-only.md) | Servers use period credentials only | accepted |
| [D-107](0107-small-device-grants.md) | Small device grants | partly replaced by [D-112](0112-ordinary-and-guarded-small-devices.md) |
| [D-108](0108-signed-commands-with-rights-only.md) | Signed commands with rights only | partly replaced by [D-112](0112-ordinary-and-guarded-small-devices.md) |
| [D-109](0109-invitation-not-a-secret.md) | Invitation is not a secret | accepted |
| [D-110](0110-servers-do-not-talk.md) | Servers do not talk to each other | accepted |
| [D-111](0111-shared-device-through-small-group.md) | Shared device through a small group | accepted |
| [D-112](0112-ordinary-and-guarded-small-devices.md) | Ordinary and guarded small devices | accepted |
| [D-113](0113-record-set-ceilings-without-working-limits.md) | Record set ceilings without working limits | accepted |
| [D-114](0114-three-admin-power-sets.md) | Three sets of admin powers | accepted |
| [D-115](0115-removed-device-id-stays-taken.md) | Removed device ID stays taken | accepted |
| [D-116](0116-core-time-constants.md) | Core time constants | accepted |
| [D-117](0117-root-change-by-recovery-key-only.md) | Root change by recovery key only | accepted |
| [D-118](0118-computer-admin-key-offered-at-pairing.md) | Computer admin key offered at pairing | accepted |
| [D-119](0119-new-device-dials-admin-at-home.md) | New device dials admin at home | accepted |
| [D-120](0120-home-window-pairing.md) | Home window pairing | accepted |
| [D-121](0121-pinned-forwarders-server-faces-and-relays.md) | Pinned forwarders, server faces and relays | accepted |
| [D-122](0122-away-sync-in-0-6-groups.md) | Away sync only in 0.6 groups | accepted |
| [D-123](0123-phone-before-0-6-at-home.md) | Phone in pre-0.6 group syncs at home | accepted |
| [D-125](0125-phone-root-recovery-while-in-group.md) | Phone root recovery while in group | accepted |
| [D-126](0126-groups-0-6-only-on-phones.md) | Groups are 0.6 only on phones | partly replaced by [D-161](0161-first-start-erases-a-group-of-0-6.md) |
| [D-127](0127-yubikey-recovery-key-slot-rules.md) | YubiKey recovery key slot rules | accepted |
| [D-128](0128-phone-button-swaps-clipboards.md) | Phone button swaps clipboards | accepted |
| [D-129](0129-copy-lifetimes-set-by-group.md) | Copy lifetimes set by the group | accepted |
| [D-130](0130-code-of-0-5-removed.md) | Code of 0.5 removed from every part | accepted |
| [D-131](0131-preliminary-0-6-format-and-promises.md) | Preliminary 0.6 format and promises | accepted |
| [D-132](0132-remote-paste-onto-phone-waits.md) | Remote paste onto phone waits for 0.7 | accepted |
| [D-133](0133-apps-termbase-checked-in-ci.md) | Apps termbase checked in CI | accepted |
| [D-134](0134-hub-is-never-a-phone.md) | Hub is never a phone | accepted |
| [D-135](0135-apps-use-app-api-only.md) | Apps use the app API only | accepted |
| [D-136](0136-small-device-first-grant-risk.md) | Small device first grant risk | accepted |
| [D-137](0137-admin-confirmation-lasts-30-seconds.md) | Admin confirmation lasts 30 seconds | accepted |
| [D-139](0139-refused-command-reason-catalogue.md) | Refused command reason catalogue | accepted |
| [D-140](0140-watch-as-device-signing-on-wrist.md) | Watch as device signing on the wrist | partly replaced by [D-160](0160-the-core-stands-on-the-bus.md) |
| [D-141](0141-new-admin-key-and-removed-leave.md) | New admin key and removed device leaves | accepted |
| [D-142](0142-phone-offers-admin-key-on-join.md) | Phone offers admin key on join | accepted |
| [D-143](0143-release-publishes-through-store-apis.md) | Release publishes through store APIs | accepted |
| [D-144](0144-watch-makes-new-admin-key.md) | Watch makes new admin key again | partly replaced by [D-160](0160-the-core-stands-on-the-bus.md) |
| [D-145](0145-apple-watch-confirms-root-signing.md) | Apple Watch confirms root signing | partly replaced by [D-156](0156-watch-passcode-for-each-action.md) |
| [D-146](0146-watch-reaches-group-over-https.md) | Watch reaches group over HTTPS | accepted |
| [D-147](0147-project-servers-in-build-settings-only.md) | Project servers in build settings only | accepted |
| [D-148](0148-no-role-in-invitations.md) | No role in invitations | partly replaced by [D-151](0151-best-key-store-and-no-file-key-admins.md) |
| [D-149](0149-plain-wireguard-on-hubs-by-default.md) | Plain WireGuard on hubs by default | accepted |
| [D-150](0150-hubs-known-with-everywhere-off.md) | Hubs known with sync over the internet off | accepted |
| [D-151](0151-best-key-store-and-no-file-key-admins.md) | Best key store and no file-key admins | accepted |
| [D-152](0152-everything-on-when-a-device-joins.md) | Everything on when a device joins | accepted |
| [D-153](0153-device-that-leaves-goes-from-every-list.md) | Device that leaves goes from every list | accepted |
| [D-154](0154-whoever-has-the-camera-scans.md) | Whoever has the camera scans | accepted |
| [D-155](0155-watch-joins-as-a-device-without-a-camera.md) | Watch joins as a device without a camera | accepted |
| [D-156](0156-watch-passcode-for-each-action.md) | Watch passcode for each action | accepted |
| [D-157](0157-one-app-state-from-the-scenario.md) | One app state from the scenario | accepted |
| [D-158](0158-restore-a-group-without-joining.md) | Restore a group with its recovery key without joining | accepted |
| [D-159](0159-every-computer-is-a-hub-by-its-setting.md) | Every computer is a hub by its own setting | accepted |
| [D-160](0160-the-core-stands-on-the-bus.md) | The core stands on the Ciphered Private Bus | accepted |
| [D-161](0161-first-start-erases-a-group-of-0-6.md) | The first start erases a group of 0.6 | accepted |
| [D-162](0162-cbb-helper-moves-to-rust.md) | cbb-helper moves to Rust, step by step | accepted |
| [D-163](0163-main-device-closes-the-group.md) | Main device closes the group and stays in it | accepted |

## Replaced decisions

Kept so that the code, the changelog and older documents that cite them still make sense.

| ID | Decision | Status |
|---|---|---|
| [D-2](0002-go-language.md) | Go language | replaced by [D-88](0088-computers-run-rust-cbb-service.md) |
| [D-10](0010-iphone-name-constrained-ca.md) | iPhone name-constrained CA | replaced by [D-80](0080-every-phone-joins-through-its-app.md) |
| [D-13](0013-only-linux-members-hold-cbb-local.md) | Only Linux members hold cbb.local | replaced by [D-53](0053-cbb-local-held-by-ca-member.md) |
| [D-19](0019-last-writer-wins-group-state.md) | Last-writer-wins group state | replaced by [D-85](0085-one-clipboard-rule-and-live-window.md) |
| [D-20](0020-rejoin-window-on-local-sign.md) | Rejoin window on local sign | replaced by [D-85](0085-one-clipboard-rule-and-live-window.md) |
| [D-23](0023-revoking-linux-member-replaces-cas.md) | Revoking Linux member replaces both CAs | replaced by [D-51](0051-admin-cas-in-computer-created-groups.md) |
| [D-26](0026-iphone-pairing-over-http-profile.md) | iPhone pairing over HTTP profile | replaced by [D-80](0080-every-phone-joins-through-its-app.md) |
| [D-46](0046-macs-listen-on-member-port.md) | Macs listen on the member port | replaced by [D-50](0050-operating-system-apart-from-role.md) |
| [D-53](0053-cbb-local-held-by-ca-member.md) | cbb.local held by member with iPhone CA | replaced by [D-80](0080-every-phone-joins-through-its-app.md) |
| [D-60](0060-freezing-and-removing-admins.md) | Freezing and removing admins | replaced by [D-148](0148-no-role-in-invitations.md) |
| [D-64](0064-phone-as-hub-while-app-open.md) | Phone as hub while app is open | replaced by [D-134](0134-hub-is-never-a-phone.md) |
| [D-124](0124-watch-device-id-without-wrist-signing.md) | Watch device ID without wrist signing | replaced by [D-140](0140-watch-as-device-signing-on-wrist.md) |
| [D-138](0138-root-leaves-removing-other-devices.md) | Root leaves after removing other devices | replaced by [D-163](0163-main-device-closes-the-group.md) |
