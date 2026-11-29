# Mutara

This is a Rust rewrite of the DOOM engine that accepts only behavior checked against id Software's Linux DOOM 1.10
source, tic by tic (a tic is the game's 1/35-second step). Anything not proven identical to the original is refused.
Most ports go for playable first and exact second; this one goes the other way round. (Mutara is the engine; its vanilla core, in this repository, is mutara-doom.)

It is meant for exact-behavior work: recorded demos (files of a player's inputs) stay in sync only if every tic
matches, which is what speedrun and tool-assisted (TAS) research need.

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

- **More than 550,000** real-map tics from distinct recordings, each compared with the original and every one equal.
- **More than 1,700,000** tics in all, counting those same recordings replayed on other skills and with the fast and respawn
  settings: different games that no one played by hand. Every one equal.
- **86 hand-played sessions** (over 290,000 tics), each checked against the original and every one in sync
  ([M5c](docs/validation/M5C.md#hand-played-checks), [M5d](docs/validation/M5D.md#hand-played-checks), [M6a](docs/validation/M6A.md#5-after-the-hand-test-gate-2026-11-22-evening)).
  These sessions are already counted in the first figure above, not on top of it. The original's own `DEMO1` recording
  [stays in sync](docs/validation/M4B.md#real-maps-and-demo1) too.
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
[more than 750](docs/validation/WIRE29.md#12-mutation-testing) deliberately planted bugs for the last change alone) back that up.
Anything not proven identical is refused, not guessed.

Who writes the code, who decides and how each change is reviewed: [how it's built](docs/HOW_ITS_BUILT.md).

## Where it stands

**Works now**

- **Episode 1 as one session**, at full speed from any start map: all nine maps, both exits, intermissions, the screen melt and the finale ([details](docs/COMPATIBILITY.md#episode-1-as-one-session-m6a)).
- **All five skills**, Nightmare included, with `-fast`, `-respawn` and the original's pause ([details](docs/COMPATIBILITY.md#wire-29-nightmare-respawn-fast-and-the-originals-pause)).
- **Picture.** Renderer, status bar, messages and palette flashes; frames equal the original's wherever compared ([details](docs/COMPATIBILITY.md#playable-build-m5b)).
- **Sound effects**, equal to the original's own sound code on the runs checked ([details](docs/COMPATIBILITY.md#sound-effects-m5c)). No music yet.

Where the original does something this engine has not proven, such as throwing a monster through a wall, the session stops at that tic instead of guessing ([what is admitted](docs/COMPATIBILITY.md#policies)).

**Not yet**

Episodes 2 to 4, menus, the automap, music and general demo playback ([the full checklist](docs/ROADMAP.md#vanilla-completeness-checklist)).

## Play it

`doom-play` plays Episode 1 with your own `DOOM.WAD`, from the map you pick (E1M1 to E1M9). Skills run 0 to 4: `hmp` and `uv`
are 2 and 3, `nightmare` is 4. `--respawn` and `--fast` are the original's flags. Each exit leads to the tally screen and the
next map, and E1M8's exit leads to the episode's ending text and picture. To really play
Doom, use an established source port such as [Chocolate Doom](https://www.chocolate-doom.org/).

There is no download yet: playing and the tests below both build from source. You need Rust 1.85.0 or later
([rustup](https://rustup.rs/)) and a C compiler (on Windows, the Visual Studio build tools). From the cloned top folder:

```sh
cargo run --release -p doom-play -- --iwad /path/to/DOOM.WAD --map 1 --skill hmp --sessions /path/for/sessions
```

- **Controls.** The original's defaults: arrows move and turn, right Ctrl fires, Space uses, right Shift runs, `1`-`8`
  pick weapons, mouse left fires (`--bindings modern` gives WASD). Pause is the original's pause (`P` too with `--bindings modern`), Esc pauses the window (R restarts, Q quits), End mutes.
- **Limits.** Needs an OpenGL 2.1 driver; no menus, saving or cheat codes
  ([every limit, and what has been tried](docs/COMPATIBILITY.md#playable-build-m5b)). On Nightmare or with `--respawn`, a session can stop early where
  the original reads memory that belonged to a monster which has since respawned, and Mutara stops there instead of guessing
  (four causes, [listed](docs/COMPATIBILITY.md#wire-29-nightmare-respawn-fast-and-the-originals-pause)).

## Run the tests (no game files needed)
Built with the same Rust and C compiler as above; no game files, graphics, audio or network:

```sh
cargo test --workspace --locked
cargo run -p doom-sim --example player_barrels --locked  # exploding barrels, chain reactions, monsters
```

## Where it's (maybe) going

Everything the original does is planned, bar a few DOS-era and X11 pieces. The rest are ideas, not promises.

- **[Track 1: Faithful](docs/ROADMAP.md#track-1-faithful).** Planned: original demo playback, the other episodes and Doom II, just as exact.
  Planned, not promised: an optional "fixed" mode, off unless chosen, with the [quirk register](docs/QUIRKS.md) as its list of bugs to correct.
- **[Track 2: Presentation](docs/ROADMAP.md#track-2-presentation).** Ideas: a modern renderer, smooth high frame rates, VR; none can change gameplay.
- **[Track 3: Beyond vanilla](docs/ROADMAP.md#track-3-beyond-vanilla).** Ideas: scripting, a live editor with rewind, TAS tools, all as separate optional modes.

## For developers, contributing and license

Docs start at the [index](docs/README.md); contributors read [CONTRIBUTING.md](CONTRIBUTING.md), AI agents
[AGENTS.md](AGENTS.md). id Software's source, history and attribution are preserved; the Rust workspace is GPL-2.0-only
([license](LICENSE.TXT), [original README](README.TXT)); game data is never distributed ([assets](docs/ASSETS.md)).
