# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""Talks to the hub's server that an installer set up, as the CBB service does.

    sudo -u cbb python3 .github/hubserver.py /run/cbb-hub.sock [closed]
    python3 .github/hubserver.py SOCKET refused

The first starts a server on a free port of the loopback address, checks that
it answers there with the key it named, and has it erase its folder; with
"closed" the server must say that the files of others are out of its reach.
The second checks that a user other than the service's gets nothing. The
frames are those of docs/mailbox-hub.md.
"""

import hashlib
import socket
import ssl
import struct
import sys

START = b"\xa4\x00\x01\x01\x6b127.0.0.1:0\x04\x58\x20" + bytes(32) + b"\x05\x01"
ERASE = b"\xa1\x00\x07"
ERASED = b"\xa1\x00\x08"


def connect(path):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(60)
    s.connect(path)
    return s


def exactly(s, n):
    got = b""
    while len(got) < n:
        more = s.recv(n - len(got))
        if not more:
            raise EOFError(f"the connection ended after {len(got)} of {n} bytes")
        got += more
    return got


def frame(s):
    return exactly(s, *struct.unpack(">I", exactly(s, 4)))


def say(s, body):
    s.sendall(struct.pack(">I", len(body)) + body)


def public_key(cert):
    """The SubjectPublicKeyInfo of a certificate in DER (RFC 5280, 4.1)."""

    def element(at):
        """Where the content of the element at `at` begins, and its end."""
        size, begin = cert[at + 1], at + 2
        if size & 0x80:
            begin += size & 0x7F
            size = int.from_bytes(cert[at + 2 : begin], "big")
        return begin, begin + size

    at = element(element(0)[0])[0]  # Certificate, TBSCertificate
    # The version, the serial number, the algorithm, the issuer, the dates and the name.
    for _ in range(6):
        at = element(at)[1]
    return cert[at : element(at)[1]]


def refused(path):
    try:
        s = connect(path)
        say(s, START)
        got = s.recv(1)
    except OSError as e:
        print(f"refused: {e}")
        return
    if got:
        sys.exit("a user other than the service's was served")
    print("refused: the connection ended")


def served(path, closed):
    s = connect(path)
    say(s, START)
    ready = frame(s)
    # {0: 3, 1: port, 2: the hash of the key, 3: whether it is closed}
    if not ready.startswith(b"\xa4\x00\x03\x01\x19"):
        sys.exit(f"no server: {ready!r}")
    port = struct.unpack(">H", ready[5:7])[0]
    if closed and ready[-2:] != b"\x03\x01":
        sys.exit("the server is not closed to the files of others")
    # The Mac's own Python has no TLS 1.3, and the server nothing else.
    if ssl.HAS_TLSv1_3:
        # A device knows a hub by the hash of its key, not by a CA.
        cert = ssl.PEM_cert_to_DER_cert(ssl.get_server_certificate(("127.0.0.1", port), timeout=60))
        if hashlib.sha256(public_key(cert)).digest() != ready[10:42]:
            sys.exit(f"another server answers on port {port}")
        print(f"serves on port {port} with its key")
    else:
        socket.create_connection(("127.0.0.1", port), 60).close()
        print(f"serves on port {port}")
    s.shutdown(socket.SHUT_WR)
    while s.recv(4096):
        pass
    s = connect(path)
    say(s, ERASE)
    if frame(s) != ERASED:
        sys.exit("the server did not erase its folder")
    print("erased")


if __name__ == "__main__":
    how = sys.argv[2:]
    if how == ["refused"]:
        refused(sys.argv[1])
    else:
        served(sys.argv[1], how == ["closed"])
