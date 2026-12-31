//! Frames of an Episode 2 session item for the record's animations (`tools/media/m7a_session_visual.py`).
//!
//! `--wad FILE`... `--demo LMP --mode registered|retail --out DIR` plays the demo through the episode
//! session as the committed comparison does (`Session::new_episode_bite_on_shadowed_body`, a tic per command, screen size 10)
//! and writes `d_TIC.raw` (the tic's frame, 320x200 palette indices) and `index.txt`
//! (`D,tic,palette,kind`, `kind` the tic's `FinaleMeltTicKind` variant), and each step
//! of a melt the tic started as `m_TIC_STEP.raw` with an `M,tic,step,palette,done` line. Rust only: the frames are not
//! compared with the original's here.

use doom_game::session::demo::EpisodeDemo;
use doom_game::session::{ModeSetting, Session, SessionData, SessionMode, SessionSettings};
use doom_render::Frame;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::Arc;

type Res<T> = Result<T, Box<dyn std::error::Error>>;

fn main() -> Res<()> {
    let (mut wads, mut out, mut demo, mut mode) = (Vec::new(), None, None, SessionMode::Retail);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut v = || args.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--wad" => wads.push(std::fs::read(v()?)?),
            "--demo" => demo = Some(std::fs::read(v()?)?),
            "--out" => out = Some(PathBuf::from(v()?)),
            "--mode" => {
                mode = match v()?.as_str() {
                    "registered" => SessionMode::Registered,
                    "retail" => SessionMode::Retail,
                    m => return Err(format!("mode {m}").into()),
                }
            }
            _ => return Err(format!("unknown argument {a}").into()),
        }
    }
    let out = out.ok_or("--out DIR is required")?;
    let lmp = demo.ok_or("--demo LMP is required")?;
    let parsed = EpisodeDemo::parse_episode_1_or_2(&lmp, mode).map_err(|e| format!("{e:?}"))?;
    let refs: Vec<&[u8]> = wads.iter().map(Vec::as_slice).collect();
    let data =
        SessionData::load_episode_1_or_2(&refs, &[("DEMO", &lmp)], ModeSetting::Force(mode), 2)
            .map_err(|e| format!("{e:?}"))?;
    let settings = SessionSettings {
        map: parsed.map,
        skill: parsed.skill,
        screenblocks: 10,
    };
    let mut s =
        Session::new_episode_bite_on_shadowed_body(Arc::new(data), settings, parsed.parameters, 2)
            .map_err(|e| format!("{e:?}"))?;
    std::fs::create_dir_all(&out)?;
    let (mut index, mut picture) = (String::new(), Frame::new());
    for &cmd in &parsed.commands {
        let r = match s.tic_finale_and_melt(cmd) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("the session stopped: {e:?}");
                break;
            }
        };
        let kind = format!("{:?}", r.kind);
        let kind = kind.split([' ', '{']).next().unwrap_or("");
        writeln!(index, "D,{},{},{kind}", r.tic, r.palette)?;
        std::fs::write(out.join(format!("d_{}.raw", r.tic)), s.frame().pixels())?;
        if r.wiped {
            loop {
                let m = s.melt_step(&mut picture).map_err(|e| e.to_string())?;
                let name = format!("m_{}_{}.raw", r.tic, m.step);
                std::fs::write(out.join(name), picture.pixels())?;
                writeln!(
                    index,
                    "M,{},{},{},{}",
                    r.tic,
                    m.step,
                    m.palette,
                    u8::from(m.done)
                )?;
                if m.done {
                    break;
                }
            }
        }
    }
    std::fs::write(out.join("index.txt"), index)?;
    Ok(())
}
