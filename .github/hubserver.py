# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""Talks to the hub's server that an installer set up, as the CBB service does.

    sudo -u cbb python3 .github/hubserver.py /run/cbb-hub.sock [closed]
    python3 .github/hubserver.py SOCKET refused

The first starts a server on a free port of the loopback address, checks that
it answers there, and has it erase its folder; with "closed" the server must
say that the files of others are out of its reach. The second checks that a
user other than the service's gets nothing. The frames are those of
docs/mailbox-hub.md.
"""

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
    with socket.create_connection(("127.0.0.1", port), 60) as tcp:
        # The Mac's own Python has no TLS 1.3, and the server nothing else.
        if ssl.HAS_TLSv1_3:
            ctx = ssl.create_default_context()
            ctx.check_hostname = False
            ctx.verify_mode = ssl.CERT_NONE
            with ctx.wrap_socket(tcp) as tls:
                print(f"serves on port {port} with {tls.version()}")
        else:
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
