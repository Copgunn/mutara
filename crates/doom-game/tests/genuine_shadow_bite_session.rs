//! A Demon and a Spectre biting a player whose body carries `MF_SHADOW` (`P_GivePower`,
//! p_inter.c:300-305; `A_SargAttack`, p_enemy.c:935-948), through the session doom-play runs: after
//! the load and after every tic the level's state is the genuine engine's, by the independent
//! encoder's digests (`tests/reference/wire33_state.txt`). The inputs are generated:
//! `e2_wad.py --out DIR` and `shadow_bite_wad.py --out DIR` (tools/reference), then
//! `SHADOW_BITE_INPUTS=DIR`.
#[path = "episode_session/mod.rs"]
mod episode_session;

use doom_game::session::SessionMode;
use episode_session::committed::reference;
use episode_session::table::{Rows, root};
use episode_session::{dsim49, inputs, load_files, start, tic};

#[test]
#[ignore = "needs SHADOW_BITE_INPUTS (tools/reference/e2_wad.py and shadow_bite_wad.py --out)"]
fn a_bite_on_a_shadowed_player_leaves_the_genuine_state_at_every_tic() {
    let text = reference("wire33_state.txt");
    let kept = |l: &&str| !l.starts_with("V,") && !l.starts_with("#columns,V,");
    let rows = Rows::parse(&text.lines().filter(kept).collect::<Vec<_>>().join("\n"));
    let dir = inputs("SHADOW_BITE_INPUTS");
    let read = |p| std::fs::read(&p).unwrap_or_else(|e| panic!("{p:?}: {e}"));
    let mut captures = 0;
    for i in rows.of("I") {
        let name = &i["item"];
        let file = |w: &str| match w.starts_with("tests/") {
            true => read(root(w)),
            false => read(dir.join(w)),
        };
        let wads: Vec<Vec<u8>> = i["wads"].split(';').map(file).collect();
        let demo = read(dir.join(format!("{name}.lmp")));
        let mode = SessionMode::Registered;
        assert_eq!((&*i["game_mode"], &*i["episode"]), ("registered", "2"));
        let (data, commands, settings, p) = load_files(name, &wads, &demo, 10, mode);
        let genuine = rows.of("C").iter().filter(|c| c["item"] == *name);
        let genuine: Vec<&str> = genuine.map(|c| &*c["state_sha256"]).collect();
        assert_eq!((commands.len(), genuine.len()), (130, 131), "{name}");
        let mut s = start(data, settings, p);
        assert_eq!(dsim49(&s.level().snapshot()), genuine[0], "{name}: load");
        for (t, (&c, want)) in commands.iter().zip(&genuine[1..]).enumerate() {
            tic(&mut s, c);
            assert_eq!(dsim49(&s.level().snapshot()), *want, "{name} tic {t}");
            captures += 1;
        }
    }
    assert_eq!(captures, 260);
}
