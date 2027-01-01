#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""The one check of a branch on one Linux computer with many processors, everything at
once: the tests and the rules, the test bench with containers, the planted mistakes
that the tests must notice, and the simulations, which take every processor that the
others leave. It prints what runs and how busy the processors are, and writes a result.

    check/run.py              start the short check, or watch what runs already
    check/run.py full         start the whole one, for a release: more simulations,
                              fuzzing, the longest scenarios and the soaks too
    check/run.py stop         stop it, and remove its containers
    check/run.py again        start only what was not good in the run before
    check/run.py only NAME..  start these alone: "tests", "bench", "mistakes",
                              "simulations", "mistake 12", a step or a scenario by name

What fails beside the others runs once more at the end, when little else runs; the
result names both. Everything is written under check/work, and what was built there
is used again by the next run. A step whose tools are missing is not run, and the
result says so.

BRANCH is the tested branch. SIMULATE is how many runs each simulation has and FIRST
the number of the first, REPEAT the minutes of a test that runs again and again, FUZZ
those of a fuzz target, HOURS those of a soak, JOBS how many scenarios run at once.
ANDROID_ENV names a file to read before the Android build. check/tools.sh fetches what
the tests of the phones' apps need.
"""

import json
import os
import resource
import shlex
import shutil
import signal
import subprocess
import sys
import threading
import time
from pathlib import Path

import bench
import mistakes
import simulate
import suites
from common import (
    AGAIN, CPUS, DOING, END, FAILURES, FULL, HERE, LOG, LOGS, PID, RESULT, ROOT, STOP, TESTED, TREE, WORK, checkout,
    long, output, parallel, result, say,
)
from golang import find_go

BRANCH = os.environ.get("BRANCH", "claude/project-thread-smhube")
SAY_EVERY = 30
NEEDS_GB, NEEDS_LATER_GB = 100, 30  # for the first run, and with what it left


def busy():
    """The time of all processors so far, and how much of it they had nothing to do."""
    times = list(map(int, Path("/proc/stat").read_text().split("\n", 1)[0].split()[1:9]))
    return sum(times), times[3] + times[4]


def progress(over):
    """Says every half a minute what runs and how busy the processors are."""
    all_before, idle_before = busy()
    while not over.wait(SAY_EVERY):
        everything, idle = busy()
        share = 100 - 100 * (idle - idle_before) // max(1, everything - all_before)
        all_before, idle_before = everything, idle
        say(f"processors {share} % busy | " + " | ".join(DOING[part] for part in sorted(DOING)))


def prepare():
    """Takes the tested commit and the tools. What is in the way, None when nothing is."""
    if lost := [n for n in ("git", "cargo", "cc") if not shutil.which(n)]:
        return f"this computer has no {', '.join(lost)}"
    first = not (WORK / "target").exists()
    free, needs = shutil.disk_usage(WORK).free >> 30, NEEDS_GB if first else NEEDS_LATER_GB
    if free < needs:
        return f"it needs {needs} GB on this disk, and {free} are free"
    try:
        output("git", "fetch", "-q", "origin", f"+refs/heads/{BRANCH}:{TESTED}")
        checkout(TREE)
        if said := suites.toolchain():
            say(said)
    except subprocess.CalledProcessError as e:
        return f"{shlex.join(map(str, e.cmd))}: {e.stderr.strip()}"
    head = output("git", "log", "-1", "--abbrev=8", "--format=%h, %s", TESTED)
    result(f"{'the full' if FULL else 'the short'} check of {BRANCH} at {head}")
    result(f"{CPUS} processors, {bench.free_memory() >> 20} GB of memory and {free} GB of the disk free")
    say(find_go(WORK, TREE / "go.mod"))
    return None


def choose(only):
    """What of each part is to run: None for nothing of it, empty for all of it."""
    if only == ["again"]:
        if not AGAIN.exists():
            return None, "no run before this one"
        before = json.loads(AGAIN.read_text())
        chosen = {part: before[part] or None for part in ("tests", "bench", "mistakes", "simulations")}
        return (chosen, None) if any(chosen.values()) else (None, "nothing to run again, all was good")
    steps, jobs = suites.names(), {j.name for j in bench.scenarios()}
    chosen = {
        "tests": [o for o in only if o in steps],
        "bench": [o for o in only if o in jobs],
        "mistakes": [n for o in only if (n := mistakes.number_of(o))],
        "simulations": [],
    }
    known = {*steps, *jobs, *chosen, *(o for o in only if mistakes.number_of(o))}
    if unknown := [o for o in only if o not in known]:
        return None, f"there is no {', '.join(unknown)}"
    return {part: [] if not only or part in only else names or None for part, names in chosen.items()}, None


def work(only):
    signal.signal(signal.SIGTERM, lambda *_: STOP.set())
    os.nice(19)
    # What the shell of a computer sets must not make a test fail.
    os.umask(0o022)
    most = resource.getrlimit(resource.RLIMIT_NOFILE)[1]
    resource.setrlimit(resource.RLIMIT_NOFILE, (most, most))
    begun = time.time()
    for old in (RESULT, FAILURES):
        old.unlink(missing_ok=True)
    shutil.rmtree(LOGS, ignore_errors=True)
    LOGS.mkdir()
    wrong = prepare()
    chosen, unknown = ({}, None) if wrong else choose(only)
    if wrong or unknown:
        result(f"NOTHING RAN: {wrong or unknown}", END)
        return
    ended, broke = {}, []

    def part(name, function, *args):
        def whole():
            try:
                ended[name] = function(*args)
            except Exception as e:  # what broke here must not end the others
                broke.append(name)
                result(f"  FAILED   {name} ended early: {e!r}", END)
        return whole

    over = threading.Event()
    threading.Thread(target=progress, args=(over,), daemon=True).start()
    simulations = None
    if chosen["simulations"] is not None:
        simulations = threading.Thread(target=part("simulations", simulate.run_simulations, chosen["simulations"]))
        simulations.start()
    parallel([part(name, function, chosen[name]) for name, function in (
        ("tests", suites.run_tests), ("bench", bench.run_bench), ("mistakes", mistakes.run_mistakes))
        if chosen[name] is not None])
    # The simulations go on beside this: they give way to everything.
    again = {}
    if steps := ended.get("tests"):
        again["tests"] = suites.once_more(steps)
    if jobs := ended.get("bench"):
        again["bench"] = bench.once_more(jobs)
    if simulations:
        simulations.join()
    over.set()
    summary(ended, again, broke, time.time() - begun)


def named(names):
    return "; ".join(names[:30]) + (f"; and {len(names) - 30} more" if len(names) > 30 else "")


def summary(ended, again, broke, took):
    """Names everything that is not good, keeps it for the next run, and says in one
    word how the check ended."""
    bad, lost, late, busy, measured = [*broke], [], [], [], []
    passed_then = [*again.get("tests", []), *again.get("bench", [])]
    next_time = {"full": FULL, "tests": [], "bench": [], "mistakes": [], "simulations": []}
    for part in ("tests", "bench"):
        for one in ended.get(part, []):
            label = one.name
            if part == "bench":
                label = one.label
            if one.state == "failed" or one.state == bench.BUSY and label not in passed_then:
                next_time[part].append(one.name)
            if one.state == "failed":
                (late if label in passed_then else bad).append(label)
            elif one.state == bench.BUSY:
                (measured if label in passed_then else busy).append(label)
            elif one.state != "ok":
                lost.append(label)
    missed, unplanted = ended.get("mistakes", ([], []))
    next_time["mistakes"] = [n for name in missed + unplanted if (n := mistakes.number_of(name.split(",")[0]))]
    if "simulations" in ended:
        if ended["simulations"] is None:
            lost.append("simulations")
        elif ended["simulations"]:
            next_time["simulations"] = ended["simulations"]
            bad.append(f"{len(ended['simulations'])} simulated runs, with those left out")
    if not STOP.is_set():
        AGAIN.write_text(json.dumps(next_time))
    for what, names in (("FAILED", bad), ("FAILED beside the others, passed once more", late),
                        ("NOT MEASURED, the server is busy", busy),
                        ("NOT MEASURED beside the others, measured once more", measured),
                        ("MISSED by the tests", missed), ("DID NOT RUN", lost + unplanted)):
        if names:
            result(f"{what} ({len(names)}): {named(names)}", END)
    if STOP.is_set():
        word = "STOPPED"
    elif bad or late or missed:
        word = "FAILED"
    else:
        ran = lost or unplanted
        if busy:
            # Not a good run: what the bench could not measure says nothing of cbb.
            word = "NOT MEASURED, the server is busy; nothing failed" + (", and not everything ran" if ran else "")
        else:
            word = "PASSED, but not everything ran" if ran else "PASSED"
    result(f"{word} in {long(took)}", END)


def running():
    try:
        pid = int(PID.read_text())
        os.kill(pid, 0)
        return pid if b"run.py" in Path(f"/proc/{pid}/cmdline").read_bytes() else None
    except (OSError, ValueError):
        return None


def alive(pid):
    try:
        os.waitpid(pid, os.WNOHANG)
    except ChildProcessError:
        pass
    return running() is not None


def start(args):
    with LOG.open("w") as log:
        command = [sys.executable, "-u", str(HERE / "run.py"), "work", *args]
        pid = subprocess.Popen(command, cwd=ROOT, stdout=log, stderr=log, stdin=subprocess.DEVNULL,
                               start_new_session=True).pid
    PID.write_text(str(pid))
    say("started; Ctrl-C ends only this view, the check goes on")
    return pid


def main():
    WORK.mkdir(exist_ok=True)
    os.environ["PATH"] += f":{Path.home() / '.cargo/bin'}"
    if (tools := WORK / "tools").joinpath("env.sh").exists():
        os.environ["PATH"] = f"{tools / 'node/bin'}:{os.environ['PATH']}"
        os.environ.setdefault("ANDROID_ENV", str(tools / "env.sh"))
    args, pid = sys.argv[1:], running()
    if args[:1] == ["work"]:
        return work(args[1:])
    if args not in ([], ["full"], ["stop"], ["again"]) and (args[0] != "only" or len(args) == 1):
        return print(__doc__)
    if args == ["stop"]:
        if not pid:
            return say("nothing runs")
        os.kill(pid, signal.SIGTERM)
        say("it ends, and removes its containers; up to two minutes")
    elif pid:
        say("it runs already, here is its log")
    else:
        if args == ["full"]:
            os.environ["CBB_CHECK_FULL"], args = "1", []
        if args == ["again"] and AGAIN.exists() and json.loads(AGAIN.read_text())["full"]:
            os.environ["CBB_CHECK_FULL"] = "1"
        pid = start(args if args == ["again"] else args[1:])
    with LOG.open() as log:
        if args == ["stop"]:
            log.seek(0, os.SEEK_END)
        try:
            while True:
                if text := log.read():
                    print(text, end="", flush=True)
                elif not alive(pid):
                    print(log.read(), end="")
                    break
                time.sleep(0.5)
        except KeyboardInterrupt:
            return print(f"\nthe check goes on; {shlex.quote(sys.argv[0])} shows it again, with stop it ends")
    if RESULT.exists():
        print(f"\n===== result, also in {RESULT} =====\n{RESULT.read_text()}")
        if FAILURES.exists():
            print(f"===== what failed said is in {FAILURES}, the whole logs in {LOGS} =====")
    return None


if __name__ == "__main__":
    main()
