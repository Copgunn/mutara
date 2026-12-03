//! The Episode 2 monsters: the Cacodemon, the Lost Soul and the Cyberdemon with
//! their missiles, and the episode number they bring into the simulation
//! (`OriginalExecutionProfile::PlayerMonstersEpisode2V3`).
//!
//! The episode is `gameepisode`, which `G_InitNew` stores (g_game.c:1448) and no
//! level changes (only `G_DoLoadGame` writes it too, 1221); play code reads it
//! in `A_BossDeath` alone (p_enemy.c:1627, 1729). The policy admits episodes 1 and 2 ([`EPISODES`]); `G_InitNew` clamps
//! wider (g_game.c:1386-1402), and the constructor refuses the rest
//! (`LevelStartError::Episode`).
//!
//! The Cacodemon is built (`A_HeadAttack`, p_enemy.c:950-967, and its
//! `MT_HEADSHOT`; it floats, crate::floating), and the Lost Soul
//! (`A_SkullAttack`, p_enemy.c:1419-1442, and its charge, crate::skull). Until
//! the Cyberdemon is built, what it would do is refused with the state kept
//! ([`MonsterPending`]): its map thing refuses the load in lump order, as
//! `P_LoadThings` spawns them (p_setup.c:301-345), and `A_BossDeath` refuses
//! under an episode other than 1, whose rule (p_enemy.c:1636-1643, 1755) is not
//! built yet. The Cyberdemon's `MT_ROCKET` (`A_CyberAttack`, p_enemy.c:975) is
//! spawned by its monster alone, so the load refusal covers it.

use crate::Skill;
use crate::episode1::Episode1Bounds;
use crate::identity::{OriginalActorType, OriginalState};

/// The episodes the policy admits: `gameepisode` 1 or 2 (g_game.c:1448).
pub(crate) const EPISODES: [u8; 2] = [1, 2];

/// The doomednums of the monsters not built yet (info.c: `MT_CYBORG` 16).
const MONSTER_DOOMEDNUMS: [i16; 1] = [16];

/// Something the original does under the Episode 2 monster policy that the
/// simulation does not build yet; no state is advanced.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum MonsterPending {
    /// A map thing of a monster not built yet (its doomednum: 16 the
    /// Cyberdemon), refused at the load in lump order.
    Thing(i16),
    /// A charging Lost Soul whose box overlaps a thing `PIT_CheckThing` would
    /// slam when a moving plane clips it: `P_ThingHeightClip`'s
    /// `P_CheckPosition` (p_map.c:536) runs the slam (274-287), whose state
    /// entry may run `A_Chase` and its `P_TryMove`, which overwrites the
    /// `tmfloorz` and `tmceilingz` the clip then reads (538-539).
    ClipSlam,
    /// `A_BossDeath` under an episode other than 1 (p_enemy.c:1636-1643, 1755).
    BossDeath {
        /// The run's `gameepisode`.
        episode: u8,
    },
}

/// Whether a map thing's doomednum is a monster not built yet.
pub(crate) fn pending_thing(kind: i16) -> bool {
    MONSTER_DOOMEDNUMS.contains(&kind)
}

/// The four actor types the DSIM48 reader admits beyond DSIM47's: the three
/// monsters and the Cacodemon's missile (info.c:1472, 1576, 1654, 1940).
const READER_TYPES: [OriginalActorType; 4] = [
    OriginalActorType::MT_HEAD,
    OriginalActorType::MT_SKULL,
    OriginalActorType::MT_CYBORG,
    OriginalActorType::MT_HEADSHOT,
];

/// Whether the DSIM48 reader admits an actor of type `ty` in `state` (`None`
/// for no state): one of [`READER_TYPES`] in a state its mobjinfo record
/// reaches, following `nextstate` from the spawn, see, pain, melee, missile,
/// death and extreme-death states (info.c; only the Arch-vile's `A_VileChase`
/// enters a `raisestate`, p_enemy.c:1213), or one of the three monsters in
/// `S_GIBS`: `PIT_ChangeSector` crunches any thing with health at most 0 that
/// does not fit after a sector moved to giblets (p_map.c:1261-1275), and the
/// monsters are shootable, so they can die. The giblets' dimensions (height
/// and radius 0, `MF_SOLID` clear, health at most 0) are checked for every
/// type by the movers rule of the reader. The other fields of such an actor
/// carry no further rule of their own until its behaviour is built.
pub(crate) fn reader_admits(ty: u16, state: Option<u16>) -> bool {
    let Some(t) = READER_TYPES.into_iter().find(|t| t.ordinal() == ty) else {
        return false;
    };
    if state == Some(OriginalState::S_GIBS.ordinal()) {
        return is_monster(t);
    }
    let s = t.descriptor().states;
    state.is_none_or(|wanted| {
        [
            s.spawn,
            s.see,
            s.pain,
            s.melee,
            s.missile,
            s.death,
            s.extreme_death,
        ]
        .into_iter()
        .any(|root| {
            let mut at = root;
            (0..32).any(|_| {
                let hit = at != OriginalState::S_NULL && at.ordinal() == wanted;
                at = at.descriptor().next;
                hit
            })
        })
    })
}

/// Whether `ty` is one of the three monsters (a damage source the DSIM48 reader
/// admits as the player's `attacker`, p_inter.c:874).
pub(crate) fn is_monster(ty: OriginalActorType) -> bool {
    READER_TYPES[..3].contains(&ty)
}

/// The DSIM48 reader's bounds: `b` with the placed Cacodemons, Lost Souls and
/// Cyberdemons of `records` (`map.things`, ten bytes a record) in `K`, under
/// the same single-player filter (p_mobj.c:740-741) and skill bit (743-751).
/// The Cacodemon and the Cyberdemon carry `MF_COUNTKILL` (info.c:1494, 1676)
/// and `P_SpawnMapThing` counts them in `totalkills` (p_mobj.c:789-790); the
/// Lost Soul does not (info.c:1598), so it is in the roster `K` and not in the
/// total ([`placed_souls`]).
pub(crate) fn with_counted_monsters(
    mut b: Episode1Bounds,
    records: &[u8],
    skill: Skill,
) -> Episode1Bounds {
    let bit = crate::episode1::skill_bit(skill);
    b.monsters += records
        .chunks_exact(10)
        .filter(|r| {
            let (kind, options) = (
                i16::from_le_bytes([r[6], r[7]]),
                u16::from_le_bytes([r[8], r[9]]),
            );
            counted(kind, options, bit)
        })
        .count();
    b
}

/// The simulation's bounds: [`with_counted_monsters`] over the THINGS records
/// the policy loads.
pub(crate) fn with_counted_loaded(
    mut b: Episode1Bounds,
    things: &[doom_map::Thing],
    skill: Skill,
) -> Episode1Bounds {
    let bit = crate::episode1::skill_bit(skill);
    b.monsters += things
        .iter()
        .filter(|t| counted(t.kind, t.options, bit))
        .count();
    b
}

fn counted(kind: i16, options: u16, bit: u16) -> bool {
    matches!(kind, 3005 | 3006 | 16) && options & 16 == 0 && options & bit != 0
}

/// The placed Lost Souls of `records` under the filter of
/// [`with_counted_monsters`]: in `K` but not in `totalkills`, which counts
/// `MF_COUNTKILL` things alone (p_mobj.c:789-790; info.c:1598).
pub(crate) fn placed_souls(records: &[u8], skill: Skill) -> usize {
    let bit = crate::episode1::skill_bit(skill);
    records
        .chunks_exact(10)
        .filter(|r| {
            let options = u16::from_le_bytes([r[8], r[9]]);
            i16::from_le_bytes([r[6], r[7]]) == 3006 && counted(3006, options, bit)
        })
        .count()
}
