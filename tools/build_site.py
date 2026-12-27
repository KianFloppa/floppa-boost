#!/usr/bin/env python3
"""Builds the Floppa Boost website (https://floppaboost.pages.dev) into updates/.

Everything on the site comes from the app's own data, so it can't go stale:
  - the boosts on /features/ are read from src/tweaks.rs (name, description, category, recommended, restart)
  - version, date, SHA-256 and size come from updates/version.json and updates/FloppaBoost.exe
  - the patch notes come from updates/changelog.json (written by release.sh, published by publish.sh)
It also writes sitemap.xml (lastmod = the day a page really changed, kept in tools/site_lastmod.json),
robots.txt, llms.txt, feed.xml, security.txt, 404.html and the share picture assets/og.png.
Page scripts and the stylesheet are copied from tools/site/ into updates/assets/.

Never moves /version.json or /FloppaBoost.exe: every installed copy updates itself from those two addresses.
Contact: the site points to the contact page on floppaland.com and the legal imprint (both list the address).
Usage: python3 tools/build_site.py   (publish.sh runs it)
"""
import datetime
import hashlib
import html
import io
import json
import pathlib
import re
import zoneinfo

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "updates"
SRC = ROOT / "tools" / "site"
HOST = "https://floppaboost.pages.dev"
GITHUB = "https://github.com/KianFloppa/floppa-boost"
PATREON = "https://www.patreon.com/c/kianfloppa"
IMPRINT = "https://mein.online-impressum.de/kianfloppa/"
CONTACT = "https://floppaland.com/contact/"
DISCORD = "https://discord.gg/eMkAEEGpPB"
BING = "9A0A752A0233CA00ADC194C65C154B3F"  # same Bing Webmaster code on every KianFloppa site (INDEXING.md)
INDEXNOW_KEY = "5f0b8c1e93a64d2c8e7a41b6d0f3c972"
TODAY = datetime.datetime.now(zoneinfo.ZoneInfo("Europe/Berlin")).date()
MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]

e = html.escape


# Platform icons in the download buttons (2026-12-22, Kian's pick): Windows (Devicon, MIT), Tux (Simple Icons, CC0). Styled by svg.osi in site.css.
WIN_SVG = '<svg class="osi" viewBox="0 0 128 128" aria-hidden="true"><path d="M67.328 67.331h60.669V128H67.328zm-67.325 0h60.669V128H.003zM67.328 0h60.669v60.669H67.328zM.003 0h60.669v60.669H.003z"/></svg>'
TUX_SVG = '<svg class="osi" viewBox="0 0 24 24" aria-hidden="true"><path d="M12.504 0c-.155 0-.315.008-.48.021-4.226.333-3.105 4.807-3.17 6.298-.076 1.092-.3 1.953-1.05 3.02-.885 1.051-2.127 2.75-2.716 4.521-.278.832-.41 1.684-.287 2.489a.424.424 0 00-.11.135c-.26.268-.45.6-.663.839-.199.199-.485.267-.797.4-.313.136-.658.269-.864.68-.09.189-.136.394-.132.602 0 .199.027.4.055.536.058.399.116.728.04.97-.249.68-.28 1.145-.106 1.484.174.334.535.47.94.601.81.2 1.91.135 2.774.6.926.466 1.866.67 2.616.47.526-.116.97-.464 1.208-.946.587-.003 1.23-.269 2.26-.334.699-.058 1.574.267 2.577.2.025.134.063.198.114.333l.003.003c.391.778 1.113 1.132 1.884 1.071.771-.06 1.592-.536 2.257-1.306.631-.765 1.683-1.084 2.378-1.503.348-.199.629-.469.649-.853.023-.4-.2-.811-.714-1.376v-.097l-.003-.003c-.17-.2-.25-.535-.338-.926-.085-.401-.182-.786-.492-1.046h-.003c-.059-.054-.123-.067-.188-.135a.357.357 0 00-.19-.064c.431-1.278.264-2.55-.173-3.694-.533-1.41-1.465-2.638-2.175-3.483-.796-1.005-1.576-1.957-1.56-3.368.026-2.152.236-6.133-3.544-6.139zm.529 3.405h.013c.213 0 .396.062.584.198.19.135.33.332.438.533.105.259.158.459.166.724 0-.02.006-.04.006-.06v.105a.086.086 0 01-.004-.021l-.004-.024a1.807 1.807 0 01-.15.706.953.953 0 01-.213.335.71.71 0 00-.088-.042c-.104-.045-.198-.064-.284-.133a1.312 1.312 0 00-.22-.066c.05-.06.146-.133.183-.198.053-.128.082-.264.088-.402v-.02a1.21 1.21 0 00-.061-.4c-.045-.134-.101-.2-.183-.333-.084-.066-.167-.132-.267-.132h-.016c-.093 0-.176.03-.262.132a.8.8 0 00-.205.334 1.18 1.18 0 00-.09.4v.019c.002.089.008.179.02.267-.193-.067-.438-.135-.607-.202a1.635 1.635 0 01-.018-.2v-.02a1.772 1.772 0 01.15-.768c.082-.22.232-.406.43-.533a.985.985 0 01.594-.2zm-2.962.059h.036c.142 0 .27.048.399.135.146.129.264.288.344.465.09.199.14.4.153.667v.004c.007.134.006.2-.002.266v.08c-.03.007-.056.018-.083.024-.152.055-.274.135-.393.2.012-.09.013-.18.003-.267v-.015c-.012-.133-.04-.2-.082-.333a.613.613 0 00-.166-.267.248.248 0 00-.183-.064h-.021c-.071.006-.13.04-.186.132a.552.552 0 00-.12.27.944.944 0 00-.023.33v.015c.012.135.037.2.08.334.046.134.098.2.166.268.01.009.02.018.034.024-.07.057-.117.07-.176.136a.304.304 0 01-.131.068 2.62 2.62 0 01-.275-.402 1.772 1.772 0 01-.155-.667 1.759 1.759 0 01.08-.668 1.43 1.43 0 01.283-.535c.128-.133.26-.2.418-.2zm1.37 1.706c.332 0 .733.065 1.216.399.293.2.523.269 1.052.468h.003c.255.136.405.266.478.399v-.131a.571.571 0 01.016.47c-.123.31-.516.643-1.063.842v.002c-.268.135-.501.333-.775.465-.276.135-.588.292-1.012.267a1.139 1.139 0 01-.448-.067 3.566 3.566 0 01-.322-.198c-.195-.135-.363-.332-.612-.465v-.005h-.005c-.4-.246-.616-.512-.686-.71-.07-.268-.005-.47.193-.6.224-.135.38-.271.483-.336.104-.074.143-.102.176-.131h.002v-.003c.169-.202.436-.47.839-.601.139-.036.294-.065.466-.065zm2.8 2.142c.358 1.417 1.196 3.475 1.735 4.473.286.534.855 1.659 1.102 3.024.156-.005.33.018.513.064.646-1.671-.546-3.467-1.089-3.966-.22-.2-.232-.335-.123-.335.59.534 1.365 1.572 1.646 2.757.13.535.16 1.104.021 1.67.067.028.135.06.205.067 1.032.534 1.413.938 1.23 1.537v-.043c-.06-.003-.12 0-.18 0h-.016c.151-.467-.182-.825-1.065-1.224-.915-.4-1.646-.336-1.77.465-.008.043-.013.066-.018.135-.068.023-.139.053-.209.064-.43.268-.662.669-.793 1.187-.13.533-.17 1.156-.205 1.869v.003c-.02.334-.17.838-.319 1.35-1.5 1.072-3.58 1.538-5.348.334a2.645 2.645 0 00-.402-.533 1.45 1.45 0 00-.275-.333c.182 0 .338-.03.465-.067a.615.615 0 00.314-.334c.108-.267 0-.697-.345-1.163-.345-.467-.931-.995-1.788-1.521-.63-.4-.986-.87-1.15-1.396-.165-.534-.143-1.085-.015-1.645.245-1.07.873-2.11 1.274-2.763.107-.065.037.135-.408.974-.396.751-1.14 2.497-.122 3.854a8.123 8.123 0 01.647-2.876c.564-1.278 1.743-3.504 1.836-5.268.048.036.217.135.289.202.218.133.38.333.59.465.21.201.477.335.876.335.039.003.075.006.11.006.412 0 .73-.134.997-.268.29-.134.52-.334.74-.4h.005c.467-.135.835-.402 1.044-.7zm2.185 8.958c.037.6.343 1.245.882 1.377.588.134 1.434-.333 1.791-.765l.211-.01c.315-.007.577.01.847.268l.003.003c.208.199.305.53.391.876.085.4.154.78.409 1.066.486.527.645.906.636 1.14l.003-.007v.018l-.003-.012c-.015.262-.185.396-.498.595-.63.401-1.746.712-2.457 1.57-.618.737-1.37 1.14-2.036 1.191-.664.053-1.237-.2-1.574-.898l-.005-.003c-.21-.4-.12-1.025.056-1.69.176-.668.428-1.344.463-1.897.037-.714.076-1.335.195-1.814.12-.465.308-.797.641-.984l.045-.022zm-10.814.049h.01c.053 0 .105.005.157.014.376.055.706.333 1.023.752l.91 1.664.003.003c.243.533.754 1.064 1.189 1.637.434.598.77 1.131.729 1.57v.006c-.057.744-.48 1.148-1.125 1.294-.645.135-1.52.002-2.395-.464-.968-.536-2.118-.469-2.857-.602-.369-.066-.61-.2-.723-.4-.11-.2-.113-.602.123-1.23v-.004l.002-.003c.117-.334.03-.752-.027-1.118-.055-.401-.083-.71.043-.94.16-.334.396-.4.69-.533.294-.135.64-.202.915-.47h.002v-.002c.256-.268.445-.601.668-.838.19-.201.38-.336.663-.336zm7.159-9.074c-.435.201-.945.535-1.488.535-.542 0-.97-.267-1.28-.466-.154-.134-.28-.268-.373-.335-.164-.134-.144-.333-.074-.333.109.016.129.134.199.2.096.066.215.2.36.333.292.2.68.467 1.167.467.485 0 1.053-.267 1.398-.466.195-.135.445-.334.648-.467.156-.136.149-.267.279-.267.128.016.034.134-.147.332a8.097 8.097 0 01-.69.468zm-1.082-1.583V5.64c-.006-.02.013-.042.029-.05.074-.043.18-.027.26.004.063 0 .16.067.15.135-.006.049-.085.066-.135.066-.055 0-.092-.043-.141-.068-.052-.018-.146-.008-.163-.065zm-.551 0c-.02.058-.113.049-.166.066-.047.025-.086.068-.14.068-.05 0-.13-.02-.136-.068-.01-.066.088-.133.15-.133.08-.031.184-.047.259-.005.019.009.036.03.03.05v.02h.003z"/></svg>'

def nice_date(iso):
    y, m, d = (int(x) for x in iso.split("-"))
    return f"{d} {MONTHS[m - 1]} {y}"


# ---------------------------------------------------------------- data from the app

def rust_str(s):
    return s.replace('\\"', '"').replace("\\\\", "\\")


def boosts():
    src = (ROOT / "src" / "tweaks.rs").read_text(encoding="utf-8")
    body = src[: src.index("// ---------------- backup ----------------")]
    titles = dict(re.findall(r'Category::(\w+) => "([^"]+)"', src))
    out = []
    for m in re.finditer(r'Tweak \{\s*id: "([^"]+)",\s*name: "((?:[^"\\]|\\.)*)",\s*desc: "((?:[^"\\]|\\.)*)",\s*'
                         r'category: Category::(\w+),\s*impact: Impact::(\w+),\s*restart: (\w+),\s*recommended: (\w+)', body):
        out.append({"id": m.group(1), "name": rust_str(m.group(2)), "desc": rust_str(m.group(3)), "cat": m.group(4),
                    "cat_title": titles.get(m.group(4), m.group(4)), "imp": m.group(5), "restart": m.group(6) == "true", "rec": m.group(7) == "true"})
    return out


BOOSTS = boosts()
VERSION = json.loads((OUT / "version.json").read_text(encoding="utf-8"))
LOG = json.loads((OUT / "changelog.json").read_text(encoding="utf-8"))
EXE_MB = (OUT / "FloppaBoost.exe").stat().st_size / 1_000_000
N = len(BOOSTS)
N_REC = sum(b["rec"] for b in BOOSTS)
VER = VERSION["version"]
UPDATED = nice_date(VERSION.get("date") or LOG[0]["date"])
SIZE = f"{EXE_MB:.1f} MB"


def asset_v(name):
    """cache-busting ?v= from the file's content"""
    return hashlib.sha256((OUT / "assets" / name).read_bytes()).hexdigest()[:10]


# ---------------------------------------------------------------- page frame

NAV = [("/features/", "Features"), ("/safety/", "Safety"), ("/patch-notes/", "Patch notes"), ("/stats/", "Stats"), (GITHUB, "Source code")]


def header(path):
    links = "".join(f'<a href="{h}"{" aria-current=\"page\"" if path == h else ""}{" rel=\"noopener\"" if h.startswith("http") else ""}>{t}</a>' for h, t in NAV)
    dl_cur = ' aria-current="page"' if path == "/download/" else ""
    return f"""<header class="top"><div class="wrap">
<a class="brand" href="/"><img src="/icon.png" alt="" width="32" height="32">Floppa Boost</a>
<nav aria-label="Main">{links}</nav>
<a class="top-dl" href="/download/"{dl_cur}>Download</a>
</div></header>"""


FOOTER = f"""<footer class="foot"><div class="wrap">
<div id="kf-footer" data-by="Made by" data-links="Legal imprint|{IMPRINT};Privacy|/privacy/;Terms|/legal/;Source code|{GITHUB};Code signing|/code-signing/" data-note="Only official download: floppaboost.pages.dev. Not affiliated with Embark Studios or Microsoft."></div>
</div></footer>
<script src="/assets/kf-footer.js?v={asset_v('kf-footer.js')}" defer></script>"""   # 2026-12-14 (Kian): the short shared footer; the other sites are one click away through @KianFloppa


def breadcrumbs(path, name):
    return {"@context": "https://schema.org", "@type": "BreadcrumbList", "itemListElement": [
        {"@type": "ListItem", "position": 1, "name": "Floppa Boost", "item": HOST + "/"},
        {"@type": "ListItem", "position": 2, "name": name, "item": HOST + path}]}


PAGES = {}  # path -> html


def page(path, title, desc, main, crumb=None, ld=None, scripts=(), noindex=False, extra_head=""):
    assert len(title) <= 70, title
    assert 50 <= len(desc) <= 160, (path, len(desc))
    canonical = HOST + path
    lds = list(ld or [])
    if crumb:
        lds.append(breadcrumbs(path, crumb))
    ld_html = "".join(f'<script type="application/ld+json">{json.dumps(x, ensure_ascii=False)}</script>\n' for x in lds)
    js = "".join(f'<script src="/assets/{s}?v={asset_v(s)}" defer></script>\n' for s in scripts)
    robots = '<meta name="robots" content="noindex">\n' if noindex else ""
    PAGES[path] = f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{e(title)}</title>
<meta name="description" content="{e(desc)}">
{robots}<link rel="canonical" href="{canonical}">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Floppa Boost">
<meta property="og:title" content="{e(title)}">
<meta property="og:description" content="{e(desc)}">
<meta property="og:url" content="{canonical}">
<meta property="og:image" content="{HOST}/assets/og.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="Floppa Boost: Windows, tuned for THE FINALS">
<meta name="twitter:card" content="summary_large_image">
<meta name="theme-color" content="#1a1d21">
<link rel="icon" type="image/png" href="/favicon.png">
<link rel="alternate" type="application/rss+xml" title="Floppa Boost patch notes" href="/feed.xml">
<link rel="preload" href="/fonts/atkinson-hyperlegible-latin-700-normal.woff2" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="/fonts/atkinson-hyperlegible-latin-400-normal.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="/assets/site.css?v={asset_v('site.css')}">
<link rel="stylesheet" href="/assets/kf-footer.css?v={asset_v('kf-footer.css')}">
{extra_head}{ld_html}<script src="/assets/live.js?v={asset_v('live.js')}" defer></script>
{js}</head>
<body>
<a class="skip" href="#main">Skip to content</a>
{header(path)}
<main id="main">
{main}
</main>
{FOOTER}
</body>
</html>
"""


# ---------------------------------------------------------------- pages

AUTHOR = {"@type": "Person", "name": "KianFloppa", "url": "https://kianfloppa.pages.dev/"}
APP_LD = {
    "@context": "https://schema.org", "@type": "SoftwareApplication", "name": "Floppa Boost",
    "description": f"Free, open-source Windows 11 tweak app for THE FINALS: {N} settings that cost frames, stutter or input lag, each one a switch you can flip back.",
    "applicationCategory": "UtilitiesApplication", "operatingSystem": "Windows 11", "softwareVersion": VER,
    "datePublished": "2026-12-10", "dateModified": VERSION.get("date", ""), "downloadUrl": HOST + "/download/",
    "fileSize": SIZE, "license": "https://opensource.org/license/mit", "isAccessibleForFree": True,
    "offers": {"@type": "Offer", "price": "0", "priceCurrency": "EUR"}, "author": AUTHOR,
    "url": HOST + "/", "image": HOST + "/assets/og.png", "sameAs": [GITHUB],
}
SITE_LD = {"@context": "https://schema.org", "@type": "WebSite", "name": "Floppa Boost", "url": HOST + "/", "author": AUTHOR}

MOCK_ROWS = ["Game Mode", "Hardware-accelerated GPU scheduling", "Ultimate Performance power plan", "CPU core parking off",
             "Game Bar recording off", "Network adapter never switched off to save power", "THE FINALS traffic marked high priority",
             "Telemetry service off"]


def home():
    rows = "".join(f'<li><span class="switch"></span><span class="row-name">{e(r)}<span class="row-state">Can be optimized</span></span></li>' for r in MOCK_ROWS)
    main = f"""<div class="wrap hero">
<div class="hero-text">
<h1>Windows, tuned for THE&nbsp;FINALS.</h1>
<p class="lede">Floppa Boost turns off the Windows settings that cost frames, cause stutter or add input lag in THE FINALS: power saving, background tasks, telemetry and more. {N} switches, and every one can be switched back.</p>
<div class="hero-cta"><a class="btn-dl" href="/download/">{WIN_SVG}Download for Windows 11</a><a class="btn-src" href="{GITHUB}" rel="noopener"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"/></svg>Source code</a></div>
<div class="open"><span>Open source, MIT license</span><span>No account, no ads</span><span>Every change reversible</span></div>
<p class="meta">Version {VER}, updated {UPDATED}. For Windows 11 only. How much it helps depends on how your PC was set up before.</p>
</div>
<div class="app" aria-label="Preview of the Floppa Boost app">
<div class="app-bar"><img src="/icon.png" alt="" width="18" height="18">Floppa Boost</div>
<ul class="app-rows" id="rows">{rows}</ul>
<div class="app-foot"><div class="bar"><i id="bar"></i></div><div class="bar-label" id="bar-label">0 of 8 recommended boosts on</div></div>
</div>
</div>
<div class="wrap"><div class="facts">
<a class="fact" href="/features/"><b>Every switch reversible</b><span>{N} switches, {N_REC} recommended with one click. The old value is saved first; flip a switch back and it returns.</span></a>
<a class="fact" href="/safety/"><b>Hands off the game</b><span>Only Windows settings. The anti-cheat's Memory Integrity and Secure Boot, Defender and Windows Update stay on.</span></a>
<a class="fact" href="/patch-notes/"><b>Asks before updating</b><span>At the first start you choose: update by itself, or only when you press Install. {len(LOG)} versions so far.</span></a>
</div></div>
<div class="wrap"><div class="support">
<p><b>Finished, and staying that way.</b> Floppa Boost does what it was made for, so it isn't in active development anymore. What works today keeps working the same way, and from now on updates only fix crucial bugs. Found one, like a boost that breaks something or an app that won't start? Please report it.</p>
<a class="btn-line" href="/contact/">Report a crucial bug</a>
</div></div>
<div class="wrap"><div class="support">
<p><b>Free, no ads, no account.</b> Made by KianFloppa. Support on Patreon means more time for my games, apps and content.</p>
<a class="btn-line" href="{PATREON}" rel="noopener">Support on Patreon</a>
</div></div>"""
    page("/", "Floppa Boost: free Windows 11 FPS tweaks for THE FINALS",
         f"Free, open-source Windows 11 tweak app for THE FINALS: {N} settings that cost frames, stutter or input lag, each one a switch you can flip back.",
         main, ld=[SITE_LD, APP_LD], scripts=["home.js"],
         extra_head=f'<meta name="msvalidate.01" content="{BING}">\n')


def download():
    main = f"""<div class="wrap narrow">
<h1>Download Floppa Boost</h1>
<div class="dl-card">
<a class="btn-dl" href="/FloppaBoost.exe" download>{WIN_SVG}Download FloppaBoost.exe</a>
<p class="meta">Version {VER}, {SIZE}, updated {UPDATED}. For Windows 11 only (64-bit). One file, no installer. It asks before it updates itself.</p>
</div>
<div class="warn">
<h2>Expect a virus warning and an admin prompt</h2>
<p>Floppa Boost changes a lot of Windows at once: power plans, services, scheduled tasks, network adapters, Defender settings. That is exactly what antivirus programs watch for. It also isn't code-signed yet: signing through the free SignPath Foundation program is applied for (see the <a href="/code-signing/">code signing policy</a>). Your browser, Windows SmartScreen and some antivirus programs will flag it anyway. It's a false alarm, and all of the code is <a href="{GITHUB}" rel="noopener">public on GitHub</a>.</p>
<ol class="steps">
<li>Your browser says the file isn't commonly downloaded: choose <b>Keep</b>.</li>
<li>Windows says <b>Windows protected your PC</b>: click <b>More info</b>, then <b>Run anyway</b>.</li>
<li>Windows asks whether the app may make changes: click <b>Yes</b>.</li>
</ol>
</div>
<h2 class="sub">Stuck? Pick what you see</h2>
<details><summary>Your browser blocked the download</summary>
<p><b>Chrome</b> ("suspicious", "dangerous" or "not commonly downloaded"): press Ctrl+J to open your downloads, open the menu next to FloppaBoost.exe, choose <b>Keep</b> (it may say <b>Download suspicious file</b> or <b>Keep dangerous file</b>) and confirm.</p>
<p><b>Edge</b>: open the downloads (Ctrl+J), open the menu next to the file, choose <b>Keep</b>, then <b>Show more</b> and <b>Keep anyway</b>.</p>
<p><b>Firefox</b> ("This file may harm your computer" or "not commonly downloaded"): open the downloads list at the top right, right-click the file and choose <b>Allow Download</b>.</p>
<p>Only keep the file if you downloaded it from floppaboost.pages.dev.</p>
</details>
<details><summary>Windows blocked it</summary>
<p><b>Windows protected your PC</b> (SmartScreen): click <b>More info</b>, then <b>Run anyway</b>. It shows because the app is new and not signed yet.</p>
<p><b>Smart App Control</b> blocked it: Floppa Boost can't start while Smart App Control is on. Please don't switch Smart App Control off just for this: Windows can't switch it back on later without a reset.</p>
</details>
<details><summary>Your antivirus removed it</summary>
<p><b>Microsoft Defender</b>: open Windows Security, go to <b>Virus &amp; threat protection</b>, then <b>Protection history</b>, open the entry for FloppaBoost.exe and choose <b>Restore</b> or <b>Allow on device</b>.</p>
<p>Other antivirus programs have a quarantine list with a restore button. Restore the file and add it as an exception there.</p>
</details>
<details><summary>Why it needs administrator rights</summary>
<p>Almost every setting it changes lives in a protected part of Windows: the power plan, system services, network adapter options, Defender. Without administrator rights those switches simply fail, so the app asks once when it starts.</p>
<p>Floppa Boost saves your old value before it changes any setting, and "Apply recommended" and "Turn on all" make a Windows restore point first. Flip a switch back and your exact old setting returns. More on the <a href="/safety/">safety page</a>.</p>
</details>
<details id="check"><summary>Check that you got the real file</summary>
<p>Open a command window in your Downloads folder and run <code>certutil -hashfile FloppaBoost.exe SHA256</code>. The result must be exactly this (version {VER}):</p>
<p><code class="hash">{VERSION["sha256"]}</code></p>
<p>The app's own updater checks the same value before it installs an update.</p>
</details>
<details id="uninstall"><summary>Uninstall</summary>
<p>Open Floppa Boost and press <b>Revert everything</b>: every setting it changed goes back to your old value. Close it, then delete <code>FloppaBoost.exe</code> and the folder <code>%APPDATA%\\FloppaBoost</code>. Nothing else is installed.</p>
</details>
<h2 class="sub">Code signing policy</h2>
<p>Every official FloppaBoost.exe is built by GitHub Actions from the public code and published as a <a href="{GITHUB}/releases" rel="noopener">GitHub release</a> with its SHA-256. Signing through the SignPath Foundation open-source program is applied for; details in the <a href="/code-signing/">code signing policy</a>.</p>
<p class="small">Everything the app changes, with the reason, is on the <a href="/features/">features page</a>. Every version is in the <a href="/patch-notes/">patch notes</a>.</p>
<p class="small">Floppa Boost is free. If it helps you, you can <a href="{PATREON}" rel="noopener">support it on Patreon</a>.</p>
</div>"""
    page("/download/", "Download – Floppa Boost",
         f"Download Floppa Boost {VER} for Windows 11, free and open source, and what to click when your browser, SmartScreen or antivirus warns you.",
         main, crumb="Download")


CAT_ORDER = ["Finals", "Gaming", "Power", "Network", "Input", "Storage", "Privacy", "Features", "Visual"]
CAT_TEXT = {
    "Finals": "Settings that only concern THE FINALS: its exe on the fast GPU with above-normal priority, its traffic marked for priority, old compatibility flags removed, Defender skipping its files, and optionally the Steam overlay off for it.",
    "Gaming": "Game Mode, GPU scheduling, windowed-game optimizations, Game Bar recording off.",
    "Power": "Ultimate Performance plan, no core parking, no CPU frequency cap or throttling, USB, PCI Express and SSD power saving off.",
    "Network": "Adapters never nap to save power, Energy-Efficient Ethernet off, game traffic marked high priority, background downloads capped.",
    "Input": "Mouse acceleration off and the Sticky Keys pop-up gone, so a held Shift never throws you out of a fight.",
    "Storage": "Disk power saving, file system bookkeeping and the background services that read the disk while you play.",
    "Privacy": "Telemetry, diagnostics, ads, widgets, Recall and Windows services nobody needs on a gaming PC.",
    "Features": "Old or office-only parts of Windows you can remove: legacy Media Player, printing and server extras, deprecated tools like VBScript and WMIC. Each one can be installed again.",
    "Visual": "Animations and effects off for a snappier desktop. Optional: your games don't get faster from these.",
}
CAT_TEXT_SHORT = {"Finals": "THE FINALS", "Gaming": "gaming and graphics", "Power": "power and CPU", "Network": "network", "Input": "mouse and keyboard",
                  "Storage": "storage", "Privacy": "telemetry, ads and background services", "Features": "unused Windows features", "Visual": "desktop look"}


IMP_ORDER = ["High", "Medium", "Low", "Minimal"]
IMP_LABEL = {"High": "High impact", "Medium": "Medium impact", "Low": "Small impact", "Minimal": "No FPS effect"}


def features():
    top = []
    for imp, why in (("High", "The biggest levers for FPS and smooth frame times in THE FINALS."),
                     ("Medium", "Clear gains, or big ones on PCs where Windows or another tool changed the setting.")):
        items = [b for b in BOOSTS if b["imp"] == imp]
        links = "".join(f'<li><a href="#{e(b["id"])}">{e(b["name"])}</a></li>' for b in items)
        top.append(f'<section class="imp"><h3>{IMP_LABEL[imp]} ({len(items)})</h3><p class="small">{why}</p><ul class="imp-list">{links}</ul></section>')
    n_small = sum(b["imp"] == "Low" for b in BOOSTS)
    n_none = sum(b["imp"] == "Minimal" for b in BOOSTS)
    cats = []
    for i, c in enumerate(CAT_ORDER):
        items = sorted((b for b in BOOSTS if b["cat"] == c), key=lambda b: IMP_ORDER.index(b["imp"]))
        if not items:
            continue
        lis = []
        for b in items:
            tags = f'<span class="tag imp-{b["imp"].lower()}">{IMP_LABEL[b["imp"]]}</span>'
            tags += '<span class="tag rec">Recommended</span>' if b["rec"] else '<span class="tag">Optional</span>'
            if b["restart"]:
                tags += '<span class="tag">Restart</span>'
            lis.append(f'<li id="{e(b["id"])}"><h3>{e(b["name"])}</h3><p class="tags">{tags}</p><p>{e(b["desc"])}</p></li>')
        rec = sum(b["rec"] for b in items)
        cats.append(f"""<details class="cat"><summary><span><b>{e(items[0]["cat_title"])}</b><small>{len(items)} boosts, {rec} recommended</small></span></summary>
<p class="cat-intro">{e(CAT_TEXT.get(c, ""))}</p><ul class="boosts">{"".join(lis)}</ul></details>""")
    main = f"""<div class="wrap narrow">
<h1>Everything Floppa Boost changes</h1>
<p class="lede">{N} switches. "Apply recommended" turns on the {N_REC} recommended ones, "Turn on all" every one after showing you which change how Windows works, or you pick them yourself. Each one shows whether Windows already had it, saves the old value first, and goes back to exactly that value when you switch it off.</p>
<h2 class="sub">Most impactful first</h2>
<p>Rated for THE FINALS by how much a boost can help when it applies on your PC. The other {n_small} have a small impact and {n_none} have no FPS effect (privacy, disk space, tidy-up, looks); they're in the areas below, most impactful first.</p>
{"".join(top)}
<h2 class="sub">All boosts by area</h2>
{"".join(cats)}
<h2 class="sub">More than switches</h2>
<ul class="ticks">
<li><b>Startup and apps</b><span>Startup apps, program services and scheduled tasks you can turn off one by one, and preinstalled Windows apps like News, Clipchamp or Teams you can remove and get back from the Store.</span></li>
<li><b>Clean up</b><span>Temp files, old Windows Update files, Windows setup leftovers, graphics driver crash reports, THE FINALS crash files, older restore points (optional), crash dumps and logs. Never shader caches.</span></li>
<li><b>THE FINALS tools</b><span>A shader cache reset (Embark suggests it when stutter starts after an update), your monitor's highest refresh rate, and unpacking game files that Windows compressed.</span></li>
<li><b>Revert everything</b><span>One button puts every changed setting back, and "Apply recommended" and "Turn on all" make a restore point first.</span></li>
</ul>
<p class="small">The sources behind every boost, and every idea that was checked and left out, are in the <a href="{GITHUB}/blob/main/research/RESEARCH.md" rel="noopener">research notes</a>.</p>
</div>"""
    page("/features/", "All boosts – Floppa Boost",
         f"All {N} boosts in Floppa Boost: power, CPU, GPU, network, input and background services for THE FINALS, each with what it does and costs.",
         main, crumb="Features")


def safety():
    main = f"""<div class="wrap narrow">
<h1>How Floppa Boost keeps your PC safe</h1>
<p class="lede">It only changes Windows settings, the same ones you could change yourself. Before it changes one, it writes down the old value.</p>
<div class="two">
<section><h2>What it does for safety</h2><ul class="ticks">
<li><b>Restore point first</b><span>"Apply recommended" and "Turn on all" make a Windows restore point before they change anything: once a day by default, before every change if you want it fully safe, or never if you'd rather save the disk space. There's a button for one any time.</span></li>
<li><b>Every old value backed up</b><span>Switch a boost off and your original setting comes back. "Revert everything" does it for all of them.</span></li>
<li><b>No unneeded restarts</b><span>Settings that are already active are left alone, so it never asks for a restart that changes nothing.</span></li>
<li><b>Shows what you already had</b><span>The overview tells apart what was optimized before, what Floppa Boost changed and what's left.</span></li>
<li><b>Checked before every release</b><span>An automatic check stops a release if two boosts change the same setting or anything touches the areas on the right.</span></li>
</ul></section>
<section><h2>What it never touches</h2><ul class="ticks never">
<li><b>THE FINALS' anti-cheat requirements</b><span>Memory Integrity, Secure Boot, virtualization and driver signing stay on. No boot or timer tweaks.</span></li>
<li><b>THE FINALS itself</b><span>Nothing reads or hooks into the running game, and no game files or Engine.ini are changed (Clean up only deletes the game's own crash reports and logs if you tick them). The game's settings file (the same settings as its menu) only changes when you press Save on the Game settings page, with a backup first. Otherwise it only sets Windows options for the game, like its CPU and network priority.</span></li>
<li><b>Your graphics driver and BIOS</b><span>No driver settings, no firmware changes.</span></li>
<li><b>Your security</b><span>Windows Update, Defender's live protection, SmartScreen and the CPU security fixes stay on.</span></li>
</ul></section>
</div>
<div class="note">
<h2>Is it bannable?</h2>
<p>It shouldn't be: Floppa Boost only changes Windows settings and leaves everything THE FINALS' anti-cheat requires switched on. Still, no tool outside Embark can promise that, so use it at your own risk. If you ever run into an anti-cheat problem, contact Embark's player support and tell them you use a Windows tweak app.</p>
</div>
<h2 class="sub">Why antivirus programs flag it</h2>
<p>A program that changes services, power plans and Defender settings looks like what malware does, and Floppa Boost isn't code-signed yet. The code is open: anyone can read it on <a href="{GITHUB}" rel="noopener">GitHub</a>, and the <a href="/download/#check">download page</a> shows how to check that your file is the real one, and what to click when a warning shows.</p>
</div>"""
    page("/safety/", "Safety and anti-cheat – Floppa Boost",
         "How Floppa Boost keeps your PC safe: restore point, every old value backed up, and what it never touches, from the anti-cheat to your drivers.",
         main, crumb="Safety")


def patch_notes():
    def item(x, first):
        vid = "v" + x["version"].replace(".", "-")
        return (f'<li id="{vid}"{" class=\"newest\"" if first else ""}><div class="ver">Version {e(x["version"])}'
                f'<small>{nice_date(x["date"]) if x.get("date") else ""}</small></div><p>{e(x["notes"])}</p></li>')
    newest = "".join(item(x, i == 0) for i, x in enumerate(LOG[:10]))
    older = "".join(item(x, False) for x in LOG[10:])
    older_html = f'<details class="older"><summary>Older versions ({len(LOG) - 10})</summary><ul class="notes">{older}</ul></details>' if older else ""
    main = f"""<div class="wrap narrow">
<h1>Patch notes</h1>
<p class="lede">At the first start the app asks if it may update by itself. With Yes it looks when it starts and every 30 minutes, then updates and restarts. Automatic checks can be switched off next to the version line; then it only checks when you press "Check for updates". The technical changelog is on <a href="{GITHUB}#changelog" rel="noopener">GitHub</a>.</p>
<ul class="notes">{newest}</ul>
{older_html}
</div>"""
    page("/patch-notes/", "Patch notes – Floppa Boost",
         f"Every Floppa Boost version in plain language, newest first. The latest is version {VER} from {UPDATED}; the app asks before it updates itself.",
         main, crumb="Patch notes")


def stats():
    main = """<div class="wrap">
<h1>Live stats</h1>
<p class="lede">Who is on this site right now, and how often Floppa Boost was downloaded. Only totals are kept.</p>
<div class="st-grid">
<section class="card st-now"><h2><span class="dot" id="dot"></span>On this site right now</h2><p class="big" id="total">…</p><p class="muted" id="sub">connecting…</p></section>
<section class="card"><h2>Downloads from this site</h2><p class="big" id="dl-30">…</p><p class="muted">past 30 days, <b id="dl-all">…</b> all time</p></section>
<section class="card"><h2>Updates installed by the app</h2><p class="big" id="up-30">…</p><p class="muted">past 30 days, <b id="up-all">…</b> all time</p></section>
<section class="card"><h2>Visitors, past 30 days</h2><p class="big" id="m-u">…</p><p class="muted"><b id="m-v">…</b> visits, including refreshes</p></section>
<section class="card"><h2>Most online at once</h2><p class="big" id="r-m">…</p><p class="muted">past 30 days, <b id="r-a">…</b> all time</p></section>
<section class="card"><h2>Countries right now</h2><div id="countries" class="rows"><p class="muted">…</p></div></section>
<section class="card"><h2>Pages open right now</h2><div id="pages" class="rows"><p class="muted">…</p></div></section>
<section class="card wide"><h2>Top countries, past 30 days</h2><div id="rank" class="rows"><p class="muted">…</p></div></section>
</div>
<p class="small">Downloads and updates count each device once per day. Visitors are counted the same way, by a one-way code made from the IP address, the browser and a random daily code, which is deleted every day. No IP addresses and no cookies are stored. Details in the <a href="/privacy/">privacy policy</a>.</p>
</div>"""
    page("/stats/", "Live stats – Floppa Boost",
         "Live stats for Floppa Boost: people on the site right now, downloads, app updates and visitors over the past 30 days. Only totals are kept.",
         main, crumb="Live stats", scripts=["stats.js"])


def privacy():
    main = f"""<div class="wrap narrow prose">
<h1>Privacy policy</h1>
<p class="lede">No cookies, no tracking, no ads, no accounts, and the app sends no telemetry. Last updated 11 December 2026.</p>
<h2>1. Who is responsible</h2>
<p>KianFloppa, with address and email in the <a href="{IMPRINT}" rel="noopener">legal imprint</a>. You can also write through the <a href="/contact/">contact page</a>.</p>
<h2>2. Hosting</h2>
<p>This website and the app's update files are hosted by Cloudflare, Inc. (San Francisco, USA) with Cloudflare Pages. To deliver a page or a file, Cloudflare processes your IP address, the date and time, the requested address and your browser or app name. Legal basis: Art. 6(1)(f) GDPR (a working, secure website). Transfers to the USA rely on the EU-US Data Privacy Framework and standard contractual clauses.</p>
<h2>3. Live visitor counter</h2>
<p>While a page is open, it keeps a connection to the counter that shows how many people are on the site (the <a href="/stats/">live stats</a>). The counter holds your country (as Cloudflare reports it) and the page you're on, only in memory while the page is open. To count each device once per day, it makes a one-way code from your IP address, your browser name and a random code that changes every day; those codes are deleted every day at midnight UTC. Daily totals per country are kept for 30 days, and the record of most people online at once is kept. No IP address, cookie or identifier is stored. Legal basis: Art. 6(1)(f) GDPR; you can object under Art. 21 GDPR.</p>
<h2>4. Download and update counter</h2>
<p>When you download FloppaBoost.exe from this site, or when the app downloads an update of itself, a counter adds one, once per device per day, using the same daily one-way code as above. Only the totals are kept (past 30 days and all time). Legal basis: Art. 6(1)(f) GDPR.</p>
<h2>5. The app</h2>
<p>Floppa Boost runs on your PC. What it saves (the old value of every setting it changed, which boosts wait for a restart, a log of its changes) stays on your PC in <code>%APPDATA%\\FloppaBoost</code>. The app contacts only this website: it reads <code>/version.json</code> when it starts and every 30 minutes (or only when you press "Check for updates", if automatic checks are switched off), and downloads an update from here when there is one. Those requests carry your IP address and the app's name and version, and are handled as in sections 2 and 4. It sends no telemetry, no crash reports and nothing about your PC.</p>
<h2>6. Links to other sites</h2>
<p>Links to GitHub, Patreon, Discord, floppaland.com and the imprint provider send nothing until you click them. Then their own privacy policies apply.</p>
<h2>7. Email</h2>
<p>If you email me, I use your address and message only to answer you (Art. 6(1)(b) or (f) GDPR) and delete them when they're no longer needed.</p>
<h2>8. Your rights</h2>
<p>You have the right to access (Art. 15 GDPR), rectification (Art. 16), erasure (Art. 17), restriction (Art. 18), data portability (Art. 20) and to object (Art. 21). Write to the email address in the legal imprint. You can also complain to a data protection supervisory authority (Art. 77 GDPR).</p>
</div>"""
    page("/privacy/", "Privacy policy – Floppa Boost",
         "Privacy policy of Floppa Boost and its website: no cookies, no tracking, no telemetry; what hosting, the counters and the app's update check process.",
         main, crumb="Privacy policy")


def legal():
    main = f"""<div class="wrap narrow prose">
<h1>Terms and license</h1>
<h2>Legal imprint</h2>
<p>The legal imprint (Impressum) of KianFloppa is at <a href="{IMPRINT}" rel="noopener">mein.online-impressum.de/kianfloppa</a>.</p>
<h2>License</h2>
<p>Floppa Boost is free and open source under the <a href="{GITHUB}/blob/main/LICENSE" rel="noopener">MIT license</a>. You may use, copy, change and share it; the license text has to stay with it. The font on this site, <a href="/fonts/OFL-atkinson-hyperlegible.txt">Atkinson Hyperlegible</a>, is under the SIL Open Font License.</p>
<h2>Use at your own risk</h2>
<p>Floppa Boost changes Windows settings. It saves every old value, makes a restore point and can put everything back, but a PC can still behave differently afterwards. No one outside Embark Studios can guarantee how THE FINALS' anti-cheat treats any tool. Floppa Boost is given away for free; liability is limited as far as the law allows, which for a free gift under German law means intent and gross negligence (&sect; 521 BGB). Nothing here limits liability where the law doesn't allow it.</p>
<h2>Trademarks</h2>
<p>Floppa Boost is not affiliated with, endorsed by or connected to Embark Studios or Microsoft. THE FINALS is a trademark of Embark Studios AB. Windows is a trademark of Microsoft Corporation. Other names belong to their owners.</p>
<h2>Downloads</h2>
<p>The only official download is on this site. A file from anywhere else may be changed: check it with the SHA-256 value on the <a href="/download/#check">download page</a>.</p>
</div>"""
    page("/legal/", "Terms and license – Floppa Boost",
         "Legal imprint, MIT license, use at your own risk and trademark notes for Floppa Boost, the free Windows 11 tweak app for THE FINALS.",
         main, crumb="Terms and license")


def code_signing():
    main = f"""<div class="wrap narrow prose">
<h1>Code signing policy</h1>
<p class="lede">Floppa Boost is applying to the SignPath Foundation open-source program. Once approved, every official FloppaBoost.exe is signed: free code signing provided by <a href="https://about.signpath.io" rel="noopener">SignPath.io</a>, certificate by <a href="https://signpath.org" rel="noopener">SignPath Foundation</a>.</p>
<h2>What gets signed</h2>
<p>Only FloppaBoost.exe, built by the <a href="{GITHUB}/blob/main/.github/workflows/build.yml" rel="noopener">Build and release</a> GitHub Actions workflow from the public repository, from the commit its release is tagged on. Every build is published as a <a href="{GITHUB}/releases" rel="noopener">GitHub release</a> with its SHA-256. Its file details always say product name "Floppa Boost", company "KianFloppa" and the release version. Until signing is approved, check a download with the SHA-256 on the <a href="/download/#check">download page</a>.</p>
<h2>Team roles</h2>
<ul class="ticks"><li><b>Committers and reviewers</b><span><a href="https://github.com/KianFloppa" rel="noopener">KianFloppa</a>. Changes from anyone else come as pull requests and are reviewed before they are merged.</span></li>
<li><b>Approvers</b><span><a href="https://github.com/KianFloppa" rel="noopener">KianFloppa</a>: every release is approved by hand before it is signed.</span></li></ul>
<p>Everyone with commit or signing rights uses multi-factor authentication on GitHub and SignPath.</p>
<h2>Privacy</h2>
<p>The app contacts only this website: it checks <code>/version.json</code> for updates and downloads an update from here. It sends no telemetry, no crash reports and nothing about your PC. Details in the <a href="/privacy/">privacy policy</a>.</p>
<h2>System changes and uninstalling</h2>
<p>Floppa Boost changes Windows settings only when you switch a boost on. Each one explains what it changes and any trade-off first, saves the old value, and switching it off puts the old value back. To uninstall, press <b>Revert everything</b> in the app, close it, and delete FloppaBoost.exe and <code>%APPDATA%\\FloppaBoost</code>.</p>
</div>"""
    page("/code-signing/", "Code signing policy – Floppa Boost",
         "How Floppa Boost releases are built and signed: GitHub Actions builds from the public code, SignPath Foundation signing, team roles and privacy.",
         main, crumb="Code signing policy")


def contact():
    main = f"""<div class="wrap narrow prose">
<h1>Contact</h1>
<p class="lede">For problems, questions, press and business.</p>
<div class="two">
<section><h2>Email</h2><p>My email address is on my <a href="{CONTACT}" rel="noopener">main contact page</a> and in the <a href="{IMPRINT}" rel="noopener">legal imprint</a>. It's for problems, questions, press and business; I usually reply within a few days.</p></section>
<section><h2>Crucial bugs</h2><p>Floppa Boost is finished, so only crucial bugs still get fixed: a boost that breaks something in Windows or in the game, a setting that doesn't come back, or an app that won't start. Please report those as <a href="{GITHUB}/issues" rel="noopener">issues on GitHub</a>. For quick questions there's the <a href="{DISCORD}" rel="noopener">Floppa Discord</a>.</p></section>
</div>
<h2>A good bug report has</h2>
<ul class="ticks"><li><b>The Floppa Boost version</b><span>It's in the app and on the <a href="/patch-notes/">patch notes</a>.</span></li>
<li><b>Your Windows version</b><span>Press Windows+R, type winver, press Enter.</span></li>
<li><b>Which boost, and what it says</b><span>A screenshot of the row, including any red "Last try failed" text.</span></li>
<li><b>What you did right before</b><span>For example: pressed "Apply recommended", then restarted.</span></li>
<li><b>If the app closed with an error</b><span>The file <code>%APPDATA%\\FloppaBoost\\crash.log</code> (paste that path into the Explorer address bar).</span></li></ul>
<p class="small">Security problems: please report them privately by email first. What happens with your email is in the <a href="/privacy/">privacy policy</a>.</p>
</div>"""
    page("/contact/", "Contact – Floppa Boost",
         "Contact KianFloppa about Floppa Boost: email for problems, press and business, GitHub issues for bug reports, and what a good bug report needs.",
         main, crumb="Contact")


def not_found():
    main = """<div class="wrap narrow"><h1>Page not found</h1>
<p class="lede">This address doesn't exist (any more). The site has a <a href="/download/">download page</a>, the <a href="/features/">list of all boosts</a> and the <a href="/patch-notes/">patch notes</a>.</p></div>"""
    page("/404/", "Page not found – Floppa Boost",
         "This page of the Floppa Boost website doesn't exist. Go to the download page, the list of all boosts or the patch notes.",
         main, noindex=True)


# ---------------------------------------------------------------- files around the pages

def write(rel, text):
    p = OUT / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    if not p.exists() or p.read_text(encoding="utf-8") != text:
        p.write_text(text, encoding="utf-8")


def og_image():
    """1200 x 630 share picture, drawn with the site's own fonts and icon"""
    from fontTools.ttLib import TTFont
    from PIL import Image, ImageDraw, ImageFont

    def font(name, size):
        f = TTFont(str(OUT / "fonts" / name))
        f.flavor = None
        b = io.BytesIO()
        f.save(b)
        b.seek(0)
        return ImageFont.truetype(b, size)
    img = Image.new("RGB", (1200, 630), "#1a1d21")
    d = ImageDraw.Draw(img)
    d.rectangle([0, 0, 1200, 8], fill="#3874e6")
    icon = Image.open(OUT / "icon.png").convert("RGBA").resize((96, 96), Image.LANCZOS)
    img.paste(icon, (80, 92), icon)
    big = font("atkinson-hyperlegible-latin-700-normal.woff2", 64)
    d.text((196, 106), "Floppa Boost", font=big, fill="#eceef0")
    head = font("atkinson-hyperlegible-latin-700-normal.woff2", 76)
    d.text((80, 250), "Windows, tuned for", font=head, fill="#eceef0")
    d.text((80, 336), "THE FINALS.", font=head, fill="#eceef0")
    body = font("atkinson-hyperlegible-latin-400-normal.woff2", 34)
    d.text((80, 470), f"{N} switches, each one reversible. Open source (MIT).", font=body, fill="#a3abb4")
    d.text((80, 520), "floppaboost.pages.dev", font=font("atkinson-hyperlegible-latin-700-normal.woff2", 34), fill="#78a8fa")
    buf = io.BytesIO()
    img.save(buf, "PNG")
    p = OUT / "assets" / "og.png"
    if not p.exists() or p.read_bytes() != buf.getvalue():
        p.write_bytes(buf.getvalue())


def sitemap_and_more():
    state_p = ROOT / "tools" / "site_lastmod.json"
    state = json.loads(state_p.read_text()) if state_p.exists() else {}
    urls = []
    for path, doc in PAGES.items():
        if path == "/404/":
            continue
        h = hashlib.sha256(doc.encode()).hexdigest()
        if state.get(path, {}).get("hash") != h:
            state[path] = {"hash": h, "lastmod": TODAY.isoformat()}
        img = f"<image:image><image:loc>{HOST}/assets/og.png</image:loc></image:image>" if path == "/" else ""
        urls.append(f"<url><loc>{HOST}{path}</loc><lastmod>{state[path]['lastmod']}</lastmod>{img}</url>")
    state_p.write_text(json.dumps(state, indent=1, sort_keys=True) + "\n")
    write("sitemap.xml", '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" '
          'xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">\n' + "\n".join(urls) + "\n</urlset>\n")
    write("robots.txt", f"User-agent: *\nAllow: /\nDisallow: /api/\nSitemap: {HOST}/sitemap.xml\n")
    write(f"{INDEXNOW_KEY}.txt", INDEXNOW_KEY)
    write("googlee3e2342532254b80.html", "google-site-verification: googlee3e2342532254b80.html")  # Search Console ownership: never remove
    write(".well-known/security.txt", f"# Security contact for floppaboost.pages.dev (RFC 9116). Please report problems privately first.\n"
          f"Contact: {CONTACT}\nExpires: 2027-11-14T00:00:00.000Z\nPreferred-Languages: en, de\n"
          f"Canonical: {HOST}/.well-known/security.txt\n")
    cats = ", ".join(f'{CAT_TEXT_SHORT[c]} ({sum(b["cat"] == c for b in BOOSTS)})' for c in CAT_ORDER)
    write("llms.txt", f"""# Floppa Boost

> Floppa Boost is a free, open-source (MIT) Windows 11 tweak app by the indie developer KianFloppa, tuned for the game THE FINALS. It has {N} boosts ({N_REC} recommended, {N - N_REC} optional), each a switch that shows whether Windows already had the setting, saves the old value and puts it back when switched off. It only changes Windows settings: it never touches the game, its anti-cheat requirements (Memory Integrity, Secure Boot), graphics drivers, the BIOS or Windows security. Newest version: {VER} ({UPDATED}). It is finished: not in active development anymore, updates only fix crucial bugs. It asks before it updates itself. Not affiliated with Embark Studios.

Boost areas: {cats}.

## Pages
- [Home]({HOST}/): what Floppa Boost does
- [Download]({HOST}/download/): the download, SHA-256, and what to do about virus warnings and the admin prompt
- [Features]({HOST}/features/): all {N} boosts with what each one does and costs
- [Safety]({HOST}/safety/): backups, restore point, what it never touches, whether it's bannable
- [Patch notes]({HOST}/patch-notes/): every version in plain language
- [Live stats]({HOST}/stats/): visitors, downloads and app updates (totals only)
- [Privacy policy]({HOST}/privacy/), [Terms and license]({HOST}/legal/), [Code signing policy]({HOST}/code-signing/), [Contact]({HOST}/contact/)

## Elsewhere
- Source code, changelog and research notes: {GITHUB}
- Official download address: {HOST}/download/ (anything else is not official)
- All KianFloppa sites: https://kianfloppa.pages.dev/
""")
    items = []
    for x in LOG[:30]:
        pub = ""
        if x.get("date"):
            dt = datetime.datetime.combine(datetime.date.fromisoformat(x["date"]), datetime.time(12), zoneinfo.ZoneInfo("Europe/Berlin"))
            pub = dt.strftime("%a, %d %b %Y %H:%M:%S %z")
        vid = "v" + x["version"].replace(".", "-")
        items.append(f"<item><title>Floppa Boost {e(x['version'])}</title><link>{HOST}/patch-notes/#{vid}</link>"
                     f"<guid isPermaLink=\"false\">floppaboost-{e(x['version'])}</guid><pubDate>{pub}</pubDate><description>{e(x['notes'])}</description></item>")
    write("feed.xml", f"""<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0"><channel><title>Floppa Boost patch notes</title><link>{HOST}/patch-notes/</link>
<description>Every Floppa Boost version in plain language.</description><language>en</language>
{"".join(items)}
</channel></rss>
""")


def main():
    (OUT / "assets").mkdir(exist_ok=True)
    for f in sorted(SRC.iterdir()):  # site.css and the scripts
        target = OUT / "assets" / f.name
        data = f.read_bytes()
        if not target.exists() or target.read_bytes() != data:
            target.write_bytes(data)
    og_image()
    for build in (home, download, features, safety, patch_notes, stats, privacy, legal, code_signing, contact, not_found):
        build()
    for path, doc in PAGES.items():
        write("404.html" if path == "/404/" else ("index.html" if path == "/" else path.strip("/") + "/index.html"), doc)
    sitemap_and_more()
    print(f"site built: {len(PAGES)} pages, {N} boosts, version {VER}")


if __name__ == "__main__":
    main()
