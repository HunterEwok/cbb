#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""The whole check of this branch on one computer with many processors, with the
lowest priority, all at once: the tests and the rules, the tests of the exchange
again and again, fuzzing, the mistakes of planted.py, each of which the tests must
notice, and the simulations, which take what the others leave. It uses three
quarters of the processors, prints what runs and writes a result.

    exchange-check/run.py              start, or watch what runs already
    exchange-check/run.py stop         stop it
    exchange-check/run.py only NAME..  start these alone ("tests", "bugs",
                                       "simulations", or the name of one step)

Everything is written under exchange-check/work. Without Go on this computer the
version of go.mod is taken from go.dev into that folder. A step whose other tools
are missing is not run, and the result says so. REPEAT, FUZZ and SIMULATE are the
minutes of each repeated test, of each fuzz target and of all the simulations.
"""

import os
import queue
import re
import shlex
import shutil
import signal
import subprocess
import sys
import threading
import time
from pathlib import Path

from golang import find_go
from planted import AWAY, COMMANDS, CONTENT, ENGINE, PLANTED, SERVER, TROUBLES

HERE = Path(__file__).resolve().parent
WORK = HERE / "work"
TREE = WORK / "tree"
LOGS = WORK / "logs"
LOG, PID, RESULT, FAILURES = WORK / "log.txt", WORK / "pid", WORK / "result.txt", WORK / "failures.txt"
BASE = "327e7a2dbe9b6e13210619f29fef92fde0569f17"
ARM = "aarch64-unknown-linux-gnu"
CPUS = sorted(os.sched_getaffinity(0))
CPUS = CPUS[: max(1, len(CPUS) * 3 // 4)]
SAY_EVERY = 10
NEEDS_GB = 80
BUG_WORKERS = max(1, min(4, len(CPUS) // 6))
REPEAT, FUZZ, SIMULATE = (int(os.environ.get(n, m)) for n, m in [("REPEAT", 6), ("FUZZ", 5), ("SIMULATE", 45)])
TIMES = 50
REPEATED = [
    ("over the servers", AWAY), ("files", CONTENT), ("commands", COMMANDS), ("troubles", TROUBLES),
    ("the server", SERVER), ("the server's client", ENGINE),
]
SIMULATIONS = [
    ("a group in trouble", "a_group_in"),
    ("a group that moves", "a_group_that"),
    ("a group that is made", "a_group_made"),
    ("devices that join", "devices_that"),
    ("devices far from each other", "devices_far"),
]
FIRST, PART = 200_001, 8  # the first number, and how many runs one process makes at once

SAID = threading.Lock()
# The lines of the result: about the whole, the tests, the bugs, the simulations, the end.
WHOLE, TESTS, BUGS, RUNS, END = range(5)
LINES = [[], [], [], [], []]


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
    return re.sub(r"\W+", "-", label).strip("-")


def environment(target, **more):
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_TERM_COLOR="never", CARGO_INCREMENTAL="0",
               CARGO_PROFILE_DEV_DEBUG="0")
    env.update({k: str(v) for k, v in more.items()})
    return env


# ---------------------------------------------------------------------------
# The tests


class Step:
    def __init__(self, name, command, needs=(), after=(), env=None, check=None, cwd=".", own=True, again=False):
        self.name, self.command, self.needs, self.after = name, command, needs, after
        # A folder of its own to build in, so that cargo does not wait for another step.
        self.target = WORK / f"target-{slug(name)}" if own else None
        # Whether it runs once more alone when it fails beside the others.
        self.env, self.check, self.cwd, self.again = env or {}, check, cwd, again
        self.log = LOGS / f"{slug(name)}.txt"
        self.state = "waits"


REPEATS = """
cargo test --locked {tests} --no-run || exit 1
end=$(( $(date +%s) + {seconds} )); n=0
while [ $n -lt {times} ] && [ $(date +%s) -lt $end ]; do
    cargo test --locked {tests} || {{ echo "error: time $((n + 1)) failed"; exit 1; }}
    n=$((n + 1))
done
echo "NOTE $n times"
"""

ARM_TESTS = f"""
emulator=$(command -v qemu-aarch64-static || command -v qemu-aarch64) || {{ echo "MISSING qemu-aarch64"; exit 77; }}
command -v aarch64-linux-gnu-gcc >/dev/null || {{ echo "MISSING aarch64-linux-gnu-gcc"; exit 77; }}
rustup target list --installed | grep -qx {ARM} || {{ echo "MISSING the Rust target {ARM}"; exit 77; }}
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$emulator -L /usr/aarch64-linux-gnu"
cargo test --locked -p cbb-mailbox --target {ARM}
"""


def fuzzing():
    """The build of the targets of each crate, and then every target by itself."""
    steps, there = [], "cargo +nightly fuzz --version"
    for crate in ("core", "member"):
        build, shared = f"build of the fuzz targets, {crate}", {"CARGO_TARGET_DIR": WORK / f"target-fuzz-{crate}"}
        steps.append(Step(build, f"{there} >/dev/null 2>&1 || {{ echo 'MISSING nightly Rust with cargo-fuzz'; exit 77; }}\n"
                          "cargo +nightly fuzz build", ("cargo",), env=shared, cwd=crate, own=False))
        for path in sorted((TREE / crate / "fuzz/fuzz_targets").glob("*.rs")):
            # Its own folder to write new input to, and the seeds beside it.
            fresh, seeds = WORK / "corpus" / crate / path.stem, TREE / crate / "fuzz/corpus" / path.stem
            fresh.mkdir(parents=True, exist_ok=True)
            folders = shlex.join(map(str, [fresh, *([seeds] if seeds.is_dir() else [])]))
            steps.append(Step(f"fuzz {crate} {path.stem}", f"cargo +nightly fuzz run {path.stem} {folders} -- "
                              f"-max_total_time={FUZZ * 60} -rss_limit_mb=2048", ("cargo",), [build], shared, cwd=crate,
                              own=False))
    return steps


def tests():
    test = "cargo test --locked --no-fail-fast "
    rust, go = ("cargo", "cc"), ("go",)
    parts = [("core", "cbb-core"), ("engine", "cbb-engine"), ("cbb", "cbb-member"), ("the server", "cbb-mailbox")]
    lint = "cargo clippy --version >/dev/null 2>&1 || { echo 'MISSING clippy'; exit 77; }\ncargo clippy --locked "
    return [
        *(Step(name, f"{test}-p {crate} --all-features", rust, again=True) for name, crate in parts),
        Step("the rest of Rust", test + "--workspace --all-features " + " ".join(f"--exclude {c}" for _, c in parts),
             rust, again=True),
        Step("Go", "go test -timeout 60m ./...", go, again=True, own=False),
        Step("go vet", "go vet ./...", go, own=False),
        Step("repocheck", f"go run ./tools/repocheck -tests-since {BASE}", go, own=False),
        Step("documentation", "go run ./tools/docs", go, own=False),
        Step("website", "go run ./tools/site check", go, own=False),
        Step("strings", "go run ./tools/strings -lint", go, own=False),
        Step("clippy", lint + "--workspace --all-targets -- -D warnings", rust),
        Step("clippy, all features", lint + "--workspace --all-targets --all-features -- -D warnings", rust),
        Step("clippy, cbb without features", lint + "-p cbb-member --no-default-features --all-targets -- -D warnings",
             rust),
        *(Step(f"again and again, {name}", REPEATS.format(tests=shlex.join(which), seconds=REPEAT * 60, times=TIMES),
               rust) for name, which in REPEATED),
        Step("the server on arm64", ARM_TESTS, rust),
        *fuzzing(),
    ]


CARGO = re.compile(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", re.M)
GO = re.compile(r"^(ok|FAIL)\s+\S+\s", re.M)
BAD = re.compile(
    r"^(?:test (.+) \.\.\. FAILED|\s*--- FAIL: (\S+).*|(FAIL\s+\S+.*)|(error(?:\[\w+\])?: .+)|(panic: .+)|"
    r"(SUMMARY: .+)|(WARNING: DATA RACE))$", re.M)


def counted(text):
    """What a log counts, as passed, failed and skipped."""
    n = [sum(map(int, column)) for column in zip(*CARGO.findall(text))]
    if n:
        return f"{n[0]} passed, {n[1]} failed, {n[2]} skipped"
    packages = GO.findall(text)
    return f"{packages.count('ok')} packages passed, {packages.count('FAIL')} failed" if packages else ""


def broken(text):
    """The lines of a log that name what failed, each once."""
    return list(dict.fromkeys(next(filter(None, m)).strip() for m in BAD.findall(text)))


def sections(text):
    """The words of the Rust and Go tests that failed."""
    found = re.findall(r"^---- .+? ----\n(?:.*\n){1,12}", text, re.M)
    return found + re.findall(r"^\s*--- FAIL: .*\n(?:\s{4,}.*\n){0,12}", text, re.M)


def run_step(step):
    start = time.time()
    env = environment(step.target or TREE / "target", **step.env)
    with step.log.open("w") as out:
        code = subprocess.run(["bash", "-c", step.command], cwd=TREE / step.cwd, env=env, stdout=out, stderr=out,
                              stdin=subprocess.DEVNULL, check=False).returncode
    if step.target:
        shutil.rmtree(step.target, ignore_errors=True)
    text = step.log.read_text(errors="replace")
    took = long(time.time() - start)
    if code == 77 and (why := re.findall(r"^MISSING (.+)$", text, re.M)):
        result(f"  NOT RUN  {step.name}: this computer has no {why[-1]}", TESTS)
        step.state = "not run"
        return
    note = "".join(f"; {n}" for n in re.findall(r"^NOTE (.+)$", text, re.M))
    result(f"  {'FAILED  ' if code else 'ok      '} {step.name}: {counted(text) or 'done'} ({took}){note}", TESTS)
    if code:
        names = broken(text) or text.splitlines()[-3:]
        for line in names[:40]:
            result(f"             {line[:240]}", TESTS)
        if len(names) > 40:
            result(f"             and {len(names) - 40} more, see {step.log}", TESTS)
        failure(f"{step.name} (exit {code}), log {step.log}",
                "".join(sections(text)[:12]) or "\n".join(text.splitlines()[-25:]))
    step.state = "failed" if code else "ok"


def guarded(step):
    try:
        run_step(step)
    except Exception as e:  # one step must not end the others
        result(f"  FAILED   {step.name}: {e!r}", TESTS)
        step.state = "failed"


def last_line(path):
    try:
        with path.open("rb") as f:
            f.seek(max(0, path.stat().st_size - 2000))
            lines = [x.strip() for x in f.read().decode(errors="replace").splitlines() if x.strip()]
        return lines[-1][:110] if lines else ""
    except OSError:
        return ""


def run_tests(only):
    """Runs the steps all at once. Those that failed and are worth another try."""
    steps = tests()
    if only:
        wanted = {s.name for s in steps if s.name in only}
        wanted |= {a for s in steps if s.name in wanted for a in s.after}
        steps = [s for s in steps if s.name in wanted]
    names = {s.name: s for s in steps}
    result(f"TESTS, {len(steps)} steps", TESTS)
    going, said = [], time.time()
    while any(s.state in ("waits", "runs") for s in steps):
        for s in steps:
            before = [names[a] for a in s.after]
            if s.state != "waits" or any(b.state in ("waits", "runs") for b in before):
                continue
            if lost := [b.name for b in before if b.state != "ok"]:
                s.state = "not run"
                say(f"  NOT RUN  {s.name}: {lost[0]} did not work")
            elif gone := [n for n in s.needs if not shutil.which(n)]:
                s.state = "not run"
                result(f"  NOT RUN  {s.name}: this computer has no {', '.join(gone)}", TESTS)
            else:
                s.state = "runs"
                say(f"starts: {s.name}")
                going.append(threading.Thread(target=guarded, args=(s,)))
                going[-1].start()
        if time.time() - said >= SAY_EVERY:
            said = time.time()
            say(f"tests: {sum(s.state not in ('waits', 'runs') for s in steps)} of {len(steps)} steps done, running:")
            for s in steps:
                if s.state == "runs":
                    say(f"    {s.name}: {last_line(s.log)}")
        time.sleep(0.5)
    for t in going:
        t.join()
    return steps


def run_alone(steps):
    """What failed beside everything else, once more with the computer to itself."""
    again = [s for s in steps if s.state == "failed" and s.again]
    if again:
        result("ALONE, what failed beside the others", TESTS)
    for s in again:
        alone = Step(f"{s.name}, alone", s.command, s.needs, env=s.env, cwd=s.cwd, own=s.target is not None)
        say(f"starts: {alone.name}, a few minutes")
        guarded(alone)
        s.state = "ok alone" if alone.state == "ok" else "failed"


# ---------------------------------------------------------------------------
# The planted mistakes


class Bug:
    """One mistake, or with no changes the tests as they are: what fails without
    a mistake says nothing about one."""

    def __init__(self, number, name, sets, changes):
        self.number, self.name, self.sets, self.changes = number, name, sets, changes
        self.trouble, self.failed, self.took = None, {}, 0

    def run(self, tree, target):
        start, before = time.time(), {}
        try:
            for file, old, new in self.changes:
                path = tree / file
                text = path.read_text()
                before.setdefault(path, text)
                if text.count(old) != 1:
                    self.trouble = f"NOT PLANTED, the text is there {text.count(old)} times in {file}"
                    return
                path.write_text(text.replace(old, new))
            for turn, which in enumerate(self.sets):
                self.look(tree, target, turn, which)
                if self.trouble:
                    return
        finally:
            for path, text in before.items():
                path.write_text(text)
            self.took = time.time() - start

    def look(self, tree, target, turn, which):
        log, cargo = LOGS / f"bug-{self.number:02}-{turn}.txt", ["cargo", "test", "--locked", "--no-fail-fast", *which]
        env = environment(target, CARGO_BUILD_JOBS=max(2, len(CPUS) // BUG_WORKERS))
        with log.open("w") as out:
            if subprocess.run([*cargo, "--no-run"], cwd=tree, env=env, stdout=out, stderr=out, stdin=subprocess.DEVNULL,
                              check=False).returncode:
                self.trouble = f"NOT BUILT, see {log}"
                return
            out.flush()
            try:
                code = subprocess.run(["timeout", "-k", "10", "1800", *cargo], cwd=tree, env=env, stdout=out, stderr=out,
                                      stdin=subprocess.DEVNULL, check=False).returncode
            finally:
                out.flush()
        failed = [x for x in broken(log.read_text(errors="replace")) if not x.startswith("error")]
        if code == 124:
            failed.append("the tests hang")
        elif code and not failed:
            failed.append("the tests ended early")
        self.failed[tuple(which)] = failed

    def verdict(self, usual):
        """What the tests made of it, without the tests that fail anyway."""
        if self.trouble:
            return "NOT RUN", self.trouble
        everything = [x for failed in self.failed.values() for x in failed]
        if not self.changes:
            return ("FAILED" if everything else "ok"), ", ".join(everything[:9]) or "they pass"
        new = [x for which, failed in self.failed.items() for x in failed if x not in usual.get(which, [])]
        if new:
            return "caught", ", ".join(new)[:200]
        return "MISSED", f"only what fails anyway: {', '.join(everything)[:160]}" if everything else "all tests pass"


def run_bugs(only):
    chosen = [Bug(n, f"mistake {n}: {name}", sets, changes) for n, (name, sets, changes) in enumerate(PLANTED, 1)
              if not only or f"mistake {n}" in only]
    sets = list(dict.fromkeys(tuple(s) for b in chosen for s in b.sets))
    plain = [Bug(90 + n, f"no mistake: {shlex.join(s)}", [list(s)], []) for n, s in enumerate(sets)]
    todo, done, now = queue.Queue(), [], {}
    for b in plain + chosen:
        todo.put(b)
    result(f"PLANTED MISTAKES, {len(chosen)} and {len(plain)} times the tests without one, {BUG_WORKERS} at a time", BUGS)

    def worker(slot):
        tree, target = WORK / f"bugs-{slot}", WORK / f"bugs-{slot}-target"
        unpack(tree)
        while True:
            try:
                b = todo.get_nowait()
            except queue.Empty:
                now.pop(slot, None)
                shutil.rmtree(target, ignore_errors=True)
                return
            now[slot] = b.name
            try:
                b.run(tree, target)
            except Exception as e:  # one mistake must not end the others
                b.trouble = repr(e)
            done.append(b)
            say(f"  over: {b.name} ({long(b.took)})")

    workers = [threading.Thread(target=worker, args=(n,)) for n in range(BUG_WORKERS)]
    for w in workers:
        w.start()
    said = time.time()
    while any(w.is_alive() for w in workers):
        if time.time() - said >= SAY_EVERY:
            said = time.time()
            say(f"planted mistakes: {len(done)} of {len(plain + chosen)} done, now: {'; '.join(now.values())[:240]}")
        time.sleep(0.5)
    # Only now is it known what fails without a mistake.
    usual, bad = {which: failed for b in plain for which, failed in b.failed.items()}, 0
    for b in plain + chosen:
        word, why = b.verdict(usual) if b in done else ("NOT RUN", "its worker ended early")
        bad += word not in ("caught", "ok")
        result(f"  {word:<8} {b.name}: {why} ({long(b.took)})", BUGS)
    return bad


# ---------------------------------------------------------------------------
# The simulations

FAILED = re.compile(r"^run (\d+): (.*)$", re.M)


def build_simulation():
    say("the simulation is built, a few minutes ...")
    env = environment(WORK / "target-simulation", CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS="true",
                      CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS="true")
    command = ["cargo", "test", "--release", "--locked", "-p", "cbb-core", "--all-features", "--test", "simulation",
               "--no-run"]
    built = subprocess.run(command, cwd=TREE, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT, text=True, check=False)
    log = LOGS / "simulation-build.txt"
    log.write_text(built.stdout)
    found = re.search(r"Executable .*simulation\.rs \((.+)\)", built.stdout)
    if built.returncode or not found:
        result(f"  FAILED   the simulation does not build, see {log}: {last_line(log)}", RUNS)
        return None
    kept = WORK / "simulation"
    shutil.copy(TREE / found[1], kept)
    return kept


class Part:
    """A few runs in one process, for a processor that has nothing else to do."""

    def __init__(self, program, label, test, first, slot):
        self.label, self.first, self.slot, self.start = label, first, slot, time.time()
        self.path = WORK / f"part-{slot}.txt"
        env = dict(os.environ, CBB_SIM_FIRST=str(first), CBB_SIM_RUNS=str(PART))
        with self.path.open("w") as out:
            self.process = subprocess.Popen(
                [program, test, "--nocapture"], cwd=TREE / "core", env=env, stdout=out, stderr=out,
                stdin=subprocess.DEVNULL, preexec_fn=lambda: os.sched_setscheduler(0, os.SCHED_IDLE, os.sched_param(0)))

    def over(self):
        if time.time() - self.start > 2 * 3600:
            self.process.kill()
        return self.process.poll() is not None

    def failures(self):
        text = self.path.read_text(errors="replace")
        if self.process.returncode == 0 and "0 passed" not in text:
            return []
        return [(int(n), why) for n, why in FAILED.findall(text)] or [
            (self.first, f"ended with {self.process.returncode}: {text[-600:].strip()}")]


def run_simulations():
    """All the simulations by turns until the time is over, on numbers that no
    earlier run had. How many runs failed."""
    result(f"SIMULATIONS, {SIMULATE} minutes", RUNS)
    program = build_simulation()
    if not program:
        return 1
    slots = list(range(max(1, 2 * len(CPUS) // PART)))
    going, turn, done, failed = [], 0, {label: 0 for label, _ in SIMULATIONS}, {label: [] for label, _ in SIMULATIONS}
    start = said = time.time()
    while going or time.time() - start < SIMULATE * 60:
        while slots and time.time() - start < SIMULATE * 60:
            label, test = SIMULATIONS[turn % len(SIMULATIONS)]
            going.append(Part(program, label, test, FIRST + turn // len(SIMULATIONS) * PART, slots.pop()))
            turn += 1
        for part in [p for p in going if p.over()]:
            going.remove(part)
            slots.append(part.slot)
            done[part.label] += PART
            for number, why in part.failures():
                failed[part.label].append((number, why))
                say(f"{part.label}: run {number} FAILS: {why[:200]}")
                (LOGS / f"failed-{slug(part.label)}-{number}.txt").write_bytes(part.path.read_bytes())
        if time.time() - said >= SAY_EVERY:
            said = time.time()
            say(f"simulations, {long(said - start)} of {SIMULATE} min: " + "; ".join(
                f"{label} {n} runs, {len(failed[label])} failed" for label, n in done.items()))
        time.sleep(0.1)
    for label, n in done.items():
        result(f"  {'FAILED  ' if failed[label] else 'ok      '} {label}: {n} runs from {FIRST}, {len(failed[label])} failed",
               RUNS)
        for number, why in sorted(failed[label])[:20]:
            result(f"             run {number}: {why[:400]}", RUNS)
    return sum(map(len, failed.values()))


# ---------------------------------------------------------------------------


def unpack(tree):
    shutil.rmtree(tree, ignore_errors=True)
    subprocess.run(["git", "clone", "-q", "--shared", HERE.parent, tree], check=True)


def work(only):
    os.nice(19)
    os.sched_setaffinity(0, CPUS)
    begun = time.time()
    for old in (RESULT, FAILURES):
        old.unlink(missing_ok=True)
    shutil.rmtree(LOGS, ignore_errors=True)
    LOGS.mkdir()
    head = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=HERE.parent, capture_output=True, text=True,
                          check=True).stdout.strip()
    free = shutil.disk_usage(WORK).free >> 30
    result(f"commit {head}, {len(CPUS)} processors, {free} GB free")
    if free < NEEDS_GB:
        result(f"STOPPED: it needs {NEEDS_GB} GB on this disk")
        return
    say(find_go(WORK, HERE.parent / "go.mod"))
    unpack(TREE)
    is_step, is_bug = [o for o in only if o in [s.name for s in tests()]], [o for o in only if re.fullmatch(r"mistake \d+", o)]
    if unknown := [o for o in only if o not in (*is_step, *is_bug, "tests", "bugs", "simulations")]:
        result(f"STOPPED: there is no {', '.join(unknown)}")
        return
    steps, counts, threads = [], {}, []

    def beside(part, words, function, *args):
        def whole():
            try:
                counts[part] = f"{function(*args)} {words}"
            except Exception as e:  # what broke here must not end the others
                counts[part] = f"STOPPED before the end, {words}: {e!r}"
                result(f"  FAILED   {counts[part]}", part)

        threads.append(threading.Thread(target=whole))
        threads[-1].start()

    if not only or "tests" in only or is_step:
        beside(TESTS, "steps of the tests", lambda: steps.extend(run_tests(is_step)) or len(steps))
    if not only or "bugs" in only or is_bug:
        beside(BUGS, "planted mistakes not caught", run_bugs, is_bug)
    if not only or "simulations" in only:
        beside(RUNS, "simulated runs failed", run_simulations)
    for t in threads:
        t.join()
    run_alone(steps)
    if steps:
        lost = sum(s.state == "not run" for s in steps)
        counts[TESTS] = (f"{sum(s.state == 'failed' for s in steps)} of {len(steps)} steps of the tests failed, "
                         f"{sum(s.state == 'ok alone' for s in steps)} passed only alone, {lost} did not run")
    result(f"DONE in {long(time.time() - begun)}: {', '.join(counts[n] for n in sorted(counts))}", END)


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
        if pid:
            os.killpg(pid, signal.SIGTERM)
        return say("stopped" if pid else "nothing runs")
    if args[:1] == ["work"]:
        return work(args[1:])
    if args and (args[0] != "only" or len(args) == 1):
        return print(__doc__)
    if pid:
        say("it runs already, here is its log")
    else:
        with LOG.open("w") as log:
            command = [sys.executable, "-u", str(HERE / "run.py"), "work", *args[1:]]
            pid = subprocess.Popen(command, stdout=log, stderr=log, stdin=subprocess.DEVNULL,
                                   start_new_session=True).pid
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
            return print(f"\nthe check goes on; {shlex.quote(sys.argv[0])} shows it again, with stop it ends")
    if RESULT.exists():
        print(f"\n===== result, also in {RESULT} =====\n{RESULT.read_text()}")
        if FAILURES.exists():
            print(f"===== what the failed tests said is in {FAILURES} =====")
    return None


if __name__ == "__main__":
    main()
