//! Line triggers of the movers policy (M3h8 note §2.2, §6): the `spechit` window of
//! every `P_CheckPosition`, the reverse crossing loop of `P_TryMove` and
//! `P_CrossSpecialLine` for the admitted line specials.
//!
//! `spechit` is not a separate array: it is the subsequence of a position check's
//! `openings` (the two-sided lines that did not block, in visit order) whose runtime
//! special is nonzero, exactly the lines `PIT_CheckLine` appends. A ninth entry is
//! the source's write past `spechit[8]` (undefined), refused as
//! [`MapScaleError::SpecialCross`]; rule 6 makes it unreachable on admitted maps.
//! A view without line specials (every policy before movers) collects nothing.
use crate::{
    ActorId, Event, MapScaleError, MoverEvent, SimError, StaticWorld,
    mover_rules::{
        LINE_DOOR_BLAZE, LINE_FLOOR_LOWEST, LINE_FLOOR_TURBO, LINE_LIFT, LINE_WALK_EXIT,
        LINE_WALK_SECRET_EXIT, MAX_SPECIAL_CROSS,
    },
    movers::{DoorKind, FloorKind, MoverAccess, PlatType, Starter},
    multisector::SectorMoveAttempt,
    staging::Sectors,
};
use doom_types::Fixed;

/// The `spechit` entries of one `P_CheckPosition` (at most `MAXSPECIALCROSS`), in
/// append order.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct SpecHit {
    lines: [u16; MAX_SPECIAL_CROSS],
    len: u8,
}
impl SpecHit {
    /// `numspechit`.
    pub(crate) const fn len(&self) -> usize {
        self.len as usize
    }
    /// Whether `numspechit` is 0.
    pub(crate) const fn is_empty(&self) -> bool {
        self.len == 0
    }
    /// The entries in append order.
    pub(crate) fn lines(&self) -> &[u16] {
        &self.lines[..self.len()]
    }
    /// The entries without those in `cleared`, in their order: the `spechit`
    /// of the same check with those lines read as 0.
    pub(crate) fn without(&self, cleared: &[u16]) -> SpecHit {
        let mut out = SpecHit::default();
        for &line in self.lines().iter().filter(|l| !cleared.contains(l)) {
            out.lines[out.len()] = line;
            out.len += 1;
        }
        out
    }
}

/// The lines `events` record as cleared: a crossing whose special went from
/// nonzero to 0 (`P_CrossSpecialLine` writes `line->special = 0` at once,
/// p_spec.c:579-583 and its other W1 cases). A W1 line is never set again, so
/// each reads 0 in the original from then on, while a staged view taken before
/// the crossing still shows it until the clears are staged.
pub(crate) fn cleared_by(events: &[Event]) -> impl Iterator<Item = u16> + '_ {
    events
        .iter()
        .filter(|e| clears_line(e))
        .filter_map(|event| match event {
            Event::Mover(MoverEvent::Crossed { line, .. }) => Some(*line),
            _ => None,
        })
}

/// The lines `events` record as cleared by the player, which the players phase
/// stages when it ends: a use that cleared its line, recorded with its special
/// at exit 0 (`P_ChangeSwitchTexture(line, 0)` writes `line->special = 0` at
/// once, p_switch.c:211-212; so does `EV_VerticalDoor` for 31-34,
/// p_doors.c:477-482), and a shot at a gun line, which clears it whatever the
/// call returns (p_spec.c:982-985), recorded by its `EV_DoFloor` call naming a
/// line `special` still reads as 24 (no crossing or use has a case for 24).
/// Under the planted `gun24` fault the line keeps its 24, as its staging does.
pub(crate) fn cleared_by_player<'a>(
    events: &'a [Event],
    special: impl Fn(u16) -> i16 + 'a,
) -> impl Iterator<Item = u16> + 'a {
    events.iter().filter_map(move |event| match *event {
        Event::Mover(MoverEvent::SpecialUse {
            line,
            before,
            after: 0,
            ..
        }) if before != 0 => Some(line),
        Event::Mover(MoverEvent::Call {
            function: crate::planes::MoverFunction::DoFloor,
            line,
            ..
        }) if special(line) == crate::episode2_movers::LINE_GUN
            && !crate::lines::planted(crate::lines::Fault::Gun24) =>
        {
            Some(line)
        }
        _ => None,
    })
}

/// The lines `events` record as cleared ([`cleared_by`], [`cleared_by_player`])
/// that the view `special` still shows with a special, once per record: the
/// lines a later check of the tic leaves out of `spechit` (p_map.c:239-244).
pub(crate) fn cleared_in_view(events: &[Event], special: impl Fn(u16) -> i16 + Copy) -> Vec<u16> {
    cleared_by(events)
        .chain(cleared_by_player(events, special))
        .filter(|&line| special(line) != 0)
        .collect()
}

/// Whether `event` records a crossing that cleared its line.
fn clears_line(event: &Event) -> bool {
    matches!(
        event,
        Event::Mover(MoverEvent::Crossed { before, after: 0, .. }) if *before != 0
    )
}

/// Appends to `out` the records of `events` (a motion's) that cleared a line:
/// the crossings' own and those of earlier nested moves. Returns how many it
/// appended, which the caller takes out again.
#[cold]
#[inline(never)]
pub(crate) fn seed_clears(events: &[crate::movement::MotionEvent], out: &mut Vec<Event>) -> usize {
    let before = out.len();
    out.extend(events.iter().filter_map(|event| match event {
        crate::movement::MotionEvent::Outer(e) if clears_line(e) => Some(e.clone()),
        _ => None,
    }));
    out.len() - before
}

/// The ninth `spechit` write of one position check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct SpecialCrossOverflow;
impl From<SpecialCrossOverflow> for SimError {
    fn from(_: SpecialCrossOverflow) -> Self {
        MapScaleError::SpecialCross.into()
    }
}

/// `spechit` of `attempt`: its openings whose runtime special (read through
/// `sectors`, with the lines in `cleared` read as 0) is nonzero. Empty for a view
/// without line specials.
pub(crate) fn spechit(
    sectors: Sectors<'_>,
    attempt: &SectorMoveAttempt,
    cleared: &[u16],
) -> Result<SpecHit, SpecialCrossOverflow> {
    let mut hit = SpecHit::default();
    if !sectors.has_line_specials() {
        return Ok(hit);
    }
    for visit in &attempt.openings {
        let special = special(sectors, visit.line, cleared);
        // The planted `spechit1` fault keeps a negative special out (p_map.c:240).
        if special == 0 || (special < 0 && crate::lines::planted(crate::lines::Fault::Spechit1)) {
            continue;
        }
        let len = hit.len();
        let Some(slot) = hit.lines.get_mut(len) else {
            crate::level_stats::observe_spechit(len + 1);
            return Err(SpecialCrossOverflow);
        };
        *slot = visit.line;
        hit.len += 1;
    }
    crate::level_stats::observe_spechit(hit.len());
    Ok(hit)
}
/// The runtime special of `line`, 0 if it is in `cleared`.
pub(crate) fn special(sectors: Sectors<'_>, line: u16, cleared: &[u16]) -> i16 {
    if cleared.contains(&line) {
        0
    } else {
        sectors.line_special(line)
    }
}

/// One crossing found by the reverse loop of `P_TryMove` (p_map.c:502–512).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Crossing {
    /// The line.
    pub line: u16,
    /// `oldside`: `P_PointOnLineSide` of the position before the move.
    pub side: u8,
    /// The line's runtime special when the loop reached it (nonzero).
    pub special: i16,
}
/// The crossing loop of a successful `P_TryMove` from `old` to `new`: every
/// `spechit` entry in reverse whose side differs between the two centers and whose
/// special is still nonzero, in call order. `cleared` holds lines cleared by earlier
/// crossings of the same motion that are not yet staged.
pub(crate) fn crossings<'a>(
    world: &'a StaticWorld,
    sectors: Sectors<'a>,
    hit: &'a SpecHit,
    old: [Fixed; 2],
    new: [Fixed; 2],
    cleared: &'a [u16],
) -> impl Iterator<Item = Crossing> + 'a {
    hit.lines().iter().rev().filter_map(move |&line| {
        let geometry = &world.lines[usize::from(line)];
        let side = geometry.point_side(old);
        let special = special(sectors, line, cleared);
        (geometry.point_side(new) != side && special != 0).then_some(Crossing {
            line,
            side,
            special,
        })
    })
}

/// Who crosses a line, as `P_CrossSpecialLine` distinguishes it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Crosser {
    /// `thing->player`.
    Player,
    /// Any other non-missile thing (monsters, corpses). The admitted missile
    /// (`MT_TROOPSHOT`) returns before the switch: its crossings are recorded by
    /// `projectiles::try_move` with the special unchanged.
    Monster,
}
/// Whether `P_CrossSpecialLine` clears `special` for `crosser` (the admitted W1
/// lines crossed by a player; cleared even when their `EV_*` started nothing):
/// 36, 38 and 109, under the Episode 1 policy 2, 5, 8, 16, 22 and 35, and under
/// wire 30 3 and 56 (p_spec.c:549-553, 694-698), and 10 for any crosser
/// (579-583: it is in the non-player list, 528, unless the planted `plat10`
/// fault drops it).
pub(crate) fn clears(crosser: Crosser, special: i16) -> bool {
    // `platkeep`: the plat line 10 keeps its special (p_spec.c:582).
    #[cfg(test)]
    if special == 10 && crate::floating::planted(crate::floating::Fault::Platkeep) {
        return false;
    }
    (crosser == Crosser::Player
        && matches!(
            special,
            LINE_FLOOR_TURBO
                | LINE_FLOOR_LOWEST
                | LINE_DOOR_BLAZE
                | 2
                | 3
                | 5
                | 8
                | 10
                | 16
                | 22
                | 35
                | 56
        ))
        || (special == 10 && !crate::lines::planted(crate::lines::Fault::Plat10))
}

/// p_spec.c `P_CrossSpecialLine` (492–950) for the admitted line specials and a
/// non-missile crosser: a monster acts only on 88 (`EV_DoPlat`); a player's switch has
/// 36 (`turboLower`), 38 (`lowerFloorToLowest`) and 109 (`blazeOpen`), each cleared
/// after its `EV_*`, and 88, kept; 1, 63, 11 and 48 have no case. Under the Episode
/// 1 policy the player's switch also has the W1 lines 2 (`open`), 5
/// (`raiseFloor`), 8 (`EV_BuildStairs`), 16 (`close30ThenOpen`), 22
/// (`raiseToNearestAndChange`) and 35 (`EV_LightTurnOn(35)`), each cleared after
/// its call, and the WR lines 76 (`close30ThenOpen`), 82 (`lowerFloorToLowest`),
/// 86 (`open`), 90 (`normal`), 91 (`raiseFloor`) and 98 (`turboLower`), kept.
/// Records the crossing (DSIM35 sub-tag 3) after the line action's records and
/// returns the special after the call, which the caller stages when it changed.
pub(crate) fn cross<M: MoverAccess + ?Sized>(
    starter: &mut Starter<'_, M>,
    actor: ActorId,
    crosser: Crosser,
    crossing: Crossing,
) -> Result<i16, SimError> {
    let Crossing {
        line,
        side,
        special,
    } = crossing;
    // Special 97 is `crate::teleport::cross`'s alone (wire 24): it needs the actor
    // store, the damage service and the RNG, which a starter does not hold.
    // Special 87 is `crate::episode2_movers::cross`'s alone (wire 30): its plats
    // draw `P_Random`.
    if special == crate::teleport::LINE_TELEPORT
        || (special == crate::episode2_movers::LINE_PERPETUAL && crosser == Crosser::Player)
    {
        return Err(crate::PursuitError::Specials.into());
    }
    if matches!(
        special,
        2 | 5 | 8 | 16 | 22 | 35 | 76 | 82 | 86 | 90 | 91 | 98
    ) && starter.world.episode1.is_none()
    {
        // Defence in depth: rule 1 admits these lines only under wire 23.
        return Err(crate::PursuitError::Specials.into());
    }
    match (crosser, special) {
        (_, LINE_LIFT) => {
            starter.do_plat(line, PlatType::DownWaitUpStay)?;
        }
        // Wire 30: W1 10 for any non-missile crosser (p_spec.c:528, 579-583); the
        // planted `plat10` fault leaves a monster's crossing without a case.
        (_, 10) => {
            starter.wire30_tag(line)?;
            if crosser == Crosser::Player || !crate::lines::planted(crate::lines::Fault::Plat10) {
                starter.do_plat(line, PlatType::DownWaitUpStay)?;
            }
        }
        (Crosser::Monster, _) => {}
        (Crosser::Player, LINE_FLOOR_TURBO | 98) => {
            starter.do_floor(line, FloorKind::TurboLower)?;
        }
        (Crosser::Player, LINE_FLOOR_LOWEST | 82) => {
            starter.do_floor(line, FloorKind::LowerFloorToLowest)?;
        }
        (Crosser::Player, LINE_DOOR_BLAZE) => {
            starter.do_door(line, DoorKind::BlazeOpen)?;
        }
        (Crosser::Player, 2 | 86) => {
            starter.do_door(line, DoorKind::Open)?;
        }
        (Crosser::Player, 16 | 76) => {
            starter.do_door(line, DoorKind::Close30ThenOpen)?;
        }
        (Crosser::Player, 90) => {
            starter.do_door(line, DoorKind::Normal)?;
        }
        (Crosser::Player, 5 | 91) => {
            starter.do_floor(line, FloorKind::RaiseFloor)?;
        }
        (Crosser::Player, 8) => {
            starter.build_stairs(line)?;
        }
        (Crosser::Player, 22) => {
            starter.do_plat(line, PlatType::RaiseToNearestAndChange)?;
        }
        (Crosser::Player, 35) => {
            starter.light_turn_on(line, 35)?;
        }
        // Wire 30 (each starter refuses outside it): the crushers (p_spec.c:792-795,
        // 812-815), the crushing floor (694-698), the stop lines (797-800, 862-865).
        (Crosser::Player, 73) => {
            starter.do_ceiling(line, crate::CeilingKind::CrushAndRaise)?;
        }
        (Crosser::Player, 77) => {
            starter.do_ceiling(line, crate::CeilingKind::FastCrushAndRaise)?;
        }
        (Crosser::Player, 74) => {
            starter.ceiling_crush_stop(line)?;
        }
        (Crosser::Player, 56) => {
            starter.do_floor(line, FloorKind::RaiseFloorCrush)?;
        }
        (Crosser::Player, 89) => {
            starter.stop_plat(line)?;
        }
        // Wire 30: the close doors W1 3 and WR 75 (p_spec.c:549-553, 802-805).
        (Crosser::Player, 3 | 75) => {
            starter.do_close_door(line)?;
        }
        // Wire 26 (only its load rules admit these lines): the walk exits, for any
        // thing whose `player` is set, alive or dead (p_spec.c:502-503 tests
        // `thing->player` only), on either side (no side test), never cleared
        // (p_spec.c:677-680, 760-763): `G_ExitLevel` / `G_SecretExitLevel`
        // (g_game.c:1002-1018; a non-commercial game always takes the secret exit).
        (Crosser::Player, s @ (LINE_WALK_EXIT | LINE_WALK_SECRET_EXIT)) => {
            starter.events.push(Event::Mover(MoverEvent::Exit {
                secret: s == LINE_WALK_SECRET_EXIT,
            }));
        }
        (Crosser::Player, _) => {}
    }
    let after = if clears(crosser, special) { 0 } else { special };
    starter.events.push(Event::Mover(MoverEvent::Crossed {
        actor,
        line,
        side,
        before: special,
        after,
    }));
    Ok(after)
}

#[cfg(test)]
#[path = "line_triggers_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "wire32_line_clear_tests.rs"]
mod wire32_line_clear_tests;
