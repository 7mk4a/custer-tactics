// Community server for Custer Tactics, as one Cloudflare Worker with a D1 database bound as DB.
// worker.js is made from this file by build.py, which adds the maps. The tables are made on the first visit.
// Optional settings: ADMIN_KEY (a secret, opens /admin) and BLOCKED_WORDS (separated by commas).
const DATA = /*DATA*/null;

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
/** The same number the app gives a plan: 64-bit FNV-1a, in four 16-bit pieces. */
export function id(t) {
  let a = 0x2325, b = 0x8422, c = 0x9ce4, d = 0xcbf2; // low to high
  for (const x of new TextEncoder().encode(body(t))) { a ^= x; const p = a * 0x1b3, q = b * 0x1b3 + (p >>> 16), r = c * 0x1b3 + ((a << 8) >>> 0) + Math.floor(q / 65536), s = d * 0x1b3 + ((b << 8) >>> 0) + Math.floor(r / 65536); a = p & 65535; b = q & 65535; c = r % 65536; d = s % 65536; }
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
const TABLES = ["CREATE TABLE IF NOT EXISTS tactics (n INTEGER PRIMARY KEY AUTOINCREMENT, id TEXT UNIQUE NOT NULL, owner TEXT NOT NULL, text TEXT NOT NULL, hidden INTEGER NOT NULL DEFAULT 0)", "CREATE INDEX IF NOT EXISTS by_owner ON tactics (owner)", "CREATE TABLE IF NOT EXISTS reports (id TEXT, owner TEXT, PRIMARY KEY (id, owner)) WITHOUT ROWID", "CREATE TABLE IF NOT EXISTS votes (owner TEXT, tactic TEXT, up INTEGER, down INTEGER, PRIMARY KEY (owner, tactic)) WITHOUT ROWID", "CREATE TABLE IF NOT EXISTS totals (tactic TEXT PRIMARY KEY, up INTEGER, down INTEGER) WITHOUT ROWID", "CREATE TABLE IF NOT EXISTS page (k INTEGER PRIMARY KEY, body TEXT, at INTEGER, stale INTEGER)"];
let ready = false, seen = { body: "", at: 0 }; const hits = new Map();
/** A rough limit per address. It's only kept in memory. */
function tooMany(ip, now, cost) { if (hits.size > 5000) hits.clear(); const h = hits.get(ip); if (!h || now - h[0] >= 60000) { hits.set(ip, [now, cost]); return false; } h[1] += cost; return h[1] > 60; }
const stale = (db, k) => db.prepare("UPDATE page SET stale = MAX(stale, ?) WHERE k = 1").bind(k);
/** Everything public, as one text. It's kept ready so a visit costs one row: new tactics show at once, ratings within five minutes. */
async function page(db, now) {
  if (seen.body && now - seen.at < 15000) return seen.body;
  const p = await db.prepare("SELECT body, at, stale FROM page WHERE k = 1").first(); let text = p?.body;
  if (!p || p.stale === 2 || (p.stale === 1 && now - p.at > 300000)) {
    const [v, t] = await db.batch([db.prepare("SELECT tactic, up, down FROM totals WHERE up + down > 0 ORDER BY tactic LIMIT 5000"), db.prepare("SELECT text FROM tactics WHERE hidden = 0 ORDER BY n DESC LIMIT 1000")]);
    text = "W|ffffffff\n" + v.results.map(r => `V|${r.tactic}|${r.up}|${r.down}\n`).join("") + "---\n"; let size = text.length;
    for (const r of t.results) { size += new TextEncoder().encode(r.text).length; if (size > 1800000) break; text += r.text; }
    await db.prepare("INSERT OR REPLACE INTO page (k, body, at, stale) VALUES (1, ?, ?, 0)").bind(text, now).run();
  }
  seen = { body: text, at: now }; return text;
}
async function rate(db, me, m) {
  const old = new Map((await db.prepare("SELECT tactic, up, down FROM votes WHERE owner = ?").bind(me).all()).results.map(r => [r.tactic, [r.up, r.down]])); const set = [], gone = [], diff = [];
  for (const [k, [u, d]] of m) { const o = old.get(k) ?? [0, 0]; if (!old.has(k) || o[0] !== u || o[1] !== d) { set.push([k, u, d]); diff.push([k, u - o[0], d - o[1]]); } }
  for (const [k, o] of old) if (!m.has(k)) { gone.push(k); diff.push([k, -o[0], -o[1]]); }
  if (!diff.length) return;
  await db.batch([db.prepare("INSERT OR REPLACE INTO votes (owner, tactic, up, down) SELECT ?1, value ->> 0, value ->> 1, value ->> 2 FROM json_each(?2)").bind(me, JSON.stringify(set)), db.prepare("DELETE FROM votes WHERE owner = ?1 AND tactic IN (SELECT value FROM json_each(?2))").bind(me, JSON.stringify(gone)),
    db.prepare("INSERT INTO totals (tactic, up, down) SELECT value ->> 0, value ->> 1, value ->> 2 FROM json_each(?1) WHERE true ON CONFLICT (tactic) DO UPDATE SET up = up + excluded.up, down = down + excluded.down").bind(JSON.stringify(diff)), stale(db, 1)]);
}
const drop = (db, i) => db.batch([db.prepare("DELETE FROM tactics WHERE id = ?").bind(i), db.prepare("DELETE FROM reports WHERE id = ?").bind(i), stale(db, 2)]);
const show = (db, i, hidden) => db.batch([db.prepare("UPDATE tactics SET hidden = ? WHERE id = ?").bind(hidden, i), ...(hidden ? [] : [db.prepare("DELETE FROM reports WHERE id = ?").bind(i)]), stale(db, 2)]);

async function answer(req, env) {
  const url = new URL(req.url), at = url.pathname, how = req.method, db = env.DB, now = Date.now();
  if (how === "GET" && at === "/") return say(200, db ? "Custer Tactics community server\n" : "Almost there: add a D1 database binding named DB to this Worker.\n");
  if (how === "GET" && at === "/privacy") return say(200, PRIVACY);
  if (how === "GET" && at === "/admin") return say(200, ADMIN, "text/html");
  if (!db) return say(503, "The database isn't connected yet.\n");
  if (tooMany(req.headers.get("CF-Connecting-IP") ?? "", now, how === "GET" ? 1 : 2)) return say(429, "Too many requests. Wait a minute.\n");
  const key = req.headers.get("X-Custer-Key") ?? "", word = req.headers.get("X-Admin-Key") ?? ""; const boss = async s => !!env.ADMIN_KEY && !!s && await sha(s) === await sha(env.ADMIN_KEY);
  if (at.startsWith("/v1/admin")) { if (!await boss(word)) return say(403, "Wrong admin key.\n"); } else if (!/^[0-9a-f]{32}$/i.test(key)) return say(401, "Open this address from the Custer Tactics app.\n");
  if (Number(req.headers.get("Content-Length") ?? 0) > 131072) return say(413, "Too large.\n"); const text = how === "GET" ? "" : await req.text(); if (text.length > 131072) return say(413, "Too large.\n");
  if (!ready) { await db.batch([...TABLES.map(t => db.prepare(t)), db.prepare("INSERT OR IGNORE INTO page (k, body, at, stale) VALUES (1, '', 0, 2)")]); ready = true; }
  if (how !== "GET") seen = { body: "", at: 0 };
  const last = at.slice(at.lastIndexOf("/") + 1).toLowerCase(), i = /^[0-9a-f]{1,16}$/.test(last) ? last.padStart(16, "0") : "";
  if (at === "/v1/admin/list" && how === "GET") return say(200, JSON.stringify((await db.prepare("SELECT t.id, t.text, t.hidden, (SELECT COUNT(*) FROM reports r WHERE r.id = t.id) AS reports FROM tactics t ORDER BY reports DESC, t.n DESC LIMIT 300").all()).results), "application/json");
  if (at.startsWith("/v1/admin/") && how === "POST" && i) { const what = at.split("/")[3]; if (what === "delete") await drop(db, i); else if (what === "hide" || what === "show") await show(db, i, what === "hide" ? 1 : 0); else return say(404, "Not found.\n"); return say(200, "Done.\n"); }
  if (at.startsWith("/v1/admin")) return say(404, "Not found.\n");
  const me = (await sha(key)).slice(0, 32);
  if (how === "GET" && at === "/v1/tactics") return say(200, await page(db, now));
  if (how === "POST" && at === "/v1/tactics") {
    const t = parse(text).pop(); if (!t) return say(400, "That isn't a complete tactic.\n"); const code = id(t), plain = write(t), low = plain.toLowerCase();
    if ((env.BLOCKED_WORDS ?? "").toLowerCase().split(",").map(w => w.trim()).some(w => w && low.includes(w))) return say(400, "Some of the words aren't allowed here.\n");
    const was = await db.prepare("SELECT owner FROM tactics WHERE id = ?").bind(code).first(); if (was) return was.owner === me ? say(200, "Already public.\n") : say(409, "Someone already published this tactic.\n");
    const n = await db.prepare("SELECT (SELECT COUNT(*) FROM tactics WHERE owner = ?1) AS mine, (SELECT MAX(n) FROM tactics) AS last").bind(me).first(); if (n.mine >= 50 || (n.last ?? 0) >= 100000) return say(403, "You've reached the limit of public tactics.\n");
    await db.batch([db.prepare("INSERT OR IGNORE INTO tactics (id, owner, text) VALUES (?, ?, ?)").bind(code, me, plain), stale(db, 2)]); return say(200, "Published.\n");
  }
  if (how === "POST" && at === "/v1/ratings") { const m = ratings(text); if (!m) return say(400, "No ratings found.\n"); if (m.size > 500) return say(400, "Too many ratings.\n"); await rate(db, me, m); return say(200, "Saved.\n"); }
  if (how === "DELETE" && at === "/v1/me") { await rate(db, me, new Map()); await db.batch([db.prepare("DELETE FROM reports WHERE owner = ?1 OR id IN (SELECT id FROM tactics WHERE owner = ?1)").bind(me), db.prepare("DELETE FROM tactics WHERE owner = ?").bind(me), stale(db, 2)]); return say(200, "Deleted.\n"); }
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
- Which tactics you reported.
- A code made from a random key on your PC. It says which data is yours, not who you are.

No account, email or game data. Your internet address is only used in memory, for about a minute, to stop floods. Cloudflare runs the server and handles connections under its own privacy policy.

To delete all of it: Custer Tactics, Settings, Sharing, Delete my public data.
Questions: https://discord.gg/UpwKRKTtd2
`;
const ADMIN = `<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex"><title>Custer Tactics admin</title>
<style>body{font:16px system-ui,sans-serif;background:#070b10;color:#eef3f5;max-width:860px;margin:0 auto;padding:24px}input,button{font:inherit;border-radius:8px;border:1px solid #27404d;background:#12202a;color:inherit;padding:9px 14px}button{cursor:pointer}.go{background:#f7c325;color:#111;border:0;font-weight:700}article{background:#0f1a22;border-radius:10px;padding:14px 16px;margin:12px 0}article.off{opacity:.65}h1{font-size:24px}h2{font-size:18px;margin:0 0 4px}p{margin:4px 0;color:#9fb3bd}pre{white-space:pre-wrap;color:#c9d8df;font:14px ui-monospace,monospace;overflow-wrap:anywhere}.red{color:#ff8a94}</style>
<h1>Custer Tactics admin</h1><form id="f"><input id="k" type="password" placeholder="Admin key" aria-label="Admin key" autocomplete="off"> <button class="go">Open</button></form><p id="s" role="status">Reported tactics come first.</p><main id="m"></main>
<script>
const $=i=>document.getElementById(i);const ask=(u,how)=>fetch(u,{method:how||"GET",headers:{"X-Admin-Key":$("k").value}});
const el=(t,x,c)=>{const e=document.createElement(t);if(x)e.textContent=x;if(c)e.className=c;return e};
async function load(){const r=await ask("/v1/admin/list");if(!r.ok){$("s").textContent=await r.text();return}const v=await r.json();$("m").replaceChildren();$("s").textContent=v.length?v.length+" tactics. Reported ones come first.":"Nobody has published a tactic yet.";
for(const t of v){const p=t.text.split("\\n"),h=p[0].split("|"),q=(p.find(l=>l.startsWith("Q|"))||"||").split("|");const a=el("article","",t.hidden?"off":"");a.append(el("h2",h[4]+(t.hidden?" (hidden)":"")),el("p",h[1]+", "+(h[2]=="A"?"attack":"defence")+", "+h[3]+(q[2]?", by "+q[2]:"")));if(t.reports)a.append(el("p",t.reports+(t.reports==1?" report":" reports"),"red"));const d=el("details");d.append(el("summary","Read it"),el("pre",[h[5]].concat(p.slice(1,6).map(l=>l.split("|")[2]),p.filter(l=>/^P\\|/.test(l)||/^O\\|\\d+\\|X/.test(l)).map(l=>l.split("|").pop())).filter(Boolean).join("\\n")));a.append(d);
const b=el("button",t.hidden?"Show again":"Hide");b.onclick=async()=>{await ask("/v1/admin/"+(t.hidden?"show":"hide")+"/"+t.id,"POST");load()};const x=el("button","Delete");x.onclick=async()=>{if(confirm("Delete this tactic for everyone? This can't be undone.")){await ask("/v1/admin/delete/"+t.id,"POST");load()}};const row=el("p");row.append(b," ",x);a.append(row);$("m").append(a)}}
$("f").onsubmit=e=>{e.preventDefault();load()};
</script></html>`;
export default { async fetch(req, env) { try { return await answer(req, env); } catch (e) { console.error(e?.stack ?? e); return say(500, "Something went wrong. Try again in a minute.\n"); } } };
