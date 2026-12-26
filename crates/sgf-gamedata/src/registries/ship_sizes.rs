//! `common/ship_sizes`: the `icon` field names the map icon sprite frame
//! (`GFX_<icon>` in `interface/icons.gfx`) a ship of this size draws with.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::install::script::Def;
use crate::registries::registry::{FromDef, Registry};

pub type ShipSizes = Registry<ShipSizeDef>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShipSizeDef {
    pub key: String,
    pub icon: Option<String>,
    /// What its `class` says the hull is for; `None` for a class no list tells apart.
    pub role: Option<ShipRole>,
    /// The frame of the starbase icon sheet; `icon_frame = -1` means none.
    pub icon_frame: Option<u32>,
    /// The `section_slots` names in file order: the first holds the hull's own section, as
    /// `core` does on a starbase.
    pub section_slots: Vec<String>,
    /// `scales_with_planet = yes`: the hull grows with the planet it is built round, as an
    /// orbital ring's does.
    pub scales_with_planet: bool,
}

/// What a hull is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ShipRole {
    Military,
    Constructor,
    Science,
    Colonizer,
    MiningStation,
    ResearchStation,
    Starbase,
}

impl ShipRole {
    fn of(def: &Def) -> Option<Self> {
        Some(match def.scalar("class")? {
            "shipclass_military" | "shipclass_military_special" => Self::Military,
            "shipclass_constructor" => Self::Constructor,
            "shipclass_science_ship" => Self::Science,
            "shipclass_colonizer" => Self::Colonizer,
            "shipclass_mining_station" => Self::MiningStation,
            "shipclass_research_station" => Self::ResearchStation,
            // A juggernaut and an arkship share a starbase's class, and fly.
            "shipclass_starbase" if def.number("max_speed").is_none_or(|speed| speed <= 0.0) => {
                Self::Starbase
            }
            _ => return None,
        })
    }
}

impl FromDef for ShipSizeDef {
    const DIR: &'static str = "common/ship_sizes";

    fn read(key: String, def: &Def) -> Self {
        Self {
            key,
            icon: def.scalar("icon").map(str::to_owned),
            role: ShipRole::of(def),
            icon_frame: def
                .scalar("icon_frame")
                .and_then(|s| s.parse::<i64>().ok())
                .filter(|&n| n >= 0)
                .and_then(|n| u32::try_from(n).ok()),
            section_slots: def
                .node
                .find("section_slots", &def.src)
                .map(|slots| {
                    slots
                        .children()
                        .iter()
                        .filter_map(|slot| slot.key_str(&def.src))
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            scales_with_planet: def.flag("scales_with_planet"),
        }
    }
}
