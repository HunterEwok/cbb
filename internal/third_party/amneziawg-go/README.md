# amneziawg-go

The WireGuard implementation behind the tunnel (`device`, `conn`, `tun`, `ipc` and the
packages they import), copied from the module
[`github.com/amnezia-vpn/amneziawg-go/v3`](https://github.com/amnezia-vpn/amneziawg-go)
v3.1.20261116 (module checksum
`h1:/LZYudfChLgd1qmfKR9gaNg1z4xBW9hyS+Ij0MJNVzo=`). `go.mod` at the repository root
replaces the module with this copy. Only the packages the tunnel builds on some system are
here, without their tests. `go.mod` keeps the module's path but requires only what these
packages import, at the versions the root module selects: the module's own list named older
versions that never reach the build, and scanners that read every `go.mod` took them for ours.

Two changes. In `conn/mark_unix.go`, `SetMark` passes the mark's four bytes to
`setsockopt` instead of converting the `uint32` to `int`, a conversion that code scanning
flags because it can wrap on 32-bit systems (cbb sets no mark). In `conn/bind_std.go`,
`Open` keeps the port the IPv4 socket got when the IPv6 listen fails: upstream takes the
failed listen's port 0, so on a host without IPv6 the device's next rebind, which a netstack
device's own "up" event can cause right after `listen_port` is set, listened on a random
port and a hub heard no client (`TestBindKeepsItsPort`). The same fix was offered upstream
as amnezia-vpn/amneziawg-go#148, closed without an answer.

The code is under the MIT license in [LICENSE](LICENSE), not under the AGPL; the files keep
their original copyright notices, moved into line comments at the top, and the files that
had none got a line that points to LICENSE. cbb release archives carry this notice.

To update it, copy the same packages of a newer version over these, without `_test.go`
files, apply the changes again unless upstream fixed them (then remove the copy and the
`replace`), record the version and checksum here, keep `go.mod` to the imports at the
root's versions, and run the tests.
