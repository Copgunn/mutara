//! The version-110 demo of any episode (Rust-only, from the C): `parse_demo_episode` returns the
//! header's raw skill, episode and map bytes as `G_DoPlayDemo` reads them (g_game.c:1596-1601),
//! `DemoHeaderEpisode::start` applies `G_InitNew`'s clamps by game mode (g_game.c:1379-1412), and
//! `write_demo_episode` writes the episode byte as `G_BeginRecording` does (g_game.c:1555-1566),
//! equal to `write_demo_episode1_v4` for episode 1.

use doom_sim::GameMode;
use doom_sim::demo::{
    DEMO_EPISODE_INDEX, DemoError, DemoHeaderEpisode, DemoStart, parse_demo_episode,
    parse_demo_episode1_v4, write_demo_episode, write_demo_episode1_v4,
};
use doom_sim::{GameParameters, TicCommand};

fn commands() -> Vec<TicCommand> {
    [(25, 0, 0, 0), (-25, 24, -256, 1), (50, -40, 0x0400, 0x81)]
        .into_iter()
        .map(|(forward, side, angle_turn, buttons)| TicCommand {
            forward,
            side,
            angle_turn,
            buttons,
        })
        .collect()
}

#[test]
fn the_episode_byte_is_written_and_read_back_raw() {
    let both = GameParameters {
        respawn: true,
        fast: true,
    };
    let cmds = commands();
    for episode in 1..=4 {
        let bytes = write_demo_episode(episode, 7, 4, both, &cmds).expect("written");
        assert_eq!(bytes[..13], [110, 4, episode, 7, 0, 1, 1, 0, 0, 1, 0, 0, 0]);
        let (h, demo) = parse_demo_episode(&bytes).expect("read");
        let want = DemoHeaderEpisode {
            skill: 4,
            episode,
            map: 7,
            parameters: both,
        };
        assert_eq!((h, demo.commands), (want, cmds.clone()));
    }
    let v4 = write_demo_episode1_v4(3, 2, GameParameters::default(), &cmds).unwrap();
    let e1 = write_demo_episode(1, 3, 2, GameParameters::default(), &cmds).unwrap();
    assert_eq!(e1, v4, "episode 1 is the wire 29 writer's bytes");
    let (h, demo) = parse_demo_episode(&v4).unwrap();
    let (h4, demo4) = parse_demo_episode1_v4(&v4, 3).unwrap();
    assert_eq!((h.map, h.skill, h.parameters), (3, 2, h4.parameters));
    assert_eq!((h.episode, demo), (1, demo4));
    for episode in [0, 5, 255] {
        let e = write_demo_episode(episode, 1, 2, GameParameters::default(), &cmds);
        let header = DemoError::Header {
            index: DEMO_EPISODE_INDEX,
            value: episode,
        };
        assert_eq!(e, Err(header));
    }
}

#[test]
fn the_reader_keeps_the_raw_bytes_and_refuses_another_header() {
    let mut bytes = write_demo_episode(2, 1, 2, GameParameters::default(), &commands()).unwrap();
    // skill, episode, map and the two parameter bytes are read raw: any value
    let set = |i: usize, v: u8| {
        let mut b = bytes.clone();
        b[i] = v;
        parse_demo_episode(&b).expect("read").0
    };
    for v in [0, 9, 200, 255] {
        assert_eq!(set(1, v).skill, v);
        assert_eq!(set(2, v).episode, v);
        assert_eq!(set(3, v).map, v);
    }
    // any nonzero parameter byte sets the parameter (g_game.c:1594-1595)
    assert!(set(5, 7).parameters.respawn && !set(5, 7).parameters.fast);
    assert!(set(6, 255).parameters.fast && !set(6, 255).parameters.respawn);
    // the version, deathmatch, nomonsters, consoleplayer and playeringame bytes are refused
    for (i, v) in [
        (0, 109),
        (4, 1),
        (7, 1),
        (8, 1),
        (9, 0),
        (10, 1),
        (11, 1),
        (12, 1),
    ] {
        let mut b = bytes.clone();
        b[i] = v;
        let e = parse_demo_episode(&b).map(|_| ());
        assert_eq!(e, Err(DemoError::Header { index: i, value: v }), "byte {i}");
    }
    assert_eq!(
        parse_demo_episode(&bytes[..12]).map(|_| ()),
        Err(DemoError::Truncated)
    );
    bytes.pop();
    assert!(parse_demo_episode(&bytes).is_err(), "no end marker");
}

#[test]
fn the_start_is_g_initnews_clamp_by_game_mode() {
    let header = |skill, episode, map| DemoHeaderEpisode {
        skill,
        episode,
        map,
        parameters: GameParameters::default(),
    };
    let start = |skill, episode, map| DemoStart {
        skill,
        episode,
        map,
    };
    use GameMode::{Commercial, Registered, Retail, Shareware};
    for (h, mode, want) in [
        (header(2, 2, 5), Registered, start(2, 2, 5)),
        (header(5, 2, 5), Registered, start(4, 2, 5)),
        (header(255, 2, 5), Retail, start(4, 2, 5)),
        (header(2, 0, 5), Registered, start(2, 1, 5)),
        (header(2, 4, 5), Registered, start(2, 3, 5)),
        (header(2, 4, 5), Retail, start(2, 4, 5)),
        (header(2, 9, 5), Retail, start(2, 4, 5)),
        (header(2, 2, 5), Shareware, start(2, 1, 5)),
        (header(2, 2, 5), Commercial, start(2, 2, 5)),
        (header(2, 9, 5), Commercial, start(2, 3, 5)),
        (header(2, 2, 0), Registered, start(2, 2, 1)),
        (header(2, 2, 10), Registered, start(2, 2, 9)),
        (header(2, 2, 10), Retail, start(2, 2, 9)),
        (header(2, 2, 32), Commercial, start(2, 2, 32)),
        (header(2, 2, 0), Commercial, start(2, 2, 1)),
    ] {
        assert_eq!(h.start(mode), want, "{h:?} {mode:?}");
    }
}
