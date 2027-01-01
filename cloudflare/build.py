#!/usr/bin/env python3
"""Puts the maps and agents from ../src into the Worker, so it can be pasted into Cloudflare as one file."""
import json, os
here = os.path.dirname(os.path.abspath(__file__)); src = lambda n: open(f"{here}/../src/{n}", encoding="utf-8").read().splitlines()
maps = []
for l in src("maps.txt"):
    p = l.split("|")
    if p[0] == "M": maps.append({"name": p[1], "nodes": [], "edges": []})
    elif p[0] == "N": maps[-1]["nodes"].append(p[1])
for l, m in ((l, None) for l in src("maps.txt")):
    p = l.split("|")
    if p[0] == "M": cur = next(m for m in maps if m["name"] == p[1])
    elif p[0] == "E": cur["edges"].append([cur["nodes"].index(p[1]), cur["nodes"].index(p[2])])
kits = []
for l in src("abilities.txt"):
    p = l.split("|")
    if l.startswith("#"): continue
    if len(p) == 2: kits.append([p[0], []])
    else: kits[-1][1].append(0 if p[3][0] in "cp" else 1)  # 1 = has a direction, so it needs two points
data = {"maps": maps, "agents": [l.split("|")[0] for l in src("agents.txt")], "kits": kits, "builtin": open(f"{here}/builtin.txt").read().split()}
out = open(f"{here}/worker.src.js", encoding="utf-8").read().replace("/*DATA*/null", json.dumps(data, separators=(",", ":"), ensure_ascii=False), 1)
open(f"{here}/worker.js", "w", encoding="utf-8", newline="\n").write(out); print(len(out.encode()), "bytes")
