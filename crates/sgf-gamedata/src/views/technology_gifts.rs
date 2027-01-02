//! What a technology gives: what it unlocks and the modifiers it has, each with its picture.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::GameData;
use crate::loc::modifiers::modifier_amount;
use crate::registries::technologies::TechnologyDef;
use crate::registries::technology_unlocks::{ShipPartSort, Unlock, UnlockKind};

/// The longest name of something unlocked; anything longer is a sentence.
pub(super) const LONGEST_NAME: usize = 70;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UnlockView {
    pub name: String,
    /// `None` for something only the technology's own tooltip names.
    pub kind: Option<UnlockKind>,
    /// An `icon:` or `sprite:` texture key.
    pub icon: Option<String>,
    /// What the game says of it, with its icon and colour markup.
    pub description: Option<String>,
    /// What sort of ship part it is, for one of the base game's.
    pub part: Option<ShipPartSort>,
}

/// A modifier a technology gives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EffectView {
    pub name: String,
    /// How much of it, as the game's tooltip prints it: "+10%".
    pub amount: String,
    /// An `icon:` or `sprite:` texture key.
    pub icon: Option<String>,
}

/// Where the game keeps the icons of a kind, each under its key.
fn icon_folder(kind: UnlockKind) -> Option<&'static str> {
    Some(match kind {
        UnlockKind::Building => "gfx/interface/icons/buildings",
        UnlockKind::District => "gfx/interface/icons/districts",
        UnlockKind::Megastructure => "gfx/interface/icons/megastructures",
        UnlockKind::Decision => "gfx/interface/icons/decisions",
        UnlockKind::Job => "gfx/interface/icons/jobs",
        UnlockKind::Relic => "gfx/interface/icons/relics",
        UnlockKind::AscensionPerk => "gfx/interface/icons/ascension_perks",
        UnlockKind::Trait => "gfx/interface/icons/traits",
        _ => return None,
    })
}

/// The game's own icon for everything of a kind, for something with no picture of its own.
fn kind_icon(kind: Option<UnlockKind>) -> &'static str {
    let Some(kind) = kind else {
        return "gfx/interface/icons/concepts/concept_technology.dds";
    };
    match kind {
        UnlockKind::Ship | UnlockKind::ShipPart | UnlockKind::ShipSection => {
            "gfx/interface/icons/menu_icon_ship_designer.dds"
        }
        UnlockKind::Building => "gfx/interface/icons/text_icons/tooltip_building.dds",
        UnlockKind::District | UnlockKind::Zone => {
            "gfx/interface/icons/text_icons/tooltip_district.dds"
        }
        UnlockKind::Megastructure => "gfx/interface/icons/text_icons/text_icon_megastructure.dds",
        UnlockKind::Starbase => "gfx/interface/icons/new_spaceport.dds",
        UnlockKind::Army => "gfx/interface/icons/text_icons/text_icon_defense_army.dds",
        UnlockKind::Bombardment => {
            "gfx/interface/icons/modifiers/mod_ship_orbital_bombardment_mult.dds"
        }
        UnlockKind::Edict => "gfx/interface/icons/concepts/concept_edicts.dds",
        UnlockKind::Decision => "gfx/interface/icons/text_icons/tooltip_decision.dds",
        UnlockKind::Policy => "gfx/interface/icons/menu_icon_policies.dds",
        UnlockKind::AscensionPerk => "gfx/interface/icons/concepts/concept_ascension_perks.dds",
        UnlockKind::Resource => "gfx/interface/icons/menu_icon_strategic_resource.dds",
        UnlockKind::Job => "gfx/interface/icons/text_icons/tooltip_job.dds",
        UnlockKind::Relic => "gfx/interface/icons/icon_specimen.dds",
        UnlockKind::Trait => "gfx/interface/icons/trait_picks_icon.dds",
    }
}

impl GameData {
    pub(super) fn effect_views(&self, def: &TechnologyDef) -> Vec<EffectView> {
        let mut views: Vec<EffectView> = Vec::new();
        for (key, value) in (def.effects.iter()).filter(|(key, _)| self.loc.names_modifier(key)) {
            let view = EffectView {
                name: self.loc.modifier_name(key),
                amount: modifier_amount(key, *value),
                icon: self
                    .icon_key(&format!("gfx/interface/icons/modifiers/mod_{key}.dds"))
                    .or_else(|| self.sprite_key(&format!("GFX_mod_{key}"))),
            };
            if !views.contains(&view) {
                views.push(view);
            }
        }
        views
    }

    /// The icon `unlock` names, else the one the install has under its key.
    fn unlock_icon(&self, unlock: &Unlock) -> Option<String> {
        if unlock.kind == UnlockKind::Resource
            && let Some(icon) = self.resource_icon_key(&unlock.key)
        {
            return Some(icon);
        }
        let folder = icon_folder(unlock.kind);
        let called = |name: &str| {
            let filed = |file: &str| self.icon_key(&format!("{}/{file}.dds", folder?));
            self.icon_key(name)
                .or_else(|| filed(name))
                .or_else(|| {
                    filed(&format!("job_{name}")).filter(|_| unlock.kind == UnlockKind::Job)
                })
                .or_else(|| self.sprite_key(&format!("GFX_{name}")))
        };
        // A stage such as `gateway_restored` looks like what it is a stage of.
        let stage_of = || {
            let key = &unlock.key;
            (key.rmatch_indices('_')).find_map(|(end, _)| called(&key[..end]))
        };
        (unlock.icon.as_deref().and_then(called))
            .or_else(|| called(&unlock.key))
            .or_else(|| (unlock.kind == UnlockKind::Megastructure).then(stage_of)?)
            .or_else(|| self.icon_key(kind_icon(Some(unlock.kind))))
    }

    /// What `def` unlocks: what asks for it, then what only its own tooltip names.
    pub(super) fn unlock_views(&self, def: &TechnologyDef, found: &[Unlock]) -> Vec<UnlockView> {
        let plain =
            |name: &String| !name.contains(['$', '[']) && name.chars().count() < LONGEST_NAME;
        let mut told: HashSet<String> = HashSet::new();
        let mut views = Vec::new();
        for unlock in found {
            let name = unlock.names.iter().find_map(|key| self.loc.name(key));
            if let Some(name) = name.filter(plain)
                && told.insert(name.to_lowercase())
            {
                let said = |key: &String| {
                    (self.loc.rich(&format!("{key}_desc")))
                        .or_else(|| self.loc.rich(&format!("{key}_DESC")))
                };
                views.push(UnlockView {
                    name,
                    kind: Some(unlock.kind),
                    icon: self.unlock_icon(unlock),
                    description: unlock.names.iter().find_map(said),
                    part: unlock.part,
                });
            }
        }
        for key in &def.unlock_titles {
            // "Unlocks Building: Research Labs" names its kind first.
            let name = self.loc.name(key).map(|said| match said.split_once(": ") {
                Some((_, name)) => name.trim().to_owned(),
                None => said,
            });
            if let Some(name) = name.filter(plain)
                && told.insert(name.to_lowercase())
            {
                views.push(UnlockView {
                    name,
                    kind: None,
                    icon: self.icon_key(kind_icon(None)),
                    description: None,
                    part: None,
                });
            }
        }
        views
    }
}
