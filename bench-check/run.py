#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""Runs the test bench on one Linux computer with many processors: the scenarios
with containers and the tests of this branch, all beside each other and with the
lowest priority. It prints what runs, how busy the processors are, and writes a
result.

    bench-check/run.py              start the short run, or watch what runs
    bench-check/run.py full         start the whole one, for a release: with the
                                    soaks and the scenarios of LONG too
    bench-check/run.py stop         stop it, and remove its containers
    bench-check/run.py only NAME..  start these alone ("scenarios", "soaks",
                                    "tests", or the name of a scenario)

The program comes from two branches until they are one: what is about the group
from GROUP, what is about the exchange from EXCHANGE. PROGRAM=BRANCH takes all of it
from one. HOURS (1) is how long the soaks run, JOBS (one for each processor) how
many scenarios run at once.

What fails beside the others runs once more when few others run, unless it ran
several times anyway. Both results are shown, and it counts as failed either way.
Everything is written under bench-check/work. Without Go on this computer the
version of go.mod is taken from go.dev into that folder.
"""

import os
import re
import resource
import shlex
import shutil
import signal
import subprocess
import sys
import threading
import time
from pathlib import Path

from golang import find_go

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
WORK = HERE / "work"
LOGS = WORK / "logs"
LOG, PID = WORK / "log.txt", WORK / "pid"
RESULT, FAILURES = WORK / "result.txt", WORK / "failures.txt"
BENCH = WORK / "bench"
CPUS = len(os.sched_getaffinity(0))
SAY_EVERY = 30
NEEDS_GB = 40
KEEPS_KB = 4 << 20  # the memory that stays free
HOURS = int(os.environ.get("HOURS", "1"))
JOBS = int(os.environ.get("JOBS", str(CPUS)))
QUIET = max(2, CPUS // 8)  # so many run at once when what failed runs once more

ONE = os.environ.get("PROGRAM")
BRANCHES = {"one": ONE} if ONE else {
    "group": os.environ.get("GROUP", "claude/common-check"),
    "exchange": os.environ.get("EXCHANGE", "claude/project-thread-xa0dxz"),
}
EXCHANGED = "one" if ONE else "exchange"
# The first letter of a scenario says what it is about (testbench-catalogue.md);
# these are about the exchange too.
EXCHANGE = re.compile(r"[EMOQTY]|G20-|K6-|D14-|U9-")
# How many times a scenario runs that depends on chance; the others run once.
TIMES = {"G7-two-at-once": 22, "G26-slept": 3, "G26-again": 3, "G48-out-of-touch": 3, "Y37-mailbox": 3}
# These take longest, so they start first.
FIRST = ("I8-update", "G40-random-walk", "E3-many", "S20-fuzz", "G41-matrix", "Y37-mailbox", "G26-")
SOAK = "E10-soak"
PILOT = "G1-new"
# These take a quarter of an hour, mostly of waiting; the short run leaves them out.
LONG = ("I8-update", "G40-random-walk")
MINUTES = {"I8-update": 90, "G40-random-walk": 90}
LIMIT = 45

FAILED_TEST = re.compile(r"^(?:test .+ \.\.\. FAILED|\s*--- FAIL: \S+.*|error(?:\[\w+\])?: .+)$", re.M)

SAID = threading.Lock()
STOP = threading.Event()
GOING = {}  # what runs now: its label, and its process with the log


def say(text):
    with SAID:
        print(time.strftime("%H:%M:%S"), text, flush=True)


def result(text):
    say(text)
    with SAID, RESULT.open("a") as f:
        f.write(text + "\n")


def failure(label, text):
    with SAID, FAILURES.open("a") as f:
        f.write(f"\n######## {label}\n{text}\n")


def long(seconds):
    return f"{int(seconds) // 60} min {int(seconds) % 60:02} s"


def slug(label):
    return re.sub(r"[^\w.-]+", "-", label)


def free_memory():
    return int(re.search(r"MemAvailable:\s+(\d+)", Path("/proc/meminfo").read_text())[1])


def busy():
    """The time of all processors so far, and how much of it they had nothing to do."""
    times = list(map(int, Path("/proc/stat").read_text().split("\n", 1)[0].split()[1:9]))
    return sum(times), times[3] + times[4]


def last_line(path):
    try:
        with path.open("rb") as f:
            f.seek(max(0, path.stat().st_size - 2000))
            lines = [x.strip() for x in f.read().decode(errors="replace").splitlines() if x.strip()]
        return lines[-1][:120] if lines else ""
    except OSError:
        return ""


def run(label, command, cwd=ROOT, env=None, minutes=120, bench=False):
    """Runs a program to its end with its output in a log. The log's path, and what
    is wrong, None when all is well. A program of the bench is asked to end, for it
    removes its containers then."""
    path = LOGS / f"{slug(label)}.txt"
    if STOP.is_set():
        return path, "stopped"
    with path.open("w") as out:
        p = subprocess.Popen(command, cwd=cwd, env={**os.environ, **(env or {})}, stdout=out, stderr=out,
                             stdin=subprocess.DEVNULL, start_new_session=True)
    GOING[label] = (p, path)
    began, wrong, asked = time.time(), None, 0.0
    while p.poll() is None:
        if not asked and (STOP.is_set() or time.time() - began > minutes * 60):
            wrong = "stopped" if STOP.is_set() else f"not over after {minutes} minutes"
            asked = time.time()
            if bench:
                p.send_signal(signal.SIGINT)
            else:
                os.killpg(p.pid, signal.SIGTERM)
        if asked and time.time() - asked > 120:
            os.killpg(p.pid, signal.SIGKILL)
        time.sleep(0.2)
    GOING.pop(label, None)
    return path, wrong or (None if p.returncode == 0 else f"ended with {p.returncode}")


def output(*command, cwd=ROOT):
    return subprocess.run(command, cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()


# ---------------------------------------------------------------------------
# The programs


class Program:
    """One branch, built twice: as a release has it, and against the computer's C
    library for the cases whose clock is wrong."""

    def __init__(self, name):
        self.name, self.tree = name, WORK / f"tree-{name}"
        self.static, self.dynamic = WORK / f"bin-{name}", WORK / f"bin-{name}-clock"
        self.ready, self.wrong = threading.Event(), None

    def build(self):
        try:
            self.wrong = self.made()
        except (OSError, subprocess.SubprocessError) as e:
            self.wrong = f"{e} {getattr(e, 'stderr', None) or ''}".strip()
        if self.wrong:
            result(f"  FAILED   program {self.name}: {self.wrong}")
            failure(f"program {self.name}", self.wrong)
        self.ready.set()

    def made(self):
        branch = BRANCHES[self.name]
        commit = output("git", "rev-parse", f"refs/bench-check/{self.name}")
        if not self.tree.exists():
            output("git", "clone", "-q", "--shared", "--no-checkout", str(ROOT), str(self.tree))
        output("git", "fetch", "-q", str(ROOT), f"refs/bench-check/{self.name}", cwd=self.tree)
        output("git", "checkout", "-q", "--force", "--detach", commit, cwd=self.tree)
        result(f"  program {self.name}: {branch} at {commit[:8]}, {output('git', 'log', '-1', '--format=%s', commit)}")
        shutil.rmtree(self.static, ignore_errors=True)
        shutil.rmtree(self.dynamic, ignore_errors=True)
        self.static.mkdir()
        self.dynamic.mkdir()
        script = f"""
set -eu
arch=$(go env GOARCH)
folder=$(sh packaging/build.sh "linux/$arch" | tail -n 1)
cp "$folder/cbb" {shlex.quote(str(self.static))}/cbb
cargo build --locked --release --bin cbb
cp target/release/cbb {shlex.quote(str(self.dynamic))}/cbb
CGO_ENABLED=0 go build -trimpath -o {shlex.quote(str(self.static))}/cbb-helper ./cmd/cbb-helper
cp {shlex.quote(str(self.static))}/cbb-helper {shlex.quote(str(self.dynamic))}/cbb-helper
test -x {shlex.quote(str(self.static))}/cbb
"""
        target = {"CARGO_TARGET_DIR": str(self.tree / "target"), "CARGO_TERM_COLOR": "never"}
        path, wrong = run(f"build of {self.name}", ["bash", "-c", script], self.tree, target)
        if wrong:
            return f"does not build, {wrong}, see {path}: {last_line(path)}"
        # The scenarios run in this tree and build the forge from it, but theirs is the one
        # of the bench: an older one speaks another protocol and finds no device.
        forge = self.tree / "tools/bench/forge"
        shutil.rmtree(forge)
        shutil.copytree(ROOT / "tools/bench/forge", forge)
        return None


def fetch(names):
    """Takes the branches and the Rust of each, one after the other: rustup does not
    install one toolchain twice at the same moment."""
    target = output("go", "env", "GOARCH").replace("amd64", "x86_64").replace("arm64", "aarch64")
    for name in names:
        ref = f"refs/bench-check/{name}"
        output("git", "fetch", "-q", "origin", f"+refs/heads/{BRANCHES[name]}:{ref}")
        rust = re.search(r'^channel = "(.+)"', output("git", "show", f"{ref}:rust-toolchain.toml"), re.M)[1]
        output("rustup", "toolchain", "install", rust, "--profile", "minimal", "--target",
               f"{target}-unknown-linux-musl")


# ---------------------------------------------------------------------------
# The scenarios


class Job:
    def __init__(self, suite, name, turn, of):
        self.suite, self.name = suite, name
        self.label = f"{name} {turn} of {of}" if of > 1 else name
        self.program = "one" if ONE else "exchange" if EXCHANGE.match(name) else "group"
        self.state, self.cases = "waits", []


def scenarios():
    """The scenarios that the bench has, by the suite they belong to."""
    jobs = []
    for suite, file in (("fleet", "fleetsuite.go"), ("time", "timesuite.go")):
        text = (ROOT / "tools/bench" / file).read_text()
        for name in re.findall(r'^\t\t\{"([A-Z]+\d+-[\w-]+)", func', text, re.M):
            of = TIMES.get(name, 1)
            jobs += [Job(suite, name, turn + 1, of) for turn in range(of)]
    order = {name: n for n, name in enumerate(FIRST)}
    rank = {j.label: min((n for k, n in order.items() if j.name.startswith(k)), default=len(FIRST)) for j in jobs}
    return sorted(jobs, key=lambda j: rank[j.label])


def scenario(job, program, label):
    """Runs one scenario. What is wrong, None when all is well."""
    binary = (program.dynamic if job.suite == "time" else program.static) / "cbb"
    command = [BENCH, "-cbb", binary, "-shares", "2", "-report", LOGS / f"report-{slug(label)}", "-scenario", job.name]
    minutes = MINUTES.get(job.name, LIMIT)
    if job.name == SOAK:
        command += ["-soak-for", f"{HOURS}h"]
        minutes = HOURS * 60 + LIMIT
    began = time.time()
    path, wrong = run(label, [*map(str, command), job.suite], program.tree, minutes=minutes, bench=True)
    text = path.read_text(errors="replace") if path.exists() else ""
    passed, skipped = (len(re.findall(rf"^{w} ", text, re.M)) for w in ("PASS", "SKIP"))
    job.cases = re.findall(r"^FAIL (.+)$", text, re.M)
    if not wrong and not passed:
        wrong = "no case ran"
    counted = f"{passed} passed, {len(job.cases)} failed" + (f", {skipped} skipped" if skipped else "")
    if wrong == "stopped":
        return wrong
    result(f"  {'FAILED ' if wrong else 'ok     '}  {label}: {counted} ({long(time.time() - began)}, {program.name})")
    for case in job.cases[:12]:
        result(f"             {case[:300]}")
    if wrong:
        if not wrong.startswith("ended with 1"):
            result(f"             {wrong}: {last_line(path)}")
        failure(label, f"{wrong}, log {path}\n{failed_blocks(text) or text[-2500:]}")
    return wrong


def failed_blocks(text):
    """The failed cases of a log, with the lines under each."""
    return "".join(re.findall(r"^FAIL .*\n(?:(?!PASS |FAIL |SKIP |---- ).*\n){0,30}", text, re.M))


def run_scenarios(jobs, programs, slots):
    """Runs them all beside each other, then what failed alone."""
    def one(job):
        program = programs[job.program]
        program.ready.wait()
        if program.wrong:
            job.state = "not run"
            return
        own = job.name == SOAK
        if not own:
            slots.acquire()
        try:
            while free_memory() < KEEPS_KB and not STOP.is_set():
                time.sleep(2)
            job.state = "runs"
            wrong = scenario(job, program, job.label)
            job.state = "stopped" if wrong == "stopped" else "failed" if wrong else "ok"
        except Exception as e:  # one scenario must not end the others
            job.state = "failed"
            result(f"  FAILED   {job.label}: {e}")
        finally:
            if not own:
                slots.release()

    # A short one alone: it makes the image of the containers for the others.
    pilot = next((j for j in jobs if j.name == PILOT), None) or Job("fleet", PILOT, 1, 1)
    if pilot.program not in programs:
        pilot.program = next(iter(programs))
    one(pilot)
    if any("/setup " in c for c in pilot.cases):
        for j in jobs:
            j.state = "not run" if j.state == "waits" else j.state
        result("  FAILED   the bench cannot make containers here, so no scenario runs")
        return
    threads = [threading.Thread(target=one, args=(j,)) for j in jobs if j is not pilot]
    for t in threads:
        t.start()
        time.sleep(0.1)
    # What failed runs once more as soon as few others run.
    begun, more, quiet = set(), [], threading.Semaphore(QUIET)

    def again(job):
        with quiet:
            if not STOP.is_set():
                job.alone = scenario(Job(job.suite, job.name, 1, 1), programs[job.program], f"{job.name} once more")

    while True:
        left = sum(j.state in ("waits", "runs") for j in jobs if j.name != SOAK)
        if left <= QUIET and not STOP.is_set():
            for job in jobs:
                if job.state == "failed" and job.name != SOAK and job.name not in begun and TIMES.get(job.name, 1) == 1:
                    begun.add(job.name)
                    more.append(threading.Thread(target=again, args=(job,)))
                    more[-1].start()
        if not left:
            break
        time.sleep(0.5)
    for t in more + threads:
        t.join()


# ---------------------------------------------------------------------------
# The soaks and the tests


def stand(profile, program, bad):
    """A soak of three members, or of eight under load (tools/soak/soak.sh)."""
    program.ready.wait()
    label = f"soak {profile}"
    if program.wrong or STOP.is_set():
        bad.append(f"{label} did not run")
        return
    name, script = f"soak-{profile}-{time.strftime('%d%H%M%S')}", str(ROOT / "tools/soak/soak.sh")
    folder, log = WORK / name, WORK / f"{name}.log"
    env = {"SOAK_NAME": f"benchcheck-{name}", "SOAK_DIR": str(folder), "SOAK_PROFILE": profile,
           "SOAK_FOR": str(HOURS * 3600)}
    began = time.time()
    path, wrong = run(label, ["sh", script, "run", str(program.static)], ROOT, env, HOURS * 60 + LIMIT)
    subprocess.run(["sh", script, "stop"], env={**os.environ, **env}, stdin=subprocess.DEVNULL,
                   capture_output=True, check=False)
    text = log.read_text(errors="replace") if log.exists() else ""
    took = time.time() - began
    if wrong == "stopped":
        return
    if took < HOURS * 3600:
        wrong = f"it ran {long(took)} of {HOURS} h: {last_line(path)}"
    elif "soak verdict PASS" not in text:
        wrong = (re.findall(r"^.*soak verdict.*$", text, re.M) or ["it has no verdict"])[-1]
    else:
        wrong = None
    verdict = f"FAILED   {label}: {wrong}" if wrong else f"ok       {label}: its verdict is PASS"
    result(f"  {verdict} ({long(took)}, {program.name})")
    if wrong:
        bad.append(label)
        failure(label, f"{wrong}, logs {log} and {path}\n{text[-3000:]}")


def tests(bad):
    """The tests of this branch: the bench and the rules of the repository."""
    env = {"CARGO_TARGET_DIR": str(WORK / "target"), "CARGO_TERM_COLOR": "never"}

    def one(label, command):
        began = time.time()
        path, wrong = run(label, ["bash", "-c", command], ROOT, env)
        if wrong == "stopped":
            return
        result(f"  {'FAILED ' if wrong else 'ok     '}  {label} ({long(time.time() - began)})")
        if wrong:
            text = path.read_text(errors="replace")
            for line in FAILED_TEST.findall(text)[:20] or text.splitlines()[-5:]:
                result(f"             {line.strip()[:240]}")
            bad.append(label)
            failure(label, f"{wrong}, log {path}\n{text[-4000:]}")

    steps = [
        ("tests in Go", "go vet ./... && go test ./..."),
        ("tests in Rust", "cargo test --locked --workspace --no-fail-fast"),
        ("rules of the repository", "go run ./tools/repocheck"),
    ]
    threads = [threading.Thread(target=one, args=s) for s in steps]
    for t in threads:
        t.start()
    for t in threads:
        t.join()


# ---------------------------------------------------------------------------


def progress(jobs, done):
    """Says every half a minute what runs and how busy the processors are."""
    all_before, idle_before = busy()
    while not done.wait(SAY_EVERY):
        everything, idle = busy()
        share = 100 - 100 * (idle - idle_before) // max(1, everything - all_before)
        all_before, idle_before = everything, idle
        over = sum(j.state not in ("waits", "runs") for j in jobs)
        red = sum(j.state == "failed" for j in jobs)
        say(f"processors {share} % busy | scenarios {over} of {len(jobs)}, {red} failed | runs: "
            + ", ".join(sorted(GOING))[:300])


def missing():
    gone = [n for n in ("git", "go", "cargo", "rustup", "docker", "cc") if not shutil.which(n)]
    if gone:
        return f"this computer has no {', '.join(gone)}"
    if subprocess.run(["docker", "info"], capture_output=True, check=False).returncode:
        return "Docker does not answer this user"
    free = shutil.disk_usage(WORK).free >> 30
    return f"it needs {NEEDS_GB} GB on this disk, and {free} are free" if free < NEEDS_GB else None


def work(only):
    signal.signal(signal.SIGTERM, lambda *_: STOP.set())
    os.nice(19)
    # What the shell of a computer sets must not make a scenario or a test fail.
    os.umask(0o022)
    most = resource.getrlimit(resource.RLIMIT_NOFILE)[1]
    resource.setrlimit(resource.RLIMIT_NOFILE, (most, most))
    full = bool(os.environ.get("CBB_CHECK_FULL"))
    began = time.time()
    for old in (RESULT, FAILURES):
        old.unlink(missing_ok=True)
    shutil.rmtree(LOGS, ignore_errors=True)
    LOGS.mkdir()
    result(f"bench {output('git', 'rev-parse', '--short=8', 'HEAD')}, {CPUS} processors, {free_memory() >> 20} GB of "
           f"memory free, {JOBS} scenarios at once" + (f", soaks of {HOURS} h" if full or "soaks" in only else ""))
    say(find_go(WORK, ROOT / "go.mod"))
    if why := missing():
        result(f"STOPPED: {why}")
        return
    everything = not only
    many = everything or "scenarios" in only
    jobs = [j for j in scenarios() if j.name in only or many and (full or j.name not in LONG)]
    soaks = everything and full or "soaks" in only
    if soaks and not any(j.name == SOAK for j in jobs):
        jobs += [j for j in scenarios() if j.name == SOAK]
    if not soaks and SOAK not in only:
        jobs = [j for j in jobs if j.name != SOAK]
    known = {j.name for j in scenarios()} | {"scenarios", "soaks", "tests"}
    if unknown := [o for o in only if o not in known]:
        result(f"STOPPED: there is no {', '.join(unknown)}")
        return
    names = sorted({j.program for j in jobs} | ({EXCHANGED} if soaks else set()))
    programs = {n: Program(n) for n in names}
    done, bad = threading.Event(), []
    threads = [threading.Thread(target=progress, args=(jobs, done))]
    threads[0].start()
    try:
        fetch(names)
        if jobs:
            path, wrong = run("build of the bench", ["go", "build", "-o", str(BENCH), "./tools/bench"])
            if wrong:
                result(f"STOPPED: the bench does not build, see {path}")
                return
        parts = [threading.Thread(target=p.build) for p in programs.values()]
        if jobs:
            parts.append(threading.Thread(target=run_scenarios, args=(jobs, programs, threading.Semaphore(JOBS))))
        if soaks:
            parts += [threading.Thread(target=stand, args=(k, programs[EXCHANGED], bad)) for k in ("calm", "load")]
        if everything or "tests" in only:
            parts.append(threading.Thread(target=tests, args=(bad,)))
        for p in parts:
            p.start()
        for p in parts:
            p.join()
    except subprocess.CalledProcessError as e:
        result(f"STOPPED: {shlex.join(map(str, e.cmd))}: {e.stderr.strip()}")
        return
    finally:
        done.set()
    summary(jobs, bad, time.time() - began)


def summary(jobs, bad, took):
    failed = [j for j in jobs if j.state == "failed"]
    twice = [j.label for j in failed if getattr(j, "alone", None)]
    once = [j.label for j in failed if hasattr(j, "alone") and not j.alone]
    rest = [j.label for j in failed if not hasattr(j, "alone")]
    lost = [j.label for j in jobs if j.state in ("not run", "stopped", "waits")]
    for what, labels in (("failed twice", twice), ("failed beside the others, passed once more", once),
                         ("failed", rest + bad), ("did not run to the end", lost)):
        if labels:
            result(f"{what}: {', '.join(labels)}")
    good = sum(j.state == "ok" for j in jobs)
    verdict = "STOPPED" if STOP.is_set() else "FAILED" if failed or bad or lost else "PASSED"
    result(f"{verdict} in {long(took)}: {good} of {len(jobs)} scenarios passed, {len(failed) + len(bad)} parts failed")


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


def main():
    WORK.mkdir(exist_ok=True)
    os.environ["PATH"] += f":{Path.home() / '.cargo/bin'}"
    args, pid = sys.argv[1:], running()
    if args == ["stop"]:
        if not pid:
            return say("nothing runs")
        os.kill(pid, signal.SIGTERM)
        say("it ends, and removes its containers; up to two minutes")
    elif args[:1] == ["work"]:
        return work(args[1:])
    elif args and args != ["full"] and (args[0] != "only" or len(args) == 1):
        return print(__doc__)
    elif pid:
        say("it runs already, here is its log")
    else:
        if args == ["full"]:
            os.environ["CBB_CHECK_FULL"], args = "1", []
        with LOG.open("w") as log:
            command = [sys.executable, "-u", str(HERE / "run.py"), "work", *args[1:]]
            pid = subprocess.Popen(command, stdout=log, stderr=log, stdin=subprocess.DEVNULL,
                                   start_new_session=True).pid
        PID.write_text(str(pid))
        say("started; Ctrl-C ends only this view, the run goes on")
    with LOG.open() as log:
        if args == ["stop"]:
            log.seek(0, os.SEEK_END)
        try:
            while True:
                if text := log.read():
                    print(text, end="", flush=True)
                elif not alive(pid):
                    break
                time.sleep(0.5)
        except KeyboardInterrupt:
            return print(f"\nthe run goes on; {shlex.quote(sys.argv[0])} shows it again, with stop it ends")
    if RESULT.exists():
        print(f"\n===== result, also in {RESULT} =====\n{RESULT.read_text()}")
        if FAILURES.exists():
            print(f"===== what failed said is in {FAILURES}, the whole logs in {LOGS} =====")
    return None


main()
