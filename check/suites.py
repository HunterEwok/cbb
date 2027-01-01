# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""The tests and the rules of the repository. All tests in Rust are built once, and
then every test program runs beside the others; those of the exchange run again and
again, for a mistake that shows only now and then."""

import json
import os
import re
import shlex
import shutil
import threading
import time
from pathlib import Path

from common import (
    CPUS, DOING, FULL, LOGS, STOP, TESTS, TREE, WORK, environment, failure, long, number, output, result, run, say,
    slug,
)

TARGET = WORK / "target"  # one for all the tests, so that nothing is built twice
RELEASE = WORK / "target-service"
BUILD = "build of the tests in Rust"
MAIN = "4e0bb871552fa579a16ca2bdfbd536b42f5410ce"  # where the branch begins
REPEAT = number("REPEAT", 5, 15)  # minutes of each repeated test at most
FUZZ = number("FUZZ", 2, 5)  # minutes of each fuzz target
TIMES, BESIDE = 48, 4  # how often a test is repeated, and how many of these run at once
REPEATED = [
    ("cbb-core", "away"), ("cbb-core", "content"), ("cbb-core", "commands"), ("cbb-core", "troubles"),
    ("cbb-core", "joining"), ("cbb-mailbox", "cbb_mailbox"), ("cbb-engine", "mailbox"), ("cbb-engine", "joining"),
]

CARGO = re.compile(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", re.M)
GO = re.compile(r"^--- (PASS|FAIL|SKIP): ", re.M)
PACKAGES = re.compile(r"^(ok|FAIL)\s+\S+\s", re.M)
NODE = re.compile(r"^\S* ?(pass|fail|skipped) (\d+)$", re.M)
QT = re.compile(r"^Totals: (\d+) passed, (\d+) failed, (\d+) skipped", re.M)
BAD = re.compile(
    r"^(?:test (.+?)(?: - should panic)? \.\.\. FAILED|\s*--- FAIL: (\S+).*|FAIL!  : (.+)|(FAIL\s+\S+.*)|"
    r"(error(?:\[\w+\])?: .+)|\s*✖ (.+)|(.+ > .+ FAILED)|(e: .+)|(panic: .+)|(SUMMARY: .+)|"
    r"(WARNING: DATA RACE))$", re.M)


def counted(text):
    """What a log counts, in words."""
    n = [0, 0, 0]
    for found in CARGO.findall(text) + QT.findall(text):
        n = [a + int(b) for a, b in zip(n, found, strict=True)]
    for how in GO.findall(text):
        n[("PASS", "FAIL", "SKIP").index(how)] += 1
    for how, many in NODE.findall(text):
        n[("pass", "fail", "skipped").index(how)] += int(many)
    if any(n):
        return f"{n[0]} passed, {n[1]} failed, {n[2]} skipped"
    packages = PACKAGES.findall(text)
    return f"{packages.count('ok')} packages passed, {packages.count('FAIL')} failed" if packages else ""


def broken(text):
    """The lines of a log that name what failed, each once."""
    return list(dict.fromkeys(next(filter(None, m)).strip() for m in BAD.findall(text)))


def sections(text):
    """The words of the Rust and Go tests that failed."""
    found = re.findall(r"^---- .+? ----\n(?:.*\n){1,14}", text, re.M)
    return found + re.findall(r"^\s*--- FAIL: .*\n(?:\s{4,}.*\n){0,14}", text, re.M)


class Step:
    """One command of the check. `again` makes the command that repeats only what
    failed, from the log. What is not over after `minutes` hangs."""

    def __init__(self, name, command, needs=(), after=None, env=None, cwd=".", target=TARGET, again=None,
                 minutes=120):
        self.name, self.command, self.needs, self.after = name, command, needs, after
        self.env, self.cwd, self.target, self.again = env or {}, cwd, target, again
        self.minutes, self.hangs = minutes, False
        self.log = LOGS / f"{slug(name)}.txt"
        self.state, self.then = "waits", None

    def go(self):
        try:
            self.look()
        except Exception as e:  # one step must not end the others
            self.state = "failed"
            result(f"  FAILED   {self.name}: {e!r}", TESTS)

    def look(self):
        start = time.time()
        if lost := [n for n in self.needs if not shutil.which(n)]:
            self.state = "not run"
            return result(f"  NOT RUN  {self.name}: this computer has no {', '.join(lost)}", TESTS)
        code = run(["bash", "-c", self.command], self.log, TREE / self.cwd, environment(self.target, **self.env),
                   self.minutes)
        text = self.log.read_text(errors="replace")
        if STOP.is_set():
            self.state = "not run"
            return None
        if code == 77 and (why := re.findall(r"^MISSING (.+)$", text, re.M)):
            self.state = "not run"
            return result(f"  NOT RUN  {self.name}: this computer has no {why[-1]}", TESTS)
        self.state = "failed" if code else "ok"
        if code is None:
            self.state, self.hangs = "failed", True
        notes = "".join(f"; {n}" for n in re.findall(r"^NOTE (.+)$", text, re.M))
        head = "ok      " if self.state == "ok" else "FAILED  "
        result(f"  {head} {self.name}: {counted(text) or 'done'} ({long(time.time() - start)}){notes}", TESTS)
        if self.state == "failed":
            names = broken(text) or text.splitlines()[-3:]
            for line in names[:40]:
                result(f"             {line[:240]}", TESTS)
            if len(names) > 40:
                result(f"             and {len(names) - 40} more, see {self.log}", TESTS)
            failure(f"{self.name} (exit {code}), log {self.log}",
                    "".join(sections(text)[:12]) or "\n".join(text.splitlines()[-25:]))
        elif self.then:
            self.then()
        return None


# ---------------------------------------------------------------------------
# The tests in Rust


def programs(log):
    """The test programs that cargo built: crate, name, path, the folder of the crate."""
    found = []
    for line in log.read_text(errors="replace").splitlines():
        if not line.startswith('{"reason":"compiler-artifact"'):
            continue
        a = json.loads(line)
        if a["profile"]["test"] and a["executable"]:
            folder = Path(a["manifest_path"]).parent
            crate = re.search(r'^name = "(.+)"', (folder / "Cargo.toml").read_text(), re.M)[1]
            found.append((crate, a["target"]["name"], a["executable"], folder))
    return found


def direct(program, folder):
    """The start of a test program as cargo starts it."""
    return (f"cd {shlex.quote(str(folder))} && export CARGO_MANIFEST_DIR=$PWD && "
            f"export RUST_TEST_THREADS=${{RUST_TEST_THREADS:-{max(4, CPUS // 2)}}} && {shlex.quote(program)}")


def only_failed(program, folder):
    def again(text):
        names = list(dict.fromkeys(m[0] for m in BAD.findall(text) if m[0]))
        return direct(program, folder) + (" --exact " + shlex.join(names) if names else "")
    return again


REPEATS = """
end=$(( $(date +%s) + {seconds} )); logs=$(mktemp -d)
again() {{
    n=0
    while [ $n -lt {times} ] && [ $(date +%s) -lt $end ]; do
        ( {start} ) || {{ echo "error: time $((n + 1)) of row $1 failed"; return 1; }}
        n=$((n + 1)); echo $n >"$logs/$1.n"
    done
}}
for row in $(seq {rows}); do again $row >"$logs/$row" 2>&1 & rows="$rows $!"; done
bad=0; for row in $rows; do wait $row || bad=1; done
cat "$logs"/[0-9]
echo "NOTE $(cat "$logs"/*.n 2>/dev/null | awk '{{n += $1}} END {{print n + 0}}') times"
rm -rf "$logs"; exit $bad
"""


def rust(steps, only):
    """Builds all tests in Rust. Once they are there, each program is a step."""
    build = Step(BUILD,
                 "cargo test --locked --workspace --all-features --no-run --message-format=json-render-diagnostics",
                 ("cargo", "cc"))

    def then():
        found, kept = programs(build.log), list(steps)
        for crate, name, program, folder in found:
            title = f"{crate} {name}" if name != crate.replace("-", "_") else crate
            if any(s.name == title for s in steps):
                title += " (program)"
            steps.append(Step(title, direct(program, folder), again=only_failed(program, folder), minutes=30))
            if (crate, name) == ("cbb-core", "cbb_core"):
                steps.append(Step("cbb-core, records of full size", direct(program, folder) + " records",
                                  env={"CBB_FULL_SIZE": 1}))
            if (crate, name) in REPEATED:
                steps.append(Step(f"again and again: {title}", REPEATS.format(
                    start=direct(program, folder), seconds=REPEAT * 60, times=TIMES // BESIDE, rows=BESIDE)))
        if lost := [f"{c} {n}" for c, n in REPEATED if (c, n) not in [f[:2] for f in found]]:
            result(f"  FAILED   there is no test program {', '.join(lost)}, see suites.py", TESTS)
            build.state = "failed"
        steps.append(Step("examples in the documentation of the code",
                          "cargo test --locked --workspace --all-features --doc --no-fail-fast"))
        if only:
            steps[:] = [s for s in steps if s.name in only or s in kept]

    build.then = then
    return build


# ---------------------------------------------------------------------------
# Everything else

# The service's tests need a private network of their own: another interface of
# the computer, as Docker's, confuses those that look for devices in it.
SERVICE = """
set -e
mkdir -p "$OUT"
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
    unshare -Urnpf --mount-proc sh "$OUT/net.sh" "$OUT/service.test" -test.v -test.timeout 60m
else
    echo "NOTE in the network of this computer, a network of its own is not allowed here"
    "$OUT/service.test" -test.v -test.timeout 60m
fi
"""

# Gradle names no numbers, so they come from its reports. A run of no tests is a failure.
GRADLE_COUNT = r"""
code=$?
cat {app,kit,shared}/build/test-results/test*/*.xml | grep -o '<testsuite [^>]*' | awk '
    function of(name, from) {
        from = length(name) + 3
        return match($0, " " name "=\"[0-9]+") ? substr($0, RSTART + from, RLENGTH - from) : 0
    }
    { all += of("tests"); bad += of("failures") + of("errors"); left += of("skipped") }
    END { printf "Totals: %d passed, %d failed, %d skipped\n", all - bad - left, bad, left; exit !all }' || code=1
exit $code
"""
ANDROID = """
if [ -n "${ANDROID_ENV:-}" ]; then . "$ANDROID_ENV"; fi
unset CARGO_TARGET_DIR
command -v java >/dev/null || { echo "MISSING java"; exit 77; }
if [ -z "${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}" ]; then
    tool=$(command -v adb || command -v sdkmanager || echo /none/none/none)
    beside=$(dirname "${ANDROID_ENV:-/none/none}")
    for sdk in "$(dirname "$(dirname "$(readlink -f "$tool")")")" "$beside" "$beside"/{sdk,Sdk,android-sdk} \
        "$HOME"/{Android/Sdk,android-sdk} /opt/android-sdk /usr/lib/android-sdk; do
        if [ -d "$sdk/platforms" ]; then export ANDROID_HOME=$sdk; break; fi
    done
fi
[ -n "${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}" ] || {
    echo "MISSING ANDROID_HOME, nor an SDK where one lies usually${ANDROID_ENV:+ or beside $ANDROID_ENV}"; exit 77; }
cd apps/android
"""


def failed_packages(text):
    packages = list(dict.fromkeys(re.findall(r"^FAIL[ \t]+(\S+)\s", text, re.M)))
    return "go test -count=1 -timeout 60m " + (shlex.join(packages) if packages else "./...")


def others():
    go, phones = ("go",), TARGET / "debug/libcbb_ffi.a"
    lint = "cargo clippy --version >/dev/null 2>&1 || { echo 'MISSING clippy'; exit 77; }\ncargo clippy --locked "
    linted, strict = WORK / "target-clippy", " -- -D warnings"
    built = "build for the phones' tests"
    # The Aurora app's tests draw its pages with desktop Qt 5 and its QML modules.
    qt = ("pkg-config --exists Qt5Core Qt5Gui Qt5Network Qt5DBus Qt5Qml Qt5Quick Qt5Test || "
          "{ echo 'MISSING Qt 5 to build with (qtdeclarative5-dev)'; exit 77; }\n"
          'tools=$(pkg-config --variable=host_bins Qt5Core)\n'
          '[ -x "$tools/lrelease" ] || { echo "MISSING lrelease (qttools5-dev-tools)"; exit 77; }\n'
          'qml=$("$tools/qmake" -query QT_INSTALL_QML)\n'
          '[ -d "$qml/QtQuick.2" ] && [ -d "$qml/QtQuick/Window.2" ] || '
          '{ echo "MISSING the QML modules (qml-module-qtquick2, qml-module-qtquick-window2)"; exit 77; }\n')
    return [
        Step("Go", "go test -timeout 60m ./...", go, again=failed_packages),
        Step("go vet", "go vet ./...", go),
        Step("repocheck", f"go run ./tools/repocheck -tests-since {MAIN}", go),
        Step("documentation", "go run ./tools/docs", go),
        Step("website", "go run ./tools/site check", go),
        Step("strings", "go run ./tools/strings -lint", go),
        Step("clippy", "\n".join([
            "set -e", lint + "--workspace --all-targets" + strict,
            "cargo clippy --locked --workspace --all-targets --all-features" + strict,
            "cargo clippy --locked -p cbb-member --no-default-features --all-targets" + strict]),
             ("cargo",), target=linted),
        Step("build of the service", "cargo build --locked --release -p cbb-member --features testhooks && "
             "cargo build --locked --release -p cbb-mailbox && "
             'CGO_ENABLED=0 go build -tags testhooks -o "$CARGO_TARGET_DIR/release/cbb-helper" ./cmd/cbb-helper',
             ("cargo", "cc", *go), target=RELEASE),
        Step("service", SERVICE, (*go, "unshare", "ip"), "build of the service", {"OUT": WORK / "out"}, target=RELEASE,
             again=lambda _: SERVICE),
        Step("connector with the service", "go test -count=1 -v ./internal/connector", go, "build of the service",
             {"CBB_TEST_RUST_SERVICE": RELEASE / "release/cbb"},
             again=lambda _: "go test -count=1 -v ./internal/connector"),
        Step(built, "cargo build --locked -p cbb-ffi", ("cargo", "cc"), BUILD),
        Step("HarmonyOS", "sh apps/harmony/nodetest/run.sh", ("node", "npm", "cc"), built, {"CBB_FFI_LIB": phones}),
        Step("Aurora", qt + "sh apps/silica/tests/qt/run.sh", ("c++", "pkg-config", "make", "dbus-daemon"), built,
             {"CBB_FFI_LIB": phones}),
        Step("Android", ANDROID + "./gradlew --console=plain -p kit test --continue && ./gradlew --console=plain "
             ":app:testFullDebugUnitTest :app:testFdroidDebugUnitTest :shared:testDebugUnitTest --continue"
             + GRADLE_COUNT),
        *(fuzzing() if FULL else []),
    ]


def fuzzing():
    """The build of the fuzz targets of each crate, and then every target by itself."""
    tools, first = WORK / "tools", "tools for fuzzing"
    path = f'export PATH="$PATH:{tools}/bin"\n'
    steps = [Step(first, path + f"""
cargo +nightly --version >/dev/null 2>&1 || rustup toolchain install nightly --profile minimal ||
    {{ echo 'MISSING nightly Rust'; exit 77; }}
cargo +nightly fuzz --version >/dev/null 2>&1 || cargo +nightly install --locked cargo-fuzz --root {tools} ||
    {{ echo 'MISSING cargo-fuzz'; exit 77; }}
""", ("cargo", "rustup"), target=WORK / "target-tools")]
    for crate in ("core", "member"):
        build, target = f"build of the fuzz targets, {crate}", WORK / f"target-fuzz-{crate}"
        steps.append(Step(build, path + "cargo +nightly fuzz build", (), first, cwd=crate, target=target))
        for one in sorted((TREE / crate / "fuzz/fuzz_targets").glob("*.rs")):
            # Its own folder to write new input to, and the seeds beside it.
            fresh, seeds = WORK / "corpus" / crate / one.stem, TREE / crate / "fuzz/corpus" / one.stem
            fresh.mkdir(parents=True, exist_ok=True)
            folders = shlex.join(map(str, [fresh, *([seeds] if seeds.is_dir() else [])]))
            steps.append(Step(f"fuzz {crate} {one.stem}", f"{path}cargo +nightly fuzz run {one.stem} {folders} -- "
                              f"-max_total_time={FUZZ * 60} -rss_limit_mb=2048", (), build, cwd=crate, target=target))
    return steps


def names():
    return [*(s.name for s in others()), BUILD]


def run_tests(only):
    """Runs the steps all at once, and says how each ended."""
    steps = others()
    if not only or set(only) - {s.name for s in steps}:
        # A name that is not among the others is one of the programs with tests.
        steps.insert(0, rust(steps, [] if BUILD in only else only))
        only = only and [*only, BUILD]
    if only:
        wanted = set(only)
        while more := {s.after for s in steps if s.name in wanted and s.after} - wanted:
            wanted |= more
        steps[:] = [s for s in steps if s.name in wanted]
        there = {s.name for s in steps}
        for s in steps:
            s.after = s.after if s.after in there else None
    going = []
    while any(s.state in ("waits", "runs") for s in list(steps)):
        known = {s.name: s for s in list(steps)}
        for s in list(steps):
            if s.state != "waits" or s.after and known[s.after].state in ("waits", "runs"):
                continue
            if STOP.is_set() or s.after and known[s.after].state != "ok":
                s.state = "not run"
                if not STOP.is_set():
                    result(f"  NOT RUN  {s.name}: {s.after} did not work", TESTS)
                continue
            s.state = "runs"
            going.append(threading.Thread(target=s.go))
            going[-1].start()
        DOING[TESTS] = (f"tests {sum(s.state not in ('waits', 'runs') for s in steps)} of {len(steps)}: "
                        + ", ".join(s.name for s in steps if s.state == "runs"))[:260]
        time.sleep(0.3)
    for t in going:
        t.join()
    DOING.pop(TESTS, None)
    return steps


def once_more(steps):
    """Of what failed beside everything else only the failed tests once more, a few
    at a time. Which steps passed then."""
    passed = []
    for s in [s for s in steps if s.state == "failed" and s.again and not s.hangs]:
        if STOP.is_set():
            break
        text = s.log.read_text(errors="replace")
        more = Step(f"{s.name}, once more", s.again(text), s.needs, None, s.env, s.cwd, s.target)
        DOING[TESTS] = more.name
        more.go()
        if more.state == "ok":
            passed.append(s.name)
    DOING.pop(TESTS, None)
    return passed


def toolchain():
    """The Rust of the repository with clippy, and the target of a release's programs."""
    if not shutil.which("rustup"):
        return "there is no rustup, so the Rust of this computer is taken"
    wanted = re.search(r'^channel = "(.+)"', (TREE / "rust-toolchain.toml").read_text(), re.M)[1]
    target = f"{os.uname().machine}-unknown-linux-musl"
    output("rustup", "toolchain", "install", wanted, "--profile", "minimal", "--component", "clippy",
           "--target", target)
    say(f"Rust {wanted} with clippy")
    return None
