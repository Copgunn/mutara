//! `A_BossDeath` under wire 24 (`PlayerMonstersEpisode1V2`, M4b step 5; decision
//! I9): p_enemy.c:1609–1757 for the registered/retail branch, episode 1.
//!
//! The action runs on the Baron's entry into `S_BOSS_DIE7` (info.c:684; tics −1,
//! so once per corpse). The source's checks, in order, as they apply to the only
//! type and episode wire 24 admits:
//!
//! 1. `gamemode == commercial` is false (the genuine engine runs the four-episode
//!    `DOOM.WAD` as registered; M4b note §7); `switch (gameepisode)` case 1:
//!    `gamemap != 8` returns, then `mo->type != MT_BRUISER` returns
//!    (p_enemy.c:1629–1635). Only the Baron's `S_BOSS_DIE7` names the action, so
//!    the type test cannot fail for an admitted actor.
//! 2. The first player in game with `players[i].health > 0` (the `player_t`
//!    health, p_enemy.c:1683–1688); none returns.
//! 3. A walk of the whole thinker list for another mobj of the same type with
//!    `health > 0` (p_enemy.c:1692–1705; removed thinkers skipped); one returns.
//!    The walk has no side effect, so only its answer matters.
//! 4. `junk.tag = 666; EV_DoFloor (&junk, lowerFloorToLowest); return;`
//!    (p_enemy.c:1729–1734): never `G_ExitLevel` on episode 1.
//!
//! The work is bounded by the actor store (one read per live actor) and the
//! sectors tagged 666 (one floor each, in the sector-thinker class the Episode 1
//! policy already sizes for one mover per sector). A refusal latches its error and
//! the staged tic is discarded, as for every other mid-tic refusal.
//!
//! Under the Episode 2 monster policy the action reads the episode
//! ([`episode_rule`]): the Baron's rule on episode 1 and the Cyberdemon's on
//! episode 2, whose last step is `G_ExitLevel` (p_enemy.c:1627-1643, 1755).
use crate::lifecycle::{ActorAccess, LifeHost};
use crate::{
    ActorId, Event, MoverEvent, PlayerBodyError, SimError, StoreError, identity::OriginalActorType,
};

/// The map of the boss death: episode 1's last Baron lowers the tag-666
/// floor there (p_enemy.c:1630), episode 2's last Cyberdemon ends the level
/// there (p_enemy.c:1638).
pub(crate) const BOSS_MAP: u8 = 8;

/// What one `A_BossDeath` call did (mover sub-tag 17: 0 to 3 from DSIM40,
/// 4 and 5 in DSIM48 only).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Outcome {
    /// `gamemap != 8`.
    NotBossMap = 0,
    /// No player in game has `health > 0`.
    NoLivePlayer = 1,
    /// Another thing of the dying boss's type in the thinker list has
    /// `health > 0` (p_enemy.c:1692-1705).
    OtherBossAlive = 2,
    /// The tag-666 `EV_DoFloor (lowerFloorToLowest)` call was made.
    FloorCalled = 3,
    /// The type is not the episode's boss (p_enemy.c:1633-1634, 1641-1642).
    NotBossType = 4,
    /// `G_ExitLevel` was called (p_enemy.c:1755).
    ExitCalled = 5,
}

/// `A_BossDeath` (wire 24). Any refusal is latched and discards the staged tic.
pub(crate) fn boss_death<A: ActorAccess>(h: &mut LifeHost<'_, A>, id: ActorId) {
    if let Err(error) = boss_death_checked(h, id) {
        if !h.sight_failed() {
            h.fail_sight(error);
        }
    }
}

fn boss_death_checked<A: ActorAccess>(
    h: &mut LifeHost<'_, A>,
    id: ActorId,
) -> Result<Outcome, SimError> {
    let player = h.player.as_deref().ok_or(PlayerBodyError::Profile)?;
    if !player.policy.has_boss_death() {
        return Err(PlayerBodyError::Unsupported.into());
    }
    if player.policy.has_episode2_monsters() {
        let health = player.health;
        return episode_rule(h, id, health);
    }
    let map = h.world.map_number.ok_or(PlayerBodyError::Profile)?;
    let life = h
        .access
        .get(id)
        .and_then(crate::Actor::life)
        .ok_or(PlayerBodyError::Invariant)?;
    let ty = life.actor_type;
    if ty.0 != OriginalActorType::MT_BRUISER.ordinal() {
        // Only `S_BOSS_DIE7` names the action among the admitted types.
        return Err(PlayerBodyError::Unsupported.into());
    }
    let health = player.health;
    let outcome = decide(map, health, || other_alive(h, id, ty))?;
    if outcome == Outcome::FloorCalled {
        let listener = h.listener();
        let store = h.access.movers().ok_or(StoreError::UnsupportedThinker)?;
        let mut starter = crate::movers::Starter {
            world: h.world,
            sectors: h.sectors,
            store,
            events: &mut *h.events,
            specials: None,
            player: None,
            listener,
        };
        starter.boss_floor()?;
    }
    h.events.push(Event::Mover(MoverEvent::BossDeath {
        actor: id,
        outcome: outcome as u8,
    }));
    Ok(outcome)
}

/// `A_BossDeath` under the Episode 2 monster policy, `player_health` being the
/// player's `health` when the action runs (p_enemy.c:1683-1684). The first
/// `switch (gameepisode)` names the boss and its map (p_enemy.c:1627-1643):
/// the Baron on episode 1 and the Cyberdemon on episode 2, both on map 8 (the
/// policy admits no other episode). Then a live player (1682-1688) and no other
/// live mobj of the dying one's type (1692-1705). The second switch acts on the
/// episode (1729-1755): episode 1 lowers the tag-666 floor and returns, episode
/// 2 falls through to `G_ExitLevel` (g_game.c:1002-1006), recorded as the
/// tic's exit before the action's own record. The game mode is registered or
/// retail, never commercial, so the tests at p_enemy.c:1616 and 1708 take the
/// other branch in both.
fn episode_rule<A: ActorAccess>(
    h: &mut LifeHost<'_, A>,
    id: ActorId,
    player_health: i32,
) -> Result<Outcome, SimError> {
    let episode = h.world.episode.ok_or(PlayerBodyError::Profile)?;
    let map = h.world.map_number.ok_or(PlayerBodyError::Profile)?;
    let ty = h
        .access
        .get(id)
        .and_then(crate::Actor::life)
        .ok_or(PlayerBodyError::Invariant)?
        .actor_type;
    // The first switch's episode; `bossswap` reads the other one (p_enemy.c:1627).
    let rule = episode;
    #[cfg(test)]
    let rule = if crate::floating::planted(crate::floating::Fault::Bossswap) {
        3 - episode
    } else {
        rule
    };
    let boss = match rule {
        1 => OriginalActorType::MT_BRUISER,
        2 => OriginalActorType::MT_CYBORG,
        _ => return Err(PlayerBodyError::Profile.into()),
    };
    #[cfg(test)]
    let boss = if rule == 2 && crate::floating::planted(crate::floating::Fault::Bossmap) {
        OriginalActorType::MT_BRUISER
    } else {
        boss
    };
    let map_test = map != BOSS_MAP;
    #[cfg(test)]
    let map_test =
        map_test && !(rule == 2 && crate::floating::planted(crate::floating::Fault::Bossany));
    let live = player_health > 0;
    #[cfg(test)]
    let live = live || crate::floating::planted(crate::floating::Fault::Bossalive);
    let outcome = if map_test {
        Outcome::NotBossMap
    } else if ty.0 != boss.ordinal() {
        Outcome::NotBossType
    } else if !live {
        Outcome::NoLivePlayer
    } else if other_boss_alive(h, id, ty)? {
        Outcome::OtherBossAlive
    } else if episode == 1 {
        let listener = h.listener();
        let store = h.access.movers().ok_or(StoreError::UnsupportedThinker)?;
        let mut starter = crate::movers::Starter {
            world: h.world,
            sectors: h.sectors,
            store,
            events: &mut *h.events,
            specials: None,
            player: None,
            listener,
        };
        starter.boss_floor()?;
        Outcome::FloorCalled
    } else {
        h.events
            .push(Event::Mover(MoverEvent::Exit { secret: false }));
        Outcome::ExitCalled
    };
    h.events.push(Event::Mover(MoverEvent::BossDeath {
        actor: id,
        outcome: outcome as u8,
    }));
    Ok(outcome)
}

/// [`other_alive`] with the two test faults of the walk: `bossnone` never finds
/// another boss and `bosscorpse` counts one with health above -10000
/// (p_enemy.c:1700).
fn other_boss_alive<A: ActorAccess>(
    h: &LifeHost<'_, A>,
    id: ActorId,
    ty: crate::ActorTypeId,
) -> Result<bool, SimError> {
    #[cfg(test)]
    {
        use crate::floating::{Fault, planted};
        if planted(Fault::Bossnone) {
            return Ok(false);
        }
        if planted(Fault::Bosscorpse) {
            let order = h
                .access
                .live_order()
                .ok_or(StoreError::UnsupportedThinker)?;
            return Ok(order.into_iter().any(|other| {
                other != id
                    && h.access
                        .get(other)
                        .and_then(crate::Actor::life)
                        .is_some_and(|l| l.actor_type == ty && l.health > -10_000)
            }));
        }
    }
    other_alive(h, id, ty)
}

/// The source's checks in order (p_enemy.c:1629–1705): the map, then the live
/// player (`players[0].health`), then the thinker walk, run only when the first
/// two pass, as the source returns before it.
fn decide(
    map: u8,
    player_health: i32,
    other_alive: impl FnOnce() -> Result<bool, SimError>,
) -> Result<Outcome, SimError> {
    Ok(if map != BOSS_MAP {
        Outcome::NotBossMap
    } else if player_health <= 0 {
        Outcome::NoLivePlayer
    } else if other_alive()? {
        Outcome::OtherBossAlive
    } else {
        Outcome::FloorCalled
    })
}

/// Whether a mobj other than `id` of type `ty` with `health > 0` is in the
/// thinker list (p_enemy.c:1692–1705): the nonpending actors in thinker order, as
/// a removed thinker's function is −1 (p_tick.c:83) and fails the
/// `P_MobjThinker` test.
fn other_alive<A: ActorAccess>(
    h: &LifeHost<'_, A>,
    id: ActorId,
    ty: crate::ActorTypeId,
) -> Result<bool, SimError> {
    let order = h
        .access
        .live_order()
        .ok_or(StoreError::UnsupportedThinker)?;
    Ok(order.into_iter().any(|other| {
        other != id
            && h.access
                .get(other)
                .and_then(crate::Actor::life)
                .is_some_and(|l| l.actor_type == ty && l.health > 0)
    }))
}

#[cfg(test)]
#[path = "baron_tests.rs"]
mod tests;
