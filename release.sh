#!/usr/bin/env bash
# Step 1 of a release: checks, a local test build, and the patch note.
#   ./release.sh "what changed, in plain language"
# Then commit and push to main. GitHub Actions (.github/workflows/build.yml) sees the new version in
# Cargo.toml, builds FloppaBoost.exe from that commit and publishes the GitHub release vX.Y.Z.
# Step 2: ./publish.sh puts exactly that release file on floppaboost.pages.dev (commit and push again).
# Nothing reaches players before step 2, so a failed CI build never ships.
set -euo pipefail
cd "$(dirname "$0")"
# owner rules + no two boosts changing the same thing (fails the release on any problem)
python3 tools/audit.py
# logic tests (Linux copies of the Windows-independent parts)
./tools/logic-tests/run.sh
# the same build CI makes, as a test that it compiles cleanly
cargo build --release --locked
VER=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
NOTES=${1:-""}
[ -n "$NOTES" ] || { echo "give the patch note: ./release.sh \"what changed\""; exit 1; }
DATE=$(TZ=Europe/Berlin date +%F)
# NOTES are shown to players on the website's patch notes and on the GitHub release
python3 - "$VER" "$NOTES" "$DATE" <<'PY'
import json, sys, os
v, notes, date = sys.argv[1:4]
path = "updates/changelog.json"
log = json.load(open(path)) if os.path.exists(path) else []
log = [e for e in log if e.get("version") != v]
log.insert(0, {"version": v, "date": date, "notes": notes})
json.dump(log, open(path, "w"), indent=1, ensure_ascii=False)
PY
echo "ready: commit and push, wait for the GitHub release v$VER, then ./publish.sh"
