#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
"""Tries cbb-owner-key on a real Mac. Not for main.

  python3 check/owner-key/try.py build    builds and signs (ad hoc) everything
  python3 check/owner-key/try.py quiet    what needs nobody
  python3 check/owner-key/try.py          what needs the person at the Mac

The keys it makes are trial keys: the chip keeps nothing of them, and their
references go with the program's memory; no file has one. The results are in
/tmp/cbb-owner-key/results.txt.
"""
import base64, json, os, platform, queue, socket, struct, subprocess, sys, threading, time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = "/tmp/cbb-owner-key"
PROGRAM = f"{OUT}/cbb-owner-key"
CHECK = f"{OUT}/target/release/check-signature"


def note(line):
    print(line, flush=True)
    with open(f"{OUT}/results.txt", "a") as f:
        f.write(line + "\n")


class Program:
    def __init__(self, *before):
        self.p = subprocess.Popen([*before, PROGRAM], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.answers, self.number = queue.Queue(), 0
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        while True:
            head = self.p.stdout.read(4)
            if len(head) < 4:
                return self.answers.put(None)
            self.answers.put(json.loads(self.p.stdout.read(struct.unpack(">I", head)[0])))

    def send(self, do, **more):
        if do != "cancel":
            self.number += 1
        body = json.dumps({"id": self.number, "do": do, **more}).encode()
        self.p.stdin.write(struct.pack(">I", len(body)) + body)
        self.p.stdin.flush()

    def answer(self, seconds=120):
        """The answer, None when the program ended, "silent" when none came."""
        try:
            return self.answers.get(timeout=seconds)
        except queue.Empty:
            return "silent"

    def ask(self, do, seconds=120, **more):
        began = time.monotonic()
        try:
            self.send(do, **more)
        except BrokenPipeError:
            return None, 0
        a = self.answer(seconds)
        return a, time.monotonic() - began

    def sign(self, key, message, reason, again=False, seconds=120):
        return self.ask("sign", seconds, key=key, bytes=b64(message), reason=reason, ask_again=again)

    def end(self):
        try:
            self.p.stdin.close()
        except BrokenPipeError:
            pass
        return self.p.wait(10)


def b64(b):
    return base64.b64encode(b).decode()


def short(a):
    if not isinstance(a, dict):
        return str(a)
    return json.dumps({k: (v if k in ("outcome", "cause") else f"{len(base64.b64decode(v))} bytes") for k, v in a.items() if k != "id"})


def bus(public, message, a):
    if not isinstance(a, dict) or a.get("outcome") != "done":
        return f"no signature: {short(a)}"
    names = []
    for name, data in (("public", base64.b64decode(public)), ("message", message), ("signature", base64.b64decode(a["signature"]))):
        names.append(f"{OUT}/{name}")
        with open(names[-1], "wb") as f:
            f.write(data)
    return subprocess.run([CHECK, *names], capture_output=True, text=True).stdout.strip()


def build():
    os.makedirs(OUT, exist_ok=True)
    subprocess.run(["sh", "packaging/macos/owner-key.sh", platform.machine(), OUT], cwd=ROOT, check=True)
    subprocess.run(["sh", "packaging/macos/sign.sh", "-", PROGRAM], cwd=ROOT, check=True)
    subprocess.run(["cargo", "build", "--release", "--target-dir", f"{OUT}/target"], cwd=f"{ROOT}/check/owner-key", check=True)
    subprocess.run([CHECK], check=True)


def quiet():
    chip = subprocess.run(["sysctl", "-n", "machdep.cpu.brand_string"], capture_output=True, text=True).stdout.strip()
    note(f"== quiet: macOS {platform.mac_ver()[0]}, {chip}")
    p = Program()
    for _ in range(3):
        a, t = p.ask("make")
        note(f"make: {short(a)}, {t:.3f} s")
    if not isinstance(a, dict) or a["outcome"] != "done":
        return p.end()
    good = base64.b64decode(a["key"])
    bad = {
        "one bit changed at the end": good[:-1] + bytes([good[-1] ^ 1]),
        "one bit changed in the middle": good[: len(good) // 2] + bytes([good[len(good) // 2] ^ 1]) + good[len(good) // 2 + 1 :],
        "cut short": good[:-1],
        "empty": b"",
        "noise": bytes(range(256)),
    }
    for name, key in bad.items():
        # A question that comes anyway is taken away at once.
        p.send("sign", key=b64(key), bytes=b64(b"x"), reason="try a key that is broken (nothing to do)", ask_again=True)
        a = p.answer(1.5)
        if a == "silent":
            p.send("cancel")
            a = f"the person was asked; cancelled: {short(p.answer(10))}"
        else:
            a = short(a)
        note(f"a reference that is {name}: {a}")
    note(f"end: status {p.end()}")


def person():
    note(f"\n== with the person: {time.strftime('%F %T')}")
    big = os.urandom(65536)
    p = Program()
    a, _ = p.ask("make")
    key, public = a["key"], a["public_key"]
    print("\n[1/5] Touch the sensor.")
    s, t = p.sign(key, big, "sign trial 1")
    note(f"1. first signature, 64 KiB: {short(s)}, {t:.1f} s; {bus(public, big, s)}")
    s, t = p.sign(key, b"small", "sign without a question")
    note(f"1. second within the time (no question if under 1 s): {short(s)}, {t:.2f} s; {bus(public, b'small', s)}")
    k = base64.b64decode(key)
    broken = b64(k[: len(k) // 2] + bytes([k[len(k) // 2] ^ 1]) + k[len(k) // 2 + 1 :])
    s, t = p.sign(broken, b"x", "use a key of another chip (press Cancel)", seconds=30)
    note(f"1. a reference with one bit changed, within the time: {short(s)}, {t:.2f} s")
    print("\n[2/5] Hands off: a question comes and goes away by itself after 4 seconds.")
    p.send("sign", key=key, bytes=b64(b"x"), reason="show a question that goes away by itself", ask_again=True)
    a = p.answer(4)
    if a == "silent":
        began = time.monotonic()
        p.send("cancel")
        a = p.answer(10)
        note(f"2. asked again within the time, then cancelled: {short(a)}, {time.monotonic() - began:.2f} s")
    else:
        note(f"2. NO question within the time: {short(a)}")
    print("\n[3/5] Press Cancel in the question.")
    s, t = p.sign(key, b"x", "be refused: press Cancel", True)
    note(f"3. refused by the person: {short(s)}, {t:.1f} s")
    note(f"3. end of the requests: status {p.end()}")
    print("\n[4/5] Touch the sensor once more (the program was started anew).")
    p = Program()
    s, t = p.sign(key, b"again", "sign trial 2 after a new start")
    given = time.monotonic()
    note(f"4. after a new start, the same reference: {short(s)}, {t:.1f} s; {bus(public, b'again', s)}")
    print("      Wait 30 seconds, the program ends by itself.")
    a = p.answer(45)
    note(f"4. the program ended by itself: {a is None}, {time.monotonic() - given:.1f} s after the confirmation, status {p.end()}")
    print("\n[5/5] Through sudo and SSH: type the password of the Mac when asked; when a question comes, touch the sensor.")
    ways = [("sudo", ["sudo"])]
    with socket.socket() as c:
        c.settimeout(1)
        if c.connect_ex(("127.0.0.1", 22)) == 0:
            ways.append(("ssh", ["ssh", "-o", "NumberOfPasswordPrompts=1", "localhost"]))
        else:
            note("5. ssh: Remote Login is off here, not tried")
    if subprocess.run(["sudo", "-v"]).returncode != 0:
        ways = [w for w in ways if w[0] != "sudo"]
        note("5. sudo: no password given, not tried")
    for name, before in ways:
        p = Program(*before)
        s, t = p.sign(key, b"x", f"sign trial 3 through {name}", seconds=60)
        note(f"5. {name}, the same reference: {short(s)}, {t:.1f} s; {bus(public, b'x', s)}")
        m, t = p.ask("make", seconds=30)
        note(f"5. {name}, a new key: {short(m)}")
        try:
            p.end()
        except subprocess.TimeoutExpired:
            p.p.kill()
    for f in ("public", "message", "signature"):
        if os.path.exists(f"{OUT}/{f}"):
            os.remove(f"{OUT}/{f}")
    print(f"\nDone, thank you. The results: {OUT}/results.txt")


{"build": build, "quiet": quiet, "": person}[(sys.argv + [""])[1]]()
