#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

"""Writes unicode.rs beside it, the tables of names.rs, from Python's own
Unicode data: python3.13 core/src/names/unicode.py"""

import os
import sys
import unicodedata

# The Unicode version of the tables: Python 3.13's.
VERSION = "15.1.0"

# The three simple case foldings (status S) of CaseFolding.txt 15.1 that
# Python's Unicode data does not give: their full folding is shared with
# another code point, and their lower case is themselves.
FOLD_S_EXTRA = {0xFB05: 0xFB06, 0x1FD3: 0x0390, 0x1FE3: 0x03B0}


def _simple_fold(c):
    """CaseFolding.txt's C and S mappings, from Python's Unicode data."""
    o = ord(c)
    if o in FOLD_S_EXTRA:
        return chr(FOLD_S_EXTRA[o])
    f = c.casefold()
    if len(f) == 1:
        return f
    lo = c.lower()
    return lo if len(lo) == 1 else c


def _case_key(c):
    """The character two names are compared by when case is ignored: the
    simple case folding of its upper case (when that is one character), so
    names one on NTFS (upper case) or on APFS (case folding) are one here."""
    up = c.upper()
    return _simple_fold(up if len(up) == 1 else c)


def unicode_tables():
    """The tables of the name rules, from this Python's Unicode data: each
    canonical decomposition one level deep (Hangul aside, by rule), the
    primary composites by their pair, the non-zero combining classes, and
    the case key of each code point whose key is not itself."""
    decomp, comp, ccc, keys = [], [], [], []
    for c in range(0x110000):
        if 0xD800 <= c <= 0xDFFF:
            continue
        ch = chr(c)
        k = _case_key(ch)
        if k != ch:
            keys.append((c, ord(k)))
        cc = unicodedata.combining(ch)
        if cc:
            if ccc and ccc[-1][1] == c - 1 and ccc[-1][2] == cc:
                ccc[-1][1] = c
            else:
                ccc.append([c, c, cc])
        if 0xAC00 <= c <= 0xD7A3:
            continue
        d = unicodedata.decomposition(ch)
        if not d or d.startswith("<"):
            continue
        p = [int(x, 16) for x in d.split()]
        decomp.append((c, p[0], p[1] if len(p) > 1 else 0))
        if len(p) == 2 and unicodedata.normalize("NFC", ch) == ch:
            comp.append((p[0], p[1], c))
    return decomp, sorted(comp), ccc, keys


def main():
    if unicodedata.unidata_version != VERSION:
        sys.exit("this Python has Unicode %s, not %s: use Python 3.13" % (unicodedata.unidata_version, VERSION))
    decomp, comp, ccc, keys = unicode_tables()
    tables = [
        ("DECOMP", "(u32, u32, u32)", decomp, "(0x%X, 0x%X, 0x%X),", 4),
        ("COMP", "(u32, u32, u32)", comp, "(0x%X, 0x%X, 0x%X),", 4),
        ("CCC", "(u32, u32, u8)", ccc, "(0x%X, 0x%X, %d),", 5),
        ("CASE", "(u32, u32)", keys, "(0x%X, 0x%X),", 6),
    ]
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "unicode.rs"), "w") as f:
        f.write("// SPDX-License-Identifier: AGPL-3.0-only\n// Copyright (C) 2026 HunterEwok\n\n")
        f.write("//! Written by unicode.py from Unicode %s for the names of files:\n" % VERSION)
        f.write("//! canonical decompositions one level deep (second 0 for one code point), the\n"
                "//! primary composites by their pair (Hangul by rule), the non-zero combining\n"
                "//! classes, and the case keys (the simple case folding, C and S, of the upper\n"
                "//! case). Do not edit.\n")
        for name, row, items, form, per in tables:
            f.write("\n#[rustfmt::skip]\npub(crate) static %s: &[%s] = &[\n" % (name, row))
            for i in range(0, len(items), per):
                f.write("    " + " ".join(form % tuple(r) for r in items[i:i + per]) + "\n")
            f.write("];\n")


if __name__ == "__main__":
    main()
