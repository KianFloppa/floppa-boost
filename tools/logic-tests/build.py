#!/usr/bin/env python3
"""Builds a test file from the REAL source: every line `// @use src/<file>.rs <name>` in a test file is
replaced by that function or constant, cut out of the current source. So the tests always check the code
that ships, never an old copy. Usage: build.py <test.rs> <out.rs>"""
import pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parents[2]


def extract(path, name):
    src = (ROOT / path).read_text(encoding="utf-8")
    m = re.search(r'^[ \t]*(?:pub(?:\(crate\))? )?(?:fn %s\b|const %s\b|struct %s\b|type %s\b|enum %s\b)' % ((re.escape(name),) * 5), src, re.M)
    if not m:
        sys.exit(f"{path}: {name} not found (renamed? update the test)")
    i = m.start()
    if "struct " in src[m.start():m.end()] or "enum " in src[m.start():m.end()]:
        # keep the #[derive(...)] lines right above the struct
        while True:
            prev = src.rfind("\n", 0, i - 1)
            line = src[prev + 1:i].strip()
            if line.startswith("#["):
                i = prev + 1
            else:
                break
    if src[m.start():m.end()].lstrip().startswith(("const", "pub const", "type", "pub type")):
        j = src.index(";\n", i)
        return src[i:j + 1].strip()
    j = src.index("{", i)
    depth = 0
    for k in range(j, len(src)):
        c = src[k]
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return src[i:k + 1].strip()
    sys.exit(f"{path}: {name}: unbalanced braces")


test, out = sys.argv[1], sys.argv[2]
lines = []
for line in pathlib.Path(test).read_text(encoding="utf-8").splitlines():
    m = re.match(r'\s*// @use (\S+) (\w+)\s*$', line)
    lines.append(extract(m.group(1), m.group(2)) if m else line)
pathlib.Path(out).write_text("#![allow(dead_code)]\n" + "\n".join(lines) + "\n", encoding="utf-8")
