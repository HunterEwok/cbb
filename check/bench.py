# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""The scenarios of the test bench (tools/bench) with containers, all beside each
other, and in the full check the soaks too."""

import os
import re
import shlex
import shutil
import subprocess
import threading
import time
from pathlib import Path

from common import (BENCH, CPUS, DOING, FULL, LOGS, STOP, TREE, WORK, environment, failure, last_line, long,
                   result, run, slug)

PROGRAM = WORK / "bench"
STATIC, CLOCK = WORK / "bin", WORK / "bin-clock"  # as a release has it; for the cases whose clock is wrong
KEEPS_KB = 4 << 20  # the memory that stays free
HOURS = int(os.environ.get("HOURS", "1"))
JOBS = int(os.environ.get("JOBS", str(CPUS)))
QUIET = max(2, CPUS // 8)  # so many run at once when what failed runs once more
# How many times a scenario runs that depends on chance; the others run once.
TIMES = {"G7-two-at-once": 22, "G26-slept": 3, "G26-again": 3, "G48-out-of-touch": 3, "Y37-mailbox": 3}
# These take longest, so they start first.
FIRST = ("I8-update", "G40-random-walk", "E3-many", "S20-fuzz", "G41-matrix", "Y37-mailbox", "G26-")
SOAK, PILOT = "E10-soak", "G1-new"
# These take a quarter of an hour, mostly of waiting; the short check leaves them out.
LONG = ("I8-update", "G40-random-walk")
MINUTES = {"I8-update": 90, "G40-random-walk": 90}
LIMIT = 45


class Job:
    def __init__(self, suite, name, turn, of):
        self.suite, self.name = suite, name
        self.label = f"{name} {turn} of {of}" if of > 1 else name
        self.state, self.cases = "waits", []


def scenarios():
    """The scenarios that the bench has, by the suite they belong to."""
    jobs = []
    for suite, file in (("fleet", "fleetsuite.go"), ("time", "timesuite.go")):
        text = (TREE / "tools/bench" / file).read_text()
        for name in re.findall(r'^\t\t\{"([A-Z]+\d+-[\w-]+)", func', text, re.M):
            of = TIMES.get(name, 1)
            jobs += [Job(suite, name, turn + 1, of) for turn in range(of)]
    return sorted(jobs, key=lambda j: next((n for n, k in enumerate(FIRST) if j.name.startswith(k)), len(FIRST)))


def free_memory():
    return int(re.search(r"MemAvailable:\s+(\d+)", Path("/proc/meminfo").read_text())[1])


def missing():
    if lost := [n for n in ("go", "cargo", "docker", "cc") if not shutil.which(n)]:
        return f"this computer has no {', '.join(lost)}"
    if subprocess.run(["docker", "info"], capture_output=True, check=False).returncode:
        return "Docker does not answer this user"
    return None


def build():
    """The bench, and twice cbb and the server of a group: as a release has them, and against
    the computer's C library for the cases whose clock is wrong. What is wrong, None when all is there."""
    for folder in (STATIC, CLOCK):
        shutil.rmtree(folder, ignore_errors=True)
        folder.mkdir()
    static, clock, log = shlex.quote(str(STATIC)), shlex.quote(str(CLOCK)), LOGS / "bench-build.txt"
    script = f"""
set -eu
go build -o {shlex.quote(str(PROGRAM))} ./tools/bench
folder=$(sh packaging/build.sh "linux/$(go env GOARCH)" | tail -n 1)
cp "$folder/cbb" {static}/cbb
folder=$(sh packaging/build.sh "linux/$(go env GOARCH)" cbb-mailbox | tail -n 1)
cp "$folder/cbb-mailbox" {static}/cbb-mailbox
cargo build --locked --release -p cbb-member -p cbb-mailbox --bin cbb --bin cbb-mailbox
cp "$CARGO_TARGET_DIR/release/cbb" "$CARGO_TARGET_DIR/release/cbb-mailbox" {clock}/
CGO_ENABLED=0 go build -trimpath -o {static}/cbb-helper ./cmd/cbb-helper
cp {static}/cbb-helper {clock}/cbb-helper
test -x {static}/cbb && test -x {static}/cbb-mailbox
"""
    code = run(["bash", "-c", script], log, TREE, environment(TREE / "target"))
    return None if code == 0 else f"the programs do not build, see {log}: {last_line(log)}"


def scenario(job, label):
    """Runs one scenario. True when it passed, False when it failed, BUSY when nothing
    failed and the bench measured nothing of some case, since the computer held the
    devices up (its lines BUSY and its status 3), None when the check was stopped."""
    binary, minutes = (CLOCK if job.suite == "time" else STATIC) / "cbb", MINUTES.get(job.name, LIMIT)
    command = [PROGRAM, "-cbb", binary, "-shares", "2", "-report", LOGS / f"report-{slug(label)}",
               "-scenario", job.name]
    if job.name == SOAK:
        command += ["-soak-for", f"{HOURS}h"]
        minutes = HOURS * 60 + LIMIT
    began, log = time.time(), LOGS / f"bench-{slug(label)}.txt"
    code = run([*map(str, command), job.suite], log, TREE, minutes=minutes, asks=True)
    if STOP.is_set():
        return None
    text = log.read_text(errors="replace")
    passed, skipped = (len(re.findall(rf"^{w} ", text, re.M)) for w in ("PASS", "SKIP"))
    job.cases = re.findall(r"^FAIL (.+)$", text, re.M)
    unmeasured = re.findall(r"^BUSY (.+)$", text, re.M)
    good = code == 0 and passed and not job.cases and not unmeasured
    busy = code == UNMEASURED and passed and not job.cases and unmeasured
    counts = (f"{passed} passed, {len(job.cases)} failed" + (f", {len(unmeasured)} not measured" if unmeasured else "")
              + (f", {skipped} skipped" if skipped else ""))
    head = "ok      " if good else "BUSY    " if busy else "FAILED  "
    result(f"  {head} {label}: {counts} ({long(time.time() - began)})", BENCH)
    for case in (job.cases + unmeasured)[:12]:
        result(f"             {case[:300]}", BENCH)
    if busy:
        return BUSY
    if not good:
        if not job.cases:
            result(f"             ended with {code}: {last_line(log)}", BENCH)
        blocks = "".join(re.findall(r"^FAIL .*\n(?:(?!PASS |FAIL |SKIP |---- ).*\n){0,30}", text, re.M))
        failure(label, f"log {log}\n{blocks or text[-2500:]}")
    return bool(good)


# What scenario gives, and the state of a job, when the bench measured nothing of a
# case; the status of the bench then (exitBusy in tools/bench/main.go).
BUSY, UNMEASURED = "busy", 3


def soak(profile):
    """A soak of three members, or of eight under load (tools/soak/soak.sh)."""
    job = Job("soak", f"soak {profile}", 1, 1)
    name, script = f"soak-{profile}-{time.strftime('%d%H%M%S')}", str(TREE / "tools/soak/soak.sh")
    folder, end, log = WORK / name, WORK / f"{name}.log", LOGS / f"soak-{profile}.txt"
    env = {**os.environ, "SOAK_NAME": f"check-{name}", "SOAK_DIR": str(folder), "SOAK_PROFILE": profile,
           "SOAK_FOR": str(HOURS * 3600)}
    began = time.time()
    run(["sh", script, "run", str(STATIC)], log, TREE, env, HOURS * 60 + LIMIT)
    subprocess.run(["sh", script, "stop"], env=env, stdin=subprocess.DEVNULL, capture_output=True, check=False)
    text, took = end.read_text(errors="replace") if end.exists() else "", time.time() - began
    wrong = None
    if took < HOURS * 3600:
        wrong = f"it ran {long(took)} of {HOURS} h: {last_line(log)}"
    elif "soak verdict PASS" not in text:
        wrong = (re.findall(r"^.*soak verdict.*$", text, re.M) or ["it has no verdict"])[-1]
    job.state = "not run" if STOP.is_set() else "failed" if wrong else "ok"
    if not STOP.is_set():
        head = "FAILED  " if wrong else "ok      "
        result(f"  {head} soak {profile}: {wrong or 'its verdict is PASS'} ({long(took)})", BENCH)
    if wrong:
        failure(f"soak {profile}", f"{wrong}, logs {end} and {log}\n{text[-3000:]}")
    return job


def run_bench(only):
    """Runs the scenarios beside each other, and gives them back with their ends."""
    jobs = [j for j in scenarios() if (j.name in only if only else FULL or j.name not in (*LONG, SOAK))]
    result(f"BENCH, {len(jobs)} scenarios, {JOBS} at a time" + (f", soaks of {HOURS} h" if FULL else ""), BENCH)
    if wrong := missing() or build():
        for j in jobs:
            j.state = "not run"
        if not STOP.is_set():
            result(f"  NOT RUN  the bench: {wrong}", BENCH)
        return jobs
    slots = threading.Semaphore(JOBS)

    def one(job):
        own = job.name == SOAK  # it only waits, for an hour
        if not own:
            slots.acquire()
        try:
            while free_memory() < KEEPS_KB and not STOP.is_set():
                time.sleep(2)
            if STOP.is_set():
                job.state = "not run"
                return
            job.state = "runs"
            good = scenario(job, job.label)
            job.state = "not run" if good is None else BUSY if good == BUSY else "ok" if good else "failed"
        except Exception as e:  # one scenario must not end the others
            job.state = "failed"
            result(f"  FAILED   {job.label}: {e!r}", BENCH)
        finally:
            if not own:
                slots.release()

    # A short one alone: it makes the image of the containers for the others.
    pilot = next((j for j in jobs if j.name == PILOT), None) or Job("fleet", PILOT, 1, 1)
    one(pilot)
    if any("/setup " in c for c in pilot.cases):
        for j in jobs:
            j.state = "not run"
        result("  NOT RUN  the bench: it cannot make containers here", BENCH)
        return jobs
    soaks = []
    threads = [threading.Thread(target=one, args=(j,)) for j in jobs if j is not pilot]
    if FULL and not only:
        threads += [threading.Thread(target=lambda k=k: soaks.append(soak(k))) for k in ("calm", "load")]
    for t in threads:
        t.start()
        time.sleep(0.1)
    while any(t.is_alive() for t in threads):
        DOING[BENCH] = (f"bench {sum(j.state not in ('waits', 'runs') for j in jobs)} of {len(jobs)}, "
                        f"{sum(j.state == 'failed' for j in jobs)} failed: "
                        + ", ".join(sorted(j.label for j in jobs if j.state == "runs")))[:260]
        time.sleep(0.5)
    DOING.pop(BENCH, None)
    return jobs + soaks


def once_more(jobs):
    """What failed or was not measured beside everything else, now that little else runs.
    The names of the scenarios that passed then. Those that ran several times anyway do
    not run again. One that was not measured and fails now has failed."""
    passed, quiet = [], threading.Semaphore(QUIET)

    def one(job):
        with quiet:
            if STOP.is_set():
                return
            good = scenario(Job(job.suite, job.name, 1, 1), f"{job.name}, once more")
            if good is True:
                passed.append(job.label)
            elif good is False and job.state == BUSY:
                job.state = "failed"

    threads = [threading.Thread(target=one, args=(j,)) for j in jobs
               if j.state in ("failed", BUSY) and j.suite != "soak" and j.name != SOAK and TIMES.get(j.name, 1) == 1]
    if threads:
        DOING[BENCH] = f"bench once more, {len(threads)} scenarios"
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    DOING.pop(BENCH, None)
    return passed
