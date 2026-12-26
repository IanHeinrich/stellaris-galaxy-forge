//! The scenario-script side of the seam: reading a `static_galaxy_scenario` into the
//! same galaxy the map draws from a save.
//!
//! Positions are absolute and carry no length, so a lane's length is measured from the
//! two ends and nebula membership follows the radii rather than a member list.

pub(crate) mod effect;
pub(crate) mod emit;
pub mod fe_link;
pub mod fe_zone;
pub mod header_counts;
pub(crate) mod home;
pub mod index;
pub mod listings;
pub mod marauder;
mod numbers;
pub mod paint;
pub mod placed;
pub mod profile;
pub(crate) mod provenance;
pub(crate) mod spawn;
pub mod summary;
pub(crate) mod write;

pub use emit::VANILLA_SHAPES;
pub use fe_zone::{FeDirection, FeKind, FeZone};
pub use home::{HOME_SYSTEM_EFFECT, SEAT_INITIALIZERS, is_seat_initializer, seat_initializer};
pub use paint::is_painted;
pub use profile::ScenarioProfile;

pub use crate::projections::galaxy::FeLinkFlags;

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::archive::{self, Place, Written};
use crate::cst::{self, CstError, Node};
use crate::document::{self, Document, Review};
use crate::format::scenario::home::is_home_system;
use crate::format::scenario::index::{Changes, ScenarioIndex, index};
use crate::format::scenario::numbers::{Numbers, Variables, position, position_range};
use crate::format::{self, Format};
use crate::keys::scenario as keys;
use crate::message::Message;
use crate::ops::{DetailsReach, Op, OpError, Plan, Subject};
use crate::overlay::Anchor;
use crate::projections::galaxy::{
    Galaxy, GalaxyGraph, Lane, Nebula, ProjectionError, SpawnModifier, SystemNode, lane_length,
};
use crate::projections::name::{NameTemplate, looks_like_key};
use crate::projections::read;
use crate::session::Session;
use crate::validate::{self, Issue, IssueCode};
use crate::views::{Capabilities, DocumentKind, MegastructureAdds, SaveMeta};

pub(crate) struct Scenario;

impl Format for Scenario {
    fn next_systems(
        &self,
        doc: &Document,
        _graph: &GalaxyGraph,
        n: usize,
    ) -> Result<Vec<u32>, OpError> {
        Ok(index(doc).next_ids(n))
    }

    fn build_graph(&self, doc: &Document) -> Result<GalaxyGraph, ProjectionError> {
        Ok(GalaxyGraph::from_galaxy(galaxy(doc)?))
    }

    fn parse(&self, bytes: &[u8], base: usize) -> Result<Node, CstError> {
        cst::parse_script(bytes, base)
    }

    fn statement(&self, doc: &Document, subject: Subject) -> Result<Anchor, OpError> {
        let scenario = index(doc);
        match subject {
            Subject::System(id) => scenario.system(id).ok_or(OpError::UnknownSystem(id)),
            Subject::Nebula(i) => scenario.nebula(i).ok_or(OpError::UnknownNebula(i)),
            Subject::Statement { anchor, .. }
            | Subject::Header(anchor)
            | Subject::Record(anchor) => Ok(anchor),
            Subject::Planet { id, .. } => Err(OpError::UnknownPlanet(id)),
            Subject::Flags => Err(OpError::NoFlags),
            Subject::Settings => Err(OpError::NoSettings),
            Subject::Country(id) => Err(OpError::UnknownCountry(id)),
        }
    }

    /// A scenario stores no member lists, so membership is re-derived from the radii; the
    /// systems it moves are the op's to report, exactly as the save side reports the ones
    /// its member-line edits reassigned. So is everything a changed variable placed.
    fn refresh(
        &self,
        doc: &mut Document,
        graph: &mut GalaxyGraph,
        _touched: &[Subject],
        slots: &[Anchor],
    ) -> Result<Vec<Subject>, OpError> {
        let changes = doc.refresh_scenario(slots)?;
        Ok(follow(doc, graph, &changes)?)
    }

    fn write(&self, plan: &mut Plan, session: &Session, op: &Op) -> Result<Message, OpError> {
        write::write(plan, session, op)
    }

    fn save(
        &self,
        doc: &Document,
        place: &Place<'_>,
        _review: Option<Box<Review<'_>>>,
        progress: &mut dyn FnMut(f64),
    ) -> Result<Written, document::Error> {
        let (dropped, head) = provenance::stamp(doc);
        let pieces =
            std::iter::once(head.as_slice()).chain(provenance::skip(doc.pieces(), dropped));
        Ok(archive::write_text_with(
            place,
            pieces,
            check_written,
            progress,
        )?)
    }

    fn title(&self, doc: &Document) -> String {
        index(doc).header.name.clone()
    }

    fn meta(&self, _doc: &Document) -> Result<Option<SaveMeta>, archive::Error> {
        Ok(None)
    }

    fn painted(&self, doc: &Document) -> bool {
        paint::is_painted(doc.original())
    }

    fn issues(&self, doc: &Document, graph: &GalaxyGraph) -> Vec<Issue> {
        let mut issues = validate::scenario_rules(graph);
        if index(doc).header.has_coordinate_transform {
            issues.push(Issue::new(
                IssueCode::CoordinateTransform,
                Message::new("validation.coordinate_transform"),
                Vec::new(),
            ));
        }
        issues
    }

    /// A scenario's systems carry none of the keys the curated rows read.
    fn curates_entities(&self) -> bool {
        false
    }

    /// A scenario system has no bodies of its own, and an op that only writes a save's
    /// bodies writes a statement's own text here.
    fn stale_details(&self, reach: DetailsReach, subjects: &[Subject]) -> Vec<u32> {
        match reach {
            DetailsReach::SaveBodies => Vec::new(),
            _ => format::stale_systems(subjects, false),
        }
    }

    /// An op that writes only what an `effect` block places leaves the initializer's bodies
    /// alone.
    fn keeps_bodies(&self, reach: DetailsReach) -> bool {
        reach == DetailsReach::Placements
    }

    fn capabilities(&self, _doc: &Document) -> Capabilities {
        Capabilities {
            empires: true,
            nebulae: true,
            special: true,
            create_systems: true,
            bulk_add_systems: true,
            symmetry: true,
            rolled_layout: true,
            structures: true,
            add_megastructures: MegastructureAdds::Ruins,
            place_structures: true,
            ambient_objects: true,
            system_modifiers: true,
            rename_systems: true,
            header: true,
            scripted_owners: true,
            scripts: true,
            prepare: true,
            text_file: true,
            ..Capabilities::default()
        }
    }
}

/// What opening a scenario asks of its text, asked again of the text a write left on disk.
pub(crate) fn check_written(text: &[u8]) -> Result<(), Message> {
    ScenarioIndex::build_indexed(text)
        .map(drop)
        .map_err(|e| e.message())
}

/// Project the whole scenario: systems, the lanes between them, and the nebulae covering
/// them, as [`follow`] brings an empty galaxy in step with every statement.
fn galaxy(doc: &Document) -> Result<Galaxy, ProjectionError> {
    let mut galaxy = Galaxy {
        systems: HashMap::new(),
        order: Vec::new(),
        nebulae: Vec::new(),
        bypasses: Vec::new(),
        waystations: Vec::new(),
        waylines: Vec::new(),
        galaxy_radius: 0.0,
        core_radius: 0.0,
        header: Vec::new(),
        kind: DocumentKind::Scenario,
        setup: None,
        player_country: None,
        player_countries: Vec::new(),
        lgate: None,
        kaleidoscope: false,
        global_flags: Vec::new(),
        settings: None,
        names: Default::default(),
    };
    let everything = Changes {
        systems: index(doc).order().iter().copied().collect(),
        nebulae: true,
        ..Changes::default()
    };
    follow(doc, &mut galaxy, &everything)?;
    Ok(galaxy)
}

/// Bring the projection in step with what a refresh of the index found changed, reading
/// only the statements it names: the systems whose statements changed, the lanes of every
/// system a changed statement names or neighbours, and the nebula membership of the
/// systems that changed, all of it when a nebula did. Returns the systems held before and
/// after whose nebula changed, ascending, and what a changed variable moved or resized.
fn follow(
    doc: &Document,
    graph: &mut Galaxy,
    changes: &Changes,
) -> Result<Vec<Subject>, ProjectionError> {
    let scenario = index(doc);
    let placed = changes.variables.then(|| placed(graph));
    let before: HashMap<u32, Option<usize>> = if changes.nebulae {
        graph.systems.values().map(|s| (s.id, s.nebula)).collect()
    } else {
        changes
            .systems
            .iter()
            .filter_map(|id| Some((*id, graph.systems.get(id)?.nebula)))
            .collect()
    };
    let mut relay = changes.lanes.clone();
    for &id in &changes.systems {
        match scenario.system(id) {
            Some(anchor) => {
                let (src, node) = statement(doc, anchor)?;
                let variables = |name: &str| scenario.variable(name, anchor);
                graph.systems.insert(id, system(id, &node, src, &variables));
            }
            None => {
                graph.systems.remove(&id);
            }
        }
        relay.insert(id);
        relay.extend(scenario.lanes_naming(id).flat_map(|l| [l.from, l.to]));
    }
    for id in relay {
        lay_lanes(&mut graph.systems, scenario, id);
    }

    graph.order = scenario.order().to_vec();
    graph.galaxy_radius = galaxy_radius(&graph.systems);
    graph.core_radius = scenario.header.core_radius.unwrap_or(0.0);
    graph.header = scenario.header.fields();
    graph.bypasses = paint::wormhole_pairs(graph);
    if changes.nebulae {
        let mut nebulae = Vec::new();
        for &anchor in scenario.nebulae() {
            let (src, node) = statement(doc, anchor)?;
            let variables = |name: &str| scenario.variable(name, anchor);
            nebulae.push(nebula(&node, src, &variables));
        }
        graph.set_nebulae_by_radius(nebulae);
    } else {
        graph.place_by_radius(changes.systems.iter().copied());
    }
    let mut reassigned: Vec<u32> = before
        .into_iter()
        .filter(|(id, was)| graph.systems.get(id).is_some_and(|s| s.nebula != *was))
        .map(|(id, _)| id)
        .collect();
    reassigned.sort_unstable();
    let mut subjects: Vec<Subject> = reassigned.into_iter().map(Subject::System).collect();
    if let Some(was) = placed {
        let now = self::placed(graph).into_iter();
        subjects.extend(
            now.filter(|(what, at)| was.get(what) != Some(at))
                .map(|(what, _)| what),
        );
    }
    Ok(subjects)
}

/// Where each system and nebula stands, and a nebula's radius.
fn placed(graph: &Galaxy) -> BTreeMap<Subject, [f64; 3]> {
    let systems = graph.systems.values();
    let nebulae = graph.nebulae.iter().enumerate();
    systems
        .map(|s| (Subject::System(s.id), [s.x, s.y, 0.0]))
        .chain(nebulae.map(|(i, n)| (Subject::Nebula(i), [n.x, n.y, n.radius])))
        .collect()
}

/// System `id`'s lanes and prevented pairs, from the statements naming it: one lane per
/// other end, whichever way round and however many times the file lists it, and every
/// other end a `prevent_hyperlane` names, ascending. A prevented pair is not a lane: it
/// says the generator may not add one where it otherwise would.
fn lay_lanes(systems: &mut HashMap<u32, SystemNode>, scenario: &ScenarioIndex, id: u32) {
    if !systems.contains_key(&id) {
        return;
    }
    let mut lanes = Vec::new();
    let mut prevented = Vec::new();
    let mut seen: HashSet<(u32, u32)> = HashSet::new();
    for stmt in scenario.lanes_naming(id) {
        if stmt.prevent {
            prevented.extend((stmt.from == id).then_some(stmt.to));
            prevented.extend((stmt.to == id).then_some(stmt.from));
            continue;
        }
        let pair = (stmt.from.min(stmt.to), stmt.from.max(stmt.to));
        if !seen.insert(pair) {
            continue;
        }
        let length = match (systems.get(&pair.0), systems.get(&pair.1)) {
            (Some(a), Some(b)) => lane_length(a.position(), b.position()),
            _ => 0.0,
        };
        lanes.push(Lane {
            to: if stmt.from == id { stmt.to } else { stmt.from },
            length,
            bridge: false,
            stale: false,
        });
    }
    prevented.sort_unstable();
    prevented.dedup();
    if let Some(system) = systems.get_mut(&id) {
        system.lanes = lanes;
        system.prevented = prevented;
    }
}

/// The map's extent: the distance of the farthest system from the centre, rounded up.
fn galaxy_radius(systems: &HashMap<u32, SystemNode>) -> f64 {
    systems
        .values()
        .map(|s| s.x.hypot(s.y))
        .fold(0.0f64, f64::max)
        .ceil()
}

fn system(id: u32, node: &Node, src: &[u8], variables: &Variables) -> SystemNode {
    let mut numbers = Numbers::new(src, variables);
    let (x, y) = position(node, &mut numbers);
    let initializer = read::text(node, keys::INITIALIZER, src);
    let effect_block = effect::block(node, src);
    let star_flags: Vec<&str> = effect_block
        .map(|effect| fe_zone::star_flags(effect, src).collect())
        .unwrap_or_default();
    SystemNode {
        id,
        name: name(node, src),
        x,
        y,
        height: None,
        star_class: String::new(),
        lanes: Vec::new(),
        nebula: None,
        bypass_ids: Vec::new(),
        planet_count: 0,
        bodies: None,
        marauder: marauder::role(&initializer),
        initializer,
        spawn_weight: spawn_weight(node, src),
        spawn_modifiers: spawn_modifiers(node, src),
        spawn_script: node
            .find(keys::SPAWN_WEIGHT, src)
            .and_then(|weight| paint::script::recognise(weight, src)),
        spawn_design: read::scalar(node, keys::SPAWN_DESIGN, src).map(str::to_owned),
        fe_zone: fe_zone::parse(star_flags.iter().copied()),
        wormhole_pair: paint::wormhole_pair(star_flags.iter().copied()),
        fe_link: fe_link::parse(star_flags.iter().copied()),
        home_system: effect_block.is_some_and(|effect| is_home_system(effect, src)),
        prevented: Vec::new(),
        position_range: position_range(node, src),
        position_unread: numbers.unread,
        unread: Default::default(),
        effect_blocks: effect::blocks(node, src),
        flags: Vec::new(),
        owner: None,
        first_starbase: None,
        sector: None,
        added: false,
        turbulent: false,
    }
}

/// `spawn_weight = { base = N }`, the weight the generator places an empire by. A block
/// stating no `base` (the mods' `modifier`-only idiom) reads as `None` rather than 0,
/// because the modifiers that would decide such a weight are script this editor does not
/// read, and 0 would report the system unspawnable.
fn spawn_weight(node: &Node, src: &[u8]) -> Option<f64> {
    let weight = node.find(keys::SPAWN_WEIGHT, src)?;
    read::scalar(weight, keys::BASE, src)?
        .parse()
        .ok()
        .filter(|w: &f64| w.is_finite())
}

/// The `modifier` blocks of the `spawn_weight`, in file order: what each adds to the
/// weight and the trigger it adds it under, read as text and written back byte for byte.
fn spawn_modifiers(node: &Node, src: &[u8]) -> Vec<SpawnModifier> {
    let Some(weight) = node.find(keys::SPAWN_WEIGHT, src) else {
        return Vec::new();
    };
    weight
        .find_all(keys::MODIFIER, src)
        .map(|m| spawn::modifier(m, src))
        .collect()
}

fn nebula(node: &Node, src: &[u8], variables: &Variables) -> Nebula {
    let mut numbers = Numbers::new(src, variables);
    let (x, y) = position(node, &mut numbers);
    let radius = numbers.read(node, keys::RADIUS).unwrap_or(0.0);
    Nebula {
        name: name(node, src),
        x,
        y,
        radius,
        systems: Vec::new(),
        turbulence: None,
        unread: numbers.unread,
        unplaced: Default::default(),
        unread_members: Default::default(),
    }
}

fn name(node: &Node, src: &[u8]) -> NameTemplate {
    let text = node.find(keys::NAME, src).and_then(|name| name.text(src));
    let text = text.as_deref().unwrap_or_default();
    if text.is_empty() {
        return NameTemplate::default();
    }
    if looks_like_key(text) {
        NameTemplate::plain(text)
    } else {
        NameTemplate {
            key: text.to_owned(),
            literal: true,
            variables: Vec::new(),
        }
    }
}

/// The current bytes of one statement and its parsed `key=` node.
fn statement(doc: &Document, anchor: Anchor) -> Result<(&[u8], Node), ProjectionError> {
    let src = doc
        .current(anchor)
        .map_err(|e| ProjectionError::SectionField {
            section: keys::STATIC_GALAXY_SCENARIO,
            reason: e.to_string(),
        })?;
    let root = cst::parse_script(src, 0).map_err(|source| ProjectionError::Section {
        section: keys::STATIC_GALAXY_SCENARIO,
        source,
    })?;
    let node = root
        .children()
        .first()
        .cloned()
        .ok_or_else(|| empty(anchor))?;
    Ok((src, node))
}

fn empty(anchor: Anchor) -> ProjectionError {
    ProjectionError::Section {
        section: keys::STATIC_GALAXY_SCENARIO,
        source: CstError {
            offset: anchor.start(),
            reason: "empty statement",
        },
    }
}
