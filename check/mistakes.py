# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""Puts the mistakes of planted.py into the code, one at a time, and looks whether the
tests notice each. A test that fails without a mistake too says nothing about one."""

import queue
import re
import shlex
import threading
import time

from common import (CPUS, DOING, LOGS, MISTAKES, STOP, TREE, WORK, checkout, environment, long, result, run, say)
from planted import PLANTED
from suites import broken

WORKERS = max(1, min(8, CPUS // 4))
MINUTES = 15  # of the tests of one mistake, before they count as hanging
# What the other tests of a mistake still have once one of them noticed it. Some then
# wait for what never comes, and nothing more is to be learned from them.
REST = 60


def planted(tree, changes):
    """The files with their mistake, or what does not fit."""
    texts = {}
    for file, old, new in changes:
        path = tree / file
        if not path.exists():
            return None, f"there is no {file}"
        text = texts.get(path) or path.read_text()
        if text.count(old) != 1:
            return None, f"the text is there {text.count(old)} times in {file}: {old[:80]!r}"
        texts[path] = text.replace(old, new)
    return texts, None


class Look:
    """The tests with one mistake, or with none."""

    def __init__(self, number, name, sets, env, changes, usual):
        self.number, self.name, self.sets, self.env, self.changes = number, name, sets, env, changes
        self.usual = usual  # what fails without a mistake, as far as that is known
        self.trouble, self.failed, self.took = None, {}, 0

    def go(self, tree, target):
        start = time.time()
        texts, self.trouble = planted(tree, self.changes)
        if self.trouble:
            return
        before = {path: path.read_text() for path in texts}
        try:
            for path, text in texts.items():
                path.write_text(text)
            for turn, which in enumerate(self.sets):
                if not self.trouble and not STOP.is_set():
                    self.look(tree, target, turn, which)
        finally:
            for path, text in before.items():
                path.write_text(text)
            self.took = time.time() - start

    def look(self, tree, target, turn, which):
        log = LOGS / f"mistake-{self.number:02}-{turn}.txt"
        cargo = ["cargo", "test", "--locked", "--no-fail-fast", *which]
        # Built on what the mistake before left, which spares most of the time.
        more = {"CARGO_BUILD_JOBS": max(2, 2 * CPUS // WORKERS), "CARGO_INCREMENTAL": 1, **self.env}
        if "--release" in which:
            more |= {"CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS": "true", "CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS": "true"}
        env = environment(target, **more)
        if run([*cargo[:4], *which, "--no-run"], log, tree, env):
            self.trouble = f"it does not build, see {log}"
            return
        noticed = []

        def new():
            usual = self.usual.get(key(which, self.env))
            return self.changes and usual is not None and [x for x in names(log) if x not in usual]

        def enough():
            if not noticed and new():
                noticed.append(time.time())
            return bool(noticed) and time.time() - noticed[0] > REST

        code = run(cargo, log, tree, env, MINUTES, enough=enough)
        failed = names(log)
        if code is None and not noticed:
            failed.append("the tests hang")
        elif code and not failed:
            failed.append("the tests ended early")
        self.failed[key(which, self.env)] = failed
        if not self.changes and not STOP.is_set():
            self.usual[key(which, self.env)] = failed

    def verdict(self):
        """What the tests made of it, without those that fail anyway."""
        if self.trouble:
            return "NOT RUN", self.trouble
        everything = [x for failed in self.failed.values() for x in failed]
        if not self.changes:
            return ("FAILED" if everything else "ok"), ", ".join(everything[:9]) or "they pass"
        new = [x for which, failed in self.failed.items() for x in failed if x not in self.usual.get(which, [])]
        if new:
            return "caught", ", ".join(new)[:200]
        return "MISSED", f"only what fails anyway: {', '.join(everything)[:160]}" if everything else "all tests pass"


def names(log):
    return [x for x in broken(log.read_text(errors="replace")) if not x.startswith("error")]


def key(which, env):
    return (*which, *map(str, sorted(env.items())))


def number_of(name):
    found = re.fullmatch(r"mistake (\d+)", name)
    return int(found[1]) if found and 0 < int(found[1]) <= len(PLANTED) else None


def run_mistakes(only):
    """The names of those that the tests missed, and of those that did not run."""
    usual = {}
    chosen = [Look(n, f"mistake {n}, {name}", sets, env, changes, usual) for n, (name, sets, env, changes)
              in enumerate(PLANTED, 1) if not only or n in only]
    sets = {key(s, look.env): (s, look.env) for look in chosen for s in look.sets}
    plain = [Look(900 + n, f"no mistake: {shlex.join(s)}", [s], env, [], usual)
             for n, (s, env) in enumerate(sets.values())]
    result(f"PLANTED MISTAKES, {len(chosen)}, and {len(plain)} times the tests without one, {WORKERS} at a time",
           MISTAKES)
    # What does not fit the code any more is known at once.
    for look in chosen:
        if wrong := planted(TREE, look.changes)[1]:
            result(f"  NOT RUN  {look.name}: {wrong}", MISTAKES)
    todo, done = queue.Queue(), []
    for look in plain + chosen:
        todo.put(look)

    def worker(slot):
        tree, target = WORK / f"mistakes-{slot}", WORK / f"mistakes-{slot}-target"
        checkout(tree)
        while not STOP.is_set():
            try:
                look = todo.get_nowait()
            except queue.Empty:
                return
            try:
                look.go(tree, target)
            except Exception as e:  # one mistake must not end the others
                look.trouble = repr(e)
            if STOP.is_set():
                return
            done.append(look)
            say(f"  over: {look.name} ({long(look.took)})")

    workers = [threading.Thread(target=worker, args=(n,)) for n in range(WORKERS)]
    for w in workers:
        w.start()
    while any(w.is_alive() for w in workers):
        DOING[MISTAKES] = f"mistakes {len(done)} of {len(plain + chosen)}"
        time.sleep(0.5)
    DOING.pop(MISTAKES, None)
    missed, lost = [], []
    for look in plain + chosen:
        word, why = look.verdict() if look in done else ("NOT RUN", "the check ended before")
        if look in chosen:
            (missed if word == "MISSED" else lost if word == "NOT RUN" else []).append(look.name)
        result(f"  {word:<8} {look.name}: {why} ({long(look.took)})", MISTAKES)
    return missed, lost
