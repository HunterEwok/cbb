<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Versions and compatibility

For users and administrators checking which releases of Connect Beyond Borders work together in
one group and what updates preserve. For architectural rationale, see
[Decisions](../decisions/README.md) (D-131); for normative wire rules, see [Protocol](../protocol.md).

## Group release compatibility

Every device in a group must run the same release (D-131). Interoperability across different
releases is not guaranteed while the wire format and record rules remain preliminary.

| Group configuration | Supported |
|---|---|
| All devices on the same release | Yes |
| Devices on different releases in one group | Not guaranteed; update all devices to the same release |
| Group created on 0.6 or earlier, upgraded to 0.7 | No: 0.7 erases it unread at its first start (D-161); make the group anew |

## Version numbers

Releases follow [Semantic Versioning](https://semver.org/). Prior to 1.0.0, minor versions (such
as `0.6.0`) introduce features or format changes, and patch versions (such as `0.6.1`) contain
fixes only. Security fixes ship in the latest release only ([SECURITY.md](../../SECURITY.md)).

### Format identifiers

| What | Identifier | Specification |
|---|---|---|
| Cipher suite of the bus | `0x0003` | [On the bus](../bus.md) |
| Messages between devices | version 1 | [On the bus](../bus.md#messages) |
| Signed release files | `v` 1 | [Protocol](../protocol.md), section 16 |

## Updating a group

Update every device in your group to the same release. Computers and small devices update with
`cbb update` or the daily update timer; phones and tablets update from their app store or release
APK ([Installing](../guide/install.md#updating)).

Within a compatible release series, an update preserves keys, settings, and group membership. If an
updated computer service fails to report the new version within 1 minute, `cbb update` rolls back
to the previous binaries automatically.

## Groups from 0.6 or earlier

0.7 reads no group of an earlier release. At its first start a device erases the folder of that
group unread, keeps its own settings, and is in no group (D-161). Make the group anew on one device
and add each device again ([Quick start](../guide/quickstart.md) or
[Without the app](../guide/without-app.md)).

## Automated compatibility checks

- **Release signatures**: Every release is signed; devices install only verified releases and
  reject downgrades ([Protocol](../protocol.md), section 16).
