# Custer Tactics 3

A playbook for VALORANT teams. Before each round it offers three plans for your map, side and agents, with a job and a route for all five players. You can build your own tactics, play them back step by step, and keep them private or make them public. After the game it helps you see why rounds were lost.

One Windows 10/11 file of about 1.4 MB, written in Rust. No installer. The first time it opens it downloads the real minimaps, agent icons and ability icons, so be online once.

**Status:** tested on Linux through Wine with simulated monitors and stand-in pictures. Not yet tested on Windows or with the game running.

## Coach Custer

The app opens in full screen with the coach, a rat who reads the plan like a real one. He says how the game is going, explains the plan, tells each of the five players their job while the map shows only their route, then plays the steps. His face follows the score: he switches sides with a card, hugs you after three lost rounds and sleeps when you pause.

- Click a player to hear their job again. Left and Right change the line, Space pauses, F11 switches to a small window.
- He talks with the voice that comes with Windows. Turn it off on the page or in Settings > Coach.
- With two monitors he opens on the second one. Mark the round with Alt+W or Alt+L in the game and he starts the next talk there by himself.

The drawings are in `data/coach`. They belong to the project's owner and aren't covered by the MIT license.

## Use
1. Run `CusterTactics.exe`. Pick the map, your starting side and the five agents, and mark which one is you.
2. Before a round press **Alt+T** for the overlay, **Alt+N** for another plan.
3. After a round press **Alt+W** if you won or **Alt+L** if you lost. The plan gets a rating and the next three appear.
4. After the game open **Review**, mark what went wrong in lost rounds, and read the brief.

When you open a plan it plays once: each arrow shoots ahead, the agent follows and wipes it away, and the camera moves closer to the action. A yellow mark warns whoever is about to meet an enemy placed in the plan. Click or drag the timeline to jump, press Space to pause, and point at a player to see only their route.

Shortcuts, monitor, position, size, opacity, auto-close, playback speed, camera, accent colour and frame rate are in Settings. To see the overlay over the game, set VALORANT to Windowed Fullscreen.

## Create a tactic
Open **Create** and pick the map and side.

- **Agents:** choose one along the bottom, then click the map to place them. Drag to move. They walk around walls to get there. Switch to **Enemy** to place enemies.
- **Abilities:** the four beside the agent are that agent's own, with the real icon and size. Click to place, or drag to aim walls, cones and lines. Pick one on the map to turn it, delete it, or choose whether it stays for later steps.
- **Sequence:** up to ten steps. The gear has speed, repeat, camera, copy and remove a step.
- **Tools:** move, pen, arrow, text, erase, three sizes of view, spike, and six markers.

- **Private**: stays on this PC. You can still give someone its code.
- **Public**: anyone on your community server can see, rate and copy it.

## Community server
Public tactics need a server that you run. None is provided. Without one, everything else works and tactics can be shared as codes.

On a Linux machine, from this folder:

    docker build -f server/Dockerfile -t custer-community .
    docker run -d -p 127.0.0.1:8095:8095 -v custer:/data -e ADMIN_KEY=a-long-secret -e BEHIND_PROXY=1 custer-community

Put an HTTPS proxy such as Caddy in front of it, then type its https:// address in Settings > Community. The app refuses plain http except for a server on the same PC.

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
- Pro comps: the agents picked most at Champions 2026, or Champions 2025 for Bind and Corrode. There is no recent pro data here for Breeze, Fracture, Icebox and Pearl, so they get a balanced team.
- Ability sizes are in metres from the community wiki at valorant.fandom.com, at the scale each minimap uses. Estimates: Hush's Displacement and Suspension, Hush's Flow, and Sage's Slow Orb. Direction-only abilities show a path, not an exact distance.
- The 91 plans were written for this app from public map guides, pick data and general team play. They are not copied from pro matches, and nobody has tested them in ranked yet.

## Limits
- Drawing uses the processor, not the graphics card, and only while something moves. A still window or overlay uses none.
- It can't see the game, so it doesn't know who died or where. You mark that yourself.
- It isn't approved by or affiliated with Riot Games. Riot asks for apps that serve players to be registered at developer.riotgames.com, so do that before publishing it.
- It goes online only for the map and agent pictures, and for a community server if you add one.

Your data is in `%APPDATA%\CusterTactics`. To uninstall, delete that folder and the exe.

## Build
Needs Rust with the `x86_64-pc-windows-gnu` target and mingw-w64. Run `./build.sh`, `cargo test --lib` for the app tests, or `python3 test/server_test.py` for the server tests. Plans are in `src/tactics.txt`. MIT License.
