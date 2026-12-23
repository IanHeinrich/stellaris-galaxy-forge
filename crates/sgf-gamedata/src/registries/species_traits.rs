//! The traits of `common/traits` a species can have: every one without a `leader_class`. The
//! format is in the install's `common/traits/000_documentation_species_traits.txt`.

use std::path::PathBuf;

use crate::condition::{Condition, Subject};
use crate::install::script::{Def, list_items};
use crate::registries::named_colors::NamedColors;
use crate::registries::registry::InOrder;
use crate::registries::scripted_triggers::ScriptedTriggers;
use crate::registries::species_classes::LeaderAges;
use crate::registries::trait_effects::{EffectScope, TraitEffects, TraitModifier};
use crate::registries::traits::{IconLayer, layers};

/// Where the icon of a trait that names none is, by the trait's key.
const ICONS: &str = "gfx/interface/icons/traits";

pub type SpeciesTraits = InOrder<SpeciesTraitDef>;

#[derive(Debug, Clone, PartialEq)]
pub struct SpeciesTraitDef {
    pub key: String,
    /// The trait points it takes, or gives when below 0. One the game changes with conditions has
    /// what it starts from.
    pub cost: Option<f64>,
    /// Whether its definition says which planets suit the species.
    pub climate: bool,
    /// `auto_mod_habitability = yes`: the game picks a climate for the species by it.
    pub auto_climate: bool,
    /// `hidden = yes`: the game does not list it on a species.
    pub hidden: bool,
    /// `opposites`: the traits a species cannot have beside it.
    pub opposites: Vec<String>,
    /// The archetypes whose species can have it; empty for any, and for one that a condition
    /// opens to more.
    pub archetypes: Vec<String>,
    /// The classes whose species can have it, in the same way.
    pub classes: Vec<String>,
    /// `portrait_override`: the portraits whose species can have it whatever their class.
    pub portraits: Vec<String>,
    pub effects: SpeciesTraitEffects,
    /// The ages it gives new leaders of the species.
    pub leader_ages: Option<LeaderAges>,
    /// Its icon from the bottom up.
    pub icon: Vec<IconLayer>,
    /// The definition file it was read from.
    pub source: PathBuf,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpeciesTraitEffects {
    /// Its texts and flags, with the modifier blocks the game's tooltip lists.
    pub told: TraitEffects,
    /// `infertile = yes`.
    pub infertile: bool,
    /// `forced_happiness = yes`.
    pub forced_happiness: bool,
    /// `improves_leaders = yes`.
    pub improves_leaders: bool,
    /// Whether it changes what a pop eats or makes, which the game's tooltip leaves to a text of
    /// the trait's own.
    pub resources: bool,
    /// Whether it does something the game's tooltip never lists, such as a modifier of the planet
    /// its pops are on.
    pub silent: bool,
}

pub(super) fn read(
    key: String,
    def: Def,
    triggers: &ScriptedTriggers,
    colours: &NamedColors,
) -> SpeciesTraitDef {
    let (node, src) = (&def.node, &def.src);
    // A class a condition may let in is not known to be kept out.
    let unless = |opened: &str, key: &str| {
        let opened = node.find(opened, src).is_some_and(|when| {
            Condition::of_def(when, &def).evaluate(&AnySpecies(triggers)) != Some(false)
        });
        match opened {
            true => Vec::new(),
            false => list_items(node, key, src),
        }
    };
    let auto_climate = def.flag("auto_mod_habitability");
    let mut icon = layers(&def, triggers, colours);
    if icon.is_empty() {
        icon.push(IconLayer {
            texture: format!("{ICONS}/{key}.dds"),
            tint: None,
        });
    }
    SpeciesTraitDef {
        cost: def
            .number("cost")
            .or_else(|| def.number_in(node.find("cost", src)?, "base")),
        climate: auto_climate
            || def.scalar("ideal_planet_class").is_some()
            || !list_items(node, "bound_to_planet_classes", src).is_empty(),
        auto_climate,
        hidden: def.flag("hidden"),
        opposites: list_items(node, "opposites", src),
        archetypes: unless("archetype_override", "allowed_archetypes"),
        classes: unless("species_class_override", "species_class"),
        portraits: list_items(node, "portrait_override", src),
        effects: SpeciesTraitEffects::read(&def),
        leader_ages: LeaderAges::read(&def),
        icon,
        key,
        source: def.file,
    }
}

impl SpeciesTraitEffects {
    fn read(def: &Def) -> Self {
        let (node, src) = (&def.node, &def.src);
        let mut modifiers = Vec::new();
        let mut resources = false;
        let mut silent = def.scalar("sapient") == Some("no");
        for block in node.children() {
            match block.key_str(src) {
                Some("modifier") => {
                    modifiers.push(TraitModifier::read(EffectScope::Species, false, block, def));
                }
                Some("triggered_species_modifier") => {
                    modifiers.push(TraitModifier::read(EffectScope::Species, true, block, def));
                }
                Some("resources") => resources |= !block.children().is_empty(),
                Some(key) if key == "forced_integration" || key.contains("modifier") => {
                    silent |= !block.children().is_empty();
                }
                _ => {}
            }
        }
        Self {
            told: TraitEffects {
                modifiers,
                ..TraitEffects::read(def)
            },
            infertile: def.flag("infertile"),
            forced_happiness: def.flag("forced_happiness"),
            improves_leaders: def.flag("improves_leaders"),
            resources,
            silent,
        }
    }
}

/// A species in a game with every DLC, of which nothing else is known.
pub(crate) struct AnySpecies<'a>(pub(crate) &'a ScriptedTriggers);

impl Subject for AnySpecies<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        matches!(leaf, Condition::HostDlc(_)).then_some(true)
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        Some(self.0)
    }
}
