//! Everything that decides something: maps, plans, ratings, review, share codes.
//! No Windows code here, so it can be tested anywhere.
pub mod raster;
pub mod coach;
pub mod plan;
pub mod pro;
use std::collections::{HashMap, VecDeque};

pub const ROLES: [(char, &str); 5] = [('E', "Entry"), ('I', "Initiator"), ('C', "Controller"), ('S', "Sentinel"), ('X', "Flex")];

pub struct Map { pub name: String, pub image: (f32, f32, f32), pub bounds: [f32; 4], pub nodes: Vec<(String, i32, i32)>, pub edges: Vec<(usize, usize)>, /// corners of the walk along each edge
    pub ways: Vec<Vec<(f32, f32)>> }
impl Map {
    /// Map units per metre, from the scale the game itself uses for its minimap.
    pub fn metre(&self) -> f32 { self.image.2 * 1e-4 * match self.name.as_str() { "Ascent" | "Breeze" | "Corrode" => 70.0, "Bind" => 59.0, "Abyss" => 81.0, "Lotus" | "Icebox" => 72.0, "Summit" | "Haven" => 75.0, _ => 78.0 } }
    pub fn node(&self, n: &str) -> Option<usize> { self.nodes.iter().position(|x| x.0 == n) }
    pub fn at(&self, i: usize) -> (f32, f32) { (self.nodes[i].1 as f32, self.nodes[i].2 as f32) }
    /// The walk from one callout to the next, around the walls.
    pub fn walk(&self, a: usize, b: usize) -> Vec<(f32, f32)> {
        let mut v = vec![self.at(a)];
        if let Some(i) = self.edges.iter().position(|e| *e == (a, b)) { v.extend(&self.ways[i]); } else if let Some(i) = self.edges.iter().position(|e| *e == (b, a)) { v.extend(self.ways[i].iter().rev()); }
        v.push(self.at(b)); v
    }
    /// A whole route as one line. Passing a callout doesn't mean stepping out to its exact middle and back.
    pub fn line(&self, r: &[usize]) -> Vec<(f32, f32)> {
        let mut v = vec![]; if let Some(&a) = r.first() { v.push(self.at(a)); } for w in r.windows(2) { v.extend(&self.walk(w[0], w[1])[1..]); }
        tidy(v)
    }
    /// Shortest way between two callouts, both ends included.
    pub fn path(&self, a: usize, b: usize) -> Vec<usize> {
        let mut prev = vec![usize::MAX; self.nodes.len()];
        let mut q = VecDeque::from([a]);
        prev[a] = a;
        while let Some(x) = q.pop_front() {
            if x == b { break; }
            for &(p, r) in &self.edges {
                let y = if p == x { r } else if r == x { p } else { continue };
                if prev[y] == usize::MAX { prev[y] = x; q.push_back(y); }
            }
        }
        if prev[b] == usize::MAX { return vec![a, b]; }
        let (mut out, mut x) = (vec![b], b);
        while x != a { x = prev[x]; out.push(x); }
        out.reverse();
        out
    }
}

/// How a map is turned and scaled on screen. Your team's spawn is always at the bottom.
pub struct View { q: u8, c: (f32, f32), o: (f32, f32), pub k: f32 }
impl View {
    pub fn new(m: &Map, attack: bool, x: f32, y: f32, size: f32) -> View {
        let (a, d) = (m.at(m.node("Atk").unwrap_or(0)), m.at(m.node("Def").unwrap_or(0))); let (dx, dy) = (a.0 - d.0, a.1 - d.1);
        let q = if dx.abs() > dy.abs() { if dx > 0.0 { 1 } else { 3 } } else if dy > 0.0 { 0 } else { 2 }; let b = m.bounds;
        View { q: if attack { q } else { (q + 2) % 4 }, c: ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0), o: (x + size / 2.0, y + size / 2.0), k: size / ((b[2] - b[0]).max(b[3] - b[1]) + 24.0) }
    }
    pub fn turns(&self) -> u8 { self.q }
    /// Moves closer to a point on the map.
    pub fn zoom(&mut self, c: (f32, f32), z: f32) { self.c = c; self.k *= z; }
    pub fn to(&self, p: (f32, f32)) -> (f32, f32) { let (u, v) = (p.0 - self.c.0, p.1 - self.c.1); let (u, v) = match self.q { 0 => (u, v), 1 => (-v, u), 2 => (-u, -v), _ => (v, -u) }; (self.o.0 + u * self.k, self.o.1 + v * self.k) }
    pub fn from(&self, p: (f32, f32)) -> (i32, i32) { let (u, v) = ((p.0 - self.o.0) / self.k, (p.1 - self.o.1) / self.k); let (u, v) = match self.q { 0 => (u, v), 1 => (v, -u), 2 => (-u, -v), _ => (-v, u) }; ((u + self.c.0).round().clamp(LOW as f32, HIGH as f32) as i32, (v + self.c.1).round().clamp(LOW as f32, HIGH as f32) as i32) }
}
pub const LOW: i32 = -200; pub const HIGH: i32 = 1200;

#[derive(Clone, PartialEq, Debug)]
pub struct Slot { pub role: char, /// the agent this job was made for, if the author picked one
    pub agent: Option<usize>, pub route: Vec<usize>, /// where on the route each step ends; empty = worked out from the route
    pub ends: Vec<usize>, pub text: String, /// where the player stands at the end of each step, when placed by hand. Wins over the route.
    pub spots: Vec<(i32, i32)> }
pub const KINDS: [(char, &str); 14] = [('Z', "Ability"), ('C', "View"), ('L', "Arrow"), ('I', "Marker"), ('S', "Smoke"), ('M', "Molly"), ('F', "Flash"), ('R', "Recon"), ('T', "Trap"), ('W', "Wall"), ('E', "Enemy"), ('P', "Spike"), ('X', "Text"), ('D', "Pen")];
pub const TAGS: [&str; 5] = ["Any round", "Pistol", "Save round", "Full buy", "Bonus"];
pub const MAX_STEPS: usize = 10; pub const MAX_ITEMS: usize = 200;
/// Something placed on the map. Points run 0-1000 on both axes. who 0-4 = a player, 5 = nobody.
#[derive(Clone, PartialEq, Debug)]
pub struct Item { pub step: usize, pub kind: char, pub who: usize, pub pts: Vec<(i32, i32)>, pub text: String, /// stays until the end, or only for its step; empty = whatever is usual
    pub keep: Option<bool>, pub foe: bool }
impl Item {
    pub fn stays(&self) -> bool { self.keep.unwrap_or_else(|| match self.kind { 'S' | 'T' | 'W' | 'P' | 'I' => true, 'Z' => self.ability().is_some_and(|a| a.stays), _ => false }) }
    pub fn ability(&self) -> Option<&'static Ability> { let (a, i) = self.text.rsplit_once(':')?; let a = abilities().iter().position(|k| k.name == a)?; abilities()[a].kit.get(i.parse::<usize>().ok()?) }
}
/// One ability: its name, size on the ground in metres, and how it's drawn.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Shape { Spot, Circle(f32), Box(f32, f32, f32), Cone(f32, f32), Across(f32), Ahead(f32), Path(f32), Cross(f32) }
impl Shape { pub fn turns(&self) -> bool { !matches!(self, Shape::Spot | Shape::Circle(_)) } /// how far it reaches from its origin
    pub fn reach(&self) -> f32 { match *self { Shape::Spot => 0.0, Shape::Circle(r) => r, Shape::Box(l, _, g) => l + g, Shape::Cone(l, _) | Shape::Ahead(l) | Shape::Path(l) | Shape::Cross(l) => l, Shape::Across(l) => l / 2.0 } } }
#[derive(Clone, Debug)] pub struct Ability { pub name: &'static str, pub kind: char, pub shape: Shape, pub look: &'static str, pub stays: bool, /// agent * 4 + slot, in the order of the agent list
    pub icon: usize }
#[derive(Clone, Debug)] pub struct Kit { pub name: &'static str, pub colour: u32, pub kit: Vec<Ability> }
/// Every agent's abilities, in the order of `agents()`.
pub fn abilities() -> &'static [Kit] {
    static K: std::sync::OnceLock<Vec<Kit>> = std::sync::OnceLock::new();
    K.get_or_init(|| { let mut v: Vec<Kit> = vec![]; for l in include_str!("abilities.txt").lines().filter(|l| !l.starts_with('#')) { let p: Vec<&'static str> = l.split('|').collect();
            if p.len() == 2 { v.push(Kit { name: p[0], colour: u32::from_str_radix(p[1], 16).unwrap_or(0xFFFFFF), kit: vec![] }); } else if let Some(k) = v.last_mut() { let q: Vec<f32> = p[3].split(':').skip(1).filter_map(|x| x.parse().ok()).collect(); let g = |i: usize| q.get(i).copied().unwrap_or(0.0);
                k.kit.push(Ability { name: p[1], kind: p[2].chars().next().unwrap_or('-'), look: p[4], stays: p[5] == "+", icon: 0, shape: match &p[3][..1] { "c" => Shape::Circle(g(0)), "r" => Shape::Box(g(0), g(1), g(2)), "k" => Shape::Cone(g(0), g(1)), "w" => Shape::Across(g(0)), "W" => Shape::Ahead(g(0)), "l" => Shape::Path(g(0)), "x" => Shape::Cross(g(0)), _ => Shape::Spot } }); } }
        let order = agents(); v.sort_by_key(|k| order.iter().position(|a| a.name == k.name)); for (i, k) in v.iter_mut().enumerate() { for (j, a) in k.kit.iter_mut().enumerate() { a.icon = i * 4 + j; } } v })
}
/// What an agent uses when a plan just says "smoke" or "flash".
pub fn tool_of(agent: usize, kind: char) -> Option<&'static Ability> { abilities().get(agent)?.kit.iter().find(|a| a.kind == kind) }
#[derive(Clone, PartialEq, Debug)]
pub struct Tactic { pub map: usize, pub attack: bool, pub site: String, pub name: String, pub idea: String, pub slots: Vec<Slot>, pub origin: Origin, pub items: Vec<Item>, pub steps: Vec<String>, pub tag: usize, pub author: String, pub public: bool }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Origin { BuiltIn, Mine, Community, Online }

pub struct Agent { pub name: &'static str, pub role: char, pub uuid: &'static str }
pub fn agents() -> Vec<Agent> {
    include_str!("agents.txt").lines().map(|l| { let mut p = l.split('|'); Agent { name: p.next().unwrap_or(""), role: p.next().and_then(|r| r.chars().next()).unwrap_or('X'), uuid: p.next().unwrap_or("") } }).collect()
}
pub fn maps() -> Vec<Map> {
    let mut v: Vec<Map> = vec![];
    for l in include_str!("maps.txt").lines() {
        let p: Vec<&str> = l.split('|').collect();
        match p[0] {
            "M" => v.push(Map { name: p[1].into(), image: (p[2].parse().unwrap_or(0.0), p[3].parse().unwrap_or(0.0), p[4].parse().unwrap_or(1000.0)), bounds: { let b: Vec<f32> = p[5].split(',').filter_map(|x| x.parse().ok()).collect(); [b[0], b[1], b[2], b[3]] }, nodes: vec![], edges: vec![], ways: vec![] }),
            "N" => { let m = v.last_mut().unwrap(); m.nodes.push((p[1].into(), p[2].parse().unwrap_or(0), p[3].parse().unwrap_or(0))) }
            _ => { let m = v.last_mut().unwrap(); if let (Some(a), Some(b)) = (m.node(p[1]), m.node(p[2])) { m.edges.push((a, b)); m.ways.push(p[3].split(' ').filter_map(|q| q.split_once(',')).filter_map(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))).collect()) } }
        }
    }
    v
}
/// The best team for a map: the pro team that did best there this season, or what pros picked most. Fracture and Icebox have no recent pro data here, so they get a balanced team.
pub fn comp(map: &str) -> ([&'static str; 5], bool) {
    if let Some(s) = pro::teams(map).first() { let a = agents(); return (s.team.map(|i| a[i].name), true); }
    match map { "Ascent" => (["Neon", "Sova", "Omen", "Chamber", "Cypher"], true), "Split" => (["Neon", "Fade", "Omen", "Viper", "Yoru"], true), "Breeze" => (["Neon", "Sova", "Harbor", "Cypher", "Phoenix"], true), _ => (["Jett", "Sova", "Omen", "Killjoy", "Skye"], false) }
}
/// Ranked pool until 6 January 2027.
pub fn in_ranked(map: &str) -> bool { matches!(map, "Abyss" | "Bind" | "Corrode" | "Haven" | "Lotus" | "Summit" | "Sunset") }
/// Job text that fits the agent: no flashes from agents without one, no scouting from Breach.
pub fn job_text(t: &str, agent: &str) -> String {
    let mut s = t.to_string();
    if matches!(agent, "Sova" | "Fade" | "Tejo") || !matches!(agent, "Breach" | "KAY/O" | "Skye" | "Gekko" | "Phoenix" | "Reyna" | "Yoru" | "Omen" | "Vyse") {
        for (a, b) in [("a flash", "an ability"), ("flash again", "use another ability")] { s = s.replace(a, b); }
        for w in ["over", "for", "on", "high"] { s = s.replace(&format!("flash {w} "), &format!("use an ability {w} ")).replace(&format!("Flash {w} "), &format!("Use an ability {w} ")); }
        s = s.replace("flash ", "use an ability on ").replace("Flash ", "Use an ability on ");
    }
    if matches!(agent, "Breach" | "Phoenix" | "Reyna" | "Yoru" | "Jett" | "Raze" | "Neon" | "Iso" | "Waylay" | "Hush") { s = s.replace("Scan ", "Check ").replace("scan ", "check ").replace("with recon", "carefully").replace("Use recon ", "Look ").replace("recon", "first look").replace("Recon ", "Check "); }
    s
}

fn clean(s: &str, max: usize) -> String { s.chars().filter(|c| !c.is_control() && *c != '|').take(max).collect::<String>().trim().to_string() }

/// Reads the tactic format. Anything that doesn't fit the maps is dropped, so a bad code can't break the app.
pub fn parse_tactics(src: &str, maps: &[Map], origin: Origin) -> Vec<Tactic> {
    let known = agents(); let mut v: Vec<Tactic> = vec![];
    let mut ok = false;
    for l in src.lines() {
        let p: Vec<&str> = l.trim_end().split('|').collect();
        if p[0] == "T" {
            ok = false;
            if p.len() != 6 { continue; }
            let Some(map) = maps.iter().position(|m| m.name == p[1]) else { continue };
            if !matches!(p[2], "A" | "D") || !matches!(p[3], "A" | "B" | "C" | "Mid") || clean(p[4], 40).is_empty() { continue; }
            v.push(Tactic { map, attack: p[2] == "A", site: p[3].into(), name: clean(p[4], 40), idea: clean(p[5], 90), slots: vec![], origin, items: vec![], steps: vec![], tag: 0, author: String::new(), public: false });
            ok = true;
        } else if ok && p[0] == "V" { v.last_mut().unwrap().public = p.get(1) == Some(&"1");
        } else if ok && p[0] == "Q" && p.len() == 3 { let t = v.last_mut().unwrap(); t.tag = p[1].parse().unwrap_or(0).min(TAGS.len() - 1); t.author = clean(p[2], 20);
        } else if ok && p[0] == "A" && p.len() == 6 { let t = v.last_mut().unwrap(); for (s, n) in t.slots.iter_mut().zip(&p[1..]) { s.agent = known.iter().position(|a| a.name == *n); }
        } else if ok && p[0] == "F" && p.len() == 3 { let t = v.last_mut().unwrap(); let pts: Option<Vec<(i32, i32)>> = p[2].split(';').take(MAX_STEPS).map(|q| q.split_once(',').and_then(|(x, y)| Some((x.parse::<i32>().ok()?.clamp(LOW, HIGH), y.parse::<i32>().ok()?.clamp(LOW, HIGH))))).collect(); if let (Some(q), Some(s)) = (pts, p[1].parse::<usize>().ok().and_then(|i| t.slots.get_mut(i))) { s.spots = q; }
        } else if ok && p[0] == "P" && p.len() == 2 { let t = v.last_mut().unwrap(); if t.steps.len() < MAX_STEPS { t.steps.push(clean(p[1], 80)); }
        } else if ok && p[0] == "O" && p.len() == 6 {
            let t = v.last_mut().unwrap(); let kind = p[2].chars().next().unwrap_or('?');
            let pts: Option<Vec<(i32, i32)>> = p[4].split(';').take(200).map(|q| q.split_once(',').and_then(|(x, y)| Some((x.parse::<i32>().ok()?.clamp(LOW, HIGH), y.parse::<i32>().ok()?.clamp(LOW, HIGH))))).collect();
            if let (Some(pts), Ok(step), Ok(who)) = (pts, p[1].parse::<usize>(), p[3].parse::<usize>()) { if t.items.len() < MAX_ITEMS && step < MAX_STEPS && who < 6 && KINDS.iter().any(|k| k.0 == kind) && (!matches!(kind, 'W' | 'D' | 'C' | 'L') || pts.len() > 1) { let it = Item { step, kind, who, pts, text: clean(p[5], 40), keep: if p[2].contains('+') { Some(true) } else if p[2].contains('-') { Some(false) } else { None }, foe: p[2].contains('e') || kind == 'E' }; if kind != 'Z' || it.ability().is_some_and(|a| !a.shape.turns() || it.pts.len() > 1) { t.items.push(it); } } }
        } else if ok && p.len() == 3 {
            let t = v.last_mut().unwrap();
            let role = p[0].chars().next().unwrap_or('?');
            if t.slots.len() == 5 || !ROLES.iter().any(|r| r.0 == role) { continue; }
            let m = &maps[t.map];
            let Some(start) = m.node(if t.attack { "Atk" } else { "Def" }) else { continue };
            let (mut route, mut ends, mut good) = (vec![start], vec![], true); let many = p[1].contains('/');
            for leg in p[1].split('/').take(MAX_STEPS) {
                for n in leg.split('>').take(12).filter(|n| !n.is_empty()) { match m.node(n) { Some(k) => { let a = *route.last().unwrap(); if a != k { route.extend_from_slice(&m.path(a, k)[1..]); } } None => good = false } }
                if many { ends.push(route.len() - 1); }
            }
            if good && route.len() <= 60 { t.slots.push(Slot { role, agent: None, route, ends, text: clean(p[2], 90), spots: vec![] }); }
        }
    }
    v.retain(|t| t.slots.len() == 5);
    v
}
fn legs(m: &Map, s: &Slot) -> String {
    // only corners that the shortest way wouldn't find on its own are written down
    let leg = |r: &[usize]| { let (mut keep, mut from) = (vec![], 0); for i in 1..r.len() { if i + 1 == r.len() || m.path(r[from], r[i + 1]) != r[from..=i + 1] { keep.push(m.nodes[r[i]].0.as_str()); from = i; } } keep.join(">") };
    if s.ends.is_empty() { let l = leg(&s.route); return if l.is_empty() { m.nodes[s.route[0]].0.clone() } else { l }; }
    let (mut out, mut a) = (vec![], 0); for &e in &s.ends { out.push(leg(&s.route[a..=e])); a = e; } if out.len() == 1 { out.push(String::new()); } out.join("/")
}
fn body(t: &Tactic, maps: &[Map]) -> String {
    let m = &maps[t.map];
    let mut s = format!("T|{}|{}|{}|{}|{}\n", m.name, if t.attack { "A" } else { "D" }, t.site, t.name, t.idea);
    for x in &t.slots { s += &format!("{}|{}|{}\n", x.role, legs(m, x), x.text); }
    let list = |v: &[(i32, i32)]| v.iter().map(|p| format!("{},{}", p.0, p.1)).collect::<Vec<_>>().join(";");
    for (i, x) in t.slots.iter().enumerate() { if !x.spots.is_empty() { s += &format!("F|{i}|{}\n", list(&x.spots)); } }
    for p in &t.steps { s += &format!("P|{p}\n"); }
    for o in &t.items { s += &format!("O|{}|{}{}{}|{}|{}|{}\n", o.step, o.kind, match o.keep { Some(true) => "+", Some(false) => "-", None => "" }, if o.foe && o.kind != 'E' { "e" } else { "" }, o.who, o.pts.iter().map(|p| format!("{},{}", p.0, p.1)).collect::<Vec<_>>().join(";"), o.text); }
    s
}
/// Letter pairs that turn up in real words of nine languages: one number per first letter, one bit per second.
const PAIRS: &str = "3ffffff.11e4913.31e6f95.3767959.3ffffff.1e4931.11e7dd1.15e7911.3bffdff.104111.11e6911.13cfdff.114f917.33f7fff.3feffff.11ec9b1.100000.37efdff.35ffdf7.35efdb5.3aeffff.124111.1166191.88115.5efd1f.3587919";
fn words(s: &str) -> Vec<String> { s.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect() }
/// Random keys rather than a word. Only judges plain a to z, so other alphabets and accents always pass.
fn mash(w: &str, pairs: &[u32]) -> bool {
    let b = w.as_bytes(); let n = b.len(); if n < 4 || !b.iter().all(|c| c.is_ascii_lowercase()) { return false; } let mut kinds = b.to_vec(); kinds.sort(); kinds.dedup();
    if b.windows(3).any(|t| t[0] == t[1] && t[1] == t[2]) || !b.iter().any(|c| b"aeiouy".contains(c)) || kinds.len() < 3 { return true; }
    let odd = b.windows(2).filter(|t| pairs[(t[0] - 97) as usize] >> (t[1] - 97) & 1 == 0).count(); odd * 4 >= n && (odd > 1 || n < 7)
}
/// What a tactic needs before others see it. Says what to change, or nothing if it's fine. Private tactics can be anything.
pub fn check(t: &Tactic, maps: &[Map]) -> Option<&'static str> { judge(t, maps, PICKY) }
/// Whether a tactic also has to look like a real plan, and not repeat one. Off for now: it stopped good ones. The server has the same switch.
pub const PICKY: bool = false;
fn judge(t: &Tactic, maps: &[Map], strict: bool) -> Option<&'static str> {
    let texts: Vec<&str> = [t.name.as_str()].into_iter().chain(t.slots.iter().map(|s| s.text.as_str())).chain(t.steps.iter().map(|s| s.as_str())).chain(t.items.iter().filter(|i| i.kind == 'X').map(|i| i.text.as_str())).collect();
    if strict && t.name.chars().filter(|c| c.is_alphabetic()).count() < 3 { return Some("Give it a real name."); }
    if strict && t.slots.iter().filter(|s| s.route.len() > 1 || !s.spots.is_empty()).count() < 3 { return Some("At least three players need to go somewhere."); }
    let mut own: Vec<Vec<String>> = t.slots.iter().map(|s| words(&s.text)).filter(|w| w.len() > 1 && !(w.len() < 6 && w[0] == "stay" && w[1] == "near")).collect(); own.sort(); own.dedup();
    if strict && own.len() < 3 { return Some("Send three players to different places, or write them a job."); }
    if texts.iter().any(|s| { let l = s.to_lowercase(); ["://", "www.", ".com", "discord.gg"].iter().any(|x| l.contains(x)) }) { return Some("Links aren't allowed."); }
    let pairs: Vec<u32> = PAIRS.split('.').map(|x| u32::from_str_radix(x, 16).unwrap_or(0)).collect(); let plain = |s: &str| words(s).into_iter().filter(|w| w.len() > 3 && w.bytes().all(|c| c.is_ascii_lowercase())).collect::<Vec<_>>();
    let (mut all, mut bad) = (0, 0); for s in &texts { for w in plain(s) { all += 1; if mash(&w, &pairs) { bad += 1; } } } let name = plain(&t.name);
    if strict && (bad > 1 && bad * 4 >= all || !name.is_empty() && name.iter().all(|w| mash(w, &pairs))) { return Some("Some of the text looks like random letters."); }
    if body(t, maps).len() > 16000 { return Some("It's too big to publish. Erase some drawings."); }
    None
}
fn fnv(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }
/// Two tactics with the same map, side and five jobs are the same plan, whatever they're called.
pub fn twin(t: &Tactic, maps: &[Map]) -> u64 { fnv(&format!("{}|{}|{}", maps[t.map].name, if t.attack { "A" } else { "D" }, t.slots.iter().map(|s| words(&s.text).concat()).collect::<Vec<_>>().join("|"))) }
/// What gets shared.
pub fn write_tactic(t: &Tactic, maps: &[Map]) -> String { let mut s = body(t, maps); if t.slots.iter().any(|s| s.agent.is_some()) { let a = agents(); s += "A"; for x in &t.slots { s += "|"; s += x.agent.map_or("-", |i| a[i].name); } s += "\n"; } if t.tag > 0 || !t.author.is_empty() { s += &format!("Q|{}|{}\n", t.tag, t.author); } s }
/// What is kept on this PC: the same, plus whether it's public.
pub fn write_local(t: &Tactic, maps: &[Map]) -> String { write_tactic(t, maps) + if t.public { "V|1\n" } else { "" } }

pub fn step_count(t: &Tactic) -> usize { t.steps.len().max(t.slots.iter().map(|s| s.ends.len().max(s.spots.len())).max().unwrap_or(0)).max(t.items.iter().map(|i| i.step + 1).max().unwrap_or(0)).clamp(if t.slots.iter().all(|s| s.ends.is_empty() && s.spots.is_empty()) { 2 } else { 1 }, MAX_STEPS) }
/// Index on the route where the player stands at the end of each step.
pub fn stops(s: &Slot, n: usize) -> Vec<usize> {
    let l = s.route.len() - 1;
    if s.ends.is_empty() { return (0..n).map(|i| if i == 0 && l > 2 { l - 1 } else { l }).collect(); }
    (0..n).map(|i| s.ends.get(i).copied().unwrap_or(*s.ends.last().unwrap()).min(l)).collect()
}
/// Drops spikes and doubled points, then rounds the corners.
fn tidy(mut v: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    let mut i = 1; while i + 1 < v.len() { let (a, b, c) = (v[i - 1], v[i], v[i + 1]); let (p, q) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1)); let l = far(a, b) * far(b, c); if l < 0.5 || (p.0 * q.0 + p.1 * q.1) / l < -0.8 { v.remove(i); i = i.saturating_sub(1).max(1); } else { i += 1; } } soften(&v, 20.0)
}
/// Rounds each corner, never by more than `r`, so the line stays in its corridor.
fn soften(v: &[(f32, f32)], r: f32) -> Vec<(f32, f32)> {
    if v.len() < 3 { return v.to_vec(); } let mut o = vec![v[0]]; let to = |a: (f32, f32), b: (f32, f32), d: f32| { let l = far(a, b).max(0.01); let q = (d / l).min(0.5); (a.0 + (b.0 - a.0) * q, a.1 + (b.1 - a.1) * q) };
    for w in v.windows(3) { let (a, c) = (to(w[1], w[0], r), to(w[1], w[2], r)); for i in 0..=4 { let t = i as f32 / 4.0; let u = 1.0 - t; o.push((u * u * a.0 + 2.0 * u * t * w[1].0 + t * t * c.0, u * u * a.1 + 2.0 * u * t * w[1].1 + t * t * c.1)); } } o.push(v[v.len() - 1]); o
}
pub const FLOOR: u32 = 0x0F2A38; pub const EDGE: u32 = 0x4FE0D8; pub const SITE: u32 = 0x12504E;
pub fn mix(a: u32, b: u32, t: f32) -> u32 { let t = t.clamp(0.0, 1.0); [16, 8, 0].iter().fold(0, |o, &s| { let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32); o | ((x + (y - x) * t).round() as u32) << s }) }
/// Redraws the official minimap in the app's colours: dark floor, bright edges, green sites. Edges get a little thicker. Pixels are ARGB.
pub fn neon(px: &mut [u32], w: usize) {
    let h = px.len() / w; let ch = |p: u32| ((p >> 16 & 255) as i32, (p >> 8 & 255) as i32, (p & 255) as i32, (p >> 24) as i32);
    let edge: Vec<u8> = px.iter().map(|&p| { let (r, g, b, a) = ch(p); if g - r > 60 { return 0; } ((((r + g + b) / 3 - 168) * 255 / 45).clamp(0, 255) * a / 255) as u8 }).collect();
    for y in 0..h { for x in 0..w { let i = y * w + x; let (r, g, b, a) = ch(px[i]); let at = |dx: i32, dy: i32| { let (x, y) = (x as i32 + dx, y as i32 + dy); if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { 0.0 } else { edge[y as usize * w + x as usize] as f32 / 255.0 } };
        let e = at(0, 0).max(0.9 * at(1, 0).max(at(-1, 0)).max(at(0, 1)).max(at(0, -1))).max(0.45 * at(1, 1).max(at(-1, -1)).max(at(1, -1)).max(at(-1, 1)));
        let base = if g - r > 60 { 0x1C8F88 } else if r - b > 18 && g - b > 18 { SITE } else { mix(FLOOR, 0x2B5468, ((r + g + b) / 3 - 120) as f32 / 90.0) };
        px[i] = (a.max((e * 255.0) as i32) as u32) << 24 | mix(base, EDGE, e); } }
}
/// 0 to 1 with a soft start and stop.
pub fn ease(f: f32) -> f32 { let f = f.clamp(0.0, 1.0); f * f * (3.0 - 2.0 * f) }
/// How far along this step's walk a player is. The arrow draws first, then the player follows it.
pub fn walked(f: f32) -> f32 { ease((f - 0.24) / 0.56) }
/// The part of a line between two distances.
pub fn part(v: &[(f32, f32)], a: f32, b: f32) -> Vec<(f32, f32)> {
    let mut o = vec![]; let mut at = 0.0; for w in v.windows(2) { let l = far(w[0], w[1]); let p = |d: f32| { let q = (d / l.max(0.001)).clamp(0.0, 1.0); (w[0].0 + (w[1].0 - w[0].0) * q, w[0].1 + (w[1].1 - w[0].1) * q) }; if at + l >= a && at <= b { if o.is_empty() { o.push(p(a - at)); } o.push(p(b - at)); } at += l; } o
}
/// The way from any point to any other, along the map's corridors.
pub fn way(m: &Map, a: (i32, i32), b: (i32, i32)) -> Vec<(f32, f32)> {
    type Key = (usize, (i32, i32), (i32, i32)); thread_local! { static SEEN: std::cell::RefCell<HashMap<Key, Vec<(f32, f32)>>> = Default::default(); }
    let key = (m.nodes.as_ptr() as usize, a, b); if let Some(v) = SEEN.with(|s| s.borrow().get(&key).cloned()) { return v; }
    let v = find_way(m, (a.0 as f32, a.1 as f32), (b.0 as f32, b.1 as f32)); SEEN.with(|s| { let mut s = s.borrow_mut(); if s.len() > 800 { s.clear(); } s.insert(key, v.clone()); }); v
}
fn find_way(m: &Map, a: (f32, f32), b: (f32, f32)) -> Vec<(f32, f32)> {
    let direct = vec![a, b]; let air = far(a, b); if air < 48.0 || m.edges.is_empty() { return direct; }
    // the nearest place on any corridor: which one, and how far along it
    let on = |p: (f32, f32)| { let mut best = (f32::MAX, 0, 0.0); for (i, &(u, v)) in m.edges.iter().enumerate() { let mut at = 0.0; for w in m.walk(u, v).windows(2) { let l = far(w[0], w[1]); let t = if l > 0.0 { (((p.0 - w[0].0) * (w[1].0 - w[0].0) + (p.1 - w[0].1) * (w[1].1 - w[0].1)) / l / l).clamp(0.0, 1.0) } else { 0.0 }; let q = (w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t); let d = far(p, q); if d < best.0 { best = (d, i, at + l * t); } at += l; } } best };
    let ((_, ea, pa), (_, eb, pb)) = (on(a), on(b)); let walk = |e: usize| m.walk(m.edges[e].0, m.edges[e].1); let (wa, wb) = (walk(ea), walk(eb)); let (la, lb) = (length(&wa), length(&wb)); let back = |mut v: Vec<(f32, f32)>| { v.reverse(); v };
    let mut out = vec![a]; if ea == eb { out.extend(if pa <= pb { part(&wa, pa, pb) } else { back(part(&wa, pb, pa)) }); } else {
        let n = m.nodes.len(); let (mut d, mut from, mut done) = (vec![f32::MAX; n], vec![usize::MAX; n], vec![false; n]); d[m.edges[ea].0] = pa; d[m.edges[ea].1] = la - pa; let size: Vec<f32> = (0..m.edges.len()).map(|e| length(&walk(e))).collect();
        while let Some(u) = (0..n).filter(|&i| !done[i] && d[i] < f32::MAX).min_by(|&x, &y| d[x].total_cmp(&d[y])) { done[u] = true; for (e, &(x, y)) in m.edges.iter().enumerate() { let v = if x == u { y } else if y == u { x } else { continue }; let q = d[u] + size[e]; if q < d[v] { d[v] = q; from[v] = u; } } }
        let (x, y) = m.edges[eb]; let end = if d[x] + pb <= d[y] + lb - pb { x } else { y }; if d[end] == f32::MAX { return direct; } let mut r = vec![end]; while from[*r.last().unwrap()] != usize::MAX && r.len() < n { r.push(from[*r.last().unwrap()]); } r.reverse();
        out.extend(if r[0] == m.edges[ea].0 { back(part(&wa, 0.0, pa)) } else { part(&wa, pa, la) }); for w in r.windows(2) { out.extend(m.walk(w[0], w[1])); } out.extend(if end == x { part(&wb, 0.0, pb) } else { back(part(&wb, pb, lb)) });
    } out.push(b); let v = tidy(out); if air < 130.0 && length(&v) > air * 2.6 { direct } else { v }
}
/// Everything a player walks in a plan, as one line.
pub fn whole(m: &Map, s: &Slot, n: usize) -> Vec<(f32, f32)> { if s.spots.is_empty() { return m.line(&s.route); } let mut v = vec![m.at(s.route[0])]; for k in 0..n { if let Some(l) = leg(m, s, n, k) { v.extend(&l[1..]); } } v }
/// This step's walk for one player, if there is one.
pub fn leg(m: &Map, s: &Slot, n: usize, step: usize) -> Option<Vec<(f32, f32)>> {
    if !s.spots.is_empty() { let home = m.nodes[s.route[0]].clone(); let at = |k: usize| s.spots[k.min(s.spots.len() - 1)]; let a = if step == 0 { (home.1, home.2) } else { at(step - 1) }; let b = at(step); return (a != b).then(|| way(m, a, b)); }
    let st = stops(s, n); let a = if step == 0 { 0 } else { st[step - 1] }; let b = st[step]; if b > a { Some(m.line(&s.route[a..=b])) } else { None }
}
/// Where the camera looks: the middle and how much closer than the whole map. It frames whatever happens in the step.
pub fn camera(m: &Map, t: &Tactic, items: &[Item], n: usize, time: f32) -> ((f32, f32), f32) {
    let b = m.bounds; let full = (((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0), 1.0); let span = (b[2] - b[0]).max(b[3] - b[1]) + 24.0;
    let shot = |k: usize| { let mut v: Vec<(f32, f32)> = t.slots.iter().filter_map(|s| leg(m, s, n, k)).flatten().collect(); v.extend(items.iter().filter(|i| i.step == k).flat_map(|i| i.pts.iter().map(|p| (p.0 as f32, p.1 as f32)))); if v.is_empty() { return full; }
        let (mut lo, mut hi) = (v[0], v[0]); for p in v { lo = (lo.0.min(p.0), lo.1.min(p.1)); hi = (hi.0.max(p.0), hi.1.max(p.1)); } let z = (span / ((hi.0 - lo.0).max(hi.1 - lo.1) + 190.0)).min(1.75); if z < 1.12 { full } else { (((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0), z) } };
    let k = (time.max(0.0) as usize).min(n - 1); let (from, to, f) = if time >= n as f32 { (shot(n - 1), full, (time - n as f32) / TAIL) } else { (if k == 0 { full } else { shot(k - 1) }, shot(k), (time - k as f32) / 0.3) }; let f = ease(f);
    let z = from.1 + (to.1 - from.1) * f; let c = (from.0.0 + (to.0.0 - from.0.0) * f, from.0.1 + (to.0.1 - from.0.1) * f); let give = span / 2.0 * (1.0 - 1.0 / z); ((c.0.clamp(full.0.0 - give, full.0.0 + give), c.1.clamp(full.0.1 - give, full.0.1 + give)), z)
}
/// A short look at the whole map after the last step, counted in steps.
pub const TAIL: f32 = 0.3;
/// What a step is called on screen.
pub fn step_text(t: &Tactic, k: usize) -> String { match t.steps.get(k) { Some(s) if !s.trim().is_empty() => s.clone(), _ if !t.steps.is_empty() => t.idea.clone(), _ => match (k, t.attack) { (0, true) => "Take position and get information.", (0, false) => "Set up and listen.", (1, true) => "Use utility and go together.", _ => "React as a team." }.into() } }
fn far(a: (f32, f32), b: (f32, f32)) -> f32 { ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt() }
pub fn length(v: &[(f32, f32)]) -> f32 { v.windows(2).map(|w| far(w[0], w[1])).sum() }
/// The first part of a line, cut at a distance.
pub fn cut(v: &[(f32, f32)], mut left: f32) -> Vec<(f32, f32)> {
    let mut o = vec![v[0]]; for w in v.windows(2) { let l = far(w[0], w[1]); if left >= l { o.push(w[1]); left -= l; } else { let q = left / l.max(0.01); o.push((w[0].0 + (w[1].0 - w[0].0) * q, w[0].1 + (w[1].1 - w[0].1) * q)); break; } } o
}
/// Everything a player has walked up to a moment, counted in steps (1.5 = halfway through step two).
pub fn trail(m: &Map, s: &Slot, n: usize, time: f32) -> Vec<(f32, f32)> {
    let st = stops(s, n); let k = (time.max(0.0) as usize).min(n - 1); let f = walked(time - k as f32);
    if !s.spots.is_empty() { let mut v = vec![m.at(s.route[0])]; for i in 0..k { if let Some(l) = leg(m, s, n, i) { v.extend(&l[1..]); } } if let Some(l) = leg(m, s, n, k) { v.extend(&cut(&l, length(&l) * f)[1..]); } return v; }
    let (a, b) = (if k == 0 { 0 } else { st[k - 1] }, st[k].max(if k == 0 { 0 } else { st[k - 1] })); let mut v = vec![m.at(s.route[0])]; let mut from = 0;
    for &e in &st[..k] { if e > from { v.extend(&m.line(&s.route[from..=e])[1..]); from = e; } }
    if b > a { let l = m.line(&s.route[a..=b]); v.extend(&cut(&l, length(&l) * f)[1..]); } v
}
/// Where a player is at that moment.
pub fn position(m: &Map, s: &Slot, n: usize, time: f32) -> (f32, f32) { *trail(m, s, n, time).last().unwrap() }
/// Places the abilities that a written plan talks about, so built-in plans show their smokes and traps too.
pub fn from_words(t: &Tactic, m: &Map) -> Vec<Item> {
    let mut out = vec![];
    for (who, s) in t.slots.iter().enumerate() {
        let last = &m.nodes[*s.route.last().unwrap()].0; let near = if last.len() > 2 && last.as_bytes()[1] == b' ' { &last[..1] } else { t.site.as_str() };
        for part in s.text.split(['.', ',']) { let l = part.to_lowercase();
            for (word, kind, step, max) in [("smoke ", 'S', 1, 2), ("trap ", 'T', 0, 2), ("scan ", 'R', 0, 1), ("recon ", 'R', 0, 1), ("flash ", 'F', 1, 1)] {
                let Some(at) = l.find(word) else { continue }; if kind == 'S' && l.contains("save smoke") { continue; }
                let mut rest = format!(" {} ", part[at + word.len()..].trim()); let mut hit: Vec<(usize, usize)> = vec![];
                for (i, n) in m.nodes.iter().enumerate() { if let Some(p) = rest.find(&format!(" {} ", n.0)) { hit.push((p, i)); rest.replace_range(p + 1..p + 1 + n.0.len(), &"_".repeat(n.0.len())); } }
                let site = if t.site == "Mid" { near } else { t.site.as_str() }; let sides: Vec<&str> = if kind == 'T' { vec![near] } else if near == site { vec![site, "Mid"] } else { vec![site, near, "Mid"] };
                for side in sides { for (i, n) in m.nodes.iter().enumerate() { if let Some(r) = n.0.strip_prefix(side).and_then(|r| r.strip_prefix(' ')) { let q = if r == "Site" { rest.find(" site ") } else { rest.find(&format!(" {r} ")) }; if let Some(p) = q { hit.push((p, i)); let w = r.len(); rest.replace_range(p + 1..p + 1 + w, &"_".repeat(w)); } } } }
                hit.sort(); for (_, i) in hit.into_iter().take(max) { if !out.iter().any(|o: &Item| o.kind == kind && o.pts[0] == (m.nodes[i].1, m.nodes[i].2)) { out.push(Item { step, kind, who, pts: vec![(m.nodes[i].1, m.nodes[i].2)], text: String::new(), keep: None, foe: false }); } }
                break;
            }
        }
    }
    out
}
/// Same plan, same number on every PC, whoever made it.
pub fn id(t: &Tactic, maps: &[Map]) -> u64 { body(t, maps).bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }

/// Which player takes which job. Returns (job for each player, fit 0-100).
pub fn assign(t: &Tactic, roles: &[char; 5]) -> ([usize; 5], i32) { assign_team(t, roles, None) }
/// The same, but a player whose agent the tactic asks for gets that job.
pub fn assign_team(t: &Tactic, roles: &[char; 5], team: Option<&[usize; 5]>) -> ([usize; 5], i32) {
    fn worth(have: char, want: char) -> i32 { match (want, have) { (a, b) if a == b => 20, ('X', 'E') => 18, ('X', _) => 15, ('C', _) => 0, ('I', 'E') => 10, ('S', 'C') => 10, ('E', 'I') => 10, _ => 6 } }
    let (mut best, mut fit, mut out) = (-1, 0, [0, 1, 2, 3, 4]);
    let mut p = [0usize, 1, 2, 3, 4];
    fn go(k: usize, p: &mut [usize; 5], f: &mut dyn FnMut(&[usize; 5])) { if k == 5 { f(p); return; } for i in k..5 { p.swap(k, i); go(k + 1, p, f); p.swap(k, i); } }
    go(0, &mut p, &mut |p| { let w: i32 = (0..5).map(|i| worth(roles[i], t.slots[p[i]].role)).sum(); let s = w + (0..5).filter(|&i| team.is_some_and(|g| t.slots[p[i]].agent == Some(g[i]))).count() as i32 * 25; if s > best { best = s; fit = w; out = *p; } });
    (out, (fit * 100 / 98).min(100))
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Rate { pub up: u32, pub down: u32 }
#[derive(Default)]
pub struct Ratings { pub mine: HashMap<u64, Rate>, pub others: HashMap<u32, HashMap<u64, Rate>> }
impl Ratings {
    pub fn total(&self, id: u64) -> Rate {
        let mut r = self.mine.get(&id).copied().unwrap_or_default();
        for p in self.others.values() { if let Some(x) = p.get(&id) { r.up += x.up; r.down += x.down; } }
        r
    }
    pub fn write(map: &HashMap<u64, Rate>, who: u32) -> String { let mut v: Vec<_> = map.iter().collect(); v.sort_by_key(|x| x.0); let mut s = format!("W|{who:08x}\n"); for (k, r) in v { s += &format!("V|{k:016x}|{}|{}\n", r.up, r.down); } s }
    pub fn read(s: &str) -> Vec<(u32, HashMap<u64, Rate>)> {
        let mut v: Vec<(u32, HashMap<u64, Rate>)> = vec![];
        for l in s.lines() { let p: Vec<&str> = l.trim_end().split('|').collect();
            if p[0] == "W" && p.len() == 2 { if let Ok(w) = u32::from_str_radix(p[1], 16) { v.push((w, HashMap::new())); } }
            else if p[0] == "V" && p.len() == 4 { if let (Some(l), Ok(k), Ok(u), Ok(d)) = (v.last_mut(), u64::from_str_radix(p[1], 16), p[2].parse::<u32>(), p[3].parse::<u32>()) { l.1.insert(k, Rate { up: u.min(500), down: d.min(500) }); } } }
        v
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Round { pub tactic: u64, pub name: String, pub site: String, pub attack: bool, pub won: bool, pub why: usize, pub first: usize } // why, first: 0 = not set
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Game { pub map: usize, pub agents: [usize; 5], pub me: usize, pub first_attack: bool, pub rounds: Vec<Round> }
impl Game {
    pub fn score(&self) -> (usize, usize) { let w = self.rounds.iter().filter(|r| r.won).count(); (w, self.rounds.len() - w) }
    /// Sides swap after round 12, then every round in overtime.
    pub fn attacking(&self) -> bool { let n = self.rounds.len(); let flip = if n < 12 { false } else if n < 24 { true } else { n % 2 == 1 }; self.first_attack != flip }
    /// Sets the score right when a round was missed. Rounds added this way don't rate any plan.
    pub fn fix(&mut self, won: bool, more: bool) -> Option<Round> {
        if more { if !self.over() { let attack = self.attacking(); self.rounds.push(Round { tactic: 0, name: "Not marked".into(), site: "Mid".into(), attack, won, why: 0, first: 0 }); } return None; }
        let i = self.rounds.iter().rposition(|r| r.won == won)?; let gone = self.rounds.remove(i); for k in i..self.rounds.len() { let g = Game { rounds: self.rounds[..k].to_vec(), ..self.clone() }; self.rounds[k].attack = g.attacking(); } Some(gone)
    }
    pub fn over(&self) -> bool { let (w, l) = self.score(); w.max(l) >= 13 && w.abs_diff(l) >= 2 }
}

/// Best three plans for the coming round, as (tactic index, fit).
pub fn suggest(ts: &[Tactic], ids: &[u64], g: &Game, roles: &[char; 5], rt: &Ratings, maps: &[Map]) -> Vec<(usize, i32)> {
    let atk = g.attacking();
    let mut v: Vec<(i32, usize, i32)> = ts.iter().enumerate().filter(|(_, t)| t.map == g.map && t.attack == atk).map(|(i, t)| {
        let suits = plan::taste(t, &maps[t.map], &g.agents); let fit = (assign(t, roles).1 * 7 / 10 + suits + pro::worth(&maps[t.map].name, t.attack, &t.site)).clamp(20, 99); let moment = plan::moment(t, g);
        let r = rt.total(ids[i]);
        let mut s = fit + moment + ((r.up + 2) as i32 * 100 / (r.up + r.down + 4) as i32 - 50);
        for (ago, x) in g.rounds.iter().rev().filter(|x| x.attack == atk).take(4).enumerate() {
            if x.tactic == ids[i] { s -= 40 - ago as i32 * 8; }                     // don't be predictable
            if ago == 0 && x.site == t.site { s += if x.won { -6 } else { -18 }; }  // lost there: look elsewhere
        }
        (s, i, fit)
    }).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    v.into_iter().take(3).map(|x| (x.1, x.2)).collect()
}
pub fn between_rounds(g: &Game, next: &Tactic) -> String {
    let atk = g.attacking();
    match g.rounds.last() {
        None => "First round. Pick a plan your team agrees on.".into(),
        Some(r) if r.attack != atk => format!("New side. You're {} now.", if atk { "attacking" } else { "defending" }),
        Some(r) if r.won && r.name == next.name => format!("{} won last round. They may expect it again.", r.name),
        Some(r) if r.won => format!("{} worked. A change keeps them guessing.", r.name),
        Some(r) if r.site != next.site => format!("{} lost last round. This looks at {} instead.", r.name, place(&next.site)),
        Some(r) => format!("{} lost last round. Same area, different approach.", r.name),
    }
}
fn place(s: &str) -> String { if s == "Mid" { "Mid".into() } else { format!("{s} site") } }

pub const WHY: [(&str, &str); 10] = [
    ("Not set", ""),
    ("Lurk died early", "The lurk moved before the main group made noise, so the enemy was free to look for it. Start the lurk only after first contact."),
    ("Lurk came too late", "The fight was over before the lurk arrived. Move closer early, then wait for the call, so the last step takes two seconds."),
    ("Entry not traded", "The first player went in alone. Keep the second player within two seconds, already looking at the same angle."),
    ("Smokes late or missing", "The push crossed open angles. Count down the smokes out loud and nobody crosses until they land."),
    ("Lost Mid", "Losing Mid opened both sites. Give Mid two players for the first 20 seconds, or block it and play back."),
    ("Got flanked", "Nobody watched behind. Leave one trap or one player on the flank until the spike is planted."),
    ("Bad post-plant", "The plant was good but the positions weren't. Agree on two crossfires before planting, and don't peek while time helps you."),
    ("Retake too slow", "Defenders arrived one by one. Wait for three players, use all utility together, and go on one call."),
    ("Lost the duels", "The plan was fine and the aim fights went the other way. Use one more flash or recon before the first peek."),
];
pub fn brief_round(r: &Round, who: &str) -> String {
    if r.won { return "You won this one. The plan got a good rating.".into(); }
    let mut s = String::new();
    if r.first > 0 { s += &format!("{who} fell first. "); }
    s + if r.why == 0 { "Pick what went wrong to get a tip." } else { WHY[r.why].1 }
}
/// The short brief after a game.
pub fn brief_game(g: &Game, who: &dyn Fn(usize) -> String) -> Vec<String> {
    let mut out = vec![];
    if g.rounds.is_empty() { return out; }
    let side = |a: bool| { let v: Vec<_> = g.rounds.iter().filter(|r| r.attack == a).collect(); (v.iter().filter(|r| r.won).count(), v.len()) };
    let ((aw, an), (dw, dn)) = (side(true), side(false));
    out.push(format!("Attack: {aw} of {an} won. Defence: {dw} of {dn} won."));
    let mut by: HashMap<&str, (i32, i32)> = HashMap::new();
    for r in &g.rounds { let e = by.entry(&r.name).or_default(); if r.won { e.0 += 1 } else { e.1 += 1 } }
    let mut v: Vec<_> = by.into_iter().collect(); v.sort_by_key(|x| (-(x.1 .0 - x.1 .1), x.0));
    if let Some((n, (w, l))) = v.first().filter(|x| x.1 .0 > x.1 .1) { out.push(format!("Best plan: {n} ({w} won, {l} lost).")); }
    if let Some((n, (w, l))) = v.last().filter(|x| x.1 .1 > x.1 .0 && x.1 .1 > 1) { out.push(format!("Drop or change: {n} ({w} won, {l} lost).")); }
    let lost: Vec<_> = g.rounds.iter().filter(|r| !r.won).collect();
    let mut c = [0; 10]; for r in &lost { c[r.why] += 1; }
    if let Some((i, n)) = (1..10).map(|i| (i, c[i])).max_by_key(|x| (x.1, 10 - x.0)).filter(|x| x.1 > 0) { out.push(format!("Main problem: {}, {} of {} lost rounds.", WHY[i].0.to_lowercase(), n, lost.len())); out.push(format!("Next game: {}", WHY[i].1.split_once(". ").map_or("", |x| x.1))); }
    let mut f = [0; 6]; for r in &lost { f[r.first] += 1; }
    if let Some(i) = (1..6).max_by_key(|&i| f[i]).filter(|&i| f[i] > 1) { out.push(format!("{} fell first in {} lost rounds. Give that job more support.", who(i - 1), f[i])); }
    if c[0] == lost.len() && !lost.is_empty() { out.push("Mark why rounds were lost to get advice here.".into()); }
    out
}

pub fn write_games(gs: &[Game], maps: &[Map]) -> String {
    let mut s = String::new();
    for g in gs { s += &format!("G|{}|{}|{}|{}\n", maps[g.map].name, g.agents.map(|a| a.to_string()).join(","), g.me, g.first_attack as u8);
        for r in &g.rounds { s += &format!("R|{:016x}|{}|{}|{}|{}|{}|{}\n", r.tactic, r.name, r.site, r.attack as u8, r.won as u8, r.why, r.first); } }
    s
}
pub fn read_games(s: &str, maps: &[Map], nagents: usize) -> Vec<Game> {
    let mut v: Vec<Game> = vec![]; let mut ok = false;
    for l in s.lines() { let p: Vec<&str> = l.trim_end().split('|').collect();
        if p[0] == "G" && p.len() == 5 {
            let a: Vec<usize> = p[2].split(',').filter_map(|x| x.parse().ok()).filter(|&x| x < nagents).collect();
            ok = false;
            if let (Some(map), Ok(agents)) = (maps.iter().position(|m| m.name == p[1]), <[usize; 5]>::try_from(a)) { v.push(Game { map, agents, me: p[3].parse().unwrap_or(0).min(4), first_attack: p[4] == "1", rounds: vec![] }); ok = true; }
        } else if ok && p[0] == "R" && p.len() == 8 { if let Ok(tactic) = u64::from_str_radix(p[1], 16) { v.last_mut().unwrap().rounds.push(Round { tactic, name: p[2].into(), site: p[3].into(), attack: p[4] == "1", won: p[5] == "1", why: p[6].parse().unwrap_or(0).min(9), first: p[7].parse().unwrap_or(0).min(5) }); } } }
    v
}

const B: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
pub fn encode(kind: char, s: &str) -> String {
    let mut o = format!("CT{kind}1."); 
    for c in s.as_bytes().chunks(3) { let v = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32; for i in 0..=c.len() { o.push(B[(v >> (18 - 6 * i) & 63) as usize] as char); } }
    o
}
pub fn decode(s: &str) -> Option<(char, String)> {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).take(60000).collect();
    let rest = s.strip_prefix("CT")?; let kind = rest.chars().next()?; let body = rest.get(1..)?.strip_prefix("1.")?;
    let (mut o, mut v, mut n) = (vec![], 0u32, 0);
    for c in body.bytes() { v = v << 6 | B.iter().position(|&x| x == c)? as u32; n += 6; if n >= 8 { n -= 8; o.push((v >> n) as u8); v &= (1 << n) - 1; } }
    Some((kind, String::from_utf8(o).ok()?))
}

// ---- updates ----
pub fn sha256(s: &[u8]) -> String {
    const K: [u32; 64] = [0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2];
    let mut h: [u32; 8] = [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19]; let mut m = s.to_vec(); let bits = (m.len() as u64) * 8; m.push(0x80); while m.len() % 64 != 56 { m.push(0) } m.extend(bits.to_be_bytes());
    for c in m.chunks(64) { let mut w = [0u32; 64]; for i in 0..16 { w[i] = u32::from_be_bytes(c[i * 4..i * 4 + 4].try_into().unwrap()); } for i in 16..64 { let a = w[i - 15]; let b = w[i - 2]; w[i] = w[i - 16].wrapping_add(a.rotate_right(7) ^ a.rotate_right(18) ^ a >> 3).wrapping_add(w[i - 7]).wrapping_add(b.rotate_right(17) ^ b.rotate_right(19) ^ b >> 10); }
        let mut v = h; for i in 0..64 { let t = v[7].wrapping_add(v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25)).wrapping_add(v[4] & v[5] ^ !v[4] & v[6]).wrapping_add(K[i]).wrapping_add(w[i]); let u = (v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22)).wrapping_add(v[0] & v[1] ^ v[0] & v[2] ^ v[1] & v[2]); v = [t.wrapping_add(u), v[0], v[1], v[2], v[3].wrapping_add(t), v[4], v[5], v[6]]; } for i in 0..8 { h[i] = h[i].wrapping_add(v[i]); } }
    h.iter().map(|x| format!("{x:08x}")).collect()
}
/// "3.8.10" is newer than "3.8.9".
pub fn newer(a: &str, b: &str) -> bool { let v = |s: &str| { let p: Vec<u32> = s.split('.').map(|x| x.parse().unwrap_or(0)).collect(); [p.first().copied().unwrap_or(0), p.get(1).copied().unwrap_or(0), p.get(2).copied().unwrap_or(0)] }; v(a) > v(b) }
/// The newest version and the SHA-256 of its CusterTactics.exe, from what GitHub says about the latest release. Nothing if the file isn't there yet.
pub fn release(s: &str) -> Option<(String, String)> {
    let word = |s: &str, k: &str| -> Option<String> { let r = s.split_once(&format!("\"{k}\""))?.1.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?; Some(r.split('"').next()?.into()) };
    let v: String = word(s, "tag_name")?.strip_prefix('v')?.into(); if v.len() > 12 || v.split('.').count() != 3 || !v.split('.').all(|x| !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit())) { return None; }
    let all = s.split_once("\"assets\"")?.1; let all = all.split("\"tarball_url\"").next()?; let one = all.split("\"node_id\"").find(|a| word(a, "name").as_deref() == Some("CusterTactics.exe"))?;
    // the uploader has a node_id too, so the rest of this file's facts can be in the next piece
    let rest = &all[all.find(one)?..]; let h: String = word(rest, "digest")?.strip_prefix("sha256:")?.to_lowercase(); if h.len() != 64 || !h.bytes().all(|c| c.is_ascii_hexdigit()) { return None; } Some((v, h))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lib() -> (Vec<Map>, Vec<Tactic>, Vec<u64>) { let m = maps(); let t = parse_tactics(include_str!("tactics.txt"), &m, Origin::BuiltIn); let i = t.iter().map(|x| id(x, &m)).collect(); (m, t, i) }
    fn rolesof(names: [&str; 5]) -> [char; 5] { let a = agents(); names.map(|n| a.iter().find(|x| x.name == n).unwrap().role) }
    #[test] fn updates_are_read_right() {
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"); assert!(newer("3.8.10", "3.8.9") && newer("4.0.0", "3.9.9") && !newer("3.8.3", "3.8.3") && !newer("3.8.2", "3.8.3"));
        let h = "a1".repeat(32); let up = r#""uploader": {"login": "bot", "node_id": "M1", "type": "Bot"}"#; let j = |f: &str| format!("{{\n \"author\": {{\"node_id\": \"x\"}}, \"tag_name\": \"v3.9.0\",\n \"name\": \"Custer\", \"assets\": [ {f} ],\n \"tarball_url\": \"t\", \"body\": \"\\\"digest\\\": \\\"sha256:0\\\"\"}}");
        let file = |n: &str, h: &str| format!("{{\"id\": 1, \"node_id\": \"R\", \"name\": \"{n}\", {up}, \"digest\": \"sha256:{h}\"}}"); assert_eq!(release(&j(&file("CusterTactics.exe", &h))), Some(("3.9.0".into(), h.clone())));
        assert_eq!(release(&j(&(file("notes.txt", &"b2".repeat(32)) + "," + &file("CusterTactics.exe", &h)))).unwrap().1, h); for bad in [j(""), j(&file("other.exe", &h)), j(&file("CusterTactics.exe", "12")), String::new(), j(&file("CusterTactics.exe", &h)).replace("v3.9.0", "v3/../9.0")] { assert_eq!(release(&bad), None); }
    }
    #[test] fn spam_stays_private() {
        let m = maps(); let ts = parse_tactics(include_str!("tactics.txt"), &m, Origin::BuiltIn); for t in &ts { assert_eq!(judge(t, &m, true), None, "{}", t.name); } let mut seen: Vec<u64> = ts.iter().map(|t| twin(t, &m)).collect(); seen.sort(); seen.dedup(); assert_eq!(seen.len(), ts.len());
        let with = |f: &dyn Fn(&mut Tactic)| { let mut t = ts[0].clone(); f(&mut t); judge(&t, &m, true) };
        assert!(with(&|t| t.name = "a".into()).is_some()); assert!(with(&|t| t.name = "lkjsdf".into()).is_some()); assert!(with(&|t| for s in &mut t.slots { s.text = "asdf kjhsdf qwlkj".into(); }).is_some()); assert!(with(&|t| for s in &mut t.slots { s.text = "Hold the site".into(); }).is_some()); assert!(with(&|t| for s in &mut t.slots { s.route.truncate(1); }).is_some()); assert!(with(&|t| t.name = "Join discord.gg/x".into()).is_some());
        for (i, j) in ["ادخل من اليمين", "Entra por el medio", "Tiens le site avec Omen", "B'ye gir", "Smoke CT"].iter().enumerate() { let mut t = ts[0].clone(); t.slots[i].text = j.to_string(); assert_eq!(judge(&t, &m, true), None, "{j}"); } assert_eq!(with(&|t| t.name = "خطة الفأر".into()), None); assert_eq!(with(&|t| t.name = "Yalla B rush".into()), None);
        let mut c = ts[0].clone(); c.name = "Stolen".into(); assert_eq!(twin(&c, &m), twin(&ts[0], &m)); assert_ne!(id(&c, &m), id(&ts[0], &m));
    }
    /// For cloudflare/build.py
    #[test] #[ignore] fn twins() { let m = maps(); for t in parse_tactics(include_str!("tactics.txt"), &m, Origin::BuiltIn) { println!("@{:08x}", twin(&t, &m) as u32); } }
    #[test] fn library_is_complete() {
        let (m, t, i) = lib();
        assert_eq!((m.len(), t.len(), agents().len()), (13, 111, 30));
        for k in 0..13 { assert!(t.iter().filter(|x| x.map == k && x.attack).count() >= 4); assert!(t.iter().filter(|x| x.map == k && !x.attack).count() >= 3); }
        let mut u = i.clone(); u.sort(); u.dedup(); assert_eq!(u.len(), 111);
        for x in &t { let mut r: Vec<char> = x.slots.iter().map(|s| s.role).collect(); r.sort(); assert_eq!(r, ['C', 'E', 'I', 'S', 'X'], "{}", x.name);
            for s in &x.slots { assert!(s.text.len() <= 72, "long: {}", s.text); for w in s.route.windows(2) { assert!(m[x.map].edges.iter().any(|&(a, b)| (a, b) == (w[0], w[1]) || (b, a) == (w[0], w[1]))); } } }
    }
    #[test] fn codes_round_trip_and_reject_junk() {
        let (m, t, i) = lib();
        for (x, k) in t.iter().zip(&i) { let (c, s) = decode(&encode('T', &write_tactic(x, &m))).unwrap(); assert_eq!(c, 'T'); let y = parse_tactics(&s, &m, Origin::BuiltIn); assert_eq!(y.len(), 1); assert_eq!(&y[0], x); assert_eq!(id(&y[0], &m), *k); }
        for bad in ["", "CT", "CTT1.!!!", "hello", "CTT1.____", "CTé1.AAAA"] { if let Some((_, s)) = decode(bad) { assert!(parse_tactics(&s, &m, Origin::Community).is_empty()); } }
        assert!(parse_tactics("T|Bind|A|A|x|y\nE|Nowhere|a\n", &m, Origin::Community).is_empty());
        let mut seed = 7u32; let base = write_tactic(&t[0], &m);
        for _ in 0..20000 { let mut b = base.clone().into_bytes(); for _ in 0..3 { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); let n = b.len(); b[(seed >> 8) as usize % n] = (seed & 127) as u8; } let s = String::from_utf8_lossy(&b).to_string(); parse_tactics(&s, &m, Origin::Community); read_games(&s, &m, 30); Ratings::read(&s); decode(&s); }
    }
    #[test] fn jobs_follow_roles() {
        let (m, t, _) = lib();
        for k in 0..13 { let (c, _) = comp(&m[k].name); let r = rolesof(c); for x in t.iter().filter(|x| x.map == k) { let (j, fit) = assign(x, &r); assert!(fit > 60); for p in 0..5 { if r[p] == 'C' && r.iter().filter(|c| **c == 'C').count() == 1 { assert_eq!(x.slots[j[p]].role, 'C'); } } } }
    }
    #[test] fn rich_tactics_survive_sharing() {
        let (m, t, _) = lib(); let h = m.iter().position(|m| m.name == "Haven").unwrap(); let mut x = t.iter().find(|t| t.map == h && t.attack).unwrap().clone(); let n = |s: &str| m[h].node(s).unwrap();
        x.slots[0].route = [vec![n("Atk")], m[h].path(n("Atk"), n("A Long"))[1..].to_vec(), m[h].path(n("A Long"), n("A Site"))[1..].to_vec()].concat(); let l = x.slots[0].route.len(); x.slots[0].ends = vec![l - 2, l - 2, l - 1]; x.slots[1].ends = vec![0]; x.slots[1].route.truncate(1);
        x.steps = vec!["One".into(), "".into(), "Go".into()]; x.tag = 2; x.author = "kleo".into(); x.public = true;
        x.items = vec![Item { step: 2, kind: 'S', who: 2, pts: vec![(10, 999)], text: "".into(), keep: None, foe: false }, Item { step: 0, kind: 'D', who: 5, pts: vec![(1, 2), (3, 4)], text: "".into(), keep: None, foe: false }, Item { step: 1, kind: 'X', who: 5, pts: vec![(500, 500)], text: "wait here".into(), keep: None, foe: false }];
        let y = parse_tactics(&write_local(&x, &m), &m, x.origin); assert_eq!(y.len(), 1, "{}", write_local(&x, &m)); assert_eq!(y[0], Tactic { slots: y[0].slots.clone(), ..x.clone() }); assert_eq!(y[0].slots[0], x.slots[0]); assert_eq!(id(&y[0], &m), id(&x, &m)); assert!(!write_tactic(&x, &m).contains("V|"));
        assert_eq!(step_count(&x), 3); let p = |t| position(&m[h], &x.slots[0], 3, t); let at = |s: &str| (m[h].nodes[n(s)].1 as f32, m[h].nodes[n(s)].2 as f32); let near = |t: f32, s: &str| { let (a, b) = (p(t), at(s)); assert!((a.0 - b.0).abs() + (a.1 - b.1).abs() < 0.1, "{s}"); }; near(0.0, "Atk"); near(1.0, "A Long"); near(1.9, "A Long"); near(3.0, "A Site");
        let mut b = x.clone(); b.author = "other".into(); assert_eq!(id(&b, &m), id(&x, &m));
    }
    #[test] fn written_plans_show_their_abilities() {
        let (m, t, _) = lib(); let mut none = vec![]; let mut total = 0;
        for x in &t { let it = from_words(x, &m[x.map]); total += it.len(); let c = x.slots.iter().position(|s| s.role == 'C').unwrap(); let says = x.slots[c].text.contains("moke ") && !x.slots[c].text.contains("Save smoke"); if says && !it.iter().any(|i| i.kind == 'S') { none.push(format!("{} / {}: {}", m[x.map].name, x.name, x.slots[c].text)); } }
        println!("{total} abilities placed; without a smoke: {none:#?}"); assert!(none.len() <= 8, "{none:#?}"); assert!(total > 250);
    }
    #[test] fn jobs_fit_the_kit() {
        let (_, t, _) = lib();
        for s in t.iter().flat_map(|t| &t.slots).filter(|s| s.role == 'I') { for a in ["Sova", "Fade", "Tejo"] { let x = job_text(&s.text, a); assert!(!x.to_lowercase().contains("flash"), "{x}"); assert!(x.len() <= 100); } for w in ["scan", "recon "] { let x = job_text(&s.text, "Breach").to_lowercase(); assert!(!x.contains(w), "{x}"); } assert_eq!(job_text(&s.text, "Skye"), s.text); }
    }
    #[test] fn plans_change_and_learn() {
        let (m, t, i) = lib(); let r = rolesof(["Neon", "Fade", "Omen", "Chamber", "Sage"]);
        let mut g = Game { map: m.iter().position(|m| m.name == "Sunset").unwrap(), first_attack: true, ..Default::default() }; let mut rt = Ratings::default();
        let a = suggest(&t, &i, &g, &r, &rt, &maps()); assert_eq!(a.len(), 3);
        let x = &t[a[0].0]; g.rounds.push(Round { tactic: i[a[0].0], name: x.name.clone(), site: x.site.clone(), attack: true, won: false, why: 0, first: 0 });
        let b = suggest(&t, &i, &g, &r, &rt, &maps()); assert_ne!(a[0].0, b[0].0); assert_ne!(t[b[0].0].site, x.site);
        g.rounds.clear(); rt.mine.insert(i[a[2].0], Rate { up: 9, down: 0 }); assert_eq!(suggest(&t, &i, &g, &r, &rt, &maps())[0].0, a[2].0);
    }
    #[test] fn a_missed_round_can_be_fixed() {
        let mut g = Game { first_attack: true, ..Default::default() }; for _ in 0..7 { g.fix(true, true); } for _ in 0..5 { g.fix(false, true); } assert_eq!((g.score(), g.attacking()), ((7, 5), false)); assert!(g.rounds.iter().all(|r| r.attack));
        assert!(g.fix(false, false).is_some()); assert_eq!((g.score(), g.attacking()), ((7, 4), true)); assert!(g.fix(true, true).is_none() && g.score() == (8, 4)); let mut e = Game::default(); assert!(e.fix(true, false).is_none()); for _ in 0..20 { g.fix(true, true); } assert!(g.over() && g.score().0 == 13);
        use plan::stage; assert!(stage(&Game::default()).0.contains("First half")); let mut p = Game::default(); assert!(stage(&p).1.contains("Pistol")); p.fix(false, true); assert!(stage(&p).1.contains("lost pistol"));
    }
    #[test] fn sides_and_end() {
        let mut g = Game { first_attack: true, ..Default::default() }; let r = |won| Round { tactic: 0, name: "p".into(), site: "A".into(), attack: true, won, why: 1, first: 2 };
        for n in 0..26 { assert_eq!(g.attacking(), n < 12 || (n >= 24 && n % 2 == 0), "{n}"); g.rounds.push(r(n % 2 == 0)); }
        assert!(!g.over()); g.rounds.push(r(true)); g.rounds.push(r(true)); assert!(g.over());
        let (m, ..) = lib(); let s = write_games(&[g.clone()], &m); assert_eq!(read_games(&s, &m, 30), vec![g.clone()]);
        let b = brief_game(&g, &|_| "Jett".into()).join(" "); assert!(b.contains("lurk died early") && b.contains("Jett fell first"), "{b}");
    }
    #[test] fn ratings_merge_without_double_counting() {
        let mut a = HashMap::new(); a.insert(5u64, Rate { up: 3, down: 1 }); let s = Ratings::write(&a, 0xabc); let mut r = Ratings::default();
        for _ in 0..2 { for (w, m) in Ratings::read(&s) { r.others.insert(w, m); } } assert_eq!(r.total(5), Rate { up: 3, down: 1 });
    }
    #[test] fn views_turn_and_flip() {
        for m in maps() { let (a, d) = (m.at(m.node("Atk").unwrap()), m.at(m.node("Def").unwrap()));
            let v = View::new(&m, true, 20.0, 70.0, 600.0); let w = View::new(&m, false, 20.0, 70.0, 600.0);
            assert!(v.to(a).1 > v.to(d).1 + 100.0, "{}", m.name); assert!(w.to(d).1 > w.to(a).1 + 100.0, "{}", m.name);
            for (n, x, y) in &m.nodes { for z in [&v, &w] { let p = z.to((*x as f32, *y as f32)); assert!(p.0 > 20.0 && p.0 < 620.0 && p.1 > 70.0 && p.1 < 670.0, "{} {n}", m.name); let b = z.from(p); assert!((b.0 - x).abs() < 2 && (b.1 - y).abs() < 2); } } }
    }
    #[test] fn walks_follow_the_map() {
        for m in maps() { assert_eq!(m.edges.len(), m.ways.len()); for &(a, b) in &m.edges { let (v, mut w) = (m.walk(a, b), m.walk(b, a)); w.reverse(); assert_eq!(v, w); for p in v.windows(2) { assert!(length(p) < 420.0, "{} {}-{}", m.name, m.nodes[a].0, m.nodes[b].0); } assert!(length(&v) < 5.0 * length(&[m.at(a), m.at(b)]) + 200.0, "{} {}-{}", m.name, m.nodes[a].0, m.nodes[b].0); } }
    }
    #[test] fn chosen_agents_travel_and_keep_their_job() {
        let (m, t, _) = lib(); let a = agents(); let ix = |n: &str| a.iter().position(|x| x.name == n).unwrap(); let mut x = t[0].clone(); for (s, n) in x.slots.iter_mut().zip(["Jett", "Sova", "Viper", "Sage", "KAY/O"]) { s.agent = Some(ix(n)); } x.slots[4].role = 'C'; x.slots[4].agent = Some(ix("Omen"));
        let y = parse_tactics(&write_tactic(&x, &m), &m, Origin::BuiltIn).pop().unwrap(); assert_eq!(x.slots, y.slots);
        let team = ["Omen", "Sage", "Viper", "Jett", "Sova"].map(ix); let (j, _) = assign_team(&x, &team.map(|i| a[i].role), Some(&team)); for i in 0..5 { assert_eq!(x.slots[j[i]].agent, Some(team[i])); }
    }
    #[test] fn camera_stays_on_the_map_and_moves_smoothly() {
        let (m, t, _) = lib(); for x in &t { let it = from_words(x, &m[x.map]); let n = step_count(x); let b = m[x.map].bounds; let span = (b[2] - b[0]).max(b[3] - b[1]) + 24.0; let mid = ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0); let mut last: Option<((f32, f32), f32)> = None;
            for i in 0..=(n * 100 + 30) { let (c, z) = camera(&m[x.map], x, &it, n, i as f32 / 100.0); assert!((1.0..=1.76).contains(&z)); let g = span / 2.0 * (1.0 - 1.0 / z) + 0.1; assert!((c.0 - mid.0).abs() <= g && (c.1 - mid.1).abs() <= g);
                if let Some((p, q)) = last { assert!(far(p, c) < 40.0 && (q - z).abs() < 0.08, "{}", x.name); } last = Some((c, z)); }
            assert_eq!(last.unwrap().1, 1.0); }
    }
    #[test] fn players_walk_without_jumps() {
        let (m, t, _) = lib(); for x in &t { let n = step_count(x); for s in &x.slots { let mut p = position(&m[x.map], s, n, 0.0); for i in 1..=n * 200 { let q = position(&m[x.map], s, n, i as f32 / 200.0); assert!(far(p, q) < 45.0, "{} {}", x.name, far(p, q)); p = q; } } }
        let v = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)]; assert_eq!(part(&v, 5.0, 15.0), [(5.0, 0.0), (10.0, 0.0), (10.0, 5.0)]); assert!((length(&part(&v, 3.0, 18.0)) - 15.0).abs() < 0.01);
    }
    #[test] fn neon_recolours() {
        let mut p = vec![0u32; 81]; for (i, q) in p.iter_mut().enumerate() { if i % 9 > 4 { *q = 0xFF767676; } } for y in 0..9 { p[y * 9 + 4] = 0xFFEBEBEB; } p[8] = 0xFF969470; p[80] = 0xFF20A590;
        neon(&mut p, 9); assert_eq!(p[4 * 9 + 4], 0xFF000000 | EDGE); assert_eq!(p[4 * 9 + 7], 0xFF000000 | FLOOR); assert_eq!(p[4 * 9] >> 24, 0); assert!(p[4 * 9 + 3] >> 24 > 200); assert_eq!(p[8], 0xFF000000 | SITE); assert_eq!(p[80] & 0xFFFFFF, 0x1C8F88);
    }
    #[test] fn every_ability_is_known() {
        let k = abilities(); assert_eq!(k.len(), 30); for (a, k) in agents().iter().zip(k) { assert_eq!(a.name, k.name); assert_eq!(k.kit.len(), 4, "{}", k.name); for a in &k.kit { assert!(a.shape == Shape::Spot || a.shape.reach() > 2.0, "{}", a.name); assert!(["zone", "smoke", "fire", "flash", "blast", "trap", "scan", "veil", "wire", "flame", "ice", "lane"].contains(&a.look)); } }
        for (a, k) in agents().iter().zip(k) { if a.role == 'C' { assert!(k.kit.iter().any(|x| x.kind == 'S'), "{}", a.name); } } let mut i: Vec<usize> = k.iter().flat_map(|k| k.kit.iter().map(|a| a.icon)).collect(); i.dedup(); assert_eq!(i, (0..120).collect::<Vec<_>>());
    }
    #[test] fn placed_agents_walk_and_travel_in_codes() {
        let (m, t, _) = lib(); let mut x = t[0].clone(); let mp = &m[x.map]; x.steps = (0..10).map(|i| format!("Step {i}")).collect(); let b = mp.bounds; for (i, s) in x.slots.iter_mut().enumerate() { s.spots = (0..10).map(|k| (((i * 131 + k * 257) % 900) as i32 + b[0] as i32, ((i * 311 + k * 173) % 900) as i32 + b[1] as i32)).collect(); }
        x.items = vec![Item { step: 9, kind: 'Z', who: 2, pts: vec![(300, 300)], text: "Hush:2".into(), keep: Some(true), foe: false }, Item { step: 3, kind: 'Z', who: 5, pts: vec![(300, 300), (400, 400)], text: "Viper:2".into(), keep: None, foe: true }, Item { step: 1, kind: 'E', who: 5, pts: vec![(1, 2)], text: "Jett".into(), keep: None, foe: true }, Item { step: 1, kind: 'C', who: 1, pts: vec![(1, 2), (40, 50)], text: "60".into(), keep: None, foe: false }];
        let y = parse_tactics(&write_tactic(&x, &m), &m, Origin::BuiltIn).pop().unwrap(); assert_eq!((&x.slots, &x.items, step_count(&x)), (&y.slots, &y.items, 10)); assert_eq!(id(&x, &m), id(&y, &m));
        for s in &x.slots { let mut p = position(mp, s, 10, 0.0); for i in 1..=2000 { let q = position(mp, s, 10, i as f32 / 200.0); assert!(far(p, q) < 75.0, "{}", far(p, q)); p = q; } for k in 0..10 { let q = position(mp, s, 10, k as f32 + 0.99); assert!(far(q, (s.spots[k].0 as f32, s.spots[k].1 as f32)) < 0.1); } }
        for bad in ["O|0|Z|2|1,1|Nobody:1", "O|0|Z|2|1,1|Hush:9", "O|0|Z|2|1,1|Viper:2", "F|9|1,1", "F|0|x"] { let z = parse_tactics(&(write_tactic(&t[0], &m) + bad), &m, Origin::Online).pop().unwrap(); assert!(z.items.is_empty() && z.slots == t[0].slots, "{bad}"); }
    }
    #[test] fn ways_follow_corridors() { for m in maps() { let (a, d) = (m.node("Atk").unwrap(), m.node("Def").unwrap()); let w = way(&m, (m.nodes[a].1, m.nodes[a].2), (m.nodes[d].1, m.nodes[d].2)); let l = length(&w); let s = far(m.at(a), m.at(d)); assert!(w.len() > 4 && l < s * 2.6, "{} {l} {s}", m.name); } }
    #[test] fn metres_make_sense() { for m in maps() { assert!((6.0..10.0).contains(&m.metre()), "{} {}", m.name, m.metre()); } }
}
