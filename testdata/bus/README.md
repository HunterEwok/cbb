# Test data of the bus

## The messages

`state.json` holds examples of what a device says of itself (docs/bus-exchange.md, "The state of a device"):
`message` in hex, and either what a reader finds in it or the field it refuses the message for
(`refused`). Every reader of the messages has to agree with them.

`recognition.json` holds the return secrets of given recovery keys, the keys, marks and proofs of given
secrets (docs/bus.md, "The local secret"), and proofs that fit nothing. A program apart from the core made it, in Python with `hmac` and
`hashlib` alone. Every secret in it is a counted row of bytes and protects nothing.

## The test group

`group-of-four.bin` holds the records of a group of four devices of cipher suite 0x0003: the host
(device 0), two members with their keys in the records (devices 1 and 2) and a member whose key is held
outside (device 3). The tests of the core, the engine, the service and the apps' library start their
devices from it, in epoch 2 of the group and before any session of that epoch.

`core/tests/group_of_four.rs` makes the group as the devices of a person do: the host creates it, the others
join one by one, and the owner key changes twice. Its random values come from a seed, so it is the same at
each run, and the test compares it with the file. After a change of the bus that makes it another one, write
it anew:

```sh
CBB_WRITE_GROUP_OF_FOUR=1 cargo test -p cbb-core --all-features --test group_of_four
```

`group-of-four-rc2.bin` is the same group as version 1.0.0-rc.2 of the bus left it after a minute of its first
session, with the records of that session. `core/tests/troubles.rs` starts the devices from it; nothing makes it
anew.

The file begins with the IDs of the four devices, 32 bytes each. Then come the records of the bus, each with
the device (1 byte), the kind (1 byte), the index (4 bytes), the length (4 bytes) and the bytes; numbers are
big-endian. The keys of the group owner are not in it: `core/tests/group/owner.rs` makes them from repeated
bytes. No key of the test group protects anything.
