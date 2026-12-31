//! The skills in doom-play. Rust-only checks: the `--skill` values 0 to 3 accepted, and the help's
//! account of the skills and of the escape stop. No genuine trace is compared here.

use crate::{HELP, parse};

fn args(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}

/// `--skill 0` and `--skill 1` are accepted beside 2, 3, `hmp` and `uv`; 4 and `nightmare` are
/// refused with a message naming nightmare; anything else is refused as before.
#[test]
fn skills_0_to_3_are_accepted_and_nightmare_is_refused() {
    for (given, want) in [
        ("0", 0),
        ("1", 1),
        ("2", 2),
        ("3", 3),
        ("hmp", 2),
        ("uv", 3),
    ] {
        let o = parse(args(&format!("--iwad a.wad --skill {given}")))
            .unwrap()
            .unwrap();
        assert_eq!(o.skill, want, "{given}");
        assert_eq!((o.map, o.screenblocks), (1, 10), "nothing else: {given}");
    }
    // 2026-11-27: wire 29 admits nightmare; its refusal here ("--skill: nightmare (4) is not built
    // yet" for 4 and nightmare) became its acceptance (pause_key_tests.rs).
    for bad in ["5", "-1", "itytd", "", "00x"] {
        assert!(
            parse(args(&format!("--iwad a.wad --skill {bad}"))).is_err(),
            "{bad}"
        );
    }
}

/// The help names skills 0 to 3, says nightmare is not built, no longer lists the easy skills or
/// E1M7 on skill 3 as refused, and names the new possible stop (a monster shoved through a
/// one-sided wall refuses the tic).
#[test]
fn the_help_lists_skills_0_to_3_and_the_escape_stop() {
    for want in [
        "0: I'm Too Young To Die; 1: Hey, Not Too Rough;",
        "2 or hmp: Hurt Me Plenty (default); 3 or uv: Ultra-Violence.",
        // 2026-11-27: wire 29 admits nightmare, so "Nightmare (4) is not built yet", "skills 0 to
        // 3, and E1M7 on skill 3 plays." and "Not built yet: nightmare (skill 4), which is refused
        // at launch." left the help (its account now: pause_key_tests.rs).
        "monster or a corpse is shoved through a one-sided wall",
        "the session refuses that tic",
        "TIC REFUSED screen naming the rule",
    ] {
        assert!(HELP.contains(want), "{want}");
    }
    for gone in [
        "The easy skills (0 and 1) are not built",
        "Not built yet: the easy skills",
        "E1M7 on skill 3, where the session stops",
    ] {
        assert!(!HELP.contains(gone), "{gone}");
    }
}
