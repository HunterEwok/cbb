# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
"""Writes the names of the messages' fields and of the values of their enums.

nanopb's own tables have numbers only. gen.sh calls it with the folder of
the generated code: it reads the headers there and writes names.c, which
src/messages.cpp reads (src/names.h has the types)."""

import pathlib
import re
import sys


def camel(name):
    """The name of a field as in Protobuf's JSON."""
    return re.sub(r"_([a-z0-9])", lambda m: m.group(1).upper(), name)


def quoted(name):
    return f'"{name}"'


def main():
    out = pathlib.Path(sys.argv[1])
    headers = sorted((out / "cbb/api/v1").glob("*.pb.h"))
    enums, messages, kinds = {}, {}, {}
    for header in headers:
        text = header.read_text(encoding="utf-8")
        bare = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
        for body, name in re.findall(r"typedef enum \w+ \{(.*?)\} (\w+);", bare, flags=re.S):
            enums[name] = [(v.removeprefix(name + "_"), n) for v, n in re.findall(r"(\w+) = (-?\d+)", body)]
        kinds.update(re.findall(r"#define (\w+)_ENUMTYPE (\w+)", bare))
        for name, body in re.findall(r"#define (\w+)_FIELDLIST\(X, a\) ?\\?\n((?:X\(.*\n)*)", bare):
            messages[name] = re.findall(r"X\(a, *\w+, *(\w+), *\w+, *(\([^)]*\)|\w+), *(\d+)\)", body)

    c = [
        "/* SPDX-License-Identifier: AGPL-3.0-only */",
        "/* Copyright (C) 2026 HunterEwok */",
        "/* Written by apps/silica/api/gen.sh from api/proto; do not edit. */",
        '#include "../names.h"',
        "",
    ]
    c += [f'#include "cbb/api/v1/{h.name}"' for h in headers]
    c.append("")
    used = sorted(set(kinds.values()))
    for e in used:
        values = ", ".join(f"{{{n}, {quoted(v)}}}" for v, n in enums[e])
        c.append(f"static const api_value values_{e}[] = {{{values}, {{0, NULL}}}};")
    c.append("")
    for name in sorted(messages):
        rows = []
        for rule, field, tag in messages[name]:
            one = "NULL"
            plain = field
            if rule == "ONEOF":
                union, plain, _ = field.strip("()").split(",")
                one = quoted(union)
                field = f"{union}_{plain}"
            kind = kinds.get(f"{name}_{field}")
            rows.append(f"    {{{tag}, {quoted(camel(plain))}, {one}, {'values_' + kind if kind else 'NULL'}}},")
        c.append(f"static const api_field fields_{name}[] = {{")
        c += rows
        c.append("    {0, NULL, NULL, NULL}")
        c.append("};")
    c.append("")
    c.append("const api_message api_messages[] = {")
    c += [f"    {{&{name}_msg, fields_{name}}}," for name in sorted(messages)]
    c += ["    {NULL, NULL}", "};", ""]
    (out / "names.c").write_text("\n".join(c), encoding="utf-8")


main()
