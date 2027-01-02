use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};

use crate::{
    AmbientObjects, AnomalyCategories, AsteroidBelts, ColonyNeeds, ColonyTypes, DepositCategories,
    DepositDefines, Deposits, DigSiteTypes, Districts, PlanetClasses, PlanetLists, PlanetModifiers,
    StarClasses, StarLists, StaticModifiers, TerraformLinks,
};

/// The stars, planets and belts of a system, and what can be on or around them.
#[derive(Debug, Clone)]
pub struct Bodies {
    pub star_classes: Arc<StarClasses>,
    /// `common/star_classes/randomizers`: the `rl_` lists an initializer draws its star from.
    pub star_lists: Arc<StarLists>,
    pub planet_classes: Arc<PlanetClasses>,
    /// `common/planet_classes` as read, before [`crate::GameData::derive`] marks them.
    pub(crate) read_classes: Arc<PlanetClasses>,
    /// `common/planet_classes`' `rl_` lists an initializer's body draws its class from.
    pub planet_lists: Arc<PlanetLists>,
    /// `common/terraform`: the modifier that lets a planet class be terraformed, by class.
    pub terraform_links: Arc<TerraformLinks>,
    /// `common/districts`: the planets each district stands on and what it converts to.
    pub districts: Arc<Districts>,
    pub colony_types: Arc<ColonyTypes>,
    /// `common/zones` and `common/buildings`: the deposits one of which each needs.
    pub colony_needs: Arc<ColonyNeeds>,
    pub deposits: Arc<Deposits>,
    pub deposit_categories: Arc<DepositCategories>,
    /// `NGameplay`'s deposit counts and Resource Abundance range.
    pub deposit_defines: Arc<DepositDefines>,
    pub static_modifiers: Arc<StaticModifiers>,
    pub planet_modifiers: Arc<PlanetModifiers>,
    /// Every modifier key the scripts add with a system as the scope, worked out the first
    /// time a system's modifiers are asked for.
    pub(crate) system_modifiers: Arc<OnceLock<BTreeSet<String>>>,
    /// `common/anomalies`: the categories a planet's `anomaly` names.
    pub anomaly_categories: Arc<AnomalyCategories>,
    /// `common/archaeological_site_types`: the dig sites a planet can hold.
    pub dig_site_types: Arc<DigSiteTypes>,
    /// `NGameplay.ARCHAEOLOGICAL_SITE_DISCOVERY_DAYS`: what an untouched dig site has left.
    pub dig_site_days: u32,
    pub asteroid_belts: Arc<AsteroidBelts>,
    /// `common/ambient_objects`: what a `create_ambient_object` can place in a system.
    pub ambient_objects: Arc<AmbientObjects>,
    /// The ambient objects the initializers create, by type, worked out the first time they
    /// are asked for.
    pub(crate) ambient_placed: Arc<OnceLock<BTreeMap<String, Vec<String>>>>,
}
