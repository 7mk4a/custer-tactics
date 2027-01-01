//! Writes a plan for five exact agents. The routes come from the built-in tactics; who does what, with which ability
//! and together with whom is worked out from the team, so a different agent changes the whole plan.
use crate::*;

/// What a team is good at, counted from its abilities.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Team { pub smokes: i32, pub walls: i32, pub flashes: i32, pub scans: i32, pub traps: i32, pub divers: i32, pub duelists: i32, pub sentinels: i32, pub controllers: i32, pub initiators: i32 }
pub fn team(a: &[usize]) -> Team {
    let all = agents(); let mut t = Team::default();
    for &i in a { let n = all[i].name; for k in &abilities()[i].kit { match k.kind { 'S' => t.smokes += match n { "Jett" => 0, "Cypher" | "Harbor" | "Viper" => 1, _ => 2 }, 'W' => t.walls += 1, 'F' => t.flashes += 1, 'R' => t.scans += 1, 'T' => t.traps += 1, _ => {} } }
        if matches!(n, "Jett" | "Raze" | "Neon" | "Waylay" | "Yoru") { t.divers += 1; } match all[i].role { 'E' => t.duelists += 1, 'S' => t.sentinels += 1, 'C' => t.controllers += 1, _ => t.initiators += 1 } }
    t
}
/// One honest line about a team while it's being picked.
pub fn advice(a: &[usize]) -> String {
    let t = team(a); let n = a.len(); let left = 5 - n.min(5); if n == 0 { return "Pick five. Your first pick is you.".into(); }
    let s = if t.controllers == 0 { if left == 0 { "No controller. I'll plan without real smokes, so we go slower." } else { "Nobody smokes yet. Take a controller." } } else if t.duelists == 0 { if left == 0 { "No duelist. Fine, we go in as pairs." } else { "Who goes in first? Take a duelist." } } else if t.scans + t.flashes == 0 || t.initiators == 0 { if left == 0 { "No initiator, so we clear corners by hand." } else { "Someone has to find them. Take an initiator." } } else if t.sentinels == 0 { if left == 0 { "No sentinel. Everyone watches the flank." } else { "A sentinel would watch our back." } } else if left == 0 { "Good mix! Every job is covered." } else { "Nice so far. Now take whoever you play best." };
    if left == 0 { s.into() } else { format!("{s} {left} to go.") }
}
/// Which half this is, and what's special about the round that comes now.
pub fn stage(g: &Game) -> (String, &'static str) {
    let n = g.rounds.len(); let half = match n { 0..12 => format!("First half, round {} of 12", n + 1), 12..24 => format!("Second half, round {} of 12", n - 11), _ => "Overtime".into() };
    (half, match n { 0 | 12 => "Pistol round. Stay close and trade.", 1 | 13 => if g.rounds[n - 1].won { "We won pistol. Play it safe, don't give them guns." } else { "We lost pistol. Save together or force together." }, 11 | 23 => "Last round of the half. Spend everything.", _ => "" })
}
/// What the moment asks for: quick plans on pistols and saves, patience with a lead in weapons.
pub fn moment(t: &Tactic, g: &Game) -> i32 {
    let s = format!("{} {}", t.name, t.idea).to_lowercase(); let has = |w: &[&str]| w.iter().any(|w| s.contains(w)); let n = g.rounds.len();
    match n { 0 | 12 => if has(&["fast", "rush", "wave", "stack", "three", "heavy"]) { 12 } else if has(&["slow", "patient"]) { -8 } else { 0 }, 1 | 13 if !g.rounds[n - 1].won => if has(&["fast", "rush", "stack", "surprise", "push"]) { 12 } else { 0 }, 1 | 13 => if has(&["default", "slow", "patient", "2-1-2", "anchor", "crossfire"]) { 9 } else { 0 }, _ => 0 }
}
/// Finds agents from the first letters of a name, so a team can be typed. Gives back the one meant, once it's clear.
pub fn typed(s: &str, taken: &[usize]) -> Result<Option<usize>, ()> { let plain = |n: &str| n.to_lowercase().replace('/', ""); let v: Vec<usize> = agents().iter().enumerate().filter(|(i, a)| !taken.contains(i) && (plain(a.name).starts_with(s) || s == "kj" && a.name == "Killjoy")).map(|x| x.0).collect(); match v.len() { 0 => Err(()), 1 => Ok(Some(v[0])), _ => Ok(None) } }
/// How well a built-in tactic suits a team, from what its name and idea say it is.
pub fn taste(t: &Tactic, m: &Map, a: &[usize; 5]) -> i32 {
    let q = team(a); let s = format!("{} {}", t.name, t.idea).to_lowercase(); let has = |w: &[&str]| w.iter().any(|w| s.contains(w)); let mut v = 0;
    if t.attack { if has(&["fast", "rush", "wave"]) { v += (q.divers - 1) * 9 + q.flashes * 2 - q.sentinels * 5; } if has(&["split", "pinch", "both", "together"]) { v += q.smokes * 2 + q.flashes * 2; } if has(&["default", "slow", "patient", "decide"]) { v += q.sentinels * 7 + q.scans * 3 - q.divers * 4; } if has(&["fake", "surprise", "pressure"]) { v += q.divers * 3 + q.traps; }
        let need = from_words(t, m).iter().filter(|i| i.kind == 'S').count() as i32; v -= (need - q.smokes - q.walls).max(0) * 12; }
    else { if has(&["push", "aggression", "fight", "contest", "early", "heavy"]) { v += q.duelists * 5 + q.flashes * 2 - q.sentinels * 2; } if has(&["retake"]) { v += q.initiators * 5 + q.smokes; } if has(&["2-1-2", "anchor", "hold", "trap", "denied", "crossfire", "delay"]) { v += q.sentinels * 6 + q.traps * 2; } if has(&["stack", "three"]) { v += q.scans * 3; } }
    // the same team always gets the same answer, another team a different one
    let h = a.iter().fold(0u32, |h, &i| h.wrapping_add((i as u32 + 3).wrapping_mul(2654435761))).wrapping_add(t.name.bytes().fold(7u32, |h, b| h.wrapping_mul(31) + b as u32)); v + (h >> 7) as i32 % 13
}
/// A real look at the enemy, not a camera or turret that guards a place.
fn scan(a: usize) -> Option<&'static Ability> { tool_of(a, 'R').filter(|k| k.look == "scan" && !k.stays) }
/// The ability that helps someone else get in: a flash if there is one, else a scan. Initiators come first.
fn opener(team: &[usize; 5], order: &[usize], not: usize) -> Option<(usize, &'static Ability)> { let find = |f: &dyn Fn(usize) -> Option<&'static Ability>| order.iter().filter(|&&i| i != not).find_map(|&i| f(team[i]).map(|a| (i, a))); find(&|a| tool_of(a, 'F')).or_else(|| find(&scan)) }
fn unit(a: (f32, f32), b: (f32, f32)) -> (f32, f32) { let (x, y) = (b.0 - a.0, b.1 - a.1); let l = (x * x + y * y).sqrt(); if l < 1.0 { (1.0, 0.0) } else { (x / l, y / l) } }

/// Turns a built-in tactic into the plan of these five. `team[i]` is the agent of player i.
pub fn tailor(t: &Tactic, m: &Map, team: &[usize; 5]) -> Tactic {
    if t.origin != Origin::BuiltIn { return t.clone(); }
    let all = agents(); let roles = team.map(|a| all[a].role); let job = assign_team(t, &roles, None).0; let mut who = [0usize; 5]; for i in 0..5 { who[job[i]] = team[i]; } // who[slot] = agent
    let words = from_words(t, m); let node = |p: (i32, i32)| m.nodes.iter().position(|n| (n.1, n.2) == p).unwrap_or(0); let of = |k: char| words.iter().filter(|i| i.kind == k).map(|i| node(i.pts[0])).collect::<Vec<usize>>();
    let home = m.node("Atk").unwrap_or(0); let site = m.node(&format!("{} Site", t.site)); let next = |a: usize| -> Vec<usize> { m.edges.iter().filter_map(|&(x, y)| if x == a { Some(y) } else if y == a { Some(x) } else { None }).filter(|&x| !matches!(m.nodes[x].0.as_str(), "Atk" | "Def")).collect() };
    let used: Vec<usize> = t.slots.iter().flat_map(|s| s.route.iter().copied()).collect(); let last = |s: usize| *t.slots[s].route.last().unwrap(); let lead = t.slots.iter().position(|s| s.role == 'E').unwrap_or(0); let pair = t.slots.iter().position(|s| s.role == 'X').unwrap_or(4);
    // the two places worth closing: what the tactic names, or the doors of the site nobody uses
    let goal = site.unwrap_or(last(lead)); let foe = m.node(if t.attack { "Def" } else { "Atk" }).unwrap_or(0); let far = |x: usize| m.path(x, foe).len(); let mut close = of('S'); if t.attack { close.retain(|x| !used.contains(x)); }
    for from in [goal, last(lead), last(pair)] { let mut v: Vec<usize> = next(from).into_iter().filter(|x| !close.contains(x) && !used.contains(x) && far(*x) <= far(from) && !(t.attack && m.nodes[*x].0.ends_with(" Site"))).collect(); v.sort_by_key(|&x| far(x)); for x in v { if close.len() < 2 && !close.contains(&x) { close.push(x); } } } if close.is_empty() { close.extend(next(goal).into_iter().min_by_key(|&x| far(x))); } if close.is_empty() { close.push(goal); } close.truncate(2);
    let look = of('R').first().copied().unwrap_or(site.filter(|_| t.attack).unwrap_or(last(lead))); let traps: Vec<(usize, usize)> = words.iter().filter(|i| i.kind == 'T').map(|i| (i.who, node(i.pts[0]))).collect();
    let choke = |s: usize| traps.iter().find(|x| x.0 == s).map(|x| x.1).unwrap_or_else(|| { let p = m.path(last(s), home); if p.len() > 2 { p[1] } else { last(s) } });
    // real smokes are shared out between whoever has them
    let smokers: Vec<usize> = (0..5).filter(|&s| all[who[s]].role == 'C' && tool_of(who[s], 'S').is_some()).collect(); let share = |s: usize| -> Vec<usize> { match smokers.iter().position(|x| *x == s) { Some(k) if smokers.len() > 1 => vec![close[k.min(close.len() - 1)]], _ => close.clone() } };
    let name = |i: usize| m.nodes[i].0.as_str(); let list = |v: &[usize]| if v.len() > 1 && v[0] != v[1] { format!("{} and {}", name(v[0]), name(v[1])) } else { name(v[0]).to_string() };
    let side = if t.attack { "A" } else { "D" }; let mut out = t.clone(); out.items.clear(); let mut busy: Vec<(i32, i32)> = vec![]; let slot = |r: char, d: usize| t.slots.iter().position(|s| s.role == r).unwrap_or(d); let (eyes, mid, rear) = (slot('I', 1), slot('C', 2), slot('S', 3)); let by = opener(&who, &[eyes, mid, pair, rear, lead], lead); let call = |s: usize| all[who[s]].name;
    // a slow plan for Mid keeps its smokes for the doors of the site it ends on
    let end = aim(t, m); let doors = pro::after(m, &end).map_or([goal, goal], |f| f.meet); let saving = t.attack && t.site == "Mid";
    for s in 0..5 { let a = who[s]; let n = all[a].name; let Some(row) = include_str!("play.txt").lines().filter(|l| !l.starts_with('#')).map(|l| l.split('|').collect::<Vec<_>>()).find(|p| p.len() == 4 && p[0] == n && p[1] == side) else { continue };
        let go = last(s); let r = &t.slots[s].route; let via = if r.len() > 1 { r[r.len() - 2] } else { go }; let via = if via == home { go } else { via }; let mine = share(s); let (s1, s2) = (mine[0], *mine.last().unwrap()); let friend = all[who[if s == lead { pair } else { lead }]].name; let back = t.attack && t.slots[s].role == 'S';
        let text = if back { match tool_of(a, 'T').or(tool_of(a, 'R').filter(|k| k.stays)) { Some(k) => format!("Hold {} with {} so nobody gets behind {}.", name(go), k.name, call(pair)), None => match tool_of(a, 'S').filter(|_| smokers.contains(&s)) { Some(k) => format!("Watch {} for the flank. {} on {} when {} goes.", name(go), k.name, list(&mine), call(pair)), None => format!("Watch {} for the flank. Don't fight alone, call it to {}.", name(go), call(pair)) } } }
            else { let mut x = row[2].to_string(); if s1 == s2 { x = x.replace("High Tide to cut off {s2}", "High Tide to cover {lead}").replace(", Poison Cloud on {s2}", ""); } if go == via { x = x.replace("{via}", "the way in"); }
                x = x.replace("{go}", name(go)).replace("{via}", name(via)).replace("{see}", name(look)).replace("{choke}", name(choke(s))).replace("{smoke}", &list(&mine)).replace("{s1}", name(s1)).replace("{s2}", name(s2)).replace("{lead}", friend);
                let tail = match (t.attack, s) { (true, s) if s == eyes && saving => format!("Tell {} what you see.", call(mid)), (true, s) if s == eyes => match smokers.iter().find(|q| **q != s) { Some(&q) => format!("Wait for {}'s smokes.", call(q)), None => format!("Go with {}.", call(mid)) }, (true, s) if s == pair => format!("{}{} has your back.", if x.contains(friend) { String::new() } else { format!("Trade {friend}, ") }, call(rear)), (true, _) => String::new(),
                    (_, s) if s == lead => format!("{} trades you.", call(pair)), (_, s) if s == pair => format!("Rotate to {} first.", call(rear)), (_, s) if s == rear => format!("{} comes if you call.", call(lead)), (_, s) if s == eyes => format!("Tell {} what you see.", call(mid)), _ => format!("{} tells you when.", call(eyes)) };
                let x = if s == lead && t.attack && !saving { match by { Some((b, k)) => format!("Go on {}'s {}. {x}", call(b), k.name), None => format!("No flash or scan, so swing with {friend}. {x}") } } else if s == lead && t.attack { format!("{x} {} looks first.", call(eyes)) } else { x }; if tail.is_empty() { x } else { format!("{x} {tail}") } };
        // a fake needs someone loud, and everyone else has to wait for it
        let told = t.slots[s].text.trim(); let loud = noisy(t, s); let first = told.split_inclusive('.').next().unwrap_or("").trim();
        let text = if loud { let lie = bait(a).map(|i| format!(" {} makes it look real.", abilities()[a].kit[i].name)).unwrap_or_default(); if s == pair { format!("{told}{lie} Go back with {} when {friend} calls.", call(rear)) } else { format!("{told}{lie} Go back when {} calls.", if s == rear { call(pair) } else { friend }) } } else if t.attack && ["Wait", "Walk", "Hold Bath", "Clear Mound, wait"].iter().any(|w| told.starts_with(w)) { let (body, tail) = match text[..text.len() - 1].rfind(". ") { Some(i) if s != lead => (&text[..=i], &text[i + 1..]), _ => (text.as_str(), "") }; short(&format!("{first} {body}"), 118 - tail.chars().count()) + tail }
            else if saving && s == mid && smokers.contains(&s) { format!("Hold {}. Save {} for the final hit: {} and {}.", name(go), tool_of(a, 'S').map_or("your smokes", |k| k.name), say(m, doors[0]), say(m, doors[1])) } else { text };
        out.slots[s].agent = Some(a); out.slots[s].text = text;
        // and the same abilities on the map, at their real size
        let uses: Vec<String> = if back { let k = ['T', 'R'].iter().find_map(|&k| abilities()[a].kit.iter().position(|q| q.kind == k && (k == 'T' || q.stays))); match k { Some(k) => vec![format!("{}>go:0", ["C", "Q", "E", "X"][k])], None if smokers.contains(&s) => row[3].split(';').filter(|u| u.contains(">s")).map(String::from).collect(), None => vec![] } } else { row[3].split(';').map(String::from).collect() };
        let uses = if loud { bait(a).map(|i| format!("{}>go:0", ["C", "Q", "E", "X"][i])).into_iter().collect() } else if saving && s == mid && smokers.contains(&s) { vec![] } else { uses };
        for u in uses { let Some((k, rest)) = u.split_once('>') else { continue }; let (pl, st) = rest.split_once(':').unwrap_or((rest, "1")); let Some(k) = ["C", "Q", "E", "X"].iter().position(|q| *q == k) else { continue }; let step: usize = st.parse().unwrap_or(1); let ab = &abilities()[a].kit[k];
            let spots: Vec<usize> = match pl { "go" => vec![go], "via" => vec![via], "see" => vec![look], "choke" => vec![choke(s)], "s1" => vec![s1], "s2" if s1 == s2 => continue, "s2" => vec![s2], _ => { let mut v = mine.clone(); v.dedup(); v } };
            for at in spots { let c = m.at(at); let from = if t.attack { if at == go && via != go { m.at(via) } else if at == via && via != go { let g = m.at(go); (2.0 * c.0 - g.0, 2.0 * c.1 - g.1) } else { m.at(last(lead)) } } else { let h = m.at(go); if at == go { let q = m.at(choke(s)); (2.0 * c.0 - q.0, 2.0 * c.1 - q.1) } else { h } }; let d = unit(from, c); let side = (-d.1, d.0); let met = m.metre();
                let n = busy.iter().filter(|b| (b.0 as f32 - c.0).abs() + (b.1 as f32 - c.1).abs() < 24.0).count() as f32; let c = if n > 0.0 { let q = (n * 2.4).sin_cos(); (c.0 + q.0 * 22.0, c.1 + q.1 * 22.0) } else { c }; busy.push((c.0 as i32, c.1 as i32));
                let pts = match ab.shape { Shape::Across(l) => vec![c, (c.0 + side.0 * l * met * 0.5, c.1 + side.1 * l * met * 0.5)], Shape::Ahead(_) => { let h = 9.0 * met; vec![(c.0 - side.0 * h, c.1 - side.1 * h), (c.0 + side.0 * h, c.1 + side.1 * h)] } s if s.turns() => { let l = (s.reach() * met).min(if at == via && via != go { let g = m.at(go); ((g.0 - c.0).powi(2) + (g.1 - c.1).powi(2)).sqrt().max(30.0) } else { 1e9 }); vec![c, (c.0 + d.0 * l, c.1 + d.1 * l)] } _ => vec![c] };
                out.items.push(Item { step, kind: 'Z', who: s, pts: pts.into_iter().map(|p| ((p.0 as i32).clamp(LOW, HIGH), (p.1 as i32).clamp(LOW, HIGH))).collect(), text: format!("{}:{k}", abilities()[a].name), keep: None, foe: false }); } }
    }
    // what the steps and the idea say also depends on the team
    let l = all[who[lead]].name; let scan = (0..5).find_map(|s| scan(who[s]).map(|k| (all[who[s]].name, k.name))); let smoke = smokers.first().map(|&s| all[who[s]].name); let target = match site { Some(_) => format!("{} site", t.site), None => "Mid".into() };
    out.steps = if t.attack { vec![match scan { Some((n, k)) => format!("{n}'s {k} looks at {} first.", name(look)), None => format!("No scan: clear {} by hand.", name(look)) }, match (smoke, by) { (Some(s), Some((b, k))) if all[who[b]].name != s => format!("{s} smokes. {l} goes in on {}'s {}.", all[who[b]].name, k.name), (Some(s), _) => format!("{s} closes {}, then {l} goes in.", list(&close)), _ => format!("No smokes: {l} goes in with {}.", all[who[pair]].name) }] }
        else { vec![match scan { Some((n, k)) => format!("Set up. {n}'s {k} watches {}.", name(look)), None => "Set up and listen. Nobody can scan.".into() }, match smoke { Some(s) => format!("They commit: {s} smokes, everyone to {target}."), None => format!("They commit: everyone to {target}, retake together.") }] };
    if t.attack { let v: Vec<usize> = (0..5).filter(|&s| noisy(t, s)).collect(); if let Some(&f) = v.first() { let one = v.iter().all(|&s| last(s) == last(f)); let who = v.iter().map(|&s| if one { all[who[s]].name.to_string() } else { format!("{} at {}", all[who[s]].name, name(last(s))) }).collect::<Vec<_>>().join(" and "); out.steps[0] = format!("{who} {} noise{}. The rest wait.", if v.len() > 1 { "make" } else { "makes" }, if one { format!(" at {}", name(last(f))) } else { String::new() }); }
        if saving { if let Some(&c) = smokers.first() { out.steps[1] = format!("Look for one safe pick, in pairs. {} saves the smokes.", all[who[c]].name); } else { out.steps[1] = "Look for one safe pick, in pairs.".into(); } } }
    let q = crate::plan::team(team); let twist = if saving { "Stay in pairs until the call.".into() } else if t.attack { if q.controllers == 0 { format!("No smokes, so {l} waits for contact first.") } else if let Some((b, k)) = by { format!("{l} opens it with {}'s {}.", all[who[b]].name, k.name) } else { format!("{l} and {} go in as a pair.", all[who[pair]].name) } } else if q.sentinels > 1 { "Two sentinels: let them walk into it.".into() } else if q.sentinels == 0 { format!("No sentinel, so {l} fights early and we retake.") } else { let s = (0..5).find(|&s| all[who[s]].role == 'S').unwrap_or(0); format!("{} slows them, {l} gets the first fight.", all[who[s]].name) };
    out.idea = format!("{} {twist}", t.idea); finish(&mut out, t, m, &who, &smokers); out
}

/// The name of a place as players say it.
fn say(m: &Map, i: usize) -> &str { match m.nodes[i].0.as_str() { "Def" => "Spawn", "Atk" => "Attacker Spawn", n => n } }
/// Where a player ends up after the plant or for the retake, if the plan says so.
pub fn then(t: &Tactic, m: &Map, job: usize) -> Option<String> { let s = t.slots.get(job)?; (t.origin == Origin::BuiltIn && s.ends.len() == 3).then(|| say(m, *s.route.last().unwrap()).to_string()) }
/// The site a plan ends on. For Mid that's where pros plant most, or the nearest one.
fn aim(t: &Tactic, m: &Map) -> String { if t.site != "Mid" { return t.site.clone(); } if let Some(s) = pro::favourite(&m.name) { return s.into(); } let walk = |a: usize, b: usize| length(&m.line(&m.path(a, b))); ["A", "B", "C"].iter().filter_map(|s| m.node(&format!("{s} Site")).map(|n| (*s, t.slots.iter().map(|x| walk(*x.route.last().unwrap(), n)).sum::<f32>()))).min_by(|a, b| a.1.total_cmp(&b.1)).map_or("A", |x| x.0).into() }
/// Is this the player who sells the fake?
fn noisy(t: &Tactic, s: usize) -> bool { let x = t.slots[s].text.to_lowercase(); let n = format!("{} {}", t.name, t.idea).to_lowercase(); t.attack && !x.starts_with("wait") && ["fake", "noise", "loud", "pressure,", "sell"].iter().any(|w| n.contains(w)) && ["noise", "loud", "one ability", "spin the door", "keep c honest"].iter().any(|w| x.contains(w)) }
/// The ability that makes the most believable noise.
fn bait(a: usize) -> Option<usize> { ['R', 'F', 'M', 'S'].iter().find_map(|&k| abilities()[a].kit[..3].iter().position(|q| q.kind == k)) }
/// Keeps whole sentences, then whole clauses, up to a length.
fn short(s: &str, n: usize) -> String { if s.chars().count() <= n { return s.into(); } let c: Vec<char> = s.chars().collect(); let i = (20..n).rev().find(|&i| matches!(c[i], '.' | ',') && c.get(i + 1) == Some(&' ')).unwrap_or(n - 1); let mut o: String = c[..i].iter().collect(); o.push('.'); o }
/// The shortest ways from one place that stay out of the other team's half, unless the plan ends there. Remembered, because plans are made often.
type Ways = std::rc::Rc<(Vec<f32>, Vec<usize>)>;
fn ways(m: &Map, a: usize, attack: bool, at: &str) -> Ways {
    thread_local! { static SEEN: std::cell::RefCell<std::collections::HashMap<(String, usize, bool, String), Ways>> = Default::default(); }
    let key = (m.name.clone(), a, attack, at.to_string()); if let Some(w) = SEEN.with(|s| s.borrow().get(&key).cloned()) { return w; }
    let n = m.nodes.len(); let size: Vec<f32> = m.edges.iter().map(|&(x, y)| length(&m.line(&[x, y]))).collect();
    let flood = |a: usize, tax: &dyn Fn(usize) -> f32| { let (mut d, mut from, mut done) = (vec![f32::MAX; n], vec![usize::MAX; n], vec![false; n]); d[a] = 0.0;
        while let Some(u) = (0..n).filter(|&i| !done[i] && d[i] < f32::MAX).min_by(|&x, &y| d[x].total_cmp(&d[y])) { done[u] = true; for (e, &(x, y)) in m.edges.iter().enumerate() { let v = if x == u { y } else if y == u { x } else { continue }; let q = d[u] + size[e] + tax(v); if q < d[v] { d[v] = q; from[v] = u; } } } (d, from) };
    let (x, y) = (m.node("Atk").unwrap_or(0), m.node("Def").unwrap_or(0)); let (own, foe) = if attack { (x, y) } else { (y, x) }; let (near, far) = (flood(own, &|_| 0.0).0, flood(foe, &|_| 0.0).0); let here = format!("{at} ");
    let w: Ways = flood(a, &|v| if v == foe || (!m.nodes[v].0.starts_with(&here) && far[v] < near[v]) { 900.0 } else { 0.0 }).into(); SEEN.with(|s| s.borrow_mut().insert(key, w.clone())); w
}
fn safe(m: &Map, a: usize, b: usize, attack: bool, at: &str) -> (f32, Vec<usize>) { let w = ways(m, a, attack, at); let mut r = vec![b]; while *r.last().unwrap() != a && w.1[*r.last().unwrap()] != usize::MAX { r.push(w.1[*r.last().unwrap()]); } r.reverse(); (w.0[b], r) }
/// The third step: who holds what once the spike is down, or how everyone comes back for the retake.
fn finish(out: &mut Tactic, t: &Tactic, m: &Map, who: &[usize; 5], smokers: &[usize]) {
    let at = aim(t, m); let walk = |a: usize, b: usize| safe(m, a, b, t.attack, &at).0; let last = |s: usize| *t.slots[s].route.last().unwrap(); let call = |s: usize| agents()[who[s]].name;
    let (Some(f), Some(site)) = (pro::after(m, &at), m.node(&format!("{at} Site"))) else { return }; let dot = |i: usize| (m.nodes[i].1, m.nodes[i].2);
    // everyone takes the nearest place that leaves good ones for the others
    let mut best = (f32::MAX, [0usize; 5]); let mut go = [0usize; 5];
    if t.attack { let cost: Vec<Vec<f32>> = (0..5).map(|s| (0..5).map(|h| walk(last(s), f.hold[h].0) + if (t.slots[s].role == 'S') != (h == 4) { 260.0 } else { 0.0 }).collect()).collect(); for n in 0..3125usize { let p = [n % 5, n / 5 % 5, n / 25 % 5, n / 125 % 5, n / 625]; if (0..5).any(|i| p[..i].contains(&p[i])) { continue; } let c: f32 = (0..5).map(|s| cost[s][p[s]]).sum(); if c < best.0 { best = (c, p); } } for s in 0..5 { go[s] = f.hold[best.1[s]].0; } }
    else { for n in 0..32usize { let p: [usize; 5] = std::array::from_fn(|i| n >> i & 1); let k: usize = p.iter().sum(); if !(2..=3).contains(&k) { continue; } let c: f32 = (0..5).map(|s| walk(last(s), f.meet[p[s]])).sum(); if c < best.0 { best = (c, p); } } for s in 0..5 { go[s] = f.meet[best.1[s]]; } }
    for s in 0..5 { let st = stops(&t.slots[s], 2); let x = &mut out.slots[s]; let from = *x.route.last().unwrap(); x.route.extend_from_slice(&safe(m, from, go[s], t.attack, &at).1[1..]); x.ends = vec![st[0], st[1], x.route.len() - 1];
        let look = if t.attack { f.hold[best.1[s]].1 } else { site }; let (a, b) = (m.at(go[s]), m.at(look)); let d = unit(a, b); let l = 11.0 * m.metre(); let q = (a.0 + d.0 * l, a.1 + d.1 * l); if t.attack { out.items.push(Item { step: 2, kind: 'C', who: s, pts: vec![dot(go[s]), ((q.0 as i32).clamp(LOW, HIGH), (q.1 as i32).clamp(LOW, HIGH))], text: "62".into(), keep: None, foe: false }); } }
    out.items.push(Item { step: 2, kind: 'P', who: 5, pts: vec![dot(site)], text: String::new(), keep: None, foe: false });
    // an ability that is still free keeps them off the spike, or hides the way back in
    let free = |s: usize, k: char| { let kit = &abilities()[who[s]]; let i = kit.kit.iter().position(|a| a.kind == k)?; let tag = format!("{}:{i}", kit.name); (!out.items.iter().any(|x| x.text == tag)).then_some((s, tag, kit.kit[i].name)) }; let put = |x: &(usize, String, &str), p: (i32, i32)| (x.0, x.1.clone(), p); let mut add = None;
    let odds = pro::site(&m.name, &at).map(|x| format!(" Pros win {}% from here.", x.1)).unwrap_or_default();
    let line = if t.attack { let lead = if t.site == "Mid" { format!("Nothing open by 0:40? Finish {at}.") } else { format!("Plant {at}, then spread out.") };
            match [2usize, 1, 4, 0, 3].iter().find_map(|&s| free(s, 'M')) { Some(x) => { add = Some(put(&x, dot(site))); format!("{lead} {} keeps {} for the defuse.", call(x.0), x.2) } None => format!("{lead}{odds}") } }
        else { let (a, b) = (say(m, f.meet[0]), say(m, f.meet[1])); match smokers.first() { Some(&s) => { let kit = &abilities()[who[s]]; if let Some(i) = kit.kit.iter().position(|a| a.kind == 'S' && !a.shape.turns()) { add = Some((s, format!("{}:{i}", kit.name), dot(f.wait))); } format!("They plant? Meet at {a} and {b}. {} closes {}.", call(s), say(m, f.wait)) } None => format!("They plant? Meet at {a} and {b}, then go in together.") } };
    if t.attack && t.site == "Mid" { if let Some(&s) = smokers.first() { let kit = &abilities()[who[s]]; if let Some(i) = kit.kit.iter().position(|a| a.kind == 'S') { for d in f.meet { let c = m.at(d); let pts = if kit.kit[i].shape.turns() { vec![dot(d), ((c.0 + 90.0) as i32, c.1 as i32)] } else { vec![dot(d)] }; out.items.push(Item { step: 2, kind: 'Z', who: s, pts, text: format!("{}:{i}", kit.name), keep: None, foe: false }); } } } }
    if let Some((who, text, p)) = add { out.items.push(Item { step: 2, kind: 'Z', who, pts: vec![p], text, keep: None, foe: false }); }
    out.steps.push(line);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn who(n: [&str; 5]) -> [usize; 5] { let a = agents(); n.map(|n| a.iter().position(|a| a.name == n).unwrap()) }
    fn built(m: &[Map]) -> Vec<Tactic> { parse_tactics(include_str!("tactics.txt"), m, Origin::BuiltIn) }
    #[test] fn every_agent_has_both_jobs() { for a in agents() { for s in ["A", "D"] { let l: Vec<&str> = include_str!("play.txt").lines().filter(|l| l.starts_with(&format!("{}|{s}|", a.name))).collect(); assert_eq!(l.len(), 1, "{} {s}", a.name); let p: Vec<&str> = l[0].split('|').collect();
        let kit = &abilities()[agents().iter().position(|x| x.name == a.name).unwrap()].kit; for u in p[3].split(';') { let k = ["C", "Q", "E", "X"].iter().position(|q| *q == &u[..1]).unwrap(); let n = kit[k].name; assert!(p[2].contains(n) || matches!((a.name, n), ("Hush", "Flow") | ("Raze", "Boom Bot") | ("Neon", "Relay Bolt")), "{} says nothing about {n}", a.name); } } } }
    #[test] fn any_team_gets_a_clean_plan() {
        let m = maps(); let ts = built(&m); let n = agents().len(); let mut seed = 7usize;
        for t in &ts { for _ in 0..40 { let mut a = [0; 5]; for k in 0..5 { loop { seed = (seed * 1103515245 + 12345) & 0x7fffffff; let x = (seed >> 9) % n; if !a[..k].contains(&x) { a[k] = x; break; } } }
            let p = tailor(t, &m[t.map], &a); for s in &p.slots { let x = &s.text; assert!(!x.contains(['{', '}', '|']) && x.ends_with('.') && x.len() > 12, "{x}"); assert!(x.chars().count() <= 122, "{} {x}", x.len()); assert!(a.contains(&s.agent.unwrap())); }
            assert!(p.idea.chars().count() <= 130, "{}", p.idea); for s in &p.steps { assert!(s.chars().count() <= 90 && !s.contains('{'), "{s}"); } assert!(p.items.len() >= 4); assert_eq!((p.steps.len(), step_count(&p)), (3, 3), "{}", p.name); let mut ends: Vec<usize> = p.slots.iter().map(|s| *s.route.last().unwrap()).collect(); ends.sort(); ends.dedup(); assert_eq!(ends.len(), if t.attack { 5 } else { 2 }); for s in &p.slots { for w in s.route.windows(2) { assert!(m[t.map].edges.iter().any(|&(a, b)| (a, b) == (w[0], w[1]) || (b, a) == (w[0], w[1])), "{}", p.name); } } assert!((0..5).all(|j| then(&p, &m[t.map], j).is_some())); for i in p.items.iter().filter(|i| i.kind == 'Z') { assert!(i.ability().is_some()); let an = i.text.split(':').next().unwrap(); assert_eq!(an, abilities()[p.slots[i.who].agent.unwrap()].name); }
            // everyone keeps the job the plan gave them
            let j = assign_team(&p, &a.map(|i| agents()[i].role), Some(&a)).0; for i in 0..5 { assert_eq!(p.slots[j[i]].agent, Some(a[i])); } } }
    }
    #[test] fn one_new_agent_changes_the_plan_for_everyone() {
        let m = maps(); let ts = built(&m); let (mut more, mut all) = (0, 0); let a = who(["Neon", "Sova", "Omen", "Chamber", "Yoru"]);
        for t in &ts { let p = tailor(t, &m[t.map], &a); for (k, n) in [(0, "Raze"), (1, "Breach"), (2, "Viper"), (3, "Cypher"), (4, "Skye")] { let mut b = a; b[k] = who([n; 5])[0]; let q = tailor(t, &m[t.map], &b); let texts = |p: &Tactic| p.slots.iter().map(|s| s.text.clone()).collect::<Vec<_>>(); let changed = texts(&p).iter().filter(|x| !texts(&q).contains(x)).count(); assert!(changed >= 2, "{} {n}: {:?}", p.name, texts(&q)); all += 1; more += (changed >= 3) as i32; } }
        println!("{more} of {all} change three jobs or more");
    }
    #[test] fn names_can_be_typed() { let a = agents(); let n = |s: &str, t: &[usize]| typed(s, t).ok().flatten().map(|i| a[i].name); assert_eq!(n("s", &[]), None); assert_eq!(n("so", &[]), Some("Sova")); assert_eq!(n("kay", &[]), Some("KAY/O")); assert_eq!(n("kj", &[]), Some("Killjoy")); assert!(typed("zz", &[]).is_err()); assert!(typed("so", &who(["Sova"; 5])).is_err()); }
    #[test] fn advice_sees_what_is_missing() { assert!(advice(&[]).contains("first pick is you")); assert!(advice(&who(["Jett", "Raze", "Sova", "Sage", "Cypher"])).contains("No controller")); assert!(advice(&who(["Jett", "Omen", "Sova", "Sage", "Cypher"])).contains("Good mix")); }
    #[test] #[ignore] fn show() { let m = maps(); let ts = built(&m); for a in [["Neon", "Sova", "Omen", "Chamber", "Yoru"], ["Neon", "Breach", "Omen", "Chamber", "Yoru"], ["Jett", "Reyna", "Sage", "Cypher", "Phoenix"], ["Raze", "Skye", "Viper", "Harbor", "Killjoy"]] { for t in ts.iter().filter(|t| m[t.map].name == "Haven") { let p = tailor(t, &m[t.map], &who(a)); println!("\n{} / {} / taste {}\n  {}\n  {:?}", p.name, a.join(" "), taste(t, &m[t.map], &who(a)), p.idea, p.steps); for s in &p.slots { println!("   {} {:9} {} -> {}", s.role, agents()[s.agent.unwrap()].name, s.text, m[t.map].nodes[*s.route.last().unwrap()].0); } } } }
    #[test] #[ignore] fn show_pro() { let m = maps(); let ts = built(&m); for k in 0..13 { let (c, _) = comp(&m[k].name); let a = who(c); println!("\n#### {} {}", m[k].name, c.join(" ")); for t in ts.iter().filter(|t| t.map == k) { let p = tailor(t, &m[k], &a); println!("{}{} {} [{}] w{}\n  {}\n  1 {}\n  2 {}\n  3 {}", if t.attack { "ATK " } else { "DEF " }, t.site, p.name, taste(t, &m[k], &a), pro::worth(&m[k].name, t.attack, &t.site), p.idea, p.steps[0], p.steps[1], p.steps[2]); for s in &p.slots { println!("   {} {:9} {} -> {}", s.role, agents()[s.agent.unwrap()].name, s.text, m[k].nodes[*s.route.last().unwrap()].0); } } } }
    /// The plans shown on the website: cargo test --lib site_plans -- --ignored --nocapture
    #[test] #[ignore] fn site_plans() { let m = maps(); let ts = built(&m); let ids: Vec<u64> = ts.iter().map(|t| id(t, &m)).collect(); let ag = agents();
        for k in 0..m.len() { for atk in [true, false] { let team = crate::pro::teams(&m[k].name).first().map_or_else(|| who(comp(&m[k].name).0), |s| s.team); let g = Game { map: k, agents: team, me: 0, first_attack: atk, rounds: vec![] }; let roles = team.map(|a| ag[a].role);
            for (i, _) in suggest(&ts, &ids, &g, &roles, &Ratings::default(), &m) { let p = tailor(&ts[i], &m[k], &team); let j = assign_team(&p, &roles, Some(&team)).0; let l = crate::coach::jobs(&p, &j, &team.map(|a| ag[a].name)); println!("@{}|{}|{}|{}|{}|{}|{}", m[k].name, in_ranked(&m[k].name), atk, p.name, p.idea, team.map(|a| ag[a].name).join(","), l.join("|")); } } } }
}
