//! The card of a system the player saved: what [`super::merge`] shows of a layout, but exact,
//! since nothing of it is rolled.

use sgf_core::ops::{BodyKind, BodyName, BodySpec, GivenName, NewModifier};
use sgf_core::saved_system::KeptSystem;

use super::{Drawn, Feature, PickSummary, PlantingKind, Reach, Span, merge_reaches, plant, push};
use crate::GameData;
use crate::generate::layouts::notable;
use crate::loc::localisation::Localisation;
use crate::saved_systems::{added_marks, defines_anomaly, is_asteroid};

/// The card of `system`, filed under `star_class`. What the install does not define has its key
/// made readable for a name, and so has everything without an install.
pub(crate) fn kept_summary(
    gd: Option<&GameData>,
    star_class: &str,
    system: &KeptSystem,
) -> PickSummary {
    let loc_of_none = Localisation::default();
    let loc = gd.map_or(&loc_of_none, |gd| &*gd.loc);
    let around: Vec<&BodySpec> = system.star.moons.iter().chain(&system.planets).collect();
    let orbiters: Vec<&BodySpec> = around
        .iter()
        .flat_map(|&body| match body.kind {
            BodyKind::Star => body.moons.iter().collect(),
            BodyKind::Planet | BodyKind::Asteroid => vec![body],
        })
        .collect();
    let asteroid =
        |body: &BodySpec| body.kind == BodyKind::Asteroid || is_asteroid(gd, &body.class);
    let asteroids = orbiters.iter().filter(|body| asteroid(body)).count() as u32;
    let mut reach = Reach {
        stars: vec![star_class.to_owned()],
        planets: exactly(orbiters.len() as u32 - asteroids),
        max_moons: orbiters.iter().map(|b| b.moons.len()).max().unwrap_or(0) as u32,
        belts: system.belts.len() as u32,
        belt_kinds: Vec::new(),
        asteroids: exactly(asteroids),
        named: Vec::new(),
        notable: Vec::new(),
        modifiers: Vec::new(),
        rings: orbiters.iter().any(|body| body.ring),
    };
    for belt in &system.belts {
        push(&mut reach.belt_kinds, &belt.kind);
    }
    let own = gd.and_then(|gd| gd.star_classes.get(star_class));
    let of_class = |class: &str| own.is_some_and(|own| own.planet_keys().any(|key| key == class));
    let mut named_bodies: Vec<Feature> = Vec::new();
    let mut modifiers: Vec<Feature> = Vec::new();
    add_modifiers(gd, loc, &mut modifiers, &system.star.modifiers);
    let mut bodies = around;
    bodies.reverse();
    while let Some(body) = bodies.pop() {
        bodies.extend(body.moons.iter().rev());
        if let Some(given) = &body.name {
            add_name(loc, &mut named_bodies, given);
        }
        let unknown = |gd: &GameData| gd.planet_classes.get(&body.class).is_none();
        if let Some(gd) = gd
            && (unknown(gd) || notable(gd, &body.class))
            && !asteroid(body)
            && !(body.kind == BodyKind::Star && of_class(&body.class))
        {
            push(&mut reach.notable, &body.class);
        }
        add_modifiers(gd, loc, &mut modifiers, &body.modifiers);
    }
    for habitat in &system.habitats {
        if let Some(given) = &habitat.name {
            add_name(loc, &mut named_bodies, given);
        }
        add_modifiers(gd, loc, &mut modifiers, &habitat.modifiers);
    }
    let mut comes_with = Vec::new();
    for anomaly in &system.anomalies {
        if gd.is_none_or(|gd| defines_anomaly(gd, &anomaly.category)) {
            plant(
                &mut comes_with,
                loc,
                PlantingKind::Anomaly,
                &anomaly.category,
            );
        }
    }
    for site in &system.dig_sites {
        if gd.is_none_or(|gd| gd.dig_site_start(&site.site_type).is_some()) {
            plant(&mut comes_with, loc, PlantingKind::DigSite, &site.site_type);
        }
    }
    for habitat in &system.habitats {
        plant(&mut comes_with, loc, PlantingKind::Habitat, &habitat.class);
    }
    for row in &system.megastructures {
        if gd.is_none_or(|gd| added_marks(gd, &row.kind).is_some()) {
            plant(&mut comes_with, loc, PlantingKind::Megastructure, &row.kind);
        }
    }
    PickSummary {
        named_bodies,
        modifiers,
        comes_with,
        ..merge_reaches(loc, &[reach], Drawn::One)
    }
}

fn add_name(loc: &Localisation, to: &mut Vec<Feature>, given: &GivenName) {
    add(to, given.name.text(), || match &given.name {
        BodyName::Typed(name) => name.clone(),
        BodyName::Fixed(key) => loc.name_or_readable(key),
    });
}

/// The modifiers `held`, one written as its feature alone by the feature.
fn add_modifiers(
    gd: Option<&GameData>,
    loc: &Localisation,
    to: &mut Vec<Feature>,
    held: &[NewModifier],
) {
    for held in held {
        let key = match (&held.feature, held.days.is_empty()) {
            (Some(feature), true) => feature,
            _ => &held.modifier,
        };
        let view = || gd.and_then(|gd| gd.modifier_view(key));
        add(to, key, || {
            view().map_or_else(|| loc.name_or_readable(key), |view| view.name)
        });
    }
}

fn add(to: &mut Vec<Feature>, key: &str, name: impl FnOnce() -> String) {
    if !to.iter().any(|held| held.key == key) {
        to.push(Feature {
            key: key.to_owned(),
            name: name(),
            every: true,
        });
    }
}

fn exactly(n: u32) -> Span {
    Span { min: n, max: n }
}
