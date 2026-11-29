# Gallery

The project's nine animations and figures, each with a link to how it is made; the README shows three of them small. All nine use synthetic maps,
because the game's own maps are id's and cannot be redistributed. Back to the [README](../README.md#parity-evidence).

**What to watch for:**

- In the side-by-sides with the original, the third panel is the difference between the two pictures, and it stays black.
- The two-skills run and the pause show Rust frames only: their third panel shows where the two skills differ, or what
  changed since the last tic.
- For game logic, each tic's line shows both engines' values, and they agree. For sound, the bottom lane is the difference,
  and it is flat.

## Game logic

![The original C engine and the Rust engine replay the same synthetic test run side by side; every tic matches.](media/m4b-tele1-side-by-side.svg)

*Game logic: one synthetic run in the original's code and in Rust, tic by tic ([how](TESTING.md#m4b-synthetic-mechanism-wads)).*

![The same recorded commands on a synthetic map at skill 0 and skill 1 side by side with their per-pixel difference; the runs part at tic 32.](media/wire28-skills-side-by-side.gif)

*One recording on skill 0 and skill 1 (Rust frames, each equal to the original engine's; [how](TESTING.md#wire-28-the-easy-skills-and-e1m7-on-skill-3)).*

## Picture

![The genuine engine, the Rust session and their per-pixel difference playing a Nightmare intermission on a synthetic map as the kill counter runs from 0 to 200 percent; the difference stays black.](media/wire29-resp4-intermission.gif)

*Kills past 100 percent in a Nightmare intermission: the original's and Rust's pictures are equal in all 200 tics (every 4th shown; [how](TESTING.md#m6b-phase-2-wire-29-against-the-genuine-engine)).*

![The genuine linuxdoom-1.10 engine, the Rust port and their per-pixel difference playing the same scripted session on a synthetic room: a pickup message with its bonus palette flash, then barrel damage with the red palette flashes and the face reacting](media/m5b-status-bar-side-by-side.gif)

*The original engine, the Rust engine and their difference, one scripted session: the difference panel stays black ([how](TESTING.md#readme-animations)).*

![The original C renderer and the Rust renderer draw the same synthetic rooms side by side, with a third panel showing their pixel difference, which stays black.](media/m5a-renderer-side-by-side.gif)

*Renderer: three synthetic rooms; the difference stays black ([how](TESTING.md#readme-animations)).*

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
