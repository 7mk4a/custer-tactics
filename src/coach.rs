//! What the rat coach says: who he talks to, which step he shows and the face he makes.
use crate::*;
/// Names of the drawings in data/coach, in the order the app keeps them.
pub const POSES: [&str; 15] = ["flower", "plot", "shades", "drop", "card", "sneak", "kick", "sleep", "tired", "gang", "hug", "bride", "cheese", "rose", "point"];
pub fn pose(n: &str) -> usize { POSES.iter().position(|p| *p == n).unwrap_or(0) }
#[derive(Clone, Debug, PartialEq)]
pub struct Line { /// the player he talks to, by place in the team
    pub who: Option<usize>, /// the step to play on the map while he talks
    pub step: Option<usize>, pub pose: usize, pub text: String }
fn say(pose_: &str, text: String) -> Line { Line { who: None, step: None, pose: pose(pose_), text } }
fn end(s: &str) -> String { let s = s.trim(); if s.is_empty() || s.ends_with(['.', '!', '?']) { s.into() } else { format!("{s}.") } }

/// How he opens: depends on how the last rounds went.
fn opening(g: &Game, map: &str) -> Line {
    let (a, b) = g.score(); let n = g.rounds.len(); let side = if g.attacking() { "attack" } else { "defence" }; let lost = g.rounds.iter().rev().take_while(|r| !r.won).count();
    if n == 0 { return say("flower", format!("Hey team, it's Coach Custer! We start on {side} on {map}. Listen up.")); }
    if n == 12 { return say("card", format!("Switch sides! We're on {side} now. It's {a} to {b}.")); }
    if a >= 12 && b >= 12 { return say("tired", format!("Overtime, {a} to {b}. No sleep for me. We're on {side}.")); }
    if a == 12 { return say("gang", format!("Match point! {a} to {b}. One more and it's ours.")); }
    if b == 12 { return say("gang", format!("They need one more round. {a} to {b}. Nobody plays alone now.")); }
    if lost >= 3 { return say("hug", format!("{lost} lost in a row. Come here. Breathe. Now we fix it, {a} to {b}.")); }
    if lost > 0 { return say("plot", format!("We lost that one. {a} to {b}. Here's how we get it back.")); }
    if g.rounds.iter().rev().take_while(|r| r.won).count() >= 3 { return say("shades", format!("Too easy! {a} to {b}. Keep the pressure on.")); }
    say("point", format!("Nice round! {a} to {b}. Let's get another one."))
}

/// The whole talk for one plan. `jobs[i]` is the job of player i.
pub fn script(t: &Tactic, map: &str, g: &Game, jobs: &[usize; 5], names: &[&str; 5]) -> Vec<Line> {
    if g.over() { let (a, b) = g.score(); return vec![if a < b { say("hug", format!("We lost, {a} to {b}. I'm still proud of you. Open the review and we'll see what went wrong.")) } else if b <= 5 { say("bride", format!("{a} to {b}! That was so beautiful I want to marry this team.")) } else { say("rose", format!("We won, {a} to {b}! You were lovely. Same again?")) }]; }
    let mut v = vec![opening(g, map)]; let idea = end(&t.idea);
    v.push(say(if t.attack { "point" } else { "plot" }, if idea.is_empty() { format!("The plan is {}.", t.name.trim().trim_end_matches('.')) } else { format!("The plan is {}. {idea}", t.name.trim().trim_end_matches('.')) }));
    // the talk follows the jobs, so whoever goes in first hears theirs first
    for (j, slot) in t.slots.iter().enumerate().take(5) { let Some(i) = jobs.iter().position(|x| *x == j) else { continue }; let n = names[i];
        let (p, call) = match slot.role { 'E' => ("kick", "you lead"), 'I' => ("sneak", "be our eyes"), 'C' => ("shades", "you own the space"), 'S' => ("cheese", "guard it like cheese"), _ => ("drop", "stay flexible") };
        let job = end(&if t.origin == Origin::BuiltIn { job_text(&slot.text, n) } else { slot.text.clone() }); v.push(Line { who: Some(i), step: None, pose: pose(p), text: if i == g.me { format!("{n}, that's you, so {call}. {job}") } else { format!("{n}, {call}. {job}") }.trim().into() }); }
    let n = step_count(t); let mut last = String::new();
    for k in 0..n { let s = end(&step_text(t, k)); if s.is_empty() || s == last { continue; } let lead = if n == 1 { "Watch the map." } else if k == 0 { "Watch the map. First:" } else if k + 1 == n { "Last:" } else { "Then:" }; v.push(Line { who: None, step: Some(k), pose: pose(["plot", "point", "sneak"][k % 3]), text: format!("{lead} {s}") }); last = s; }
    v.push(if g.rounds.len().is_multiple_of(2) { say("cheese", "That's the plan. Win this and the cheese is on me!".into()) } else { say("gang", "Everyone knows their job. We go together!".into()) }); v
}

/// The same words for the Windows voice: an English voice if there is one, a little higher, as a rat should sound.
pub fn spoken(s: &str) -> String { let s = s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"); format!("<voice optional=\"Language=409\"><pitch absmiddle=\"8\">{s}</pitch></voice>") }

#[cfg(test)]
mod tests {
    use super::*;
    fn game(w: &[bool]) -> Game { Game { map: 0, agents: [0, 1, 2, 3, 4], me: 1, first_attack: true, rounds: w.iter().map(|&won| Round { tactic: 0, name: "x".into(), site: "A".into(), attack: true, won, why: 0, first: 0 }).collect() } }
    #[test] fn every_plan_gives_everyone_a_job() {
        let m = maps(); let names = ["Killjoy", "Brimstone", "Chamber", "Waylay", "Deadlock"]; let ts = parse_tactics(include_str!("tactics.txt"), &m, Origin::BuiltIn); assert!(ts.len() > 50); let mut most = 0;
        for t in &ts { let v = script(t, &m[t.map].name, &game(&[]), &[2, 0, 1, 4, 3], &names); for i in 0..5 { assert_eq!(v.iter().filter(|l| l.who == Some(i)).count(), 1, "{}", t.name); } assert!(v.iter().any(|l| l.step == Some(0))); for l in &v { assert!(l.pose < 15 && !l.text.trim().is_empty()); most = most.max(l.text.chars().count()); } assert!(v[2..7].iter().any(|l| l.who == Some(1) && l.text.contains("that's you"))); }
        assert!(most <= 210, "{most}");
    }
    #[test] fn mood_follows_the_score() {
        let p = |w: &[bool]| POSES[opening(&game(w), "Haven").pose]; assert_eq!(p(&[]), "flower"); assert_eq!(p(&[true]), "point"); assert_eq!(p(&[true, false]), "plot"); assert_eq!(p(&[false; 3]), "hug"); assert_eq!(p(&[true; 3]), "shades"); assert_eq!(p(&[true; 11]), "shades");
        let mut w = vec![true; 6]; w.extend([false; 6]); assert_eq!(p(&w), "card"); w.extend([true; 6]); assert_eq!(p(&w), "gang"); w.extend([false; 6]); assert_eq!(p(&w), "tired");
        let m = maps(); let t = &parse_tactics(include_str!("tactics.txt"), &m, Origin::BuiltIn)[0]; let over = script(t, "Haven", &game(&[true; 13]), &[0, 1, 2, 3, 4], &["a"; 5]); assert_eq!((over.len(), over[0].pose), (1, pose("bride")));
    }
    #[test] fn voice_text_is_safe() { assert!(spoken("a < b & c").contains("a &lt; b &amp; c")); }
}
