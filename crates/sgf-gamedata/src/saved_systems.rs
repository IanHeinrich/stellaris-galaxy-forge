//! What the install adds to a system kept in a file: what the megastructures of its save put on
//! its bodies, the mods its classes and layout come from, what of it an install lacks, and the
//! layout it is added under.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sgf_core::archive;
use sgf_core::ops::rules::FURNACE_ENTITY;
use sgf_core::ops::{
    BodyName, BodySpec, GivenName, LaneEnd, MegastructureDismantle, Op, OpError, PrimaryName,
    SystemAdd,
};
use sgf_core::saved_system::{FORMAT, KeptSystem, LeftBehind, SavedSystem};
use sgf_core::session::Session;
use ts_rs::TS;

use crate::GameData;
use crate::construction::body_marks::marks;
use crate::construction::{Effect, Target};
use crate::generate::layouts_for;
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

/// Give the bodies an Arc Furnace hides their class's own model again.
fn unhide(body: &mut BodySpec) {
    if body.entity_name.as_deref() == Some(FURNACE_ENTITY) {
        body.entity_name = None;
    }
    body.moons.iter_mut().for_each(unhide);
}

/// System `system` of `session`'s save as the file that keeps it, dated `saved`, a real-world
/// `YYYY-MM-DD`, and what the file leaves behind. Without an install it names no mod, and what
/// the system's megastructures left on its bodies stays.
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
    let mut kept = save.keep_system(system, &gone)?;
    if hidden {
        unhide(&mut kept.system.star);
        kept.system.planets.iter_mut().for_each(unhide);
    }
    let game = archive::parse_meta(session.doc().meta())
        .map(|meta| meta.version)
        .unwrap_or_default();
    let file = SavedSystem {
        format: FORMAT,
        app: sgf_core::VERSION.to_owned(),
        game,
        saved,
        mods: gd.map_or_else(BTreeMap::new, |gd| sources(gd, &kept.system)),
        system: kept.system,
    };
    Ok((file, kept.left))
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
/// initializer is not listed, because [`add_op`] replaces it.
pub fn missing(gd: &GameData, saved: &SavedSystem) -> Vec<MissingContent> {
    let system = &saved.system;
    let mut missing: BTreeSet<(MissingKind, &str)> = BTreeSet::new();
    let mut check = |known: bool, kind: MissingKind, key| {
        if !known {
            missing.insert((kind, key));
        }
    };
    let star_class = system.star_class.as_str();
    let known = gd.star_classes.get(star_class).is_some();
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
    missing
        .into_iter()
        .map(|(kind, key)| MissingContent {
            kind,
            key: key.to_owned(),
            source: saved.mods.get(key).cloned(),
        })
        .collect()
}

/// The op that adds `saved` to `session`'s save at `at`, named `name` as typed when given, with
/// `lanes` laid between it, `LaneEnd::New { index: 0 }`, and the systems the save holds. An
/// empire's start and a layout the install lacks give way to a plain layout, and without an
/// install the system keeps its layout, uncounted. What the install lacks otherwise is no
/// refusal: [`missing`] lists it.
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
        rename(&mut system, name);
    }
    let layout = gd.and_then(|gd| layout(gd, &system));
    if let Some(layout) = layout {
        system.initializer.clone_from(&layout.name);
    }
    let capped = layout.is_some_and(|layout| layout.max_instances.is_some());
    let add = SystemAdd::from(system.into_spec(at, capped));
    save.add_systems_op(vec![add], lanes, false, None)
}

/// Name `system` `name`, and its star too when the star has the system's name as its own.
fn rename(system: &mut KeptSystem, name: String) {
    let name = BodyName::Typed(name);
    if let PrimaryName::Named(GivenName { name: star, .. }) = &mut system.star_name
        && star.text() == system.name.text()
    {
        *star = name.clone();
    }
    system.name = name;
}

/// The layout `system` is added under: its own, or in place of an empire's start or one the
/// install lacks, the likeliest a roll draws for its star class, else the likeliest of any.
/// `None` when the install has no layout to draw.
fn layout<'g>(gd: &'g GameData, system: &KeptSystem) -> Option<&'g Initializer> {
    let own = gd.initializers.get(&system.initializer).filter(|init| {
        let category = category(Some(init), &[]);
        !category.home_start && !category.fallen_empire
    });
    own.or_else(|| likeliest(gd, Some(&system.star_class)))
        .or_else(|| likeliest(gd, None))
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
