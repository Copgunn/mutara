//! Rust-only safety tests of the Episode 2 monster policy's simulation code,
//! not source-equivalence evidence: each pins a rule to the original C it
//! follows (cited) or to a documented contract. The map is the M4a plats room.
use crate::identity::{OriginalActorType as T, OriginalState as S};
use crate::original_registry::{OriginalExecutionProfile as P, OriginalExecutionRegistry as R};
use crate::*;

fn reference(path: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/reference")
            .join(path),
    )
    .expect(path)
}
/// The texture table of the plats room.
fn textures() -> TextureHeights {
    let mut t = vec![
        (*b"AASTINKY", 72),
        (*b"STARTAN3", 128),
        (*b"STARTAN2", 128),
        (*b"PLAT1\0\0\0", 64),
    ];
    for name in lines::switch_pairs(GameMode::Registered).flatten() {
        let mut n = [0; 8];
        n[..name.len()].copy_from_slice(name);
        t.push((n, 128));
    }
    t
}
/// A 16-bit field written over a lump: its name, the byte offset in it and
/// the value.
type Patch = (&'static [u8; 8], usize, i16);
/// The BLOCKMAP origin's x (the header's first field).
fn origin_x(x: i16) -> Patch {
    (b"BLOCKMAP", 0, x)
}
/// The special of linedef `line` (14-byte records, the special at byte 6).
fn line_special(line: usize, special: i16) -> Patch {
    (b"LINEDEFS", 14 * line + 6, special)
}
/// The plats room's WAD with `extra` THINGS records (x, y, angle, type,
/// options) appended to its lump and `patches` written over its lumps.
fn wad(extra: &[[i16; 5]], patches: &[Patch]) -> Vec<u8> {
    wad_renumbered(extra, patches, false)
}
/// Lines 0 and 1 exchanged in a lump: their LINEDEFS records, each seg's
/// linedef (12-byte records, the linedef at byte 6) and each BLOCKMAP list's
/// entries after its leading 0, with line 1 added to every list that lacks it.
/// The leading 0 makes `P_BlockLinesIterator` visit line 0 from every block
/// (p_maputl.c:493); renumbered, the wall that was line 0 is still listed in
/// every block. The lists are written one per cell.
fn renumbered(name: &[u8], lump: Vec<u8>) -> Vec<u8> {
    let word = |l: &[u8], at: usize| i16::from_le_bytes([l[at], l[at + 1]]);
    let swap = |v: i16| match v {
        0 => 1,
        1 => 0,
        v => v,
    };
    match name {
        b"LINEDEFS" => {
            let mut lump = lump;
            let (a, b) = lump.split_at_mut(14);
            a.swap_with_slice(&mut b[..14]);
            lump
        }
        b"SEGS\0\0\0\0" => {
            let mut lump = lump;
            for seg in lump.chunks_exact_mut(12) {
                let v = swap(word(seg, 6));
                seg[6..8].copy_from_slice(&v.to_le_bytes());
            }
            lump
        }
        b"BLOCKMAP" => {
            let cells = (word(&lump, 4) as usize) * (word(&lump, 6) as usize);
            let mut lists = Vec::new();
            for cell in 0..cells {
                let mut at = 2 * (word(&lump, 8 + 2 * cell) as u16 as usize) + 2;
                let mut list = vec![0_i16];
                while word(&lump, at) != -1 {
                    list.push(swap(word(&lump, at)));
                    at += 2;
                }
                if !list[1..].contains(&1) {
                    list.insert(1, 1);
                }
                list.push(-1);
                lists.push(list);
            }
            let mut words: Vec<i16> = (0..4).map(|i| word(&lump, 2 * i)).collect();
            let mut next = 4 + cells;
            for list in &lists {
                words.push(i16::try_from(next).expect("a small blockmap"));
                next += list.len();
            }
            words.extend(lists.into_iter().flatten());
            words.iter().flat_map(|w| w.to_le_bytes()).collect()
        }
        _ => lump,
    }
}
/// [`wad`], with lines 0 and 1 exchanged when `swap` holds (before the
/// patches are written).
fn wad_renumbered(extra: &[[i16; 5]], patches: &[Patch], swap: bool) -> Vec<u8> {
    let bytes = reference("m4a_wads/plats.wad");
    let u32at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let (count, directory) = (u32at(4), u32at(8));
    let mut out = bytes[..12].to_vec();
    let mut entries = Vec::new();
    for i in 0..count {
        let at = directory + 16 * i;
        let name = &bytes[at + 8..at + 16];
        let offset = out.len();
        let mut lump = bytes[u32at(at)..u32at(at) + u32at(at + 4)].to_vec();
        if name == b"THINGS\0\0" {
            lump.extend(extra.iter().flatten().flat_map(|v| v.to_le_bytes()));
        }
        if swap {
            lump = renumbered(name, lump);
        }
        for (patched, at_byte, value) in patches {
            if name == *patched {
                lump[*at_byte..at_byte + 2].copy_from_slice(&value.to_le_bytes());
            }
        }
        out.extend(lump);
        entries.extend((offset as u32).to_le_bytes());
        entries.extend(((out.len() - offset) as u32).to_le_bytes());
        entries.extend_from_slice(name);
    }
    let directory = out.len() as u32;
    out[8..12].copy_from_slice(&directory.to_le_bytes());
    out.extend(entries);
    out
}
fn map_of(bytes: &[u8]) -> doom_map::Map {
    let wad = doom_wad::Wad::parse(bytes, doom_wad::Limits::default()).expect("wad");
    doom_map::Map::from_wad(&wad, "E1M1", doom_map::MapLimits::default()).expect("map")
}
/// The plats room (with `extra` things) as map 1 of episode 2 under the
/// Episode 2 monster policy, skill 3.
fn level(extra: &[[i16; 5]]) -> Simulation {
    level_patched(extra, &[])
}
/// [`level`] with `patches` written over the WAD's lumps.
fn level_patched(extra: &[[i16; 5]], patches: &[Patch]) -> Simulation {
    level_of(map_of(&wad(extra, patches)))
}
/// `map` as map 1 of episode 2 under the Episode 2 monster policy, skill 3.
fn level_of(map: doom_map::Map) -> Simulation {
    Simulation::original_player_episode2_v3_level_at(
        map,
        2,
        1,
        Skill::Medium,
        GameParameters::default(),
        textures(),
        GameMode::Registered,
        MapContextOptions::default(),
        LevelStart::NewGame,
        0,
    )
    .expect("loads")
}
/// The live actors of type `ty`, in thinker order.
fn all_of(s: &Simulation, ty: T) -> Vec<ActorId> {
    s.actors
        .order()
        .filter(|id| {
            s.actor(*id)
                .and_then(|a| a.life)
                .is_some_and(|l| l.actor_type.0 == ty.ordinal())
        })
        .collect()
}
fn first_of(s: &Simulation, ty: T) -> ActorId {
    *all_of(s, ty).first().expect("the actor")
}
fn last_of(s: &Simulation, ty: T) -> ActorId {
    *all_of(s, ty).last().expect("the actor")
}
fn units(v: i16) -> Fixed {
    Fixed::from_map_units(v)
}
fn state(s: S) -> StateId {
    StateId(s.ordinal())
}
/// The genuine registry of the Episode 2 monster policy.
fn genuine() -> ActorRegistry {
    R::new(P::PlayerMonstersEpisode2V3)
        .expect("the monster policy's package")
        .registry()
        .clone()
}
/// The original action of `s` in `registry`.
fn action_of(registry: &ActorRegistry, s: S) -> ActionId {
    match registry.states()[usize::from(s.ordinal())].action {
        ActorAction::Original(a) => a,
        _ => panic!("{s:?} has no original action"),
    }
}

/// The Cyberdemon's closure admits `A_FaceTarget` and its own callbacks at the
/// states that name them (info.c:820-821) and refuses `A_HeadAttack`, which only
/// the Cacodemon's `S_HEAD_ATK3` names (info.c:642): an unsupported action is
/// refused explicitly, never run as a no-op.
#[test]
fn the_cyberdemon_closure_refuses_the_cacodemons_callback() {
    let g = genuine();
    assert_eq!(g.validate_state_cyborg(state(S::S_CYBER_ATK1)), Ok(()));
    assert_eq!(
        g.validate_state_cyborg(state(S::S_HEAD_ATK3)),
        Err(ActorError::UnsupportedAction(action_of(&g, S::S_HEAD_ATK3)))
    );
}

/// The shared closure of the other monsters refuses `A_CyberAttack`, which
/// only the Cyberdemon's attack states name (info.c:821).
#[test]
fn the_shared_monster_closure_refuses_the_cyberdemons_attack() {
    let g = genuine();
    assert_eq!(
        g.validate_state_original_monsters(state(S::S_CYBER_ATK2)),
        Err(ActorError::UnsupportedAction(action_of(
            &g,
            S::S_CYBER_ATK2
        )))
    );
}

/// `A_BossDeath`, `A_HeadAttack` and `A_SkullAttack` are each admitted at the
/// one state of the shared closure that names it (info.c:684, 642, 726) and
/// refused at another: a registry with the callback moved one state earlier
/// (`S_BOSS_DIE6`, `S_HEAD_ATK2`, `S_SKULL_ATK1`, info.c:683, 641, 725) is
/// refused with the moved action.
#[test]
fn each_own_callback_is_admitted_only_at_the_state_that_names_it() {
    let g = genuine();
    for (own, earlier) in [
        (S::S_BOSS_DIE7, S::S_BOSS_DIE6),
        (S::S_HEAD_ATK3, S::S_HEAD_ATK2),
        (S::S_SKULL_ATK2, S::S_SKULL_ATK1),
    ] {
        assert_eq!(
            g.validate_state_original_monsters(state(earlier)),
            Ok(()),
            "{earlier:?}"
        );
        let mut states = g.states().to_vec();
        states[usize::from(earlier.ordinal())].action = ActorAction::Original(action_of(&g, own));
        let moved = ActorRegistry::new(states, g.types().to_vec()).expect("builds");
        assert_eq!(
            moved.validate_state_original_monsters(state(earlier)),
            Err(ActorError::UnsupportedAction(action_of(&g, own))),
            "{own:?} at {earlier:?}"
        );
    }
}

/// The Cacodemon's ball, 8 units tall (info.c:1958), is refused with
/// `ActorError::Dimensions` where no sector is at least that tall and admitted
/// where one is (each type's height is admitted against the map's sectors when
/// its first thing spawns; ROADMAP's stricter load rules).
#[test]
fn the_cacodemon_ball_is_refused_where_no_sector_is_tall_enough() {
    let g = genuine();
    let s = level(&[]);
    let ball = ActorTypeId(T::MT_HEADSHOT.ordinal());
    let with_gap = |gap: i16| -> Vec<SectorState> {
        s.dimension_sectors()
            .iter()
            .map(|x| SectorState {
                floor: x.floor,
                ceiling: x.floor + units(gap),
            })
            .collect()
    };
    assert_eq!(g.validate_type_original(ball, &with_gap(8)), Ok(()));
    assert_eq!(
        g.validate_type_original(ball, &with_gap(7)),
        Err(ActorError::Dimensions)
    );
}

/// A monster type of radius 0 is admitted: `P_SpawnMobj` takes any radius from
/// its mobjinfo record (p_mobj.c:498); the admission bounds it above only, by
/// `MAXRADIUS` (p_local.h:51).
#[test]
fn a_monster_type_of_radius_zero_is_admitted() {
    let g = genuine();
    let s = level(&[]);
    let head = ActorTypeId(T::MT_HEAD.ordinal());
    let mut types = g.types().to_vec();
    types[usize::from(head.0)].properties[16] = 0;
    let thin = ActorRegistry::new(g.states().to_vec(), types).expect("builds");
    assert_eq!(
        thin.validate_type_original(head, s.dimension_sectors()),
        Ok(())
    );
}

/// The Lost Soul of a plats room with one placed at (64, 0), charging.
fn charging_soul() -> Actor {
    let s = level(&[[64, 0, 0, 3006, 7]]);
    let mut soul = *s.actor(first_of(&s, T::MT_SKULL)).unwrap();
    soul.life.as_mut().unwrap().flags |= crate::original_player::MF_SKULLFLY;
    soul.floor = Fixed::ZERO;
    soul.ceiling = units(128);
    soul
}

/// `P_MobjThinker` runs `P_ZMovement` for a thing off its floor or with
/// vertical momentum (p_mobj.c:428-431): a charging thing above its floor
/// without momentum and past its ceiling is put under it (p_mobj.c:328-335);
/// one resting on its floor without momentum is not moved.
#[test]
fn a_charging_thing_off_its_floor_runs_p_zmovement() {
    let mut soul = charging_soul();
    soul.z = units(100);
    soul.momz = Fixed::ZERO;
    assert!(crate::skull::move_z(&mut soul).is_some());
    assert_eq!(soul.z, units(128) - soul.spec.height);
    let mut resting = charging_soul();
    resting.z = resting.floor;
    resting.momz = Fixed::ZERO;
    assert!(crate::skull::move_z(&mut resting).is_none());
    assert_eq!(resting.z, resting.floor);
}

/// `P_ZMovement`'s gravity for a thing without `MF_NOGRAVITY` in the air
/// (p_mobj.c:320-326): `momz` becomes `-GRAVITY*2` from 0, else drops by
/// `GRAVITY`. The input is outside play (the Lost Soul, the one charging type,
/// has `MF_NOGRAVITY`, info.c:1598); the rule is the C's for every thing.
#[test]
fn a_charging_thing_with_gravity_falls_as_p_zmovement_says() {
    let mut soul = charging_soul();
    soul.gravity = Gravity::Normal;
    soul.z = units(40);
    soul.momz = Fixed::ZERO;
    crate::skull::move_z(&mut soul);
    assert_eq!(soul.momz, -units(2));
    let mut moving = charging_soul();
    moving.gravity = Gravity::Normal;
    moving.z = units(40);
    moving.momz = units(3);
    crate::skull::move_z(&mut moving);
    assert_eq!(moving.z, units(43));
    assert_eq!(moving.momz, units(2));
}

/// A charging thing whose top meets its ceiling exactly has not hit it
/// (`>`, p_mobj.c:328): its `momz` is not negated (p_mobj.c:337-340).
#[test]
fn a_charging_thing_touching_its_ceiling_exactly_keeps_its_momentum() {
    let mut soul = charging_soul();
    soul.gravity = Gravity::None;
    soul.z = units(128) - soul.spec.height + units(2);
    soul.momz = -units(2);
    let event = crate::skull::move_z(&mut soul).expect("moved");
    assert_eq!(soul.z + soul.spec.height, units(128));
    assert_eq!(soul.momz, -units(2));
    assert!(!event.ceiling_contact);
}

/// The slam's candidate and its overlap: `PIT_CheckThing` passes over a thing
/// with none of `MF_SOLID`, `MF_SPECIAL` and `MF_SHOOTABLE` (p_map.c:258-259)
/// and over one whose centre is `blockdist` or more away on either axis
/// (p_map.c:261-268).
#[test]
fn the_slam_takes_a_solid_special_or_shootable_thing_strictly_overlapping() {
    let s = level(&[[64, 0, 0, 3006, 7], [192, 0, 0, 3004, 7]]);
    let id = first_of(&s, T::MT_SKULL);
    let soul = *s.actor(id).unwrap();
    let other = last_of(&s, T::MT_POSSESSED);
    let base = *s.actor(other).unwrap();
    let target = soul.spec.position;
    let blockdist = base.spec.radius + soul.spec.radius;
    let victim = |flags: u32, offset: [Fixed; 2]| {
        let mut thing = base;
        thing.life.as_mut().unwrap().flags = flags;
        thing.spec.position = [target[0] + offset[0], target[1] + offset[1]];
        let attempt = ActorMoveAttempt {
            target,
            lines: Collision {
                blocked_by: None,
                fits: true,
                candidates: Vec::new(),
            },
            actors: vec![id, other],
            blocked_by_actor: None,
        };
        crate::skull::slam_victim(id, &soul, &attempt, |t| (t == other).then_some(thing))
    };
    let solid = crate::original_player::MF_SOLID;
    let zero = Fixed::ZERO;
    assert_eq!(victim(0, [zero, zero]), None, "no slammable flag");
    assert_eq!(victim(solid, [zero, zero]), Some(other));
    use crate::{original_player::MF_SHOOTABLE, world_pickups::MF_SPECIAL};
    for flag in [MF_SPECIAL, MF_SHOOTABLE] {
        assert_eq!(victim(flag, [zero, zero]), Some(other), "{flag:#x}");
    }
    let inside = blockdist - Fixed::from_bits(1);
    assert_eq!(victim(solid, [inside, zero]), Some(other));
    assert_eq!(victim(solid, [blockdist, zero]), None, "x at blockdist");
    assert_eq!(victim(solid, [zero, inside]), Some(other));
    assert_eq!(victim(solid, [zero, blockdist]), None, "y at blockdist");
}

/// The level's count of placed Episode 2 monsters follows `P_SpawnMapThing`'s
/// filter (p_mobj.c:740-751): a thing without the skill's bit (2 at skill 3)
/// is not spawned, whatever its other bits.
#[test]
fn a_placed_monster_is_counted_only_with_its_skill_bit() {
    let thing = |kind: i16, options: u16| doom_map::Thing {
        position: doom_map::Vertex { x: 0, y: 0 },
        angle: 0,
        kind,
        options,
    };
    let count = |things: &[doom_map::Thing]| {
        crate::episode2_monsters::with_counted_loaded(
            crate::episode1::Episode1Bounds::default(),
            things,
            Skill::Medium,
        )
        .monsters
    };
    assert_eq!(count(&[thing(3005, 0)]), 0);
    assert_eq!(count(&[thing(3006, 4)]), 0);
    assert_eq!(count(&[thing(16, 1 | 4 | 8)]), 0);
    assert_eq!(count(&[thing(3005, 2), thing(3006, 6), thing(16, 7)]), 3);
    assert_eq!(count(&[thing(3005, 2 | 16)]), 0, "multiplayer only");
}

/// `P_GroupLines`' sector block boxes (p_setup.c:559-574): `MAXRADIUS` added
/// above and right and taken off below and left, then clamped to the
/// BLOCKMAP. Sector 1 of the plats room (x -512..-416, y 256..352; BLOCKMAP
/// origin (-640, -272), 11 by 5 cells) spans rows (256+272-32)>>7 = 3 to
/// (352+272+32)>>7 = 5, clamped to 4, and columns (-512+640-32)>>7 = 0 to
/// (-416+640+32)>>7 = 2; with the origin's x at -736,
/// sector 0's right edge (640) reaches column (640+736+32)>>7 = 11, clamped
/// to 10.
#[test]
fn the_sector_block_boxes_widen_by_maxradius_and_clamp_to_the_blockmap() {
    let boxes = crate::multisector::sector_block_boxes(&map_of(&wad(&[], &[]))).expect("boxes");
    let one = boxes[1].expect("sector 1's box");
    assert_eq!((one.top, one.bottom, one.left, one.right), (4, 3, 0, 2));
    let shifted = crate::multisector::sector_block_boxes(&map_of(&wad(&[], &[origin_x(-736)])))
        .expect("boxes");
    assert_eq!(shifted[0].expect("sector 0's box").right, 10);
}

/// `P_TryMove`'s dropoff test refuses a walker only when `tmfloorz -
/// tmdropoffz` is above 24 units (p_map.c:481-483): a zombieman in sector 0
/// (floor 0) stepping onto line 1 with sector 1's floor at 24 straddles a
/// dropoff of exactly 24 and is allowed; at 25 the step itself is too high
/// (p_map.c:477-478).
#[test]
fn a_dropoff_of_exactly_24_units_is_allowed() {
    let mut s = level(&[[-464, 232, 90, 3004, 7]]);
    let id = last_of(&s, T::MT_POSSESSED);
    let attempt = |s: &Simulation| {
        let actor = *s.actor(id).unwrap();
        let writes = crate::staging::StagedWrites::default();
        let target = [actor.spec.position[0], actor.spec.position[1] + units(8)];
        crate::multisector::check_move(
            (&s.world, writes.view(&s.sectors, &s.line_specials)),
            id,
            &actor,
            target,
            &s.spatial,
            &|t| s.actor(t).copied(),
            false,
        )
    };
    s.sectors[1].floor = units(24);
    let a = attempt(&s);
    assert_eq!((a.floor, a.dropoff), (units(24), Fixed::ZERO));
    assert_eq!(a.failure, crate::multisector::MoveFailure::None);
    s.sectors[1].floor = units(25);
    assert_eq!(attempt(&s).failure, crate::multisector::MoveFailure::Step);
}

/// `s0` entered by the first thing of type `attacker` (one of `kind`
/// placed at (64, 0)) whose target is a zombieman placed at (128, 64), removed
/// and freed by the tic before; `Err` if the entry panicked.
fn entered_with_a_freed_target(kind: i16, attacker: T, s0: S) -> Result<Result<(), SimError>, ()> {
    let mut s = level(&[[64, 0, 0, kind, 7], [128, 64, 0, 3004, 7]]);
    let victim = last_of(&s, T::MT_POSSESSED);
    let attacker = first_of(&s, attacker);
    assert_ne!(attacker, victim);
    s.mark_remove(victim).expect("removed");
    s.advance([TicCommand::default(); 4]).expect("a tic");
    assert!(s.actor(victim).is_none(), "freed");
    s.actors
        .get_mut(attacker)
        .and_then(|a| a.life.as_mut())
        .expect("the attacker")
        .target = Some(victim);
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        s.checked_demon_operation(|h| h.enter(attacker, state(s0)))
    }))
    .map_err(|_| ())
}

/// Each attack's first read of a target that no longer resolves is refused
/// with `SimError::FreedReadOf(FaceTarget)` under the Episode 2 monster policy
/// (COMPATIBILITY's typed refusals; the original would read a freed mobj):
/// `A_FaceTarget` (p_enemy.c:789-794), `A_PosAttack` (808-811), `A_HeadAttack`
/// (954-957), `A_SkullAttack` (1425-1432) and `A_CPosRefire` (868). The
/// chaingunner never loads under this policy (`P_LoadThings` stops at its
/// record outside commercial mode, p_setup.c:317-337), so a zombieman enters
/// its refire state here: the first read is the same for any thing.
#[test]
fn an_attacks_read_of_a_freed_target_is_refused_with_its_first_read() {
    let refused = Ok(Err(SimError::FreedReadOf(FreedReadKind::FaceTarget)));
    for (kind, attacker, s0) in [
        (3005, T::MT_HEAD, S::S_HEAD_ATK1),
        (3004, T::MT_POSSESSED, S::S_POSS_ATK2),
        (3005, T::MT_HEAD, S::S_HEAD_ATK3),
        (3006, T::MT_SKULL, S::S_SKULL_ATK2),
        (3004, T::MT_POSSESSED, S::S_CPOS_ATK4),
    ] {
        assert_eq!(
            entered_with_a_freed_target(kind, attacker, s0),
            refused,
            "{s0:?}"
        );
    }
}

/// The active player roster starts at `PlayerDemonAcquisitionV1` (profile 5)
/// and the Demon's melee against the player at `PlayerDemonMeleeV1` (6), the
/// Episode 2 monster policy keeping both (COMPATIBILITY's policy table): of the
/// 32 profiles, each is off before its own profile and on from it.
#[test]
fn the_active_roster_and_player_melee_start_at_their_profiles() {
    use crate::player_roster::PerceptionRoster;
    let mut s = level(&[]);
    for p in crate::wire32_reader_mutation_tests::PROFILES {
        s.original_player.as_mut().expect("the player").policy = p;
        assert_eq!(s.uses_active_player_roster(), p.wire_id() >= 5, "{p:?}");
        let melee = PerceptionRoster::OriginalPlayer(p).allows_player_melee();
        assert_eq!(melee, p.wire_id() >= 6, "{p:?}");
    }
}

/// A missile type the policy does not launch (the Arachnotron's plasma) is
/// refused with `ProjectileError::UnsupportedType` before anything is spawned:
/// an unsupported action is refused explicitly.
#[test]
fn a_missile_type_outside_the_policy_is_refused_at_launch() {
    let mut s = level(&[[64, 0, 0, 3005, 7]]);
    let (caco, player) = (first_of(&s, T::MT_HEAD), first_of(&s, T::MT_PLAYER));
    let plasma = ActorTypeId(T::MT_ARACHPLAZ.ordinal());
    let before: Vec<_> = s.actor_order().collect();
    assert_eq!(
        s.checked_demon_operation(|h| crate::projectiles::launch_missile(h, caco, player, plasma)),
        Ok(Err(ProjectileError::UnsupportedType.into()))
    );
    assert_eq!(s.actor_order().collect::<Vec<_>>(), before);
}

/// A state entry admits the Cacodemon's attack state (`A_HeadAttack`,
/// info.c:642) under the Episode 2 monster policy and refuses the Pain
/// Elemental's (`A_PainAttack`, info.c:847), an action the policy does not
/// run.
#[test]
fn state_entry_admits_the_cacodemons_attack_and_refuses_an_unsupported_one() {
    let s = level(&[]);
    assert_eq!(s.validate_entry(state(S::S_HEAD_ATK3)), Ok(()));
    assert!(matches!(
        s.validate_entry(state(S::S_PAIN_ATK4)),
        Err(SimError::Actor(ActorError::UnsupportedAction(_)))
    ));
}

/// `P_Move` blocked with special lines in `spechit` resets `movedir` and uses
/// each (p_enemy.c:310-324); a monster may use only a manual door
/// (p_switch.c:301-318), and a door use returns true (p_switch.c:326-338,
/// 652). A zombieman in sector 0 walking north into line 1, whose back sector's
/// floor is 48 units up (too high a step, p_map.c:477-478), with line 1 given
/// special 1 opens it and the move counts as made; with the scroller's 48,
/// which no thing uses, the move fails.
#[test]
fn a_monster_blocked_by_a_door_line_uses_it_and_by_another_special_does_not() {
    for (special, made) in [(1, true), (48, false)] {
        let mut s = level_patched(&[[-464, 232, 90, 3004, 7]], &[line_special(1, special)]);
        let id = last_of(&s, T::MT_POSSESSED);
        s.actors
            .get_mut(id)
            .and_then(|a| a.life.as_mut())
            .expect("the zombieman")
            .movedir = 2;
        let result = s
            .checked_demon_operation(|h| crate::pursuit::move_actor(h, id))
            .expect("no refusal");
        assert_eq!(result, made, "special {special}");
        assert_eq!(
            s.actor(id).and_then(|a| a.life).map(|l| l.movedir),
            Some(8),
            "movedir reset to DI_NODIR"
        );
    }
}

/// The same door when it is linedef 0: `P_Move` uses every line in `spechit`
/// (p_enemy.c:315-323), line 0 like any other, so the zombieman opens it.
#[test]
fn a_monster_blocked_by_a_door_that_is_line_0_uses_it() {
    let mut s = level_of(map_of(&wad_renumbered(
        &[[-464, 232, 90, 3004, 7]],
        &[line_special(0, 1)],
        true,
    )));
    let id = last_of(&s, T::MT_POSSESSED);
    s.actors
        .get_mut(id)
        .and_then(|a| a.life.as_mut())
        .expect("the zombieman")
        .movedir = 2;
    assert_eq!(
        s.checked_demon_operation(|h| crate::pursuit::move_actor(h, id)),
        Ok(true)
    );
}

/// The options of THINGS record `thing` (10-byte records, the options at
/// byte 8): 0 keeps it off every skill.
fn thing_options(thing: usize, options: i16) -> Patch {
    (b"THINGS\0\0", 10 * thing + 8, options)
}
/// The floor of sector `sector` (26-byte records, the floor at byte 0).
fn sector_floor(sector: usize, floor: i16) -> Patch {
    (b"SECTORS\0", 26 * sector, floor)
}
/// A charging Lost Soul (`A_SkullAttack` entered, p_enemy.c:1419-1442) in sector
/// 1 of the plats room, at height `z`, overlapping a floor lamp (`MT_MISC31`,
/// `MF_SOLID`, radius 16) behind it and pushed 10 units north into the wall
/// (line 27), which blocks it with its momentum zeroed and its charge kept
/// (p_mobj.c:166-189, 201-202); sector 1's own zombieman and clip are taken
/// off the map, and its floor set to `floor` when given. A zombieman in sector
/// 0 blocked at line 1, given the manual door special 1, opens sector 1's door
/// before the tic (p_enemy.c:310-324, p_switch.c:301-338). In the tic the door
/// thinker, the last, moves the ceiling from 128 to the lowest surrounding
/// ceiling less 4, 124, in one step (p_doors.c:497-498,
/// p_floor.c:168-173); `P_ChangeSector`'s clip of the Lost Soul finds the lamp
/// at its position and slams it (p_map.c:274-287 from 536) with no damage (the
/// lamp is not shootable, p_inter.c:787-788) and nothing woken, so the clip
/// takes sector 1's heights (p_map.c:406-407, 539-540). Returns the
/// simulation after the tic and the Lost Soul.
fn slammed_at_the_doors_first_step(z: i16, floor: Option<i16>) -> (Simulation, ActorId) {
    let mut patches = vec![line_special(1, 1), thing_options(1, 0), thing_options(2, 0)];
    patches.extend(floor.map(|f| sector_floor(1, f)));
    let mut s = level_patched(
        &[
            [-464, 232, 90, 3004, 7],
            [-464, 330, 90, 3006, 7],
            [-464, 300, 0, 2028, 7],
        ],
        &patches,
    );
    let opener = last_of(&s, T::MT_POSSESSED);
    let soul = first_of(&s, T::MT_SKULL);
    let player = first_of(&s, T::MT_PLAYER);
    s.actors
        .get_mut(opener)
        .and_then(|a| a.life.as_mut())
        .expect("the zombieman")
        .movedir = 2;
    s.actors
        .get_mut(soul)
        .and_then(|a| a.life.as_mut())
        .expect("the Lost Soul")
        .target = Some(player);
    let opened = s
        .checked_demon_operation(|h| {
            h.enter(soul, state(S::S_SKULL_ATK2));
            crate::pursuit::move_actor(h, opener)
        })
        .expect("no refusal");
    assert!(opened, "the door opened");
    let a = s.actors.get_mut(soul).expect("the Lost Soul");
    assert!(crate::skull::charging(a));
    a.spec.momentum = [Fixed::ZERO, units(10)];
    a.momz = Fixed::ZERO;
    a.z = units(z);
    // Facing north, the player (south-east) is behind it: `A_Look` after the
    // slam finds no one (p_enemy.c:537-551).
    a.spec.angle = 0x4000_0000;
    s.advance([TicCommand::default(); 4]).expect("a tic");
    (s, soul)
}

/// The clip after the slam keeps the thing's `z` unless its top is above the
/// ceiling, then puts it under it (p_map.c:550-551): the Lost Soul at 72, its
/// top at the old ceiling 128, ends at 124 - 56 = 68, its charge ended
/// (p_map.c:281).
#[test]
fn a_slam_in_the_clip_puts_the_charging_thing_under_the_new_ceiling() {
    let (s, soul) = slammed_at_the_doors_first_step(72, None);
    let a = s.actor(soul).expect("the Lost Soul");
    assert!(!crate::skull::charging(a));
    assert_eq!(s.sectors[1].ceiling, units(124));
    assert_eq!(a.z, units(68));
}

/// The clip after the slam fails when the gap is lower than the thing
/// (p_map.c:554): with sector 1's floor at 72 the gap after the door's step is
/// 124 - 72 = 52, under the Lost Soul's 56, so `T_MovePlane` puts the ceiling
/// back at 128 (p_floor.c:174-177).
#[test]
fn a_slam_in_the_clip_that_leaves_no_room_puts_the_ceiling_back() {
    let (s, soul) = slammed_at_the_doors_first_step(72, Some(72));
    assert!(!crate::skull::charging(
        s.actor(soul).expect("the Lost Soul")
    ));
    assert_eq!(s.sectors[1].ceiling, units(128));
}

/// A live monster's target that is neither the player body nor a roster
/// monster is refused by the map preflight with `PerceptionError::Roster`, as
/// `set_actor_target` refuses it (COMPATIBILITY's decoration table: making a
/// decoration a monster's target), even where a removed target is let through
/// to its first read. In Episode 2 the source sets a monster's target to the
/// player (`P_LookForPlayers`, p_enemy.c:553), to `A_Look`'s sound target
/// (p_enemy.c:614, the player's noise) or to a damage source (p_inter.c:910),
/// never to a decoration.
#[test]
fn the_map_preflight_refuses_a_live_target_outside_the_roster() {
    let mut s = level(&[[64, 0, 0, 3004, 7], [128, 64, 0, 2028, 7]]);
    let zombie = last_of(&s, T::MT_POSSESSED);
    let lamp = first_of(&s, T::MT_MISC31);
    assert_eq!(s.preflight_map_demons(), Ok(()));
    s.actors
        .get_mut(zombie)
        .and_then(|a| a.life.as_mut())
        .expect("the zombieman")
        .target = Some(lamp);
    assert_eq!(
        s.preflight_map_demons(),
        Err(crate::perception::PerceptionError::Roster.into())
    );
}

/// The tag of linedef `line` (the tag at byte 8).
fn line_tag(line: usize, tag: i16) -> Patch {
    (b"LINEDEFS", 14 * line + 8, tag)
}
/// A tic in which a slam's victim, woken by the damage, steps across a
/// teleport line in its chase step. Line 3 gets the monsters' retrigger plat
/// special 88 on sector 1 (tag 1) and line 1 the teleport 97 to sector 6
/// (tag 4: floor 0, ceiling 64), whose destination is placed at (400, 304);
/// sector 1's floor is set to 16 and its own two things are taken off the map,
/// and so is the barrel in sector 6 unless `blocked`. Before the tic a
/// zombieman steps north across line 3, which starts the plat (p_spec.c:529,
/// 857); a Lost Soul in sector 1 at (-433, 270), on its floor, is charging
/// (`A_SkullAttack`, p_enemy.c:1419-1442) with a push east into line 28 that
/// blocks it with no thing in the way, so it keeps its charge in place
/// (p_mobj.c:166-189, 201-202); a shotgun guy at (-466, 252) in its spawn
/// state, overlapping it, has `movecount` 5 and `movedir` north-west. In the
/// tic the plat, the last thinker, lowers sector 1's floor from 16 by 4 to 12
/// (p_plats.c:207-216, p_floor.c:82-91) and `P_ChangeSector` clips the Lost
/// Soul, which slams the shotgun guy (p_map.c:274-287 from 536). Out of pain
/// (the `P_Random` draw against `painchance`, p_inter.c:894-895: the test runs
/// the RNG's 256 starting indices until one leaves it out of pain), it enters
/// its see state (p_inter.c:912-914), whose `A_Chase`, its missile skipped for
/// its `movecount` (p_enemy.c:736-742), turns it north-west and moves it 5.7
/// units (`P_Move`): clear of the Lost Soul, across line 1 from its front,
/// into `EV_Teleport` (p_spec.c:524, 904-906, p_telept.c:70). That last
/// position check made the shotgun guy `tmthing`, so the slam's epilogue stops
/// it and puts it back in its spawn state, whose `A_Look` finds no one (the
/// player is behind it, p_enemy.c:543), and the Lost Soul keeps its charge
/// (Q-p_map-281). Returns the simulation after the first tic in which the
/// shotgun guy stepped, the Lost Soul and the shotgun guy.
fn slam_wakes_a_teleporter(blocked: bool) -> (Simulation, ActorId, ActorId) {
    for index in 0..=255u8 {
        let mut patches = vec![
            line_special(1, 97),
            line_tag(1, 4),
            line_special(3, 88),
            line_tag(3, 1),
            sector_floor(1, 16),
            thing_options(1, 0),
            thing_options(2, 0),
        ];
        if !blocked {
            patches.push(thing_options(3, 0));
        }
        let mut s = level_patched(
            &[
                [-144, 250, 90, 3004, 7],
                [-466, 252, 90, 9, 7],
                [-433, 270, 90, 3006, 7],
                [400, 304, 0, 14, 7],
            ],
            &patches,
        );
        let opener = first_of(&s, T::MT_POSSESSED);
        let victim = first_of(&s, T::MT_SHOTGUY);
        let soul = first_of(&s, T::MT_SKULL);
        let player = first_of(&s, T::MT_PLAYER);
        s.actors
            .get_mut(opener)
            .and_then(|a| a.life.as_mut())
            .expect("the zombieman")
            .movedir = 2;
        s.actors
            .get_mut(soul)
            .and_then(|a| a.life.as_mut())
            .expect("the Lost Soul")
            .target = Some(player);
        let crossed = s
            .checked_demon_operation(|h| {
                h.enter(victim, state(S::S_SPOS_STND));
                h.enter(soul, state(S::S_SKULL_ATK2));
                crate::pursuit::move_actor(h, opener)
            })
            .expect("no refusal");
        assert!(crossed, "the zombieman crossed line 3");
        let life = s
            .actors
            .get_mut(victim)
            .and_then(|a| a.life.as_mut())
            .expect("the shotgun guy");
        life.movecount = 5;
        life.movedir = 3;
        let a = s.actors.get_mut(soul).expect("the Lost Soul");
        assert!(crate::skull::charging(a));
        a.spec.momentum = [units(10), Fixed::ZERO];
        a.momz = Fixed::ZERO;
        a.z = a.floor;
        a.spec.angle = 0x4000_0000;
        s.rng = DoomRng::from_indices(index, s.rng.indices()[1]);
        let mut after = s.clone();
        after.advance([TicCommand::default(); 4]).expect("a tic");
        let stepped = after
            .actor(victim)
            .is_some_and(|a| a.position() != [units(-466), units(252)]);
        if stepped {
            return (after, soul, victim);
        }
    }
    panic!("no starting index lets the shotgun guy step");
}

/// The clip after a slam whose victim teleported takes the heights the
/// teleport stored, the landing's (`P_TeleportMove`, p_map.c:148-149,
/// 169-170), not the Lost Soul's own sector's: on its floor before, it ends
/// on sector 6's floor 0 under its ceiling 64, though it is in sector 1
/// (floor 12, ceiling 128), still charging (Q-p_map-281).
#[test]
fn a_slam_whose_victim_teleports_clips_with_the_landings_heights() {
    let (s, soul, victim) = slam_wakes_a_teleporter(false);
    assert_eq!(
        s.actor(victim).map(|a| a.position()),
        Some([units(400), units(304)]),
        "the shotgun guy teleported"
    );
    assert_eq!(s.sectors[1].floor, units(12));
    let a = s.actor(soul).expect("the Lost Soul");
    assert!(crate::skull::charging(a), "Q-p_map-281");
    assert_eq!(
        (a.floor, a.ceiling, a.z),
        (Fixed::ZERO, units(64), Fixed::ZERO)
    );
}

/// The clip after a slam whose victim's teleport was refused by its stomp
/// (the barrel at the landing, p_map.c:85-102) takes the landing subsector's
/// heights, which `P_TeleportMove` stored before the stomp (p_map.c:148-149):
/// sector 6's floor 0 and ceiling 64.
#[test]
fn a_slam_whose_victims_teleport_is_refused_clips_with_the_landings_heights() {
    let (s, soul, victim) = slam_wakes_a_teleporter(true);
    assert_ne!(
        s.actor(victim).map(|a| a.position()),
        Some([units(400), units(304)]),
        "the shotgun guy stayed"
    );
    assert!(
        s.actor(victim).expect("the shotgun guy").position()[1] > units(256),
        "the shotgun guy crossed line 1"
    );
    let a = s.actor(soul).expect("the Lost Soul");
    assert!(crate::skull::charging(a), "Q-p_map-281");
    assert_eq!(
        (a.floor, a.ceiling, a.z),
        (Fixed::ZERO, units(64), Fixed::ZERO)
    );
}

/// The plats room with three floor lamps in sector 0 at (32, 128), (32, 224)
/// and (240, 128), and sector 10 (floor 16, tag 5) under a plat started before
/// the tic: a zombieman steps north across line 3, given the monsters' plat
/// special 88 with tag 5 (p_spec.c:529, 857); sector 1's things are taken off
/// the map. In the tic the plat lowers sector 10's floor once (p_plats.c:207-216,
/// p_floor.c:82-91), and `P_ChangeSector` walks its block box (p_map.c:1330-1334).
/// Returns the simulation before the tic.
fn plat_beside_three_lamps() -> Simulation {
    let mut s = level_patched(
        &[
            [-144, 250, 90, 3004, 7],
            [32, 128, 0, 2028, 7],
            [32, 224, 0, 2028, 7],
            [240, 128, 0, 2028, 7],
        ],
        &[
            line_special(3, 88),
            line_tag(3, 5),
            sector_floor(10, 16),
            (b"SECTORS\0", 26 * 10 + 24, 5),
            thing_options(1, 0),
            thing_options(2, 0),
        ],
    );
    let opener = first_of(&s, T::MT_POSSESSED);
    s.actors
        .get_mut(opener)
        .and_then(|a| a.life.as_mut())
        .expect("the zombieman")
        .movedir = 2;
    let crossed = s
        .checked_demon_operation(|h| crate::pursuit::move_actor(h, opener))
        .expect("no refusal");
    assert!(crossed, "the zombieman crossed line 3");
    s
}

/// The live walk's visit budget B and its visits V, worked out here: sector
/// 10's vertices span x 80..208, y 176..192, so its block box is columns
/// (80 + 640 - 32) >> 7 = 5 to (208 + 640 + 32) >> 7 = 6 and row
/// (176 + 272 - 32) >> 7 = 3 to (192 + 272 + 32) >> 7 = 3 (BLOCKMAP origin
/// (-640, -272), p_setup.c:560-574): two cells. With six linked things (the
/// player, the zombieman, the barrel and the lamps) B = 4 x 2 x (6 + 1) = 56.
/// The lamps are in cells (5, 3), (5, 3) and (6, 3) (p_maputl.c:428-429) and
/// nothing else is in the box, so V = 3.
fn visit_budget_and_visits(s: &Simulation) -> (i64, i64) {
    let b = s.world.sector_block_boxes.as_ref().expect("boxes")[10].expect("sector 10's box");
    assert_eq!((b.top, b.bottom, b.left, b.right), (3, 3, 5, 6));
    assert_eq!(s.spatial_order().len(), 6);
    (56, 3)
}

/// A walk whose budget, cut by B - V, is exactly its visits ends at 0 and the
/// tic runs: the budget refuses only a visit past it.
#[test]
fn a_walk_that_spends_its_whole_visit_budget_runs() {
    let mut s = plat_beside_three_lamps();
    let (b, v) = visit_budget_and_visits(&s);
    crate::planes::cut_visit_budget(b - v);
    let result = s.advance([TicCommand::default(); 4]);
    assert_eq!(crate::planes::take_visit_budget_cut(), 0, "the walk ran");
    assert_eq!(result, Ok(()));
    assert_eq!(s.sectors[10].floor, units(12));
}

/// A walk one visit past its budget refuses the tic with `VisitLimit`, the
/// state of the tic before kept.
#[test]
fn a_walk_past_its_visit_budget_refuses_the_tic_with_the_state_kept() {
    let mut s = plat_beside_three_lamps();
    let (b, v) = visit_budget_and_visits(&s);
    let before = s.clone();
    crate::planes::cut_visit_budget(b - v + 1);
    let result = s.advance([TicCommand::default(); 4]);
    assert_eq!(crate::planes::take_visit_budget_cut(), 0, "the walk ran");
    assert_eq!(result, Err(SimError::Store(StoreError::VisitLimit)));
    assert_eq!(s.snapshot(), before.snapshot());
    assert_eq!(s.rng(), before.rng());
}
