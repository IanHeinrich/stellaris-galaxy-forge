//! What a saved system holds that an install does not define.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use sgf_core::saved_system::SavedSystem;
use ts_rs::TS;

use super::{bodies, defines_anomaly, kept_marks, refiled};
use crate::GameData;

/// What of a saved system an install does not define.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MissingContent {
    pub kind: MissingKind,
    pub key: String,
    /// The mod it comes from, by name, when the file says.
    pub source: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MissingKind {
    StarClass,
    PlanetClass,
    Deposit,
    Modifier,
    PlanetFeature,
    AsteroidBelt,
    Anomaly,
    DigSite,
    Megastructure,
}

/// What `saved` holds that the install does not define, each once, by kind and key. Its
/// initializer is not listed, nor a star class that [`add_op`] replaces.
pub fn missing(gd: &GameData, saved: &SavedSystem) -> Vec<MissingContent> {
    let system = &saved.system;
    let mut missing: BTreeSet<(MissingKind, &str)> = BTreeSet::new();
    let mut check = |known: bool, kind: MissingKind, key| {
        if !known {
            missing.insert((kind, key));
        }
    };
    let star_class = system.star_class.as_str();
    let known = gd.bodies.star_classes.get(star_class).is_some() || refiled(gd, system).is_some();
    check(known, MissingKind::StarClass, star_class);
    for belt in &system.belts {
        let known = gd.bodies.asteroid_belts.get(&belt.kind).is_some();
        check(known, MissingKind::AsteroidBelt, &belt.kind);
    }
    let placed = bodies(system)
        .into_iter()
        .map(|body| (&body.class, &body.deposits, &body.modifiers));
    let habitats = (system.habitats.iter())
        .map(|habitat| (&habitat.class, &habitat.deposits, &habitat.modifiers));
    let sections = (system.sections.iter())
        .map(|section| (&section.class, &section.deposits, &section.modifiers));
    for (class, deposits, modifiers) in placed.chain(habitats).chain(sections) {
        let known = gd.bodies.planet_classes.get(class).is_some();
        check(known, MissingKind::PlanetClass, class);
        for deposit in deposits {
            let known = gd.bodies.deposits.get(deposit).is_some();
            check(known, MissingKind::Deposit, deposit);
        }
        for held in modifiers {
            // With no days it is written as its feature alone, and `modifier` is only a guess
            // from the feature's name.
            if !held.days.is_empty() {
                let known = gd.bodies.static_modifiers.get(&held.modifier).is_some();
                check(known, MissingKind::Modifier, &held.modifier);
            }
            if let Some(feature) = &held.feature {
                let known = gd.bodies.planet_modifiers.get(feature).is_some();
                check(known, MissingKind::PlanetFeature, feature);
            }
        }
    }
    for anomaly in &system.anomalies {
        let known = defines_anomaly(gd, &anomaly.category);
        check(known, MissingKind::Anomaly, &anomaly.category);
    }
    for site in &system.dig_sites {
        let known = gd.dig_site_start(&site.site_type).is_some();
        check(known, MissingKind::DigSite, &site.site_type);
    }
    for row in &system.megastructures {
        let known = kept_marks(gd, &row.kind).is_some();
        check(known, MissingKind::Megastructure, &row.kind);
    }
    missing
        .into_iter()
        .map(|(kind, key)| MissingContent {
            kind,
            key: key.to_owned(),
            source: saved.mods.get(key).cloned(),
        })
        .collect()
}
