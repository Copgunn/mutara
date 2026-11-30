//! Wire 30 (M7a investigation §4.3, §4.4; ruling K6): the close door (W1 3, WR
//! 75), the switch doors (S1 29, SR 61) and the plats 10 (W1, also crossed by
//! monsters), 21 (S1), 14 (S1 `raiseAndChange` 32) and 87 (WR
//! `perpetualRaise`). Their thinkers are `movers::vertical_door` and
//! `movers::plat_raise`; 10, 21, 29 and 61 reuse `do_plat` and `do_door`.
use crate::{
    ActorId, Event, MoverEvent, SectorThinker, SimError,
    line_triggers::{Crosser, Crossing},
    lines::{Fault, planted},
    movers::{Door, DoorKind, MoverAccess, Plat, PlatStatus, PlatType, Starter},
    planes::{MoverFunction, height_sum},
};
use doom_types::{DoomRng, Fixed};

/// WR `perpetualRaise` (p_spec.c:852-855).
pub(crate) const LINE_PERPETUAL: i16 = 87;

impl<M: MoverAccess + ?Sized> Starter<'_, M> {
    /// p_doors.c `EV_DoDoor(close)` (264-347), W1 3 and WR 75: every tagged
    /// sector without a live mover gets a door going down at speed 2 whose top
    /// is `P_FindLowestCeilingSurrounding - 4`, with `sfx_dorcls` even when the
    /// door is shut (305-311). Returns whether a door was created.
    pub(crate) fn do_close_door(&mut self, line: u16) -> Result<bool, SimError> {
        self.wire30_tag(line)?;
        let targets: Vec<u16> = self.tagged(line)?.collect();
        let mut created = Vec::new();
        for sector in targets {
            if self.busy(sector) {
                continue;
            }
            let lowest = self.surrounding().lowest_ceiling(sector)?;
            let door = SectorThinker::Door(Door {
                sector,
                kind: DoorKind::Close,
                direction: -1,
                topheight: height_sum(self.world, lowest, Fixed::from_map_units(-4))?,
                topcountdown: 0,
            });
            let id = self.spawn(door)?;
            self.sector_sound_id(sector, crate::lifecycle::source_sound_id("sfx_dorcls"));
            created.push((id, door));
        }
        let result = i32::from(!created.is_empty());
        let close = DoorKind::Close as i32;
        self.finish(MoverFunction::DoDoor, line, close, result, &created);
        Ok(result != 0)
    }

    /// p_plats.c `EV_DoPlat` (138-254) for `perpetualRaise` (WR 87, with `rng`)
    /// and `raiseAndChange` (S1 14, `amount` 32). 87 first runs
    /// `P_ActivateInStasis(line->tag)` (153-158). Then every tagged sector
    /// without a live mover gets a plat: 87 between `P_FindLowestFloorSurrounding`
    /// (at most its floor) and `P_FindHighestFloorSurrounding` (at least its
    /// floor), speed 1, wait 105, first status `P_Random()&1` (one draw per new
    /// plat, in sector order, 233-249), `sfx_pstart`; 14 up 32 at speed 1/2 with
    /// the floor flat of the line's front sector at once and the sector special
    /// kept, `low` never written (197-205), `sfx_stnmov`. Each takes the first
    /// free `activeplats` slot; a 31st plat refuses the tic
    /// ([`crate::MapScaleError::MoverCount`]: `P_AddActivePlat`'s `I_Error`,
    /// 288-299, Q-p_plats-298, ruling K6). Returns whether a plat was created.
    pub(crate) fn do_plat_wire30(
        &mut self,
        line: u16,
        kind: PlatType,
        mut rng: Option<&mut DoomRng>,
    ) -> Result<bool, SimError> {
        let tag = self.wire30_tag(line)?;
        let world = self.world;
        let front = match kind {
            PlatType::PerpetualRaise => {
                self.activate_in_stasis_plats(tag);
                None
            }
            PlatType::RaiseAndChange => {
                let map = world.map();
                let side = map.linedefs()[usize::from(line)].sides[0]
                    .ok_or(crate::GeometryError::InvalidReference)?;
                Some(usize::from(map.sidedefs()[usize::from(side)].sector))
            }
            _ => return Err(crate::PursuitError::Specials.into()),
        };
        let targets: Vec<u16> = self.tagged(line)?.collect();
        let mut created = Vec::new();
        for sector in targets {
            if self.busy(sector) {
                continue;
            }
            let floor = self.surrounding().own(sector)?.floor;
            let active_slot = crate::movers::free_plat_slot(self.store.mover_store());
            let (status, low, high, sound) = match front {
                None => {
                    let low = self.surrounding().lowest_floor(sector)?.min(floor);
                    let high = self.surrounding().highest_floor(sector)?.max(floor);
                    let rng = rng.as_deref_mut().ok_or(crate::MapSpawnError::Context)?;
                    // The planted `perpdraw` fault inverts the draw.
                    let up = (rng.p_random() & 1 == 0) != planted(Fault::Perpdraw);
                    let status = if up { PlatStatus::Up } else { PlatStatus::Down };
                    (status, low, high, "sfx_pstart")
                }
                Some(front) => {
                    // The planted `plat14` fault keeps the sector's own flat.
                    let from = if planted(Fault::Plat14) {
                        usize::from(sector)
                    } else {
                        front
                    };
                    let pic = self.floorpic(from)?;
                    self.specials()?
                        .get_mut(usize::from(sector))
                        .ok_or(crate::GeometryError::InvalidReference)?
                        .floorpic = pic;
                    let high = height_sum(world, floor, Fixed::from_map_units(32))?;
                    (PlatStatus::Up, Fixed::ZERO, high, "sfx_stnmov")
                }
            };
            let plat = SectorThinker::Plat(Plat {
                sector,
                kind,
                status,
                count: 0,
                low,
                high,
                oldstatus: PlatStatus::Up,
                tag,
                active_slot,
            });
            let id = self.spawn(plat)?;
            self.sector_sound_id(sector, crate::lifecycle::source_sound_id(sound));
            if crate::movers::active_plats(self.store.mover_store()) > crate::mover_rules::MAX_PLATS
            {
                return Err(crate::MapScaleError::MoverCount.into());
            }
            created.push((id, plat));
        }
        let result = i32::from(!created.is_empty());
        self.finish(MoverFunction::DoPlat, line, kind as i32, result, &created);
        Ok(result != 0)
    }

    /// The wire-30 switches of `P_UseSpecialLine` (p_switch.c:365-405, 538-542),
    /// a player's front-side use: 14 (`EV_DoPlat(raiseAndChange, 32)`), 21
    /// (`EV_DoPlat(downWaitUpStay)`) and 29 (`EV_DoDoor(normal)`) and 102 (`EV_DoFloor(lowerFloor)`), S1, and 61
    /// (`EV_DoDoor(open)`), SR. Returns whether the switch changes: only if the
    /// call started a mover (the planted `sw29` fault: 29 whatever it returned).
    pub(crate) fn use_switch_wire30(&mut self, line: u16, special: i16) -> Result<bool, SimError> {
        self.wire30_tag(line)?;
        Ok(match special {
            14 => self.do_plat_wire30(line, PlatType::RaiseAndChange, None)?,
            21 => self.do_plat(line, PlatType::DownWaitUpStay)?,
            29 => self.do_door(line, DoorKind::Normal)? || planted(Fault::Sw29),
            61 => self.do_door(line, DoorKind::Open)?,
            // Step 6: S1 102 `lowerFloor` (p_switch.c:449-453).
            102 => self.do_floor_wire30(line, crate::FloorKind::LowerFloor)?,
            _ => return Err(crate::PursuitError::Specials.into()),
        })
    }
}

/// `P_CrossSpecialLine` for a crossing inside a move, with the tic's `rng`: a
/// player's crossing of the WR 87 line runs `EV_DoPlat(perpetualRaise)`
/// (p_spec.c:852-855; a monster's has no case, 520-534), of a W1 floor line
/// `crate::episode2_floors`' `EV_DoFloor`, then records the crossing (DSIM35
/// sub-tag 3), 87 kept and the floor lines cleared; every other crossing is
/// [`crate::line_triggers::cross`]'s. Returns the special after the call.
pub(crate) fn cross<M: MoverAccess + ?Sized>(
    starter: &mut Starter<'_, M>,
    rng: &mut DoomRng,
    actor: ActorId,
    crosser: Crosser,
    crossing: Crossing,
) -> Result<i16, SimError> {
    let floor = crate::episode2_floors::cross_floor(crossing.special);
    if crosser == Crosser::Monster || (crossing.special != LINE_PERPETUAL && floor.is_none()) {
        return crate::line_triggers::cross(starter, actor, crosser, crossing);
    }
    // A player's crossing of the W1 floors 19, 30, 37, 58 and 59 (step 6), each
    // cleared, or of the WR 87, kept.
    let after = match floor {
        Some(kind) => {
            starter.do_floor_wire30(crossing.line, kind)?;
            0
        }
        None => {
            starter.do_plat_wire30(crossing.line, PlatType::PerpetualRaise, Some(rng))?;
            LINE_PERPETUAL
        }
    };
    starter.events.push(Event::Mover(MoverEvent::Crossed {
        actor,
        line: crossing.line,
        side: crossing.side,
        before: crossing.special,
        after,
    }));
    Ok(after)
}

/// Wire 30: the line clears of the crossings recorded in `events` (a monster's
/// crossing of 10 inside its `P_TryMove`, p_spec.c:528, 579-583: the pursuit's
/// crossing loop reads a view it cannot write), staged after the thing's turn so
/// that every later thinker of the pass reads special 0 (Q-p_spec-503b,
/// Q-p_spec-543). Crossings staged where they ran keep their special here.
pub(crate) fn stage_clears(
    events: &[Event],
    writes: &mut crate::staging::StagedWrites,
    committed_lines: &[i16],
) -> Result<(), SimError> {
    for event in events {
        if let Event::Mover(MoverEvent::Crossed {
            line,
            before,
            after,
            ..
        }) = *event
        {
            if before != after {
                writes.write_line_special(committed_lines, line, after)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "episode2_movers_tests.rs"]
mod tests;
