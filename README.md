# Custer Tactics 3

A playbook for VALORANT teams. Before each round it offers three plans for your map, side and agents, with a job and a route for all five players. You can build your own tactics, play them back step by step, and keep them private or make them public. After the game it helps you see why rounds were lost.

Developer: [Ahmed Wael](https://github.com/7mk4a), @7mk4a on Discord. Art of Custer: @rody_06 on Discord. Made with [Claude](https://claude.ai). Free, open source, no ads. You only sign in to share something. [Join our Discord](https://discord.gg/UpwKRKTtd2).

One Windows 10/11 file of about 1.6 MB, written in Rust. No installer. The first time it opens it downloads the real minimaps, agent icons and ability icons, so be online once.

**Status:** tested on Linux through Wine with simulated monitors and stand-in pictures. Not yet tested on Windows or with the game running.

## Coach Custer

The app opens in full screen with the coach, a rat who writes the whole plan at once: how the game is going, the idea and a job for each of the five players. Nothing to wait for. The plan plays on the map beside him. His face follows the score: he holds up a card when you switch sides, hugs you after three lost rounds and sleeps when you pause.

- Point at a player to see only their route. Space plays or pauses, F11 switches to a small window.
- With two monitors he opens on the second one. Mark the round with Alt+W or Alt+L in the game and the next plan is there straight away.

The drawings are in `data/coach`. They are by @rody_06 and aren't covered by the MIT license.

## Use

Coach, Create and Library share one workspace: panel on the left, the map in the middle, and your agents along the bottom.

1. Run `CusterTactics.exe`. The coach asks which map you're playing and shows the best team for it: the agents pros picked most there, or a balanced team where there's no recent data.
2. Play that team, or choose your own five. Click them, or just type their names. He tells you what's missing while you pick, then writes three plans for exactly those agents: who does what, with which of their own abilities, and with whom. Swap one agent at the bottom and everything is planned again.
   Beside the team you see **High win rate tactics**: what the community wins with most on this map and side, with at least five rounds and more wins than losses. A tactic with many rounds ranks above a lucky short streak. New community tactics come after them. Click one and it's planned first for your team. During the game, **Community** under the plan opens the same list.
3. After a round press `Alt+W` if you won or `Alt+L` if you lost. The plan gets a rating and the next three appear. `Alt+N` gives another plan and `Alt+T` opens the overlay.
4. After the game open Review, mark what went wrong in lost rounds, and read the brief.

To see the overlay over the game, set VALORANT to Windowed Fullscreen. Shortcuts, monitor, colours, sizes, speed and camera are in Settings.

## What it knows, and how

The app never reads the game. Riot blocks memory access for unknown apps, wants its official API to be the only source of game data, and that API has no live matches for VALORANT. So you tell it the map, the side you start on and your five agents once, and mark each round. From that it works out the score, which half it is, your side, and what kind of round comes next: pistol, the round after it, or the last of the half. Plans are chosen for that moment. If you missed a round, fix the score with - and +.

## How a plan is made

Every plan has three steps: set up, the hit, and what comes after. On attack the third step says where each player holds once the spike is down, and who keeps a molly for the defuse. On defence it says where to meet for the retake. Fakes say who makes the noise and who waits, and slow plans keep the smokes for the final hit.

Routes come from the tactics in `src/tactics.txt`, and the places to hold or retake from are in `src/after.txt`. `src/plan.rs` picks the ones that suit the team (smokes, flashes, scans, traps, fast duelists), gives every agent a job from `src/play.txt`, connects the jobs to each other and places the abilities on the map at their real size. It runs on your PC and always gives the same team the same plan. Your own tactics are never rewritten.

## Create a tactic

- **Agents:** choose one at the bottom, by team or by role, then click the map. Drag to move. They walk around walls to get there. Switch to Enemy to place enemies.
- **Abilities:** the four beside the map are that agent's own, with the real icon and size. Click to place, or drag to aim walls, cones and lines.
- **Steps:** up to ten. The gear has speed, repeat, camera, copy and remove a step.
- **Tools:** move, pen, arrow, text, erase, three sizes of view, spike and six markers. Pick something on the map to delete it or keep it for later steps.
- **Private** stays on this PC; you can still give someone its code. **Public** can be seen, rated and copied by everyone on the same community server.

## Community server
Public tactics are kept on a free Cloudflare server whose address is built into the app. [What it keeps](https://custer-tactics.custer-tactics.workers.dev/privacy). To stay offline, empty the address in **Settings > Sign in**; tactics can still be shared as codes. To run your own, there are two versions with the same rules.

### On Cloudflare, free
`cloudflare/worker.js` is the whole server in one file.

1. Workers & Pages > Create application > Start with Hello World. Name it `custer-tactics` and deploy.
2. D1 SQL database > Create database. Name it `custer`.
3. In the Worker, Bindings > Add binding > D1 database. Variable name `DB`, database `custer`.
4. In the Worker, Settings > Variables and Secrets > Add. Type Secret, name `ADMIN_KEY`, and a long password of your own. `BLOCKED_WORDS` is optional.
5. Edit code: replace everything with `cloudflare/worker.js` and deploy. The tables are made on the first visit.

Its address should answer "Custer Tactics community server". `/admin` is the page for hiding and deleting tactics, `/privacy` says what is kept. New tactics show within seconds, ratings within about five minutes. To build the address into the app, put it in `data/server.txt` and run `./build.sh`. After changing maps, agents or abilities, run `cargo test --lib twins -- --ignored --nocapture`, put the numbers in `cloudflare/builtin.txt`, run `python3 cloudflare/build.py` and deploy `worker.js` again.

### Sign-in and spam
Browsing needs no account. To publish, share results or report, people sign in with Discord or GitHub. The server only asks for the account's number, name and age, and the account has to be a week old. Turn it on with these four, added like `ADMIN_KEY`, and give both services the callback address `https://YOUR-SERVER/signin/back`:

| Name | From |
|---|---|
| `DISCORD_ID`, `DISCORD_SECRET` | discord.com/developers/applications, OAuth2 |
| `GITHUB_ID`, `GITHUB_SECRET` | github.com/settings/developers, OAuth Apps |

One pair is enough. With none, the server works without accounts. The self-hosted server below has no sign-in.

The full check is switched off for now (`PICKY` in `src/logic.rs` and the Worker), so only links and oversized tactics are refused. When it is on, public tactics are checked by the app and by the server (`check` in `src/logic.rs`): a real name, at least three players who go somewhere, three different jobs in real words, no random letters, no links, not too big, and not a copy of another plan. An account can publish five a day and 50 in total. `/admin` can block a person and remove everything they published.

### On your own machine
On a Linux machine, from this folder:

    docker build -f server/Dockerfile -t custer-community .
    docker run -d -p 127.0.0.1:8095:8095 -v custer:/data -e ADMIN_KEY=a-long-secret -e BEHIND_PROXY=1 custer-community

Put an HTTPS proxy such as Caddy in front of it, then type its https:// address in Settings > Sign in. The app refuses plain http except for a server on the same PC.

| Setting | Meaning |
|---|---|
| `LISTEN` | Address and port, 127.0.0.1:8095 by default |
| `DATA_FILE` | Where tactics are stored |
| `ADMIN_KEY` | Lets you remove or restore any tactic |
| `BLOCKED_WORDS` | Words to refuse, separated by commas |
| `PER_MINUTE` | Requests allowed per address each minute, 60 by default |
| `BEHIND_PROXY` | Set to 1 only behind a proxy |

Three reports hide a tactic until the admin restores it. **Settings > Delete my public data** removes yours from the server.

## Maps and plans
- All 13 standard maps: Abyss, Ascent, Bind, Breeze, Corrode, Fracture, Haven, Icebox, Lotus, Pearl, Split, Summit and Sunset. Ranked has seven of them until 6 January 2027: Abyss, Bind, Corrode, Haven, Lotus, Summit and Sunset.
- The maps and agent icons are the game's own, downloaded from valorant-api.com. Your team always starts at the bottom, so the map flips when you change sides. Arrows follow corridors traced on those maps. **Map style** in Settings switches between Neon, Simplified and the original colours.
- Without the pictures the app still works, with simple maps and the first two letters of each agent.
- Pro data: teams, wins, and where the spike goes in VCT 2026 matches on Abyss, Bind, Corrode, Haven, Lotus, Pearl, Summit and Sunset, read on 1 January 2027 from [raiapp.party](https://raiapp.party/maps/), which uses Riot's match records and [Liquipedia](https://liquipedia.net/valorant/) (CC BY-SA 3.0). It's in `src/pro.txt`. The best team is the one with the best record among those used in at least 12% of the matches there. Ascent, Split and Breeze use the agents picked most in 2026. Fracture and Icebox get a balanced team.
- The same data gives a small push to sites where pros plant and win more, and tells you when one swap turns your team into a pro team.
- Ability sizes are in metres from the community wiki at valorant.fandom.com, at the scale each minimap uses. Estimates: Hush's Displacement and Suspension, Hush's Flow, and Sage's Slow Orb. Direction-only abilities show a path, not an exact distance.
- The 111 plans were written for this app from public map guides, pro statistics and general team play. They are not copied from single pro rounds, and nobody has tested them in ranked yet.

## Limits
- Drawing uses the processor, not the graphics card, and only while something moves. A still window or overlay uses none.
- Memory: about 20 MB while it waits for the next round and up to about 34 MB while a plan is moving, measured through Wine at 1920x1080. Windows may show a different number.
- It can't see the game, so it doesn't know who died or where. You mark that yourself.
- It isn't approved by or affiliated with Riot Games. Riot asks for apps that serve players to be registered at developer.riotgames.com, so do that before publishing it.
- It goes online only for the map and agent pictures, the community server, and to ask GitHub for a newer version. Turn that last one off in **Settings > About**. Tactics are sent only when you make them public, and ratings only if you turn on Share my ratings. Both need a sign in.

Your data is in `%APPDATA%\CusterTactics`. To uninstall, delete that folder and the exe.

## Feedback and ideas
Try it in your games and open an issue: what felt wrong, a plan that doesn't work, or a feature you want. Pull requests are welcome.

Tactics are shared inside the app, not in issues or on Discord: make one in Create and switch it to Public. Discord is for questions, bugs and ideas: https://discord.gg/UpwKRKTtd2

## Build
Needs Rust with the `x86_64-pc-windows-gnu` target and mingw-w64. Run `./build.sh`, `cargo test --lib` for the app tests, or `python3 test/server_test.py` for the server tests. Plans are in `src/tactics.txt`. MIT License.

## Credits
- **Ahmed Wael** ([7mk4a](https://github.com/7mk4a)): the idea, Coach Custer, direction and testing.
- **Claude**, by Anthropic: code, tactics and design.

## New version
Change the version in `Cargo.toml` and `data/app.rc`, commit, then push a tag with the same number, like `git tag v3.8.0 && git push origin v3.8.0`. GitHub tests it, builds `CusterTactics.exe` and publishes the release. What it says is in `.github/release.md`.

## Website
`site/src` is the website and `python3 site/build.py` builds it: `site/public` goes online, `site/preview.html` is the same page in one file. The plans on it come from the app, see `site_plans` in `src/plan.rs`. The tip section stays hidden until `TIP` in `build.py` has an address.
