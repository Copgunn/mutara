//! Choosing the episode: `--episode N` and the episode a `--map E<e>M<n>` names, the refusals of
//! an episode doom-play does not play, and the launch line's account of Episode 2 by game mode.
//! linuxdoom-1.10 clamps the episode instead (`G_InitNew`, g_game.c:1386-1403); doom-play refuses
//! what it would change.

use doom_game::session::SessionMode;
use std::fmt;

/// Why doom-play refuses an episode. Nothing is loaded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum EpisodeRefusal {
    /// `--episode` 0 or above 4: no game mode has it (g_game.c:1386-1403 would clamp it).
    Outside(u8),
    /// `--map E<map>M<n>` names another episode than `--episode`.
    Disagrees {
        /// `--episode`.
        flag: u8,
        /// The episode `--map` names.
        map: u8,
    },
    /// Above the game mode's count of episodes: registered has 3, retail 4 (g_game.c:1389-1403,
    /// where the original plays the last one).
    AboveMode {
        /// The episode asked for.
        episode: u8,
        /// The game mode.
        mode: SessionMode,
    },
    /// Episodes 3 and 4: not built yet.
    NotBuilt(u8),
    /// `--map` or `--episode` given twice: linuxdoom-1.10's `M_CheckParm` finds the first
    /// (m_argv.c:45-49), a last-wins reading the second.
    Repeated(&'static str),
}

impl fmt::Display for EpisodeRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Outside(e) => write!(f, "--episode: there is no episode {e}; DOOM's are 1 to 4"),
            Self::Disagrees { flag, map } => write!(
                f,
                "--map names episode {map} but --episode is {flag}; give one or make them agree"
            ),
            Self::AboveMode { episode, mode } => write!(
                f,
                "episode {episode} is above the {} mode's {} episodes; linuxdoom-1.10 would play \
                 episode {} instead, doom-play refuses",
                mode.word(),
                episodes(mode),
                episodes(mode)
            ),
            Self::NotBuilt(e) => write!(
                f,
                "Episode {e} is not built yet: doom-play plays Episodes 1 and 2"
            ),
            Self::Repeated(flag) => write!(f, "{flag} is given twice; give it once"),
        }
    }
}

/// The episodes of `mode` (g_game.c:1389-1403).
fn episodes(mode: SessionMode) -> u8 {
    match mode {
        SessionMode::Registered => 3,
        SessionMode::Retail => 4,
    }
}

/// The map number and the episode a `--map` value names: `N`, or `E1M<N>`/`e1m<N>` and
/// `E2M<N>`/`e2m<N>`, which name their episode.
pub(crate) fn split_map(value: &str) -> (Option<u8>, &str) {
    for (episode, prefixes) in [(1, ["E1M", "e1m"]), (2, ["E2M", "e2m"])] {
        if let Some(n) = prefixes.iter().find_map(|p| value.strip_prefix(p)) {
            return (Some(episode), n);
        }
    }
    (None, value)
}

/// The episode played: `--episode` (`flag`), else the one `--map` names, else 1; refused when
/// outside 1 to 4 or when the two disagree.
pub(crate) fn choose(flag: Option<u8>, map: Option<u8>) -> Result<u8, EpisodeRefusal> {
    match (flag, map) {
        (Some(e), _) if !(1..=4).contains(&e) => Err(EpisodeRefusal::Outside(e)),
        (Some(flag), Some(map)) if flag != map => Err(EpisodeRefusal::Disagrees { flag, map }),
        (flag, map) => Ok(flag.or(map).unwrap_or(1)),
    }
}

/// Whether `mode` plays `episode` here: above the mode's count, then 3 and 4, are refused.
pub(crate) fn admit(episode: u8, mode: SessionMode) -> Result<(), EpisodeRefusal> {
    if episode > episodes(mode) {
        Err(EpisodeRefusal::AboveMode { episode, mode })
    } else if episode > 2 {
        Err(EpisodeRefusal::NotBuilt(episode))
    } else {
        Ok(())
    }
}

/// The launch line's sentence on Episode 2 in `mode`: the sky `G_DoLoadLevel` leaves
/// (g_game.c:458-468, Q-g_game-458) and the switch list `P_InitSwitchList` keeps
/// (p_switch.c:113-119, Q-p_switch-113a, the renderer's Q-p_switch-113b), on which the switches
/// work or not (Q-p_switch-224a).
pub(crate) fn episode2_line(mode: SessionMode) -> &'static str {
    match mode {
        SessionMode::Retail => {
            "Episode 2 in retail mode shows the Episode 1 sky, and its Episode 2 switches work \
             without changing their pictures or clicking, as linuxdoom-1.10 does in retail; \
             --game-mode registered shows its own sky and switches that change"
        }
        SessionMode::Registered => {
            "Episode 2 in registered mode shows its own sky (SKY2) and its switches change their \
             pictures, as linuxdoom-1.10 does in registered"
        }
    }
}
