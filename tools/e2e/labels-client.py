#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
"""A program that is not CBB's own, for tools/e2e/labels.sh.

  labels-client.py [--become LABEL] api    asks the service's app API for its status
  labels-client.py [--become LABEL] offer  offers to take remote pastes and quick actions,
                                           and stays until its standard input ends
  labels-client.py debug PID               attaches to a process as its debugger

--become gives the program LABEL itself first, as AppArmor lets it. Each prints
the label it runs with, then what came of it.
"""

import ctypes
import json
import os
import socket
import struct
import sys

CONTROL = "/run/cbb/control.sock"
API = 1
PTRACE_ATTACH = 16
PTRACE_DETACH = 17


def own_label(path="/proc/self/attr/current"):
    with open(path, encoding="utf-8") as f:
        return f.read().strip("\0\n")


def connect():
    conn = socket.socket(socket.AF_UNIX)
    conn.settimeout(60)
    conn.connect(CONTROL)
    return conn


def api():
    """Sends Request{api: 1, id: 9, engine_status: {}} (api/proto, envelope.proto)."""
    request = bytes([1 << 3, API, 2 << 3, 9, 4 << 3 | 2, 0])
    conn = connect()
    conn.sendall(struct.pack(">I", len(request)) + request)
    r = conn.makefile("rb")
    size = struct.unpack(">I", r.read(4))[0]
    answer = r.read(size)
    return "refused" if b"api/client" in answer else "answered"


def offer():
    conn = connect()
    args = {"inject": "tmux", "act": True, "paste_only": True}
    conn.sendall(json.dumps({"op": "watch", "args": args}).encode() + b"\n")
    answer = json.loads(conn.makefile("rb").readline())
    if "ok" not in answer:
        return f"error: {answer}"
    print("connected", flush=True)
    sys.stdin.read()
    return "done"


def debug(pid):
    libc = ctypes.CDLL(None, use_errno=True)
    if libc.ptrace(PTRACE_ATTACH, pid, None, None) != 0:
        return f"refused: {os.strerror(ctypes.get_errno())}"
    os.waitpid(pid, 0)
    libc.ptrace(PTRACE_DETACH, pid, None, None)
    return "attached"


def main(args):
    if args[:1] == ["--become"]:
        try:
            with open("/proc/self/attr/current", "w", encoding="utf-8") as f:
                f.write("changeprofile " + args[1])
        except OSError as e:
            print(f"no label: {e}")
            return
        args = args[2:]
    print(own_label(), flush=True)
    if args[0] == "debug":
        print(debug(int(args[1])))
    else:
        print({"api": api, "offer": offer}[args[0]]())


main(sys.argv[1:])
