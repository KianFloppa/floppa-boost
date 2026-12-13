#!/usr/bin/env bash
# Step 2 of a release: puts the FloppaBoost.exe that GitHub Actions built and published as release vX.Y.Z
# into updates/ (served by Cloudflare Pages at https://floppaboost.pages.dev), writes version.json and
# rebuilds the website. Then commit and push: every installed copy updates itself within 30 minutes.
#   ./publish.sh            (version from Cargo.toml)
set -euo pipefail
cd "$(dirname "$0")"
VER=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
BASE="https://github.com/KianFloppa/floppa-boost/releases/download/v$VER"
TMP=$(mktemp -d)
curl -fsSL -o "$TMP/FloppaBoost.exe" "$BASE/FloppaBoost.exe" || { echo "release v$VER has no FloppaBoost.exe yet (is the build still running?)"; exit 1; }
curl -fsSL -o "$TMP/FloppaBoost.exe.sha256" "$BASE/FloppaBoost.exe.sha256"
SHA=$(sha256sum "$TMP/FloppaBoost.exe" | cut -d' ' -f1)
[ "$SHA" = "$(cut -d' ' -f1 "$TMP/FloppaBoost.exe.sha256")" ] || { echo "SHA-256 of the release file doesn't match its .sha256"; exit 1; }
cp "$TMP/FloppaBoost.exe" updates/FloppaBoost.exe
python3 - "$VER" "$SHA" <<'PY'
import json, sys
v, sha = sys.argv[1:3]
log = json.load(open("updates/changelog.json"))
e = next((x for x in log if x["version"] == v), None)
if e is None:
    sys.exit(f"no patch note for {v} in updates/changelog.json: run ./release.sh first")
json.dump({"version": v, "sha256": sha, "file": "FloppaBoost.exe", "notes": e["notes"], "date": e["date"]}, open("updates/version.json", "w"), indent=2)
PY
# the website (all pages, sitemap, feed, llms.txt) is generated from version.json, changelog.json and src/tweaks.rs
python3 tools/build_site.py
python3 tools/seo_check.py updates
python3 tools/csp_check.py --lint updates
echo "published $VER  sha256 $SHA  (commit and push)"
