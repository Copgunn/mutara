# Gallery

The project's eighteen animations and figures, each with a link to how it is made; the README shows three of them small. All eighteen use synthetic maps,
because the game's own maps are id's and cannot be redistributed. Back to the [README](../README.md#parity-evidence).

**What to watch for:**

- In the side-by-sides with the original, the third panel is the difference between the two pictures, and it stays black.
- Where a caption says Rust frames, the picture shows no frame of the original: a third panel, if there is one, shows where
  two runs differ or what changed since the last tic.
- For game logic, each tic's line shows both engines' values, and they agree. For sound, the bottom lane is the difference,
  and it is flat.

## Game logic

![The original C engine and the Rust engine replay the same synthetic test run side by side; every tic matches.](media/m4b-tele1-side-by-side.svg)

*Game logic: one synthetic run in the original's code and in Rust, tic by tic ([how](TESTING.md#m4b-synthetic-mechanism-wads)). Its script is [at the tag `wires-1-33`](https://github.com/Copgunn/mutara/blob/wires-1-33/tools/media/make_readme_recording.py).*

![The same recorded commands on a synthetic map at skill 0 and skill 1 side by side with their per-pixel difference; the runs part at tic 32.](media/wire28-skills-side-by-side.gif)

*One recording on skill 0 and skill 1 (Rust frames, each equal to the original engine's; [how](TESTING.md#wire-28-the-easy-skills-and-e1m7-on-skill-3)).*

![A scrolling table with one row per shown tic: the player's and a Baron's health and a crusher's ceiling height and direction, as the original C engine and the Rust engine report them, with both state digests and a check mark where they match.](media/wire30-crushb-side-by-side.svg)

*A crusher comes down on the player and a Baron: the original's numbers beside Rust's, tic by tic (every 6th tic shown, every tic around the crusher's bottom step), and every state matches ([how](TESTING.md#wire-30-episode-2s-line-specials-against-the-genuine-engine)). Its script is [at the tag `wires-1-33`](https://github.com/Copgunn/mutara/blob/wires-1-33/tools/media/wire30_readme_recording.py).*

![A synthetic hall drawn by the Rust engine, beside a readout of the tic and the Cyberdemon's state and a panel of the pixels changed since the last tic: the Cyberdemon fires its three rockets, the later two at the dead player's body.](media/wire32-cyberdemon-volley.gif)

*A Cyberdemon fires its volley of three rockets. These are Rust frames and are not compared with the original's pictures; the same item's game state is compared with the original, tic by tic, by a separate test ([how](TESTING.md#wire-32-the-episode-2-monsters-against-the-genuine-engine)).*

![A synthetic arena drawn by the Rust engine, beside a readout of the tic, the player's health and the Cyberdemon's state and a panel of the pixels changed since the last tic: the Cyberdemon goes through its death states and the level ends.](media/wire32-e2m8-exit.gif)

*The boss death that ends E2M8. The player has teleported into the Cyberdemon, which kills it, and stands inside it, so the view is the arena wall; the readout shows the death states and the exit. Rust frames, not compared with the original's pictures; the game state is ([how](TESTING.md#wire-32-the-episode-2-monsters-against-the-genuine-engine)).*

![Three panels: the Rust 3D view of a small red room where a Demon bites the player, a readout of the original's and Rust's health and random index at each bite, and the pixels changed since the last tic.](media/wire33-shadow-bite.gif)

*A Demon bites a player who holds partial invisibility. Rust frames, not compared with the original's pictures; the readout sets the original's recorded health and random index beside Rust's, and they agree at every bite ([how](TESTING.md#wire-33-a-bite-on-a-shadowed-player-against-the-genuine-engine)).*

## Picture

![The genuine engine, the Rust session and their per-pixel difference playing a Nightmare intermission on a synthetic map as the kill counter runs from 0 to 200 percent; the difference stays black.](media/wire29-resp4-intermission.gif)

*Kills past 100 percent in a Nightmare intermission: the original's and Rust's pictures are equal in all 200 tics (every 4th shown; [how](TESTING.md#m6b-phase-2-wire-29-against-the-genuine-engine)).*

![The genuine linuxdoom-1.10 engine, the Rust port and their per-pixel difference playing the same scripted session on a synthetic room: a pickup message with its bonus palette flash, then barrel damage with the red palette flashes and the face reacting](media/m5b-status-bar-side-by-side.gif)

*The original engine, the Rust engine and their difference, one scripted session: the difference panel stays black ([how](TESTING.md#readme-animations)).*

![The original C renderer and the Rust renderer draw the same synthetic rooms side by side, with a third panel showing their pixel difference, which stays black.](media/m5a-renderer-side-by-side.gif)

*Renderer: three synthetic rooms; the difference stays black ([how](TESTING.md#readme-animations)).*

![Two synthetic runs drawn by the Rust engine, beside a readout of the tic, the palette, the face and the colour map and a panel of the pixels changed since the last tic: the player fires the plasma rifle down a dark corridor, then invulnerability turns the view to inverse colours.](media/wire31-plasma-invulnerability.gif)

*The plasma rifle fired at a zombieman, then invulnerability's inverse colours. Rust frames, each equal to the original engine's ([how](TESTING.md#wire-31-the-episode-2-things-against-the-genuine-engine)).*

![The far wall of a synthetic E2M2, zoomed four times, in registered mode on the left and retail mode on the right: the sky strip is green on the left and blue on the right.](media/m7a-session-sky.gif)

*Episode 2's sky by game mode: registered (left) draws Episode 2's sky, retail (right) the Episode 1 sky, as the original does. Rust frames: each tic's frame equals the original engine's ([how](TESTING.md#the-episode-2-animations)).*

## Sound

![Waveforms of the genuine sound mixer, the Rust sound mixer and their difference for one synthetic session, in three panels; the difference panel is flat.](media/m5c-mixer-waveforms.svg)

*Sound: one synthetic session through both mixers; the difference is flat ([how](TESTING.md#readme-animations)).*

## Session

![The genuine engine, the Rust session and their per-pixel difference playing one screen wipe from a synthetic level to the intermission screen, one step a frame.](media/m6a2-melt-side-by-side.gif)

*A screen melt, step by step: the difference panel stays black ([how](TESTING.md#readme-animations)).*

![The genuine engine, the Rust session and their per-pixel difference playing a sampled text crawl on a synthetic finale and the melt to its art screen.](media/m6a2-finale-side-by-side.gif)

*The end-of-episode text crawl (sampled) and its melt: the difference stays black ([how](TESTING.md#readme-animations)).*

![A synthetic room before and after the original's pause command: the level stops, a black picture marks the pause, and the third panel shows no changed pixels.](media/wire29-pause.gif)

*The original's pause (Rust frames, each equal to the original engine's); the PAUSE picture is our own placeholder, a black box ([how](TESTING.md#m6b-phase-2-wire-29-against-the-genuine-engine)).*

![The start of an Episode 2 session on a synthetic map, registered mode on the left and retail on the right: the screen melts into E2M1, which then plays tic by tic.](media/m7a-session-start.gif)

*An Episode 2 session starts: the melt, then E2M1, in registered (left) and retail (right) mode; they differ in the sky strip on the far wall. Rust frames: each tic's frame equals the original engine's, and the melt steps are not compared ([how](TESTING.md#the-episode-2-animations)).*

![A synthetic E2M1 ends, registered mode on the left and retail on the right: the screen melts to the intermission, which counts up the level's totals and then shows the next level, and melts again into E2M2.](media/m7a-session-intermission.gif)

*E2M1's exit, the intermission and the start of E2M2 in both modes. Rust frames: each tic's frame equals the original engine's, and the melt steps are not compared ([how](TESTING.md#the-episode-2-animations)).*

![A synthetic E2M8 ends, registered mode on the left and retail on the right: the screen melts to the finale text, then melts to the closing picture.](media/m7a-session-e2m8-exit.gif)

*E2M8's exit into the finale in both modes: the text screen (every 30th tic shown; our synthetic font is wide, and the original's drawing stops the text where a letter would cross the screen edge, so two lines show) and the melt to the closing picture. Rust frames: each tic's frame equals the original engine's, and the melt steps are not compared ([how](TESTING.md#the-episode-2-animations)).*
