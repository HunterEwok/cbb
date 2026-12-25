#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""Checks the exchange between devices as a whole, with the lowest priority:
every test, the new tests again and again, planted mistakes that the tests
must catch, a long simulation, the server for arm64, and fuzzing. Everything
is written under exchange-check/work.

    exchange-check/run.py          start, or watch what runs already
    exchange-check/run.py stop     stop it

What a machine has no tools for is skipped and said so. ONLY="rust go" makes
only these steps; REPEAT, SIMULATE and FUZZ are minutes for each part of them.
"""

import os
import re
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

from planted import AWAY, COMMANDS, CONTENT, ENGINE, PLANTED, SERVER, TROUBLES

HERE = Path(__file__).resolve().parent
WORK = HERE / "work"
TREE, LOGS = WORK / "tree", WORK / "logs"
LOG, PID, RESULT = WORK / "log.txt", WORK / "pid", WORK / "result.txt"
BASE = "327e7a2dbe9b6e13210619f29fef92fde0569f17"
ARM = "aarch64-unknown-linux-gnu"
SIMULATIONS = [
    ("a group in trouble", "a_group_in"),
    ("a group that moves", "a_group_that"),
    ("a group that is made", "a_group_made"),
    ("devices that join", "devices_that"),
    ("devices far from each other", "devices_far"),
]
REPEATED = [
    ("over the servers", AWAY), ("files", CONTENT), ("commands", COMMANDS), ("troubles", TROUBLES),
    ("the server", SERVER), ("the server's client", ENGINE),
]
REPEAT, SIMULATE, FUZZ = (int(os.environ.get(n, m)) * 60 for n, m in [("REPEAT", 6), ("SIMULATE", 12), ("FUZZ", 5)])
TIMES = 50
SAY_EVERY = 10
GIB = 1 << 20  # in the KiB of /proc/meminfo
going = set()


def say(text):
    print(time.strftime("%H:%M:%S"), text, flush=True)


def long(seconds):
    return f"{int(seconds) // 60} min {int(seconds) % 60:02} s"


def free():
    """The memory that is left, in KiB."""
    return int(re.search(r"MemAvailable:\s+(\d+)", Path("/proc/meminfo").read_text())[1])


def processors():
    return len(os.sched_getaffinity(0))


class Step:
    """One part of the check. What went wrong is in `bad`, what this machine
    cannot do in `skipped`."""

    def __init__(self, label):
        self.label, self.bad, self.skipped, self.good, self.start = label, [], [], [], time.time()

    def begin(self, command, log, cwd=TREE, env=None):
        path = LOGS / f"{log}.txt"
        out = path.open("w")
        jobs = str(max(2, min(processors(), free() // (2 * GIB))))
        base = {"CARGO_TERM_COLOR": "never", "CARGO_INCREMENTAL": "0", "CARGO_TARGET_DIR": str(WORK / "target"),
                "CARGO_BUILD_JOBS": jobs, "GOFLAGS": f"-p={jobs}"}
        p = subprocess.Popen(command, cwd=cwd, env={**os.environ, **base, **(env or {})}, stdout=out, stderr=out,
                             stdin=subprocess.DEVNULL, start_new_session=True)
        going.add(p.pid)
        p.path, p.began = path, time.time()
        return p

    def wait(self, p, what, minutes):
        """Waits for a program; None when it ended well, or what is wrong."""
        said = time.time()
        wrong = None
        while p.poll() is None:
            time.sleep(0.2)
            if time.time() - said >= SAY_EVERY:
                said = time.time()
                lines = p.path.read_text(errors="replace")[-2000:].strip().splitlines()
                say(f"{self.label} {what}, {long(said - p.began)}: {lines[-1].strip()[:110] if lines else ''}")
            if time.time() - p.began > minutes * 60:
                wrong = f"not over after {minutes} minutes"
            elif free() < 2 * GIB:
                wrong = "stopped: this machine has less than 2 GiB of memory left"
            if wrong:
                end(p.pid)
                p.wait()
        going.discard(p.pid)
        return wrong or (None if p.returncode == 0 else f"ended with {p.returncode}")

    def run(self, what, command, minutes=40, **more):
        """Runs a program and keeps what is wrong with it. True when all is well."""
        p = self.begin(command, name(f"{self.label} {what}"), **more)
        wrong = self.wait(p, what, minutes)
        if wrong:
            self.fails(what, wrong, p.path)
        return not wrong

    def fails(self, what, wrong, path):
        kept = path.with_name(f"FAILED-{path.name}")
        shutil.copy(path, kept)
        self.bad.append(f"{what}: {wrong}, {kept.relative_to(HERE.parent)}\n{told(path)}")
        say(f"{self.label} {what} FAILS: {wrong}")

    def skip(self, what, why):
        self.skipped.append(f"{what}: {why}")
        say(f"{self.label} {what} skipped: {why}")


def name(text):
    return re.sub(r"\W+", "-", text).strip("-")


def told(path):
    """The lines of a log that say what failed."""
    lines = path.read_text(errors="replace").splitlines()
    says = re.compile(r"\.\.\. FAILED|panicked at|^\s*--- FAIL|^FAIL\s|^error|^run \d+: |assertion|DATA RACE|SUMMARY:")
    found = [i for i, line in enumerate(lines) if says.search(line)]
    shown = sorted({k for i in found[:12] for k in (i, i + 1) if k < len(lines)}) or range(max(0, len(lines) - 12), len(lines))
    return "\n".join("        " + lines[i].strip()[:220] for i in shown)


def end(pid, how=signal.SIGKILL):
    try:
        os.killpg(pid, how)
    except OSError:
        pass


def tests_of(path):
    text = path.read_text(errors="replace")
    counts = [tuple(map(int, m)) for m in re.findall(r"^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored", text, re.M)]
    return [sum(c) for c in zip(*counts)] if counts else [0, 0, 0]


def rust(s):
    """Every test of the Rust programs."""
    p = s.begin(["cargo", "test", "--locked", "--workspace", "--all-features", "--no-fail-fast"], "rust")
    wrong = s.wait(p, "all tests", 60)
    passed, failed, ignored = tests_of(p.path)
    s.good.append(f"{passed} passed, {failed} failed, {ignored} ignored")
    if wrong:
        s.fails("all tests", wrong, p.path)


def go(s):
    """Every test of the Go programs."""
    if not shutil.which("go"):
        return s.skip("all tests", "there is no go here")
    s.run("all tests", ["go", "test", "-timeout", "20m", "./..."], 60)


def rules(s):
    """The rules of the repository, its documentation and its website."""
    if not shutil.which("go"):
        return s.skip("everything", "there is no go here")
    s.run("repocheck", ["go", "run", "./tools/repocheck", "-tests-since", BASE])
    s.run("docs", ["go", "run", "./tools/docs"])
    s.run("site", ["go", "run", "./tools/site", "check"])
    s.run("strings", ["go", "run", "./tools/strings", "-lint"])
    s.run("go vet", ["go", "vet", "./..."])


def clippy(s):
    """The linter, for this system."""
    if subprocess.run(["cargo", "clippy", "--version"], cwd=TREE, capture_output=True, check=False).returncode:
        return s.skip("everything", "this Rust has no clippy")
    for more in (["--workspace", "--all-targets"], ["--workspace", "--all-targets", "--all-features"],
                 ["-p", "cbb-member", "--no-default-features", "--all-targets"]):
        s.run(" ".join(more), ["cargo", "clippy", "--locked", *more, "--", "-D", "warnings"])


def repeats(s):
    """The tests of the exchange, many times."""
    for what, which in REPEATED:
        start, times = time.time(), 0
        while times < TIMES and time.time() - start < REPEAT:
            if not s.run(f"{what}, time {times + 1}", ["cargo", "test", "--locked", *which], 20):
                break
            times += 1
        s.good.append(f"{what} {times} times")


def planted(s):
    """One mistake after another in the code: a test has to fail."""
    caught = 0
    for number, (what, tests, changes) in enumerate(PLANTED, 1):
        before = {}
        for file, old, new in changes:
            path = TREE / file
            text = path.read_text()
            before.setdefault(path, text)
            if text.count(old) != 1:
                s.bad.append(f"{what}: the text to replace is there {text.count(old)} times in {file}")
                break
            path.write_text(text.replace(old, new))
        else:
            found = None
            for i, which in enumerate(tests):
                label = f"{number} of {len(PLANTED)}, {what}"
                p = s.begin(["cargo", "test", "--locked", "--no-fail-fast", *which], name(f"planted {number} {i}"))
                wrong = s.wait(p, label, 15)
                text = p.path.read_text(errors="replace")
                if wrong and ("could not compile" in text or "memory left" in wrong):
                    s.fails(what, "it does not build" if "could not compile" in text else wrong, p.path)
                    found = ""
                    break
                if wrong:
                    names = re.findall(r"^test (\S+) .*FAILED", text, re.M)
                    found = ", ".join(names[:3]) or wrong
                    break
            if found:
                caught += 1
                say(f"{s.label} {number} of {len(PLANTED)} CAUGHT, {what}: {found[:160]}")
            elif found is None:
                s.bad.append(f"NOT CAUGHT: {what}")
                say(f"{s.label} {number} of {len(PLANTED)} NOT CAUGHT, {what}")
        for path, text in before.items():
            path.write_text(text)
    s.good.append(f"{caught} of {len(PLANTED)} caught")


def simulation(s):
    """The five simulations, on numbers that no earlier run had."""
    release = {f"CARGO_PROFILE_RELEASE_{k}": "true" for k in ("DEBUG_ASSERTIONS", "OVERFLOW_CHECKS")}
    command = ["cargo", "test", "--release", "--locked", "-p", "cbb-core", "--all-features", "--test", "simulation"]
    if not s.run("building", [*command, "--no-run"], env=release):
        return
    built = re.search(r"Executable .*simulation\.rs \((.+)\)", (LOGS / f"{name(s.label + ' building')}.txt").read_text())
    program = WORK / "simulation"
    shutil.copy(TREE / built[1], program)
    part = 20 * processors()
    for what, test in SIMULATIONS:
        first, done, failed, start = 200_001, 0, 0, time.time()
        while time.time() - start < SIMULATE and failed < 5:
            env = {"CBB_SIM_FIRST": str(first + done), "CBB_SIM_RUNS": str(part)}
            if not s.run(f"{what}, from {first + done}", [str(program), test, "--nocapture"], 30, env=env):
                failed += 1
            done += part
        s.good.append(f"{what}: {done} runs from {first}")


def arm(s):
    """The server's tests, built for arm64 and run by an emulator."""
    emulator = shutil.which("qemu-aarch64-static") or shutil.which("qemu-aarch64")
    linker = shutil.which("aarch64-linux-gnu-gcc")
    targets = subprocess.run(["rustup", "target", "list", "--installed"], cwd=TREE, capture_output=True, text=True, check=False)
    lacks = [what for what, there in [("qemu-aarch64", emulator), ("aarch64-linux-gnu-gcc", linker),
                                      (f"the Rust target {ARM}", ARM in targets.stdout)] if not there]
    if lacks:
        return s.skip("the server", f"there is no {' and no '.join(lacks)} here")
    key = "CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_"
    env = {f"{key}LINKER": linker, f"{key}RUNNER": f"{emulator} -L /usr/aarch64-linux-gnu"}
    if s.run("the server", ["cargo", "test", "--locked", "-p", "cbb-mailbox", "--target", ARM], env=env):
        s.good.append("the server's tests pass")


def fuzz(s):
    """Random input for every reader."""
    there = subprocess.run(["cargo", "+nightly", "fuzz", "--version"], cwd=TREE, capture_output=True, check=False)
    if there.returncode:
        return s.skip("everything", "there is no nightly Rust with cargo-fuzz here")
    for crate in ("core", "member"):
        targets = sorted(p.stem for p in (TREE / crate / "fuzz/fuzz_targets").glob("*.rs"))
        env = {"CARGO_TARGET_DIR": str(WORK / "target-fuzz")}
        if not s.run(f"building for {crate}", ["cargo", "+nightly", "fuzz", "build"], cwd=TREE / crate, env=env):
            continue
        together = max(1, min(processors() // 2, free() // (4 * GIB)))
        for at in range(0, len(targets), together):
            now = []
            for target in targets[at:at + together]:
                # Its own folder to write new input to, and the seeds beside it.
                fresh = WORK / "corpus" / target
                fresh.mkdir(parents=True, exist_ok=True)
                seeds = TREE / crate / "fuzz/corpus" / target
                command = ["cargo", "+nightly", "fuzz", "run", target, str(fresh), *([str(seeds)] if seeds.is_dir() else []),
                           "--", f"-max_total_time={FUZZ}", "-rss_limit_mb=2048"]
                now.append((target, s.begin(command, name(f"fuzz {target}"), cwd=TREE / crate, env=env)))
            for target, p in now:
                wrong = s.wait(p, f"{target} and {len(now) - 1} others", FUZZ // 60 + 20)
                if wrong:
                    s.fails(target, wrong, p.path)
                else:
                    s.good.append(target)


STEPS = [rust, go, rules, clippy, repeats, planted, simulation, arm, fuzz]


def result(text):
    print(text, flush=True)
    with RESULT.open("a") as f:
        f.write(text + "\n")


def git(*args, cwd=HERE.parent):
    return subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()


def work():
    signal.signal(signal.SIGTERM, lambda *_: ([end(p) for p in going], os._exit(1)))
    os.nice(19)
    # Something is always left for the other programs of the machine.
    cores = sorted(os.sched_getaffinity(0))
    os.sched_setaffinity(0, cores[max(1, len(cores) // 16):] if len(cores) > 2 else cores)
    begun = time.time()
    RESULT.unlink(missing_ok=True)
    shutil.rmtree(LOGS, ignore_errors=True)
    LOGS.mkdir()
    shutil.rmtree(TREE, ignore_errors=True)
    git("worktree", "prune")
    git("worktree", "add", "--detach", "--force", str(TREE), "HEAD")
    only = os.environ.get("ONLY", "").split()
    steps = [f for f in STEPS if not only or f.__name__ in only]
    head = git("rev-parse", "--short", "HEAD")
    result(f"commit {head}, {processors()} processors, {free() // GIB} GiB of memory free, {len(steps)} steps")
    bad = 0
    for number, step in enumerate(steps, 1):
        s = Step(f"[{number}/{len(steps)} {step.__name__}]")
        say(f"{s.label} {step.__doc__.splitlines()[0]}")
        try:
            step(s)
        except Exception as e:  # The other steps go on, and this one says why it did not.
            s.bad.append(f"the check itself broke: {type(e).__name__}: {e}")
        git("checkout", "--", ".", cwd=TREE)
        bad += len(s.bad)
        state = "FAILED" if s.bad else "SKIPPED" if s.skipped and not s.good else "ok"
        result(f"{s.label} {state} in {long(time.time() - s.start)}{': ' + '; '.join(s.good) if s.good else ''}")
        for text in s.skipped:
            result(f"    skipped, {text}")
        for text in s.bad:
            result(f"    {text}")
    result(f"DONE in {long(time.time() - begun)}, {bad or 'nothing'} failed")


def running():
    try:
        pid = int(PID.read_text())
        os.kill(pid, 0)
        state = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0]
        return pid if state != "Z" and b"run.py" in Path(f"/proc/{pid}/cmdline").read_bytes() else None
    except (OSError, ValueError):
        return None


def main():
    WORK.mkdir(exist_ok=True)
    for more in (".cargo/bin", "go/bin"):
        os.environ["PATH"] += f":{Path.home() / more}"
    os.environ["PATH"] += ":/usr/local/go/bin"
    pid = running()
    if sys.argv[1:] == ["stop"]:
        if pid:
            os.kill(pid, signal.SIGTERM)
        return say("stopped" if pid else "nothing runs")
    if sys.argv[1:] == ["work"]:
        return work()
    if pid:
        say("it runs already, here is its log")
    else:
        if shutil.disk_usage(WORK).free < 60 << 30:
            sys.exit("the check needs 60 GiB of disk, and there is less")
        with LOG.open("w") as log:
            command = [sys.executable, "-u", str(HERE / "run.py"), "work"]
            pid = subprocess.Popen(command, stdout=log, stderr=log, stdin=subprocess.DEVNULL, start_new_session=True).pid
        PID.write_text(str(pid))
        say("started; Ctrl-C ends only this view, the check goes on")
    with LOG.open() as log:
        try:
            while True:
                if text := log.read():
                    print(text, end="", flush=True)
                elif not alive(pid):
                    break
                time.sleep(0.5)
        except KeyboardInterrupt:
            return print("\nthe check goes on; exchange-check/run.py shows it again, exchange-check/run.py stop ends it")
    if RESULT.exists():
        print(f"\n===== result, also in {RESULT} =====\n{RESULT.read_text()}")


def alive(pid):
    try:
        os.waitpid(pid, os.WNOHANG)
    except ChildProcessError:
        pass
    return running() is not None


if __name__ == "__main__":
    main()
