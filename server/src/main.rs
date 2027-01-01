//! Community server for Custer Tactics: keeps public tactics and everyone's ratings in one text file.
//! Standard library only. Run it behind something that adds HTTPS.
use core_logic::*;
use std::{collections::HashMap, io::{Read, Write}, net::{TcpListener, TcpStream}, sync::{atomic::{AtomicUsize, Ordering::SeqCst}, Mutex}, time::{Duration, Instant}};

struct Entry { owner: String, text: String, reports: Vec<String>, hidden: bool }
struct Db { tactics: Vec<(u64, Entry)>, rates: HashMap<String, HashMap<u64, Rate>>, file: String, hits: HashMap<String, (Instant, u32)> }
struct Conf { admin: String, blocked: Vec<String>, proxy: bool, per_minute: u32 }

// SHA-256, so the file never holds anyone's secret key
fn sha(s: &str) -> String {
    const K: [u32; 64] = [0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2];
    let mut h: [u32; 8] = [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19]; let mut m = s.as_bytes().to_vec(); let bits = (m.len() as u64) * 8; m.push(0x80); while m.len() % 64 != 56 { m.push(0) } m.extend(bits.to_be_bytes());
    for c in m.chunks(64) { let mut w = [0u32; 64]; for i in 0..16 { w[i] = u32::from_be_bytes(c[i * 4..i * 4 + 4].try_into().unwrap()); } for i in 16..64 { let a = w[i - 15]; let b = w[i - 2]; w[i] = w[i - 16].wrapping_add(a.rotate_right(7) ^ a.rotate_right(18) ^ a >> 3).wrapping_add(w[i - 7]).wrapping_add(b.rotate_right(17) ^ b.rotate_right(19) ^ b >> 10); }
        let mut v = h; for i in 0..64 { let t = v[7].wrapping_add(v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25)).wrapping_add(v[4] & v[5] ^ !v[4] & v[6]).wrapping_add(K[i]).wrapping_add(w[i]); let u = (v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22)).wrapping_add(v[0] & v[1] ^ v[0] & v[2] ^ v[1] & v[2]); v = [t.wrapping_add(u), v[0], v[1], v[2], v[3].wrapping_add(t), v[4], v[5], v[6]]; } for i in 0..8 { h[i] = h[i].wrapping_add(v[i]); } }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

impl Db {
    fn save(&self) {
        let mut s = String::new();
        for (i, e) in &self.tactics { s += &format!("#T {i:016x} {} {} {}\n{}", e.owner, e.hidden as u8, if e.reports.is_empty() { "-".into() } else { e.reports.join(",") }, e.text); }
        for (o, m) in &self.rates { s += &format!("#R {o}\n{}", Ratings::write(m, 0)); }
        let t = format!("{}.tmp", self.file); if let Err(e) = std::fs::write(&t, s).and_then(|_| std::fs::rename(&t, &self.file)) { eprintln!("couldn't save: {e}"); }
    }
    fn load(file: String) -> Db {
        let mut d = Db { tactics: vec![], rates: HashMap::new(), file, hits: HashMap::new() }; let s = std::fs::read_to_string(&d.file).unwrap_or_default();
        for part in s.split_inclusive('\n').fold(Vec::<String>::new(), |mut v, l| { if l.starts_with('#') { v.push(l.into()) } else if let Some(x) = v.last_mut() { x.push_str(l) } v }) {
            let (head, body) = part.split_once('\n').unwrap_or((&part, "")); let p: Vec<&str> = head.split(' ').collect();
            if p[0] == "#T" && p.len() == 5 { if let Ok(i) = u64::from_str_radix(p[1], 16) { d.tactics.push((i, Entry { owner: p[2].into(), hidden: p[3] == "1", reports: p[4].split(',').filter(|x| *x != "-").map(String::from).collect(), text: body.into() })); } }
            else if p[0] == "#R" && p.len() == 2 { if let Some((_, m)) = Ratings::read(body).pop() { d.rates.insert(p[1].into(), m); } }
        }
        d
    }
}

fn answer(db: &Mutex<Db>, maps: &[Map], conf: &Conf, method: &str, path: &str, key: &str, body: &str) -> (u16, String) {
    if method == "GET" && path == "/" { return (200, "Custer Tactics community server\n".into()); }
    if key.len() != 32 || !key.bytes().all(|c| c.is_ascii_hexdigit()) { return (401, "Open this address from the Custer Tactics app.\n".into()); }
    let me = &sha(key)[..32]; let admin = !conf.admin.is_empty() && body.trim() == conf.admin; let mut d = db.lock().unwrap_or_else(|e| e.into_inner());
    let at = |d: &Db, p: &str| u64::from_str_radix(p, 16).ok().and_then(|i| d.tactics.iter().position(|t| t.0 == i));
    match (method, path) {
        ("GET", "/v1/tactics") => {
            let mut sum: HashMap<u64, Rate> = HashMap::new(); for m in d.rates.values() { for (k, r) in m { let e = sum.entry(*k).or_default(); e.up += r.up; e.down += r.down; } }
            let mut o = String::from("W|ffffffff\n"); let mut v: Vec<_> = sum.into_iter().collect(); v.sort_by_key(|x| x.0); for (k, r) in v { o += &format!("V|{k:016x}|{}|{}\n", r.up, r.down); } o += "---\n";
            for (_, e) in d.tactics.iter().rev().filter(|t| !t.1.hidden).take(1000) { o += &e.text; } (200, o)
        }
        ("POST", "/v1/tactics") => {
            let Some(t) = parse_tactics(body, maps, Origin::Online).pop() else { return (400, "That isn't a complete tactic.\n".into()) };
            if let Some(why) = check(&t, maps) { return (400, format!("{why}\n")); } let (i, text) = (id(&t, maps), write_tactic(&t, maps)); let low = text.to_lowercase(); if conf.blocked.iter().any(|w| low.contains(w.as_str())) { return (400, "Some of the words aren't allowed here.\n".into()); }
            if let Some(k) = d.tactics.iter().position(|x| x.0 == i) { return if d.tactics[k].1.owner == me { (200, "Already public.\n".into()) } else { (409, "Someone already published this tactic.\n".into()) }; }
            let w = twin(&t, maps); if PICKY && parse_tactics(include_str!("../../src/tactics.txt"), maps, Origin::BuiltIn).iter().any(|x| twin(x, maps) == w) { return (409, "That plan is already built in.\n".into()); } if PICKY && d.tactics.iter().any(|x| parse_tactics(&x.1.text, maps, Origin::Online).pop().is_some_and(|x| twin(&x, maps) == w)) { return (409, "Someone already published this plan under another name.\n".into()); }
            if d.tactics.iter().filter(|x| x.1.owner == me).count() >= 50 || d.tactics.len() >= 20000 { return (403, "You've reached the limit of public tactics.\n".into()); }
            d.tactics.push((i, Entry { owner: me.into(), text, reports: vec![], hidden: false })); d.save(); (200, "Published.\n".into())
        }
        ("POST", "/v1/ratings") => { let Some((_, mut m)) = Ratings::read(body).pop() else { return (400, "No ratings found.\n".into()) }; if m.len() > 2000 { return (400, "Too many ratings.\n".into()); } for r in m.values_mut() { let n = r.up + r.down; if n > 40 { r.up = r.up * 40 / n; r.down = 40 - r.up; } } d.rates.insert(me.into(), m); d.save(); (200, "Saved.\n".into()) } // nobody counts for more than 40 rounds
        ("DELETE", "/v1/me") => { d.tactics.retain(|t| t.1.owner != me); d.rates.remove(me); d.save(); (200, "Deleted.\n".into()) }
        ("DELETE", p) if p.starts_with("/v1/tactics/") => { let Some(k) = at(&d, &p[12..]) else { return (200, "Already gone.\n".into()) }; if d.tactics[k].1.owner != me && !admin { return (403, "That isn't yours.\n".into()); } d.tactics.remove(k); d.save(); (200, "Now private.\n".into()) }
        ("POST", p) if p.starts_with("/v1/report/") => { let Some(k) = at(&d, &p[11..]) else { return (404, "Not found.\n".into()) }; let e = &mut d.tactics[k].1; if admin { e.hidden = false; e.reports.clear(); } else if !e.reports.iter().any(|r| r == me) { e.reports.push(me.into()); if e.reports.len() >= 3 { e.hidden = true; } } d.save(); (200, "Reported.\n".into()) }
        _ => (404, "Not found.\n".into()),
    }
}

fn serve(mut s: TcpStream, db: &Mutex<Db>, maps: &[Map], conf: &Conf) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(10)))?; s.set_write_timeout(Some(Duration::from_secs(20)))?; let begun = Instant::now();
    let (mut b, mut t) = (vec![], [0u8; 4096]); let head = loop { let n = s.read(&mut t)?; if n == 0 || b.len() > 16384 || begun.elapsed().as_secs() > 15 { return Ok(()); } b.extend_from_slice(&t[..n]); if let Some(p) = b.windows(4).position(|w| w == b"\r\n\r\n") { break p; } };
    let h = String::from_utf8_lossy(&b[..head]).to_string(); let mut l = h.lines(); let mut f = l.next().unwrap_or("").split(' '); let (method, path) = (f.next().unwrap_or(""), f.next().unwrap_or("")); let (mut len, mut key, mut ip) = (0usize, String::new(), s.peer_addr()?.ip().to_string());
    for x in l { let Some((k, v)) = x.split_once(':') else { continue }; let v = v.trim(); match k.to_ascii_lowercase().as_str() { "content-length" => len = v.parse().unwrap_or(usize::MAX), "x-custer-key" => key = v.into(), "x-forwarded-for" if conf.proxy => ip = v.rsplit(',').next().unwrap_or("").trim().into(), _ => {} } }
    let (code, out) = if len > 131072 { (413, "Too large.\n".into()) } else {
        let over = { let mut d = db.lock().unwrap_or_else(|e| e.into_inner()); if d.hits.len() > 20000 { d.hits.clear(); } let e = d.hits.entry(ip).or_insert((Instant::now(), 0)); if e.0.elapsed().as_secs() >= 60 { *e = (Instant::now(), 0); } e.1 += 1; e.1 > conf.per_minute };
        if over { (429, "Too many requests. Wait a minute.\n".into()) } else { let mut body = b[head + 4..].to_vec(); while body.len() < len { let n = s.read(&mut t)?; if n == 0 || begun.elapsed().as_secs() > 30 { return Ok(()); } body.extend_from_slice(&t[..n]); } body.truncate(len); answer(db, maps, conf, method, path.split('?').next().unwrap_or(""), &key, &String::from_utf8_lossy(&body)) }
    };
    s.write_all(format!("HTTP/1.1 {code} {}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", if code == 200 { "OK" } else { "Error" }, out.len()).as_bytes())?; s.write_all(out.as_bytes())
}

static BUSY: AtomicUsize = AtomicUsize::new(0);
fn main() {
    let e = |k: &str, d: &str| std::env::var(k).unwrap_or(d.into()); let addr = e("LISTEN", "127.0.0.1:8095");
    let conf: &'static Conf = Box::leak(Box::new(Conf { admin: e("ADMIN_KEY", ""), blocked: e("BLOCKED_WORDS", "").to_lowercase().split(',').map(|w| w.trim().to_string()).filter(|w| !w.is_empty()).collect(), proxy: e("BEHIND_PROXY", "") == "1", per_minute: e("PER_MINUTE", "60").parse().unwrap_or(60) }));
    let maps: &'static [Map] = Box::leak(maps().into_boxed_slice()); let db: &'static Mutex<Db> = Box::leak(Box::new(Mutex::new(Db::load(e("DATA_FILE", "community.txt")))));
    let l = TcpListener::bind(&addr).expect("can't listen on that address"); println!("Custer Tactics community on http://{addr}");
    for s in l.incoming().flatten() { if BUSY.fetch_add(1, SeqCst) >= 128 { BUSY.fetch_sub(1, SeqCst); continue; } std::thread::spawn(move || { let _ = std::panic::catch_unwind(|| { let _ = serve(s, db, maps, conf); }); BUSY.fetch_sub(1, SeqCst); }); }
}
