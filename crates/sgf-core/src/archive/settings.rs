//! The setup-screen settings, read from the `galaxy` block of `gamestate`.

use std::io::{self, Read};
use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::read::{inflate, open};
use super::{Error, UnpackLimits};
use crate::cst::{self, Node};
use crate::keys;
use crate::projections::read;
use crate::scan;

/// The most bytes [`read_galaxy_settings`] collects of the `galaxy` block, whose tree takes
/// many times its size. The largest seen holds 140 KB.
const GALAXY_BLOCK_LIMIT: usize = 16 << 20;

/// The setup screen a save was started with, from the top-level `galaxy` block; a key an
/// older version does not write is `None`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GalaxySettings {
    pub template: Option<String>,
    pub shape: Option<String>,
    pub num_empires: Option<u32>,
    pub num_advanced_empires: Option<u32>,
    pub num_fallen_empires: Option<u32>,
    pub num_marauder_empires: Option<u32>,
    pub num_nomad_empires: Option<u32>,
    pub habitability: Option<f64>,
    pub primitive: Option<f64>,
    pub resource_abundance: Option<f64>,
    pub num_gateways: Option<u32>,
    pub num_wormhole_pairs: Option<u32>,
    pub num_hyperlanes: Option<f64>,
    pub difficulty: Option<String>,
    /// Whether the AI empires' economic modifiers grow with their difficulty bonus.
    pub difficulty_adjusted_ai_modifiers: Option<bool>,
    pub scaling: Option<String>,
    pub crisis_type: Option<String>,
    /// `crises`, the crisis strength multiplier.
    pub crises: Option<f64>,
    pub mid_game_start: Option<u32>,
    pub end_game_start: Option<u32>,
    /// Years after 2200, as are `mid_game_start` and `end_game_start`.
    pub victory_year: Option<u32>,
    pub cosmic_storm_early_game_spawn_chance_scale: Option<f64>,
    pub cosmic_storm_mid_game_spawn_chance_scale: Option<f64>,
    pub cosmic_storm_late_game_spawn_chance_scale: Option<f64>,
    pub cosmic_storm_early_game_spawn_max_cap: Option<u32>,
    pub cosmic_storm_mid_game_spawn_max_cap: Option<u32>,
    pub cosmic_storm_late_game_spawn_max_cap: Option<u32>,
    pub cosmic_storm_spawn_cooldown_scale: Option<f64>,
    pub cosmic_storm_devastation: Option<f64>,
    pub voidworms_scaling: Option<f64>,
    pub cutholoids_scaling: Option<f64>,
    pub fallen_empire_strength_scale: Option<f64>,
    /// `low`, `normal` or `high`: how aggressive the AI empires are.
    pub aggressiveness: Option<String>,
    pub technology: Option<f64>,
    pub traditions: Option<f64>,
    pub technology_difficulty_scale: Option<String>,
    pub naval_capacity_mult: Option<f64>,
    pub command_limit_galaxy_mult: Option<f64>,
    /// What a 3.x save writes; a 4.x save writes `logistic_ceiling_v2`.
    pub logistic_ceiling: Option<f64>,
    pub logistic_ceiling_v2: Option<f64>,
    pub growth_scale: Option<f64>,
    pub logistics_fleet_upkeep_costs: Option<f64>,
    pub logistics_planet_deficit_costs: Option<f64>,
    pub ideology_reach_scaling: Option<f64>,
    pub ironman: Option<bool>,
    pub core_radius: Option<f64>,
}

/// The setup screen `path` was started with, inflating `gamestate` only as far as the end
/// of its top-level `galaxy` block; all `None` when the save holds none.
pub fn read_galaxy_settings(path: impl AsRef<Path>) -> Result<GalaxySettings, Error> {
    read_galaxy_settings_within(path, UnpackLimits::default())
}

/// [`read_galaxy_settings`], refusing with [`Error::TooLarge`] a `gamestate` that inflates past
/// `limits` by the time the block is found.
pub fn read_galaxy_settings_within(
    path: impl AsRef<Path>,
    limits: UnpackLimits,
) -> Result<GalaxySettings, Error> {
    let path = path.as_ref();
    let block = inflate(
        &mut open(path)?,
        path,
        "gamestate",
        limits.gamestate,
        |entry, _| top_level_block(entry, keys::GALAXY.as_bytes()),
    )?;
    let Some(block) = block else {
        return Ok(GalaxySettings::default());
    };
    let root = cst::parse(&block, 0).map_err(|source| Error::Galaxy {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(root
        .children()
        .first()
        .map(|galaxy| galaxy_settings(galaxy, &block))
        .unwrap_or_default())
}

/// The settings off `galaxy`, a parsed top-level `galaxy` block.
pub(crate) fn galaxy_settings(galaxy: &Node, src: &[u8]) -> GalaxySettings {
    let text = |key| read::scalar(galaxy, key, src).map(str::to_owned);
    let number = |key| read::scalar(galaxy, key, src)?.parse().ok();
    let count = |key| read::scalar_u32(galaxy, key, src);
    let flag = |key| match read::scalar(galaxy, key, src)? {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    };
    GalaxySettings {
        template: text(keys::TEMPLATE),
        shape: text(keys::SHAPE),
        num_empires: count(keys::NUM_EMPIRES),
        num_advanced_empires: count(keys::NUM_ADVANCED_EMPIRES),
        num_fallen_empires: count(keys::NUM_FALLEN_EMPIRES),
        num_marauder_empires: count(keys::NUM_MARAUDER_EMPIRES),
        num_nomad_empires: count(keys::NUM_NOMAD_EMPIRES),
        habitability: number(keys::HABITABILITY),
        primitive: number(keys::PRIMITIVE),
        resource_abundance: number(keys::RESOURCE_ABUNDANCE),
        num_gateways: count(keys::NUM_GATEWAYS),
        num_wormhole_pairs: count(keys::NUM_WORMHOLE_PAIRS),
        num_hyperlanes: number(keys::NUM_HYPERLANES),
        difficulty: text(keys::DIFFICULTY),
        difficulty_adjusted_ai_modifiers: flag(keys::DIFFICULTY_ADJUSTED_AI_MODIFIERS),
        scaling: text(keys::SCALING),
        crisis_type: text(keys::CRISIS_TYPE),
        crises: number(keys::CRISES),
        mid_game_start: count(keys::MID_GAME_START),
        end_game_start: count(keys::END_GAME_START),
        victory_year: count(keys::VICTORY_YEAR),
        cosmic_storm_early_game_spawn_chance_scale: number(
            keys::COSMIC_STORM_EARLY_GAME_SPAWN_CHANCE_SCALE,
        ),
        cosmic_storm_mid_game_spawn_chance_scale: number(
            keys::COSMIC_STORM_MID_GAME_SPAWN_CHANCE_SCALE,
        ),
        cosmic_storm_late_game_spawn_chance_scale: number(
            keys::COSMIC_STORM_LATE_GAME_SPAWN_CHANCE_SCALE,
        ),
        cosmic_storm_early_game_spawn_max_cap: count(keys::COSMIC_STORM_EARLY_GAME_SPAWN_MAX_CAP),
        cosmic_storm_mid_game_spawn_max_cap: count(keys::COSMIC_STORM_MID_GAME_SPAWN_MAX_CAP),
        cosmic_storm_late_game_spawn_max_cap: count(keys::COSMIC_STORM_LATE_GAME_SPAWN_MAX_CAP),
        cosmic_storm_spawn_cooldown_scale: number(keys::COSMIC_STORM_SPAWN_COOLDOWN_SCALE),
        cosmic_storm_devastation: number(keys::COSMIC_STORM_DEVASTATION),
        voidworms_scaling: number(keys::VOIDWORMS_SCALING),
        cutholoids_scaling: number(keys::CUTHOLOIDS_SCALING),
        fallen_empire_strength_scale: number(keys::FALLEN_EMPIRE_STRENGTH_SCALE),
        aggressiveness: text(keys::AGGRESSIVENESS),
        technology: number(keys::TECHNOLOGY),
        traditions: number(keys::TRADITIONS),
        technology_difficulty_scale: text(keys::TECHNOLOGY_DIFFICULTY_SCALE),
        naval_capacity_mult: number(keys::NAVAL_CAPACITY_MULT),
        command_limit_galaxy_mult: number(keys::COMMAND_LIMIT_GALAXY_MULT),
        logistic_ceiling: number(keys::LOGISTIC_CEILING),
        logistic_ceiling_v2: number(keys::LOGISTIC_CEILING_V2),
        growth_scale: number(keys::GROWTH_SCALE),
        logistics_fleet_upkeep_costs: number(keys::LOGISTICS_FLEET_UPKEEP_COSTS),
        logistics_planet_deficit_costs: number(keys::LOGISTICS_PLANET_DEFICIT_COSTS),
        ideology_reach_scaling: number(keys::IDEOLOGY_REACH_SCALING),
        ironman: read::scalar(galaxy, keys::IRONMAN, src).map(|v| v == "yes"),
        core_radius: number(keys::CORE_RADIUS),
    }
}

/// How far a depth-0 statement has got towards `key={`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seen {
    Nothing,
    Key,
    KeyEq,
}

/// The first depth-0 `key={ … }` in `reader`'s text, braces included, reading no further
/// than its closing brace; `None` when the text ends without one. Braces inside quotes do
/// not count. A block past [`GALAXY_BLOCK_LIMIT`] fails as [`io::ErrorKind::FileTooLarge`].
fn top_level_block(mut reader: impl Read, key: &[u8]) -> io::Result<Option<Vec<u8>>> {
    let mut buf = vec![0u8; 1 << 16];
    let mut depth = 0usize;
    let mut quoted = false;
    // Whether the last byte read was a backslash that escapes the next one.
    let mut escaping = false;
    let mut word: Vec<u8> = Vec::with_capacity(key.len() + 1);
    let mut seen = Seen::Nothing;
    let mut block: Option<Vec<u8>> = None;
    loop {
        let n = match reader.read(&mut buf) {
            Ok(0) => return Ok(None),
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        let chunk = &buf[..n];
        let mut kept_from = 0;
        let mut i = 0;
        while i < n {
            if escaping {
                escaping = false;
                i += 1;
                continue;
            }
            if quoted {
                let Some(at) = memchr::memchr2(b'"', b'\\', &chunk[i..]) else {
                    break;
                };
                i += at;
                escaping = chunk[i] == b'\\';
                quoted = escaping;
                i += 1;
                continue;
            }
            if depth > 0 {
                let Some(at) = memchr::memchr3(b'{', b'}', b'"', &chunk[i..]) else {
                    break;
                };
                i += at;
                match chunk[i] {
                    b'{' => depth += 1,
                    b'}' => depth -= 1,
                    _ => quoted = true,
                }
                i += 1;
                if depth == 0
                    && let Some(block) = block.as_mut()
                {
                    block.extend_from_slice(&chunk[kept_from..i]);
                    return Ok(Some(std::mem::take(block)));
                }
                continue;
            }
            let b = chunk[i];
            i += 1;
            if !scan::is_separator(b) {
                if word.len() <= key.len() {
                    word.push(b);
                }
                continue;
            }
            if !word.is_empty() {
                seen = if word == key {
                    Seen::Key
                } else {
                    Seen::Nothing
                };
                word.clear();
            }
            seen = match (b, seen) {
                (b'=', Seen::Key) => Seen::KeyEq,
                (b'{', Seen::KeyEq) => {
                    block = Some(Vec::new());
                    kept_from = i - 1;
                    depth = 1;
                    Seen::Nothing
                }
                (b'{', _) => {
                    depth = 1;
                    Seen::Nothing
                }
                (b'"', _) => {
                    quoted = true;
                    Seen::Nothing
                }
                (b'=' | b'}', _) => Seen::Nothing,
                _ => seen,
            };
        }
        if let Some(block) = block.as_mut() {
            block.extend_from_slice(&chunk[kept_from..]);
            if block.len() > GALAXY_BLOCK_LIMIT {
                return Err(io::ErrorKind::FileTooLarge.into());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{self, Read};

    use super::top_level_block;

    /// Hands out one byte per read, so every state crosses a chunk boundary.
    struct Trickle<'a>(&'a [u8]);

    impl Read for Trickle<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let Some((&first, rest)) = self.0.split_first() else {
                return Ok(0);
            };
            buf[0] = first;
            self.0 = rest;
            Ok(1)
        }
    }

    fn galaxy(text: &str) -> Option<String> {
        let whole = top_level_block(text.as_bytes(), b"galaxy").unwrap();
        let trickled = top_level_block(Trickle(text.as_bytes()), b"galaxy").unwrap();
        assert_eq!(whole, trickled, "{text}");
        whole.map(|block| String::from_utf8(block).unwrap())
    }

    #[test]
    fn the_block_is_found_past_quoted_braces_stray_braces_and_nested_keys() {
        let found = Some("{ x=1 }".to_owned());
        assert_eq!(galaxy("name=\"{galaxy={\" galaxy={ x=1 }"), found);
        assert_eq!(galaxy("} galaxy={ x=1 } galaxy={ y=2 }"), found);
        assert_eq!(galaxy("other={ galaxy={ y=2 } } galaxy={ x=1 }"), found);
        assert_eq!(galaxy("galaxy_size=1 galaxy={ x=1 }"), found);
        assert_eq!(
            galaxy("galaxy=\n{\n\tname=\"}\" x={ 1 }\n}\nrest={ }"),
            Some("{\n\tname=\"}\" x={ 1 }\n}".to_owned())
        );
        assert_eq!(galaxy(r#"name="12\" {" galaxy={ x=1 }"#), found);
        assert_eq!(
            galaxy(r#"galaxy={ name="12\" }\\" x=1 }"#),
            Some(r#"{ name="12\" }\\" x=1 }"#.to_owned())
        );
        assert_eq!(galaxy("other={ galaxy={ y=2 } }"), None);
        assert_eq!(galaxy("galaxy={ x=1"), None);
    }
}
