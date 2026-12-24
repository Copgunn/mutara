//! The stale `spechit` item STALESPC (`tools/reference/stale_spechit_goldens.py`,
//! E1M1, registered, skill 3) against the genuine engine.
//!
//! The player uses the S1 line 23 and, in the same tic, the pistol's shot wakes
//! a Demon asleep in its spawn state with `movecount` 1 facing that line's
//! ledge (p_inter.c:912-914). The use block runs before the weapon
//! (p_user.c:326, 334) and the use clears the line at once (p_switch.c:211-212),
//! so the Demon's `P_Move` (p_enemy.c:764-766), blocked by the ledge with its
//! box over the spent line, finds no special line (p_map.c:239-244) and returns
//! false keeping `movedir` (p_enemy.c:310-311); `P_NewChaseDir` then reads it as
//! `olddir` (p_enemy.c:378-379). With the line still special `P_Move` sets
//! `DI_NODIR` (p_enemy.c:313), the turnaround is allowed and one draw fewer is
//! made (p_enemy.c:416-419, 450).
//!
//! The golden, `tests/reference/stale_spechit_state.txt`, holds the genuine
//! state digest of every capture over DSIM49 (the encoder
//! `level_snapshot_wire33.py`) and over DSIM45 (`level_snapshot_wire29.py`), the
//! facts the genuine observer printed, and the DSIM45 digest of every capture
//! of the genuine engine with the use's clear held until the players phase ends
//! (`staleuse`, p_switch.c:212 moved to p_tick.c:152); no Rust output feeds it.
//! The episode session's constructor, `original_player_episode2_v4_level_at`
//! with episode 1, must equal the genuine engine at every capture;
//! `original_player_episode1_v7_level_at` keeps the stale entry, so it must
//! equal the genuine engine up to the wake, differ there, and equal `staleuse`
//! at every capture.
//!
//! **Tic convention.** Capture `j` is the state after `j` session tics.
use doom_sim::{demo, *};
use doom_test_evidence::sha256;
use std::path::{Path, PathBuf};

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

/// The golden: per capture the genuine DSIM49 and DSIM45 digests and the
/// `staleuse` DSIM45 digest, the facts and the `staleuse` row (first differing
/// capture, DSIM49 digest, DSIM45 digest).
struct Golden {
    wads: Vec<String>,
    map: u8,
    skill: usize,
    captures: Vec<[String; 3]>,
    facts: Vec<(String, String)>,
    stale: (usize, [String; 2]),
}

fn golden() -> Golden {
    let text = std::fs::read_to_string(repo("tests/reference/stale_spechit_state.txt"))
        .expect("the golden");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("#schema,DOOM-STALE-SPECHIT-STATE-v1"));
    let mut g = Golden {
        wads: Vec::new(),
        map: 0,
        skill: 0,
        captures: Vec::new(),
        facts: Vec::new(),
        stale: (0, [String::new(), String::new()]),
    };
    for line in lines.filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split(',').collect();
        match f[0] {
            "F" => {}
            "I" => {
                assert_eq!((f[1], f[2], f[3]), ("STALESPC", "registered", "1"));
                g.map = f[4].parse().expect(line);
                g.skill = f[5].parse().expect(line);
                g.wads = f[10].split(';').map(str::to_owned).collect();
            }
            "C" => {
                assert_eq!(f[2].parse::<usize>().expect(line), g.captures.len());
                g.captures
                    .push([f[3].to_owned(), f[4].to_owned(), f[5].to_owned()]);
            }
            "W" => g.facts.push((f[2].to_owned(), f[3].to_owned())),
            "V" => {
                assert_eq!((f[1], f[2]), ("staleuse", "STALESPC"));
                g.stale = (
                    f[3].parse().expect(line),
                    [f[4].to_owned(), f[5].to_owned()],
                );
            }
            _ => panic!("row {line}"),
        }
    }
    g
}

impl Golden {
    fn fact(&self, name: &str) -> &str {
        let found = self.facts.iter().find(|(f, _)| f == name);
        &found.unwrap_or_else(|| panic!("fact {name}")).1
    }
    fn wake(&self) -> usize {
        self.fact("wake").parse().expect("the wake capture")
    }
}

fn input(name: &str) -> Vec<u8> {
    let path = if name.starts_with("tests/") {
        repo(name)
    } else {
        PathBuf::from(
            std::env::var_os("STALE_SPECHIT_INPUTS")
                .expect("STALE_SPECHIT_INPUTS: run stale_spechit_goldens.py --out DIR"),
        )
        .join(name)
    };
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// `R_InitTextures`' table from the WADs in load order: the last `TEXTURE1`
/// and `TEXTURE2` (r_data.c), each texture's name and height.
fn textures(wads: &[String]) -> TextureHeights {
    let mut last: [Option<Vec<u8>>; 2] = [None, None];
    for w in wads {
        let bytes = input(w);
        let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
        for (k, name) in ["TEXTURE1", "TEXTURE2"].into_iter().enumerate() {
            if let Some(i) = wad.find(name) {
                last[k] = wad.data(i).map(<[u8]>::to_vec);
            }
        }
    }
    let word = |b: &[u8], at: usize| i32::from_le_bytes(b[at..at + 4].try_into().unwrap());
    let mut out = Vec::new();
    for lump in last.iter().flatten() {
        for k in 0..word(lump, 0) as usize {
            let at = word(lump, 4 + 4 * k) as usize;
            let name: [u8; 8] = lump[at..at + 8].try_into().unwrap();
            out.push((name, i16::from_le_bytes([lump[at + 14], lump[at + 15]])));
        }
    }
    out
}

const SKILLS: [Skill; 5] = [
    Skill::Baby,
    Skill::Easy,
    Skill::Medium,
    Skill::Hard,
    Skill::Nightmare,
];

/// The level under the episode session's constructor (`episode_session`) or
/// under wire 29's, and the demo's commands.
fn level(g: &Golden, episode_session: bool) -> (Simulation, Vec<TicCommand>) {
    let lmp = input("STALESPC.lmp");
    assert_eq!((lmp[2], lmp[3]), (1, g.map), "episode 1, the map");
    let (h, d) = demo::parse_demo_episode1_v4(&lmp, g.map).expect("the demo");
    assert_eq!(usize::from(h.skill), g.skill);
    let bytes = input(&g.wads[0]);
    let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
    let name = format!("E1M{}", g.map);
    let m = doom_map::Map::from_wad(&wad, &name, doom_map::MapLimits::default()).expect("map");
    let (skill, ctx) = (SKILLS[g.skill], MapContextOptions::default());
    let s = if episode_session {
        Simulation::original_player_episode2_v4_level_at(
            m,
            1,
            g.map,
            skill,
            h.parameters,
            textures(&g.wads),
            GameMode::Registered,
            ctx,
            LevelStart::NewGame,
            0,
        )
    } else {
        Simulation::original_player_episode1_v7_level_at(
            m,
            g.map,
            skill,
            h.parameters,
            ctx,
            LevelStart::NewGame,
            0,
        )
    };
    (s.expect("the map loads"), d.commands)
}

fn framed(out: &mut Vec<u8>, path: &str, value: &[u8]) {
    out.extend((path.len() as u32).to_le_bytes());
    out.extend(path.as_bytes());
    out.extend((value.len() as u64).to_le_bytes());
    out.extend(value);
}

/// The golden's state digest of a capture (DSIM49 or DSIM45), which that
/// format's reader must read.
fn digest(s: &Simulation, version: u32) -> String {
    let snap = s.snapshot();
    assert_eq!(snap.version(), version);
    let bytes = snap.canonical_bytes();
    let read = match version {
        49 => Diagnostic::decode_episode2_v4(&bytes, DiagnosticLimits::default()).err(),
        _ => Diagnostic::decode_episode1_v7(&bytes, DiagnosticLimits::default()).err(),
    };
    assert_eq!(read, None, "the DSIM{version} reader, tic {}", s.tic());
    let kept = |f: &&StateField| !f.path().starts_with("map.") && !f.path().starts_with("events.");
    let mut body = b"DSIM".to_vec();
    body.extend(version.to_le_bytes());
    body.extend((snap.fields().filter(kept).count() as u64).to_le_bytes());
    for f in snap.fields().filter(kept) {
        framed(&mut body, f.path(), f.value());
    }
    for f in snap
        .fields()
        .filter(|f| f.path().starts_with("events.sounds."))
    {
        framed(&mut body, f.path(), f.value());
    }
    sha256(&body)
}

/// The digests of a whole play (one per capture); a refusal fails the test.
fn play(g: &Golden, episode_session: bool) -> Vec<String> {
    let (mut s, commands) = level(g, episode_session);
    let version = if episode_session { 49 } else { 45 };
    let none = TicCommand::default();
    let mut out = vec![digest(&s, version)];
    for (tic, c) in commands.iter().enumerate() {
        if let Err(e) = s.advance([*c, none, none, none]) {
            panic!("refused at session tic {tic}: {e:?}");
        }
        out.push(digest(&s, version));
    }
    out
}

/// The episode session's constructor with episode 1 follows the original: the
/// Demon woken in the tic the player spends line 23 keeps `movedir`, and every
/// capture equals the genuine engine's over DSIM49.
#[test]
#[ignore = "needs STALE_SPECHIT_INPUTS from tools/reference/stale_spechit_goldens.py --out DIR"]
fn the_episode_session_keeps_movedir_for_a_monster_woken_after_a_spent_use() {
    let g = golden();
    let got = play(&g, true);
    assert_eq!(got.len(), g.captures.len(), "run whole");
    let first = got.iter().zip(&g.captures).position(|(a, b)| *a != b[0]);
    assert_eq!(
        first, None,
        "the first capture differing from the genuine engine"
    );
}

/// Wire 29's constructor keeps the spent line in the woken Demon's `spechit`:
/// it equals the genuine engine over DSIM45 up to the capture before the wake,
/// first differs at the wake capture, and equals the genuine engine with the
/// use's clear held until the players phase ends (`staleuse`) at every capture.
#[test]
#[ignore = "needs STALE_SPECHIT_INPUTS from tools/reference/stale_spechit_goldens.py --out DIR"]
fn wire_29_sets_di_nodir_where_the_original_keeps_movedir() {
    let g = golden();
    let got = play(&g, false);
    let k = g.wake();
    assert_eq!(got.len(), g.captures.len(), "run whole");
    let first = got.iter().zip(&g.captures).position(|(a, b)| *a != b[1]);
    assert_eq!(
        first,
        Some(k),
        "the first capture differing from the genuine engine"
    );
    assert_eq!(got[k], g.stale.1[1], "the staleuse capture at the wake");
    let other = got.iter().zip(&g.captures).position(|(a, b)| *a != b[2]);
    assert_eq!(other, None, "the first capture differing from staleuse");
}

/// The golden's shape without the inputs: one capture per session tic, the
/// facts of the genuine observer (line 23 spent in the wake tic, the blocked
/// move with no special line and `movedir` east kept as `olddir`; under
/// `staleuse` the line alone in `spechit` and `olddir` `DI_NODIR`), and the
/// `staleuse` row at the wake with digests other than the genuine ones.
#[test]
fn the_stale_spechit_golden_holds_the_scenario() {
    let g = golden();
    let k = g.wake();
    assert_eq!((g.captures.len(), k), (612, 581));
    assert_eq!(g.fact("line"), "3");
    assert_eq!(g.fact("before"), "S_SARG_STND:0:1");
    assert_eq!(g.fact("special"), "23:0");
    assert_eq!(g.fact("genuine"), "0:0:0:3=0;7=0");
    assert_eq!(g.fact("staleuse"), "1:0:8:3");
    assert_eq!(g.stale.0, k);
    let hex = |d: &str| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit());
    assert!(g.captures.iter().flatten().all(|d| hex(d)));
    assert!(
        g.stale
            .1
            .iter()
            .zip(&g.captures[k])
            .all(|(a, b)| hex(a) && a != b)
    );
    let same = |c: &[String; 3]| c[1] == c[2];
    assert!(g.captures[..k].iter().all(same) && !g.captures[k..].iter().any(same));
    assert_eq!(g.captures[k][2], g.stale.1[1]);
}
