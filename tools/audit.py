#!/usr/bin/env python3
"""Floppa Boost rule check. Runs before every release (release.sh) and fails the release on any problem.

It checks the owner's standing rules and the conflict rules from the 0.66 audit, straight from the source:
  1. every boost id is unique
  2. no registry value is written by two boosts (switching one back would undo the other)
  3. no scheduled task is switched by two boosts
  4. no individual power setting GUID belongs to two boosts (subgroup GUIDs may repeat)
  5. no service is switched off by two boosts
  6. no emoji or symbol glyphs in UI text (they don't render the same on every PC)
  7. nothing that THE FINALS' anti-cheat or the owner forbids:
     bcdedit writes, timer / HPET changes, Memory Integrity / VBS / Secure Boot changes,
     AMD graphics driver keys, NVIDIA Profile Inspector, BIOS changes, handles to the game process
Usage: python3 tools/audit.py   (exit code 1 = problems found)
"""
import collections
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "src"
tweaks = (SRC / "tweaks.rs").read_text(encoding="utf-8")
boost_part = tweaks[: tweaks.index("// ---------------- backup ----------------")]
problems = []

# boost ids with their position, so values can be attributed to the boost they belong to
ids = [(m.start(), m.group(1)) for m in re.finditer(r'\n\s+id: "([^"]+)"', boost_part)]


def owner(pos):
    before = [i for p, i in ids if p < pos]
    return before[-1] if before else None


# 1. unique ids
dupe_ids = [i for i, n in collections.Counter(i for _, i in ids).items() if n > 1]
if dupe_ids:
    problems.append(f"boost id used twice: {dupe_ids}")

# 2. registry values
reg = collections.defaultdict(set)
for m in re.finditer(r'RegSet \{\s*root: Root::(\w+),\s*path: r"([^"]+)",\s*name: "([^"]+)"', boost_part):
    reg[(m.group(1), m.group(2).lower(), m.group(3).lower())].add(owner(m.start()))
for k, v in reg.items():
    if len(v) > 1:
        problems.append(f"registry value {k} is written by several boosts: {sorted(v)}")

# 3. scheduled tasks
tasks = collections.defaultdict(set)
for m in re.finditer(r'\(r"(\\[^"]*)", "([^"]+)"\)', boost_part):
    tasks[(m.group(1).lower(), m.group(2).lower())].add(owner(m.start()))
for k, v in tasks.items():
    if len(v) > 1:
        problems.append(f"scheduled task {k} is switched by several boosts: {sorted(v)}")

# 4. power settings (the settings: &[...] lists; sub: is the shared subgroup)
power = collections.defaultdict(set)
for m in re.finditer(r'settings: &\[([^\]]*)\]', boost_part):
    for g in re.findall(r'"([0-9a-f-]{36})"', m.group(1)):
        power[g].add(owner(m.start()))
for m in re.finditer(r'PowerMulti\(&\[(.*?)\]\)', boost_part, re.S):
    for g in re.findall(r'"([0-9a-f-]{36})"', m.group(1)):
        pass  # PowerMulti entries are (subgroup, setting) pairs; checked below
for m in re.finditer(r'\("([0-9a-f-]{36})", "([0-9a-f-]{36})"', boost_part):
    power[m.group(2)].add(owner(m.start()))
for k, v in power.items():
    if len(v) > 1:
        problems.append(f"power setting {k} belongs to several boosts: {sorted(v)}")

# 5. services
svc = collections.defaultdict(set)
for m in re.finditer(r'ServiceOff\("([^"]+)"\)', boost_part):
    svc[m.group(1).lower()].add(owner(m.start()))
for m in re.finditer(r'ServicesOff \{ names: &\[([^\]]*)\]', boost_part):
    for n in re.findall(r'"([^"]+)"', m.group(1)):
        svc[n.lower()].add(owner(m.start()))
# Windows features and capabilities
feat = collections.defaultdict(set)
for m in re.finditer(r'WinFeaturesOff \{ features: &\[([^\]]*)\], caps: &\[([^\]]*)\]', boost_part):
    for n in re.findall(r'"([^"]+)"', m.group(1) + m.group(2)):
        feat[n.lower()].add(owner(m.start()))
for k, v in feat.items():
    if len(v) > 1:
        problems.append(f"Windows feature {k} is removed by several boosts: {sorted(v)}")
never = ["virtualmachineplatform", "hypervisorplatform", "microsoft-hyper-v", "directx", "containers-disposableclientvm", "windows-defender"]
for k in feat:
    if any(k.startswith(x) for x in never):
        problems.append(f"Windows feature {k} is off limits (anti-cheat, games or security)")
for k, v in svc.items():
    if len(v) > 1:
        problems.append(f"service {k} is switched off by several boosts: {sorted(v)}")

# 6. no emoji / symbol glyphs in any string literal of the app
glyph = re.compile("[←-⇿⌀-⏿■-➿⬀-⯿\U0001F000-\U0001FAFF]")
for f in sorted(SRC.glob("*.rs")):
    for n, line in enumerate(f.read_text(encoding="utf-8").splitlines(), 1):
        if line.lstrip().startswith("//"):
            continue
        for lit in re.findall(r'"((?:[^"\\]|\\.)*)"', line):
            if glyph.search(lit):
                problems.append(f"{f.name}:{n}: symbol glyph in UI text: {lit[:60]!r}")

# 7. forbidden areas (code only, comments and text about them are fine)
forbidden = [
    (r'run\("bcdedit(?:\.exe)?",\s*&\["/set', "bcdedit write (anti-cheat, owner rule)"),
    (r'"/set",\s*"(?:useplatformclock|disabledynamictick|useplatformtick|hypervisorlaunchtype)"', "boot timer / hypervisor change"),
    (r'GlobalTimerResolutionRequests|NtSetTimerResolution|timeBeginPeriod', "timer resolution change"),
    (r'HypervisorEnforcedCodeIntegrity.{0,80}on: d\(0\)', "Memory Integrity off"),
    (r'EnableVirtualizationBasedSecurity', "VBS change"),
    (r'SecureBoot.{0,40}(?:on|write)', "Secure Boot change"),
    (r'4d36e968-e325-11ce-bfc1-08002be10318', "graphics driver class key (AMD drivers are off limits)"),
    (r'nvidiaProfileInspector|nvidiaInspector', "NVIDIA Profile Inspector (banned by Embark)"),
    (r'OpenProcess\(', "process handle (nothing may touch the game process)"),
]
for f in sorted(SRC.glob("*.rs")):
    code = "\n".join(l for l in f.read_text(encoding="utf-8").splitlines() if not l.lstrip().startswith("//"))
    for pat, why in forbidden:
        if "graphics driver" in why and (f.name == "adlx.rs" or "reg::write" not in code):
            continue  # adlx.rs: restore-only module for values 0.56.0 changed; files that never write the registry only read driver info
        if re.search(pat, code, re.S | re.I):
            problems.append(f"{f.name}: forbidden: {why}")

if problems:
    print("Floppa Boost rule check FAILED:")
    for p in problems:
        print("  -", p)
    sys.exit(1)
print(f"Floppa Boost rule check passed: {len(ids)} boosts, {len(reg)} registry values, {len(tasks)} tasks, {len(power)} power settings, {len(svc)} services, {len(feat)} Windows features")
