#!/usr/bin/env bash
# Builds FloppaBoost.exe and puts it with version.json into updates/ (served by Cloudflare Pages
# at https://floppaboost.pages.dev). Every installed copy updates itself from there on its next start.
# Usage: ./release.sh "what changed"
set -euo pipefail
cd "$(dirname "$0")"
# owner rules + no two boosts changing the same thing (fails the release on any problem)
python3 tools/audit.py
# logic tests (Linux copies of the Windows-independent parts)
./tools/logic-tests/run.sh
cargo build --release
VER=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
mkdir -p updates
cp target/x86_64-pc-windows-gnu/release/FloppaBoost.exe updates/FloppaBoost.exe
SHA=$(sha256sum updates/FloppaBoost.exe | cut -d' ' -f1)
NOTES=${1:-""}
DATE=$(TZ=Europe/Berlin date +%F)
# NOTES are shown to players on the website's patch notes: write them in plain language
python3 - "$VER" "$SHA" "$NOTES" "$DATE" <<'PY'
import json, sys, os
v, sha, notes, date = sys.argv[1:5]
json.dump({"version": v, "sha256": sha, "file": "FloppaBoost.exe", "notes": notes, "date": date}, open("updates/version.json", "w"), indent=2)
path = "updates/changelog.json"
log = json.load(open(path)) if os.path.exists(path) else []
log = [e for e in log if e.get("version") != v]
log.insert(0, {"version": v, "date": date, "notes": notes})
json.dump(log, open(path, "w"), indent=1, ensure_ascii=False)
PY
# the website (all pages, sitemap, feed, llms.txt) is generated from version.json, changelog.json and src/tweaks.rs
python3 tools/build_site.py
python3 tools/seo_check.py updates
python3 tools/csp_check.py --lint updates
echo "released $VER  sha256 $SHA"
