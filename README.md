# Mutara

This is a Rust rewrite of the DOOM engine that accepts only behavior checked against id Software's Linux DOOM 1.10
source, tic by tic (a tic is the game's 1/35-second step). Anything not proven identical to the original is refused.
Most ports go for playable first and exact second; this one goes the other way round. (Mutara is the engine; its vanilla core, in this repository, is mutara-doom.)

The vanilla core comes first because everything planned after it, from a modern renderer to new modes and new games,
is built on top of it, and proven behavior is worth building on.

> **Machine-Maintained, Human-Directed Project**
>
> This project is developed and maintained primarily by AI coding agents under
> human direction and oversight. Agents implement code, write tests, maintain
> documentation, and assist with development workflows.
>
> Changes are subject to automated validation and human-defined review
> requirements. AI-generated code can contain mistakes, and passing tests does
> not guarantee correctness. This project is not affiliated with id Software or
> Bethesda.

## Parity evidence

- **89 hand-played sessions** (over 320,000 tics), every one in sync with the original
  ([M5c](docs/validation/M5C.md#hand-played-checks), [M5d](docs/validation/M5D.md#hand-played-checks), [M6a](docs/validation/M6A.md#5-after-the-hand-test-gate-2026-11-22-evening), [Episode 2](docs/validation/M7A_SESSION.md#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18)).
  So is the original's own [`DEMO1` recording](docs/validation/M4B.md#real-maps-and-demo1).
- **More than 550,000** real-map tics from distinct recordings, each compared with the original and every one equal.
- **More than 1,700,000** tics in all, counting those same recordings replayed on other skills and with the fast and respawn
  settings: different games that no one played by hand. Every one equal.
- **Episode 2:** 488 real-map session runs (every map, every skill, the fast, respawn and pause variants, and the original's `DEMO2`), with more than 500,000 tics in each game mode, equal to the original on game state, sound and every frame at two screen sizes; plus more than 6,000 tics of synthetic items ([record](docs/validation/M7A_SESSION.md#5-the-real-maps-local-only-counts-only)). None of those runs reaches an exit; three hand-played sessions (more than 30,000 tics) do, and are equal to the original through E2M1's exit and intermission, the secret exit to E2M9 and back to E2M6, and E2M8's victory and finale ([replay](docs/validation/M7A_SESSION.md#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18)).
- **More than 500** entries in the [quirk register](docs/QUIRKS.md), which catalogues bugs, accidents and surprises in the original
  source, each with the C file and line that causes it, what a player sees, and where this engine stands on it. None is fixed, on
  purpose, because vanilla means quirks included.

[How each tic figure is summed](docs/validation/M6A.md#142-the-readmes-evidence-figures-summed-from-the-records), and [wire 29's additions](docs/validation/WIRE29.md#8-real-maps-and-the-session).

Not counted: pause commands inserted into the existing recordings, which changed nothing in play.

<table><tr>
<td align="center"><a href="docs/GALLERY.md#game-logic"><img src="docs/media/m4b-tele1-side-by-side.svg" width="250" alt="The original C engine and the Rust engine replay the same synthetic test run side by side; every tic matches."></a><br>Game logic</td>
<td align="center"><a href="docs/GALLERY.md#picture"><img src="docs/media/m5b-status-bar-side-by-side.gif" width="250" alt="The genuine linuxdoom-1.10 engine, the Rust port and their per-pixel difference playing the same scripted session on a synthetic room: a pickup message with its bonus palette flash, then barrel damage with the red palette flashes and the face reacting"></a><br>Picture</td>
<td align="center"><a href="docs/GALLERY.md#sound"><img src="docs/media/m5c-mixer-waveforms.svg" width="250" alt="Waveforms of the genuine sound mixer, the Rust sound mixer and their difference for one synthetic session, in three panels; the difference panel is flat."></a><br>Sound</td>
</tr></table>

[See it match: all 9 animations and figures. In every side-by-side picture comparison with the original, the difference panel stays black.](docs/GALLERY.md)

The original C source is the ground truth. Each behavior runs in both the original and the Rust code, and the whole game state is
compared after every tic. Expected results come from a separate program written from the C output alone, so Rust is never checked
against itself; sanitizers, fuzzing and mutation testing (a mind-numbing amount of it:
[more than 16,000](docs/TESTING.md#mutation-totals) deliberately planted bugs so far) back that up.
Anything not proven identical is refused, not guessed.

Who writes the code, who decides and how each change is reviewed: [how it's built](docs/HOW_ITS_BUILT.md).

## Where it stands

**Works now**

- **Episode 1, playable as one session** from any start map: all nine maps including the secret level, intermissions, the screen melt and the finale ([details](docs/COMPATIBILITY.md#episode-1-as-one-session-m6a)).
- **Episode 2 as one session** in registered and retail mode: E2M1 to E2M9 with the secret route, the intermission, the sky by mode and the finale ([details](docs/COMPATIBILITY.md#the-episode-2-session-m7a)).
- **All five skills**, Nightmare included, with `-fast`, `-respawn` and the original's pause ([details](docs/COMPATIBILITY.md#wire-29-nightmare-respawn-fast-and-the-originals-pause)).
- **Picture.** Renderer, status bar, messages and palette flashes; frames equal the original's wherever compared ([details](docs/COMPATIBILITY.md#playable-build-m5b)).
- **Sound effects**, equal to the original's own sound code on the runs checked ([details](docs/COMPATIBILITY.md#sound-effects-m5c)). No music yet.

Where the original does something this engine has not proven, such as throwing a monster through a wall, the session stops at that tic instead of guessing ([what is admitted](docs/COMPATIBILITY.md#policies)).

**Not yet**

Episodes 3 and 4, menus, the automap, music and general playback of recorded demos ([the full checklist](docs/ROADMAP.md#vanilla-completeness-checklist)). On real Episode 2 maps, only the exits of E2M1, E2M5 (secret), E2M9 and E2M8 have been compared with the original, each in one hand-played session; the other maps' exits are compared on synthetic maps only ([what is admitted](docs/COMPATIBILITY.md#the-episode-2-session-m7a)).

## Play it

There is no download yet, so it builds from source. You need your own `DOOM.WAD`, Rust 1.85.0 or later
([rustup](https://rustup.rs/)) and a C compiler (on Windows, the Visual Studio build tools). Then:

```sh
git clone https://github.com/Copgunn/mutara
cd mutara
cargo run --release -p doom-play -- --iwad /path/to/DOOM.WAD --map 1 --skill hmp
```

- **Options.** `--map 1` to `9` picks the start map; `--episode 2` plays Episode 2 from E2M1, and `--map E2M3` starts it at E2M3 (retail mode shows the Episode 1 sky over it, as the original does; the launch line says so). `--skill` takes 0 (easiest) to 4 (Nightmare); `hmp` and `uv` also work for 2 and 3. `--respawn` and `--fast` are the original's flags. Each session is recorded to `doom-sessions/` (Episode 2's as `E2M<map>-skill<n>-<mode>-<time>.lmp`), so it can be checked against the original afterwards.
- **Controls.** The original's defaults: arrows move and turn, right Ctrl fires, Space uses, right Shift runs, `1`-`8` pick weapons, left mouse fires. `--bindings modern` gives WASD.
- **Other keys.** Esc pauses; from there R restarts and Q quits. End mutes.
- **Limits.** Needs an OpenGL 2.1 driver. No menus, saving or cheat codes ([every limit](docs/COMPATIBILITY.md#playable-build-m5b)).

To really play Doom today, use an established source port such as [Chocolate Doom](https://www.chocolate-doom.org/).

## Where it's (maybe) going

Everything the original does is planned, bar a few DOS-era and X11 pieces. The rest are ideas, not promises.

- **[Track 1: Faithful](docs/ROADMAP.md#track-1-faithful).** Planned: original demo playback, the other episodes and Doom II, just as exact.
  Planned, not promised: an optional "fixed" mode, off unless chosen, with the [quirk register](docs/QUIRKS.md) as its list of bugs to correct.
- **[Track 2: Presentation](docs/ROADMAP.md#track-2-presentation).** Ideas: a modern renderer, smooth high frame rates, VR; none can change gameplay.
- **[Track 3: Beyond vanilla](docs/ROADMAP.md#track-3-beyond-vanilla).** Ideas: scripting, a live editor with rewind, TAS tools, all as separate optional modes.

## For developers, contributing and license

- Docs start at the [index](docs/README.md). Contributors read [CONTRIBUTING.md](CONTRIBUTING.md); AI agents read [AGENTS.md](AGENTS.md).
- The tests need no game files: `cargo test --workspace --locked` ([testing](docs/TESTING.md)).
- The Rust workspace is GPL-2.0-only ([license](LICENSE.TXT)). id Software's source, history and attribution are preserved ([original README](README.TXT)).
- Game data is never distributed ([assets](docs/ASSETS.md)).
