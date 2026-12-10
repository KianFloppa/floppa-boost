#!/usr/bin/env bash
# Builds FloppaBoost.exe and puts it with version.json into updates/ (served by Cloudflare Pages
# at https://floppaboost.pages.dev). Every installed copy updates itself from there on its next start.
# Usage: ./release.sh "what changed"
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release
VER=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
mkdir -p updates
cp target/x86_64-pc-windows-gnu/release/FloppaBoost.exe updates/FloppaBoost.exe
SHA=$(sha256sum updates/FloppaBoost.exe | cut -d' ' -f1)
NOTES=${1:-""}
python3 - "$VER" "$SHA" "$NOTES" <<'PY'
import json, sys
v, sha, notes = sys.argv[1:4]
json.dump({"version": v, "sha256": sha, "file": "FloppaBoost.exe", "notes": notes}, open("updates/version.json", "w"), indent=2)
PY
sed -i "s/Version [0-9.]*/Version $VER/" updates/index.html
# number of boosts on the website
COUNT=$(grep -c '^            id: "' src/tweaks.rs)
sed -i "s#<span id=\"count\">[0-9]*</span>#<span id=\"count\">$COUNT</span>#" updates/index.html
echo "released $VER  sha256 $SHA"
