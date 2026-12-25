//! The saves the sequences start from, and what a step reads of one to find its target.

use std::collections::HashSet;

use sgf_core::entity::{EntityKind, PlanetPage, get_planet_page};
use sgf_core::format::save::details::DetailsProjection;
use sgf_core::projections::galaxy::SystemNode;
use sgf_core::session::Session;
use sgf_core::views::details::BodyRole;
use strum::IntoEnumIterator;

use super::{BODIES, Kind, pick, weight};
use crate::common::edit::{build_order, order_build};
use crate::common::{self, entity_text};

/// A body of the save as it opened.
struct Body {
    id: u32,
    role: BodyRole,
}

/// A sample save and what the generators pick from that a step cannot cheaply read.
pub(super) struct Sample {
    pub label: &'static str,
    /// The save as it opened, its details not built: many ops rebuild them when they are,
    /// which costs tens of times what writing the bytes does.
    pub session: Session,
    bodies: Vec<Body>,
    /// The bodies with a colony, an anomaly or a dig site, which are few.
    marked: Vec<u32>,
    pub fleets: Vec<u32>,
    /// The megastructures it held as it opened.
    pub megastructures: HashSet<u32>,
    /// Clear places for an added system, each with the system nearest it to lay a lane to.
    pub spots: Vec<((f64, f64), u32)>,
    pub kinds: Vec<Kind>,
}

/// How many fleets [`building`] gives an order.
const BUILDING: usize = 6;

/// The save at `path`, opened as `opened`, with its first fleets under order to build a
/// megastructure at the bodies the steps aim at most: neither sample holds such an order, and
/// no op gives one.
pub(super) fn building(path: &str, opened: Session) -> Session {
    let opened = common::warm(opened);
    let details = opened.details().expect("details");
    let systems = opened.graph().order.iter();
    let orders: Vec<String> = systems
        .filter_map(|&system| Some((system, details.raw(system)?)))
        .flat_map(|(system, raw)| raw.planets.iter().map(move |planet| (system, planet)))
        .filter(|(_, planet)| BODIES.contains(&planet.role))
        .map(|(system, planet)| build_order(planet.id, planet.at.expect("a point"), system))
        .take(BUILDING)
        .collect();
    let mut fleets = fleets(&opened, &details);
    fleets.retain(|&fleet| {
        entity_text(&opened, EntityKind::Fleet, fleet).contains("\n\t\tcurrent_order=\n")
    });
    common::open_edited_sample(path, |text, _| {
        for (&fleet, order) in fleets.iter().zip(&orders) {
            order_build(text, fleet, order);
        }
    })
}

/// The fleets of the save, by the systems they stand in.
fn fleets(session: &Session, details: &DetailsProjection) -> Vec<u32> {
    let systems = session.graph().order.iter();
    systems
        .filter_map(|&system| details.raw(system))
        .flat_map(|raw| raw.fleets.iter().map(|fleet| fleet.id))
        .collect()
}

impl Sample {
    pub fn new(label: &'static str, session: Session, delete_system: bool) -> Self {
        let details = common::warm(session.clone()).details().expect("details");
        let graph = session.graph();
        let bodies = graph
            .order
            .iter()
            .filter_map(|&system| details.raw(system))
            .flat_map(|raw| {
                raw.planets.iter().map(|planet| Body {
                    id: planet.id,
                    role: planet.role,
                })
            })
            .collect();
        let marked = (graph.order.iter())
            .filter_map(|&system| details.raw(system))
            .flat_map(|raw| {
                let dug = |id| raw.sites.iter().any(|site| site.planet == id);
                (raw.planets.iter())
                    .filter(move |p| p.colonised || p.anomaly.is_some() || dug(p.id))
                    .map(|planet| planet.id)
            })
            .collect();
        let fleets = fleets(&session, &details);
        let megastructures = graph
            .order
            .iter()
            .flat_map(|&system| {
                let text = entity_text(&session, EntityKind::System, system);
                ids(&text, "megastructures")
            })
            .collect();
        let spots = common::free_spots(&session, 6, 40.0)
            .into_iter()
            .map(|(x, y)| {
                let near = graph
                    .systems
                    .values()
                    .min_by(|a, b| distance(a, (x, y)).total_cmp(&distance(b, (x, y))))
                    .expect("a system");
                ((x, y), near.id)
            })
            .collect();
        let kinds = Kind::iter()
            .filter(|&kind| delete_system || kind != Kind::DeleteSystem)
            .flat_map(|kind| std::iter::repeat_n(kind, weight(kind)))
            .collect();
        Self {
            label,
            session,
            bodies,
            marked,
            fleets,
            megastructures,
            spots,
            kinds,
        }
    }

    /// The bodies added since the save opened that it still holds.
    fn added(&self, session: &Session) -> Vec<u32> {
        let opened = &self.session.graph().systems;
        let mut systems: Vec<&SystemNode> = session
            .graph()
            .systems
            .values()
            .filter(|node| {
                (opened.get(&node.id)).is_none_or(|was| was.planet_count != node.planet_count)
            })
            .collect();
        systems.sort_by_key(|node| node.id);
        systems
            .iter()
            .flat_map(|node| ids(&entity_text(session, EntityKind::System, node.id), "planet"))
            .filter(|id| self.bodies.iter().all(|body| body.id != *id))
            .collect()
    }

    /// The first body of `roles` from the `at`th on whose page `wanted` accepts, in the 32 it is
    /// one of, so that what an edit put on one of them is found, and after those among the
    /// bodies the save marked. A third of the time an added body, whatever its role.
    pub fn body(
        &self,
        session: &Session,
        roles: &[BodyRole],
        at: u32,
        wanted: impl Fn(&PlanetPage) -> bool,
    ) -> Option<(u32, PlanetPage)> {
        let page = |id: u32| {
            let page = get_planet_page(session.doc(), id).ok()?;
            wanted(&page).then_some((id, page))
        };
        let added = pick(&self.added(session), at / 3).copied();
        if let Some(found) = added.filter(|_| at.is_multiple_of(3)).and_then(page) {
            return Some(found);
        }
        let ids: Vec<u32> = (self.bodies.iter())
            .filter(|body| roles.contains(&body.role))
            .map(|body| body.id)
            .collect();
        let at = at as usize % ids.len().max(1);
        let near = ids.chunks(32).nth(at / 32)?;
        let marked = self.marked.iter().cycle().skip(at).take(self.marked.len());
        (near.iter().cycle().skip(at % 32).take(near.len()))
            .chain(marked)
            .find_map(|&id| page(id))
    }
}

pub(super) fn distance(system: &SystemNode, (x, y): (f64, f64)) -> f64 {
    (system.x - x).hypot(system.y - y)
}

/// The lines of the block `key` of an entity's `text`, without their indentation.
pub(super) fn block<'t>(text: &'t str, key: &str) -> Vec<&'t str> {
    let indent = |line: &str| line.len() - line.trim_start().len();
    let mut lines = text
        .lines()
        .skip_while(|line| line.trim().strip_suffix('=') != Some(key));
    let Some(opening) = lines.next() else {
        return Vec::new();
    };
    lines
        .skip(1)
        .take_while(|line| line.trim() != "}" || indent(line) != indent(opening))
        .map(str::trim)
        .collect()
}

/// The first country from place `at` on that has not visited all of `systems`, which most of the
/// 4.6 sample's have, with those it has not.
pub(super) fn unvisited(session: &Session, systems: &[u32], at: u32) -> Option<(u32, Vec<u32>)> {
    let countries = &session.graph().countries;
    let start = at as usize % countries.len().max(1);
    let turned = countries[start..].iter().chain(&countries[..start]);
    turned.map(|country| country.id).find_map(|country| {
        let text = entity_text(session, EntityKind::Country, country);
        let visited: HashSet<u32> = ids(&text, "visited_objects").into_iter().collect();
        let left = systems.iter().filter(|id| !visited.contains(id));
        let left: Vec<u32> = left.copied().collect();
        (!left.is_empty()).then_some((country, left))
    })
}

/// The ids an entity's `text` lists under `key`, as `key=1` once an id or as `key={ 1 2 }`.
pub(super) fn ids(text: &str, key: &str) -> Vec<u32> {
    let single = text.lines().filter_map(|line| {
        let (name, id) = line.strip_prefix("\t\t")?.split_once('=')?;
        (name == key).then(|| id.parse().ok())?
    });
    let listed = block(text, key);
    let listed = listed.iter().flat_map(|line| line.split_whitespace());
    single
        .chain(listed.filter_map(|id| id.parse().ok()))
        .collect()
}
