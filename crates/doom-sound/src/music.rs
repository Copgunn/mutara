//! The music lookups of the Episode 1 path, as presence checks (M6a ruling U10 (i); M6a note
//! §1.7).
//!
//! linuxdoom-1.10 plays no music that any game code reads back (`I_RegisterSong` and
//! `I_PlaySong` do nothing the game observes, i_sound.c:841-881), but `S_ChangeMusic`
//! (s_sound.c:649-686) looks the lump `d_<name>` up with `W_GetNumForName` the first time a music
//! is changed to while another is playing, and that lookup ends in `I_Error` when the lump is
//! missing (s_sound.c:671-676, w_wad.c:399-409). A music already playing is never looked up again
//! (s_sound.c:665-666), and one found once keeps its lump number (`music->lumpnum`, s_sound.c:671);
//! since the WADs never change in a session, a lookup fails exactly when the lump is missing.
//!
//! The changes on the path: the level's music in `S_Start` at every load (s_sound.c:235-245,
//! `mus_e1m1 + (gameepisode-1)*9 + gamemap-1` for episode 1), the intermission's on its first
//! tic (`WI_Ticker` at `bcnt == 1`, wi_stuff.c:1508-1515) and the finale's in `F_StartFinale`
//! (f_finale.c:114). This module only says which of the eleven lumps the loaded WADs hold; the
//! session ([`crate::chain`]) refuses at the moment the genuine engine would stop. Music itself is
//! a later milestone, with no reference in linuxdoom-1.10.

use doom_render::LumpDirectory;

/// One music of the Episode 1 path (`musicenum_t`, sounds.h:100-133; names, sounds.c:38-70).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Music {
    /// `mus_e1m1` + map − 1 (`D_E1M1` ... `D_E1M9`): the level's music for map 1..=9 (made by
    /// [`Music::level`]; another number names no lump of the path and is never present).
    Level(u8),
    /// `mus_inter` (`D_INTER`).
    Inter,
    /// `mus_victor` (`D_VICTOR`).
    Victor,
    /// `mus_e1m1 + (gameepisode-1)*9 + gamemap-1` (s_sound.c:235-236) for Episode 2:
    /// `D_E2M<map>` (sounds.c:49-57). It shares the nine level slots of [`MusicLumps`], whose
    /// lumps are the episode's ([`MusicLumps::from_directory_episode`]).
    EpisodeLevel {
        /// `gameepisode`, 2 ([`Music::level_in`] makes no other).
        episode: u8,
        /// `gamemap`, 1..=9.
        map: u8,
    },
}

impl Music {
    /// The level music of Episode 1 map `map` (s_sound.c:236-237 with `gameepisode` 1), or `None`
    /// outside 1..=9.
    pub fn level(map: i32) -> Option<Self> {
        u8::try_from(map)
            .ok()
            .filter(|m| (1..=9).contains(m))
            .map(Self::Level)
    }

    /// The level music of map `map` of episode `episode` (s_sound.c:235-236): [`Self::level`] for
    /// episode 1, [`Self::EpisodeLevel`] for episode 2; `None` outside maps 1..=9 and for another
    /// episode (Episode 3's names are not here, and Episode 4's are a table, s_sound.c:218-238).
    pub fn level_in(episode: u8, map: i32) -> Option<Self> {
        let map = u8::try_from(map).ok().filter(|m| (1..=9).contains(m))?;
        match episode {
            1 => Some(Self::Level(map)),
            2 => Some(Self::EpisodeLevel { episode, map }),
            _ => None,
        }
    }

    /// The lump name `W_GetNumForName` is given: `"d_" + name` (s_sound.c:673-674).
    pub fn lump_name(self) -> String {
        match self {
            Self::Level(m) => format!("d_e1m{m}"),
            Self::EpisodeLevel { episode, map } => format!("d_e{episode}m{map}"),
            Self::Inter => "d_inter".to_string(),
            Self::Victor => "d_victor".to_string(),
        }
    }

    /// 0..=8 for the nine level musics, 9 for `D_INTER`, 10 for `D_VICTOR`; `None` for a level
    /// number outside 1..=9 (which [`Self::level`] never makes).
    fn slot(self) -> Option<usize> {
        match self {
            Self::Level(m @ 1..=9) | Self::EpisodeLevel { map: m @ 1..=9, .. } => {
                Some(usize::from(m - 1))
            }
            Self::Level(_) | Self::EpisodeLevel { .. } => None,
            Self::Inter => Some(9),
            Self::Victor => Some(10),
        }
    }
}

impl std::fmt::Display for Music {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.lump_name().to_ascii_uppercase())
    }
}

/// Which of the eleven music lumps of the Episode 1 path the loaded WADs hold.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct MusicLumps {
    present: [bool; 11],
}

impl MusicLumps {
    /// The lookups of `W_CheckNumForName` (upper-cased, last match wins; w_wad.c) over `dir`.
    pub fn from_directory(dir: &LumpDirectory) -> Self {
        let mut present = [false; 11];
        for (i, p) in present.iter_mut().enumerate() {
            let m = match i {
                9 => Music::Inter,
                10 => Music::Victor,
                _ => Music::Level(i as u8 + 1),
            };
            *p = dir.check_num_for_name(m.lump_name().as_bytes()).is_some();
        }
        Self { present }
    }

    /// [`Self::from_directory`] with the nine level slots holding episode `episode`'s lumps
    /// (`d_e<episode>m1` to `d_e<episode>m9`, s_sound.c:235-236); `D_INTER` and `D_VICTOR` as there.
    /// For an episode [`Music::level_in`] does not name, no level music is present.
    pub fn from_directory_episode(dir: &LumpDirectory, episode: u8) -> Self {
        let mut lumps = Self::from_directory(dir);
        for map in 1..=9u8 {
            lumps.present[usize::from(map - 1)] = Music::level_in(episode, i32::from(map))
                .is_some_and(|m| dir.check_num_for_name(m.lump_name().as_bytes()).is_some());
        }
        lumps
    }

    /// Every lump present (every IWAD of Episode 1 holds all eleven).
    pub fn all() -> Self {
        Self {
            present: [true; 11],
        }
    }

    /// The same set without `music` (test and evidence use: the variant WADs of M6a's refusal
    /// witnesses each lack one lump).
    pub fn without(mut self, music: Music) -> Self {
        if let Some(i) = music.slot() {
            self.present[i] = false;
        }
        self
    }

    /// Whether `music`'s lump is present (false for a level number outside 1..=9).
    pub fn present(&self, music: Music) -> bool {
        music.slot().is_some_and(|i| self.present[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `mus_e1m1 + (gameepisode-1)*9 + gamemap-1` (s_sound.c:235-236) names `D_E2M<map>` in
    /// episode 2 (sounds.c:49-57) and `D_E1M<map>` in episode 1; another episode or map has no
    /// level music here.
    #[test]
    fn the_level_music_of_episode_2_is_named_d_e2m() {
        for map in 1..=9u8 {
            let m = Music::level_in(2, i32::from(map)).expect("a map of 1..=9");
            assert_eq!(m, Music::EpisodeLevel { episode: 2, map });
            assert_eq!(m.lump_name(), format!("d_e2m{map}"));
            let e1 = Music::level_in(1, i32::from(map)).map(Music::lump_name);
            assert_eq!(e1, Some(format!("d_e1m{map}")));
        }
        for episode in [0, 3, 4, 255] {
            assert_eq!(Music::level_in(episode, 1), None, "{episode}");
        }
        assert_eq!(Music::level_in(2, 10), None);
    }
}
