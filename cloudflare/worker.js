// Community server for Custer Tactics, as one Cloudflare Worker with a D1 database bound as DB.
// worker.js is made from this file by build.py, which adds the maps. The tables are made on the first visit.
// Optional settings: ADMIN_KEY (a secret, opens /admin) and BLOCKED_WORDS (separated by commas).
// Sign-in: DISCORD_ID and DISCORD_SECRET, GITHUB_ID and GITHUB_SECRET. With either pair set, people have to sign in
// to publish, share results or report. Without them the server works as before, without sign-in.
const DATA = {"maps":[{"name":"Abyss","nodes":["Def","Atk","A Bridge","A Link","A Lobby","A Main","A Site","A Tower","Mid Bend","B Link","B Lobby","B Main","B Nest","Mid Bottom","B Site","Mid Catwalk","B Danger","Mid Library","A Secret","A Security","Mid Top","B Tower","A Vent"],"edges":[[2,5],[2,6],[3,18],[3,6],[3,7],[3,20],[4,5],[4,1],[5,6],[18,0],[19,6],[19,0],[6,7],[7,22],[22,15],[1,10],[1,13],[16,12],[16,14],[9,14],[9,21],[9,17],[9,20],[10,11],[10,8],[11,12],[11,14],[14,21],[21,0],[0,20],[8,13],[13,15],[13,17],[17,20]]},{"name":"Ascent","nodes":["A Tree","A Lobby","A Main","A Window","A Site","Atk","B Lobby","B Main","B Boat House","Mid Bottom","B Site","Mid Catwalk","Mid Cubby","Def","A Garden","Mid Market","Mid Courtyard","Mid Link","Mid Pizza","A Rafters","Mid Top","A Wine"],"edges":[[14,0],[14,3],[14,13],[14,18],[1,2],[1,5],[1,20],[2,4],[2,21],[19,4],[19,3],[19,13],[4,0],[4,21],[0,12],[5,6],[5,20],[8,10],[6,7],[6,17],[7,10],[7,17],[10,13],[10,15],[13,15],[13,18],[9,16],[9,15],[9,18],[11,16],[11,12],[11,20],[16,17],[16,20]]},{"name":"Bind","nodes":["A Link","A Lobby","A Short","A Site","Atk","B Hall","B Link","B Fountain","B Long","B Short","B Site","B Window","A Bath","Cave","Def","B Elbow","B Garden","A Lamps","A Tower"],"edges":[[12,1],[12,3],[17,2],[17,3],[17,14],[0,2],[0,6],[0,13],[1,2],[1,13],[2,3],[3,18],[18,14],[4,7],[4,13],[15,5],[15,10],[7,6],[7,8],[16,8],[16,10],[16,11],[5,10],[5,14],[6,9],[9,11],[10,11]]},{"name":"Breeze","nodes":["A Bridge","Atk","Def","Arches","Mid Hall","Mid Wood Doors","Mid Pillar","Mid Top","Mid Nest","Mid Cannon","Mid Bottom","B Window","B Main","B Elbow","B Site","B Tunnel","B Back","B Wall","A Ramp","A Lobby","A Shop","A Site","A Pyramids"],"edges":[[0,22],[0,18],[0,2],[19,20],[19,1],[22,20],[22,21],[22,5],[18,5],[20,21],[20,4],[3,17],[3,2],[3,8],[1,11],[1,10],[16,14],[16,17],[13,14],[13,9],[13,6],[12,14],[12,11],[14,15],[15,17],[15,7],[11,9],[2,8],[10,9],[10,6],[4,6],[4,5],[8,7],[6,7]]},{"name":"Corrode","nodes":["A Crane","A Elbow","A Link","A Lobby","A Main","A Pocket","A Site","Atk","A Yard","B Arch","B Elbow","B Link","B Lobby","B Main","B Site","B Tower","Def","Mid Bottom","Mid Stairs","Mid Window","Mid Top"],"edges":[[0,6],[0,16],[1,5],[1,6],[2,6],[2,8],[2,20],[3,4],[3,7],[3,17],[4,5],[4,8],[6,8],[7,12],[7,17],[9,10],[9,15],[9,16],[10,14],[11,14],[11,20],[12,13],[12,17],[13,14],[14,15],[16,19],[17,18],[18,20],[20,19]]},{"name":"Fracture","nodes":["Bridge","Atk","Def","B Bench","B Arcade","B Tower","B Site","B Generator","B Link","B Canteen","B Main","B Tree","B Tunnel","A Link","A Hall","A Door","A Rope","A Main","A Site","A Drop","A Dish","A Gate"],"edges":[[20,19],[20,21],[15,14],[15,17],[15,16],[19,13],[19,18],[21,0],[14,17],[14,1],[13,16],[13,18],[13,2],[17,18],[16,18],[1,11],[4,3],[4,7],[4,8],[4,5],[3,0],[9,8],[9,12],[7,8],[7,6],[7,12],[8,2],[10,6],[10,11],[6,5],[11,12]]},{"name":"Haven","nodes":["A Garden","A Link","A Lobby","A Long","A Sewer","A Site","Atk","B Back","B Site","C Link","C Lobby","C Long","C Garage","C Window","C Site","C Cubby","Def","Mid Doors","Mid Courtyard","Mid Window","A Tower"],"edges":[[0,2],[0,6],[0,19],[1,5],[1,7],[1,16],[2,3],[2,4],[3,5],[4,5],[5,20],[20,16],[6,10],[6,19],[7,8],[7,9],[7,16],[8,18],[15,10],[15,14],[12,13],[12,17],[9,14],[9,13],[9,16],[10,11],[10,17],[11,14],[14,13],[18,17],[18,19]]},{"name":"Icebox","nodes":["B Garage","B Yellow","B Back","B Cubby","B Green","B Hall","B Hut","B Kitchen","B Orange","B Site","B Snowman","B Snow Pile","B Tube","B Fence","A Belt","A Nest","A Pipes","A Rafters","A Screen","A Site","Atk","Def","Mid Blue","Mid Boiler","Mid Pallet"],"edges":[[14,15],[14,16],[14,20],[15,16],[15,19],[16,19],[16,24],[17,18],[17,19],[17,21],[18,19],[18,23],[18,24],[20,0],[20,22],[2,13],[2,6],[2,10],[3,4],[3,1],[13,5],[0,4],[4,8],[5,8],[5,9],[6,7],[6,21],[7,11],[7,12],[7,23],[8,11],[8,12],[9,10],[9,1],[12,22],[21,23],[22,23],[22,24]]},{"name":"Lotus","nodes":["A Top","A Drop","A Site","A Tree","A Door","A Main","A Rubble","A Root","A Lobby","C Lobby","B Pillars","B Main","C Door","B Site","A Link","B Upper","C Waterfall","C Link","A Stairs","C Mound","C Main","C Bend","C Site","C Hall","C Gravel","Def","Atk"],"edges":[[4,6],[4,3],[1,2],[1,0],[14,5],[14,13],[8,7],[8,6],[8,26],[5,7],[5,2],[7,6],[2,18],[2,0],[2,3],[18,15],[18,25],[0,25],[26,10],[26,9],[11,10],[11,13],[11,12],[13,15],[13,17],[15,25],[21,20],[21,22],[12,19],[24,23],[24,17],[24,25],[23,22],[17,16],[17,25],[9,19],[20,19],[20,22],[22,16]]},{"name":"Pearl","nodes":["Atk","Water","Def","Records","B Hall","B Tunnel","B Tower","B Link","B Club","B Ramp","B Main","B Site","B Screen","A Flowers","A Secret","A Dugout","A Site","A Main","A Restaurant","A Art","Mid Doors","Mid Connector","Mid Top","Mid Plaza"],"edges":[[19,17],[19,18],[19,21],[15,14],[15,16],[13,14],[13,2],[13,1],[17,16],[18,0],[18,22],[14,16],[0,8],[0,22],[8,9],[8,23],[4,12],[4,6],[7,11],[7,23],[10,9],[10,12],[10,11],[12,11],[11,6],[6,5],[5,3],[2,3],[2,1],[21,20],[21,1],[20,23],[20,22],[23,22],[3,1]]},{"name":"Split","nodes":["A Back","A Lobby","A Main","A Rafters","A Ramps","A Screens","A Sewer","A Site","A Tower","Atk","B Alley","B Back","B Link","B Garage","B Rafters","B Site","B Stairs","B Tower","B Lobby","Def","Mid Bottom","Mid Mail","Mid Top","Mid Vent"],"edges":[[0,5],[0,7],[1,2],[1,6],[1,9],[2,4],[2,7],[3,7],[3,8],[4,6],[4,8],[4,23],[5,8],[5,19],[6,20],[8,19],[9,18],[9,20],[10,11],[10,14],[10,19],[11,15],[13,18],[13,15],[12,18],[12,20],[14,15],[14,17],[16,17],[16,19],[17,21],[20,22],[21,22],[22,23]]},{"name":"Summit","nodes":["Mid Bottom","Mid Top","A Lobby","A Main","A Garden","A Site","A Art","A Cave","A Hall","A Link","B Lobby","Def","Mid Window","B Gym","B Trophy","B Tower","B Drop","B Site","B Link","Mid Fountain","Mid Bend","Mid Tiles","B Main","Atk"],"edges":[[6,7],[6,4],[6,8],[6,5],[7,5],[4,9],[4,3],[4,5],[8,9],[8,11],[9,20],[2,3],[2,1],[3,5],[3,20],[23,10],[23,21],[23,1],[16,17],[16,15],[13,15],[13,14],[13,11],[18,17],[18,14],[18,0],[10,22],[10,21],[22,17],[17,15],[17,14],[11,12],[20,19],[0,19],[0,12],[19,21],[19,1]]},{"name":"Sunset","nodes":["B Boba","Mid Tiles","B Market","B Site","B Main","B Lobby","Mid Bottom","Mid Courtyard","A Lobby","A Main","A Link","A Site","A Elbow","A Alley","Def","Mid Top","Atk"],"edges":[[13,10],[13,11],[13,14],[12,9],[12,11],[10,11],[10,15],[8,9],[8,16],[8,1],[9,11],[16,5],[16,6],[0,2],[0,3],[0,14],[5,4],[5,6],[4,3],[2,3],[2,7],[14,15],[6,7],[6,1],[7,1],[7,15]]}],"agents":["Hush","Iso","Jett","Neon","Phoenix","Raze","Reyna","Waylay","Yoru","Breach","Fade","Gekko","KAY/O","Skye","Sova","Tejo","Astra","Brimstone","Clove","Harbor","Miks","Omen","Viper","Chamber","Cypher","Deadlock","Killjoy","Sage","Veto","Vyse"],"kits":[["Astra",[0,0,0,1]],["Breach",[1,0,1,1]],["Brimstone",[0,0,0,0]],["Chamber",[0,0,0,0]],["Clove",[0,0,0,0]],["Cypher",[1,0,0,0]],["Deadlock",[1,1,0,1]],["Fade",[1,0,0,1]],["Gekko",[0,1,0,0]],["Harbor",[0,1,0,1]],["Hush",[1,0,0,0]],["Iso",[1,1,0,1]],["Jett",[0,0,1,0]],["KAY/O",[0,0,0,0]],["Killjoy",[0,0,1,0]],["Miks",[0,0,0,1]],["Neon",[1,0,1,0]],["Omen",[1,1,0,0]],["Phoenix",[1,0,0,0]],["Raze",[1,0,0,0]],["Reyna",[0,0,0,0]],["Sage",[1,0,0,0]],["Skye",[0,0,0,0]],["Sova",[0,0,0,1]],["Tejo",[0,0,0,1]],["Veto",[0,0,0,0]],["Viper",[0,0,1,0]],["Vyse",[0,1,0,0]],["Waylay",[0,1,0,1]],["Yoru",[1,0,0,0]]],"builtin":["f3b6beb8","fb7e7974","ee4d539e","feb1a3b8","26c7e54f","55d877a2","03686363","f4c71490","5d0eaa70","3a7b8f8b","5889af50","9847ccb6","4df7faed","fec3f715","d7ede43b","d4f0bd91","b404f461","af34ad39","5f1bae8a","2cd118f1","3ddfe745","9540ebca","9e9602fe","62b7b6fc","70e5d7e5","1fd67ad8","9fb85413","6b732dc2","67314227","5299ba6f","aa77cfe7","7d51b832","dbab1c86","8b48aaea","e1b4f69c","d8413604","a9a0b2b9","f8d7b6e1","1f3e5305","262a11ce","d0a81ab8","ef780b13","74fce651","4a61b144","a7828463","1d4e9542","cabe15e8","1a6938a3","f3c40cef","78d6a123","0583fa3f","5874f4ce","12b6b4ed","bba041c6","36ea2d7b","96c44d00","b1f6ba6d","af2fb4b3","21e95146","4d28d6ec","c2765abd","998cd452","8fd97370","fa501aa8","f2f67510","b9825456","b82eb9f3","b68e9c6b","2be20be7","2c1d753f","e913771e","938f8010","4a7397e9","aa56c114","28892b44","19601a30","5c6ce02e","0abf74cf","6502eac7","419078d0","68f997e4","a32f7bd9","683a9c84","4dfb073a","b774d90f","2b7f3ca0","e3d4fdf1","850f6314","5c849a2e","3c56eeca","706dd5c2","6d6ea605","7f7dfcc6","caa181af","2a147e1d","3d7c9181","7b339fb7","385215e3","05c0301d","1b4df751","874ea3b5","3d2daa7f","9915beab","f8246b16","eab61c7a","0e9916d6","20fb39bc","10811fca","17ef974e","fbb32620","f7ea76c6"]};

// ---- the tactic format, exactly as the app reads and writes it (src/logic.rs) ----
const SPACE = "[\\t-\\r \\u00a0\\u1680\\u2000-\\u200a\\u2028\\u2029\\u202f\\u205f\\u3000]+";
const ENDS = new RegExp("^" + SPACE + "|" + SPACE + "$", "g"), END = new RegExp(SPACE + "$");
const clean = (s, max) => Array.from(s).filter(c => c !== "|" && !/[\u0000-\u001f\u007f-\u009f]/.test(c)).slice(0, max).join("").replace(ENDS, "");
const int = s => { if (!/^[+-]?\d{1,12}$/.test(s)) return null; const n = Number(s); return n >= -2147483648 && n <= 2147483647 ? n : null; };
const count = s => /^\+?\d{1,15}$/.test(s) ? Number(s) : null;
const spot = n => Math.min(1200, Math.max(-200, n)) + 0;
const points = (s, most) => { const o = []; for (const q of s.split(";").slice(0, most)) { const i = q.indexOf(","); if (i < 0) return null; const x = int(q.slice(0, i)), y = int(q.slice(i + 1)); if (x === null || y === null) return null; o.push([spot(x), spot(y)]); } return o; };
const MAPS = new Map(DATA.maps.map(m => [m.name, { ...m, at: new Map(m.nodes.map((n, i) => [n, i])), ways: new Map() }]));
const KIT = new Map(DATA.kits), AGENTS = new Set(DATA.agents), KINDS = "ZCLISMFRTWEPXD", ROLES = "EICSX", STEPS = 10;
function path(m, a, b) {
  const k = a * 1000 + b; let r = m.ways.get(k); if (r) return r;
  const prev = new Array(m.nodes.length).fill(-1), q = [a]; prev[a] = a;
  for (let i = 0; i < q.length && q[i] !== b; i++) for (const [p, s] of m.edges) { const y = p === q[i] ? s : s === q[i] ? p : -1; if (y >= 0 && prev[y] < 0) { prev[y] = q[i]; q.push(y); } }
  if (prev[b] < 0) r = [a, b]; else { r = [b]; for (let x = b; x !== a;) { x = prev[x]; r.push(x); } r.reverse(); }
  m.ways.set(k, r); return r;
}
export function parse(src) {
  const all = []; let t = null;
  for (const line of src.split("\n")) {
    const p = line.replace(END, "").split("|");
    if (p[0] === "T") {
      t = null; if (p.length !== 6) continue; const m = MAPS.get(p[1]);
      if (!m || !["A", "D"].includes(p[2]) || !["A", "B", "C", "Mid"].includes(p[3]) || !clean(p[4], 40)) continue;
      t = { m, side: p[2], site: p[3], name: clean(p[4], 40), idea: clean(p[5], 90), slots: [], steps: [], items: [], tag: 0, author: "" }; all.push(t);
    } else if (!t || p[0] === "V") continue;
    else if (p[0] === "Q" && p.length === 3) { t.tag = Math.min(count(p[1]) ?? 0, 4); t.author = clean(p[2], 20); }
    else if (p[0] === "A" && p.length === 6) t.slots.forEach((s, i) => { s.agent = AGENTS.has(p[i + 1]) ? p[i + 1] : null; });
    else if (p[0] === "F" && p.length === 3) { const q = points(p[2], STEPS), i = count(p[1]); if (q && i !== null && t.slots[i]) t.slots[i].spots = q; }
    else if (p[0] === "P" && p.length === 2) { if (t.steps.length < STEPS) t.steps.push(clean(p[1], 80)); }
    else if (p[0] === "O" && p.length === 6) {
      const kind = Array.from(p[2])[0] ?? "?", pts = points(p[4], 200), step = count(p[1]), who = count(p[3]);
      if (!pts || step === null || who === null || t.items.length >= 200 || step >= STEPS || who >= 6 || !KINDS.includes(kind) || ("WDCL".includes(kind) && pts.length < 2)) continue;
      const text = clean(p[5], 40);
      if (kind === "Z") { const i = text.lastIndexOf(":"), kit = i < 0 ? null : KIT.get(text.slice(0, i)), n = i < 0 ? null : count(text.slice(i + 1)); if (!kit || n === null || kit[n] === undefined || (kit[n] && pts.length < 2)) continue; }
      t.items.push({ step, kind, keep: p[2].includes("+") ? "+" : p[2].includes("-") ? "-" : "", foe: kind !== "E" && p[2].includes("e") ? "e" : "", who, pts, text });
    } else if (p.length === 3) {
      const role = Array.from(p[0])[0] ?? "?"; if (t.slots.length === 5 || !ROLES.includes(role)) continue;
      const start = t.m.at.get(t.side === "A" ? "Atk" : "Def"); if (start === undefined) continue;
      const route = [start], ends = [], many = p[1].includes("/"); let good = true;
      for (const leg of p[1].split("/").slice(0, STEPS)) {
        for (const n of leg.split(">").slice(0, 12)) { if (!n) continue; const k = t.m.at.get(n), a = route[route.length - 1]; if (k === undefined) good = false; else if (a !== k) route.push(...path(t.m, a, k).slice(1)); }
        if (many) ends.push(route.length - 1);
      }
      if (good && route.length <= 60) t.slots.push({ role, route, ends, text: clean(p[2], 90), spots: [], agent: null });
    }
  }
  return all.filter(t => t.slots.length === 5);
}
function legs(m, s) {
  const leg = r => { const keep = []; let from = 0; for (let i = 1; i < r.length; i++) { const last = i + 1 === r.length; if (last || path(m, r[from], r[i + 1]).join() !== r.slice(from, i + 2).join()) { keep.push(m.nodes[r[i]]); from = i; } } return keep.join(">"); };
  if (!s.ends.length) return leg(s.route) || m.nodes[s.route[0]];
  const out = []; let a = 0; for (const e of s.ends) { out.push(leg(s.route.slice(a, e + 1))); a = e; } if (out.length === 1) out.push(""); return out.join("/");
}
function body(t) {
  const list = v => v.map(p => p.join(",")).join(";"); let s = `T|${t.m.name}|${t.side}|${t.site}|${t.name}|${t.idea}\n`;
  for (const x of t.slots) s += `${x.role}|${legs(t.m, x)}|${x.text}\n`;
  t.slots.forEach((x, i) => { if (x.spots.length) s += `F|${i}|${list(x.spots)}\n`; });
  for (const p of t.steps) s += `P|${p}\n`;
  for (const o of t.items) s += `O|${o.step}|${o.kind}${o.keep}${o.foe}|${o.who}|${list(o.pts)}|${o.text}\n`;
  return s;
}
export function write(t) { let s = body(t); if (t.slots.some(x => x.agent)) s += "A" + t.slots.map(x => "|" + (x.agent ?? "-")).join("") + "\n"; if (t.tag || t.author) s += `Q|${t.tag}|${t.author}\n`; return s; }
/** What a tactic needs before others see it, word for word the same rules as check() in src/logic.rs. */
const PAIRS = "3ffffff.11e4913.31e6f95.3767959.3ffffff.1e4931.11e7dd1.15e7911.3bffdff.104111.11e6911.13cfdff.114f917.33f7fff.3feffff.11ec9b1.100000.37efdff.35ffdf7.35efdb5.3aeffff.124111.1166191.88115.5efd1f.3587919".split(".").map(x => parseInt(x, 16));
const words = s => s.split(/[^\p{Alphabetic}]+/u).filter(w => w).map(w => w.toLowerCase());
const plain = s => words(s).filter(w => w.length > 3 && /^[a-z]+$/.test(w));
function mash(w) { const n = w.length; if (/(.)\1\1/.test(w) || !/[aeiouy]/.test(w) || new Set(w).size < 3) return true; let odd = 0; for (let i = 1; i < n; i++) if (!(PAIRS[w.charCodeAt(i - 1) - 97] >>> (w.charCodeAt(i) - 97) & 1)) odd++; return odd * 4 >= n && (odd > 1 || n < 7); }
/** Whether a tactic also has to look like a real plan, and not repeat one. Off for now, like PICKY in src/logic.rs. */
const PICKY = false;
export function check(t) {
  const texts = [t.name, ...t.slots.map(s => s.text), ...t.steps, ...t.items.filter(i => i.kind === "X").map(i => i.text)];
  if (PICKY && Array.from(t.name).filter(c => /\p{Alphabetic}/u.test(c)).length < 3) return "Give it a real name.";
  if (PICKY && t.slots.filter(s => s.route.length > 1 || s.spots.length).length < 3) return "At least three players need to go somewhere.";
  const own = new Set(t.slots.map(s => words(s.text)).filter(w => w.length > 1 && !(w.length < 6 && w[0] === "stay" && w[1] === "near")).map(w => w.join(" ")));
  if (PICKY && own.size < 3) return "Send three players to different places, or write them a job.";
  if (texts.some(s => ["://", "www.", ".com", "discord.gg"].some(x => s.toLowerCase().includes(x)))) return "Links aren't allowed.";
  const all = texts.flatMap(plain), bad = all.filter(mash).length, name = plain(t.name);
  if (PICKY && (bad > 1 && bad * 4 >= all.length || name.length && name.every(mash))) return "Some of the text looks like random letters.";
  if (new TextEncoder().encode(body(t)).length > 16000) return "It's too big to publish. Erase some drawings.";
  return "";
}
/** Two tactics with the same map, side and five jobs are the same plan, whatever they're called. */
export const twin = t => fnv(`${t.m.name}|${t.side}|${t.slots.map(s => words(s.text).join("")).join("|")}`);
const BUILTIN = new Set(DATA.builtin);
/** The same number the app gives a plan: 64-bit FNV-1a, in four 16-bit pieces. */
export const id = t => fnv(body(t));
function fnv(text) {
  let a = 0x2325, b = 0x8422, c = 0x9ce4, d = 0xcbf2; // low to high
  for (const x of new TextEncoder().encode(text)) { a ^= x; const p = a * 0x1b3, q = b * 0x1b3 + (p >>> 16), r = c * 0x1b3 + ((a << 8) >>> 0) + Math.floor(q / 65536), s = d * 0x1b3 + ((b << 8) >>> 0) + Math.floor(r / 65536); a = p & 65535; b = q & 65535; c = r % 65536; d = s % 65536; }
  return [d, c, b, a].map(x => x.toString(16).padStart(4, "0")).join("");
}
export function ratings(src) {
  let m = null; for (const l of src.split("\n")) { const p = l.replace(END, "").split("|");
    if (p[0] === "W" && p.length === 2) { if (/^\+?[0-9a-f]{1,8}$/i.test(p[1])) m = new Map(); }
    else if (p[0] === "V" && p.length === 4 && m && /^[0-9a-f]{1,16}$/i.test(p[1])) { let u = count(p[2]), d = count(p[3]); if (u === null || d === null || u > 4294967295 || d > 4294967295) continue; u = Math.min(u, 500); d = Math.min(d, 500); const n = u + d; if (n > 40) { u = Math.floor(u * 40 / n); d = 40 - u; } m.set(p[1].toLowerCase().padStart(16, "0"), [u, d]); } }
  return m;
}

// ---- the server ----
const say = (code, s, type = "text/plain") => new Response(s, { status: code, headers: { "Content-Type": type + "; charset=utf-8", "X-Content-Type-Options": "nosniff", "Cache-Control": "no-store", "Referrer-Policy": "no-referrer" } });
const sha = async s => [...new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(s)))].map(x => x.toString(16).padStart(2, "0")).join("");
const TABLES = ["CREATE TABLE IF NOT EXISTS tactics (n INTEGER PRIMARY KEY AUTOINCREMENT, id TEXT UNIQUE NOT NULL, owner TEXT NOT NULL, text TEXT NOT NULL, hidden INTEGER NOT NULL DEFAULT 0)", "CREATE INDEX IF NOT EXISTS by_owner ON tactics (owner)", "CREATE TABLE IF NOT EXISTS reports (id TEXT, owner TEXT, PRIMARY KEY (id, owner)) WITHOUT ROWID", "CREATE TABLE IF NOT EXISTS votes (owner TEXT, tactic TEXT, up INTEGER, down INTEGER, PRIMARY KEY (owner, tactic)) WITHOUT ROWID", "CREATE TABLE IF NOT EXISTS totals (tactic TEXT PRIMARY KEY, up INTEGER, down INTEGER) WITHOUT ROWID", "CREATE TABLE IF NOT EXISTS page (k INTEGER PRIMARY KEY, body TEXT, at INTEGER, stale INTEGER)", "CREATE TABLE IF NOT EXISTS twins (twin TEXT PRIMARY KEY, id TEXT) WITHOUT ROWID", "CREATE INDEX IF NOT EXISTS twin_id ON twins (id)", "CREATE TABLE IF NOT EXISTS accounts (owner TEXT PRIMARY KEY, via TEXT, name TEXT, day INTEGER DEFAULT 0, made INTEGER DEFAULT 0, sent INTEGER DEFAULT 0, banned INTEGER DEFAULT 0) WITHOUT ROWID", "CREATE TABLE IF NOT EXISTS keys (key TEXT PRIMARY KEY, owner TEXT) WITHOUT ROWID", "CREATE INDEX IF NOT EXISTS key_owner ON keys (owner)", "CREATE TABLE IF NOT EXISTS marks (tactic TEXT, owner TEXT, n INTEGER, PRIMARY KEY (tactic, owner)) WITHOUT ROWID", "CREATE INDEX IF NOT EXISTS mark_owner ON marks (owner)", "CREATE TABLE IF NOT EXISTS marked (owner TEXT PRIMARY KEY, day INTEGER, n INTEGER) WITHOUT ROWID"];
let ready = false, seen = { body: "", at: 0 }; const hits = new Map();
/** Reads what was sent, and stops as soon as it's over the limit, whatever its length header says. */
async function read(req, max) { if (!req.body) return ""; const r = req.body.getReader(), b = []; let n = 0; for (;;) { const { done, value } = await r.read(); if (done) break; n += value.length; if (n > max) { await r.cancel(); return null; } b.push(value); } return new TextDecoder().decode(await new Blob(b).arrayBuffer()); }
/** A rough limit per address. It's only kept in memory. */
function tooMany(ip, now, cost) { if (hits.size > 5000) hits.clear(); const h = hits.get(ip); if (!h || now - h[0] >= 60000) { hits.set(ip, [now, cost]); return false; } h[1] += cost; return h[1] > 60; }
const stale = (db, k) => db.prepare("UPDATE page SET stale = MAX(stale, ?) WHERE k = 1").bind(k);
/** Everything public, as one text. It's kept ready so a visit costs one row: new tactics show at once, ratings within five minutes. */
async function page(db, now) {
  if (seen.body && now - seen.at < 15000) return seen.body;
  const p = await db.prepare("SELECT body, at, stale FROM page WHERE k = 1").first(); let text = p?.body;
  if (!p || p.stale === 2 || (p.stale === 1 && now - p.at > 300000)) {
    const [v, t, k] = await db.batch([db.prepare("SELECT tactic, up, down FROM totals WHERE up + down > 0 ORDER BY tactic LIMIT 5000"), db.prepare("SELECT text FROM tactics WHERE hidden = 0 ORDER BY n DESC LIMIT 1000"), db.prepare("SELECT tactic, SUM(n) AS s, COUNT(*) AS c FROM marks GROUP BY tactic LIMIT 5000")]);
    text = `W|ffffffff\nN|${now.toString(36)}\n` + v.results.map(r => `V|${r.tactic}|${r.up}|${r.down}\n`).join("") + k.results.map(stars).join("") + "---\n"; let size = text.length;
    for (const r of t.results) { size += new TextEncoder().encode(r.text).length; if (size > 1800000) break; text += r.text; }
    await db.prepare("INSERT OR REPLACE INTO page (k, body, at, stale) VALUES (1, ?, ?, 0)").bind(text, now).run();
  }
  seen = { body: text, at: now }; return text;
}
const stars = r => `M|${r.tactic}|${r.s}|${r.c}\n`;
/** One to five stars per person and tactic, 0 takes them back. Answers with the new totals, or nothing when it's too much for a day. */
async function mark(db, me, text, day) {
  const m = new Map(); for (const l of text.split("\n").slice(0, 501)) { const p = l.trim().split("|"); if (p.length === 3 && p[0] === "M" && /^[0-9a-f]{1,16}$/i.test(p[1]) && /^[0-5]$/.test(p[2])) m.set(p[1].toLowerCase().padStart(16, "0"), Number(p[2])); } if (!m.size) return "";
  const ids = JSON.stringify([...m.keys()]), [own, had, used] = await db.batch([db.prepare("SELECT id FROM tactics WHERE owner = ?1 AND id IN (SELECT value FROM json_each(?2))").bind(me, ids), db.prepare("SELECT tactic, n FROM marks WHERE owner = ?").bind(me), db.prepare("SELECT day, n FROM marked WHERE owner = ?").bind(me)]);
  for (const r of own.results) m.delete(r.id); const old = new Map(had.results.map(r => [r.tactic, r.n])), set = [], gone = []; for (const [k, n] of m) { if (n && old.get(k) !== n) set.push([k, n]); else if (!n && old.has(k)) gone.push(k); }
  const many = set.length + gone.length, u = used.results[0], today = u?.day === day ? u.n : 0; if (today + many > 600 || old.size + set.length > 2000) return null;
  if (many) await db.batch([db.prepare("INSERT OR REPLACE INTO marks (tactic, owner, n) SELECT value ->> 0, ?1, value ->> 1 FROM json_each(?2)").bind(me, JSON.stringify(set)), db.prepare("DELETE FROM marks WHERE owner = ?1 AND tactic IN (SELECT value FROM json_each(?2))").bind(me, JSON.stringify(gone)), db.prepare("INSERT OR REPLACE INTO marked (owner, day, n) VALUES (?, ?, ?)").bind(me, day, today + many), stale(db, 2)]);
  const now = new Map((await db.prepare("SELECT tactic, SUM(n) AS s, COUNT(*) AS c FROM marks WHERE tactic IN (SELECT value FROM json_each(?)) GROUP BY tactic").bind(ids).all()).results.map(r => [r.tactic, r])); return [...m.keys()].map(k => stars(now.get(k) ?? { tactic: k, s: 0, c: 0 })).join("") || "\n";
}
async function rate(db, me, m) {
  const old = new Map((await db.prepare("SELECT tactic, up, down FROM votes WHERE owner = ?").bind(me).all()).results.map(r => [r.tactic, [r.up, r.down]])); const set = [], gone = [], diff = [];
  for (const [k, [u, d]] of m) { const o = old.get(k) ?? [0, 0]; if (!old.has(k) || o[0] !== u || o[1] !== d) { set.push([k, u, d]); diff.push([k, u - o[0], d - o[1]]); } }
  for (const [k, o] of old) if (!m.has(k)) { gone.push(k); diff.push([k, -o[0], -o[1]]); }
  if (!diff.length) return false;
  await db.batch([db.prepare("INSERT OR REPLACE INTO votes (owner, tactic, up, down) SELECT ?1, value ->> 0, value ->> 1, value ->> 2 FROM json_each(?2)").bind(me, JSON.stringify(set)), db.prepare("DELETE FROM votes WHERE owner = ?1 AND tactic IN (SELECT value FROM json_each(?2))").bind(me, JSON.stringify(gone)),
    db.prepare("INSERT INTO totals (tactic, up, down) SELECT value ->> 0, value ->> 1, value ->> 2 FROM json_each(?1) WHERE true ON CONFLICT (tactic) DO UPDATE SET up = up + excluded.up, down = down + excluded.down").bind(JSON.stringify(diff)), stale(db, 1)]); return true;
}
const drop = (db, i) => db.batch([db.prepare("DELETE FROM tactics WHERE id = ?").bind(i), db.prepare("DELETE FROM twins WHERE id = ?").bind(i), db.prepare("DELETE FROM reports WHERE id = ?").bind(i), db.prepare("DELETE FROM marks WHERE tactic = ?").bind(i), stale(db, 2)]);
const show = (db, i, hidden) => db.batch([db.prepare("UPDATE tactics SET hidden = ? WHERE id = ?").bind(hidden, i), ...(hidden ? [] : [db.prepare("DELETE FROM reports WHERE id = ?").bind(i)]), stale(db, 2)]);

/** Takes everything someone published off the server. */
const clear = (db, me) => [db.prepare("DELETE FROM marks WHERE owner = ?1 OR tactic IN (SELECT id FROM tactics WHERE owner = ?1)").bind(me), db.prepare("DELETE FROM reports WHERE owner = ?1 OR id IN (SELECT id FROM tactics WHERE owner = ?1)").bind(me), db.prepare("DELETE FROM twins WHERE id IN (SELECT id FROM tactics WHERE owner = ?)").bind(me), db.prepare("DELETE FROM tactics WHERE owner = ?").bind(me), stale(db, 2)];

// ---- sign-in ----
// The app asks for a link and shows a short code. The page shows the same code, so nobody can be tricked into
// signing in for someone else's app. Discord or GitHub only tells us the account's number, name and age.
const WAYS = {
  discord: { name: "Discord", id: e => e.DISCORD_ID, secret: e => e.DISCORD_SECRET, go: "https://discord.com/oauth2/authorize?response_type=code&scope=identify&", token: "https://discord.com/api/oauth2/token", who: "https://discord.com/api/users/@me", read: u => [u.id, u.global_name || u.username, Number(BigInt(u.id) >> 22n) + 1420070400000] },
  github: { name: "GitHub", id: e => e.GITHUB_ID, secret: e => e.GITHUB_SECRET, go: "https://github.com/login/oauth/authorize?allow_signup=true&", token: "https://github.com/login/oauth/access_token", who: "https://api.github.com/user", read: u => [u.id, u.login, Date.parse(u.created_at)] },
};
const ways = env => Object.keys(WAYS).filter(k => WAYS[k].id(env) && WAYS[k].secret(env));
async function sign(env, s) { const k = await crypto.subtle.importKey("raw", new TextEncoder().encode(`signin|${env.DISCORD_SECRET ?? ""}|${env.GITHUB_SECRET ?? ""}`), { name: "HMAC", hash: "SHA-256" }, false, ["sign"]); return [...new Uint8Array(await crypto.subtle.sign("HMAC", k, new TextEncoder().encode(s)))].map(x => x.toString(16).padStart(2, "0")).join("").slice(0, 40); }
/** "text.signature" if it's ours and not older than ten minutes: its parts. The second part is when it ends. */
async function open(env, s, n, now) { const i = s.lastIndexOf("."), p = s.slice(0, i).split("."); return i > 0 && p.length === n && await sign(env, s.slice(0, i)) === s.slice(i + 1) && parseInt(p[1], 36) > now ? p : null; }
const short = async t => Array.from((await sha("code" + t)).match(/../g).slice(0, 4), x => "ABCDEFGHJKMNPQRSTUVWXYZ23456789"[parseInt(x, 16) % 31]).join("");
const safe = s => String(s).replace(/[&<>"']/g, c => `&#${c.charCodeAt(0)};`);
const leaf = (code, title, html, more = {}) => new Response(`<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex"><title>Custer Tactics</title><style>body{font:18px/1.5 system-ui,sans-serif;background:#F7C325;color:#16181A;margin:0;min-height:100vh;display:grid;place-items:center}main{background:#fff;border:6px solid #16181A;border-radius:28px;padding:32px;margin:20px;max-width:440px}h1{font-size:30px;line-height:1.15;margin:0 0 12px}p{margin:0 0 16px}.c{font:800 46px/1 ui-monospace,monospace;letter-spacing:.14em;margin:0 0 16px}button{font:inherit;font-weight:700;width:100%;padding:14px;margin-top:10px;border:0;border-radius:12px;background:#16181A;color:#fff;cursor:pointer}button:focus-visible{outline:4px solid #2F6BFF;outline-offset:3px}small{display:block;margin-top:18px;color:#55595c}</style><main><h1>${title}</h1>${html}</main></html>`, { status: code, headers: { "Content-Type": "text/html; charset=utf-8", "Cache-Control": "no-store", "Referrer-Policy": "same-origin", "X-Frame-Options": "DENY", "X-Content-Type-Options": "nosniff", "Content-Security-Policy": "default-src 'none'; style-src 'unsafe-inline'; form-action 'self' https://discord.com https://github.com; frame-ancestors 'none'; base-uri 'none'", ...more } });
const again = (why = "This sign-in link has run out.") => leaf(400, "That didn't work", `<p>${why}</p><p>Go back to Custer Tactics and press Sign in again.</p>`);
const cookie = req => (req.headers.get("Cookie") ?? "").match(/(?:^|; )__Host-custer=([0-9a-f]{32})/)?.[1] ?? "";
async function signin(req, env, url, now) {
  const on = ways(env), db = env.DB; if (!on.length) return leaf(404, "No sign-in here", "<p>This server doesn't use accounts.</p>");
  if (req.method === "GET" && url.pathname === "/signin") {
    const t = url.searchParams.get("t") ?? ""; if (!await open(env, t, 3, now)) return again(); const c = crypto.randomUUID().replaceAll("-", "");
    return leaf(200, "Sign in to Custer Tactics", `<p>Does your app show this code?</p><p class="c">${await short(t)}</p><p>If it doesn't, or someone sent you this link, close this page.</p><form method="post" action="/signin"><input type="hidden" name="t" value="${safe(t)}">${on.map(k => `<button name="p" value="${k}">Yes, continue with ${WAYS[k].name}</button>`).join("")}</form><small>We only get your account's number, name and age. No email, no password, no posting. Your name shows on the tactics you publish.</small>`, { "Set-Cookie": `__Host-custer=${c}; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=600` });
  }
  if (req.method === "POST" && url.pathname === "/signin") {
    if (req.headers.get("Origin") !== url.origin) return again("Open this from the app."); const f = new URLSearchParams(await read(req, 2000) ?? ""), t = f.get("t") ?? "", p = f.get("p") ?? "", c = cookie(req), q = await open(env, t, 3, now); if (!q || !c || !on.includes(p)) return again();
    const s = `${q[0]}.${q[1]}.${p}.${(await sha(c)).slice(0, 32)}`; return new Response(null, { status: 303, headers: { Location: WAYS[p].go + new URLSearchParams({ client_id: WAYS[p].id(env), redirect_uri: url.origin + "/signin/back", state: `${s}.${await sign(env, s)}` }), "Cache-Control": "no-store" } });
  }
  if (req.method === "GET" && url.pathname === "/signin/back") {
    const q = await open(env, url.searchParams.get("state") ?? "", 4, now), c = cookie(req); if (!q || !c || q[3] !== (await sha(c)).slice(0, 32) || !on.includes(q[2])) return again(); const code = url.searchParams.get("code"); if (!code) return again("You didn't allow it, so nothing happened.");
    const w = WAYS[q[2]], head = { Accept: "application/json", "User-Agent": "CusterTactics" };
    const a = await fetch(w.token, { method: "POST", headers: { ...head, "Content-Type": "application/x-www-form-urlencoded" }, body: new URLSearchParams({ grant_type: "authorization_code", code, client_id: w.id(env), client_secret: w.secret(env), redirect_uri: url.origin + "/signin/back" }) }); const token = a.ok ? (await a.json()).access_token : ""; if (!token) { console.error("token", q[2], a.status); return again(`${w.name} didn't answer as expected.`); }
    const b = await fetch(w.who, { headers: { ...head, Authorization: `Bearer ${token}` } }); if (!b.ok) { console.error("user", q[2], b.status); return again(`${w.name} didn't answer as expected.`); }
    const [num, raw, born] = w.read(await b.json()); if (!num || !(now - born > 7 * 864e5)) return leaf(403, "Your account is too new", `<p>Your ${w.name} account needs to be at least a week old. It keeps spam out.</p>`);
    const name = clean(String(raw), 20) || "Player", me = (await sha(`${q[2]}:${num}`)).slice(0, 32), key = q[0]; await tables(db);
    await db.batch([db.prepare("INSERT INTO accounts (owner, via, name) VALUES (?, ?, ?) ON CONFLICT (owner) DO UPDATE SET name = excluded.name").bind(me, q[2], name), db.prepare("INSERT OR REPLACE INTO keys (key, owner) VALUES (?, ?)").bind(key, me), db.prepare("UPDATE tactics SET owner = ? WHERE owner = ?").bind(me, key), db.prepare("UPDATE OR IGNORE votes SET owner = ? WHERE owner = ?").bind(me, key), db.prepare("UPDATE OR IGNORE reports SET owner = ? WHERE owner = ?").bind(me, key)]);
    return leaf(200, `Hey ${safe(name)}, you're in`, "<p>Go back to Custer Tactics. You can close this page.</p>", { "Set-Cookie": "__Host-custer=; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=0" });
  }
  return again("There's nothing here.");
}
async function tables(db) { if (!ready) { await db.batch([...TABLES.map(t => db.prepare(t)), db.prepare("INSERT OR IGNORE INTO page (k, body, at, stale) VALUES (1, '', 0, 2)")]); ready = true; } }

async function answer(req, env) {
  const url = new URL(req.url), at = url.pathname, how = req.method, db = env.DB, now = Date.now();
  if (how === "GET" && at === "/") return say(200, db ? "Custer Tactics community server\n" : "Almost there: add a D1 database binding named DB to this Worker.\n");
  if (how === "GET" && at === "/privacy") return say(200, PRIVACY);
  if (how === "GET" && at === "/admin") { const n = crypto.randomUUID(), r = say(200, ADMIN.replace("<script>", `<script nonce="${n}">`), "text/html"); r.headers.set("X-Frame-Options", "DENY"); r.headers.set("Content-Security-Policy", `default-src 'none'; script-src 'nonce-${n}'; style-src 'unsafe-inline'; connect-src 'self'; form-action 'none'; frame-ancestors 'none'; base-uri 'none'`); return r; }
  if (!db) return say(503, "The database isn't connected yet.\n");
  if (tooMany(req.headers.get("CF-Connecting-IP") ?? "", now, how === "GET" ? 1 : 2)) return say(429, "Too many requests. Wait a minute.\n");
  if (at === "/signin" || at.startsWith("/signin/")) return signin(req, env, url, now);
  const key = req.headers.get("X-Custer-Key") ?? "", word = req.headers.get("X-Admin-Key") ?? ""; const boss = async s => !!env.ADMIN_KEY && !!s && await sha(s) === await sha(env.ADMIN_KEY);
  if (at.startsWith("/v1/admin")) { if (!await boss(word)) return say(403, "Wrong admin key.\n"); } else if (!/^[0-9a-f]{32}$/i.test(key)) return say(401, "Open this address from the Custer Tactics app.\n");
  if (Number(req.headers.get("Content-Length") ?? 0) > 131072) return say(413, "Too large.\n"); const text = how === "GET" ? "" : await read(req, 131072); if (text === null) return say(413, "Too large.\n");
  await tables(db);
  if (how !== "GET") seen = { body: "", at: 0 };
  const last = at.slice(at.lastIndexOf("/") + 1).toLowerCase(), i = /^[0-9a-f]{1,16}$/.test(last) ? last.padStart(16, "0") : "";
  if (at === "/v1/admin/list" && how === "GET") return say(200, JSON.stringify((await db.prepare("SELECT t.id, t.text, t.hidden, (SELECT COUNT(*) FROM reports r WHERE r.id = t.id) AS reports, a.name AS name, a.via AS via FROM tactics t LEFT JOIN accounts a ON a.owner = t.owner ORDER BY reports DESC, t.n DESC LIMIT 300").all()).results), "application/json");
  if (at.startsWith("/v1/admin/") && how === "POST" && i) { const what = at.split("/")[3]; if (what === "delete") await drop(db, i); else if (what === "ban") { const o = (await db.prepare("SELECT owner FROM tactics WHERE id = ?").bind(i).first())?.owner; if (o) { await rate(db, o, new Map()); await db.batch([db.prepare("UPDATE accounts SET banned = 1 WHERE owner = ?").bind(o), ...clear(db, o)]); } } else if (what === "hide" || what === "show") await show(db, i, what === "hide" ? 1 : 0); else return say(404, "Not found.\n"); return say(200, "Done.\n"); }
  if (at.startsWith("/v1/admin")) return say(404, "Not found.\n");
  const mine = (await sha(key)).slice(0, 32), on = ways(env);
  if (how === "GET" && at === "/v1/tactics") { const s = await page(db, now), v = url.searchParams.get("v"); return v && s.startsWith(`W|ffffffff\nN|${v}\n`) ? new Response(null, { status: 204, headers: { "Cache-Control": "no-store" } }) : say(200, s); }
  const acct = on.length ? await db.prepare("SELECT a.* FROM keys k JOIN accounts a ON a.owner = k.owner WHERE k.key = ?").bind(mine).first() : null, me = acct?.owner ?? mine, day = Math.floor(now / 864e5), today = acct?.day === day ? acct : { made: 0, sent: 0 };
  if (at === "/v1/signin") {
    if (!on.length) return say(404, "No sign-in here.\n"); if (how === "GET") return say(200, `A|${acct?.via ?? ""}|${acct?.name ?? ""}\n`);
    if (how === "DELETE") { await db.prepare("DELETE FROM keys WHERE key = ?").bind(mine).run(); return say(200, "Signed out.\n"); }
    if (how === "POST") { const s = `${mine}.${(now + 600000).toString(36)}.${crypto.randomUUID().slice(0, 8)}`, t = `${s}.${await sign(env, s)}`; return say(200, `S|${t}|${await short(t)}\n`); }
  }
  if (on.length && how === "POST") { if (!acct) return say(401, "Sign in first.\n"); if (acct.banned) return say(403, "This account can't publish here.\n"); }
  const used = what => db.prepare(`UPDATE accounts SET made = (CASE WHEN day = ?2 THEN made ELSE 0 END) + ?3, sent = (CASE WHEN day = ?2 THEN sent ELSE 0 END) + ?4, day = ?2 WHERE owner = ?1`).bind(me, day, what === "made" ? 1 : 0, what === "sent" ? 1 : 0);
  if (how === "POST" && at === "/v1/tactics") {
    const t = parse(text).pop(); if (!t) return say(400, "That isn't a complete tactic.\n"); const why = check(t); if (why) return say(400, why + "\n"); if (acct) t.author = acct.name; const code = id(t), twn = twin(t), text1 = write(t), low = text1.toLowerCase();
    if ((env.BLOCKED_WORDS ?? "").toLowerCase().split(",").map(w => w.trim()).some(w => w && low.includes(w))) return say(400, "Some of the words aren't allowed here.\n");
    const was = await db.prepare("SELECT owner FROM tactics WHERE id = ?").bind(code).first(); if (was) return was.owner === me ? say(200, "Already public.\n") : say(409, "Someone already published this tactic.\n");
    if (PICKY && BUILTIN.has(twn.slice(8))) return say(409, "That plan is already built in.\n"); if (PICKY && await db.prepare("SELECT id FROM twins WHERE twin = ?").bind(twn).first()) return say(409, "Someone already published this plan under another name.\n");
    if (today.made >= 5) return say(403, "That's five new tactics today. More tomorrow.\n");
    const n = await db.prepare("SELECT (SELECT COUNT(*) FROM tactics WHERE owner = ?1) AS mine, (SELECT MAX(n) FROM tactics) AS last").bind(me).first(); if (n.mine >= 50 || (n.last ?? 0) >= 100000) return say(403, "You've reached the limit of public tactics.\n");
    await db.batch([db.prepare("INSERT OR IGNORE INTO tactics (id, owner, text) VALUES (?, ?, ?)").bind(code, me, text1), db.prepare("INSERT OR IGNORE INTO twins (twin, id) VALUES (?, ?)").bind(twn, code), stale(db, 2), ...(acct ? [used("made")] : [])]); return say(200, "Published.\n");
  }
  if (how === "POST" && at === "/v1/ratings") { const m = ratings(text); if (!m) return say(400, "No ratings found.\n"); if (m.size > 500) return say(400, "Too many ratings.\n"); if (today.sent >= 20) return say(403, "That's enough for today.\n"); if (await rate(db, me, m) && acct) await used("sent").run(); return say(200, "Saved.\n"); }
  if (how === "POST" && at === "/v1/marks") { const s = await mark(db, me, text, day); return s === null ? say(403, "That's enough for today.\n") : s ? say(200, s) : say(400, "No stars found.\n"); }
  if (how === "DELETE" && at === "/v1/me") { await rate(db, me, new Map()); await db.batch([...clear(db, me), db.prepare("DELETE FROM keys WHERE owner = ?1 OR key = ?2").bind(me, mine), db.prepare("DELETE FROM accounts WHERE owner = ? AND banned = 0").bind(me)]); return say(200, "Deleted.\n"); }
  if (how === "DELETE" && at.startsWith("/v1/tactics/")) { const was = i && await db.prepare("SELECT owner FROM tactics WHERE id = ?").bind(i).first(); if (!was) return say(200, "Already gone.\n"); if (was.owner !== me && !await boss(text.trim())) return say(403, "That isn't yours.\n"); await drop(db, i); return say(200, "Now private.\n"); }
  if (how === "POST" && at.startsWith("/v1/report/")) {
    const was = i && await db.prepare("SELECT id FROM tactics WHERE id = ?").bind(i).first(); if (!was) return say(404, "Not found.\n"); if (await boss(text.trim())) { await show(db, i, 0); return say(200, "Shown again.\n"); }
    await db.prepare("INSERT OR IGNORE INTO reports (id, owner) VALUES (?, ?)").bind(i, me).run(); const c = await db.prepare("SELECT COUNT(*) AS n FROM reports WHERE id = ?").bind(i).first(); if (c.n >= 3) await show(db, i, 1); return say(200, "Reported.\n");
  }
  return say(404, "Not found.\n");
}
const PRIVACY = `Custer Tactics community server: what is kept

- The tactics you make public, with the author name you typed.
- Your wins and losses per plan, if sharing ratings is on.
- The stars you give to tactics.
- Which tactics you reported.
- If you sign in: your Discord or GitHub name, which shows on the tactics you publish, a code made from your account number, and how much you sent today. We also see how old the account is, once, to keep spam out.
- A code made from a random key on your PC, so the server knows which data is yours.

You only need to sign in to publish, share results or report. No email, password or game data. Your internet address is only used in memory, for about a minute, to stop floods. Cloudflare runs the server and handles connections under its own privacy policy.

To delete all of it: Custer Tactics, Settings, Sign in, Delete my public data. That signs you out too. An account blocked for spam stays blocked.
Questions: https://discord.gg/UpwKRKTtd2
`;
const ADMIN = `<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex"><title>Custer Tactics admin</title>
<style>body{font:16px system-ui,sans-serif;background:#070b10;color:#eef3f5;max-width:860px;margin:0 auto;padding:24px}input,button{font:inherit;border-radius:8px;border:1px solid #27404d;background:#12202a;color:inherit;padding:9px 14px}button{cursor:pointer}.go{background:#f7c325;color:#111;border:0;font-weight:700}article{background:#0f1a22;border-radius:10px;padding:14px 16px;margin:12px 0}article.off{opacity:.65}h1{font-size:24px}h2{font-size:18px;margin:0 0 4px}p{margin:4px 0;color:#9fb3bd}pre{white-space:pre-wrap;color:#c9d8df;font:14px ui-monospace,monospace;overflow-wrap:anywhere}.red{color:#ff8a94}</style>
<h1>Custer Tactics admin</h1><form id="f"><input id="k" type="password" placeholder="Admin key" aria-label="Admin key" autocomplete="off"> <button class="go">Open</button></form><p id="s" role="status">Reported tactics come first.</p><main id="m"></main>
<script>
const $=i=>document.getElementById(i);const ask=(u,how)=>fetch(u,{method:how||"GET",headers:{"X-Admin-Key":$("k").value}});
const el=(t,x,c)=>{const e=document.createElement(t);if(x)e.textContent=x;if(c)e.className=c;return e};
async function load(){const r=await ask("/v1/admin/list");if(!r.ok){$("s").textContent=await r.text();return}const v=await r.json();$("m").replaceChildren();$("s").textContent=v.length?v.length+" tactics. Reported ones come first.":"Nobody has published a tactic yet.";
for(const t of v){const p=t.text.split("\\n"),h=p[0].split("|"),q=(p.find(l=>l.startsWith("Q|"))||"||").split("|");const a=el("article","",t.hidden?"off":"");a.append(el("h2",h[4]+(t.hidden?" (hidden)":"")),el("p",h[1]+", "+(h[2]=="A"?"attack":"defence")+", "+h[3]+(q[2]?", by "+q[2]:"")+(t.via?" ("+t.via+": "+t.name+")":"")));if(t.reports)a.append(el("p",t.reports+(t.reports==1?" report":" reports"),"red"));const d=el("details");d.append(el("summary","Read it"),el("pre",[h[5]].concat(p.slice(1,6).map(l=>l.split("|")[2]),p.filter(l=>/^P\\|/.test(l)||/^O\\|\\d+\\|X/.test(l)).map(l=>l.split("|").pop())).filter(Boolean).join("\\n")));a.append(d);
const b=el("button",t.hidden?"Show again":"Hide");b.onclick=async()=>{await ask("/v1/admin/"+(t.hidden?"show":"hide")+"/"+t.id,"POST");load()};const x=el("button","Delete");x.onclick=async()=>{if(confirm("Delete this tactic for everyone? This can't be undone.")){await ask("/v1/admin/delete/"+t.id,"POST");load()}};const row=el("p");const z=el("button","Block this person");z.onclick=async()=>{if(confirm("Delete everything this person published and block their account?")){await ask("/v1/admin/ban/"+t.id,"POST");load()}};row.append(b," ",x," ",z);a.append(row);$("m").append(a)}}
$("f").onsubmit=e=>{e.preventDefault();load()};
</script></html>`;
export default { async fetch(req, env) { try { return await answer(req, env); } catch (e) { console.error(e?.stack ?? e); return say(500, "Something went wrong. Try again in a minute.\n"); } } };
