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
(line 0), two members with their keys in the records (lines 1 and 2) and a member whose key is held
outside (line 3). The tests of the core start their devices from it, because CBB cannot create
a group yet. Every key in it is made from one repeated byte and protects nothing.

The bus writes such a file itself, for suite 0x0001 and its C interface
(`crates/cpb/src/device/unit_interface_group.rs`, which also describes the form). This one came from
the same test with the suite changed and the group owner's next key named, so that a test can close
the group, in a copy of the bus at the commit `Cargo.toml` names:

```sh
f=crates/cpb/src/device/unit_interface_group.rs
sed -i 's/feature = "suite-0x0001"/feature = "suite-0x0003"/
        s/CipherSuite::P256ChaCha20Poly1305Sha256/CipherSuite::from_value(3).unwrap()/
        s/TestGroup::new(SUITE, &members, u16::from(HOST))/&.naming_next_owner()/' $f
CPB_WRITE_GROUP_OF_FOUR=1 cargo test -p ciphered-private-bus --no-default-features \
  --features suite-0x0003,key-in-library --lib unit_interface_group
cp crates/cpb-ffi/testdata/group-of-four.bin …/testdata/bus/
```
