//! What the rat coach writes: everything at once, so it can be read between two rounds.
use crate::*;
/// Names of the drawings in data/coach, in the order the app keeps them.
pub const POSES: [&str; 15] = ["flower", "plot", "shades", "drop", "card", "sneak", "kick", "sleep", "tired", "gang", "hug", "bride", "cheese", "rose", "point"];
pub fn pose(n: &str) -> usize { POSES.iter().position(|p| *p == n).unwrap_or(0) }
fn end(s: &str) -> String { let s = s.trim(); if s.is_empty() || s.ends_with(['.', '!', '?']) { s.into() } else { format!("{s}.") } }

/// His face and one short line about how the game goes.
pub fn mood(g: &Game, map: &str) -> (usize, String) {
    let (a, b) = g.score(); let n = g.rounds.len(); let side = if g.attacking() { "attack" } else { "defence" }; let row = |won: bool| g.rounds.iter().rev().take_while(|r| r.won == won).count(); let (wins, lost) = (row(true), row(false));
    let (p, s) = if g.over() { if a < b { ("hug", format!("We lost, {a} to {b}. I'm still proud of you.")) } else if b <= 5 { ("bride", format!("{a} to {b}! I want to marry this team.")) } else { ("rose", format!("We won, {a} to {b}! You were lovely.")) } }
        else if n == 0 { ("flower", format!("Hey team! We start on {side} on {map}.")) } else if n == 12 { ("card", format!("Switch sides! We're on {side} now.")) } else if a >= 12 && b >= 12 { ("tired", format!("Overtime on {side}. No sleep for me.")) } else if a == 12 { ("gang", "Match point! One more and it's ours.".into()) } else if b == 12 { ("gang", "They need one more round. Nobody plays alone.".into()) }
        else if lost >= 3 { ("hug", format!("{lost} lost in a row. Breathe. Now we fix it.")) } else if lost > 0 { (["plot", "drop", "sneak"][n % 3], "We lost that one. Here's how we get it back.".into()) } else if wins >= 3 { ("shades", "Too easy! Keep the pressure on.".into()) } else { (["point", "cheese", "kick"][n % 3], "Nice round! Let's get another one.".into()) };
    // some rounds need their own word
    let (_, now) = plan::stage(g); let n = g.rounds.len(); if !g.over() && !now.is_empty() && a < 12 && b < 12 { return (pose(p), match n { 0 => format!("Hey team! {now}"), 12 => format!("Switch sides! {now}"), _ => now.into() }); }
    (pose(p), s)
}
/// Every player's job, in the order of the team. `jobs[i]` is the job of player i.
pub fn jobs(t: &Tactic, jobs: &[usize; 5], names: &[&str; 5]) -> [String; 5] { std::array::from_fn(|i| t.slots.get(jobs[i]).map_or(String::new(), |s| end(&if t.origin == Origin::BuiltIn && s.agent.is_none() { job_text(&s.text, names[i]) } else { s.text.clone() }))) }

#[cfg(test)]
mod tests {
    use super::*;
    fn game(w: &[bool]) -> Game { Game { map: 0, agents: [0, 1, 2, 3, 4], me: 1, first_attack: true, rounds: w.iter().map(|&won| Round { tactic: 0, name: "x".into(), site: "A".into(), attack: true, won, why: 0, first: 0 }).collect() } }
    #[test] fn every_plan_gives_everyone_a_job() {
        let m = maps(); let ts = parse_tactics(include_str!("tactics.txt"), &m, Origin::BuiltIn); assert!(ts.len() > 50); let (mut most, mut idea) = (0, 0);
        for t in &ts { let v = jobs(t, &[2, 0, 1, 4, 3], &["Killjoy", "Brimstone", "Chamber", "Waylay", "Deadlock"]); for s in &v { assert!(!s.is_empty(), "{}", t.name); most = most.max(s.chars().count()); } idea = idea.max(t.idea.chars().count()); }
        assert!(most <= 110 && idea <= 76, "{most} {idea}");
    }
    #[test] fn mood_follows_the_score() {
        let p = |w: &[bool]| POSES[mood(&game(w), "Haven").0]; assert_eq!(p(&[]), "flower"); assert_eq!(p(&[true]), "cheese"); assert_eq!(p(&[true, false]), "sneak"); assert_eq!(p(&[false; 3]), "hug"); assert_eq!(p(&[true; 3]), "shades");
        let mut w = vec![true; 6]; w.extend([false; 6]); assert_eq!(p(&w), "card"); w.extend([true; 6]); assert_eq!(p(&w), "gang"); w.extend([false; 6]); assert_eq!(p(&w), "tired");
        assert_eq!(p(&[true; 13]), "bride"); assert_eq!(p(&[false; 13]), "hug");
    }
}
