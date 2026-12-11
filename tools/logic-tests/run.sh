#!/usr/bin/env bash
# Runs the logic tests on Linux. The app itself only builds for Windows, so each test file pulls the
# functions it checks out of src/ (see build.py) and is compiled on its own with rustc --test.
set -euo pipefail
cd "$(dirname "$0")"
OUT=$(mktemp -d)
trap 'rm -rf "$OUT"' EXIT
fail=0
for t in *.rs; do
  python3 build.py "$t" "$OUT/$t"
  rustc --edition 2021 --test -O "$OUT/$t" -o "$OUT/${t%.rs}" 2>"$OUT/err.txt" || { echo "compile error in $t:"; cat "$OUT/err.txt"; exit 1; }
  if ! "$OUT/${t%.rs}" -q >"$OUT/res.txt" 2>&1; then cat "$OUT/res.txt"; fail=1; fi
done
[ $fail -eq 0 ] && echo "logic tests passed" || { echo "logic tests FAILED"; exit 1; }
