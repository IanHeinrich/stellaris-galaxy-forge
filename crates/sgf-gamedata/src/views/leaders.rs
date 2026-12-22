use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::GameData;
use crate::registries::council_positions::CouncilPositionDef;
use crate::registries::leader_classes::LeaderClassDef;
use crate::registries::leader_tiers::LeaderTierDef;
use crate::registries::leader_traits::{LeaderTraitDef, LeaderTraitKind, TraitClasses};
use crate::textures::TextureKey;

const CLASS_ICONS: &str = "GFX_leader_icons_medium";
const CIVIC_ICONS: &str = "gfx/interface/icons/governments/civics";

/// What a leader can be: a scientist, an official, a commander or an envoy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeaderClassView {
    pub key: String,
    /// Its localised name, or the key made readable.
    pub name: String,
    /// A `sprite:` texture key; `None` when the install's sheet has no frame for it.
    pub icon: Option<String>,
    /// The texture key of what stands behind its leaders' portraits.
    pub background: Option<String>,
    /// The same for a leader who rules the empire.
    pub ruler_background: Option<String>,
    /// The backgrounds of the leaders who hold a flag, a legendary paragon's, which come
    /// before the other two.
    pub flag_backgrounds: Vec<LeaderFlagBackground>,
    /// The mod whose file defines it; `None` for the base game.
    pub source: Option<String>,
}

/// The background of a leader who holds `flag`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeaderFlagBackground {
    pub flag: String,
    pub background: String,
}

/// A trait a leader can have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeaderTraitView {
    pub key: String,
    /// Its localised name. A higher tier with none of its own has the lowest tier's and a
    /// numeral.
    pub name: String,
    /// Its flavour text, or its lower tier's; `None` when the install has none.
    pub description: Option<String>,
    /// The leader classes that can have it.
    pub classes: Vec<String>,
    pub kind: LeaderTraitKind,
    /// `None` for a trait that has no tiers.
    pub tier: Option<u32>,
    /// The traits a leader loses on gaining it, which is its lower tier.
    pub replaces: Vec<String>,
    /// A `leader_trait:` texture key, whose image is the finished icon; `None` when the
    /// install lacks a part of it.
    pub icon: Option<String>,
    /// The mod whose file defines it; `None` for the base game.
    pub source: Option<String>,
}

/// How renowned a leader is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeaderTierView {
    pub key: String,
    pub name: String,
    pub tier: u32,
    /// A `leader_tier:` texture key, the bar under the portrait.
    pub bar: Option<String>,
}

/// A seat of an empire's council.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CouncilPositionView {
    /// The seat's `type` in a save.
    pub key: String,
    /// Its localised name, else that of the civic that brings it.
    pub name: String,
    /// A `sprite:` or `icon:` texture key; `None` when the install has no icon for it.
    pub icon: Option<String>,
    /// The mod whose file defines it; `None` for the base game.
    pub source: Option<String>,
}

impl GameData {
    /// Every leader class, in definition order.
    pub fn leader_class_views(&self) -> Vec<LeaderClassView> {
        let view = |def: &LeaderClassDef| {
            let sprite = |name: &Option<String>| self.sprite_key(name.as_deref()?);
            LeaderClassView {
                key: def.key.clone(),
                name: self.loc.name_or_readable(&def.key),
                icon: self
                    .sprites
                    .frame_count(CLASS_ICONS)
                    .filter(|frames| (1..=*frames).contains(&def.icon_frame))
                    .and_then(|_| TextureKey::sprite(CLASS_ICONS, Some(def.icon_frame)))
                    .map(|key| key.to_string()),
                background: sprite(&def.backgrounds.leader),
                ruler_background: sprite(&def.backgrounds.ruler),
                flag_backgrounds: def
                    .backgrounds
                    .flagged
                    .iter()
                    .filter_map(|(flag, name)| {
                        Some(LeaderFlagBackground {
                            flag: flag.clone(),
                            background: self.sprite_key(name)?,
                        })
                    })
                    .collect(),
                source: self.layout.mod_of(&def.source),
            }
        };
        self.leader_classes.iter().map(view).collect()
    }

    /// Every trait a leader can have, in definition order.
    pub fn leader_trait_views(&self) -> Vec<LeaderTraitView> {
        self.leader_traits
            .iter()
            .map(|def| self.leader_trait_view(def))
            .collect()
    }

    fn leader_trait_view(&self, def: &LeaderTraitDef) -> LeaderTraitView {
        let chain = self.leader_traits.chain(&def.key);
        let tier = self.leader_traits.tier(def);
        let desc = |def: &&LeaderTraitDef| self.loc.description(&format!("{}_desc", def.key));
        LeaderTraitView {
            key: def.key.clone(),
            name: self.leader_trait_name(&chain, tier),
            description: chain.iter().find_map(desc),
            classes: match &def.classes {
                TraitClasses::All => self.leader_classes.iter().map(|c| c.key.clone()).collect(),
                TraitClasses::Only(classes) => classes.clone(),
            },
            kind: def.kind,
            tier,
            replaces: def.replaces.clone(),
            icon: self.leader_trait_icon(def),
            source: self.layout.mod_of(&def.source),
        }
    }

    /// The name of the first of `chain`, a trait followed by its lower tiers.
    fn leader_trait_name(&self, chain: &[&LeaderTraitDef], tier: Option<u32>) -> String {
        let Some((def, lower)) = chain.split_first() else {
            return String::new();
        };
        if let Some(own) = self.loc.name(&def.key) {
            return own;
        }
        let base = lower.iter().rev().find_map(|def| self.loc.name(&def.key));
        match (base, tier) {
            (Some(base), Some(tier)) => format!("{base} {}", numeral(tier)),
            (Some(base), None) => base,
            (None, _) => self.loc.name_or_readable(
                def.key
                    .strip_prefix("leader_trait_")
                    .unwrap_or(def.key.as_str()),
            ),
        }
    }

    fn leader_trait_icon(&self, def: &LeaderTraitDef) -> Option<String> {
        let there = |texture: &str| match texture.starts_with("GFX_") {
            true => self.sprites.resolve(texture, None).is_some(),
            false => self.layout.resolve_file(texture).is_some(),
        };
        let whole = !def.icon.is_empty() && def.icon.iter().all(|layer| there(&layer.texture));
        let key = TextureKey::leader_trait(&def.key).filter(|_| whole)?;
        Some(key.to_string())
    }

    /// Every leader tier, in definition order, whose first is a new leader's.
    pub fn leader_tier_views(&self) -> Vec<LeaderTierView> {
        let view = |def: &LeaderTierDef| {
            let word = def.key.strip_prefix("leader_tier_").unwrap_or(&def.key);
            let title = format!("CLASS_TIER_{}", word.to_ascii_uppercase());
            LeaderTierView {
                key: def.key.clone(),
                name: self
                    .loc
                    .name(&title)
                    .unwrap_or_else(|| self.loc.name_or_readable(word)),
                tier: def.tier,
                bar: TextureKey::leader_tier(def.texture.as_deref().unwrap_or("none"))
                    .filter(|key| key.exists(&self.layout))
                    .map(|key| key.to_string()),
            }
        };
        self.leader_tiers.iter().map(view).collect()
    }

    /// Every council seat, in definition order.
    pub fn council_position_views(&self) -> Vec<CouncilPositionView> {
        let view = |def: &CouncilPositionDef| {
            let civic = def.civic.as_ref();
            let civic_file = civic.map(|civic| format!("{CIVIC_ICONS}/{civic}.dds"));
            CouncilPositionView {
                key: def.key.clone(),
                name: self
                    .loc
                    .name(&def.key)
                    .or_else(|| self.loc.name(civic?))
                    .unwrap_or_else(|| self.loc.name_or_readable(&def.key)),
                icon: [&def.civic_icon, &civic_file, &def.icon]
                    .into_iter()
                    .flatten()
                    .find_map(|icon| self.icon_key(icon)),
                source: self.layout.mod_of(&def.source),
            }
        };
        self.council_positions.iter().map(view).collect()
    }
}

/// `tier` as the game numbers a trait's tiers.
fn numeral(tier: u32) -> String {
    const NUMERALS: [&str; 10] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];
    (tier as usize)
        .checked_sub(1)
        .and_then(|at| NUMERALS.get(at))
        .map_or_else(|| tier.to_string(), |numeral| (*numeral).to_owned())
}
