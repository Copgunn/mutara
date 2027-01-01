//! What the app hands to the audio sink when a melt ends, and what a restart forgets, on the
//! committed synthetic episode, one update per tic of wall time. The sink's order at a melt is the
//! port's own rule (`app/finale_melt.rs`: on the last step the sink hears the melt's end and then
//! the owed buffer). The finale's tics are the genuine engine's (the item's `F` rows).
#![allow(clippy::unwrap_used, reason = "test code")]
mod m6a;

use doom_game::app::{App, AudioSink, FinaleMeltSessionTicReport, GameData, GameParameters};
use doom_game::app::{
    Host, MeltStepShown, Mode, RecordingSink, SessionConfig, SinkCall, Timestamp,
};
use doom_game::input::keys::{KEY_ESCAPE, KEY_RCTRL, KEY_UPARROW};
use doom_game::session::{ModeSetting, SessionMode};
use doom_sound::mixer::buffer_bytes;

#[derive(Default)]
struct H {
    sink: RecordingSink,
    owed: Option<[u8; 2048]>,
}

impl Host for H {
    fn timestamp(&mut self) -> Timestamp {
        Timestamp::default()
    }
    fn exists(&mut self, _: &str) -> bool {
        false
    }
    fn save(&mut self, _: &str, _: &[u8]) -> Result<(), String> {
        Ok(())
    }
    fn audio(&mut self) -> Option<&mut dyn AudioSink> {
        Some(&mut self.sink)
    }
    fn finale_melt_tic(&mut self, _: &FinaleMeltSessionTicReport<'_>) {}
    fn melt_step(&mut self, m: &MeltStepShown<'_>) {
        if m.report.done {
            self.owed = m.report.buffer.as_ref().map(buffer_bytes);
        }
    }
}

struct D {
    app: App,
    h: H,
    k: u64,
}

impl D {
    fn new(name: &str) -> Self {
        let item = m6a::item(name);
        let files: Vec<Vec<u8>> = (item.wads.iter())
            .map(|w| std::fs::read(m6a::root(w)).unwrap())
            .collect();
        let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
        let mode = match item.mode.as_str() {
            "retail" => ModeSetting::Force(SessionMode::Retail),
            _ => ModeSetting::Probe,
        };
        let data = GameData::load_episode_session_bite_on_shadowed_body(
            &refs,
            mode,
            1,
            item.map,
            item.skill,
            GameParameters::default(),
        )
        .unwrap();
        let mut h = H::default();
        let mut app = App::new(data, SessionConfig::default(), &mut h);
        app.update(0, &mut h);
        Self { app, h, k: 0 }
    }

    fn update(&mut self) {
        self.k += 1;
        self.app
            .update((self.k * 1_000_000).div_ceil(35), &mut self.h);
    }
}

/// The buffer the melt's last step owes goes to the sink, after the melt's end.
#[test]
fn the_owed_buffer_reaches_the_sink_when_a_melt_ends() {
    let mut d = D::new("CHAIN");
    d.update();
    assert!(d.app.melt_in_progress());
    while d.app.melt_in_progress() {
        d.update();
    }
    let owed = d.h.owed.expect("the melt owes a buffer");
    let [.., SinkCall::MeltEnd, SinkCall::Buffer(last)] = d.h.sink.calls[..] else {
        panic!("{:?}", d.h.sink.calls);
    };
    assert_eq!(buffer_bytes(&d.h.sink.buffers[last]), owed);
}

/// A restart from the pause screen starts a new session: no melt counted, no finale begun and no
/// art screen. FINRET's demo, as keys: the up arrow for its forward moves, the space bar for use
/// and the Ctrl key for attack.
#[test]
fn a_restart_forgets_the_melts_and_the_finale() {
    let item = m6a::item("FINRET");
    let lmp = std::fs::read(m6a::root(&item.lmp)).unwrap();
    // the 13-byte header, then four bytes a command (G_ReadDemoTiccmd, g_game.c:1491-1503)
    let commands: Vec<[bool; 3]> = (lmp[13..lmp.len() - 1].chunks(4))
        .map(|c| [c[0] == 25, c[3] & 2 != 0, c[3] & 1 != 0])
        .collect();
    let mut d = D::new("FINRET");
    let mut held = [false; 3];
    let mut k = 0;
    while d.app.art_screen_began().is_none() || d.app.melt_in_progress() {
        assert_eq!(d.app.mode(), &Mode::Playing);
        let want = commands.get(k).copied().unwrap_or([false; 3]);
        for (i, code) in [KEY_UPARROW, b' ', KEY_RCTRL].into_iter().enumerate() {
            if !d.app.melt_in_progress() && want[i] != held[i] {
                d.app.key(code, want[i], &mut d.h);
                held[i] = want[i];
            }
        }
        k += usize::from(!d.app.melt_in_progress());
        d.update();
        assert!(k < 3_000, "no art screen");
    }
    let record = m6a::Rows::read("m6a_session/FINRET.session");
    let began = |stage| {
        let f = record.of("F").iter();
        let mut f = f.filter(|f| m6a::int(f, "finalestage") == stage);
        Some(m6a::int(f.next().unwrap(), "tic") as u64)
    };
    assert_eq!(d.app.finale_began(), began(0));
    assert_eq!(d.app.art_screen_began(), began(1));
    assert!(d.app.melts() > 0);
    d.app.key(KEY_ESCAPE, true, &mut d.h);
    d.app.key(b'r', true, &mut d.h);
    assert_eq!(d.app.mode(), &Mode::Playing);
    assert_eq!(d.app.melts(), 0);
    assert_eq!(d.app.finale_began(), None);
    assert_eq!(d.app.art_screen_began(), None);
}
