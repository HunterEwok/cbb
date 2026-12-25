# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""Finds Go on this computer, or takes it from go.dev into a folder of the check."""

import hashlib
import os
import platform
import re
import shutil
import tarfile
import urllib.request
from pathlib import Path

VERSION = "1.27.5"
SUMS = {  # as https://go.dev/dl/ names them
    "amd64": "174b28eaedab04ef98bf14ee72d24122d14f66fcde618c76028b61d9f88fff91",
    "arm64": "6646f0fca41f88090aef3ebbfc2b93a80b33c329f16f8a140302809eea0ebbdb",
}


def find_go(work, module):
    """Puts Go on PATH. What it did, in words; without Go the steps that need it say so."""
    os.environ["PATH"] += f":/usr/local/go/bin:{Path.home() / 'go/bin'}"
    if there := shutil.which("go"):
        return f"Go is {there}"
    # With a dot in front, or `go test ./...` would take its folders for this repository's.
    folder = work / f".go-{VERSION}"
    if not (folder / "go/bin/go").exists():
        wanted = re.search(r"^toolchain go(\S+)", Path(module).read_text(), re.M)
        if not wanted or wanted[1] != VERSION:
            return f"no Go here, and golang.py names {VERSION}, not the version of go.mod"
        arch = {"x86_64": "amd64", "aarch64": "arm64"}.get(platform.machine(), "")
        if arch not in SUMS:
            return f"no Go here, and none to take for {platform.machine()}"
        archive = work / "go.tar.gz"
        try:
            with urllib.request.urlopen(f"https://go.dev/dl/go{VERSION}.linux-{arch}.tar.gz", timeout=60) as r, \
                    archive.open("wb") as f:
                shutil.copyfileobj(r, f)
            if hashlib.sha256(archive.read_bytes()).hexdigest() != SUMS[arch]:
                return "no Go here, and what go.dev gave has another checksum"
            with tarfile.open(archive) as t:
                t.extractall(folder, filter="data")
        except (OSError, tarfile.TarError) as e:
            return f"no Go here, and go.dev did not give it: {e}"
        finally:
            archive.unlink(missing_ok=True)
    os.environ["PATH"] += f":{folder / 'go/bin'}"
    return f"no Go on this computer, so {VERSION} from go.dev is in {folder}"
