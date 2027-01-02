use std::sync::{Arc, OnceLock};

use crate::empires::technology_givers::Givers;
use crate::registries::defines::{DiplomacyDefines, TechnologyDeal};
use crate::registries::technology_unlocks::Unlocks;
use crate::{
    Authorities, Civics, Colors, CountryTypes, Ethics, Flags, Governments, PortraitSets, Portraits,
    PreFtlAges, Relics, SpeciesArchetypes, SpeciesClasses, SpeciesTraits, StrategicResources,
    Technologies, TechnologyCategories, TechnologyTiers, WarGoals,
};

/// What an empire and its species are made of.
#[derive(Debug, Clone)]
pub struct Empires {
    pub country_types: Arc<CountryTypes>,
    /// `common/ethics`, in definition order.
    pub ethics: Arc<Ethics>,
    /// `NGameplay.ETHOS_MAX_POINTS`: the points an empire's ethics take together.
    pub ethic_points: u32,
    /// How long a truce lasts, and where the words for relations begin.
    pub diplomacy: DiplomacyDefines,
    /// `common/governments/authorities`, in definition order.
    pub authorities: Arc<Authorities>,
    /// `common/governments`: the government types, in definition order.
    pub governments: Arc<Governments>,
    /// `common/governments/civics`: the civics and the origins, in definition order.
    pub civics: Arc<Civics>,
    /// `common/species_classes`: the archetype each class of species is of.
    pub species_classes: Arc<SpeciesClasses>,
    /// `common/species_archetypes`: the archetypes that take the traits of others.
    pub species_archetypes: Arc<SpeciesArchetypes>,
    /// The traits of `common/traits` that are a species' and no leader's, in definition order.
    pub species_traits: Arc<SpeciesTraits>,
    /// `gfx/portraits`: the portraits, their groups and what their asset selectors dress them in.
    pub portraits: Arc<Portraits>,
    /// `common/portrait_sets`: the portraits a species of each class can have.
    pub portrait_sets: Arc<PortraitSets>,
    pub colors: Arc<Colors>,
    /// `flags/`: the emblem and background `.dds` files a flag can use.
    pub flags: Arc<Flags>,
    /// `common/strategic_resources`: what an empire can store, in definition order.
    pub strategic_resources: Arc<StrategicResources>,
    /// `common/relics`, in definition order.
    pub relics: Arc<Relics>,
    /// `common/war_goals`, in definition order.
    pub war_goals: Arc<WarGoals>,
    /// `common/technology_ages/preftl`: the ages of a pre-FTL civilisation, first to last.
    pub pre_ftl_ages: Arc<PreFtlAges>,
    /// `common/technology`, in definition order.
    pub technologies: Arc<Technologies>,
    /// `common/technology/tier`: what opens each tier of technologies.
    pub technology_tiers: Arc<TechnologyTiers>,
    /// How the game deals an empire its research options.
    pub technology_deal: TechnologyDeal,
    pub technology_categories: Arc<TechnologyCategories>,
    /// What each technology unlocks, read the first time the technologies are asked for.
    pub(crate) technology_unlocks: Arc<OnceLock<Unlocks>>,
    /// What gives each technology, read with them.
    pub(crate) technology_givers: Arc<OnceLock<Givers>>,
}
