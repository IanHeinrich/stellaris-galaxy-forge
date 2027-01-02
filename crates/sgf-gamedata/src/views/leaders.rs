use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use serde::{Deserialize, Serialize};
use sgf_core::projections::galaxy::LocalisedNames;
use ts_rs::TS;

use crate::GameData;
use crate::registries::council_positions::CouncilPositionDef;
use crate::registries::leader_classes::LeaderClassDef;
use crate::registries::leader_tiers::LeaderTierDef;
use crate::registries::leader_traits::{LeaderTraitDef, LeaderTraitKind, NextLevels, TraitClasses};
use crate::registries::traits::IconLayer;
use crate::textures::TextureKey;
use crate::views::trait_effects::{Headings, TraitEffectsView, TraitEmpireEffects};

/// The tier the game leaves out of the leader limit. No definition says so: in 4.6.2 the leader
/// window counted ordinary and renowned leaders and not legendary ones.
const OUTSIDE_LIMIT: &str = "leader_tier_legendary";
const CLASS_ICONS: &str = "GFX_leader_icons_medium";
/// The marks of the leader tiers, a frame each by the number of the tier.
const TIER_MARKS: &str = "GFX_leader_rarity_horizontal";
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
    /// The traits a leader loses on gaining it: every lower tier, the nearest first.
    pub replaces: Vec<String>,
    /// The lowest of the traits it is a level of; its own key for one that starts a family.
    /// Where several traits replace the same one, only one of them is its next level, and each of
    /// the others starts a family.
    pub family: String,
    /// The leader traits that stop the game offering it to a leader who has one.
    pub opposites: Vec<String>,
    /// The DLC the game needs before it offers it, by name.
    pub dlcs: Vec<String>,
    /// What it does, by where that applies, in the order the game's tooltip has it.
    pub effects: Vec<TraitEffectsView>,
    /// The leader classes it has effects for that `effects` leaves out, because they depend on
    /// more of the empire or the game than is judged.
    pub unlisted: Vec<String>,
    /// What stands in for `effects` and `unlisted` in the kinds of empire where they differ, but
    /// for a kind that does not settle which of `effects` hold.
    pub per_empire: Vec<TraitEmpireEffects>,
    /// Whether the game runs an effect when a leader gains it, such as adding to their age.
    pub gain_effect: bool,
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
    /// The word the game puts before the class of a leader of it, such as `Renowned`; `name`
    /// where it has none.
    pub rank: String,
    /// The colour the game writes `name` in, as `#rrggbb`; `None` when it has none of its own.
    pub color: Option<String>,
    pub tier: u32,
    /// A `sprite:` texture key, the mark at the left of a row about the leader.
    pub mark: Option<String>,
    /// Whether a leader of it doesn't count towards an empire's leader limit.
    pub outside_limit: bool,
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
                    .drawing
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
        self.leaders.leader_classes.iter().map(view).collect()
    }

    /// The install's names for a session to name systems, leaders and their traits by in
    /// descriptions and issues, as the map and the pages name them.
    pub fn session_names(&self) -> LocalisedNames {
        // A third of the traits are higher tiers named after their lowest.
        let tiers: HashMap<String, String> = self
            .leaders
            .leader_traits
            .iter()
            .filter(|def| self.loc.name(&def.key).is_none())
            .map(|def| {
                let chain = self.leaders.leader_traits.chain(&def.key);
                let name = self.leader_trait_name(&chain, self.leaders.leader_traits.tier(def));
                (def.key.clone(), name)
            })
            .collect();
        let loc = Arc::clone(&self.loc);
        let formats = Arc::clone(&self.loc);
        // Listing the models reads many scripts, so it waits for the first edit of one.
        let gd = self.clone();
        let models: OnceLock<HashMap<String, String>> = OnceLock::new();
        let labels = move || {
            let choices = gd.planet_model_choices().into_iter();
            choices.map(|model| (model.entity, model.label)).collect()
        };
        LocalisedNames::new(move |key| loc.get(key).or_else(|| tiers.get(key).cloned()))
            .with_format(move |name| formats.resolve_template(name))
            .with_models(move |entity| models.get_or_init(&labels).get(entity).cloned())
    }

    /// Every trait a leader can have, in definition order.
    pub fn leader_trait_views(&self) -> Vec<LeaderTraitView> {
        let headings = self.trait_headings();
        let levels = self.leaders.leader_traits.next_levels();
        self.leaders
            .leader_traits
            .iter()
            .map(|def| self.leader_trait_view(def, &headings, &levels))
            .collect()
    }

    fn leader_trait_view(
        &self,
        def: &LeaderTraitDef,
        headings: &Headings,
        levels: &NextLevels,
    ) -> LeaderTraitView {
        let chain = self.leaders.leader_traits.chain(&def.key);
        let tier = self.leaders.leader_traits.tier(def);
        let (effects, unlisted) = self.trait_effects(def, headings, None);
        let per_empire = self.trait_empire_effects(def, headings, (&effects, &unlisted));
        let desc = |def: &&LeaderTraitDef| self.loc.description(&format!("{}_desc", def.key));
        LeaderTraitView {
            key: def.key.clone(),
            name: self.leader_trait_name(&chain, tier),
            description: chain.iter().find_map(desc),
            classes: match &def.classes {
                TraitClasses::All => self
                    .leaders
                    .leader_classes
                    .iter()
                    .map(|c| c.key.clone())
                    .collect(),
                TraitClasses::Only(classes) => classes.clone(),
            },
            kind: def.kind,
            tier,
            replaces: self
                .leaders
                .leader_traits
                .lower(&def.key)
                .into_iter()
                .map(str::to_owned)
                .collect(),
            family: levels.lowest(&chain).to_owned(),
            opposites: def
                .opposites
                .iter()
                .filter(|key| self.leaders.leader_traits.get(key).is_some())
                .cloned()
                .collect(),
            dlcs: def.dlcs.clone(),
            effects,
            unlisted,
            per_empire,
            gain_effect: def.gain_effect,
            icon: self.trait_icon(&def.key, &def.icon),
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

    /// The texture key of the icon of the trait `key`, when the install has all its layers.
    pub(super) fn trait_icon(&self, key: &str, layers: &[IconLayer]) -> Option<String> {
        let there = |texture: &str| match texture.starts_with("GFX_") {
            true => self.drawing.sprites.resolve(texture, None).is_some(),
            false => self.layout.resolve_file(texture).is_some(),
        };
        let whole = !layers.is_empty() && layers.iter().all(|layer| there(&layer.texture));
        let key = TextureKey::leader_trait(key).filter(|_| whole)?;
        Some(key.to_string())
    }

    /// Every leader tier, in definition order, whose first is a new leader's.
    pub fn leader_tier_views(&self) -> Vec<LeaderTierView> {
        let mark = |tier| {
            self.drawing.sprites.resolve(TIER_MARKS, Some(tier))?;
            let marks = self.drawing.sprites.frame_count(TIER_MARKS).unwrap_or(1);
            let key = TextureKey::sprite(TIER_MARKS, Some(tier)).filter(|_| tier <= marks)?;
            Some(key.to_string())
        };
        let view = |def: &LeaderTierDef| {
            let word = def.key.strip_prefix("leader_tier_").unwrap_or(&def.key);
            let upper = word.to_ascii_uppercase();
            let title = format!("CLASS_TIER_{upper}");
            let name = self.loc.name(&title);
            let name = name.unwrap_or_else(|| self.loc.name_or_readable(word));
            let rank = self.loc.name(&format!("CLASS_PREFIX_{upper}"));
            let written = self.loc.rich(&title);
            LeaderTierView {
                key: def.key.clone(),
                rank: rank.unwrap_or_else(|| name.clone()),
                name,
                color: written
                    .and_then(|text| self.drawing.text_colors.first_in(&text))
                    .map(super::hex),
                tier: def.tier,
                mark: mark(def.tier),
                outside_limit: def.key == OUTSIDE_LIMIT,
            }
        };
        self.leaders.leader_tiers.iter().map(view).collect()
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
        self.leaders.council_positions.iter().map(view).collect()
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
