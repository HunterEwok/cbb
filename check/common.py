# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""What every part of the check uses: the folders, the result, programs with a log."""

import os
import re
import signal
import subprocess
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
WORK = HERE / "work"
TREE = WORK / "tree"  # the tested commit
LOGS = WORK / "logs"
LOG, PID, RESULT, FAILURES = WORK / "log.txt", WORK / "pid", WORK / "result.txt", WORK / "failures.txt"
AGAIN = WORK / "again.json"  # what was not good, for the next run
CPUS = len(os.sched_getaffinity(0))
FULL = bool(os.environ.get("CBB_CHECK_FULL"))
TESTED = "refs/check/tested"

STOP = threading.Event()
SAID = threading.Lock()
# The parts of the result, in the order in which it shows them.
WHOLE, TESTS, BENCH, MISTAKES, RUNS, END = range(6)
LINES = [[], [], [], [], [], []]
DOING = {}  # what each part does now, for the line of progress


def number(name, short, full):
    return int(os.environ.get(name, full if FULL else short))


def say(text):
    with SAID:
        print(time.strftime("%H:%M:%S"), text, flush=True)


def result(text, part=WHOLE):
    say(text)
    with SAID:
        LINES[part].append(text + "\n")
        RESULT.write_text("".join(line for lines in LINES for line in lines))


def failure(label, text):
    with SAID, FAILURES.open("a") as f:
        f.write(f"\n######## {label}\n{text}\n")


def long(seconds):
    return f"{int(seconds) // 60} min {int(seconds) % 60:02} s"


def slug(label):
    return re.sub(r"[^\w.-]+", "-", label).strip("-")


def last_line(path):
    try:
        with path.open("rb") as f:
            f.seek(max(0, path.stat().st_size - 2000))
            lines = [x.strip() for x in f.read().decode(errors="replace").splitlines() if x.strip()]
        return lines[-1][:160] if lines else ""
    except OSError:
        return ""


def output(*command, cwd=ROOT):
    return subprocess.run(command, cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()


def environment(target, **more):
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_TERM_COLOR="never", CARGO_INCREMENTAL="0",
               CARGO_PROFILE_DEV_DEBUG="0")
    env.update({k: str(v) for k, v in more.items()})
    return env


def run(command, path, cwd=TREE, env=None, minutes=120, asks=False, enough=lambda: False):
    """Runs a program to its end, or until its log says `enough`, with its output in the
    log `path`: how it ended, and None when it had to be stopped. One that `asks` hears of the stop first and may put
    away what it made, the others end with all their children."""
    with path.open("a") as out:
        p = subprocess.Popen(command, cwd=cwd, env=env, stdout=out, stderr=out, stdin=subprocess.DEVNULL,
                             start_new_session=True)
        end, told = time.time() + minutes * 60, 0.0
        while True:
            try:
                code = p.wait(0.3)
                break
            except subprocess.TimeoutExpired:
                pass
            if not told and ((done := enough()) or STOP.is_set() or time.time() > end):
                told = time.time()
                if not done and not STOP.is_set():
                    out.write(f"\nerror: not over after {minutes} minutes\n")
                    out.flush()
                if asks:
                    p.send_signal(signal.SIGINT)
                else:
                    kill(p, signal.SIGTERM)
            if told and time.time() - told > (120 if asks else 10):
                kill(p, signal.SIGKILL)
        if not told:
            return code
    kill(p, signal.SIGKILL)
    return None


def kill(process, how):
    try:
        os.killpg(process.pid, how)
    except ProcessLookupError:
        pass


def checkout(tree):
    """The tested commit in a folder of its own. What lies there from an earlier run
    stays when it is the same commit, or cargo would build all of it again."""
    commit = output("git", "rev-parse", TESTED)
    if not (tree / ".git").exists():
        output("git", "clone", "-q", "--shared", "--no-checkout", str(ROOT), str(tree))
    output("git", "fetch", "-q", str(ROOT), TESTED, cwd=tree)
    output("git", "checkout", "-q", "--force", "--detach", commit, cwd=tree)
    output("git", "clean", "-fdq", cwd=tree)


def parallel(functions):
    """Runs all of them at once and waits. One that breaks does not end the others."""
    threads = [threading.Thread(target=f) for f in functions]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
