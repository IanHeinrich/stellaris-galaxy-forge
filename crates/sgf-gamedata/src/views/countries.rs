use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::hex;
use crate::registries::colors::ColorDef;
use crate::registries::country_types::CountryType;
use crate::registries::flags::{EmblemCategory, FlagFile, Flags};
use crate::registries::ship_sizes::{ShipRole, ShipSizeDef};
use crate::registries::starbase_levels::StarbaseLevelDef;
use crate::{GameData, Localisation};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MapColor {
    pub name: String,
    /// `"#rrggbb"`.
    pub map: String,
    pub flag: String,
    pub ship: String,
    /// The game's name for the colour, "Volatile Mote Orange"; `None` for a colour it has no
    /// text for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub label: Option<String>,
}

impl MapColor {
    pub fn new(c: &ColorDef, loc: &Localisation) -> Self {
        let text = loc.name(&format!("FLAG_COLOR_{}", c.name));
        Self {
            name: c.name.clone(),
            map: hex(c.map),
            flag: hex(c.flag),
            ship: hex(c.ship),
            // The game's text has the colour's code on a second line.
            label: text.and_then(|text| Some(text.lines().next()?.trim().to_owned())),
        }
    }
}

/// Every emblem category and every background of the loaded game data's `flags/`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FlagParts {
    pub emblems: Vec<EmblemCategory>,
    pub backgrounds: Vec<FlagFile>,
}

impl From<&Flags> for FlagParts {
    fn from(f: &Flags) -> Self {
        Self {
            emblems: f.emblems.clone(),
            backgrounds: f.backgrounds.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StarbaseLevelView {
    pub key: String,
    /// The ship size it is built as, whose localisation is what the game calls the level.
    pub ship_size: Option<String>,
    pub icon_frame: Option<u32>,
    pub empire_shield: bool,
    /// The station's model, without the graphical culture prefix the game puts before it.
    pub station_entity: Option<String>,
    /// The station grows with the planet it rings, as an orbital ring does.
    pub scales_with_planet: bool,
    /// The map shows an icon for it, which a plain outpost has none of.
    pub map_icon: bool,
    /// It joins a wayline network.
    pub waystation: bool,
    /// An empire builds it, as an outpost or an upgrade of one.
    pub owner_built: bool,
}

impl From<&StarbaseLevelDef> for StarbaseLevelView {
    fn from(s: &StarbaseLevelDef) -> Self {
        Self {
            key: s.key.clone(),
            ship_size: s.ship_size.clone(),
            icon_frame: s.icon_frame,
            empire_shield: s.empire_shield,
            station_entity: s.station_entity.clone(),
            scales_with_planet: s.scales_with_planet,
            map_icon: s.map_icon,
            waystation: s.waystation,
            owner_built: s.owner_built,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ShipSizeView {
    pub key: String,
    /// Bare `common/ship_sizes` icon key; the UI resolves `GFX_<icon>`.
    pub icon: Option<String>,
    /// The frame of the starbase icon sheet a station of this size draws.
    pub icon_frame: Option<u32>,
    /// What the hull is for; `None` for one no list tells apart.
    pub role: Option<ShipRole>,
}

impl From<&ShipSizeDef> for ShipSizeView {
    fn from(s: &ShipSizeDef) -> Self {
        Self {
            key: s.key.clone(),
            icon: s.icon.clone(),
            icon_frame: s.icon_frame,
            role: s.role,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CountryTypeView {
    pub name: String,
    pub is_space_critter: bool,
    pub space_creatures: bool,
    pub generate_borders: bool,
    pub is_enclave: bool,
    pub fallen_empire: bool,
    /// A fallen empire that has awakened.
    pub awakened: bool,
    pub playable: bool,
    pub leviathan: bool,
}

impl From<&CountryType> for CountryTypeView {
    fn from(ct: &CountryType) -> Self {
        Self {
            name: ct.name.clone(),
            is_space_critter: ct.is_space_critter,
            space_creatures: ct.space_creatures,
            generate_borders: ct.generate_borders,
            is_enclave: ct.is_enclave,
            fallen_empire: ct.fallen_empire,
            awakened: ct.awakened,
            playable: ct.playable,
            leviathan: ct.is_leviathan(),
        }
    }
}

impl GameData {
    /// Every country type, sorted by name.
    pub fn country_type_views(&self) -> Vec<CountryTypeView> {
        self.empires
            .country_types
            .iter()
            .map(CountryTypeView::from)
            .collect()
    }
}
