#!/usr/bin/env python3
"""Builds the website. public/ is what goes online; preview.html is the same page in one file."""
import base64, json, mimetypes, os, re, shutil, sys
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
print(sum(os.path.getsize(f"{here}/public/{f}") for f in os.listdir(f"{here}/public")) // 1024, "KB online,", os.path.getsize(f"{here}/preview.html") // 1024, "KB preview")
