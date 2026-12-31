//! The traits a species can have, as the species page and its picker show them.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::GameData;
use crate::condition::Condition;
use crate::registries::species_classes::SpeciesClassDef;
use crate::registries::species_traits::{AnySpecies, SpeciesTraitDef, SpeciesTraitEffects};
use crate::registries::trait_effects::{Scale, TraitModifier};
use crate::views::trait_effects::{Told, TraitEffectsView};

/// What sort of trait it is, by what the game says it costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SpeciesTraitKind {
    /// It takes trait points.
    Positive,
    /// It gives trait points.
    Negative,
    /// It is free or has no price, and says which planets suit the species.
    Climate,
    /// It is free or has no price: what a species is made of, or what an event gave it.
    Other,
}

/// What a trait that says which planets suit a species is to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum ClimateTrait {
    /// A climate preference, of which a species usually has one.
    Preference {
        /// The species classes the game surely offers it to while keeping it from others, whose
        /// species are expected to have a preference. One open to every class tells nothing.
        expected_of: Vec<String>,
    },
    /// One the game sets beside a preference.
    Beside,
}

/// A trait a species can have.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpeciesTraitView {
    pub key: String,
    /// Its localised name, or the key made readable.
    pub name: String,
    /// Its flavour text; `None` when the install has none.
    pub description: Option<String>,
    pub kind: SpeciesTraitKind,
    /// `None` for a trait that isn't of a climate, and for one that adjusts it for trait points.
    pub climate: Option<ClimateTrait>,
    /// The trait points it takes, or gives when below 0; `None` for one the game sets no price
    /// for.
    pub cost: Option<f64>,
    /// Whether the game keeps it out of its lists, as one of its own workings.
    pub hidden: bool,
    /// The species traits a species cannot have beside it, whichever of the two says so.
    pub opposites: Vec<String>,
    /// The species classes the game does not offer it to when a species is made or modified; its
    /// own scripts may give it to them anyway. A class nothing in the install settles is left out.
    pub barred_classes: Vec<String>,
    /// The portraits it is open to in every class.
    pub portraits: Vec<String>,
    /// The species classes the game gives it back to when a species has lost it.
    pub put_back_for: Vec<String>,
    /// What it does, as the game's tooltip lists it: none, or one group without a heading.
    pub effects: Vec<TraitEffectsView>,
    /// Whether it may do more than `effects` lists.
    pub unlisted: bool,
    /// A `leader_trait:` texture key, whose image is the finished icon; `None` when the
    /// install lacks a part of it.
    pub icon: Option<String>,
    /// The mod whose file defines it; `None` for the base game.
    pub source: Option<String>,
}

impl GameData {
    /// Every trait a species can have, in definition order.
    pub fn species_trait_views(&self) -> Vec<SpeciesTraitView> {
        (self.empires.species_traits.iter())
            .map(|def| self.species_trait_view(def))
            .collect()
    }

    fn species_trait_view(&self, def: &SpeciesTraitDef) -> SpeciesTraitView {
        let key = def.key.as_str();
        let (lines, unlisted) = self.species_trait_lines(&def.effects);
        let group = TraitEffectsView {
            heading: None,
            who: Vec::new(),
            except: Vec::new(),
            per_level: false,
            classes: Vec::new(),
            lines,
        };
        SpeciesTraitView {
            key: def.key.clone(),
            name: (self.loc.name(key)).unwrap_or_else(|| {
                let words = key.strip_prefix("trait_").unwrap_or(key);
                self.loc.name_or_readable(words)
            }),
            description: self.loc.description(&format!("{key}_desc")),
            kind: self.species_trait_kind(def),
            climate: self.climate_trait(def),
            cost: def.cost,
            hidden: def.hidden,
            opposites: self.species_trait_opposites(def),
            barred_classes: self.classes_that(|class| self.offers(def, class) == Some(false)),
            portraits: def.portraits.clone(),
            put_back_for: self.classes_that(|(_, class)| class.own_trait.as_deref() == Some(key)),
            effects: Some(group)
                .filter(|group| !group.lines.is_empty())
                .into_iter()
                .collect(),
            unlisted,
            icon: self.trait_icon(key, &def.icon),
            source: self.layout.mod_of(&def.source),
        }
    }

    fn species_trait_kind(&self, def: &SpeciesTraitDef) -> SpeciesTraitKind {
        match def.cost {
            Some(cost) if cost > 0.0 => SpeciesTraitKind::Positive,
            Some(cost) if cost < 0.0 => SpeciesTraitKind::Negative,
            _ if def.climate || self.names_climate(def) => SpeciesTraitKind::Climate,
            _ => SpeciesTraitKind::Other,
        }
    }

    /// Whether it is named for a planet class, which is where the game reads the one a preference
    /// is for.
    fn names_climate(&self, def: &SpeciesTraitDef) -> bool {
        (def.key.strip_prefix("trait_"))
            .and_then(|name| name.strip_suffix("_preference"))
            .is_some_and(|class| self.bodies.planet_classes.get(class).is_some())
    }

    fn climate_trait(&self, def: &SpeciesTraitDef) -> Option<ClimateTrait> {
        let climate = self.names_climate(def)
            || def.auto_climate
            || self.species_trait_kind(def) == SpeciesTraitKind::Climate;
        if !climate {
            return None;
        }
        if def.auto_climate || def.hidden {
            return Some(ClimateTrait::Beside);
        }
        let that = |offered| self.classes_that(|class| self.offers(def, class) == Some(offered));
        let expected_of = match that(false).is_empty() {
            true => Vec::new(),
            false => that(true),
        };
        Some(ClimateTrait::Preference { expected_of })
    }

    fn species_trait_opposites(&self, def: &SpeciesTraitDef) -> Vec<String> {
        let known = |key: &&String| self.empires.species_traits.get(key).is_some();
        let naming_it = (self.empires.species_traits.iter())
            .filter(|other| other.opposites.contains(&def.key))
            .map(|other| &other.key);
        let mut out: Vec<String> = Vec::new();
        for key in def.opposites.iter().filter(known).chain(naming_it) {
            if *key != def.key && !out.contains(key) {
                out.push(key.clone());
            }
        }
        out
    }

    fn classes_that(&self, holds: impl Fn((&str, &SpeciesClassDef)) -> bool) -> Vec<String> {
        (self.empires.species_classes.entries())
            .filter(|class| holds(*class))
            .map(|(key, _)| key.to_owned())
            .collect()
    }

    /// Whether the game offers `def` to a species of `class`; `None` where only an archetype no
    /// file defines would settle it.
    fn offers(
        &self,
        def: &SpeciesTraitDef,
        (key, class): (&str, &SpeciesClassDef),
    ) -> Option<bool> {
        let listed = |list: &[String], key: &str| list.iter().any(|each| each == key);
        if !def.classes.is_empty() && !listed(&def.classes, key) {
            return Some(false);
        }
        if def.archetypes.is_empty() {
            return Some(true);
        }
        let name = class.archetype.as_deref()?;
        let archetype = self.empires.species_archetypes.get(name)?;
        let mut takes = std::iter::once(name).chain(archetype.inherits.iter().map(|s| &**s));
        Some(takes.any(|each| listed(&def.archetypes, each)))
    }

    /// The lines of the game's tooltip, and whether the trait does more.
    fn species_trait_lines(&self, def: &SpeciesTraitEffects) -> (Vec<String>, bool) {
        let texts = &def.told;
        let exclusive = || texts.descriptions.iter().filter(|each| each.exclusive);
        let mut told = Told::default();
        told.unlisted =
            def.silent || exclusive().any(|each| self.holds_for_any(each.when.as_ref()).is_none());
        if let Some(only) =
            exclusive().find(|each| self.holds_for_any(each.when.as_ref()) == Some(true))
        {
            return (told.strings(self.trait_text(&only.text)), told.unlisted);
        }
        let mut lines = Vec::new();
        match &texts.tooltip {
            Some(own) => lines.extend(told.strings(self.trait_text(own))),
            None => {
                for block in &texts.modifiers {
                    lines.extend(self.species_block_lines(block, &mut told));
                }
            }
        }
        let flags = [
            (texts.immortal, "TRAIT_IMMORTAL_LEADERS"),
            (def.infertile, "TRAIT_INFERTILE"),
            (def.forced_happiness, "TRAIT_FORCED_HAPPINESS"),
            (def.improves_leaders, "TRAIT_IMPROVES_LEADERS"),
        ];
        let flags = flags.into_iter().filter(|(has, _)| *has);
        let added = texts.added_tooltips.iter().map(String::as_str);
        for key in flags.map(|(_, key)| key).chain(added) {
            lines.extend(told.strings(self.trait_text(key)));
        }
        for each in &texts.descriptions {
            match self.holds_for_any(each.when.as_ref()) {
                Some(true) => lines.extend(told.strings(self.trait_text(&each.text))),
                Some(false) => {}
                None => told.unlisted = true,
            }
        }
        let has_own_text = texts.tooltip.is_some() || !texts.added_tooltips.is_empty();
        told.unlisted |= def.resources && !has_own_text;
        let mut once: Vec<String> = Vec::new();
        for line in lines {
            if !once.contains(&line) {
                once.push(line);
            }
        }
        (once, told.unlisted)
    }

    /// The lines of `block` where it surely applies.
    fn species_block_lines(&self, block: &TraitModifier, told: &mut Told) -> Vec<String> {
        let by = match &block.scale {
            Scale::By(by) => Some(*by),
            Scale::Value(name) => (self.script_values.get(name))
                .and_then(|def| def.value.as_ref()?.settled(&self.any_species())),
            Scale::Skill | Scale::Unknown => None,
        };
        match (self.holds_for_any(block.when.as_ref()), by) {
            (Some(false), _) => Vec::new(),
            (Some(true), Some(by)) => {
                let mut lines = self.block_lines(block, by, told);
                for key in &block.tooltips {
                    lines.extend(told.strings(self.trait_text(key)));
                }
                lines
            }
            _ => {
                told.unlisted = true;
                Vec::new()
            }
        }
    }

    fn any_species(&self) -> AnySpecies<'_> {
        AnySpecies(&self.scripted_triggers)
    }

    fn holds_for_any(&self, when: Option<&Condition>) -> Option<bool> {
        when.map_or(Some(true), |when| when.evaluate(&self.any_species()))
    }
}
