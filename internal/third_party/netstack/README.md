# netstack

The userspace network stack behind the tunnel's WireGuard device (gVisor's netstack as a
`tun.Device`, with dialers and listeners on it), copied from the package `tun/netstack` of
the module [`github.com/amnezia-vpn/amneziawg-go/v3`](https://github.com/amnezia-vpn/amneziawg-go)
v3.1.20261116 (module checksum
`h1:/LZYudfChLgd1qmfKR9gaNg1z4xBW9hyS+Ij0MJNVzo=`), which has it from wireguard-go.

Three changes: the notice at the top is in line comments, `Dial` parses the port with
`strconv.ParseUint` as 16 bits (the same check, in a form code scanning follows), and `Close` no longer closes the channel of outgoing packets. gVisor's channel
endpoint calls `WriteNotify` outside its lock, so a TCP worker could still send a packet,
such as a reset, after `Close`, and panic on the closed channel. A separate `closed` channel
now ends `Read` and `WriteNotify` instead.

The code is under the MIT license in [LICENSE](LICENSE), not under the AGPL; the file keeps
its original copyright notice. cbb release archives carry this notice.

To update it, copy `tun/netstack/tun.go` of a newer version over this one, apply the change
again unless upstream fixed it, record the version and checksum here, and run the tests.
