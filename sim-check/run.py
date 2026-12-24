#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""Runs the simulation of a group (docs/testing.md) for a long time, on every
processor and with the lowest priority: each planted bug must be caught, and
the code as it is must not fail. Everything is written under sim-check/work.

    sim-check/run.py          start, or watch what runs already
    sim-check/run.py stop     stop it
"""

import os
import re
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

from planted import PLANTED

HERE = Path(__file__).resolve().parent
WORK = HERE / "work"
TREE = WORK / "tree"
BUS = "core/src/bus"
LOG, PID, RESULT = WORK / "log.txt", WORK / "pid", WORK / "result.txt"
ONLY = os.environ.get("ONLY", "01 02 03 04 05 06 07 08 09 10 11 12 13 14 15 16 17 18 19 20 R1 R2 R3 R4 R5 R6 R7 P1 P2 P3").split()
LIMIT = int(os.environ.get("LIMIT", "2000"))
CLEAN = int(os.environ.get("CLEAN", "20000"))
PART = 8
SAY_EVERY = 10
FAILED = re.compile(r"^run (\d+): (.*)$", re.M)


def say(text):
    print(time.strftime("%H:%M:%S"), text, flush=True)


def result(text):
    say(text)
    with RESULT.open("a") as f:
        f.write(text + "\n")


def long(seconds):
    return f"{int(seconds) // 60} min {int(seconds) % 60:02} s"


def build(label, name):
    """Builds the simulation of TREE; the program is kept as `name`."""
    say(f"{label} building, about a minute ...")
    start = time.time()
    release = {"DEBUG_ASSERTIONS": "true", "OVERFLOW_CHECKS": "true"}
    env = dict(os.environ, CARGO_TARGET_DIR=str(WORK / "target"), CARGO_TERM_COLOR="never")
    env.update({f"CARGO_PROFILE_RELEASE_{k}": v for k, v in release.items()})
    command = ["cargo", "test", "--release", "--locked", "-p", "cbb-core", "--test", "simulation", "--no-run"]
    program = None
    with subprocess.Popen(command, cwd=TREE, env=env, stderr=subprocess.PIPE, text=True) as p:
        for line in p.stderr:
            if re.search(r"cbb-core|Finished|error|-->", line):
                say(f"{label}   {line.strip()}")
            if m := re.search(r"Executable .*simulation\.rs \((\S+)\)", line):
                program = TREE / m[1]
    if p.returncode or not program:
        sys.exit("the build failed")
    kept = WORK / name
    shutil.copy(program, kept)
    say(f"{label} built in {long(time.time() - start)}")
    return kept


class Part:
    """A few runs in one process with one thread."""

    def __init__(self, program, first, slot):
        self.first, self.slot, self.start, self.free = first, slot, time.time(), False
        self.path = WORK / f"part-{slot}.txt"
        env = dict(os.environ, CBB_SIM_FIRST=str(first), CBB_SIM_RUNS=str(PART))
        one = sorted(os.sched_getaffinity(0))[slot]
        with self.path.open("w") as out:
            self.process = subprocess.Popen(
                [program, "a_group", "--nocapture"], env=env, stdout=out, stderr=out,
                preexec_fn=lambda: os.sched_setaffinity(0, {one}),
            )

    def over(self):
        """Whether it ended. It counted one processor for its threads by now:
        from here on it may use any."""
        if not self.free and time.time() - self.start > 1:
            self.free = True
            try:
                for task in os.listdir(f"/proc/{self.process.pid}/task"):
                    os.sched_setaffinity(int(task), os.sched_getaffinity(0))
            except OSError:
                pass
        if time.time() - self.start > 1800:
            self.process.kill()
        return self.process.poll() is not None

    def failure(self):
        """The first run that failed, and why."""
        if self.process.returncode == 0:
            return None
        text = self.path.read_text(errors="replace")
        found = [(int(n), why) for n, why in FAILED.findall(text)]
        return min(found) if found else (self.first, f"ended with {self.process.returncode}: {text[-600:]}")


def runs(label, program, first, count, stop):
    """Makes the runs; with `stop` up to the first that fails. The failures."""
    slots = list(range(len(os.sched_getaffinity(0))))
    todo, going, failed, done = list(range(first, first + count, PART)), [], [], 0
    start = said = time.time()
    while todo or going:
        while todo and slots:
            going.append(Part(program, todo.pop(0), slots.pop()))
        for part in [p for p in going if p.over()]:
            if part not in going:
                continue  # an earlier failure of this round ended it
            going.remove(part)
            slots.append(part.slot)
            done += PART
            if failure := part.failure():
                failed.append(failure)
                say(f"{label} run {failure[0]} FAILS: {failure[1][:200]}")
                (WORK / f"failed-{program.name}-{failure[0]}.txt").write_bytes(part.path.read_bytes())
                if stop:
                    # Only an earlier number is of interest now.
                    todo = [n for n in todo if n < min(failed)[0]]
                    for later in [p for p in going if p.first > min(failed)[0]]:
                        later.process.kill()
                        later.process.wait()
                        going.remove(later)
                        slots.append(later.slot)
        if time.time() - said >= SAY_EVERY and (todo or going):
            said = time.time()
            speed = done / (said - start)
            left = long((count - done) / speed) if speed else "?"
            say(f"{label} {done} of {count} runs, {len(failed)} failed, {speed:.1f} runs/s, at most {left} more")
        time.sleep(0.1)
    return sorted(failed)


def work():
    os.nice(19)
    begun = time.time()
    RESULT.unlink(missing_ok=True)
    shutil.rmtree(TREE, ignore_errors=True)
    TREE.mkdir()
    archive = subprocess.run(["git", "archive", "HEAD"], cwd=HERE.parent, capture_output=True, check=True)
    subprocess.run(["tar", "x"], cwd=TREE, input=archive.stdout, check=True)
    head = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=HERE.parent, capture_output=True, text=True)
    planted = [p for p in PLANTED if p[0].split()[0] in ONLY]
    steps = len(planted) + 1
    result(f"commit {head.stdout.strip()}, {len(os.sched_getaffinity(0))} processors, {steps} steps")
    clean = build(f"[1/{steps}] the code as it is:", "clean")
    for step, (name, file, changes) in enumerate(planted, 1):
        label = f"[{step}/{steps}] bug {name}:"
        path = TREE / BUS / file
        before = path.read_text()
        after = before
        for old, new in changes:
            if after.count(old) != 1:
                sys.exit(f"{name}: the text to replace is there {after.count(old)} times")
            after = after.replace(old, new)
        path.write_text(after)
        program = build(label, "bug-" + re.sub(r"\W+", "-", name))
        path.write_text(before)
        start = time.time()
        failed = runs(label, program, 1, LIMIT, True)
        found = f"CAUGHT by run {failed[0][0]}: {failed[0][1][:300]}" if failed else f"not caught by {LIMIT} runs"
        result(f"{label} {found} ({long(time.time() - start)})")
    label = f"[{steps}/{steps}] the code as it is:"
    start = time.time()
    failed = runs(label, clean, 100_001, CLEAN, False)
    result(f"{label} {CLEAN} runs from 100001, {len(failed)} failed ({long(time.time() - start)})")
    for number, why in failed:
        result(f"    run {number}: {why[:400]}")
    result(f"DONE in {long(time.time() - begun)}")


def running():
    try:
        pid = int(PID.read_text())
        os.kill(pid, 0)
        return pid if b"run.py" in Path(f"/proc/{pid}/cmdline").read_bytes() else None
    except (OSError, ValueError):
        return None


def main():
    WORK.mkdir(exist_ok=True)
    pid = running()
    if sys.argv[1:] == ["stop"]:
        if pid:
            os.killpg(pid, signal.SIGTERM)
        return say("stopped" if pid else "nothing runs")
    if sys.argv[1:] == ["work"]:
        return work()
    if pid:
        say("it runs already, here is its log")
    else:
        with LOG.open("w") as log:
            command = [sys.executable, "-u", str(HERE / "run.py"), "work"]
            pid = subprocess.Popen(command, stdout=log, stderr=log, stdin=subprocess.DEVNULL, start_new_session=True).pid
        PID.write_text(str(pid))
        say("started; Ctrl-C ends only this view, the runs go on")
    with LOG.open() as log:
        try:
            while True:
                if text := log.read():
                    print(text, end="", flush=True)
                elif not alive(pid):
                    break
                time.sleep(0.5)
        except KeyboardInterrupt:
            return print("\nthe runs go on; sim-check/run.py shows them again, sim-check/run.py stop ends them")
    if RESULT.exists():
        print(f"\n===== result, also in {RESULT} =====\n{RESULT.read_text()}")


def alive(pid):
    try:
        os.waitpid(pid, os.WNOHANG)
    except ChildProcessError:
        pass
    return running() is not None


main()
