//! What pro teams did this season: which teams they brought, where they planted and how often it worked. Plain numbers, read from pro.txt.
use crate::*;
use std::sync::OnceLock;
#[derive(Debug)] pub struct Squad { pub map: &'static str, pub team: [usize; 5], pub played: i32, pub won: i32 }
#[derive(Debug)] pub struct Stats { pub map: &'static str, pub maps: i32, pub attack: i32, pub pistol: i32, pub plant: i32, /// site, share of the plants, rounds won after a plant
    pub sites: Vec<(&'static str, i32, i32)> }
fn rows(k: &'static str) -> impl Iterator<Item = Vec<&'static str>> { include_str!("pro.txt").lines().map(|l| l.split('|').collect::<Vec<_>>()).filter(move |p| p[0] == k) }
fn squads() -> &'static [Squad] { static S: OnceLock<Vec<Squad>> = OnceLock::new(); S.get_or_init(|| { let a = agents(); rows("C").map(|p| { let mut t = [0; 5]; for (i, n) in p[2].split(',').enumerate() { t[i] = a.iter().position(|a| a.name == n).unwrap(); } Squad { map: p[1], team: t, played: p[3].parse().unwrap(), won: p[4].parse().unwrap() } }).collect() }) }
pub fn stats(map: &str) -> Option<&'static Stats> { static S: OnceLock<Vec<Stats>> = OnceLock::new(); S.get_or_init(|| rows("S").map(|p| { let n = |i: usize| p[i].parse().unwrap(); Stats { map: p[1], maps: n(2), attack: n(3), pistol: n(4), plant: n(5), sites: p[6].split(',').map(|s| { let q: Vec<&str> = s.split(':').collect(); (q[0], q[1].parse().unwrap(), q[2].parse().unwrap()) }).collect() } }).collect()).iter().find(|s| s.map == map) }
/// The teams of a map, best first. Few maps count for less, so one lucky weekend doesn't win.
pub fn teams(map: &str) -> Vec<&'static Squad> { let all = stats(map).map_or(0, |s| s.maps); let mut v: Vec<&Squad> = squads().iter().filter(|s| s.map == map).collect(); v.sort_by_key(|s| { let often = s.played * 100 >= all * 12; (!often, -((s.won + 20) * 10000 / (s.played + 40))) }); v }
fn same(a: &[usize; 5], b: &[usize; 5]) -> usize { a.iter().filter(|x| b.contains(x)).count() }
pub fn known(map: &str, team: &[usize; 5]) -> Option<&'static Squad> { teams(map).into_iter().find(|s| same(&s.team, team) == 5) }
/// Two mixes that work on any map, for when there's no pro team left to show.
const GOOD: [[&str; 5]; 2] = [["Jett", "Sova", "Omen", "Killjoy", "Skye"], ["Raze", "Fade", "Clove", "Cypher", "KAY/O"]];
/// Every team the button goes through on a map, in order, and whether pros played it: the pro teams first, then the good mixes.
pub fn choices(map: &str) -> Vec<([usize; 5], bool)> { let a = agents(); let ids = |n: [&str; 5]| n.map(|n| a.iter().position(|a| a.name == n).unwrap()); let mut v: Vec<_> = teams(map).iter().map(|s| (s.team, true)).collect(); let (c, pro) = comp(map); if v.is_empty() && pro { v.push((ids(c), true)); } v.extend(GOOD.map(|g| (ids(g), false))); v }
/// The team after this one. A team that isn't on the list starts at the top.
pub fn next(map: &str, team: &[usize; 5]) -> ([usize; 5], bool) { let v = choices(map); let i = v.iter().position(|c| same(&c.0, team) == 5).map_or(0, |i| (i + 1) % v.len()); v[i] }
/// For a team that is one agent away from a pro team that won at least half its maps: who to swap, and for whom.
pub fn nearly(map: &str, team: &[usize; 5]) -> Option<(usize, usize, &'static Squad)> { let s = teams(map).into_iter().filter(|s| s.won * 2 >= s.played).find(|s| same(&s.team, team) == 4)?; Some((*team.iter().find(|x| !s.team.contains(x))?, *s.team.iter().find(|x| !team.contains(x))?, s)) }
pub fn site(map: &str, site: &str) -> Option<(i32, i32)> { stats(map)?.sites.iter().find(|s| s.0 == site).map(|s| (s.1, s.2)) }
/// The site pros plant most on a map.
pub fn favourite(map: &str) -> Option<&'static str> { stats(map)?.sites.iter().max_by_key(|s| s.1).map(|s| s.0) }
/// A small push for the places that really work, in points of fit.
pub fn worth(map: &str, attack: bool, at: &str) -> i32 { let Some(s) = stats(map) else { return 0 }; let Some((share, won)) = site(map, at) else { return 0 }; let usual = 100 / s.sites.len() as i32; if attack { (share - usual) / 4 + (won - 69) / 2 } else { (share - usual) / 3 } }

/// Where five attackers hold once the spike is down, and how defenders come back.
pub struct After { pub hold: [(usize, usize); 5], pub meet: [usize; 2], pub wait: usize }
pub fn after(m: &Map, site: &str) -> Option<After> { let l = include_str!("after.txt").lines().map(|l| l.split('|').collect::<Vec<_>>()).find(|p| p.len() == 5 && p[0] == m.name && p[1] == site)?; let n = |s: &str| m.node(s);
    let mut hold = [(0, 0); 5]; for (i, h) in p5(l[2]).enumerate() { let (a, b) = h.split_once('>')?; hold[i] = (n(a)?, n(b)?); } let (a, b) = l[3].split_once(',')?; Some(After { hold, meet: [n(a)?, n(b)?], wait: n(l[4])? }) }
fn p5(s: &str) -> impl Iterator<Item = &str> { s.split(',').take(5) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn every_site_has_an_after() { for m in maps() { for s in ["A", "B", "C"] { if m.node(&format!("{s} Site")).is_none() { continue; } let a = after(&m, s).unwrap_or_else(|| panic!("{} {s}", m.name)); let mut h: Vec<usize> = a.hold.iter().map(|h| h.0).collect(); h.sort(); h.dedup(); assert_eq!(h.len(), 5, "{} {s}", m.name); assert_ne!(a.meet[0], a.meet[1]); } } }
    #[test] fn the_numbers_add_up() { let mut n = 0; for m in maps() { let Some(s) = stats(&m.name) else { continue }; n += 1; let all: i32 = s.sites.iter().map(|x| x.1).sum(); assert!((99..=101).contains(&all)); for x in teams(&m.name) { assert!(x.won <= x.played && x.played <= s.maps); let mut t = x.team; t.sort(); assert!(t.windows(2).all(|w| w[0] != w[1])); } } assert_eq!(n, 8); }
    #[test] fn one_swap_is_found() { let a = agents(); let w = |n: [&str; 5]| n.map(|n| a.iter().position(|a| a.name == n).unwrap()); let (out, put, s) = nearly("Sunset", &w(["Neon", "Sova", "Omen", "Chamber", "Jett"])).unwrap(); assert_eq!((a[out].name, a[put].name, s.won), ("Jett", "Sage", 11)); assert!(known("Haven", &w(["Phoenix", "Cypher", "Omen", "Sova", "Neon"])).is_some()); assert!(nearly("Haven", &w(["Jett", "Breach", "Clove", "Sage", "Vyse"])).is_none()); }
    #[test] fn the_button_goes_round() { for m in maps() { let v = choices(&m.name); let mut t = [29, 28, 27, 26, 25]; let mut seen = vec![]; for _ in 0..v.len() { t = next(&m.name, &t).0; assert!(!seen.contains(&t), "{}", m.name); seen.push(t); } assert!(seen.len() >= 2); assert_eq!(next(&m.name, &t).0, seen[0]); } assert_eq!(choices("Haven").len(), 7); assert!(choices("Split")[0].1 && !choices("Icebox")[0].1); }
    #[test] fn pros_weigh_in() { assert!(worth("Haven", true, "C") > worth("Haven", true, "B")); assert_eq!(worth("Icebox", true, "A"), 0); assert_eq!(favourite("Sunset"), Some("B")); }
}
