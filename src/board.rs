//! Draws a map, a plan and everything placed on it, still or at a moment in time.
use core_logic::*;
use crate::{gfx::*, icons::icon};

pub struct Look<'a> { pub plan: Option<(&'a Tactic, &'a [usize; 5])>, pub items: &'a [Item], pub me: usize, /// Some(moment in steps) while playing or editing a step
    pub time: Option<f32>, /// the moment is part of a playback, so arrows come and go
    pub play: bool, pub camera: bool, /// how far it may draw past the square, sideways and up
    pub wide: (i32, i32), pub grow: f32, pub all: bool, pub image: Option<Image>, pub tint: bool, pub sel: Option<usize>, /// each player's agent: picture and name
    pub faces: [(Option<Image>, &'static str); 5], pub attack: bool, /// show one player's route and dim the others
    pub solo: Option<usize>, pub taste: Taste, /// each player's agent, by number; and which ability icons have arrived
    pub cast: [usize; 5], pub icons: &'a dyn Fn(usize) -> Option<Image>, pub heads: &'a dyn Fn(usize) -> Option<Image> }
/// What the person chose to see. Comes from Settings.
#[derive(Clone, Copy)] pub struct Taste { pub agents: f32, pub icons: f32, pub ranges: usize, pub names: usize, pub arrows: usize, pub foes: bool, pub trails: bool, pub alerts: bool, pub by_agent: bool, pub ghost: bool }
type P = (f32, f32);
fn dist(a: P, b: P) -> f32 { ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt() }
fn room(n: &str) -> f32 { if n.ends_with("Site") { 56.0 } else if matches!(n, "Atk" | "Def") { 44.0 } else if ["Lobby", "Courtyard", "Fountain", "Plaza", "Garden", "Yard", "Shop", "Market", "Restaurant", "Club", "Top", "Belt", "Kitchen", "Pillars", "Fountain", "Upper", "Canteen"].iter().any(|w| n.ends_with(w)) { 35.0 } else if ["Main", "Long", "Hall", "Back", "Blue", "Mound", "Cannon", "Green"].iter().any(|w| n.ends_with(w)) { 29.0 } else { 22.0 } }
const PI: f32 = std::f32::consts::PI;

pub fn board(s: &Surf, m: &Map, x: i32, y: i32, size: i32, l: &Look) {
    let whole = View::new(m, l.attack, x as f32, y as f32, size as f32); let mut v = View::new(m, l.attack, x as f32, y as f32, size as f32); let small = size < 420; let mut see = (0.0, 0.0, 1.0);
    if let (true, true, Some(t), Some((p, _))) = (l.play, l.camera, l.time, l.plan) { let (c, z) = camera(m, p, l.items, step_count(p), t); if z > 1.002 { let q = whole.to(c); let h = 0.5 / z; see = (((q.0 - x as f32) / size as f32 - h).max(0.0), ((q.1 - y as f32) / size as f32 - h).max(0.0), 1.0 / z); v.zoom(c, z); } }
    let k = v.k; let p2 = |a: f32, b: f32| v.to((a, b)); let scr = |q: Vec<P>| q.into_iter().map(|q| v.to(q)).collect::<Vec<P>>(); let pt = |i: usize| v.to(m.at(i));
    let all = (x - l.wide.0, y - l.wide.1, size + 2 * l.wide.0, size + 2 * l.wide.1); s.clip(Some(all)); if l.wide.0 > 0 { s.fill(all.0, all.1, all.2, all.3, PLATE); }
    let real = l.image.is_some_and(|i| { let (a, b, z) = m.image; let (q, r) = (whole.to((a, b)), whole.to((a + z, b + z))); let f = size as f32; s.map(i, v.turns(), l.tint, (x, y, size), ((q.0.min(r.0) - x as f32) / f, (q.1.min(r.1) - y as f32) / f, z * whole.k / f), see, l.wide.0) });
    if !real {
        s.fill(x, y, size, size, PLATE);
        for (grow, c) in [(2.6, EDGE), (0.0, FLOOR)] { for &(a, b) in &m.edges { s.lines(&scr(m.walk(a, b)), (44.0 + grow * 2.0) * k, c, 255); } for (i, n) in m.nodes.iter().enumerate() { let p = pt(i); s.square(p.0, p.1, (room(&n.0) + grow) * k, c); } }
        for (i, n) in m.nodes.iter().enumerate() { if n.0.ends_with("Site") { let p = pt(i); s.square(p.0, p.1, 48.0 * k, SITE); } }
    }
    for (i, n) in m.nodes.iter().enumerate() { if n.0.ends_with("Site") { let p = pt(i); s.label(p.0 as i32 - 15, p.1 as i32 - 15, 30, 30, &n.0[..1], H, TXT); } }
    if l.all && !l.play { for (i, n) in m.nodes.iter().enumerate() { let p = pt(i); if !n.0.ends_with("Site") { s.disc(p.0, p.1, 4.0, 0x5E8C9A, 255); } } }
    let show = |it: &Item| seen(it, l.time) && (l.taste.foes || !it.foe); let mut pins: Vec<(Image, P, f32, u32)> = vec![];
    let mut boxes: Vec<(i32, i32, i32, i32)> = vec![]; let col = |w: usize| if w < 5 { player(w) } else { TXT };
    let who = |it: &Item| match l.plan { Some((_, j)) if it.who < 5 => j.iter().position(|&x| x == it.who).unwrap_or(5), _ => it.who };
    // areas lie under the arrows
    let metre = m.metre() * k; let mut named = vec![false; l.items.len()];
    for (n, it) in l.items.iter().enumerate() { if !show(it) { continue; } let w = who(it);
        // a plan that only says "smoke" shows the smoke of whoever does that job
        let a = if it.kind == 'Z' { it.ability() } else if w < 5 { tool_of(l.cast[w], it.kind) } else { None }; let Some(a) = a else { continue }; named[n] = true; let p = p2(it.pts[0].0 as f32, it.pts[0].1 as f32); let rim = if it.foe { RED } else { col(w) }; let c = if it.foe { 0xFF4A5C } else if l.taste.by_agent { abilities()[a.icon / 4].colour } else { rim };
        let to = it.pts.get(1).map(|q| p2(q.0 as f32, q.1 as f32)).unwrap_or_else(|| { let d = aim(l, m, it, w, n); let q = v.to((it.pts[0].0 as f32 + d.0, it.pts[0].1 as f32 + d.1)); (q.0, q.1) }); let d = dist(p, to).max(0.01); let u = ((to.0 - p.0) / d, (to.1 - p.1) / d); let d = if it.pts.len() > 1 { d } else { 1e9 }; let age = l.time.map_or(9.0, |t| t - it.step as f32); let g = if l.play { ease(age * 4.5).max(0.1) } else { 1.0 };
        if l.taste.ranges < 2 { area(s, a, p, u, d, metre, g, c, if l.play { age } else { 0.6 }, l.taste.ranges == 1, k); }
        let big = (8.2 * l.taste.icons * k.max(0.55)).clamp(6.0, 15.0); let big = if let Shape::Circle(r) = a.shape { big.min((r * metre * 0.5).max(5.2)) } else { big } * if l.play { ease(age * 7.0).max(0.2) } else { 1.0 }; if let Some(i) = (l.icons)(a.icon) { pins.push((i, p, big, rim)); } else { s.disc(p.0, p.1, big * 0.8, 0x0B141C, 220); s.ring(p.0, p.1, big * 0.8, 1.6, rim, 255); }
        if l.sel == Some(n) { s.ring(p.0, p.1, big * 1.75, 1.8, TXT, 255); if a.shape.turns() && it.pts.len() > 1 { s.lines(&[p, to], 1.2, TXT, 110); s.disc(to.0, to.1, 7.0, TXT, 255); s.disc(to.0, to.1, 4.0, accent(), 255); } } }
    for (n, it) in l.items.iter().enumerate() { if !show(it) || named[n] || !matches!(it.kind, 'S' | 'M' | 'R') { continue; } let p = p2(it.pts[0].0 as f32, it.pts[0].1 as f32); let c = col(who(it)); let age = l.time.map_or(9.0, |t| t - it.step as f32); let pop = ease(age * 4.5).max(0.12);
        match it.kind {
            'S' => { let r = 47.0 * k * pop; s.disc(p.0, p.1, r, 0x9FB4C4, 130); s.disc(p.0, p.1, r * 0.72, 0xC6D4DE, 70); let turn = if l.play { age * 1.6 } else { 0.6 };
                for j in 0..5 { let a0 = turn * (1.0 + j as f32 * 0.16) + j as f32 * 1.3; let q = r * (0.35 + 0.12 * j as f32); let w: Vec<P> = (0..7).map(|i| { let a = a0 + i as f32 * 0.24; (p.0 + q * a.cos(), p.1 + q * a.sin()) }).collect(); s.lines(&w, 2.2 * k.max(0.5), 0xEAF1F5, 105); } s.ring(p.0, p.1, r, 1.8, c, 255); }
            'M' => { let r = 38.0 * k * pop; s.disc(p.0, p.1, r * 1.16, 0xFF5A1F, 50); s.disc(p.0, p.1, r, 0xFF6A2A, 135); let f = if l.play { 0.55 + 0.14 * (age * 15.0).sin() } else { 0.55 }; s.disc(p.0, p.1, r * f, 0xFFC04A, 150); s.ring(p.0, p.1, r, 1.8, 0xFFC27A, 255); }
            _ => { if l.play { for j in 0..2 { let f = (age * 1.6 + j as f32 * 0.5).fract(); s.ring(p.0, p.1, 66.0 * k * f.max(0.08), 2.0, c, (220.0 * (1.0 - f)) as u32); } } else { s.disc(p.0, p.1, 60.0 * k, c, 22); s.ring(p.0, p.1, 60.0 * k, 1.6, c, 150); } s.disc(p.0, p.1, 9.0 * k, c, 255); s.disc(p.0, p.1, 4.0 * k, PLATE, 255); }
        } if l.sel == Some(n) { s.ring(p.0, p.1, 54.0 * k, 1.5, TXT, 255); } }
    if let Some((p, jobs)) = l.plan {
        let n = step_count(p); let order: Vec<usize> = (0..5).filter(|&i| i != l.me).chain([l.me]).filter(|&i| i < 5).collect(); let t = l.time.unwrap_or(0.0); let step = (t.max(0.0) as usize).min(n - 1); let f = (t - step as f32).min(1.0); let lit = |i: usize| if l.solo.is_some_and(|q| q != i) { 40 } else { 255u32 };
        for &i in order.iter().filter(|_| l.taste.arrows < 2 || l.all && !l.play) { let sl = &p.slots[jobs[i]]; let path = core_logic::whole(m, sl, n); if length(&path) < 2.0 { continue; } let off = (i as f32 - 2.0) * 6.0 * k; let w = if i == l.me || l.solo == Some(i) { 7.5 } else { 5.6 } * k.max(0.42); let c = player(i); let a = lit(i); let shift = |q: Vec<P>| scr(q).into_iter().map(|q| (q.0 + off, q.1 + off * 0.6)).collect::<Vec<P>>();
            if l.play { // the arrow shoots ahead, the player follows and wipes it away
                let Some(q) = leg(m, sl, n, step) else { continue }; let q = shift(q); let len = length(&q); let (head, tail) = (len * ease((f - 0.03) / 0.25), len * walked(f)); let a = (a as f32 * (1.0 - ease((f - 0.80) / 0.14))) as u32; if a == 0 || head - tail < 3.0 { continue; }
                let d = (1.0 - walked(f) * 5.0).max(0.0); if d > 0.0 { s.disc(q[0].0, q[0].1, w * 2.0, c, (a as f32 * 0.25 * d) as u32); s.disc(q[0].0, q[0].1, w * 1.15, c, (a as f32 * d) as u32); } arrow(s, &part(&q, tail, head), w, c, a, l.taste.arrows == 0);
            } else if l.time.is_some() { s.lines(&shift(path), w * 0.5, c, 60); if let Some(q) = leg(m, sl, n, step) { arrow(s, &shift(q), w, c, a, l.taste.arrows == 0); } }
            else { let q = shift(path); let g = ease(l.grow * 1.5 - i as f32 * 0.11); if g > 0.02 { s.disc(q[0].0, q[0].1, w * 1.1, c, a); arrow(s, &part(&q, 0.0, length(&q) * g), w, c, a, l.taste.arrows == 0); } } }
        // tiles push each other apart instead of overlapping
        let r0 = (22.0 * k * l.taste.agents).clamp(if small { 10.5 } else { 11.0 }, 36.0); let gap = r0 * 2.0 + 7.0; let mut base = [(0.0, 0.0); 5]; let mut taken: Vec<P> = vec![];
        for &i in &order { let sl = &p.slots[jobs[i]]; base[i] = match l.time { Some(t) => v.to(position(m, sl, n, t)), None => { let q = scr(core_logic::whole(m, sl, n)); let most = length(&q) * 0.85; let mut d = gap * 0.7; let mut o = *cut(&q, d.min(most)).last().unwrap(); while d < most && taken.iter().any(|b| dist(*b, o) < gap * 0.95) { d += gap * 0.25; o = *cut(&q, d.min(most)).last().unwrap(); } o } }; taken.push(base[i]); }
        let mut q = base; for (i, o) in q.iter_mut().enumerate() { let a = i as f32 * 2.0 * PI / 5.0 + 0.4; o.0 += a.cos() * 0.8; o.1 += a.sin() * 0.8; if let Some(t) = l.time { let e = v.to(position(m, &p.slots[jobs[i]], n, t + 0.45)); let d = dist(base[i], e); let z = (d * 0.3).min(6.0) / d.max(0.01); o.0 += (e.0 - base[i].0) * z; o.1 += (e.1 - base[i].1) * z; } }
        for _ in 0..16 { for a in 0..4 { for b in a + 1..5 { let d = dist(q[a], q[b]).max(0.01); if d < gap { let h = (gap - d) / 2.0 / d; let e = ((q[b].0 - q[a].0) * h, (q[b].1 - q[a].1) * h); q[a].0 -= e.0; q[a].1 -= e.1; q[b].0 += e.0; q[b].1 += e.1; } } } }
        let (lo, hi) = (r0 + 8.0, size as f32 - r0 - 8.0); for o in &mut q { o.0 = o.0.clamp(x as f32 + lo, x as f32 + hi); o.1 = o.1.clamp(y as f32 + lo, y as f32 + hi); }
        if l.taste.ghost && l.all && !l.play && step > 0 { for i in 0..5 { let g = v.to(position(m, &p.slots[jobs[i]], n, step as f32 - 0.01)); if dist(g, q[i]) > r0 * 1.6 { let (im, name) = l.faces[i]; s.tile(im, name, g.0, g.1, r0 * 0.72, mix(PLATE, player(i), 0.3), false, false); s.round(g.0 - r0 * 0.9, g.1 - r0 * 0.9, r0 * 1.8, r0 * 1.8, r0 * 0.35, PLATE, 120); } } }
        for &i in &order { let sl = &p.slots[jobs[i]]; let c = player(i); let (im, name) = l.faces[i]; let o = q[i]; let w = walked(f); let goes = l.play && t < n as f32 && leg(m, sl, n, step).is_some(); let on = goes && w > 0.01 && w < 0.99; let dim = l.solo.is_some_and(|q| q != i);
            let sq = |p: P, r: f32, a: f32| s.round(p.0 - r, p.1 - r, r * 2.0, r * 2.0, r * 0.38, c, a as u32);
            if goes && f < 0.2 { let g = f / 0.2; let r = r0 * (1.1 + g * 0.9); s.round_line(o.0 - r, o.1 - r, r * 2.0, r * 2.0, r * 0.4, 2.0, c, (190.0 * (1.0 - g)) as u32); }
            if goes && f > 0.76 { let g = (f - 0.76) / 0.24; let r = r0 * (1.0 + g * 1.5); s.round_line(o.0 - r, o.1 - r, r * 2.0, r * 2.0, r * 0.45, 2.4, c, (230.0 * (1.0 - g)) as u32); }
            if on { let d = (o.0 - base[i].0, o.1 - base[i].1); for j in (1..if l.taste.trails { 4 } else { 1 }).rev() { let g = v.to(position(m, sl, n, (t - 0.028 * j as f32).max(step as f32))); sq((g.0 + d.0, g.1 + d.1), r0 * (1.0 - 0.13 * j as f32), 84.0 / j as f32); }
                let (a, b) = (v.to(position(m, sl, n, (t - 0.02).max(step as f32))), v.to(position(m, sl, n, t + 0.02))); let d = dist(a, b); if d > 0.05 { let u = ((b.0 - a.0) / d, (b.1 - a.1) / d); let e = r0 * 1.42 / u.0.abs().max(u.1.abs()).max(0.78); let h = (o.0 + u.0 * (e + 5.0), o.1 + u.1 * (e + 5.0)); let z = (r0 * 0.34).max(4.0); s.shape(&[(h.0 + u.0 * z, h.1 + u.1 * z), (h.0 - u.1 * z * 0.9 - u.0 * z * 0.3, h.1 + u.0 * z * 0.9 - u.1 * z * 0.3), (h.0 + u.1 * z * 0.9 - u.0 * z * 0.3, h.1 - u.0 * z * 0.9 - u.1 * z * 0.3)], c); } }
            s.tile(im, name, o.0, o.1, (r0 * 2.0).round() / 2.0, if dim { mix(PLATE, c, 0.35) } else { c }, i == l.me, on || l.solo == Some(i)); boxes.push(((o.0 - r0) as i32, (o.1 - r0) as i32, (r0 * 2.0) as i32, (r0 * 2.0) as i32)); }
        // a warning next to whoever is about to meet an enemy
        if l.play && l.taste.alerts && f > 0.34 && t < n as f32 { let mut told = vec![]; for it in l.items.iter().filter(|i| i.kind == 'E' && i.step == step) { let e = (it.pts[0].0 as f32, it.pts[0].1 as f32); let near = (0..5).map(|i| (dist(position(m, &p.slots[jobs[i]], n, step as f32 + 0.99), e), i)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap(); if near.0 < 230.0 && !told.contains(&near.1) { told.push(near.1); } }
            let g = ease((f - 0.34) / 0.09); let z = r0 * (0.6 + 0.4 * g + 0.25 * (g * PI).sin()); let a = (255.0 * g * (1.0 - ease((f - 0.9) / 0.1))) as u32; for i in told { let o = (q[i].0 + r0 * 1.45, q[i].1 - r0 * 0.5); s.glow(&[(o.0 + z * 0.32, o.1 - z * 0.95), (o.0 + z * 0.08, o.1 + z * 0.1)], z * 0.3, ALERT, a); s.disc(o.0 - z * 0.06, o.1 + z * 0.62, z * 0.19, ALERT, a); } }
    }
    for &(i, p, r, c) in &pins { let q = r + 2.6; s.round(p.0 - q - 1.4, p.1 - q - 1.4, q * 2.0 + 2.8, q * 2.0 + 2.8, q * 0.42, c, 255); s.round(p.0 - q, p.1 - q, q * 2.0, q * 2.0, q * 0.36, 0x0C1620, 255); s.glyph(i, p.0, p.1, r); }
    for (n, it) in l.items.iter().enumerate() { if !show(it) || named[n] { continue; } let p = p2(it.pts[0].0 as f32, it.pts[0].1 as f32); let c = if it.foe { RED } else { col(who(it)) }; let age = l.time.map_or(9.0, |t| t - it.step as f32); let r = (15.0 * k).clamp(7.5, 20.0) * if l.play { ease(age * 7.0).max(0.1) } else { 1.0 }; let path = || it.pts.iter().map(|q| p2(q.0 as f32, q.1 as f32)).collect::<Vec<_>>();
        match it.kind {
            // whoever has this job carries no flash, so it's just a spot to use something on
            'F' if it.who < 5 => { s.disc(p.0, p.1, r * 1.3, c, 50); s.ring(p.0, p.1, r * 1.3, 1.8, c, 230); s.disc(p.0, p.1, r * 0.35, c, 255); }
            'F' => { let b = r * if l.play { 1.0 + 0.5 * (age * 9.0).sin().abs() } else { 1.0 }; if l.play { s.disc(p.0, p.1, b * 2.6, 0xFFF3B8, 34); s.disc(p.0, p.1, b * 1.7, 0xFFF3B8, 60); } let v: Vec<_> = (0..16).map(|i| { let a = i as f32 * PI / 8.0; let q = if i % 2 == 0 { b } else { b * 0.45 }; (p.0 + q * a.cos(), p.1 + q * a.sin()) }).collect(); s.shape(&v, 0xFFF3B8); s.disc(p.0, p.1, b * 0.28, c, 255); }
            'T' => { s.shape(&[(p.0, p.1 - r), (p.0 + r, p.1), (p.0, p.1 + r), (p.0 - r, p.1)], c); let q = r * 0.5; s.shape(&[(p.0, p.1 - q), (p.0 + q, p.1), (p.0, p.1 + q), (p.0 - q, p.1)], PLATE); }
            'W' => { let v = path(); let g = if l.play { part(&v, 0.0, length(&v) * ease(age * 4.0)) } else { v }; s.glow(&g, 9.0 * k, c, 255); s.lines(&g, 2.5 * k, 0xFFFFFF, 130); }
            'D' => { let v = path(); let g = if l.play { part(&v, 0.0, length(&v) * ease(age * 2.5)) } else { v }; s.glow(&g, 5.0 * k.max(0.45), c, 255); }
            'E' => { if l.play { let g = (age * 1.8).fract(); let q = r * (1.1 + g * 1.3); s.round_line(p.0 - q, p.1 - q, q * 2.0, q * 2.0, q * 0.4, 2.0, RED, (190.0 * (1.0 - g)) as u32); } let q = r * 1.1; s.round(p.0 - q - 3.0, p.1 - q - 3.0, q * 2.0 + 6.0, q * 2.0 + 6.0, q * 0.5, RED, 60); s.round(p.0 - q, p.1 - q, q * 2.0, q * 2.0, q * 0.38, RED, 255); if let Some(h) = agents().iter().position(|a| a.name == it.text) { let r0 = (20.0 * k * l.taste.agents).clamp(10.0, 32.0) * if l.play { ease(age * 7.0).max(0.1) } else { 1.0 }; s.tile((l.heads)(h), agents()[h].name, p.0, p.1, r0, RED, false, l.sel == Some(n)); boxes.push(((p.0 - r0) as i32, (p.1 - r0) as i32, (r0 * 2.0) as i32, (r0 * 2.0) as i32)); continue; } let q = r * 0.46; for d in [1.0, -1.0] { s.lines(&[(p.0 - q, p.1 - q * d), (p.0 + q, p.1 + q * d)], 2.6, TXT, 255); } }
            'P' => { let r = r * 1.15; let q = r; if l.play { let g = (age * 2.2).fract(); s.ring(p.0, p.1, r * (1.0 + g * 1.6), 2.0, accent(), (200.0 * (1.0 - g)) as u32); } s.round(p.0 - q, p.1 - q, q * 2.0, q * 2.0, q * 0.35, accent(), 255); icon(s, "spike", p.0, p.1, q * 1.7, BG, accent()); }
            'L' => { let v = path(); let len = length(&v); arrow(s, &part(&v, 0.0, len * if l.play { ease(age * 3.0) } else { 1.0 }), 5.5 * k.max(0.45), c, 255, l.taste.arrows == 0); }
            'C' => { let v = path(); let (a, b) = (v[0], v[1]); let d = dist(a, b).max(1.0); let half = it.text.parse::<f32>().unwrap_or(60.0).to_radians() / 2.0; let e = (b.1 - a.1).atan2(b.0 - a.0); let g = if l.play { ease(age * 4.0).max(0.05) } else { 1.0 }; let mut w = vec![a]; for i in 0..=14 { let q = e - half * g + half * g * 2.0 * i as f32 / 14.0; w.push((a.0 + d * q.cos(), a.1 + d * q.sin())); } s.tint(&w, c, 62); w.push(a); s.lines(&w, 1.6, c, 190); s.disc(a.0, a.1, 4.0, c, 255); if l.sel == Some(n) { s.disc(b.0, b.1, 7.0, TXT, 255); s.disc(b.0, b.1, 4.0, accent(), 255); } }
            'I' => { let q = r * 1.25; s.disc(p.0, p.1, q + 1.8, c, 255); s.disc(p.0, p.1, q, 0x0C1620, 255); icon(s, &it.text, p.0, p.1, q * 1.3, TXT, 0x0C1620); }
            'X' => { let text = if it.text.is_empty() { "Type text" } else { &it.text }; let w = s.width(text, B) + 18; let (a, b) = ((p.0 as i32 - w / 2).clamp(x, x + size - w.min(size)), p.1 as i32 - 12); s.round(a as f32, b as f32, w as f32, 24.0, 6.0, PLATE, 225); s.round_line(a as f32, b as f32, w as f32, 24.0, 6.0, 1.4, c, 255); s.text(a, b, w, 24, text, B, TXT, CENTER); boxes.push((a, b, w, 24)); }
            _ => {} }
        if l.sel == Some(n) && !matches!(it.kind, 'S' | 'M' | 'R' | 'X') { s.ring(p.0, p.1, 26.0 * k.max(0.5), 1.5, TXT, 255); } }
    let used: Vec<usize> = l.plan.map(|(p, _)| p.slots.iter().filter_map(|q| if q.spots.is_empty() { q.route.last().copied() } else { None }).collect()).unwrap_or_default(); let site = |n: &str| n.ends_with("Site"); let rank = |i: usize| if matches!(m.nodes[i].0.as_str(), "Atk" | "Def") { 1 } else if used.contains(&i) { 2 } else { 3 };
    let mut o: Vec<usize> = (0..m.nodes.len()).filter(|&i| !site(&m.nodes[i].0)).collect(); o.sort_by_key(|&i| rank(i)); let edge = |p: P| p.0 < x as f32 || p.1 < y as f32 || p.0 > (x + size) as f32 || p.1 > (y + size) as f32;
    for i in o { let n = match m.nodes[i].0.as_str() { "Atk" => "Attackers", "Def" => "Defenders", q => q }; let r = rank(i); let p = pt(i); if l.taste.names == 2 || r == 3 && (small || real && (!l.all || l.play) && l.taste.names == 0) || r == 1 && l.play || edge(p) { continue; } let w = n.len() as i32 * 7 + 4; let g = (room(&m.nodes[i].0) * k) as i32;
        if l.play { s.label(p.0 as i32 - w / 2, (p.1 + (22.0 * k).clamp(10.0, 30.0) + 4.0) as i32, w, 16, n, S, 0xB4CCD4); continue; } // in motion, names stay where they are
        for (dx, dy) in [(-w / 2, -8), (-w / 2, -g - 15), (-w / 2, g), (g + 2, -8), (-w - g - 2, -8)] { let dy = if l.all && dy == -8 && dx == -w / 2 { 5 } else { dy }; let b = ((p.0 as i32 + dx).clamp(x + 1, x + size - w - 1), (p.1 as i32 + dy).clamp(y + 1, y + size - 18), w, 16); if boxes.iter().any(|c| b.0 < c.0 + c.2 && c.0 < b.0 + b.2 && b.1 < c.1 + c.3 && c.1 < b.1 + b.3) { continue; } s.label(b.0, b.1, w, 16, n, S, if r < 3 { TXT } else { 0x9DB8C2 }); boxes.push(b); break; } }
    s.clip(None);
}
/// A small title that slides in at the top of the map when a step starts.
pub fn caption(s: &Surf, x: i32, y: i32, size: i32, step: usize, f: f32, t: &str) {
    let g = ease(f / 0.16); let x = x + 12 - (11.0 * (1.0 - g)) as i32; let n = format!("Step {}", step + 1); let (a, w) = (s.width(&n, B) + 20, (s.width(t, T) + 24).min(size - 100)); let on = (255.0 * g.max(0.25)) as u32; if g < 0.12 { return; }
    s.round(x as f32, y as f32 + 12.0, (a + w) as f32, 32.0, 8.0, 0x0B1B25, on * 9 / 10); s.round(x as f32, y as f32 + 12.0, a as f32, 32.0, 8.0, accent(), on); s.text(x, y + 12, a, 32, &n, B, BG, CENTER); s.text(x + a + 10, y + 12, w - 14, 32, t, T, TXT, LEFT);
}
/// Smokes, traps, walls and the spike usually stay. Everything else belongs to its step.
pub fn seen(i: &Item, t: Option<f32>) -> bool { match t { None => !matches!(i.kind, 'D' | 'X' | 'E' | 'C' | 'L') || i.step == 0, Some(t) => { let a = t - i.step as f32; a >= 0.0 && (i.stays() || a < 1.0) } } }
/// Where an ability points when the plan doesn't say: away from the player who uses it.
fn aim(l: &Look, m: &Map, it: &Item, w: usize, _n: usize) -> P { let at = (it.pts[0].0 as f32, it.pts[0].1 as f32); let from = match l.plan { Some((p, j)) if w < 5 => position(m, &p.slots[j[w]], step_count(p), it.step as f32 + 0.5), _ => m.at(m.node(if l.attack { "Atk" } else { "Def" }).unwrap_or(0)) }; let d = dist(from, at); if d < 4.0 { (0.0, 40.0) } else { ((at.0 - from.0) / d * 40.0, (at.1 - from.1) / d * 40.0) } }
/// The ground an ability covers, at its true size. `g` is how far it has opened, `plain` draws only the outline.
#[allow(clippy::too_many_arguments)]
fn area(s: &Surf, a: &Ability, p: P, u: P, pull: f32, metre: f32, g: f32, c: u32, age: f32, plain: bool, k: f32) {
    let n = (-u.1, u.0); let at = |f: f32, q: f32| (p.0 + u.0 * f + n.0 * q, p.1 + u.1 * f + n.1 * q); let wave = (age * 5.0).sin();
    let solid = |v: &[P], al: u32| { if !plain { s.tint(v, c, al); } let mut w = v.to_vec(); w.push(v[0]); s.lines(&w, 1.8, c, 235); };
    match a.shape {
        Shape::Circle(r) => { let r = r * metre * g; let wide = r > 90.0 * k; if !plain { match a.look {
                "smoke" => { s.disc(p.0, p.1, r, mix(c, 0x8FA3B8, 0.45), 175); s.disc(p.0, p.1, r * 0.74, mix(c, 0xDDE6EE, 0.55), 62); for j in 0..5 { let b = age * (1.0 + j as f32 * 0.16) + j as f32 * 1.3; let q = r * (0.42 + 0.12 * j as f32); let w: Vec<P> = (0..7).map(|i| { let b = b + i as f32 * 0.24; (p.0 + q * b.cos(), p.1 + q * b.sin()) }).collect(); s.lines(&w, (r * 0.045).max(1.0), 0xFFFFFF, 84); } }
                "fire" => { s.disc(p.0, p.1, r * 1.1, c, 45); s.disc(p.0, p.1, r, c, 110); s.disc(p.0, p.1, r * (0.62 + 0.08 * wave), mix(c, 0xFFF0B0, 0.5), 105); for j in 0..6 { let b = j as f32 * PI / 3.0 + age * 0.9; let q = r * 0.72; s.disc(p.0 + q * b.cos(), p.1 + q * b.sin(), r * 0.16, mix(c, 0xFFFFFF, 0.4), 120); } }
                "blast" => { s.disc(p.0, p.1, r, c, if wide { 26 } else { 78 }); s.disc(p.0, p.1, r * 0.45, mix(c, 0xFFFFFF, 0.35), if wide { 16 } else { 90 }); }
                "trap" => { s.disc(p.0, p.1, r, c, if wide { 16 } else { 40 }); for j in 0..12 { let b = j as f32 * PI / 6.0 + age * 0.25; let w: Vec<P> = (0..4).map(|i| { let b = b + i as f32 * 0.085; (p.0 + r * 0.86 * b.cos(), p.1 + r * 0.86 * b.sin()) }).collect(); s.lines(&w, 1.4, c, 170); } }
                "scan" => { s.disc(p.0, p.1, r, c, if wide { 14 } else { 36 }); let q = (age * 1.3).fract(); s.ring(p.0, p.1, r * q.max(0.05), 2.0, c, (190.0 * (1.0 - q)) as u32); }
                _ => { s.disc(p.0, p.1, r, c, if wide { 22 } else { 84 }); s.disc(p.0, p.1, r * 0.66, mix(c, 0xFFFFFF, 0.2), if wide { 8 } else { 44 }); } } }
            s.ring(p.0, p.1, r, 2.0, c, 245); }
        Shape::Box(len, w, gap) => { // long ones can be shortened by pulling the handle back
            let (gap, w) = (gap * metre, w * metre / 2.0); let len = if a.look == "lane" || a.name == "Fault Line" { (len * metre).min((pull - gap).max(metre * 3.0)) } else { len * metre } * g; let v = [at(gap, -w), at(gap + len, -w), at(gap + len, w), at(gap, w)];
            if a.look == "lane" { s.glow(&[v[0], v[1]], 3.4 * k.max(0.5), c, 255); s.glow(&[v[3], v[2]], 3.4 * k.max(0.5), c, 255); if !plain { s.tint(&v, c, 34); } } else { solid(&v, 58); if !plain { let mut f = (age * 0.6).fract() * 34.0 * k; while f < len { let q = (len - f).min(w * 0.5); s.lines(&[at(gap + f, -w * 0.5), at(gap + f + q, 0.0), at(gap + f, w * 0.5)], 1.8 * k.max(0.5), c, 120); f += 34.0 * k; } } } }
        Shape::Cone(len, deg) => { let r = len * metre * g; let h = deg.to_radians() / 2.0; let e = u.1.atan2(u.0); let mut w = vec![p]; for i in 0..=18 { let q = e - h + h * i as f32 / 9.0; w.push((p.0 + r * q.cos(), p.1 + r * q.sin())); } solid(&w, 46); if !plain { let q = (age * 1.1).fract(); let w: Vec<P> = w[1..].iter().map(|e| (p.0 + (e.0 - p.0) * q, p.1 + (e.1 - p.1) * q)).collect(); s.lines(&w, 2.0, c, (170.0 * (1.0 - q)) as u32); } }
        Shape::Across(_) | Shape::Ahead(_) => { let (x, y) = match a.shape { Shape::Across(l) => { let h = if a.look == "wire" { (l * metre / 2.0).min(pull.max(metre)) } else { l * metre / 2.0 } * g; (-h, h) } Shape::Ahead(l) => (0.0, (l * metre).min(pull.max(metre * 2.0)) * g), _ => (0.0, 0.0) }; let v = [at(x, 0.0), at(y, 0.0)];
            let w = match a.look { "wire" => 2.2, "ice" => 8.0, _ => 5.5 } * k.max(0.5); s.glow(&v, w, c, 255); if a.look == "ice" { for j in -1..=1 { let f = (y - x) / 4.0 * j as f32; s.lines(&[at(f, -w * 0.5), at(f, w * 0.5)], 1.4, 0x0C1620, 200); } } else if a.look == "wire" { s.disc(v[0].0, v[0].1, 3.6, c, 255); s.disc(v[1].0, v[1].1, 3.6, c, 255); } else { s.lines(&v, w * 0.3, 0xFFFFFF, 130); } }
        Shape::Path(l) => { let l = (l * metre).min(pull.max(metre * 2.0)) * g; arrow(s, &[p, at(l, 0.0)], 4.2 * k.max(0.5), c, 235, true); }
        Shape::Cross(l) => { let l = l * metre * g; for f in [PI / 4.0, -PI / 4.0] { let (sn, cs) = f.sin_cos(); let d = (u.0 * cs - u.1 * sn, u.0 * sn + u.1 * cs); s.glow(&[(p.0 - d.0 * l, p.1 - d.1 * l), (p.0 + d.0 * l, p.1 + d.1 * l)], 4.5 * k.max(0.5), c, 255); } }
        Shape::Spot => if a.look == "flash" { let b = 15.0 * k.max(0.6) * (1.0 + 0.16 * wave); let v: Vec<P> = (0..16).map(|i| { let a = i as f32 * PI / 8.0 + 0.2; let q = b * if i % 2 == 0 { 2.0 } else { 1.05 }; (p.0 + q * a.cos(), p.1 + q * a.sin()) }).collect(); if !plain { s.disc(p.0, p.1, b * 2.4, 0xFFF6CF, 34); s.tint(&v, mix(c, 0xFFF6CF, 0.6), 150); } } else if !plain { s.disc(p.0, p.1, 17.0 * k.max(0.6) * g, c, 46); },
    }
}
/// A glowing line with an open head.
fn arrow(s: &Surf, q: &[P], w: f32, c: u32, a: u32, light: bool) {
    if q.len() < 2 { return; } let e = q[q.len() - 1]; let len = length(q); let b = *cut(q, (len - w * 2.6).max(0.0)).last().unwrap(); let d = dist(b, e); if d < 0.5 { return s.strokes(&[q], w, light, c, a); } let (ux, uy) = ((e.0 - b.0) / d, (e.1 - b.1) / d); let h = (w * 4.6).min(len * 0.8 + w);
    let side = |g: f32| { let (sn, cs) = (g * 0.56f32).sin_cos(); (e.0 - h * (ux * cs - uy * sn), e.1 - h * (uy * cs + ux * sn)) }; s.strokes(&[q, &[side(1.0), e, side(-1.0)]], w, light, c, a);
}
