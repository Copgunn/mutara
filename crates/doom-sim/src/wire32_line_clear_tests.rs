//! Wire 32: Rust-only tests of how a W1 line a nested move cleared inside a
//! turn reads for the rest of that turn under the Episode 2 monster policy.
//! `P_CrossSpecialLine` writes `line->special = 0` at once (p_spec.c:579-583),
//! so a later check of the same tic leaves the line out of `spechit`
//! (p_map.c:239-244): the second half of a split step that recrosses it
//! (p_mobj.c:150-191), a later slam's nested move and a later `P_Move`
//! blocked against it (p_enemy.c:310-311) see no special. The port stages a
//! crossing's clear when the turn ends, so these reads take the crossings'
//! own records into account. No genuine engine runs here: a recrossing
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
