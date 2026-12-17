//! Moving planes of the movers policy (M3h8 note §2.7): `T_MovePlane`,
//! `P_ChangeSector`, `PIT_ChangeSector` and `P_ThingHeightClip`.
//!
//! Heights are written only through the plan's staged copy
//! ([`StagedWrites::write_sector`]); every clip after a write reads the fresh view, so
//! later thinkers of the same pass see the moved plane and a refused tic drops it.
//! `crush` is false for every mover before wire 30; wire 30's crushers and crushing
//! floor ([`PlaneHost::move_plane_crushing`]) reach the damage and blood branch of
//! `PIT_ChangeSector`, the only path here that draws `P_Random`.
use crate::{
    Actor, ActorId, Event, SectorState, SimError, Solidity, StaticWorld, StoreError,
    ThinkerContext,
    lifecycle::LifeHost,
    movement::{self, SpatialIndex},
    original_player::{MF_SHOOTABLE, MF_SOLID, PlayerRuntime},
    staging::StagedWrites,
};
use doom_types::{DoomRng, Fixed};

/// `T_MovePlane`'s `floorOrCeiling`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Plane {
    /// 0: the floor.
    Floor = 0,
    /// 1: the ceiling.
    Ceiling = 1,
}
/// `result_e` of `T_MovePlane`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoveResult {
    /// The plane moved by its speed.
    Ok = 0,
    /// The step was refused by `P_ChangeSector` and undone.
    Crushed = 1,
    /// The plane reached its destination (or stopped short of it, refused).
    PastDest = 2,
}
/// `PIT_ChangeSector`'s outcome for one thing (the DSIM35 clip outcome codes).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClipOutcome {
    /// 0: `P_ThingHeightClip` succeeded.
    Fits = 0,
    /// 1: a thing with `health <= 0` became `S_GIBS` (height and radius 0).
    Gibs = 1,
    /// 2: an `MF_DROPPED` thing was removed.
    DroppedRemoved = 2,
    /// 3: a non-shootable thing was left as it is.
    LeftStuck = 3,
    /// 4: a shootable thing does not fit: `nofit`.
    NoFit = 4,
}

/// `p_mobj.h` `MF_DROPPED`.
const MF_DROPPED: u32 = crate::world_pickups::MF_DROPPED;

/// Whether `actor` is in exactly the state `PIT_ChangeSector` leaves a corpse it
/// crunches to giblets (p_map.c:1269–1279): `health <= 0`, `S_GIBS` (sprite, frame
/// and `tics == -1` from its descriptor), `MF_SOLID` cleared, height and radius 0.
/// Nothing else in the admitted domain makes a height or radius 0, and `S_GIBS`
/// has no action and no successor (info.c `S_GIBS`: `-1` tics, `S_NULL`), so a
/// gibbed thing keeps this state for the rest of the level. The movers policy's
/// witnesses admit it in place of the type's own death states and dimensions.
pub(crate) fn is_gibs(actor: &Actor) -> bool {
    let Some(life) = actor.life() else {
        return false;
    };
    let gibs = crate::identity::OriginalState::S_GIBS;
    let descriptor = gibs.descriptor();
    life.health <= 0
        && life.state == Some(crate::StateId(gibs.ordinal()))
        && life.sprite == descriptor.sprite.ordinal()
        && life.frame == descriptor.frame
        && life.tics == -1
        && life.flags & MF_SOLID == 0
        && actor.solidity == Solidity::NonSolid
        && actor.spec.height == Fixed::ZERO
        && actor.spec.radius == Fixed::ZERO
}

/// Everything a moving plane touches during the thinker pass: the committed sector
/// table with the plan's staged writes, and the actor plan its clips change.
pub(crate) struct PlaneHost<'a, 'b> {
    pub committed: &'a [SectorState],
    /// The committed runtime line specials, read through `writes`.
    pub committed_lines: &'a [i16],
    pub writes: &'a mut StagedWrites,
    pub access: &'a mut ThinkerContext<'b, Actor>,
    pub player: Option<&'a mut PlayerRuntime>,
    pub statistics: Option<&'a mut crate::LevelStatistics>,
    pub perception: Option<crate::perception::PerceptionInputs<'a>>,
    pub registry: &'a crate::ActorRegistry,
    pub world: &'a StaticWorld,
    pub options: crate::ActorOptions,
    pub rng: &'a mut DoomRng,
    pub spatial: &'a mut SpatialIndex,
    pub bindings: &'a mut [Option<ActorId>; 4],
    pub events: &'a mut Vec<Event>,
    pub boundary: Option<&'a crate::player_map_scale::Boundary>,
    /// The staged runtime sector specials and floor flats (the specials policy),
    /// written by a finished `donutRaise` floor; `None` without them.
    pub specials: Option<&'a mut [crate::sector_thinkers::SectorSpecial]>,
}
impl<'b> PlaneHost<'_, 'b> {
    /// The current heights of `sector` under the plan's writes.
    pub(crate) fn sector(&self, sector: u16) -> Result<SectorState, SimError> {
        self.writes
            .view(self.committed, self.committed_lines)
            .get(usize::from(sector))
            .copied()
            .ok_or_else(|| crate::GeometryError::InvalidReference.into())
    }
    /// Stages `height` for `plane` of `sector`. Under the Episode 1 policy
    /// (decision H3) a height outside the ±1,024-unit sector domain
    /// (`map_extent::HEIGHT_UNITS`, the wire-23 bound the dropped ±512 reach
    /// proof kept heights inside) refuses the tic with
    /// [`crate::MapScaleError::Arithmetic`] before the write.
    fn set(&mut self, sector: u16, plane: Plane, height: Fixed) -> Result<(), SimError> {
        if self.world.checked_arithmetic
            && !crate::sight::within(height, u32::from(crate::map_extent::HEIGHT_UNITS))
        {
            return Err(crate::MapScaleError::Arithmetic.into());
        }
        let mut state = self.sector(sector)?;
        match plane {
            Plane::Floor => state.floor = height,
            Plane::Ceiling => state.ceiling = height,
        }
        self.writes.write_sector(self.committed, sector, state)
    }
    /// The shared lifecycle services over the fresh sector view.
    fn life(&mut self) -> LifeHost<'_, &mut ThinkerContext<'b, Actor>> {
        LifeHost {
            specials: self.specials.as_deref(),
            buttons: None,
            statistics: self.statistics.as_deref_mut(),
            player: self.player.as_deref_mut(),
            perception: self.perception,
            access: &mut *self.access,
            registry: self.registry,
            world: self.world,
            sectors: self.writes.view(self.committed, self.committed_lines),
            options: self.options,
            rng: &mut *self.rng,
            spatial: &mut *self.spatial,
            bindings: &mut *self.bindings,
            events: &mut *self.events,
        }
    }

    /// p_floor.c `T_MovePlane` with `crush == false`: the last step sets the plane
    /// to `dest` and, if `P_ChangeSector` refuses, restores it and clips again,
    /// returning `pastdest` either way (a blocked last step stops short); an
    /// ordinary step refused is undone and returns `crushed`, except a rising
    /// ceiling, which never restores (the `#if 0` block). Emits the plane-step
    /// event after its sector-changed events.
    pub(crate) fn move_plane(
        &mut self,
        sector: u16,
        speed: Fixed,
        dest: Fixed,
        plane: Plane,
        direction: i32,
    ) -> Result<MoveResult, SimError> {
        self.move_plane_witnessed(sector, speed, dest, plane, direction, None)
    }
    /// [`Self::move_plane`], refusing with `witness` (when given) as soon as the
    /// step's first `P_ChangeSector` reports `nofit`, before the restore: the stair
    /// witness of decision H7, where the source passes a `crush` it never wrote.
    pub(crate) fn move_plane_witnessed(
        &mut self,
        sector: u16,
        speed: Fixed,
        dest: Fixed,
        plane: Plane,
        direction: i32,
        witness: Option<SimError>,
    ) -> Result<MoveResult, SimError> {
        self.step::<false>(sector, speed, dest, plane, direction, witness, 0)
    }
    /// Wire 30: `T_MovePlane` with `crush`: every `P_ChangeSector` of the step
    /// crushes on a `leveltime` multiple of 4, and an ordinary rising floor or
    /// lowering ceiling step that does not fit is kept, returning `crushed`
    /// (p_floor.c:112-123, 150-164); a lowering floor still undoes it
    /// (p_floor.c:81-92) and a last step still restores and clips again,
    /// crushing twice (p_floor.c:97-108, 135-147; Q-p_floor-139).
    pub(crate) fn move_plane_crushing(
        &mut self,
        sector: u16,
        speed: Fixed,
        dest: Fixed,
        plane: Plane,
        direction: i32,
        leveltime: u64,
    ) -> Result<MoveResult, SimError> {
        self.step::<true>(sector, speed, dest, plane, direction, None, leveltime)
    }
    /// `T_MovePlane`, `CRUSH` its `crush` (a constant, so the old policies'
    /// steps carry no crush test).
    #[allow(clippy::too_many_arguments)]
    fn step<const CRUSH: bool>(
        &mut self,
        sector: u16,
        speed: Fixed,
        dest: Fixed,
        plane: Plane,
        direction: i32,
        witness: Option<SimError>,
        leveltime: u64,
    ) -> Result<MoveResult, SimError> {
        let height = |s: SectorState| match plane {
            Plane::Floor => s.floor,
            Plane::Ceiling => s.ceiling,
        };
        let before = height(self.sector(sector)?);
        let result = match direction {
            -1 | 1 => {
                // `floorheight -= speed` / `+= speed` (and the same sum in the
                // `pastdest` test), checked under the Episode 1 policy.
                let next = if direction == -1 {
                    height_sum(
                        self.world,
                        before,
                        Fixed::from_bits(speed.bits().wrapping_neg()),
                    )?
                } else {
                    height_sum(self.world, before, speed)?
                };
                let last = direction == -1 && next < dest || direction == 1 && next > dest;
                if last {
                    self.set(sector, plane, dest)?;
                    #[cfg(test)]
                    injected_fault(FaultSite::PlaneStep)?;
                    if self.change_sector::<CRUSH>(sector, leveltime)? {
                        if let Some(error) = witness {
                            return Err(error);
                        }
                        self.set(sector, plane, before)?;
                        // The planted `crush56` fault undoes a rising floor's
                        // last step without crushing (p_floor.c:105).
                        // The planted `undo77` fault does so for a lowering ceiling
                        // (p_floor.c:144).
                        if CRUSH
                            && ((crate::lines::planted(crate::lines::Fault::Crush56)
                                && (plane, direction) == (Plane::Floor, 1))
                                || (crate::lines::planted(crate::lines::Fault::Undo77)
                                    && (plane, direction) == (Plane::Ceiling, -1)))
                        {
                            self.change_sector::<false>(sector, leveltime)?;
                        } else {
                            self.change_sector::<CRUSH>(sector, leveltime)?;
                        }
                    }
                    MoveResult::PastDest
                } else {
                    self.set(sector, plane, next)?;
                    let nofit = self.change_sector::<CRUSH>(sector, leveltime)?;
                    #[cfg(test)]
                    injected_fault(FaultSite::PlaneStep)?;
                    if let (true, Some(error)) = (nofit, witness) {
                        return Err(error);
                    }
                    if CRUSH && nofit && (plane == Plane::Floor) == (direction == 1) {
                        MoveResult::Crushed
                    } else if nofit && !(plane == Plane::Ceiling && direction == 1) {
                        self.set(sector, plane, before)?;
                        self.change_sector::<CRUSH>(sector, leveltime)?;
                        MoveResult::Crushed
                    } else {
                        MoveResult::Ok
                    }
                }
            }
            _ => MoveResult::Ok,
        };
        let after = height(self.sector(sector)?);
        self.events.push(Event::Mover(crate::MoverEvent::PlaneStep {
            sector,
            plane,
            direction,
            speed,
            dest,
            before,
            after,
            result,
        }));
        Ok(result)
    }

    /// p_map.c `P_ChangeSector`, `crunch` being `CRUSH`: `PIT_ChangeSector` for every
    /// BLOCKMAP-linked thing whose center lies in the sector's `blockbox` cells, `x`
    /// outer and `y` inner, each cell in link order (most recent first). A thing
    /// removed by an earlier clip of the same call is skipped, as the source's
    /// unlinked `bnext` chain does. Returns `nofit`. Under the Episode 2 monster
    /// policy, whose clips can slam and move things, the cells are read live
    /// ([`Self::change_sector_live`]).
    fn change_sector<const CRUSH: bool>(
        &mut self,
        sector: u16,
        leveltime: u64,
    ) -> Result<bool, SimError> {
        let bbox = self
            .world
            .sector_block_boxes
            .as_ref()
            .and_then(|b| b.get(usize::from(sector)).copied().flatten())
            .ok_or(crate::MapSpawnError::Context)?;
        if self.world.episode.is_some() {
            return self.change_sector_live::<CRUSH>(sector, &bbox, leveltime);
        }
        let mut visit = Vec::new();
        for x in bbox.left..=bbox.right {
            for y in bbox.bottom..=bbox.top {
                for &id in &self.spatial.order {
                    let actor = self.access.get(id).ok_or(StoreError::InvalidHandle)?;
                    if crate::lifecycle::blocks_cell_index(actor)
                        && movement::cell(self.world, actor.position()) == [x, y]
                    {
                        visit.try_reserve(1).map_err(|_| StoreError::Capacity)?;
                        visit.push(id);
                    }
                }
            }
        }
        let mut nofit = false;
        for id in visit {
            if self.access.store().is_pending(id) != Some(false) {
                continue;
            }
            // The planted `ownsec` fault clips the sector's own things only.
            if crate::lines::planted(crate::lines::Fault::Ownsec)
                && self
                    .access
                    .get(id)
                    .and_then(|a| a.location)
                    .is_none_or(|l| l.sector != sector)
            {
                continue;
            }
            if self.change_thing::<CRUSH>(id, leveltime)? == ClipOutcome::NoFit {
                nofit = true;
            }
        }
        self.events
            .push(Event::Mover(crate::MoverEvent::SectorChanged {
                sector,
                nofit,
            }));
        Ok(nofit)
    }

    /// [`Self::change_sector`] with each cell's list read as the C reads it,
    /// under the Episode 2 monster policy: a charging thing's clip can slam
    /// (`clip_slam`) and the slam's nested chase steps relink things.
    /// `P_ChangeSector` runs `P_BlockThingsIterator` over the block box, `x`
    /// outer and `y` inner (p_map.c:1330-1334), and the iterator reads each
    /// thing's `bnext` after its clip (p_maputl.c:529-534): a thing its clip
    /// relinked (`P_TryMove` links it at the head of its new cell, p_map.c:497,
    /// p_maputl.c:436-441) leads the walk on along its new cell's list, the rest
    /// of the old cell's unvisited, before the outer loop's next cell; a thing
    /// linked during the walk into a cell the loop has not reached is visited
    /// there; one relinked outside the BLOCKMAP has no `bnext`
    /// (p_maputl.c:445-448). A thing the clip removed (a crunched dropped item,
    /// p_map.c:1281-1287) keeps the `bnext` it had: `P_UnsetThingPosition`
    /// unlinks its neighbours only (p_maputl.c:368-384). Without a slam nothing
    /// moves during the walk, so it visits what the snapshot walk visits.
    #[cold]
    #[inline(never)]
    fn change_sector_live<const CRUSH: bool>(
        &mut self,
        sector: u16,
        bbox: &crate::multisector::SectorBlockBox,
        leveltime: u64,
    ) -> Result<bool, SimError> {
        let [w, h] = self.world.map().blockmap().dimensions().map(i32::from);
        // Every visit is of a thing linked in one of the box's cells, or a
        // repeat after a slam's nested moves relinked a thing: the victim's
        // chase step, or the mover's own when the slam's epilogue lands on it
        // and its state entry runs `A_Chase` (Q-p_map-281). The budget is a
        // bound on those repeats, not a count; a walk past it refuses the tic.
        let cells = (i64::from(bbox.right) - i64::from(bbox.left) + 1)
            * (i64::from(bbox.top) - i64::from(bbox.bottom) + 1);
        let mut budget = cells
            .saturating_mul(4)
            .saturating_mul(self.spatial.order.len() as i64 + 1);
        // A test may lower the budget to reach the refusal (`cut_visit_budget`).
        #[cfg(test)]
        {
            budget -= take_visit_budget_cut();
        }
        let mut nofit = false;
        for x in bbox.left..=bbox.right {
            for y in bbox.bottom..=bbox.top {
                let mut cursor = self.next_in_cell(0, [x, y])?;
                while let Some(id) = cursor {
                    budget -= 1;
                    if budget < 0 {
                        return Err(StoreError::VisitLimit.into());
                    }
                    let at = self
                        .spatial
                        .order
                        .iter()
                        .position(|e| *e == id)
                        .ok_or(StoreError::InvalidHandle)?;
                    let cell = self.linked_cell(id)?.ok_or(StoreError::InvalidHandle)?;
                    let kept = self.next_in_cell(at + 1, cell)?;
                    let skip = self.access.store().is_pending(id) != Some(false)
                        // The planted `ownsec` fault clips the sector's own things only.
                        || (crate::lines::planted(crate::lines::Fault::Ownsec)
                            && self
                                .access
                                .get(id)
                                .and_then(|a| a.location)
                                .is_none_or(|l| l.sector != sector));
                    if !skip && self.change_thing::<CRUSH>(id, leveltime)? == ClipOutcome::NoFit {
                        nofit = true;
                    }
                    cursor = match self.spatial.order.iter().position(|e| *e == id) {
                        None => kept,
                        Some(at) => match self.linked_cell(id)? {
                            Some(c) if (0..w).contains(&c[0]) && (0..h).contains(&c[1]) => {
                                self.next_in_cell(at + 1, c)?
                            }
                            _ => None,
                        },
                    };
                    // `iterkeep`: `bnext` read before the call (p_maputl.c:529-534).
                    #[cfg(test)]
                    if crate::floating::planted(crate::floating::Fault::Iterkeep) {
                        cursor = kept;
                    }
                }
            }
        }
        self.events
            .push(Event::Mover(crate::MoverEvent::SectorChanged {
                sector,
                nofit,
            }));
        Ok(nofit)
    }

    /// The cell `id` is linked in, or none for a thing with `MF_NOBLOCKMAP`.
    fn linked_cell(&self, id: ActorId) -> Result<Option<[i32; 2]>, SimError> {
        let actor = self.access.get(id).ok_or(StoreError::InvalidHandle)?;
        Ok(crate::lifecycle::blocks_cell_index(actor)
            .then(|| movement::cell(self.world, actor.position())))
    }

    /// The first thing linked in `cell` at or after `from` in link order: the
    /// head of its list for 0, else the `bnext` of the thing at `from - 1`.
    fn next_in_cell(&self, from: usize, cell: [i32; 2]) -> Result<Option<ActorId>, SimError> {
        for &id in self.spatial.order.get(from..).unwrap_or(&[]) {
            if self.linked_cell(id)? == Some(cell) {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }

    /// p_map.c `PIT_ChangeSector` (1257–1311); the crush branch is wire 30's.
    fn change_thing<const CRUSH: bool>(
        &mut self,
        id: ActorId,
        leveltime: u64,
    ) -> Result<ClipOutcome, SimError> {
        let outcome = if self.height_clip(id)? {
            ClipOutcome::Fits
        } else {
            let life = self
                .access
                .get(id)
                .and_then(Actor::life)
                .ok_or(crate::ActorError::InvalidType)?;
            // `gibskull`: a dead Lost Soul is not crunched (p_map.c:1269).
            #[cfg(test)]
            let gibs = !(crate::floating::planted(crate::floating::Fault::Gibskull)
                && crate::original_registry::is_skull(life.actor_type));
            #[cfg(not(test))]
            let gibs = true;
            if life.health <= 0 && gibs {
                let gibs = crate::StateId(crate::identity::OriginalState::S_GIBS.ordinal());
                self.life().enter(id, gibs);
                let actor = self.access.get_mut(id).ok_or(StoreError::InvalidHandle)?;
                if let Some(life) = actor.life.as_mut() {
                    life.flags &= !MF_SOLID;
                }
                actor.solidity = Solidity::NonSolid;
                actor.spec.height = Fixed::ZERO;
                actor.spec.radius = Fixed::ZERO;
                ClipOutcome::Gibs
            } else if life.flags & MF_DROPPED != 0 {
                self.life().mark(id);
                ClipOutcome::DroppedRemoved
            } else if life.flags & MF_SHOOTABLE == 0 {
                ClipOutcome::LeftStuck
            } else {
                if CRUSH && leveltime & 3 == 0 {
                    self.crush(id)?;
                }
                ClipOutcome::NoFit
            }
        };
        let actor = self.access.get(id).ok_or(StoreError::InvalidHandle)?;
        self.events
            .push(Event::Mover(crate::MoverEvent::ThingClipped {
                actor: id,
                outcome,
                z: actor.z,
                floor: actor.floor,
                ceiling: actor.ceiling,
            }));
        Ok(outcome)
    }

    /// The crush of `PIT_ChangeSector` (p_map.c:1298-1309, wire 30): 10 damage
    /// with no inflictor or source, then `MT_BLOOD` at the thing's centre and half
    /// its height after the damage (a kill has quartered it), with `P_SpawnMobj`'s
    /// draw and two draws per axis, the first of each pair the minuend in the
    /// genuine build as for the puff's height (Q-p_map-1307). The thing need not
    /// be in the moving sector, only linked in its block box (Q-p_map-1298-2).
    fn crush(&mut self, id: ActorId) -> Result<(), SimError> {
        let request = crate::DamageRequest {
            target: id,
            inflictor: None,
            source: None,
            amount: 10,
        };
        let plan = crate::combat::DamagePlan::current_original_in(&self.life(), request, None)?;
        self.access
            .reserve_spawns(plan.spawn_count() + 1)
            .map_err(|_| crate::CombatError::WorkLimit)?;
        let blood =
            crate::lifecycle::source_type_id("MT_BLOOD").ok_or(crate::ActorError::InvalidType)?;
        let mut life = self.life();
        life.apply_damage(plan);
        let thing = *life.access.get(id).ok_or(StoreError::InvalidHandle)?;
        let z = thing.z + Fixed::from_bits(thing.spec.height.bits() / 2);
        let mo = life.spawn(blood, thing.position(), crate::SpawnHeight::Absolute(z));
        let mut momentum = [Fixed::ZERO; 2];
        for m in &mut momentum {
            let first = i32::from(life.draw(mo));
            *m = Fixed::from_bits((first - i32::from(life.draw(mo))) << 12);
        }
        life.access
            .get_mut(mo)
            .ok_or(StoreError::InvalidHandle)?
            .spec
            .momentum = momentum;
        Ok(())
    }

    /// p_map.c `P_ThingHeightClip` (530–557): a full `P_CheckPosition` at the
    /// thing's own position, its result ignored. The things pass runs first with
    /// the clipped thing as `tmthing`, so a re-clipped player touches every special
    /// thing its box overlaps through the existing touch path; an overlapping solid
    /// thing stops the check, leaving the center subsector's heights, and a
    /// blocking line leaves the heights of the lines before it. A charging Lost
    /// Soul's check slams the first thing its box overlaps that it can slam
    /// instead ([`Self::clip_slam`], p_map.c:274-287). An onfloor thing
    /// follows the new floor, any other is only pushed down under the ceiling;
    /// the clip fails when the thing does not fit.
    pub(crate) fn height_clip(&mut self, id: ActorId) -> Result<bool, SimError> {
        let mut actor = *self.access.get(id).ok_or(StoreError::InvalidHandle)?;
        let onfloor = actor.z == actor.floor;
        // `hangfloor`: every thing put on its floor (p_map.c:542).
        #[cfg(test)]
        let onfloor = onfloor || crate::lines::planted(crate::lines::Fault::Hangfloor);
        let position = actor.position();
        let things = {
            let access = &*self.access;
            movement::check_things(self.world, id, &actor, position, self.spatial, &|i| {
                access.get(i).copied()
            })
        };
        // `clipcheck`: the clip's position check with `MF_SKULLFLY` masked
        // (p_map.c:536), so it never slams.
        #[cfg(test)]
        let slams = !crate::floating::planted(crate::floating::Fault::Clipcheck);
        #[cfg(not(test))]
        let slams = true;
        if slams && crate::skull::charging(&actor) {
            let access = &*self.access;
            if let Some(victim) =
                crate::skull::slam_victim(id, &actor, &things, |i| access.get(i).copied())
            {
                return self.clip_slam(id, victim, onfloor);
            }
        }
        let player = self.player.as_ref().is_some_and(|p| p.mo == Some(id));
        if player
            && self
                .player
                .as_ref()
                .is_some_and(|p| p.policy.has_world_pickups())
        {
            let mut touches = Vec::new();
            let sectors = self.writes.view(self.committed, self.committed_lines);
            let p = self
                .player
                .as_deref_mut()
                .ok_or(crate::PlayerBodyError::Binding)?;
            let mut context: &mut ThinkerContext<'b, Actor> = &mut *self.access;
            let mut contacts = crate::world_pickups::Contacts {
                access: &mut context,
                player: p,
                sectors,
                boundary: self.boundary,
            };
            movement::MotionAccess::contacts(
                &mut contacts,
                id,
                &mut actor,
                &things,
                self.spatial,
                &mut touches,
            )?;
            for event in touches {
                if let movement::MotionEvent::Contact(event) = event {
                    self.events.push(event.event());
                }
            }
        }
        let attempt = crate::multisector::check_move_from_things(
            (
                self.world,
                self.writes.view(self.committed, self.committed_lines),
            ),
            &actor,
            position,
            things,
            player,
            false,
        );
        // P_CheckPosition fills spechit here too: only the ninth-entry witness reads
        // it (the clip's result and its entries are otherwise ignored).
        crate::line_triggers::spechit(
            self.writes.view(self.committed, self.committed_lines),
            &attempt,
            &[],
        )?;
        actor.floor = attempt.floor;
        actor.ceiling = attempt.ceiling;
        let height = actor.spec.height;
        #[cfg(test)]
        let before = actor.z;
        if onfloor {
            actor.z = actor.floor;
        } else if actor.z + height > actor.ceiling {
            actor.z = actor.ceiling - height;
        }
        // `nopush`: never pushed down under the ceiling (p_map.c:550).
        #[cfg(test)]
        if !onfloor && crate::lines::planted(crate::lines::Fault::Nopush) {
            actor.z = before;
        }
        *self.access.get_mut(id).ok_or(StoreError::InvalidHandle)? = actor;
        Ok(actor.ceiling - actor.floor >= height)
    }
}

impl PlaneHost<'_, '_> {
    /// `P_ThingHeightClip` of a charging thing whose position check slams
    /// `victim` (p_map.c:274-287, from 536): the slam runs there, its state
    /// entry's `A_Look` and `A_Chase` included, and `PIT_CheckThing` stops the
    /// check before the lines, so `tmfloorz` and `tmceilingz` are those of the
    /// thing's subsector (p_map.c:406-407) unless a position was checked since,
    /// for whichever thing (they are globals): by the victim's chase step when
    /// the damage woke it (p_inter.c:912-914), or by the thing's own after its
    /// spawn state's `A_Look`. Then they are the last check's, which an
    /// accepted move has also stored as its thing's own (p_map.c:492-493), as
    /// has a teleport (p_map.c:148-149, 169-170); a teleport refused by its stomp
    /// leaves its landing subsector's (p_map.c:148-149, 101-102). The clip stores
    /// them and goes on as for any thing (p_map.c:538-556), with `onfloor` read
    /// before; when the epilogue stopped the victim (`skull::slam`), the thing
    /// keeps `MF_SKULLFLY` and its momenta.
    #[cold]
    #[inline(never)]
    fn clip_slam(&mut self, id: ActorId, victim: ActorId, onfloor: bool) -> Result<bool, SimError> {
        let start = self.events.len();
        {
            let mut life = self.life();
            crate::skull::slam(&mut life, id, victim)?;
            if let Some(error) = life
                .perception
                .and_then(|p| p.checked)
                .and_then(|c| c.failure.get())
            {
                return Err(error);
            }
        }
        // A line the nested chase crossed is cleared at once (p_spec.c:579-583).
        crate::episode2_movers::stage_clears(
            &self.events[start..],
            self.writes,
            self.committed_lines,
        )?;
        let mut actor = *self.access.get(id).ok_or(StoreError::InvalidHandle)?;
        let last = match crate::skull::last_check(&self.events[start..]) {
            Some((_, Event::SectorMovement { attempt, .. })) => {
                Some(Ok([attempt.floor, attempt.ceiling]))
            }
            Some((a, Event::Mover(crate::MoverEvent::Teleported { .. }))) => {
                let thing = self.access.get(a).ok_or(StoreError::InvalidHandle)?;
                Some(Ok([thing.floor, thing.ceiling]))
            }
            Some((_, Event::Mover(crate::MoverEvent::TeleportNotTaken { line, .. }))) => {
                Some(Err(*line))
            }
            _ => None,
        };
        // `clipheights`: the heights of the thing's own sector (p_map.c:538-539).
        #[cfg(test)]
        let last = if crate::floating::planted(crate::floating::Fault::Clipheights) {
            None
        } else {
            last
        };
        // `clipother`: the heights of the thing's own sector when the last check
        // was another thing's (p_map.c:536-539).
        #[cfg(test)]
        let last = if crate::floating::planted(crate::floating::Fault::Clipother)
            && crate::skull::last_checker(&self.events[start..]).is_some_and(|a| a != id)
        {
            None
        } else {
            last
        };
        let at = match last {
            Some(Ok(_)) => None,
            Some(Err(line)) => {
                let landing = crate::teleport::find_landing(&self.life(), line)?
                    .ok_or(crate::GeometryError::InvalidReference)?;
                Some(
                    self.access
                        .get(landing)
                        .ok_or(StoreError::InvalidHandle)?
                        .position(),
                )
            }
            None => Some(actor.position()),
        };
        let last = match (last, at) {
            (Some(Ok(heights)), _) => heights,
            (_, Some(position)) => {
                let location = self.world.locate_validated(position);
                let sector = self
                    .writes
                    .view(self.committed, self.committed_lines)
                    .get(usize::from(location.sector))
                    .copied()
                    .ok_or(crate::GeometryError::InvalidReference)?;
                [sector.floor, sector.ceiling]
            }
            _ => return Err(crate::GeometryError::InvalidReference.into()),
        };
        let [floor, ceiling] = last;
        actor.floor = floor;
        actor.ceiling = ceiling;
        let height = actor.spec.height;
        if onfloor {
            actor.z = actor.floor;
        } else if actor.z + height > actor.ceiling {
            actor.z = actor.ceiling - height;
        }
        *self.access.get_mut(id).ok_or(StoreError::InvalidHandle)? = actor;
        Ok(actor.ceiling - actor.floor >= height)
    }
}

/// The `fixed_t` height sum `a + b` of a mover (`T_MovePlane`'s step, an
/// `EV_*` destination offset): wrapping as before under the older policies,
/// whose load proof keeps every height within ±512; under the Episode 1 policy
/// (decision H3) an `i32` overflow refuses the tic with
/// [`crate::MapScaleError::Arithmetic`].
pub(crate) fn height_sum(world: &StaticWorld, a: Fixed, b: Fixed) -> Result<Fixed, SimError> {
    match a.bits().checked_add(b.bits()) {
        Some(sum) => Ok(Fixed::from_bits(sum)),
        None if world.checked_arithmetic => Err(crate::MapScaleError::Arithmetic.into()),
        None => Ok(a + b),
    }
}

/// Movers-policy observations (DSIM35 event tag 26, STATE_FORMAT "DSIM v35"). The
/// clip's own position-check candidates are not events; pickups, `S_GIBS` entries
/// and removals keep their existing events, before the clip's record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoverEvent {
    /// Sub-tag 0: `P_UseLines` entry, in the players phase where the use block of
    /// `P_PlayerThink` runs (after the weapon change, before `P_MovePsprites`).
    Use {
        /// The player's body.
        player: ActorId,
    },
    /// Sub-tag 1: `PTR_UseTraverse` on a line, after the records of what that line's
    /// use did.
    UseIntercept {
        /// The line.
        line: u16,
        /// The intercept fraction (16.16).
        frac: Fixed,
        /// Whether the trace continues (a special line or `sfx_noway` stops it).
        continues: bool,
    },
    /// Sub-tag 2: `P_UseSpecialLine`, after the records of the line action.
    SpecialUse {
        /// The user.
        user: ActorId,
        /// The line.
        line: u16,
        /// 0 front, 1 back.
        side: u8,
        /// The runtime special at entry.
        before: i16,
        /// The return value.
        result: bool,
        /// The runtime special at exit.
        after: i16,
    },
    /// Sub-tag 3: `P_CrossSpecialLine` from the crossing loop of a successful
    /// `P_TryMove`, right after that move's attempt record and after the records of
    /// the line action; several crossings of one move follow in reverse `spechit`
    /// order.
    Crossed {
        /// The crosser.
        actor: ActorId,
        /// The line.
        line: u16,
        /// The side of the position before the move.
        side: u8,
        /// The runtime special at entry.
        before: i16,
        /// The runtime special at exit (0 once a W1 line is cleared).
        after: i16,
    },
    /// Sub-tag 7: one `T_MovePlane` call, after its sector-changed records.
    PlaneStep {
        /// Sector index.
        sector: u16,
        /// Floor or ceiling.
        plane: Plane,
        /// −1 down, 1 up.
        direction: i32,
        /// Speed (16.16).
        speed: Fixed,
        /// Destination (16.16).
        dest: Fixed,
        /// Height before the call.
        before: Fixed,
        /// Height after the call.
        after: Fixed,
        /// The call's result.
        result: MoveResult,
    },
    /// Sub-tag 8: a `P_ChangeSector` exit, after its things' clip records.
    SectorChanged {
        /// Sector index.
        sector: u16,
        /// Whether a shootable thing did not fit.
        nofit: bool,
    },
    /// Sub-tag 9: one `PIT_ChangeSector`, with the thing's heights after
    /// `P_ThingHeightClip`.
    ThingClipped {
        /// The clipped thing.
        actor: ActorId,
        /// What `PIT_ChangeSector` did.
        outcome: ClipOutcome,
        /// `z` (16.16).
        z: Fixed,
        /// `floorz` (16.16).
        floor: Fixed,
        /// `ceilingz` (16.16).
        ceiling: Fixed,
    },
    /// Sub-tag 4: the `P_Move` failure branch with a nonempty `spechit` (`movedir =
    /// DI_NODIR`), after the failed attempt and before that monster's uses.
    SpechitBlocked {
        /// The monster.
        actor: ActorId,
        /// `numspechit` (1–8).
        count: u8,
    },
    /// Sub-tag 13: `G_ExitLevel`, inside the exit switch's use after the switch
    /// sound and before that use's sub-tag 2 record.
    Exit {
        /// `secretexit`: true for the S1 51 secret exit (Episode 1 policy).
        secret: bool,
    },
    /// Sub-tag 14: a dead player held `BT_USE` (`PST_REBORN`), the last record of
    /// the players phase.
    Reborn {
        /// The player slot (0).
        slot: u8,
    },
    /// Sub-tag 5: a mover created by an `EV_*` call, at the end of that call, after
    /// its sounds, one per created mover in creation order.
    Started {
        /// The new mover.
        mover: crate::SectorThinkerId,
        /// 5 door, 6 plat, 7 floor.
        kind: u8,
        /// Its sector.
        sector: u16,
    },
    /// Sub-tag 6: an `EV_*` call, right after its sub-tag 5 records.
    Call {
        /// Which starter.
        function: MoverFunction,
        /// The line.
        line: u16,
        /// Door, plat or floor type; the line special for `EV_VerticalDoor`; 0 for
        /// `EV_BuildStairs` and `EV_DoDonut`.
        argument: i32,
        /// The return value (−1 for `EV_VerticalDoor`, which returns nothing).
        result: i32,
        /// Movers created.
        created: u8,
    },
    /// Sub-tag 10: a mover finished (`P_RemoveThinker`); its entry stays until the
    /// next pass.
    Removed {
        /// The mover.
        mover: crate::SectorThinkerId,
    },
    /// Sub-tag 11: a removed mover's entry unlinked by the pass that reached it.
    Unlinked {
        /// The mover.
        mover: crate::SectorThinkerId,
    },
    /// Sub-tag 15 (DSIM40, wire 24): `EV_Teleport` returned 1, after the records
    /// of what the teleport caused (the stomp's combat records, then the two fog
    /// spawns with their sounds) and before the crossing's sub-tag 3 record.
    Teleported {
        /// The teleported thing.
        actor: ActorId,
        /// The line.
        line: u16,
        /// The landing (`MT_TELEPORTMAN`) it moved to.
        landing: ActorId,
        /// Its x, y and z before the teleport (16.16).
        old: [Fixed; 3],
    },
    /// Sub-tag 16 (DSIM40, wire 24): `EV_Teleport` returned 0, before the
    /// crossing's sub-tag 3 record.
    TeleportNotTaken {
        /// The crossing thing.
        actor: ActorId,
        /// The line.
        line: u16,
        /// 0 crossed from the back side, 1 no landing in any sector with the
        /// line's tag, 2 `P_TeleportMove` refused (a non-player met a shootable
        /// thing).
        reason: u8,
    },
    /// Sub-tag 17 (DSIM40, wire 24): `A_BossDeath` ran, on the Baron's entry into
    /// `S_BOSS_DIE7` (and, under the Episode 2 monster policy, the Cyberdemon's
    /// into `S_CYBER_DIE10`, info.c:836); for outcome 3 after the floor call's
    /// sub-tag 5 and 6 records, for outcome 5 after the exit's sub-tag 13 record.
    BossDeath {
        /// The dying mobj.
        actor: ActorId,
        /// 0 `level.map` is not 8, 1 no live player, 2 another of its type alive,
        /// 3 the tag-666 floor call was made; DSIM48 adds 4 the type is not the
        /// episode's boss and 5 `G_ExitLevel` was called (p_enemy.c:1627-1643,
        /// 1755).
        outcome: u8,
    },
    /// Sub-tag 12: a sound request with a sector or button origin.
    SectorSound {
        /// The origin kind.
        origin: SoundOrigin,
        /// The sector index (or button slot).
        index: u16,
        /// The `sfxenum_t` sound.
        sound: u16,
    },
}
/// The `EV_*` starter of a mover-call record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoverFunction {
    /// 1: `EV_DoDoor`.
    DoDoor = 1,
    /// 2: `EV_VerticalDoor`.
    VerticalDoor = 2,
    /// 3: `EV_DoPlat`.
    DoPlat = 3,
    /// 4: `EV_DoFloor`.
    DoFloor = 4,
    /// 5: `EV_BuildStairs` (Episode 1 policy).
    BuildStairs = 5,
    /// 6: `EV_DoDonut` (Episode 1 policy).
    DoDonut = 6,
    /// 7: `EV_DoCeiling` (wire 30).
    DoCeiling = 7,
}
/// The origin of a sector sound request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SoundOrigin {
    /// 1: `&sector->soundorg`.
    Sector = 1,
    /// 2: the address of `buttonlist[index].soundorg`.
    Button = 2,
}

/// Where a test may inject a refusal inside a tic (never outside `cfg(test)`): the
/// rollback tests of the movers policy refuse a tic after a plane step has written
/// its height and run `P_ChangeSector`, or after a use has started its line's action.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FaultSite {
    /// In `T_MovePlane`, after the step's write and its `P_ChangeSector`.
    PlaneStep,
    /// In `P_UseSpecialLine`, after the line's action, before the use record.
    SpecialUse,
}
#[cfg(test)]
thread_local! {
    static INJECTED_FAULT: std::cell::Cell<Option<(FaultSite, usize)>> = const { std::cell::Cell::new(None) };
}
/// Arms a refusal (`StoreError::Capacity`) at the `nth` (1-based) next visit of
/// `site` on this thread; `None` disarms.
#[cfg(test)]
pub(crate) fn inject_fault(fault: Option<(FaultSite, usize)>) {
    INJECTED_FAULT.with(|f| f.set(fault));
}
/// Whether an injected refusal is still armed on this thread.
#[cfg(test)]
pub(crate) fn fault_armed() -> bool {
    INJECTED_FAULT.with(|f| f.get().is_some())
}
#[cfg(test)]
pub(crate) fn injected_fault(site: FaultSite) -> Result<(), SimError> {
    INJECTED_FAULT.with(|f| match f.get() {
        Some((armed, n)) if armed == site => {
            if n <= 1 {
                f.set(None);
                Err(StoreError::Capacity.into())
            } else {
                f.set(Some((armed, n - 1)));
                Ok(())
            }
        }
        _ => Ok(()),
    })
}

#[cfg(test)]
thread_local! {
    static VISIT_BUDGET_CUT: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
}
/// Lowers the visit budget of the next live `P_ChangeSector` walk on this
/// thread by `cut`, subtracted after the budget is computed (never outside
/// `cfg(test)`).
#[cfg(test)]
pub(crate) fn cut_visit_budget(cut: i64) {
    VISIT_BUDGET_CUT.with(|c| c.set(cut));
}
/// The armed cut, disarmed: taken by the first live walk after it is armed.
#[cfg(test)]
pub(crate) fn take_visit_budget_cut() -> i64 {
    VISIT_BUDGET_CUT.with(std::cell::Cell::take)
}

#[cfg(test)]
#[path = "planes_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "wire32_change_sector_tests.rs"]
mod wire32_change_sector_tests;
