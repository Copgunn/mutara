//! Wire 30 (M7a investigation §4.5; rulings K6 and D2): the floors 19 (W1) and
//! 102 (S1) `lowerFloor`, 37 (W1) `lowerAndChange`, 30 (W1) `raiseToTexture`,
//! 58 (W1) `raiseFloor24` and 59 (W1) `raiseFloor24AndChange` of `EV_DoFloor`
//! (p_floor.c:259-444). Their thinker is `movers::move_floor` (`T_MoveFloor`,
//! p_floor.c:209-254), which calls [`lower_and_change_end`] at a lowering
//! `lowerAndChange` floor's end.
use crate::{
    GeometryError, MapSpawnError, SimError, Wire30Stop,
    lines::{Fault, planted},
    movers::{FloorKind, FloorMove, MoverAccess, Starter},
    planes::{MoverFunction, PlaneHost, height_sum},
    player_map_scale::ML_TWOSIDED,
};
use doom_types::Fixed;

/// `newspecial` never written: a `lowerAndChange` floor that found no model
/// sector (p_floor.c:403-438). Encoded 0, as the reference runner's declared zero
/// fill gives; [`lower_and_change_end`] refuses where `T_MoveFloor` reads it.
pub(crate) const NO_MODEL: i16 = i16::MIN;
/// doomtype.h `MAXINT`, where `raiseToTexture`'s `minsize` starts (p_floor.c:374).
const MAXINT: i32 = i32::MAX;

/// The floor type of a player's crossing of the W1 floor lines 19, 30, 37, 58 and
/// 59 (p_spec.c:609-613, 627-632, 646-650, 706-716; each line is cleared).
pub(crate) const fn cross_floor(special: i16) -> Option<FloorKind> {
    Some(match special {
        19 => FloorKind::LowerFloor,
        30 => FloorKind::RaiseToTexture,
        37 => FloorKind::LowerAndChange,
        58 => FloorKind::RaiseFloor24,
        59 => FloorKind::RaiseFloor24AndChange,
        _ => return None,
    })
}

/// `R_CheckTextureNumForName` (r_data.c:695-708): `-` is texture 0, otherwise the
/// first texture whose name `strncasecmp`s equal over 8 characters.
fn texture_number(table: &[([u8; 8], i16)], name: &[u8]) -> Option<usize> {
    if name.first() == Some(&b'-') {
        return Some(0);
    }
    let same = |t: &[u8; 8]| {
        for (k, &a) in t.iter().enumerate() {
            if !a.eq_ignore_ascii_case(&name.get(k).copied().unwrap_or(0)) {
                return false;
            }
            if a == 0 {
                return true;
            }
        }
        true
    };
    table.iter().position(|(t, _)| same(t))
}

impl<M: MoverAccess + ?Sized> Starter<'_, M> {
    /// `EV_DoFloor` (p_floor.c:259-444) for the wire-30 types: every tagged
    /// sector without a live mover gets a floor at speed 1 to
    /// - `lowerFloor` (19, 102): `P_FindHighestFloorSurrounding`, from -500
    ///   (p_floor.c:291-297, p_spec.c:297-316; Q-p_spec-297), so a higher
    ///   neighbour raises the floor in one tic (Q-p_floor-295);
    /// - `lowerAndChange` (37): `P_FindLowestFloorSurrounding`, with the model
    ///   search of [`Self::lac_model`] (p_floor.c:403-438);
    /// - `raiseToTexture` (30): the floor plus [`Self::shortest_lower`]
    ///   (p_floor.c:372-400); a sum past `MAXINT` refuses the tic
    ///   ([`crate::MapScaleError::Arithmetic`]: a signed overflow, ruling K6);
    /// - `raiseFloor24` (58) and `raiseFloor24AndChange` (59): the floor plus 24,
    ///   no ceiling test; 59 first gives the sector the line's front sector's flat
    ///   and special (p_floor.c:347-370; Q-p_floor-368).
    ///
    /// No sound. Returns whether a floor was created.
    pub(crate) fn do_floor_wire30(&mut self, line: u16, kind: FloorKind) -> Result<bool, SimError> {
        self.wire30_tag(line)?;
        let world = self.world;
        let map = world.map();
        let targets: Vec<u16> = self.tagged(line)?.collect();
        let mut created = Vec::new();
        for sector in targets {
            if self.busy(sector) {
                continue;
            }
            let own = self.surrounding().own(sector)?;
            let (mut texture, mut newspecial) = ([0; 8], 0);
            let dest = match kind {
                FloorKind::LowerFloor if planted(Fault::Lower19) => {
                    self.surrounding().lowest_floor(sector)?
                }
                FloorKind::LowerFloor => self.surrounding().highest_floor(sector)?,
                FloorKind::LowerAndChange => {
                    let dest = self.surrounding().lowest_floor(sector)?;
                    texture = self.floorpic(usize::from(sector))?;
                    newspecial = NO_MODEL;
                    if let Some(model) = self.lac_model(sector, dest)? {
                        texture = self.floorpic(model)?;
                        newspecial = self.special_of(model)?;
                    }
                    dest
                }
                FloorKind::RaiseToTexture => {
                    let minsize = self.shortest_lower(sector)?;
                    height_sum(world, own.floor, Fixed::from_bits(minsize))?
                }
                FloorKind::RaiseFloor24 | FloorKind::RaiseFloor24AndChange => {
                    let dest = height_sum(world, own.floor, Fixed::from_map_units(24))?;
                    if kind == FloorKind::RaiseFloor24AndChange {
                        let side = map.linedefs()[usize::from(line)].sides[0]
                            .ok_or(GeometryError::InvalidReference)?;
                        let front = usize::from(map.sidedefs()[usize::from(side)].sector);
                        let pic = self.floorpic(front)?;
                        // The planted `copy59` fault keeps the sector's special.
                        let special = if planted(Fault::Copy59) {
                            self.special_of(usize::from(sector))?
                        } else {
                            self.special_of(front)?
                        };
                        let s = self
                            .specials()?
                            .get_mut(usize::from(sector))
                            .ok_or(GeometryError::InvalidReference)?;
                        s.floorpic = pic;
                        s.special = special;
                    }
                    dest
                }
                _ => return Err(crate::PursuitError::Specials.into()),
            };
            let mut floor = FloorMove::new(sector, kind, dest);
            floor.texture = texture;
            floor.newspecial = newspecial;
            let floor = crate::SectorThinker::Floor(floor);
            created.push((self.spawn(floor)?, floor));
        }
        let result = i32::from(!created.is_empty());
        self.finish(MoverFunction::DoFloor, line, kind as i32, result, &created);
        Ok(result != 0)
    }

    /// `sector->special` at this point of the tic.
    fn special_of(&mut self, sector: usize) -> Result<i16, SimError> {
        self.specials()?
            .get(sector)
            .map(|s| s.special)
            .ok_or_else(|| GeometryError::InvalidReference.into())
    }

    /// `lowerAndChange`'s model search (p_floor.c:411-436) for the tagged sector
    /// `own`: the loop indexes `own`'s line list (`twoSided`, `getSide`,
    /// `getSector`, p_spec.c:204-240) while its bound is `sec->linecount` and
    /// `sec` becomes the other sector of every two-sided line tested
    /// (Q-p_floor-411). An earlier end is followed (no model); reads past `own`'s
    /// lines take the next sectors' lines of `P_GroupLines`' buffer (sectors in
    /// index order, each sector's lines in linedef order, p_setup.c:519-547),
    /// and a read past the buffer's end refuses the tic
    /// ([`Wire30Stop::LineBuffer`], ruling K6). The first sector whose floor is
    /// at `dest` is the model.
    fn lac_model(&self, own: u16, dest: Fixed) -> Result<Option<usize>, SimError> {
        let map = self.world.map();
        let lists = self
            .world
            .sector_lines
            .as_ref()
            .ok_or(MapSpawnError::Context)?;
        let own = usize::from(own);
        let base: usize = lists
            .get(..own)
            .ok_or(GeometryError::InvalidReference)?
            .iter()
            .map(Vec::len)
            .sum();
        let mut buffer = lists.iter().flatten().skip(base);
        let (mut sec, mut i, mut model) = (own, 0, None);
        // The planted `lacbound` fault bounds the loop by `own`'s line count.
        let bound = |sec: usize| lists[if planted(Fault::Lacbound) { own } else { sec }].len();
        while i < bound(sec) {
            let line = *buffer.next().ok_or(Wire30Stop::LineBuffer)?;
            let l = &map.linedefs()[usize::from(line)];
            i += 1;
            if l.flags & ML_TWOSIDED == 0 {
                continue;
            }
            let side = |k: usize| {
                l.sides[k]
                    .map(|s| usize::from(map.sidedefs()[usize::from(s)].sector))
                    .ok_or(GeometryError::InvalidReference)
            };
            let front_is_own = side(0)? == own;
            sec = side(usize::from(front_is_own))?;
            if self.surrounding().own(sec as u16)?.floor == dest {
                model = Some(sec);
                // The planted `lacbreak` fault drops the first branch's break.
                if !(front_is_own && planted(Fault::Lacbreak)) {
                    break;
                }
            }
        }
        Ok(model)
    }

    /// `raiseToTexture`'s `minsize` (p_floor.c:374-395): from `MAXINT`, the
    /// smallest `textureheight` of both sides' bottom textures over the sector's
    /// two-sided lines; `-` is texture 0, which counts (`>= 0`, Q-p_floor-385).
    /// Ruling D2: a bottom texture of the switch list whose pair has another
    /// height refuses the tic ([`Wire30Stop::SwitchTexture`]): a switch on that
    /// side would have changed it (p_switch.c:224-262), which the simulation does
    /// not track. The list is the registered one (episodes 1 and 2,
    /// p_switch.c:48-80, 107-148), which holds retail's: the game mode is not a
    /// simulation input, so the wider list refuses whenever either mode could
    /// depend on a switch.
    fn shortest_lower(&self, sector: u16) -> Result<i32, SimError> {
        let map = self.world.map();
        let table = self
            .world
            .texture_heights
            .as_deref()
            .ok_or(MapSpawnError::Context)?;
        let lists = self
            .world
            .sector_lines
            .as_ref()
            .ok_or(MapSpawnError::Context)?;
        let height = |t: usize| i32::from(table[t].1) * 65536;
        let pairs = crate::mover_rules::EPISODE1_SWITCHES
            .iter()
            .chain(&crate::mover_rules::LATER_EPISODE_SWITCHES[..10])
            .map(|[a, b]| (texture_number(table, a), texture_number(table, b)));
        let mut minsize = if planted(Fault::Maxint30) {
            64 * 65536
        } else {
            MAXINT
        };
        let own = lists
            .get(usize::from(sector))
            .ok_or(GeometryError::InvalidReference)?;
        for &line in own {
            let l = &map.linedefs()[usize::from(line)];
            if l.flags & ML_TWOSIDED == 0 {
                continue;
            }
            for k in 0..2 {
                // The planted `side1` fault reads side 0 twice.
                let k = if planted(Fault::Side1) { 0 } else { k };
                let side = l.sides[k].ok_or(GeometryError::InvalidReference)?;
                let name = map.sidedefs()[usize::from(side)].textures[1];
                let t = texture_number(table, name.as_bytes()).ok_or(Wire30Stop::UnknownTexture)?;
                for (a, b) in pairs.clone() {
                    if [a, b].contains(&Some(t))
                        && a.zip(b).is_none_or(|(a, b)| height(a) != height(b))
                    {
                        return Err(Wire30Stop::SwitchTexture.into());
                    }
                }
                // The planted `tex0` fault skips texture 0.
                if !(t == 0 && planted(Fault::Tex0)) {
                    minsize = minsize.min(height(t));
                }
            }
        }
        Ok(minsize)
    }
}

/// `T_MoveFloor`'s end of a lowering `lowerAndChange` floor (p_floor.c:236-245):
/// the sector takes `newspecial` and `texture`. Without a model `newspecial` was
/// never written, so the tic is refused ([`Wire30Stop::NoModel`], ruling K6,
/// Q-p_floor-242b) at the tic the original reads it.
pub(crate) fn lower_and_change_end(
    host: &mut PlaneHost<'_, '_>,
    floor: FloorMove,
) -> Result<(), SimError> {
    if floor.newspecial == NO_MODEL {
        return Err(Wire30Stop::NoModel.into());
    }
    let s = host
        .specials
        .as_deref_mut()
        .ok_or(MapSpawnError::Context)?
        .get_mut(usize::from(floor.sector))
        .ok_or(GeometryError::InvalidReference)?;
    s.special = floor.newspecial;
    s.floorpic = floor.texture;
    Ok(())
}

#[cfg(test)]
#[path = "episode2_floors_tests.rs"]
mod tests;
