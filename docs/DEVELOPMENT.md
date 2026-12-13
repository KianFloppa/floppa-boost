# Working on Floppa Boost

Everything a new contributor (or a new chat session) needs to continue the project without the earlier conversation.

## What it is

A Windows 11 tweak app in Rust (egui) tuned for THE FINALS. Every boost is a switch: it shows whether the setting was already optimized before the app touched it, saves the old value before changing anything (`%APPDATA%\FloppaBoost\backup.json`), and switching it off puts the exact old value back. Downloads and self-updates come from https://floppaboost.pages.dev.

## Layout

| Path | What it is |
|---|---|
| `src/tweaks.rs` | Every boost (`all()`), status checks, apply / revert with backup, restart bookkeeping, restore point |
| `src/ui.rs` | The interface: Overview, Boost, Clean up, THE FINALS, Startup and apps tabs |
| `src/checks.rs` | Read-only PC checks (refresh rate, disks, HAGS state, code integrity, virtualization, shader cache reset, game file unpacking) |
| `src/startup.rs` | Startup apps (Run keys, Startup folders, Store app startup tasks), program services, program scheduled tasks |
| `src/apps.rs` | Preinstalled Store apps that can be removed one by one (fixed list, current user only, reinstall via the Store) |
| `src/clean.rs` | Clean up tab |
| `src/update.rs` | Self-update (version.json, SHA-256 check, swap and restart) |
| `src/adlx.rs` | Restore-only helper: puts back AMD driver values that 0.56.0 changed. Never extend it (see rules) |
| `src/run.rs`, `src/reg.rs` | Running Windows tools with a time limit; registry access |
| `updates/` | What Cloudflare Pages serves (project `floppaboost`, every push to `main`): the update files `version.json` + `FloppaBoost.exe`, and the website **generated** by `tools/build_site.py` (never edit the HTML there by hand) |
| `tools/build_site.py`, `tools/site/` | The website generator and its stylesheet and scripts (copied to `updates/assets/`) |
| `functions/`, `wrangler.toml` | Pages Functions: `/api/live` (live visitors), `/api/downloads` (download totals) and `_middleware.js` (counts `/FloppaBoost.exe` downloads); `wrangler.toml` binds the shared counter worker `kianfloppa-live` (Durable Object `Presence`, stats name `floppaboost`) |
| `.github/workflows/indexnow.yml` | Tells Bing and others (IndexNow) which pages changed in a push |
| `tools/audit.py` | Rule check run before every release: no two boosts changing the same registry value, task, power setting or service, no symbol glyphs in UI text, none of the forbidden areas (bcdedit, timers, VBS / Memory Integrity, Secure Boot, AMD driver keys, game process) |
| `tools/logic-tests/` | Logic tests that run on Linux; each file pulls the real functions out of `src/` (`// @use src/file.rs name`), so they never test an old copy |
| `research/RESEARCH.md` | Every boost's sources, and every idea that was checked and rejected, with the reason |
| `README.md`, `CHANGELOG.md`, `CODE_SIGNING.md` | User-facing overview; the full technical changelog; how releases are built and signed |
| `.github/workflows/build.yml` | Builds FloppaBoost.exe when the version in `Cargo.toml` changes on `main` and publishes it as GitHub release `vX.Y.Z` with its SHA-256 |
| `src/crashes.rs`, `src/steam.rs`, `src/finals_settings.rs` | THE FINALS crash reports (read only); Steam's per-game overlay setting; the game's settings file editor |

## Build

The project cross-compiles from Linux (`.cargo/config.toml` sets the target):

```
rustup target add x86_64-pc-windows-gnu
apt install gcc-mingw-w64-x86-64
cargo build --release   # target/x86_64-pc-windows-gnu/release/FloppaBoost.exe
```

`cargo test` does not run on Linux (winit). Logic is tested with `./tools/logic-tests/run.sh`, which cuts the functions under test out of the current source and compiles them with `rustc --test`; add a test file there with `// @use src/<file>.rs <function>` lines. Wine in the build environment crashed on start, so nothing has been run on real Windows except by the owner and their friends; treat every new boost as untested until they report back.

## Releasing

1. Bump `version` in `Cargo.toml`, set `WHATS_NEW` in `src/main.rs` (shown once after the app updates).
2. Add the technical entry to `CHANGELOG.md` and the sources to `research/RESEARCH.md`.
3. `./release.sh "plain-language patch note"`: runs `tools/audit.py` and the logic tests (stops on any failure), makes a local test build and adds the note to `updates/changelog.json`. Nothing is published yet.
4. Commit and push to `main`. GitHub Actions (`build.yml`) sees the new version, builds the exe from that commit and publishes the GitHub release `vX.Y.Z` with the exe and its SHA-256 (about 5 minutes; Claude's cloud sessions can't create tags or releases themselves, the workflow does it).
5. `./publish.sh`: downloads exactly that release file, checks its SHA-256, puts it in `updates/`, writes `version.json` and regenerates the website. Commit and push. About 90 seconds later Cloudflare has deployed it; check `https://floppaboost.pages.dev/version.json` and the SHA-256 of the live exe. Every installed copy updates itself within 30 minutes.

**The owner approves every release.** Prepare new boosts on a branch, show the list, and only release after a clear yes.

## Website (floppaboost.pages.dev)

- **Never move `/version.json` or `/FloppaBoost.exe`.** Every installed copy updates itself from those two addresses. `functions/_middleware.js` only counts the download and must always pass the file through unchanged (tested with `npx wrangler pages dev`: browser and updater get the identical file).
- Pages: `/` (short home), `/download/` (button, the virus-warning and admin heads-up, help per browser / SmartScreen / antivirus, SHA-256), `/features/` (all boosts, generated from `src/tweaks.rs`, categories start closed so phones don't scroll forever), `/safety/`, `/patch-notes/`, `/stats/` (live stats like floppamining.com's, plus downloads and app updates), `/privacy/`, `/legal/`, `/contact/`, `404.html`. Change texts in `tools/build_site.py`, looks in `tools/site/site.css`, then run it.
- Same standards as the other KianFloppa sites (their `SECURITY.md` and `INDEXING.md`, in the `floppatreasure-site` repo): strict security headers in `updates/_headers` with no inline scripts (every script is a file in `/assets/`), `python3 tools/seo_check.py updates` and `python3 tools/csp_check.py updates` must pass, sitemap `lastmod` only changes when a page really changed (`tools/site_lastmod.json`), no emoji or symbol glyphs.
- Counters: same daily one-way hash as the other sites, totals only. Downloads count once per device per day; the app's updater (user agent `FloppaBoost/<version>`) counts as "app-update". The privacy policy describes exactly this; keep it true.
- Contact: the email address is deliberately not written into this repo; the contact page and privacy policy point to the legal imprint and https://floppaland.com/contact/, which list it.
- Search engines (done 2026-12-11): Google Search Console verified with `updates/googlee3e2342532254b80.html` (written by the generator; never remove it) and `sitemap.xml` submitted; Bing Webmaster Tools verified with the `msvalidate.01` meta tag on the home page and `sitemap.xml` submitted; IndexNow pings changed pages on every push.

## Rules set by the owner

- Only real settings switches. No info-only checks or benchmark features as new additions, no driver update advice (drivers are up to date).
- Never touch AMD graphics drivers or their settings, by any route (registry, ADLX, AMD Software). Never change the BIOS; information about BIOS settings is fine.
- No custom presets. Two one-click buttons only, both asked for by the owner: "Apply recommended" (recommended boosts) and "Turn on all" (every boost that is off, after a confirmation listing the ones with a trade-off, see `tweaks::trade_off`; BitLocker is never included).
- Nothing that conflicts with THE FINALS' anti-cheat: Memory Integrity, Secure Boot and driver signing stay on, no bcdedit / timer / HPET tweaks, nothing that touches the game process, no NVIDIA Profile Inspector style driver profiles.
- Security stays on: Windows Update, Defender real-time protection, SmartScreen, CPU vulnerability mitigations, no hosts-file blocking.
- Only performance settings. Comfort changes (for example audio volume during calls) don't belong in the app.
- No emoji or symbol glyphs in the app or website UI; text labels only.
- Research goes into `research/RESEARCH.md` with dates and sources before a boost ships. Be honest about what a boost does; don't promise FPS numbers.
- Floppa Crosshair is a separate app and is never bundled.
- Patreon: https://patreon.com/kianfloppa

## Adding a boost

Add a `Tweak` to `all()` in `src/tweaks.rs` (id, name, plain description with the trade-off, category, impact, restart, recommended, kind). Most boosts are `Kind::Reg` (registry values with the value that counts as "on", the Windows default and the value assumed when missing), `Kind::TasksOff`, `Kind::ServiceOff`, power settings or adapter properties. Rules the code relies on:

- No two boosts write the same registry value, power setting, service or task (`tools/audit.py` enforces it).
- A boost that can't do anything on a PC (its service isn't installed, the thing it switches off is already gone because of another boost) returns a "Not needed: ..." reason from `not_available_reason`, unless Floppa Boost switched it on earlier (then it stays switchable back).
- A boost must not work against another one (0.66: "Power throttling off" was demoted because it fights "background workers yield to the game"). Check the neighbours before adding one.
- Boosts that share a backup list (scheduled tasks) need their own `is_*_task` matcher in `Backup::has`.
- Adapter, device and task boosts go through `apply_each`, so an item that Windows refuses is remembered and skipped instead of blocking the boost.
- Registry keys that Windows protects from administrators (Windows Search, audio endpoint FxProperties) can't be written; check that a key is writable before building on it.
- A boost that is withdrawn gets a one-time restore in `Backup::restore_retired`.

## Open items

- Debloat rounds 0.64-0.66 (services, handwriting removal, preinstalled apps, AI Fabric service, audit fixes) are untested on real Windows. If the Ink Handwriting entries come back after that boost, look at the task `\Microsoft\Windows\LanguageComponentsInstaller\ReconcileLanguageResources` first.

- Waiting for real-Windows confirmation: restart tracking and the Memory Integrity diagnosis (0.59.0), the Store app and program task sections of the Startup apps tab, the four boosts from 0.62.0.
- The owner hasn't decided whether "Graphics power settings at maximum" (an AMD power-plan entry), "Windows doesn't swap your graphics driver" and the shader cache button count as touching AMD drivers.
- Branches `next-round`, `next-round-2` ... `next-round-5` and `polish` on GitHub are merged into `main` and can be deleted (deleting branches needs the owner's OK).
- No release tags on GitHub yet (cloud sessions can't push tags). To add them from a normal PC: for every commit that changed `updates/version.json`, tag it `v` + the version in that file.
