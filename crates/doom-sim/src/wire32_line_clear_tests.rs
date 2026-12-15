//! Wire 32: Rust-only tests of how a W1 line a nested move cleared inside a
//! turn reads for the rest of that turn under the Episode 2 monster policy.
//! `P_CrossSpecialLine` writes `line->special = 0` at once (p_spec.c:579-583),
//! so a later check of the same tic leaves the line out of `spechit`
//! (p_map.c:239-244): the second half of a split step that recrosses it
//! (p_mobj.c:150-191), a later slam's nested move and a later `P_Move`
//! blocked against it (p_enemy.c:310-311) see no special. The port stages a
//! crossing's clear when the turn ends, so these reads take the crossings'
//! own records into account, and the records of the lines the player's use
//! and shots cleared earlier in the players phase (p_switch.c:211-212,
//! p_spec.c:982-985), which the phase stages when it ends. No genuine engine runs here: a recrossing
//! differs only in the event record (the tagged sector is busy, p_plats.c:
//! 168), which the genuine digest leaves out.
use super::*;
use crate::movement::{MotionEvent, mask_nested_clears};

fn crossed(line: u16, before: i16, after: i16) -> Event {
    Event::Mover(MoverEvent::Crossed {
        actor: ActorId::from_parts(1, 1),
        line,
        side: 0,
        before,
        after,
    })
}

fn hit(lines: &[u16]) -> SpecHit {
    let mut h = SpecHit::default();
    for (slot, &line) in h.lines.iter_mut().zip(lines) {
        *slot = line;
    }
    h.len = lines.len() as u8;
    h
}

/// A crossing that took a line from nonzero to 0 clears it; one that kept its
/// special (a WR line, a teleport) or found it 0 does not.
#[test]
fn a_crossing_recorded_with_after_zero_clears_its_line() {
    let events = [
        crossed(4, 10, 0),
        crossed(5, 97, 97),
        crossed(6, 0, 0),
        Event::Mover(MoverEvent::SpechitBlocked {
            actor: ActorId::from_parts(1, 1),
            count: 1,
        }),
        crossed(7, 10, 0),
    ];
    assert_eq!(cleared_by(&events).collect::<Vec<_>>(), [4, 7]);
}

/// `spechit` without the cleared lines keeps the others in their order, and
/// is empty when every entry was cleared.
#[test]
fn spechit_without_the_cleared_lines_keeps_the_rest_in_order() {
    let h = hit(&[3, 9, 4, 12]);
    assert_eq!(h.without(&[9, 12]).lines(), [3, 4]);
    assert_eq!(h.without(&[]), h);
    assert!(h.without(&[3, 4, 9, 12]).is_empty());
}

/// After a slam, the lines its nested moves cleared join the motion's
/// cleared list once each; a crossing recorded by the motion itself (not
/// nested) is left to the motion's own bookkeeping.
#[test]
fn a_slams_nested_clears_join_the_motions_cleared_lines() {
    let events = [
        MotionEvent::Outer(crossed(4, 10, 0)),
        MotionEvent::Outer(crossed(5, 88, 88)),
        MotionEvent::Outer(crossed(4, 10, 0)),
        MotionEvent::SpecialCross,
    ];
    let mut cleared = vec![2];
    mask_nested_clears(&events, &mut cleared);
    assert_eq!(cleared, [2, 4]);
}

/// A slam's nested host is seeded with the motion's clearing records only,
/// in their order, and the count it returns is what the caller takes out.
#[test]
fn a_slams_host_is_seeded_with_the_motions_clearing_records() {
    let events = [
        MotionEvent::Outer(crossed(4, 10, 0)),
        MotionEvent::SpecialCross,
        MotionEvent::Outer(crossed(5, 88, 88)),
        MotionEvent::Outer(crossed(9, 10, 0)),
    ];
    let mut out = Vec::new();
    assert_eq!(seed_clears(&events, &mut out), 2);
    assert_eq!(out, [crossed(4, 10, 0), crossed(9, 10, 0)]);
    assert_eq!(cleared_by(&out).collect::<Vec<_>>(), [4, 9]);
    assert_eq!(seed_clears(&[], &mut out), 0);
}

fn used(line: u16, before: i16, after: i16) -> Event {
    Event::Mover(MoverEvent::SpecialUse {
        user: ActorId::from_parts(1, 1),
        line,
        side: 0,
        before,
        result: true,
        after,
    })
}

fn floor_call(line: u16) -> Event {
    Event::Mover(MoverEvent::Call {
        function: crate::planes::MoverFunction::DoFloor,
        line,
        argument: 3,
        result: 1,
        created: 1,
    })
}

/// The specials of a view in which lines 6 and 9 hold the gun line's 24, line
/// 7 a switch's 18 and every other line its own number.
fn view(line: u16) -> i16 {
    match line {
        6 | 9 => 24,
        7 => 18,
        l => l as i16,
    }
}

/// A use recorded with its special at exit 0 clears its line
/// (p_switch.c:211-212, p_doors.c:477-482); one that kept it (a DR, a switch
/// whose call failed) or found it 0 does not. A floor call clears its line
/// only while the view reads the gun line's 24 there (p_spec.c:982-985); a
/// switch's floor call names an 18. A crossing is not the player's.
#[test]
fn a_cleared_use_and_a_gun_shot_are_the_players_clears() {
    let events = [
        used(3, 18, 0),
        used(4, 1, 1),
        used(5, 0, 0),
        floor_call(6),
        floor_call(7),
        crossed(8, 10, 0),
        used(11, 18, 18),
    ];
    assert_eq!(cleared_by_player(&events, view).collect::<Vec<_>>(), [3, 6]);
    assert_eq!(cleared_by_player(&[], view).count(), 0);
}

/// The lines a later check of the tic leaves out: the crossings' clears, then
/// the player's, each only while the view still shows a special there (a
/// clear already staged reads 0 and is left to the view).
#[test]
fn the_lines_left_out_are_every_clear_the_view_still_shows() {
    let events = [
        used(3, 18, 0),
        crossed(8, 10, 0),
        floor_call(6),
        floor_call(9),
        used(4, 1, 1),
    ];
    assert_eq!(cleared_in_view(&events, view), [8, 3, 6, 9]);
    let staged = |line| {
        if line == 3 || line == 9 {
            0
        } else {
            view(line)
        }
    };
    assert_eq!(cleared_in_view(&events, staged), [8, 6]);
    assert!(cleared_in_view(&[used(4, 1, 1), floor_call(7)], view).is_empty());
}

/// Under the planted `gun24` fault a shot leaves the gun line at 24
/// (`gun_spent`), so the later reads do not treat it as cleared either.
#[test]
fn the_gun24_fault_keeps_the_gun_line_for_the_later_reads() {
    let events = [floor_call(6), used(3, 18, 0)];
    let kept = crate::lines::with_fault(crate::lines::Fault::Gun24, || {
        cleared_by_player(&events, view).collect::<Vec<_>>()
    });
    assert_eq!(kept, [3]);
    assert_eq!(cleared_by_player(&events, view).collect::<Vec<_>>(), [6, 3]);
}

/// `P_Move`'s `spechit` over nine special openings (eight lines, the first
/// met twice): under the Episode 2 monster policy a line a crossing or the
/// player's use cleared earlier in the tic, which the view still shows, reads
/// 0 (p_map.c:239-244), so eight entries remain and there is no ninth; with
/// nothing cleared, or under any older policy, the ninth entry is the
/// `SpecialCross` overflow.
#[test]
fn a_move_over_nine_special_openings_with_one_cleared_has_no_ninth_entry() {
    use crate::multisector::{Opening, OpeningVisit};
    use crate::pursuit::move_spechit;
    let (mut s, _, player) = crate::planes::tests::setup(17, [200, 64]);
    let actor = *s.actor(player).unwrap();
    let mut attempt = crate::multisector::check_move(
        (&s.world, s.sector_view()),
        player,
        &actor,
        actor.position(),
        &s.spatial,
        &|id| s.actor(id).copied(),
        true,
    );
    let opening = Opening {
        top: Fixed::ZERO,
        bottom: Fixed::ZERO,
        range: Fixed::ZERO,
        low_floor: Fixed::ZERO,
    };
    let specials = s.line_specials.clone();
    let lines: Vec<u16> = (0..specials.len() as u16)
        .filter(|l| specials[usize::from(*l)] != 0)
        .collect();
    assert_eq!(lines.len(), 8);
    attempt.openings = lines
        .iter()
        .chain(&lines[..1])
        .map(|&line| OpeningVisit { line, opening })
        .collect();
    let cleared = lines[1];
    let special = specials[usize::from(cleared)];
    let rest: Vec<u16> = lines
        .iter()
        .chain(&lines[..1])
        .copied()
        .filter(|&l| l != cleared)
        .collect();
    let writes = crate::staging::StagedWrites::default();

    s.world.episode = Some(2);
    let view = writes.view(&s.sectors, &specials);
    for events in [[crossed(cleared, special, 0)], [used(cleared, special, 0)]] {
        let hit = move_spechit(&s.world, view, &attempt, &events).unwrap();
        assert_eq!(hit.lines(), rest.as_slice());
    }
    assert_eq!(
        move_spechit(&s.world, view, &attempt, &[]),
        Err(SpecialCrossOverflow)
    );

    s.world.episode = None;
    let view = writes.view(&s.sectors, &specials);
    assert_eq!(
        move_spechit(&s.world, view, &attempt, &[crossed(cleared, special, 0)]),
        Err(SpecialCrossOverflow)
    );
}
