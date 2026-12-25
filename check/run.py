#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""The whole check of this branch on one computer with many processors, with the
lowest priority, all at once: the tests, the bugs of planted.py, each of which the
tests must notice, and the long simulations, which take what the others leave. It
uses three quarters of the processors, prints what runs and writes a result.

    check/run.py              start, or watch what runs already
    check/run.py stop         stop it
    check/run.py only NAME..  start these steps alone ("tests", "bugs",
                              "simulations", or the name of one step)

Everything is written under check/work. ANDROID_ENV names a file to read
before the Android build, if that needs one. A step whose tools are missing is
not run, and the result says so.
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

from planted import PLANTED, UNPLANTED

HERE = Path(__file__).resolve().parent
WORK = HERE / "work"
TREE = WORK / "tree"
LOGS = WORK / "logs"
LOG, PID, RESULT = WORK / "log.txt", WORK / "pid", WORK / "result.txt"
CPUS = sorted(os.sched_getaffinity(0))
CPUS = CPUS[: max(1, len(CPUS) * 3 // 4)]
SAY_EVERY = 10
NEEDS_GB = 80
BUG_WORKERS = max(1, min(4, len(CPUS) // 6))
PART = 8

# Runs that once found something, by the variable that names one.
SINGLE = [("CBB_SIM_JOINED", n) for n in (32, 81047, 83001, 85309, 86192)] + [("CBB_SIM_MOVED", 70216)]
# Name, test, first number, runs.
LONG = [
    ("a group", "a_group_in_any", 300_001, 20_000),
    ("groups that move", "a_group_that_moves", 300_001, 5_000),
    ("new groups", "a_group_made", 300_001, 5_000),
    ("devices that join", "devices_that", 87_001, 5_000),
]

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


def long(seconds):
    return f"{int(seconds) // 60} min {int(seconds) % 60:02} s"


def environment(target, **more):
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_TERM_COLOR="never", CARGO_INCREMENTAL="0",
               CARGO_PROFILE_DEV_DEBUG="0")
    env.update({k: str(v) for k, v in more.items()})
    return env


# ---------------------------------------------------------------------------
# The tests


class Step:
    def __init__(self, name, command, needs=(), after=(), env=None, check=None, target=None):
        self.name, self.command, self.needs, self.after = name, command, needs, after
        # One of its own, so that cargo does not wait for another step.
        self.target = target
        self.env, self.check = env or {}, check
        self.log = LOGS / (re.sub(r"\W+", "-", name) + ".txt")
        self.state = "waits"


# The service's tests need a private network of their own: another interface of
# the computer, as Docker's, confuses those that look for devices in it.
SERVICE = """
set -e
(cd internal/service && go test -c -o "$OUT/service.test" .)
cat > "$OUT/net.sh" <<'END'
set -e
ip link set lo up
ip link add v0 type veth peer name v1
ip addr add 10.77.0.2/24 dev v0
ip addr add 10.77.0.3/24 dev v1
ip link set v0 up
ip link set v1 up
ip route add default dev v0
exec "$@"
END
cd internal/service
export CBB_TEST_RUST_SERVICE="$CARGO_TARGET_DIR/release/cbb"
unset HTTPS_PROXY https_proxy HTTP_PROXY http_proxy
if unshare -Urnpf --mount-proc sh -c 'ip link set lo up && ip link add v0 type veth peer name v1' 2>/dev/null; then
    echo "in a network of its own"
    unshare -Urnpf --mount-proc sh "$OUT/net.sh" "$OUT/service.test" -test.v -test.timeout 60m
else
    echo "NOTE in the network of this computer: a network of its own is not allowed here"
    "$OUT/service.test" -test.v -test.timeout 60m
fi
"""

ANDROID = """
if [ -n "${ANDROID_ENV:-}" ]; then . "$ANDROID_ENV"; fi
unset CARGO_TARGET_DIR
command -v java >/dev/null || { echo "MISSING java"; exit 77; }
[ -n "${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}" ] || { echo "MISSING ANDROID_HOME"; exit 77; }
cd apps/android
"""


def tests():
    target = TREE / "target"
    ffi = target / "debug/libcbb_ffi.a"
    test = "cargo test --locked --no-fail-fast "
    rust, go = ("cargo", "cc"), ("go",)

    def own(name):
        return WORK / f"target-{name}"

    return [
        Step("core", test + "-p cbb-core --all-features", rust, target=own("core")),
        Step("core, records of full size", test + "-p cbb-core --features std,tls,web records", rust, (),
             {"CBB_FULL_SIZE": 1}, target=own("records")),
        Step("engine", test + "-p cbb-engine --features cpb,faults", rust, target=own("engine")),
        Step("cbb", test + "-p cbb-member", rust, target=own("cbb")),
        Step("the rest of Rust", test + "--workspace --exclude cbb-core --exclude cbb-engine --exclude cbb-member",
             rust, target=own("rest")),
        Step("build of the service", "cargo build --locked --release -p cbb-member --features testhooks && "
             'CGO_ENABLED=0 go build -tags testhooks -o "$CARGO_TARGET_DIR/release/cbb-helper" ./cmd/cbb-helper',
             rust + go),
        Step("service", SERVICE, go + ("unshare", "ip"), ["build of the service"]),
        Step("Go", "go vet ./... && go test ./...", go),
        Step("Go, connector with the service", "go test -count=1 -v ./internal/connector", go,
             ["build of the service"], {"CBB_TEST_RUST_SERVICE": target / "release/cbb"}),
        Step("build for the phones' tests", "cargo build --locked -p cbb-ffi", rust),
        Step("HarmonyOS", "sh apps/harmony/nodetest/run.sh", ("node", "npm", "cc"), ["build for the phones' tests"],
             {"CBB_FFI_LIB": ffi, "TMPDIR": WORK / "tmp-harmony"}),
        Step("Aurora", "sh apps/silica/tests/qt/run.sh", ("c++", "pkg-config"), ["build for the phones' tests"],
             {"CBB_FFI_LIB": ffi, "TMPDIR": WORK / "tmp-aurora"}, "pkg-config --exists Qt5Core Qt5Gui Qt5Test"),
        Step("Android, shared code", ANDROID + "./gradlew --console=plain -p kit test --continue"),
        Step("Android, app", ANDROID + "./gradlew --console=plain :app:testFullDebugUnitTest "
             ":app:testFdroidDebugUnitTest :shared:testDebugUnitTest --continue", (), ["Android, shared code"]),
    ]


CARGO = re.compile(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", re.M)
GO = re.compile(r"^--- (PASS|FAIL|SKIP): (\S+)", re.M)
NODE = re.compile(r"^\S* ?(pass|fail|skipped) (\d+)$", re.M)
QT = re.compile(r"^Totals: (\d+) passed, (\d+) failed, (\d+) skipped", re.M)
BAD = re.compile(
    r"^(?:test (.+) \.\.\. FAILED|\s*--- FAIL: (\S+).*|FAIL!  : (.+)|(FAIL\s+\S+.*)|(error(?:\[\w+\])?: .+)|"
    r"\s*✖ (.+)|(.+ > .+ FAILED)|(e: .+)|(panic: .+))$", re.M)


def counted(text):
    """What a log counts, as passed, failed and skipped."""
    n = [0, 0, 0]
    for found in CARGO.findall(text) + QT.findall(text):
        n = [a + int(b) for a, b in zip(n, found)]
    for how, _ in GO.findall(text):
        n[("PASS", "FAIL", "SKIP").index(how)] += 1
    for how, many in NODE.findall(text):
        n[("pass", "fail", "skipped").index(how)] += int(many)
    return f"{n[0]} passed, {n[1]} failed, {n[2]} skipped" if any(n) else ""


def broken(text):
    """The lines of a log that name what failed, each once."""
    return list(dict.fromkeys(next(filter(None, m)).strip() for m in BAD.findall(text)))


def sections(text):
    """The words of the Rust and Go tests that failed."""
    found = re.findall(r"^---- .+? ----\n(?:.*\n){1,12}", text, re.M)
    return found + re.findall(r"^\s*--- FAIL: .*\n(?:\s{4,}.*\n){0,12}", text, re.M)


def missing(step):
    gone = [n for n in step.needs if not shutil.which(n)]
    if not gone and step.check and subprocess.run(step.check, shell=True, capture_output=True, check=False).returncode:
        gone = [step.check.split("--exists ")[-1]]
    return gone


def run_step(step):
    start = time.time()
    (WORK / "out").mkdir(exist_ok=True)
    if "TMPDIR" in step.env:
        Path(step.env["TMPDIR"]).mkdir(exist_ok=True)
    env = environment(step.target or TREE / "target", OUT=WORK / "out", **step.env)
    with step.log.open("w") as out:
        step.code = subprocess.run(["bash", "-c", step.command], cwd=TREE, env=env, stdout=out, stderr=out,
                                   stdin=subprocess.DEVNULL, check=False).returncode
    if step.target:
        shutil.rmtree(step.target, ignore_errors=True)
    text = step.log.read_text(errors="replace")
    took = long(time.time() - start)
    if step.code == 77 and (why := re.findall(r"^MISSING .+$", text, re.M)):
        step.state = "not run"
        return result(f"  NOT RUN  {step.name}: {why[-1].lower()}", TESTS)
    step.state = "ok" if step.code == 0 else "failed"
    note = "".join(f"; {n}" for n in re.findall(r"^NOTE (.+)$", text, re.M))
    head = "  ok      " if step.code == 0 else "  FAILED  "
    result(f"{head} {step.name}: {counted(text) or 'done'} ({took}){note}", TESTS)
    if step.code:
        names = broken(text)
        for line in names[:40]:
            result(f"             {line[:240]}", TESTS)
        if len(names) > 40:
            result(f"             and {len(names) - 40} more, see {step.log}", TESTS)
        shown = "".join(sections(text)[:12]) or "\n".join(text.splitlines()[-25:])
        with (WORK / "failures.txt").open("a") as f:
            f.write(f"\n######## {step.name} (exit {step.code})\n{shown}\n")
    return None


def last_line(path):
    try:
        with path.open("rb") as f:
            f.seek(max(0, path.stat().st_size - 2000))
            lines = [x.strip() for x in f.read().decode(errors="replace").splitlines() if x.strip()]
        return lines[-1][:110] if lines else ""
    except OSError:
        return ""


def run_tests(only):
    steps = tests()
    if only:
        wanted = {s.name for s in steps if s.name in only}
        for _ in steps:
            wanted |= {a for s in steps if s.name in wanted for a in s.after if "build" in a}
        steps = [s for s in steps if s.name in wanted]
    names = {s.name: s for s in steps}
    result(f"TESTS, {len(steps)} steps", TESTS)
    going, said = {}, time.time()
    while any(s.state in ("waits", "runs") for s in steps):
        for s in steps:
            before = [names[a] for a in s.after if a in names]
            if s.state != "waits" or any(b.state in ("waits", "runs") for b in before):
                continue
            if lost := [b.name for b in before if "build" in b.name and b.state != "ok"]:
                s.state = "not run"
                result(f"  NOT RUN  {s.name}: {lost[0]} did not work", TESTS)
            elif gone := missing(s):
                s.state = "not run"
                result(f"  NOT RUN  {s.name}: this computer has no {', '.join(gone)}", TESTS)
            else:
                s.state = "runs"
                say(f"starts: {s.name}")
                going[s.name] = threading.Thread(target=run_step, args=(s,))
                going[s.name].start()
        if time.time() - said >= SAY_EVERY:
            said = time.time()
            runs = [s for s in steps if s.state == "runs"]
            done = sum(s.state not in ("waits", "runs") for s in steps)
            say(f"tests: {done} of {len(steps)} steps done, running:")
            for s in runs:
                say(f"    {s.name}: {last_line(s.log)}")
        time.sleep(0.5)
    for t in going.values():
        t.join()
    return sum(s.state == "failed" for s in steps)


# ---------------------------------------------------------------------------
# The planted bugs


def bug(tree, target, number, planted):
    """Plants one bug, and says what the tests made of it."""
    name, args, env, file, *changes = planted
    path, log = tree / (file or "."), LOGS / f"bug-{number:02}.txt"
    before = after = path.read_text() if file else ""
    for old, new in changes:
        if after.count(old) != 1:
            return f"  NOT PLANTED  {name}: the text is there {after.count(old)} times"
        after = after.replace(old, new)
    start = time.time()
    cargo = ["cargo", "test", "--locked", "--no-fail-fast", *args]
    more = {"CARGO_BUILD_JOBS": max(2, len(CPUS) // BUG_WORKERS), **env}
    if "--release" in args:
        more |= {"CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS": "true", "CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS": "true"}
    try:
        if file:
            path.write_text(after)
        with log.open("w") as out:
            build = subprocess.run([*cargo, "--no-run"], cwd=tree, env=environment(target, **more), stdout=out,
                                   stderr=out, stdin=subprocess.DEVNULL, check=False)
            if build.returncode:
                return f"  NOT BUILT  {name}: see {log}"
            out.flush()
            try:
                ran = subprocess.run(cargo, cwd=tree, env=environment(target, **more), stdout=out, stderr=out,
                                     stdin=subprocess.DEVNULL, timeout=3600, check=False).returncode
            except subprocess.TimeoutExpired:
                return f"  {'caught ' if file else 'FAILED '}    {name}: the tests hang ({long(time.time() - start)})"
    finally:
        if file:
            path.write_text(before)
    took = long(time.time() - start)
    failed = [x for x in broken(log.read_text(errors="replace")) if not x.startswith("error")]
    if not file:
        # What fails without a bug says nothing about one.
        return f"  {'ok     ' if ran == 0 else 'FAILED '}    {name}: {', '.join(failed[:9]) or 'they pass'} ({took})"
    if ran == 0:
        return f"  MISSED     {name} ({took})"
    return f"  caught     {name}: {', '.join(failed[:3])[:200] or 'the tests ended early'} ({took})"


def run_bugs(only):
    todo, done = queue.Queue(), []
    chosen = [(n, p) for n, p in enumerate(PLANTED, 1) if not only or p[0].split(":")[0] in only]
    # First the same tests without a bug.
    chosen = [(90 + n, p) for n, p in enumerate(UNPLANTED) if any(p[1] == c[1][1] for c in chosen)] + chosen
    for one in chosen:
        todo.put(one)
    result(f"PLANTED BUGS, {len(chosen)} steps, {BUG_WORKERS} at a time", BUGS)
    running = {}

    def worker(slot):
        tree, target = WORK / f"bugs-{slot}", WORK / f"bugs-{slot}-target"
        unpack(tree)
        while True:
            try:
                number, planted = todo.get_nowait()
            except queue.Empty:
                running.pop(slot, None)
                shutil.rmtree(target, ignore_errors=True)
                return
            running[slot] = planted[0]
            try:
                verdict = bug(tree, target, number, planted)
            except Exception as e:  # one bug must not end the others
                verdict = f"  NOT RUN    {planted[0]}: {e!r}"
            done.append(verdict)
            result(verdict, BUGS)

    workers = [threading.Thread(target=worker, args=(n,)) for n in range(BUG_WORKERS)]
    for w in workers:
        w.start()
    said = time.time()
    while any(w.is_alive() for w in workers):
        if time.time() - said >= SAY_EVERY:
            said = time.time()
            say(f"planted bugs: {len(done)} of {len(chosen)} done, now: {'; '.join(running.values())[:200]}")
        time.sleep(0.5)
    return sum(not d.startswith(("  caught", "  ok")) for d in done)


# ---------------------------------------------------------------------------
# The simulations

FAILED = re.compile(r"^run (\d+): (.*)$", re.M)


def build_simulation():
    say("the simulation is built, a few minutes ...")
    env = environment(WORK / "sim-target", CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS="true",
                      CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS="true")
    command = ["cargo", "test", "--release", "--locked", "-p", "cbb-core", "--test", "simulation", "--no-run"]
    built = subprocess.run(command, cwd=TREE, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                           check=False)
    (LOGS / "simulation-build.txt").write_text(built.stdout)
    found = re.search(r"Executable .*simulation\.rs \((\S+)\)", built.stdout)
    if built.returncode or not found:
        return None
    kept = WORK / "simulation"
    shutil.copy(TREE / found[1], kept)
    return kept


class Part:
    """A few runs in one process, which runs when a processor has nothing else."""

    def __init__(self, program, test, env, first, runs, slot):
        self.first, self.runs, self.slot, self.start = first, runs, slot, time.time()
        self.path = WORK / f"part-{slot}.txt"
        with self.path.open("w") as out:
            self.process = subprocess.Popen(
                [program, test, "--nocapture"], cwd=TREE / "core", env=dict(os.environ, **env), stdout=out, stderr=out,
                stdin=subprocess.DEVNULL, preexec_fn=lambda: os.sched_setscheduler(0, os.SCHED_IDLE, os.sched_param(0)))

    def over(self):
        if time.time() - self.start > 4 * 3600:
            self.process.kill()
        return self.process.poll() is not None

    def failure(self):
        if self.process.returncode == 0:
            return None
        text = self.path.read_text(errors="replace")
        found = [(int(n), why) for n, why in FAILED.findall(text)]
        return min(found) if found else (self.first, f"ended with {self.process.returncode}: {text[-600:]}")


def simulate(label, program, parts):
    """Makes the parts (test, environment, first number, runs). The failures."""
    slots, going, failed, done = list(range(len(CPUS))), [], [], 0
    count, start = sum(p[3] for p in parts), time.time()
    todo, said = list(parts), start
    while todo or going:
        while todo and slots:
            going.append(Part(program, *todo.pop(0), slots.pop()))
        for part in [p for p in going if p.over()]:
            going.remove(part)
            slots.append(part.slot)
            done += part.runs
            if failure := part.failure():
                failed.append(failure)
                say(f"{label}: run {failure[0]} FAILS: {failure[1][:200]}")
                kept = LOGS / f"failed-{re.sub(r'[^a-z]+', '-', label)}-{failure[0]}.txt"
                kept.write_bytes(part.path.read_bytes())
        if time.time() - said >= SAY_EVERY and (todo or going):
            said = time.time()
            speed = done / (said - start)
            left = long((count - done) / speed) if speed else "?"
            say(f"{label}: {done} of {count} runs, {len(failed)} failed, about {left} more")
        time.sleep(0.1)
    result(f"  {'FAILED ' if failed else 'ok     '}  {label}: {count} runs, {len(failed)} failed "
           f"({long(time.time() - start)})", RUNS)
    for number, why in sorted(failed)[:20]:
        result(f"             run {number}: {why[:400]}", RUNS)
    return len(failed)


def run_simulations():
    result("SIMULATIONS", RUNS)
    program = build_simulation()
    if not program:
        result(f"  FAILED   the simulation does not build, see {LOGS / 'simulation-build.txt'}", RUNS)
        return 1
    single = [("devices_that" if name.endswith("JOINED") else "a_group_that_moves", {name: str(n)}, n, 1)
              for name, n in SINGLE]
    failed = simulate("runs that once found something", program, single)
    for label, test, first, count in LONG:
        parts = [(test, {"CBB_SIM_FIRST": str(n), "CBB_SIM_RUNS": str(PART)}, n, PART)
                 for n in range(first, first + count, PART)]
        failed += simulate(label, program, parts)
    return failed


# ---------------------------------------------------------------------------


def unpack(tree):
    shutil.rmtree(tree, ignore_errors=True)
    subprocess.run(["git", "clone", "-q", "--shared", HERE.parent, tree], check=True)


def work(only):
    os.nice(19)
    os.sched_setaffinity(0, CPUS)
    begun = time.time()
    for old in (RESULT, WORK / "failures.txt"):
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
    unpack(TREE)
    names = [s.name for s in tests()]
    is_step = [o for o in only if o in names]
    is_bug = [o for o in only if re.fullmatch(r"[a-z]+ \d+", o)]
    counts = {}

    def beside(part, words, function, *args):
        def whole():
            try:
                counts[part] = f"{function(*args)} {words}"
            except Exception as e:  # what broke here must not end the others
                counts[part] = f"STOPPED before the end, {words}: {e!r}"
                result(f"  FAILED   {counts[part]}", part)

        threads.append(threading.Thread(target=whole))
        threads[-1].start()

    threads = []
    if not only or "tests" in only or is_step:
        beside(TESTS, "steps of the tests failed", run_tests, is_step)
    if not only or "bugs" in only or is_bug:
        beside(BUGS, "planted bugs not caught", run_bugs, is_bug)
    if not only or "simulations" in only:
        beside(RUNS, "simulations failed", run_simulations)
    for t in threads:
        t.join()
    said = ", ".join(counts[n] for n in sorted(counts)) or "no step has this name"
    result(f"DONE in {long(time.time() - begun)}: {said}", END)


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
    args, pid = sys.argv[1:], running()
    if args == ["stop"]:
        if pid:
            os.killpg(pid, signal.SIGTERM)
        return say("stopped" if pid else "nothing runs")
    if args[:1] == ["work"]:
        return work(args[1:])
    if args and args[0] != "only":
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
        if (WORK / "failures.txt").exists():
            print(f"===== what the failed tests said is in {WORK / 'failures.txt'} =====")
    return None


main()
