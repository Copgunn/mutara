//! What every `DSES` version shares, and version 6 ([`super::state_v6`]) reads and writes with:
//! the magic, the size bound, [`DsesError`], the little-endian writer and reader, and the
//! encoding of a carried player's start.
//!
//! doom-sim has no restore from its capture (M5a to M5c restore next to a clone of the
//! simulation), so a restore takes the level's simulation (in the intermission the finished
//! level's, which stays alive read-only) and requires its capture to be the embedded one byte for
//! byte: the capture is identity evidence, not a source. Two things cannot be tied exactly and
//! are declared limits (docs/STATE_FORMAT.md): the carried view heights (outside a level neither
//! embedded state holds the finished player's view; `viewheight` is only bounded above) and the
//! latches after the first intermission tic (rewritten from commands the state does not hold).
//! Input held during a melt belongs to the app's event layer (M5b S4, S5), not to the session.
use super::MapLoadError;
use super::intermission::{Intermission, WbStart};
use doom_render::{GameState, SessionRestoreError, StateDecodeError};
use doom_sim::{ArmorType, CarriedStart, PlayerArmorState, Weapon};
use doom_sound::chain_state::ChainStateError;
use doom_types::Fixed;
use std::fmt;

/// The magic.
pub const MAGIC: &[u8; 4] = b"DSES";
/// The largest encoding read (bounds the whole before an embedded reader runs).
pub const MAX_BYTES: usize = 64 << 20;
/// `VIEWHEIGHT` (p_local.h:45), 41 units.
pub(super) const VIEWHEIGHT: i32 = 41 << 16;

/// Why a `DSES` state was refused. Nothing is built or changed.
#[derive(Debug)]
pub enum DsesError {
    /// Wrong magic.
    Magic,
    /// Unsupported version.
    Version(u16),
    /// The bytes end early.
    Truncated,
    /// Bytes after the last field.
    Trailing,
    /// Larger than [`MAX_BYTES`].
    TooLarge,
    /// A field out of its domain (the field's name).
    Value(&'static str),
    /// Fields that cannot hold together (the rule's name).
    Inconsistent(&'static str),
    /// The embedded level capture is not a valid capture of the version embedded.
    Level(String),
    /// The embedded display state could not be decoded.
    Display(StateDecodeError),
    /// The embedded sound state could not be decoded.
    Sound(ChainStateError),
    /// The sound slot kind is not one this build reads.
    SoundKind(u8),
    /// Restore: the session data's declared game mode is not the saved one.
    Mode,
    /// Restore: the simulation's capture is not the embedded one.
    LevelMismatch,
    /// Restore: the map could not be loaded.
    Map(MapLoadError),
    /// Decode or restore: the display refused its state (decode applies the display's own
    /// `check`; restore also checks it against the level).
    DisplayRestore(SessionRestoreError),
    /// Restore: the sound refused its state.
    SoundRestore(ChainStateError),
    /// Save: the session ended through a rule-2 refusal, or holds a planted fault.
    NotSaveable,
    /// Save: only the episode session is saved. Nothing is written.
    Configuration(super::finale_melt::Configuration),
    /// The embedded display's melt in progress and the embedded sound's pending
    /// display disagree (a session mixes the owed buffer exactly when its melt ends, so a saved
    /// state has a pending display exactly when it has a melt in progress).
    MeltAndPendingDisplay,
    /// The skill byte and the embedded level's skill (`actors.options[0]` of its capture)
    /// disagree (owner's ruling 2 of 2026-11-26).
    SkillAndLevel {
        /// The state's skill byte.
        skill: u8,
        /// The embedded level's skill byte, if the capture names one.
        level: Option<u8>,
    },
    /// The display slot kind is not one this build reads.
    DisplayKind(u8),
}

impl fmt::Display for DsesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DSES: {self:?}")
    }
}

impl std::error::Error for DsesError {}

pub(super) struct Writer(pub(super) Vec<u8>);

impl Writer {
    pub(super) fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    pub(super) fn b(&mut self, v: bool) {
        self.0.push(u8::from(v));
    }
    pub(super) fn u16(&mut self, v: u16) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub(super) fn i32(&mut self, v: i32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub(super) fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub(super) fn blob(&mut self, v: &[u8]) {
        let n = u32::try_from(v.len()).expect("an embedded state below 4 GiB");
        self.0.extend_from_slice(&n.to_le_bytes());
        self.0.extend_from_slice(v);
    }
}

pub(super) struct Reader<'a>(pub(super) &'a [u8]);

impl<'a> Reader<'a> {
    pub(super) fn take(&mut self, n: usize) -> Result<&'a [u8], DsesError> {
        if self.0.len() < n {
            return Err(DsesError::Truncated);
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Ok(a)
    }
    pub(super) fn u8(&mut self) -> Result<u8, DsesError> {
        Ok(self.take(1)?[0])
    }
    pub(super) fn b(&mut self, name: &'static str) -> Result<bool, DsesError> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(DsesError::Value(name)),
        }
    }
    fn arr<const N: usize>(&mut self) -> Result<[u8; N], DsesError> {
        Ok(self.take(N)?.try_into().expect("N bytes"))
    }
    pub(super) fn u16(&mut self) -> Result<u16, DsesError> {
        Ok(u16::from_le_bytes(self.arr()?))
    }
    pub(super) fn i32(&mut self) -> Result<i32, DsesError> {
        Ok(i32::from_le_bytes(self.arr()?))
    }
    fn fixed(&mut self) -> Result<Fixed, DsesError> {
        Ok(Fixed::from_bits(self.i32()?))
    }
    pub(super) fn u64(&mut self) -> Result<u64, DsesError> {
        Ok(u64::from_le_bytes(self.arr()?))
    }
    pub(super) fn blob(&mut self) -> Result<&'a [u8], DsesError> {
        let n = u32::from_le_bytes(self.arr()?) as usize;
        self.take(n)
    }
}

/// `weapontype_t` (d_items.h) as doom-sim's [`Weapon`].
fn weapon_of(v: u8) -> Result<Weapon, DsesError> {
    Ok(match v {
        0 => Weapon::Fist,
        1 => Weapon::Pistol,
        2 => Weapon::Shotgun,
        3 => Weapon::Chaingun,
        4 => Weapon::Rocket,
        5 => Weapon::Plasma,
        6 => Weapon::Bfg,
        7 => Weapon::Chainsaw,
        8 => Weapon::SuperShotgun,
        _ => return Err(DsesError::Value("ready weapon")),
    })
}

fn armor_of(v: u8) -> Result<ArmorType, DsesError> {
    Ok(match v {
        0 => ArmorType::None,
        1 => ArmorType::Green,
        2 => ArmorType::Blue,
        _ => return Err(DsesError::Value("armour type")),
    })
}

pub(super) fn game_state_byte(g: GameState) -> u8 {
    match g {
        GameState::Level => 0,
        GameState::Intermission => 1,
        GameState::Finale => 2,
    }
}

pub(super) fn wminfo_fields(m: &WbStart) -> [i32; 10] {
    [
        m.last,
        m.next,
        m.maxkills,
        m.maxitems,
        m.maxsecret,
        m.partime,
        m.plyr.skills,
        m.plyr.sitems,
        m.plyr.ssecret,
        m.plyr.stime,
    ]
}

pub(super) fn wi_fields(i: &Intermission) -> [i32; 12] {
    [
        i.state,
        i.acceleratestage,
        i.cnt,
        i.bcnt,
        i.firstrefresh,
        i.sp_state,
        i.cnt_kills,
        i.cnt_items,
        i.cnt_secret,
        i.cnt_time,
        i.cnt_par,
        i.cnt_pause,
    ]
}

pub(super) fn write_start(w: &mut Writer, s: &CarriedStart) {
    w.i32(s.health);
    w.u8(s.armor.kind.wire_id());
    w.i32(s.armor.points);
    w.u16(s.weapons_owned);
    w.u8(s.ready_weapon as u8);
    s.ammo.iter().chain(&s.max_ammo).for_each(|v| w.i32(*v));
    w.b(s.backpack);
    w.i32(s.cheats);
    w.b(s.attack_down);
    w.b(s.use_down);
    for v in [s.bob, s.weapon_x] {
        w.i32(v.bits());
    }
    w.i32(s.flash_tics);
    for v in s.flash_position {
        w.i32(v.bits());
    }
}

pub(super) fn read_start(r: &mut Reader<'_>) -> Result<CarriedStart, DsesError> {
    let health = r.i32()?;
    let kind = armor_of(r.u8()?)?;
    let points = r.i32()?;
    let weapons_owned = r.u16()?;
    let ready_weapon = weapon_of(r.u8()?)?;
    let mut ammo = [0; 4];
    let mut max_ammo = [0; 4];
    for x in ammo.iter_mut().chain(&mut max_ammo) {
        *x = r.i32()?;
    }
    Ok(CarriedStart {
        health,
        armor: PlayerArmorState { kind, points },
        weapons_owned,
        ready_weapon,
        ammo,
        max_ammo,
        backpack: r.b("backpack")?,
        cheats: r.i32()?,
        attack_down: r.b("attackdown")?,
        use_down: r.b("usedown")?,
        bob: r.fixed()?,
        weapon_x: r.fixed()?,
        flash_tics: r.i32()?,
        flash_position: [r.fixed()?, r.fixed()?],
        p_random: 0,
    })
}
