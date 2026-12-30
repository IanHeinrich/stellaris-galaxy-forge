//! What the install adds to a system kept in a file: what the megastructures of its save put on its
//! bodies, the flags its layout sets, the mods its classes and layout come from, what of it an
//! install lacks, the star class and layout it is added under, and how a list shows it.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sgf_core::archive;
use sgf_core::ops::rules::FURNACE_ENTITY;
use sgf_core::ops::{
    BodyKind, BodyName, BodySpec, LaneEnd, MegastructureDismantle, Op, OpError, SpecAnomaly,
    SpecBody, SystemAdd, SystemExtras,
};
use sgf_core::projections::galaxy::display_name;
use sgf_core::projections::name::NameTemplate;
use sgf_core::saved_system::{
    ASTEROID_CLASS_PREFIX, KeptDigSite, KeptSystem, LayoutFlags, LeftBehind, SavedSystem,
};
use sgf_core::session::Session;
use ts_rs::TS;

use crate::GameData;
use crate::construction::body_marks::marks;
use crate::construction::{Effect, Target};
use crate::generate::body_effects;
use crate::generate::layouts::star_flags;
use crate::generate::multi_star::file_star_class;
use crate::generate::summary::{PickSummary, bodies as layout_bodies, kept_summary};
use crate::generate::{layouts_for, new_site};
use crate::initializers::Initializer;
use crate::install::walk::once;
use crate::registries::megastructures::MegastructureDef;
use crate::special::category;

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
}

/// A saved system as the Add a system window lists it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SavedSystemPick {
    /// Which of the saved systems it is, whatever its name.
    pub id: String,
    pub name: BodyName,
    /// The day it was saved, `YYYY-MM-DD`.
    pub saved: String,
    /// The game version of the save it is from.
    pub game: String,
    pub summary: PickSummary,
    /// What of it the install does not define; empty without an install.
    pub missing: Vec<MissingContent>,
}

impl SavedSystemPick {
    pub fn of(gd: Option<&GameData>, id: String, saved: &SavedSystem) -> Self {
        Self {
            id,
            name: saved.system.name.clone(),
            saved: saved.saved.clone(),
            game: saved.game.clone(),
            summary: summary(gd, &saved.system),
            missing: gd.map_or_else(Vec::new, |gd| missing(gd, saved)),
        }
    }
}

/// The card of `system`, under the star class [`add_op`] files it under.
pub fn summary(gd: Option<&GameData>, system: &KeptSystem) -> PickSummary {
    let refiled = gd.and_then(|gd| refiled(gd, system));
    let star_class = refiled.as_deref().unwrap_or(&system.star_class);
    kept_summary(gd, star_class, system)
}

/// `name` as the app shows it, with or without an install.
pub fn name_text(gd: Option<&GameData>, name: &BodyName) -> String {
    match (name, gd) {
        (BodyName::Typed(name), _) => name.clone(),
        (BodyName::Fixed(key), Some(gd)) => gd.loc.resolve_template(&NameTemplate::plain(key)),
        (BodyName::Fixed(key), None) => display_name(key),
    }
}

/// Whether the install makes planet class `class` an asteroid, or by its key where it can't say.
pub fn is_asteroid(gd: Option<&GameData>, class: &str) -> bool {
    gd.and_then(|gd| gd.planet_classes.get(class))
        .map_or(class.starts_with(ASTEROID_CLASS_PREFIX), |def| def.asteroid)
}

/// What the megastructures standing in `system` left on its bodies: the modifiers and deposits
/// their dismantling takes back and their construction adds. A type the install does not define
/// adds nothing.
pub fn megastructures_left(
    gd: &GameData,
    session: &Session,
    system: u32,
) -> Result<MegastructureDismantle, OpError> {
    Ok(left_by(gd, &standing(gd, session, system)?))
}

/// The types of the megastructures standing in `system`, each once, that the install defines.
fn standing<'g>(
    gd: &'g GameData,
    session: &Session,
    system: u32,
) -> Result<Vec<&'g MegastructureDef>, OpError> {
    let details = session.details()?;
    let rows = details.raw(system).map_or(&[][..], |d| &d.megastructures);
    let kinds: BTreeSet<&str> = rows.iter().map(|m| m.kind.as_str()).collect();
    let defs = kinds.into_iter();
    Ok(defs
        .filter_map(|kind| gd.megastructures.get(kind))
        .collect())
}

fn left_by(gd: &GameData, types: &[&MegastructureDef]) -> MegastructureDismantle {
    let mut left = MegastructureDismantle::default();
    for def in types {
        let modifiers = def.dismantle.modifiers.iter().cloned();
        for modifier in modifiers.chain(marks(gd, def).modifiers) {
            once(&mut left.modifiers, modifier);
        }
        let steps = def.construction.steps.iter();
        let added = steps.filter_map(|step| match (&step.on, &step.effect) {
            (Target::Host(_) | Target::Planets(_), Effect::AddDeposit(deposit)) => Some(deposit),
            _ => None,
        });
        for deposit in def.dismantle.deposits.iter().chain(added) {
            once(&mut left.deposits, deposit.clone());
        }
    }
    left
}

/// The flags the script of the layout `initializer` sets; none for a layout the install lacks, or
/// an empire's start.
fn layout_flags(gd: &GameData, initializer: &str) -> LayoutFlags {
    let Some(init) = own_layout(gd, initializer) else {
        return LayoutFlags::default();
    };
    let planet = layout_bodies(init).flat_map(|body| body_effects::flags(&body.effects));
    LayoutFlags {
        star: star_flags(init),
        planet: planet.map(str::to_owned).collect(),
    }
}

/// Take off `system` the flags `set` lacks.
fn keep_flags(system: &mut KeptSystem, set: &LayoutFlags) {
    fn of(body: &mut BodySpec, set: &[String]) {
        body.flags.retain(|flag| set.contains(flag));
        body.moons.iter_mut().for_each(|moon| of(moon, set));
    }
    system.flags.retain(|flag| set.star.contains(flag));
    of(&mut system.star, &set.planet);
    let planets = system.planets.iter_mut();
    planets.for_each(|planet| of(planet, &set.planet));
}

/// Give the bodies an Arc Furnace hides their class's own model again.
fn unhide(body: &mut BodySpec) {
    if body.entity_name.as_deref() == Some(FURNACE_ENTITY) {
        body.entity_name = None;
    }
    body.moons.iter_mut().for_each(unhide);
}

/// System `system` of `session`'s save as the file that keeps it, dated `saved`, a real-world
/// `YYYY-MM-DD`, and what the file leaves behind. Without an install it names no mod, and what
/// the system's megastructures left on its bodies stays. The flags its layout's script sets are
/// kept only with an install.
pub fn keep(
    gd: Option<&GameData>,
    session: &Session,
    system: u32,
    saved: String,
) -> Result<(SavedSystem, Vec<LeftBehind>), OpError> {
    let save = session.save("errors.doing.keep_system")?;
    let mut gone = MegastructureDismantle::default();
    let mut hidden = false;
    if let Some(gd) = gd {
        let types = standing(gd, session, system)?;
        gone = left_by(gd, &types);
        hidden = types.iter().any(|def| marks(gd, def).furnace_model);
    }
    let node = session.graph().systems.get(&system);
    let flags = gd
        .zip(node)
        .map_or_else(LayoutFlags::default, |(gd, node)| {
            layout_flags(gd, &node.initializer)
        });
    let mut kept = save.keep_system(system, &gone, &flags)?;
    if hidden {
        unhide(&mut kept.system.star);
        kept.system.planets.iter_mut().for_each(unhide);
    }
    let game = archive::parse_meta(session.doc().meta())
        .map(|meta| meta.version)
        .unwrap_or_default();
    let mods = gd.map_or_else(BTreeMap::new, |gd| sources(gd, &kept.system));
    Ok((SavedSystem::new(kept.system, &game, saved, mods), kept.left))
}

/// The mod each class and the layout of `system` come from, by key; the base game's are left out.
fn sources(gd: &GameData, system: &KeptSystem) -> BTreeMap<String, String> {
    let named = |key: &str, source: Option<String>| Some((key.to_owned(), source?));
    bodies(system)
        .into_iter()
        .filter_map(|body| named(&body.class, gd.planet_class_source(&body.class)))
        .chain(named(
            &system.star_class,
            gd.star_class_source(&system.star_class),
        ))
        .chain(named(
            &system.initializer,
            gd.initializer_source(&system.initializer),
        ))
        .collect()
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
    let known = gd.star_classes.get(star_class).is_some() || refiled(gd, system).is_some();
    check(known, MissingKind::StarClass, star_class);
    for belt in &system.belts {
        let known = gd.asteroid_belts.get(&belt.kind).is_some();
        check(known, MissingKind::AsteroidBelt, &belt.kind);
    }
    for body in bodies(system) {
        let known = gd.planet_classes.get(&body.class).is_some();
        check(known, MissingKind::PlanetClass, &body.class);
        for deposit in &body.deposits {
            let known = gd.deposits.get(deposit).is_some();
            check(known, MissingKind::Deposit, deposit);
        }
        for held in &body.modifiers {
            // With no days it is written as its feature alone, and `modifier` is only a guess
            // from the feature's name.
            if !held.days.is_empty() {
                let known = gd.static_modifiers.get(&held.modifier).is_some();
                check(known, MissingKind::Modifier, &held.modifier);
            }
            if let Some(feature) = &held.feature {
                let known = gd.planet_modifiers.get(feature).is_some();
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
    missing
        .into_iter()
        .map(|(kind, key)| MissingContent {
            kind,
            key: key.to_owned(),
            source: saved.mods.get(key).cloned(),
        })
        .collect()
}

pub(crate) fn defines_anomaly(gd: &GameData, category: &str) -> bool {
    gd.anomaly_categories.get(category).is_some()
}

/// The op that adds `saved` to `session`'s save at `at`, named `name` as typed when given, with
/// `lanes` laid between it, `LaneEnd::New { index: 0 }`, and the systems the save holds. An
/// empire's start and a layout the install lacks give way to a plain layout, and a star class it
/// lacks to the one its stars are filed under, when they can be. Without an install the system
/// keeps both, its layout uncounted. An anomaly or a dig site of a type the install lacks is left
/// out, and so is every dig site without an install. So is a flag its layout does not set, whatever
/// the file says, as a flag can tell the game and the app what made a planet. What the install
/// lacks otherwise is no refusal: [`missing`] lists it.
pub fn add_op(
    gd: Option<&GameData>,
    session: &Session,
    saved: &SavedSystem,
    at: (f64, f64),
    name: Option<String>,
    lanes: &[(LaneEnd, LaneEnd)],
) -> Result<Op, OpError> {
    let save = session.save("errors.doing.add_system")?;
    let mut system = saved.system.clone();
    if let Some(name) = name {
        system.rename(name);
    }
    if let Some(star_class) = gd.and_then(|gd| refiled(gd, &system)) {
        system.star_class = star_class;
    }
    let flags = gd.map_or_else(LayoutFlags::default, |gd| {
        layout_flags(gd, &system.initializer)
    });
    keep_flags(&mut system, &flags);
    let layout = gd.and_then(|gd| layout(gd, &system));
    if let Some(layout) = layout {
        system.initializer.clone_from(&layout.name);
    }
    let capped = layout.is_some_and(|layout| layout.max_instances.is_some());
    let add = SystemAdd {
        extras: extras(gd, session, &system),
        spec: system.into_spec(at, capped),
    };
    save.add_systems_op(vec![add], lanes, true, None)
}

/// What `system` has beside its bodies, as the add writes it.
fn extras(gd: Option<&GameData>, session: &Session, system: &KeptSystem) -> SystemExtras {
    let known = |anomaly: &&SpecAnomaly| gd.is_none_or(|gd| defines_anomaly(gd, &anomaly.category));
    // The install may make a star of a class the file has as a planet's.
    let on_star = |at: SpecBody| {
        let body = system.body(at);
        body.is_some_and(|body| session.star_classes().is_star_body(&body.class))
    };
    let site = |site: &KeptDigSite| match on_star(site.body) {
        true => None,
        false => new_site(gd?, site.body, site.site_type.clone()),
    };
    SystemExtras {
        anomalies: system.anomalies.iter().filter(known).cloned().collect(),
        dig_sites: system.dig_sites.iter().filter_map(site).collect(),
        orbit_lines: system.orbit_lines.clone(),
        inner_radius: system.inner_radius,
        ..SystemExtras::default()
    }
}

/// The star class `system` is added under in place of one the install lacks, which the game would
/// turn into a brown dwarf's on the galaxy map: the one its stars are filed under. `None` when the
/// install has its own class, or has not every star of it.
fn refiled(gd: &GameData, system: &KeptSystem) -> Option<String> {
    if gd.star_classes.get(&system.star_class).is_some() {
        return None;
    }
    let companions = system.planets.iter().filter(|b| b.kind == BodyKind::Star);
    let stars: Vec<String> = std::iter::once(&system.star)
        .chain(companions)
        .map(|star| star.class.clone())
        .collect();
    let filed = file_star_class(gd, &stars, None).ok()?;
    Some(filed.class)
}

/// The layout `system` is added under: its own, or in place of an empire's start or one the
/// install lacks, the likeliest a roll draws for its star class, else the likeliest of any.
/// `None` when the install has no layout to draw.
fn layout<'g>(gd: &'g GameData, system: &KeptSystem) -> Option<&'g Initializer> {
    own_layout(gd, &system.initializer)
        .or_else(|| likeliest(gd, Some(&system.star_class)))
        .or_else(|| likeliest(gd, None))
}

/// The layout `initializer`, unless it is an empire's start or a fallen empire's.
fn own_layout<'g>(gd: &'g GameData, initializer: &str) -> Option<&'g Initializer> {
    gd.initializers.get(initializer).filter(|init| {
        let category = category(Some(init), &[]);
        !category.home_start && !category.fallen_empire
    })
}

/// The layout with the highest weight in the draw for `star_class`, the first by key of several.
fn likeliest<'g>(gd: &'g GameData, star_class: Option<&str>) -> Option<&'g Initializer> {
    layouts_for(gd, star_class)
        .into_iter()
        .max_by(|(a, weight), (b, other)| weight.total_cmp(other).then_with(|| b.name.cmp(&a.name)))
        .map(|(init, _)| init)
}

/// Every body of `system`, each before what orbits it.
fn bodies(system: &KeptSystem) -> Vec<&BodySpec> {
    fn walk<'b>(body: &'b BodySpec, out: &mut Vec<&'b BodySpec>) {
        out.push(body);
        body.moons.iter().for_each(|moon| walk(moon, out));
    }
    let mut out = Vec::new();
    walk(&system.star, &mut out);
    system.planets.iter().for_each(|body| walk(body, &mut out));
    out
}
