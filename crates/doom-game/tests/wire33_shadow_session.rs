//! The shadow-bite items SHADBITE and SHADSPEC (a Demon and a Spectre bite a player whose body
//! carries `MF_SHADOW`, `P_GivePower` p_inter.c:300-305, `A_SargAttack` p_enemy.c:935-948) through
//! the episode session that plays the bite (`Session::new_episode_bite_on_shadowed_body`), and its
//! saved state `DSES` version 6 against version 5.
//!
//! Expectations come from the genuine engine and the independent encoders, never from Rust output:
//! `tests/reference/shadow_bite_state.txt` (DSIM48, which a DSIM49 capture equals with wire 32's
//! `profile` and `context.schema` put back) and `tests/reference/wire33_state.txt` (DSIM49).
//! Capture `j` is the state after `j` session tics. The inputs are generated, never committed:
//! `python3 tools/reference/e2_wad.py --out DIR` and `shadow_bite_wad.py --out DIR`, then
//! `SHADOW_BITE_INPUTS=DIR`; the tests that need them are ignored without it.
use doom_game::session::demo::EpisodeDemo;
use doom_game::session::finale_melt::Configuration;
use doom_game::session::state::{DsesError, SessionState};
use doom_game::session::state_v2::SessionStateV2;
use doom_game::session::state_v3::SessionStateV3;
use doom_game::session::state_v4::SessionStateV4;
use doom_game::session::state_v5::SessionStateV5;
use doom_game::session::state_v6::SessionStateV6;
use doom_game::session::{ModeSetting, Session, SessionData, SessionMode, SessionSettings};
use doom_game::session::{SessionWitness, finale_melt::FinaleMeltTicReport};
use doom_sim::{Diagnostic, DiagnosticLimits, PlayerBodyError, SimError, Snapshot, StateField};
use doom_sim::{PLAYER_EPISODE2_V3_CONTEXT_SCHEMA, PLAYER_EPISODE2_V4_CONTEXT_SCHEMA, TicCommand};
use doom_test_evidence::sha256;
use std::path::PathBuf;
use std::sync::Arc;

const NEEDS: &str =
    "needs SHADOW_BITE_INPUTS (tools/reference/e2_wad.py and shadow_bite_wad.py --out)";

fn repo(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

/// `(item, WADs, capture digests)` of a golden's `I` and `C` rows.
fn golden(path: &str) -> Vec<(String, Vec<String>, Vec<String>)> {
    let text = std::fs::read_to_string(repo(path)).expect("golden");
    let mut items: Vec<(String, Vec<String>, Vec<String>)> = Vec::new();
    for f in text.lines().map(|l| l.split(',').collect::<Vec<_>>()) {
        match f[0] {
            "I" => items.push((
                f[1].into(),
                f[10].split(';').map(Into::into).collect(),
                vec![],
            )),
            "C" => {
                let item = items.last_mut().expect("an I row first");
                assert_eq!(f[2].parse::<usize>().ok(), Some(item.2.len()));
                item.2.push(f[3].into());
            }
            _ => {}
        }
    }
    assert_eq!(items.len(), 2, "{path}: SHADBITE and SHADSPEC");
    items
}

fn input(name: &str) -> Vec<u8> {
    let path = if name.starts_with("tests/") {
        repo(name)
    } else {
        PathBuf::from(std::env::var_os("SHADOW_BITE_INPUTS").expect(NEEDS)).join(name)
    };
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The item's session data (episode 2, registered mode forced, the demo after the WADs), its
/// commands, settings and the new game of `config`.
fn session(name: &str, wads: &[String], config: Configuration) -> (Session, Vec<TicCommand>) {
    let files: Vec<Vec<u8>> = wads.iter().map(|w| input(w)).collect();
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let (lmp, lmp_name) = (input(&format!("{name}.lmp")), format!("{name}.lmp"));
    let setting = ModeSetting::Force(SessionMode::Registered);
    let data = SessionData::load_episode(&refs, &[(&lmp_name, &lmp)], setting, 2).expect("data");
    let demo = EpisodeDemo::parse(&lmp, SessionMode::Registered).expect("an Episode 2 demo");
    let settings = SessionSettings {
        map: demo.map,
        skill: demo.skill,
        screenblocks: 10,
    };
    let (data, p) = (Arc::new(data), demo.parameters);
    let s = match config {
        Configuration::EpisodeSession => Session::new_episode(data, settings, p, 2),
        _ => Session::new_episode_bite_on_shadowed_body(data, settings, p, 2),
    };
    assert_eq!(s.as_ref().map(Session::configuration).ok(), Some(config));
    (s.expect("starts"), demo.commands)
}

/// One session tic and the melt steps after it.
fn tic(s: &mut Session, cmd: TicCommand) -> Result<FinaleMeltTicReport, SessionWitness> {
    let r = s.tic_finale_and_melt(cmd).map_err(|e| e.witness)?;
    while s.melt_in_progress() {
        s.melt_step(&mut doom_render::Frame::new())
            .expect("a melt step");
    }
    Ok(r)
}

/// A DSIM49 capture's value of `path` with wire 32's `profile` and `context.schema` put back.
fn put_back(path: &str, value: &[u8]) -> Vec<u8> {
    match path {
        "profile" => {
            assert_eq!(value, 33_u32.to_le_bytes(), "policy 33");
            32_u32.to_le_bytes().to_vec()
        }
        "context.schema" => {
            assert_eq!(value, PLAYER_EPISODE2_V4_CONTEXT_SCHEMA);
            PLAYER_EPISODE2_V3_CONTEXT_SCHEMA.to_vec()
        }
        _ => value.to_vec(),
    }
}

/// The goldens' `#state` digest of a capture with the version word `version`, each kept field's
/// value passed through `value`.
fn digest(s: &Snapshot, version: u32, value: impl Fn(&str, &[u8]) -> Vec<u8>) -> String {
    let framed = |out: &mut Vec<u8>, p: &str, v: &[u8]| {
        out.extend((p.len() as u32).to_le_bytes());
        out.extend(p.as_bytes());
        out.extend((v.len() as u64).to_le_bytes());
        out.extend(v);
    };
    let kept = |f: &&StateField| !f.path().starts_with("map.") && !f.path().starts_with("events.");
    let mut body = b"DSIM".to_vec();
    body.extend(version.to_le_bytes());
    body.extend((s.fields().filter(kept).count() as u64).to_le_bytes());
    for f in s.fields().filter(kept) {
        framed(&mut body, f.path(), &value(f.path(), f.value()));
    }
    for f in s
        .fields()
        .filter(|f| f.path().starts_with("events.sounds."))
    {
        framed(&mut body, f.path(), f.value());
    }
    sha256(&body)
}

/// Both items through the new session equal every capture of both goldens to the demo's end (130
/// tics, 131 captures, the bites at captures 36, 94 and 120); the frozen episode session equals
/// the DSIM48 golden to capture 35 and refuses session tic 35, the first bite, with the typed
/// `PlayerBody(Invariant)` and the state after tic 34 kept.
#[test]
#[ignore = "needs SHADOW_BITE_INPUTS (tools/reference/e2_wad.py and shadow_bite_wad.py --out)"]
fn the_shadow_bite_items_through_the_session_equal_both_goldens() {
    let g49 = golden("tests/reference/wire33_state.txt");
    for ((name, wads, want48), (name49, _, want49)) in
        golden("tests/reference/shadow_bite_state.txt")
            .into_iter()
            .zip(g49)
    {
        assert_eq!(name, name49);
        let (mut s, cmds) = session(
            &name,
            &wads,
            Configuration::EpisodeSessionBiteOnShadowedBody,
        );
        let both = |s: &Session| {
            let snap = s.level().snapshot();
            (
                digest(&snap, 48, put_back),
                digest(&snap, 49, |_, v| v.to_vec()),
            )
        };
        let mut got = vec![both(&s)];
        for &cmd in &cmds {
            tic(&mut s, cmd)
                .unwrap_or_else(|w| panic!("{name}: refused at {}: {w:?}", got.len() - 1));
            got.push(both(&s));
        }
        let (got48, got49): (Vec<String>, Vec<String>) = got.into_iter().unzip();
        assert_eq!((cmds.len(), got48.len()), (130, 131), "{name}");
        assert_eq!(
            got48, want48,
            "{name}: DSIM48 with the three values put back"
        );
        assert_eq!(got49, want49, "{name}: DSIM49");
        let (mut f, cmds) = session(&name, &wads, Configuration::EpisodeSession);
        let mut kept = vec![digest(&f.level().snapshot(), 48, |_, v| v.to_vec())];
        let refused = cmds.iter().find_map(|&cmd| match tic(&mut f, cmd) {
            Ok(_) => {
                kept.push(digest(&f.level().snapshot(), 48, |_, v| v.to_vec()));
                None
            }
            Err(w) => Some((f.gametic(), w)),
        });
        let bite = SessionWitness::Simulation(SimError::PlayerBody(PlayerBodyError::Invariant));
        assert_eq!(refused, Some((35, bite)), "{name}: the frozen session");
        assert_eq!(
            kept,
            want48[..36],
            "{name}: the frozen session to capture 35"
        );
        assert_eq!(
            digest(&f.level().snapshot(), 48, |_, v| v.to_vec()),
            want48[35]
        );
        eprintln!(
            "{name}: {} tics, {} captures equal to both goldens; the episode session refuses tic 35",
            cmds.len(),
            got48.len()
        );
    }
}

/// `b` with its version word set to `version` and the embedded level at `at` replaced by `level`.
fn with(b: &[u8], version: u16, at: usize, level: &[u8]) -> Vec<u8> {
    let mut x = b.to_vec();
    x[4..6].copy_from_slice(&version.to_le_bytes());
    x[at..at + level.len()].copy_from_slice(level);
    x
}

/// Both items in both episode sessions in lock step, at every state before the frozen session's
/// refusal (after the load and after tics 0 to 34): the `DSES` 6 bytes are the `DSES` 5 bytes with
/// the version word 6 and the level's DSIM49 capture in place of its DSIM48 one, whose fields are
/// equal but for `profile` and `context.schema`. Each reader refuses the other's version and the
/// other's level; each configuration refuses to save the other's version; a restore takes only
/// its own level.
#[test]
#[ignore = "needs SHADOW_BITE_INPUTS (tools/reference/e2_wad.py and shadow_bite_wad.py --out)"]
fn dses_6_is_dses_5_with_its_version_and_the_dsim49_level() {
    let limits = DiagnosticLimits::default();
    let mut states = 0;
    for (name, wads, _) in golden("tests/reference/shadow_bite_state.txt") {
        let (mut f, cmds) = session(&name, &wads, Configuration::EpisodeSession);
        let (mut s, _) = session(
            &name,
            &wads,
            Configuration::EpisodeSessionBiteOnShadowedBody,
        );
        for t in 0..=35 {
            let (a, b) = (
                f.save_v5().expect("v5").encode(),
                s.save_v6().expect("v6").encode(),
            );
            let (l5, l6) = (f.level().snapshot(), s.level().snapshot());
            let (c5, c6) = (l5.canonical_bytes(), l6.canonical_bytes());
            assert_eq!((l5.version(), l6.version()), (48, 49));
            let fields = |x: &Snapshot, back: bool| -> Vec<(String, Vec<u8>)> {
                let v = |f: &StateField| {
                    if back {
                        put_back(f.path(), f.value())
                    } else {
                        f.value().to_vec()
                    }
                };
                x.fields().map(|f| (f.path().to_owned(), v(f))).collect()
            };
            assert_eq!(fields(&l6, true), fields(&l5, false), "{name} {t}");
            assert!(Diagnostic::decode_episode2_v4(&c6, limits).is_ok());
            assert!(Diagnostic::decode_episode2_v3(&c6, limits).is_err());
            assert!(Diagnostic::decode_episode2_v4(&c5, limits).is_err());
            let at = a.windows(4).position(|w| w == b"DSIM").expect("the level");
            assert_eq!(
                (a.len(), &a[at..at + c5.len()]),
                (b.len(), &c5[..]),
                "{name} {t}"
            );
            assert_eq!(with(&b, 5, at, &c5), a, "{name} {t}: the only differences");
            let v6 = SessionStateV6::decode(&b).expect("decodes");
            assert_eq!(v6.encode(), b);
            assert!(matches!(
                SessionStateV6::decode(&a),
                Err(DsesError::Version(5))
            ));
            assert!(matches!(
                SessionStateV5::decode(&b),
                Err(DsesError::Version(6))
            ));
            let lv = SessionStateV5::decode(&with(&b, 5, at, &c6));
            assert!(matches!(lv, Err(DsesError::Level(_))), "{lv:?}");
            let lv = SessionStateV6::decode(&with(&b, 6, at, &c5));
            assert!(matches!(lv, Err(DsesError::Level(_))), "{lv:?}");
            assert!(matches!(
                f.save_v6(),
                Err(DsesError::Configuration(Configuration::EpisodeSession))
            ));
            let other =
                |e| matches!(e, Some(DsesError::Configuration(c)) if c == s.configuration());
            assert!(other(s.save_v5().err()) && other(s.save_v4().err()));
            let data = s.data().clone();
            let back = Session::restore_v6(data.clone(), &v6, s.level().clone()).expect("restores");
            assert_eq!(back.save_v6().expect("v6").encode(), b);
            assert!(Session::restore_v6(data, &v6, f.level().clone()).is_err());
            states += 1;
            if let Some(&cmd) = cmds.get(t).filter(|_| t < 35) {
                assert!(
                    tic(&mut f, cmd).is_ok() && tic(&mut s, cmd).is_ok(),
                    "{name} {t}"
                );
            }
        }
    }
    eprintln!("{states} states: DSES 6 is DSES 5 but for the version word and the level's values");
}

/// A version word alone: the `DSES` 6 reader refuses versions 1 to 5 (and 7), and the readers of
/// versions 1 to 5 refuse 6, before reading anything else.
#[test]
fn each_reader_refuses_the_other_versions() {
    let header = |v: u16| [&b"DSES"[..], &v.to_le_bytes(), &[0; 64]].concat();
    for v in [1, 2, 3, 4, 5, 7] {
        let e = SessionStateV6::decode(&header(v));
        assert!(
            matches!(e, Err(DsesError::Version(x)) if x == v),
            "{v}: {e:?}"
        );
    }
    let six = header(6);
    let refused = |e: Option<DsesError>| matches!(e, Some(DsesError::Version(6)));
    assert!(refused(SessionState::decode(&six).err()));
    assert!(refused(SessionStateV2::decode(&six).err()));
    assert!(refused(SessionStateV3::decode(&six).err()));
    assert!(refused(SessionStateV4::decode(&six).err()));
    assert!(refused(SessionStateV5::decode(&six).err()));
}

/// `SessionStateV6::check` is the rule its reader applies: it accepts the session's own state
/// and refuses one whose start map is outside 1 to 9, as the decoder refuses that state's
/// bytes.
#[test]
#[ignore = "needs SHADOW_BITE_INPUTS (tools/reference/e2_wad.py and shadow_bite_wad.py --out)"]
fn dses_6_check_refuses_what_its_reader_refuses() {
    let (name, wads, _) = golden("tests/reference/shadow_bite_state.txt").remove(0);
    let (s, _) = session(
        &name,
        &wads,
        Configuration::EpisodeSessionBiteOnShadowedBody,
    );
    let mut state = s.save_v6().expect("v6");
    assert!(state.check().is_ok());
    state.base.settings.map = 0;
    let refused = |e: Option<DsesError>| matches!(e, Some(DsesError::Value("start map")));
    assert!(refused(state.check().err()));
    assert!(refused(SessionStateV6::decode(&state.encode()).err()));
}
