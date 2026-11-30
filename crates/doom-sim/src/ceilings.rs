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
use doom_types::Fixed;

/// `ceiling_e` (p_spec.h:480-488) of the admitted crushers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CeilingKind {
    /// `crushAndRaise` (3): WR 73; speed 1, 1/8 after a crushed step.
    CrushAndRaise = 3,
    /// `fastCrushAndRaise` (4): WR 77; speed 2.
    FastCrushAndRaise = 4,
}

/// `ceiling_t` (p_spec.h:491-511).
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
    /// The `activeceilings` index, or 255 for none.
    pub active_slot: u8,
}
