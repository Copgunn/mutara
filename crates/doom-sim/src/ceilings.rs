//! Wire 30 (M7a investigation §4.1, §4.4; rulings K6 and D1): the crushers 73
//! and 77 (`EV_DoCeiling`, `T_MoveCeiling`, the 30 `activeceilings` slots), the
//! stop line 74 (`EV_CeilingCrushStop`) and its restart
//! (`P_ActivateInStasisCeiling`), and the plat stop line 89 (`EV_StopPlat`) with
//! the plats' stasis.
//!
//! A ceiling is a [`SectorThinker::Ceiling`] in the shared order; its
//! `activeceilings` index is `active_slot` (255 when `P_AddActiveCeiling` found
//! no free slot and dropped it, p_ceilng.c:251-263, Q-p_ceilng-251: it still
//! moves, and no stop line finds it). A ceiling's thinker function is NULL
//! exactly when its direction is 0 (p_ceilng.c:205-237, 291-306, 323-333), so
//! stasis is not stored; `crush` is true for both types (p_ceilng.c:213, 222).
//! Neither type is ever removed (p_ceilng.c:82-143).
use crate::{
    Actor, SectorThinker, SectorThinkerId, SimError, ThinkerStore,
    lines::{Fault, planted},
    movers::{MoverAccess, PlatStatus, Starter},
    planes::{MoveResult, MoverFunction, Plane, PlaneHost, height_sum},
};
use doom_types::Fixed;

/// `ceiling_e` (p_spec.h:480-488) of the admitted crushers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CeilingKind {
    /// `crushAndRaise` (3): WR 73; speed 1, 1/8 after a crushed step.
    CrushAndRaise = 3,
    /// `fastCrushAndRaise` (4): WR 77; speed 2.
    FastCrushAndRaise = 4,
}

/// `ceiling_t` (p_spec.h:493-510).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ceiling {
    /// Sector index.
    pub sector: u16,
    /// `type`.
    pub kind: CeilingKind,
    /// `bottomheight` (16.16): the floor plus 8 at activation.
    pub bottomheight: Fixed,
    /// `topheight` (16.16): the ceiling at activation.
    pub topheight: Fixed,
    /// `speed` (16.16); a DR use on the sector writes ±1 here through
    /// `vldoor_t.direction` (p_doors.c:416-436, Q-p_doors-416).
    pub speed: Fixed,
    /// −1 down, 0 in stasis, 1 up.
    pub direction: i32,
    /// `tag`: the sector's (p_ceilng.c:240).
    pub tag: i16,
    /// `olddirection`: written by `EV_CeilingCrushStop` only; 0 before (the
    /// zero fill, decision N6).
    pub olddirection: i32,
    /// The `activeceilings` index, or 255 (`NO_SLOT`: no free slot, Q-p_ceilng-251).
    pub active_slot: u8,
}

/// p_spec.h `CEILSPEED` (`FRACUNIT`).
const CEILSPEED: i32 = 65536;
/// p_spec.h `MAXCEILINGS`: the `activeceilings` slots.
pub(crate) const MAX_CEILINGS: usize = 30;
/// The DSIM46 `active_slot` of a ceiling that holds none (Q-p_ceilng-251).
pub(crate) const NO_SLOT: u8 = 255;
// `table` serves `activeplats` (p_spec.h `MAXPLATS`) too.
const _: () = assert!(MAX_CEILINGS == crate::mover_rules::MAX_PLATS);

impl Ceiling {
    /// `crush`: true for both admitted types (p_ceilng.c:213, 222).
    pub(crate) const fn crush(self) -> bool {
        true
    }
}

/// `activeceilings` (`ceiling`) or `activeplats` (`!ceiling`) by index: the live
/// thinkers of that family, each at its `active_slot`.
fn table(store: &ThinkerStore<Actor>, ceiling: bool) -> [Option<SectorThinkerId>; MAX_CEILINGS] {
    let mut table = [None; MAX_CEILINGS];
    for (slot, s) in store.sector_slots.iter().enumerate() {
        let index = match s.entry.as_ref().filter(|e| !e.pending).map(|e| e.value) {
            Some(SectorThinker::Ceiling(c)) if ceiling => c.active_slot,
            Some(SectorThinker::Plat(p)) if !ceiling => p.active_slot,
            _ => continue,
        };
        if let Some(t) = table.get_mut(usize::from(index)) {
            *t = Some(SectorThinkerId::from_parts(slot as u32, s.generation));
        }
    }
    table
}

impl<M: MoverAccess + ?Sized> Starter<'_, M> {
    /// The line's tag, refusing outside wire 30 (defence in depth: only its load
    /// rules admit these lines).
    pub(crate) fn wire30_tag(&self, line: u16) -> Result<i16, SimError> {
        if !self.world.episode2_lines {
            return Err(crate::PursuitError::Specials.into());
        }
        Ok(self
            .world
            .map()
            .linedefs()
            .get(usize::from(line))
            .ok_or(crate::GeometryError::InvalidReference)?
            .tag)
    }
    /// Applies `f` to every ceiling (`ceiling`) or plat in its `active*` table,
    /// in index order (the loops of p_ceilng.c:295-305, 320-331 and
    /// p_plats.c:262-270, 277-285).
    fn each_active(&mut self, ceiling: bool, mut f: impl FnMut(&mut SectorThinker)) {
        for id in table(self.store.mover_store(), ceiling)
            .into_iter()
            .flatten()
        {
            if let Some(t) = self.store.mover_mut(id) {
                f(t);
            }
        }
    }

    /// p_ceilng.c `EV_DoCeiling` (171-245) for `crushAndRaise` (WR 73) and
    /// `fastCrushAndRaise` (WR 77): first `P_ActivateInStasisCeiling`
    /// (291-306: every tagged ceiling in stasis takes its `olddirection` again),
    /// then for every tagged sector without a live mover a ceiling with `crush`,
    /// top at its ceiling, bottom 8 above its floor, going down at speed 1 (2),
    /// registered in the first free `activeceilings` slot or dropped from it
    /// (251-263). No sound. Returns whether a ceiling was created.
    pub(crate) fn do_ceiling(&mut self, line: u16, kind: CeilingKind) -> Result<bool, SimError> {
        let tag = self.wire30_tag(line)?;
        // The planted `stop74` fault drops the fast type from the restart list.
        if !(kind == CeilingKind::FastCrushAndRaise && planted(Fault::Stop74)) {
            self.each_active(true, |t| {
                if let SectorThinker::Ceiling(c) = t {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                    }
                }
            });
        }
        let targets: Vec<u16> = self.tagged(line)?.collect();
        let mut created = Vec::new();
        for sector in targets {
            if self.busy(sector) {
                continue;
            }
            let own = self.surrounding().own(sector)?;
            let active_slot = table(self.store.mover_store(), true)
                .iter()
                .position(Option::is_none)
                .map_or(NO_SLOT, |i| i as u8);
            let ceiling = SectorThinker::Ceiling(Ceiling {
                sector,
                kind,
                bottomheight: height_sum(self.world, own.floor, Fixed::from_map_units(8))?,
                topheight: own.ceiling,
                speed: Fixed::from_bits(match kind {
                    CeilingKind::CrushAndRaise => CEILSPEED,
                    CeilingKind::FastCrushAndRaise => CEILSPEED * 2,
                }),
                direction: -1,
                tag: self.world.map().sectors()[usize::from(sector)].tag,
                olddirection: 0,
                active_slot,
            });
            created.push((self.spawn(ceiling)?, ceiling));
        }
        let result = i32::from(!created.is_empty());
        self.finish(
            MoverFunction::DoCeiling,
            line,
            kind as i32,
            result,
            &created,
        );
        Ok(result != 0)
    }

    /// p_ceilng.c `EV_CeilingCrushStop` (314-335), WR 74: every ceiling in
    /// `activeceilings` with the line's tag and a nonzero direction keeps it in
    /// `olddirection` and goes into stasis (direction 0, thinker kept, sector
    /// busy). Returns whether one stopped.
    pub(crate) fn ceiling_crush_stop(&mut self, line: u16) -> Result<bool, SimError> {
        let tag = self.wire30_tag(line)?;
        let mut stopped = false;
        self.each_active(true, |t| {
            if let SectorThinker::Ceiling(c) = t {
                if c.tag == tag && c.direction != 0 {
                    c.olddirection = c.direction;
                    c.direction = 0;
                    stopped = true;
                }
            }
        });
        Ok(stopped)
    }

    /// p_plats.c `EV_StopPlat` (273-286), WR 89: every plat in `activeplats`
    /// with the line's tag that is not in stasis, whatever its type
    /// (Q-p_plats-284), keeps its status in `oldstatus` and goes into stasis
    /// (thinker kept, sector busy). The planted `stopany` fault stops perpetual
    /// plats only.
    pub(crate) fn stop_plat(&mut self, line: u16) -> Result<(), SimError> {
        let tag = self.wire30_tag(line)?;
        let any = !planted(Fault::Stopany);
        self.each_active(false, |t| {
            if let SectorThinker::Plat(p) = t {
                if p.status != PlatStatus::InStasis
                    && p.tag == tag
                    && (any || p.kind == crate::PlatType::PerpetualRaise)
                {
                    p.oldstatus = p.status;
                    p.status = PlatStatus::InStasis;
                }
            }
        });
        Ok(())
    }

    /// p_plats.c `P_ActivateInStasis(tag)` (258-271), which only `EV_DoPlat
    /// (perpetualRaise)` (87) calls: every plat in `activeplats` with `tag` in
    /// stasis takes its `oldstatus` again.
    pub(crate) fn activate_in_stasis_plats(&mut self, tag: i16) {
        self.each_active(false, |t| {
            if let SectorThinker::Plat(p) = t {
                if p.tag == tag && p.status == PlatStatus::InStasis {
                    p.status = p.oldstatus;
                }
            }
        });
    }
}

/// p_ceilng.c `T_MoveCeiling` (52-164) for a running ceiling (one in stasis has
/// a NULL function and is never called): up to `topheight` without crushing,
/// then down again; down to `bottomheight` with `crush`, then up again, a slow
/// crusher back at full speed. A crushed step keeps the plane where it went
/// (p_floor.c:156-159) and slows `crushAndRaise` to 1/8 (Q-p_ceilng-154).
/// `sfx_stnmov` every eighth tic either way.
pub(crate) fn think(
    host: &mut PlaneHost<'_, '_>,
    mut c: Ceiling,
    leveltime: u64,
) -> Result<Ceiling, SimError> {
    // The planted `upabs` fault moves up at the speed's magnitude.
    #[cfg(test)]
    let up = if planted(Fault::Upabs) {
        Fixed::from_bits(c.speed.bits().wrapping_abs())
    } else {
        c.speed
    };
    #[cfg(not(test))]
    let up = c.speed;
    let result = match c.direction {
        1 => host.move_plane(c.sector, up, c.topheight, Plane::Ceiling, 1)?,
        // `crush` is true for both types.
        -1 => host.move_plane_crushing(
            c.sector,
            c.speed,
            c.bottomheight,
            Plane::Ceiling,
            -1,
            leveltime,
        )?,
        _ => return Ok(c),
    };
    if leveltime & 7 == 0 {
        crate::movers::sector_sound(host, c.sector, "sfx_stnmov");
    }
    // The planted `fast77` fault slows the fast type too; `slow73` neither.
    let slows =
        (c.kind == CeilingKind::CrushAndRaise || planted(Fault::Fast77)) && !planted(Fault::Slow73);
    match (c.direction, result) {
        (1, MoveResult::PastDest) => c.direction = -1,
        (_, MoveResult::PastDest) => {
            if c.kind == CeilingKind::CrushAndRaise {
                c.speed = Fixed::from_bits(CEILSPEED);
            }
            c.direction = 1;
        }
        (-1, MoveResult::Crushed) if slows => c.speed = Fixed::from_bits(CEILSPEED / 8),
        _ => {}
    }
    Ok(c)
}

#[cfg(test)]
#[path = "ceilings_tests.rs"]
mod tests;
