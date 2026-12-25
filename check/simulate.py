# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""The simulations of a group. They take every processor that the others leave: a
run gives way to any other program at once."""

import os
import re
import shutil
import subprocess
import threading
import time

from common import (
    CPUS, DOING, LOGS, RUNS, STOP, TREE, WORK, environment, failure, last_line, long, number, result, run, say, slug,
)

SIMULATE = number("SIMULATE", 2500, 10_000)
FIRST = int(os.environ.get("FIRST", 400_001))  # the number of the first run
SIMULATIONS = [
    ("a group in trouble", "a_group_in"),
    ("a group that moves", "a_group_that"),
    ("a group that is made", "a_group_made"),
    ("devices that join", "devices_that"),
    ("devices far from each other", "devices_far"),
]
# Runs that once found something; they go first.
KNOWN = {
    "a_group_in": [
        202842, 300912, 301118, 301522, 301572, 302115, 302240, 302302, 303193, 303581, 304369, 305836, 305932, 306531,
        306892, 306970, 309304, 309827, 309959, 310513, 311092, 311319, 312022, 312366, 312870, 313116, 313214, 313873,
        314098, 314207, 315088, 315259, 315568, 315705, 315871, 317035, 317218, 317336, 319276, 319867],
    "a_group_that": [
        70216, 300063, 300212, 300265, 300451, 300574, 300926, 301050, 301597, 302666, 303156, 303519, 303651, 303924,
        304028, 304072, 304491, 304880, 304904, 304926],
    "devices_that": [
        32, 81047, 83001, 85309, 86192, 200094, 200368, 201490, 201799, 201825, 201863, 202385, 202840, 203080, 203551],
}
FAILED = re.compile(r"^run (\d+): (.*)$", re.M)


def build():
    say("the simulation is built, a few minutes ...")
    env = environment(WORK / "target-simulation", CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS="true",
                      CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS="true")
    log = LOGS / "simulation-build.txt"
    code = run(["cargo", "test", "--release", "--locked", "-p", "cbb-core", "--all-features", "--test", "simulation",
                "--no-run"], log, TREE, env)
    found = re.search(r"Executable .*simulation\.rs \((.+)\)", log.read_text(errors="replace"))
    if STOP.is_set():
        return None
    if code or not found:
        result(f"  FAILED   the simulation does not build, see {log}: {last_line(log)}", RUNS)
        failure("build of the simulation", log.read_text(errors="replace")[-3000:])
        return None
    kept = WORK / "simulation"
    shutil.copy(TREE / found[1], kept)
    return kept


def simulate(program, test, one, slot):
    """One run in one process. Why it failed and its log, None when it did not."""
    path = WORK / f"run-{slot}.txt"
    env = dict(os.environ, CBB_SIM_FIRST=str(one), CBB_SIM_RUNS="1")
    with path.open("w") as out:
        try:
            code = subprocess.run(
                [program, test, "--nocapture"], cwd=TREE / "core", env=env, stdout=out, stderr=out, timeout=1800,
                stdin=subprocess.DEVNULL, check=False,
                preexec_fn=lambda: os.sched_setscheduler(0, os.SCHED_IDLE, os.sched_param(0))).returncode
        except subprocess.TimeoutExpired:
            code = "no end after 30 minutes"
    text = path.read_text(errors="replace")
    if code == 0 and re.search(r"^test result: ok\. 1 passed;", text, re.M):
        return None
    why = FAILED.findall(text)
    return why[0][1] if why else f"ended with {code}: {text[-600:].strip()}", path.read_bytes()


def run_simulations(only):
    """All the simulations by turns, one run on each processor, or only some (kind,
    number). Those that failed, or None when they did not run to the end."""
    start = time.time()
    turns = [(label, test, n) for label, test in SIMULATIONS for n in KNOWN.get(test, [])]
    turns += [(label, test, n) for n in range(FIRST, FIRST + SIMULATE) for label, test in SIMULATIONS]
    what = f"{SIMULATE} runs of each kind from {FIRST}, and {sum(map(len, KNOWN.values()))} that once found something"
    if only:
        kinds = dict(SIMULATIONS)
        turns, what = [(label, kinds[label], n) for label, n in only], "those that failed before"
    result(f"SIMULATIONS, {what}", RUNS)
    program = build()
    if not program:
        return None
    done, failed = {label: 0 for label, _ in SIMULATIONS}, {label: [] for label, _ in SIMULATIONS}
    left, taking = iter(turns), threading.Lock()

    def worker(slot):
        while not STOP.is_set():
            with taking:
                turn = next(left, None)
            if turn is None:
                return
            label, test, one = turn
            try:
                wrong = simulate(program, test, one, slot)
            except Exception as e:  # one run must not end the others
                wrong = repr(e), b""
            why = None
            if wrong:
                why = (wrong[0].splitlines() or ["no word"])[0]
                (LOGS / f"failed-{slug(label)}-{one}.txt").write_bytes(wrong[1])
                say(f"{label}: run {one} FAILS: {why[:200]}")
            with taking:
                done[label] += 1
                if wrong:
                    failed[label].append((one, why))
                DOING[RUNS] = (f"simulations {sum(done.values())} of {len(turns)}, "
                               f"{sum(map(len, failed.values()))} failed")

    workers = [threading.Thread(target=worker, args=(n,)) for n in range(CPUS)]
    for w in workers:
        w.start()
    for w in workers:
        w.join()
    DOING.pop(RUNS, None)
    for label, n in done.items():
        result(f"  {'FAILED  ' if failed[label] else 'ok      '} {label}: {n} runs, {len(failed[label])} failed", RUNS)
        for one, why in sorted(failed[label])[:20]:
            result(f"             run {one}: {why[:400]}", RUNS)
        if len(failed[label]) > 20:
            result(f"             and {len(failed[label]) - 20} more, see {LOGS}", RUNS)
    say(f"the simulations took {long(time.time() - start)}")
    return None if STOP.is_set() else [(label, one) for label, runs in failed.items() for one, _ in runs]
