//! What a pick of the Add system menu can produce, for its hover card: a special layout, a
//! star class, or Random. Built from the layouts' own counts and ranges, not from rolls, and
//! merged across the layouts a pick draws from.

mod kept;

use serde::{Deserialize, Serialize};
use sgf_core::session::Session;
use ts_rs::TS;

use crate::GameData;
use crate::game_data::Bodies;
use crate::generate::body_effects::{self, LeftOut};
use crate::generate::layouts::{
    ClusterPlan, DlcNeed, SaveFacts, layout_stars, notable, plain_initializers,
    special_initializers, star_body,
};
use crate::generate::menu::{
    SpecialCluster, SpecialLayout, cluster_row, document_clusters, special_layouts,
};
use crate::generate::multi_star::{LayoutDiagram, diagram};
use crate::generate::varies::varies;
use crate::generate::{GenerateError, layout_structures, layouts_for, star_classes};
use crate::initializers::spawn_rolls::BodySpans;
use crate::initializers::{BodyClass, InitPlanet, Initializer};
use crate::loc::localisation::Localisation;

pub(crate) use kept::kept_summary;

/// The smallest and largest number a pick can give.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Span {
    pub min: u32,
    pub max: u32,
}

/// Whether the layouts of a pick can give something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Presence {
    Never,
    /// Some of the pick's layouts can, the others never.
    SomeLayouts,
    /// Every layout of the pick can.
    Every,
}

/// A key the install defines, with its localised name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Named {
    pub key: String,
    pub name: String,
}

/// Something some or all of a pick's layouts give.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Feature {
    pub key: String,
    pub name: String,
    /// Every layout of the pick gives it; otherwise only some do.
    pub every: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PickSummary {
    pub star_classes: Vec<Named>,
    /// The star's own description, when the pick has one star class the install describes.
    pub star_description: Option<String>,
    /// The fewest and most planets a roll gives about all its stars; a star, a moon or an asteroid
    /// is none. A cluster's are of all its systems.
    pub planets: Span,
    /// The most moons any one planet can have.
    pub max_moons: u32,
    pub moons: Presence,
    pub belts: Span,
    pub belt_kinds: Vec<Feature>,
    /// The fewest and most bodies of an asteroid class, moons aside.
    pub asteroids: Span,
    /// Bodies the layouts name: `Vermilion`, `The Cabin`.
    pub named_bodies: Vec<Feature>,
    /// Classes no random draw gives: a broken world, a relic world, a black hole.
    pub notable_classes: Vec<Feature>,
    pub modifiers: Vec<Feature>,
    pub rings: Presence,
    /// A special layout's DLC, and whether the save has it.
    pub dlc: Option<DlcNeed>,
    /// A special layout's `max_instances`.
    pub max_instances: Option<u32>,
    /// Systems of the save from this layout, or of this star class for a star pick.
    pub in_galaxy: Option<u32>,
    /// The anomalies, dig sites and megastructures a special layout's script makes, which the
    /// add writes when asked to, or those kept with a saved system.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub comes_with: Vec<Planting>,
    /// What a special layout's script makes that the add leaves out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub comes_without: Vec<LeftOut>,
    /// Set when a global event target the layout's script saves is one the save holds already,
    /// so the add leaves it, and the story it starts, where it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story_kept: Option<StoryKept>,
}

/// Where the story of a layout already is in the galaxy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StoryKept {
    /// The system its event targets stand in; `None` when they name neither a system nor a body.
    pub system: Option<u32>,
}

/// What a layout's script plants on one of its bodies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum PlantingKind {
    Anomaly,
    DigSite,
    Habitat,
    RingWorld,
    Megastructure,
}

/// An anomaly category, dig site type or megastructure type a layout plants, a habitat's class
/// or a ring world, with its localised name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Planting {
    pub kind: PlantingKind,
    pub key: String,
    pub name: String,
}

/// A star-class entry of the Add system menu, named as the game names the class.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StarPick {
    pub key: String,
    pub name: String,
    pub summary: PickSummary,
}

/// An entry of the Special menu with its card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpecialPick {
    pub layout: SpecialLayout,
    pub summary: PickSummary,
    /// Another seed gives another name, body, place, size or ring, its deposits aside.
    pub varies: bool,
    /// Its layout with each range at its middle, as the builder draws an arrangement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub diagram: Option<LayoutDiagram>,
}

/// A cluster of the Special menu with its card, which merges what its systems give.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ClusterPick {
    pub cluster: SpecialCluster,
    pub summary: PickSummary,
    /// Each system's layout with each range at its middle, the home first, in the order the
    /// add writes them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub diagrams: Option<Vec<LayoutDiagram>>,
}

/// Everything the Add system menu offers for a save, each with its card: Random, a star
/// class in the order [`star_classes`] gives them, the Special menu's layouts by label, and
/// its clusters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AddSystemPicks {
    pub random: PickSummary,
    pub star_classes: Vec<StarPick>,
    pub special: Vec<SpecialPick>,
    pub clusters: Vec<ClusterPick>,
}

/// The Add system menu's picks for `session`'s save.
pub fn add_system_picks(gd: &GameData, session: &Session) -> AddSystemPicks {
    let star_classes = star_classes(gd)
        .into_iter()
        .filter_map(|key| {
            let summary = star_pick_summary(gd, &key, session).ok()?;
            let name = gd.loc.name_or_readable(&key);
            Some(StarPick { key, name, summary })
        })
        .collect();
    AddSystemPicks {
        random: random_summary(gd),
        star_classes,
        special: special_picks(gd, session),
        clusters: cluster_picks(gd, session),
    }
}

/// The Special menu's layouts for `session`'s document, each with its card.
pub fn special_picks(gd: &GameData, session: &Session) -> Vec<SpecialPick> {
    let save = SaveFacts::read(session);
    special_layouts(gd, session)
        .into_iter()
        .filter_map(|layout| {
            let init = gd.initializers.get(&layout.key)?;
            let summary = special_summary(gd, init, &save, session);
            Some(SpecialPick {
                layout,
                summary,
                varies: varies(gd, init),
                diagram: Some(diagram(gd, init)),
            })
        })
        .collect()
}

/// The Special menu's clusters for `session`'s document, each with its card.
pub fn cluster_picks(gd: &GameData, session: &Session) -> Vec<ClusterPick> {
    let save = SaveFacts::read(session);
    document_clusters(gd, session)
        .iter()
        .map(|(cluster, plan)| ClusterPick {
            summary: cluster_summary(gd, plan, &save, session),
            cluster: cluster_row(gd, &save, cluster, plan),
            diagrams: Some(
                plan.layouts
                    .iter()
                    .filter_map(|layout| gd.initializers.get(layout))
                    .map(|init| diagram(gd, init))
                    .collect(),
            ),
        })
        .collect()
}

/// The card for the Special entry `key`.
pub fn layout_summary(
    gd: &GameData,
    key: &str,
    session: &Session,
) -> Result<PickSummary, GenerateError> {
    let init = special_initializers(gd)
        .into_iter()
        .find(|init| init.name == key)
        .ok_or_else(|| GenerateError::UnknownLayout(key.to_owned()))?;
    Ok(special_summary(
        gd,
        init,
        &SaveFacts::read(session),
        session,
    ))
}

fn special_summary(
    gd: &GameData,
    init: &Initializer,
    save: &SaveFacts,
    session: &Session,
) -> PickSummary {
    let mut summary = layouts_summary(
        gd,
        init,
        merge(gd, &[init], Drawn::One),
        &[init],
        save,
        session,
    );
    let heads_more = document_clusters(gd, session)
        .iter()
        .any(|(cluster, _)| cluster.home == init.name);
    if heads_more {
        summary.comes_without.push(LeftOut::ClusterSystems);
    }
    summary
}

/// The card for a cluster whose add writes `plan`: what its systems give, merged, and what
/// each comes with and without, together.
fn cluster_summary(
    gd: &GameData,
    plan: &ClusterPlan,
    save: &SaveFacts,
    session: &Session,
) -> PickSummary {
    let layouts: Vec<&Initializer> = plan
        .layouts
        .iter()
        .filter_map(|layout| gd.initializers.get(layout))
        .collect();
    match layouts.first() {
        Some(home) => layouts_summary(
            gd,
            home,
            merge(gd, &layouts, Drawn::All),
            &layouts,
            save,
            session,
        ),
        None => merge(gd, &[], Drawn::All),
    }
}

/// The card for the systems of `layouts` added together, `home` the one whose DLC, cap and
/// count in the galaxy it shows: `summary`, what they give, with the anomalies, dig sites and
/// megastructures each comes with and what each comes without, and whether the save holds a
/// global event target any of them saves.
fn layouts_summary(
    gd: &GameData,
    home: &Initializer,
    mut summary: PickSummary,
    layouts: &[&Initializer],
    save: &SaveFacts,
    session: &Session,
) -> PickSummary {
    summary.dlc = save.dlc_need(gd, home);
    summary.max_instances = home.max_instances;
    summary.in_galaxy = Some(save.in_galaxy(&home.name));
    for init in layouts {
        let (comes_with, sites_left) = comes_with(gd, init);
        for planting in comes_with {
            if !summary.comes_with.contains(&planting) {
                summary.comes_with.push(planting);
            }
        }
        summary
            .comes_without
            .extend(comes_without(init, sites_left));
    }
    summary.comes_without.sort_unstable();
    summary.comes_without.dedup();
    if let Ok(save) = session.save("errors.doing.read_event_targets") {
        let held: Vec<String> = layouts
            .iter()
            .flat_map(|init| saved_targets(init))
            .filter(|name| save.holds_event_target(name))
            .collect();
        summary.story_kept = (!held.is_empty()).then(|| StoryKept {
            system: held.iter().find_map(|name| save.event_target_system(name)),
        });
    }
    summary
}

/// Every body of `init`, each planet followed by its moons.
pub(crate) fn bodies(init: &Initializer) -> impl Iterator<Item = &InitPlanet> {
    init.planets
        .iter()
        .flat_map(|planet| std::iter::once(planet).chain(&planet.moons))
}

/// The anomalies and dig sites `init`'s bodies plant and the megastructures its own
/// `init_effect` spawns, as the generator writes them, each type once, and whether a dig site is left out: one of a type the install gives no first stage,
/// or on a star.
fn comes_with(gd: &GameData, init: &Initializer) -> (Vec<Planting>, bool) {
    let mut sites_left = false;
    let mut out: Vec<Planting> = Vec::new();
    let mut plant = |kind: PlantingKind, key: &str| plant(&mut out, &gd.loc, kind, key);
    for body in bodies(init) {
        let planted = body_effects::plantable(&body.effects);
        for category in &planted.anomalies {
            plant(PlantingKind::Anomaly, category);
        }
        let star = star_body(&gd.bodies, &body.class);
        for site in &planted.dig_sites {
            if !star && gd.dig_site_start(site).is_some() {
                plant(PlantingKind::DigSite, site);
            } else {
                sites_left = true;
            }
        }
    }
    if let Ok(structures) = layout_structures(gd, init) {
        for def in structures.types() {
            plant(PlantingKind::Megastructure, &def.key);
        }
    }
    (out, sites_left)
}

/// Put `key` on `list` with its name, once.
fn plant(list: &mut Vec<Planting>, loc: &Localisation, kind: PlantingKind, key: &str) {
    if !list.iter().any(|held| held.kind == kind && held.key == key) {
        list.push(Planting {
            kind,
            key: key.to_owned(),
            name: loc.name_or_readable(key),
        });
    }
}

/// What the generator leaves out of `init`: its bodies' colonies and pre-FTL civilisations,
/// its starbase and empires, and what the statements it drops from the system's and the
/// bodies' effects make, in [`LeftOut`]'s order.
fn comes_without(init: &Initializer, sites_left: bool) -> Vec<LeftOut> {
    let mut out: Vec<LeftOut> = init.left_out.clone();
    if sites_left {
        out.push(LeftOut::DigSite);
    }
    for body in bodies(init) {
        out.extend(&body.left_out);
        if body.colonised {
            out.push(LeftOut::Colony);
        }
        if body.pre_ftl {
            out.push(LeftOut::PreFtlCivilisation);
        }
    }
    if init.starbase.is_some() {
        out.push(LeftOut::Starbase);
    }
    if !init.countries.is_empty() {
        out.push(LeftOut::Empire);
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// Every global event target `init`'s bodies or its own `init_effect` save.
fn saved_targets(init: &Initializer) -> Vec<String> {
    let bodies = bodies(init).flat_map(|body| body_effects::plantable(&body.effects).event_targets);
    init.saves_targets.iter().cloned().chain(bodies).collect()
}

/// The card for a star-class pick: the layouts [`crate::generate::generate`] draws for
/// `class`, merged.
pub fn star_pick_summary(
    gd: &GameData,
    class: &str,
    session: &Session,
) -> Result<PickSummary, GenerateError> {
    let layouts: Vec<&Initializer> = layouts_for(gd, Some(class))
        .into_iter()
        .map(|(init, _)| init)
        .collect();
    if layouts.is_empty() {
        return Err(GenerateError::NoLayoutFor(class.to_owned()));
    }
    let mut summary = merge(gd, &layouts, Drawn::One);
    summary.star_classes = vec![named(&gd.loc, class)];
    summary.star_description = description(&gd.loc, class);
    let systems = session.graph().systems.values();
    summary.in_galaxy = Some(systems.filter(|s| s.star_class == class).count() as u32);
    Ok(summary)
}

/// The card for Random: the plain layouts, merged.
pub fn random_summary(gd: &GameData) -> PickSummary {
    merge(gd, &plain_initializers(gd), Drawn::One)
}

/// What one layout can give, before merging.
struct Reach {
    stars: Vec<String>,
    planets: Span,
    max_moons: u32,
    belts: u32,
    belt_kinds: Vec<String>,
    asteroids: Span,
    named: Vec<String>,
    notable: Vec<String>,
    modifiers: Vec<String>,
    rings: bool,
}

fn reach(gd: &GameData, init: &Initializer) -> Reach {
    let BodySpans { planets, asteroids } = gd.body_spans(init);
    let mut out = Reach {
        stars: layout_stars(gd, init)
            .iter()
            .map(|s| s.key.clone())
            .collect(),
        planets,
        max_moons: 0,
        belts: init.asteroid_belts.len() as u32,
        belt_kinds: Vec::new(),
        asteroids,
        named: Vec::new(),
        notable: Vec::new(),
        modifiers: Vec::new(),
        rings: false,
    };
    for belt in &init.asteroid_belts {
        push(&mut out.belt_kinds, &belt.kind);
    }
    let star = init
        .planets
        .iter()
        .position(|p| star_body(&gd.bodies, &p.class));
    let orbiters =
        init.planets
            .iter()
            .flat_map(|block| match star_body(&gd.bodies, &block.class) {
                true => block.moons.as_slice(),
                false => std::slice::from_ref(block),
            });
    for planet in orbiters.filter(|planet| planet.copies().max > 0) {
        let moons: u32 = planet.moons.iter().map(|moon| moon.copies().max).sum();
        out.max_moons = out.max_moons.max(moons);
        out.rings |= can_ring(&gd.bodies, planet);
    }
    for (i, block) in init.planets.iter().enumerate() {
        let bodies: Vec<&InitPlanet> = match Some(i) == star {
            true => block.moons.iter().collect(),
            false => std::iter::once(block).chain(&block.moons).collect(),
        };
        for body in bodies {
            if let Some(name) = &body.name {
                push(&mut out.named, name);
            }
            if let Some(class) = body.class.named()
                && gd.bodies.planet_classes.get(class).is_some()
                && notable(&gd.bodies, class)
            {
                push(&mut out.notable, class);
            }
        }
        for body in std::iter::once(block).chain(&block.moons) {
            for modifier in body_effects::modifiers(&body.effects) {
                push(&mut out.modifiers, modifier);
            }
        }
    }
    out
}

fn push(list: &mut Vec<String>, item: &str) {
    if !list.iter().any(|held| held == item) {
        list.push(item.to_owned());
    }
}

/// The layout's `has_ring`, else whether any class the block can be has a chance of one.
fn can_ring(bodies: &Bodies, block: &InitPlanet) -> bool {
    if let Some(ring) = block.has_ring {
        return ring;
    }
    let chance = |key: &str| {
        bodies
            .planet_classes
            .get(key)
            .is_some_and(|c| c.chance_of_ring > 0.0)
    };
    match &block.class {
        BodyClass::Random(colonizable) => bodies
            .planet_classes
            .drawable(*colonizable)
            .any(|c| c.chance_of_ring > 0.0),
        BodyClass::Named(class) => match bodies.planet_lists.get(class) {
            Some(list) => list.iter().any(|key| chance(key)),
            None => chance(class),
        },
        BodyClass::Star => false,
    }
}

/// Which of the layouts a pick merges one add makes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Drawn {
    One,
    All,
}

fn merge(gd: &GameData, layouts: &[&Initializer], drawn: Drawn) -> PickSummary {
    let reaches: Vec<Reach> = layouts.iter().map(|init| reach(gd, init)).collect();
    merge_reaches(&gd.loc, &reaches, drawn)
}

fn merge_reaches(loc: &Localisation, reaches: &[Reach], drawn: Drawn) -> PickSummary {
    let spanned = |pick: fn(&Reach) -> Span| {
        let (fewest, most) = (
            reaches.iter().map(|r| pick(r).min),
            reaches.iter().map(|r| pick(r).max),
        );
        match drawn {
            Drawn::One => Span {
                min: fewest.min().unwrap_or(0),
                max: most.max().unwrap_or(0),
            },
            Drawn::All => Span {
                min: fewest.sum(),
                max: most.sum(),
            },
        }
    };
    let features = |pick: fn(&Reach) -> &Vec<String>, name: &dyn Fn(&str) -> String| {
        let mut keys: Vec<String> = Vec::new();
        for reach in reaches {
            for key in pick(reach) {
                push(&mut keys, key);
            }
        }
        keys.into_iter()
            .map(|key| Feature {
                every: drawn == Drawn::All || reaches.iter().all(|r| pick(r).contains(&key)),
                name: name(&key),
                key,
            })
            .collect::<Vec<Feature>>()
    };
    let presence = |has: fn(&Reach) -> bool| match reaches.iter().filter(|r| has(r)).count() {
        0 => Presence::Never,
        n if n == reaches.len() || drawn == Drawn::All => Presence::Every,
        _ => Presence::SomeLayouts,
    };
    let text = |key: &str| loc.name_or_readable(key);
    let mut stars: Vec<String> = Vec::new();
    for reach in reaches {
        for star in &reach.stars {
            push(&mut stars, star);
        }
    }
    let star_description = match stars.as_slice() {
        [only] => description(loc, only),
        _ => None,
    };
    PickSummary {
        star_classes: stars.iter().map(|key| named(loc, key)).collect(),
        star_description,
        planets: spanned(|r| r.planets),
        max_moons: reaches.iter().map(|r| r.max_moons).max().unwrap_or(0),
        moons: presence(|r| r.max_moons > 0),
        belts: spanned(|r| Span {
            min: r.belts,
            max: r.belts,
        }),
        belt_kinds: features(|r| &r.belt_kinds, &Localisation::readable),
        asteroids: spanned(|r| r.asteroids),
        named_bodies: features(|r| &r.named, &text),
        notable_classes: features(|r| &r.notable, &text),
        modifiers: features(|r| &r.modifiers, &text),
        rings: presence(|r| r.rings),
        dlc: None,
        max_instances: None,
        in_galaxy: None,
        comes_with: Vec::new(),
        comes_without: Vec::new(),
        story_kept: None,
    }
}

fn named(loc: &Localisation, key: &str) -> Named {
    Named {
        key: key.to_owned(),
        name: loc.name_or_readable(key),
    }
}

fn description(loc: &Localisation, star_class: &str) -> Option<String> {
    loc.description(&format!("{star_class}_desc"))
}
