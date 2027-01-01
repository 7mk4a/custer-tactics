#!/usr/bin/env python3
"""Builds the website. public/ is what goes online; preview.html is the same page in one file."""
import base64, hashlib, json, mimetypes, os, re, shutil, sys
here = os.path.dirname(os.path.abspath(__file__)); src = f"{here}/src"
LINKS = {"DISCORD": "https://discord.gg/UpwKRKTtd2", "REPO": "https://github.com/7mk4a/custer-tactics", "DOWNLOAD": "https://github.com/7mk4a/custer-tactics/releases/latest/download/CusterTactics.exe", "PRIVACY": open(f"{here}/../data/server.txt").read().strip() + "/privacy"}
TIP = ""  # the Ko-fi address. While it's empty the tip section isn't on the live page.
maps = {}
for l in open(f"{src}/plans.txt", encoding="utf-8"):
    p = l.rstrip("\n")[1:].split("|"); m = maps.setdefault(p[0], {"r": int(p[1] == "true"), "t": p[5].split(","), "p": [[], []]}); m["p"][p[2] == "true"].append([p[3], p[4], p[6:11]])
POSES = [["{{shades.webp}}", "Custer lowering his sunglasses"], ["{{plot.webp}}", "Custer rubbing his hands, planning something"], ["{{cheese.webp}}", "Custer eating cheese"], ["{{point.webp}}", "Custer grinning, pointing at you"], ["{{flower.webp}}", "Custer holding a red flower"]]
def page(one, name="index"):
    h = open(f"{src}/{name}.html", encoding="utf-8").read(); tip = TIP or ("#" if one else "")
    h = re.sub(r"<!--TIP-->.*?<!--/TIP-->", "", h, flags=re.S) if not tip else h.replace("<!--TIP-->", "").replace("<!--/TIP-->", "")
    h = h.replace("{{PLANS}}", json.dumps(maps, ensure_ascii=False, separators=(",", ":"))).replace("{{POSES}}", json.dumps(POSES)).replace("{{TIP}}", tip)
    h = h.replace("{{DEMO}}", "https://custertactics.pages.dev/demo" if one else "/demo")
    for k, v in LINKS.items(): h = h.replace("{{" + k + "}}", v)
    used = set(re.findall(r"\{\{([a-z]+\.[a-z0-9]+)\}\}", h))
    for f in used: h = h.replace("{{" + f + "}}", f"data:{'font/woff2' if f.endswith('woff2') else mimetypes.guess_type(f)[0] or 'image/webp'};base64," + base64.b64encode(open(f"{src}/{f}", "rb").read()).decode() if one else f)
    assert "{{" not in h; return h, used
shutil.rmtree(f"{here}/public", ignore_errors=True); os.makedirs(f"{here}/public"); h, used = page(False); d, more = page(False, "demo")
used.add("riot.txt")  # Riot checks that the site is ours with this file
for f in used | more: shutil.copy(f"{src}/{f}", f"{here}/public/{f}")
open(f"{here}/public/index.html", "w", encoding="utf-8").write(h); open(f"{here}/public/demo.html", "w", encoding="utf-8").write(d); open(f"{here}/preview.html", "w", encoding="utf-8").write(page(True)[0])
# What the browser may do on the site: only our own script, pictures and video run, and nobody can put the site in a frame.
hashes = " ".join(sorted({"'sha256-" + base64.b64encode(hashlib.sha256(x.encode()).digest()).decode() + "'" for p in (h, d) for x in re.findall(r"<script>(.*?)</script>", p, flags=re.S)})) or "'none'"
open(f"{here}/public/_headers", "w", newline="\n").write(f"""/*
  Content-Security-Policy: default-src 'none'; script-src {hashes}; style-src 'self' 'unsafe-inline'; img-src 'self' data:; media-src 'self'; font-src 'self'; connect-src 'none'; form-action 'none'; base-uri 'none'; frame-ancestors 'none'
  X-Frame-Options: DENY
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=()
  Cross-Origin-Opener-Policy: same-origin
""")
print(sum(os.path.getsize(f"{here}/public/{f}") for f in os.listdir(f"{here}/public")) // 1024, "KB online,", os.path.getsize(f"{here}/preview.html") // 1024, "KB preview")
