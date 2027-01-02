//! Reading a save's galaxy: every `galactic_object` entity plus the top-level `nebula`,
//! `bypasses`, `natural_wormholes`, `waystation_networks`, `galaxy_radius`, `galaxy` and
//! `flags` sections.
//!
//! Built once at load by [`GalaxyGraph::build`]. One system is re-extracted after an op
//! through [`GalaxyGraph::refresh_system`], the nebulae with their membership through
//! [`GalaxyGraph::refresh_nebulae`], the bypass links through
//! [`GalaxyGraph::refresh_bypasses`], the waystations through
//! [`GalaxyGraph::refresh_waystations`], the L-Gate through [`GalaxyGraph::refresh_lgate`],
//! one country through [`GalaxyGraph::refresh_country`] and who owns each system through
//! [`GalaxyGraph::refresh_owners`]; all run the same extraction as the build, so ops need no
//! incremental bookkeeping.

pub(crate) mod bodies;
pub(crate) mod bypasses;
mod countries;
pub(crate) mod fleets;
pub(crate) mod lgate;
pub(crate) mod nebulae;
pub(super) mod starbases;
pub(crate) mod systems;
mod waylines;

use std::collections::{HashMap, HashSet};

use crate::archive;
use crate::cst::Node;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::{each_row, row};
use crate::format::save::planet_statement;
use crate::ops::Subject;
use crate::projections::galaxy::{
    Galaxy, GalaxyGraph, GameSetup, Owners, ProjectionError, Skipped, SystemNode,
};
use crate::projections::read;
use crate::scan::{Section, Value};
use crate::views::{DocumentKind, Flag};
use crate::{NULL_ID, keys};

impl Galaxy {
    /// Project the galaxy from a document no op has edited: see [`GalaxyGraph::build`].
    /// `owners` resolves each system's owner. What can't be read is listed in `skipped`.
    fn build(doc: &Document, owners: &Owners, skipped: &mut Skipped) -> Self {
        let src = doc.original();
        let index = doc.index();
        let planets = skipped.keep(doc.inner_index(keys::PLANETS)).flatten();
        let mut systems = HashMap::new();
        let mut order = Vec::new();
        let mut starbase_system: HashMap<u32, u32> = HashMap::new();
        // A planet stands in one system. Read again for each line that names it, one with a
        // long class would take memory without end.
        let mut placed = HashSet::new();
        each_row(doc, EntityKind::System.into(), skipped, |row, skipped| {
            waylines::add_starbases(&mut starbase_system, &row);
            let mut system = systems::extract(row.id, &row.node, row.src, owners, skipped);
            system.bodies = Some(
                bodies::planet_ids(&row.node, row.src)
                    .into_iter()
                    .filter(|&planet| placed.insert(planet))
                    .filter_map(|planet| planets.and_then(|p| bodies::planet(p, planet)))
                    .map(|entity| bodies::body(entity.stmt.slice(src)))
                    .collect(),
            );
            order.push(system.id);
            systems.insert(system.id, system);
        });
        for entity in index.entities(keys::GALACTIC_OBJECT) {
            if u32::try_from(entity.id).is_err() {
                skipped.list(ProjectionError::EntityField {
                    section: keys::GALACTIC_OBJECT,
                    id: entity.id,
                    reason: "id does not fit in u32".to_owned(),
                });
            }
        }

        skipped.stand_in(keys::STARBASE_MGR, &starbase_system);

        let nebulae = nebulae::extract(doc, skipped);
        let ids: Vec<u32> = systems.keys().copied().collect();

        let bypasses = bypasses::extract(doc, &systems, skipped);
        let galaxy_radius = match index.section(keys::GALAXY_RADIUS) {
            Some(section) => skipped
                .keep(scalar_f64(section, src))
                .unwrap_or_else(|| farthest(&systems)),
            None => 0.0,
        };
        let mut block = |key| {
            let section = index.section(key)?;
            skipped.keep(read::section_node(key, section, src))
        };
        let galaxy_node = block(keys::GALAXY);
        let player = block(keys::PLAYER);
        let flags = block(keys::FLAGS);
        let core_radius = galaxy_node
            .as_ref()
            .and_then(|n| n.find(keys::CORE_RADIUS, src))
            .and_then(|n| n.scalar_str(src))
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0);
        let setup = galaxy_node.as_ref().map(|n| game_setup(n, src));
        let settings = galaxy_node
            .as_ref()
            .map(|n| archive::galaxy_settings(n, src));
        let player_countries: Vec<u32> = player
            .as_ref()
            .map(|n| {
                n.children()
                    .iter()
                    .filter_map(|entry| read::scalar_u32(entry, keys::COUNTRY, src))
                    .collect()
            })
            .unwrap_or_default();
        let player_country = player_countries.first().copied();
        let global_flags = flags
            .as_ref()
            .map(|flags| read::flag_list(flags, src))
            .unwrap_or_default();

        let mut galaxy = Self {
            systems,
            order,
            nebulae,
            lgate: flags
                .as_ref()
                .and_then(|flags| lgate::extract(flags, src, &bypasses)),
            bypasses,
            waystations: waylines::extract(doc, &starbase_system, skipped),
            // Derived from the waystations and the lanes by the refresh below.
            waylines: Vec::new(),
            galaxy_radius,
            core_radius,
            header: Vec::new(),
            kind: DocumentKind::Save,
            setup,
            player_country,
            player_countries,
            kaleidoscope: kaleidoscope(&global_flags),
            global_flags,
            settings,
            names: Default::default(),
        };
        galaxy.assign_nebulae();
        galaxy.refresh_turbulence();
        galaxy.refresh_stale(&ids);
        galaxy
    }
}

/// How far the outermost system stands, which stands in for a radius that can't be read.
fn farthest(systems: &HashMap<u32, SystemNode>) -> f64 {
    let placed = systems.values().filter(|system| system.knows_place());
    placed
        .map(|system| system.x.hypot(system.y))
        .fold(0.0, f64::max)
        .ceil()
}

impl GalaxyGraph {
    /// Project the galaxy from a freshly indexed document, one no op has edited: the bodies and
    /// the sections with one value are read from the original bytes and the rest from the current
    /// ones, so an edited document would project a mix of the two. After an op, the format's
    /// refresh brings what it touched up to date. An entry that can't be read is left out and
    /// listed in [`GalaxyGraph::skipped`]; the error is a save none of whose systems can be read.
    pub fn build(doc: &Document) -> Result<Self, ProjectionError> {
        let mut skipped = Skipped::default();
        let raw_countries = read::countries(doc, &mut skipped);
        let owners = starbases::owners(doc, &raw_countries, &mut skipped);
        let (mut countries, capitals) = countries::extract(raw_countries);

        let galaxy = Galaxy::build(doc, &owners, &mut skipped);
        if galaxy.systems.is_empty()
            && let Some(error) = skipped.unread_system()
        {
            return Err(error.clone());
        }

        let wanted = capitals
            .values()
            .copied()
            .filter(|&c| c != NULL_ID)
            .collect();
        let colony_system = countries::colony_systems(doc, &wanted, &mut skipped);
        for country in &mut countries {
            country.capital_system = capitals
                .get(&country.id)
                .and_then(|colony| colony_system.get(colony).copied());
        }

        let mut graph = Self::new(galaxy, countries, owners);
        graph.skipped = skipped;
        graph.assign_owners();
        Ok(graph)
    }

    /// Re-extract one system from `node`, the CST of its `galactic_object` entity as
    /// returned by `cst::parse` (or the `<id>=` node itself), and replace it in `systems`.
    pub fn refresh_system(
        &mut self,
        id: u32,
        node: &Node,
        src: &[u8],
    ) -> Result<(), ProjectionError> {
        let entity = system_entity(id, node, src)?;
        self.skipped.forget_entry(keys::GALACTIC_OBJECT, id);
        let mut refreshed = systems::extract(id, entity, src, &self.owners, &mut self.skipped);
        if let Some(previous) = self.systems.get_mut(&id) {
            refreshed.nebula = previous.nebula;
            refreshed.bodies = previous.bodies.take();
        }
        if self.systems.insert(id, refreshed).is_none() {
            // A save lists its systems by id, where an undone deletion puts one back.
            let at = self.order.partition_point(|&held| held < id);
            self.order.insert(at, id);
        }
        Ok(())
    }

    /// Re-read system `id`'s bodies from `node`, its `galactic_object` entity as it now
    /// stands (parsed as for [`GalaxyGraph::refresh_system`]), and each planet as `doc`
    /// now holds it.
    pub(crate) fn refresh_bodies(
        &mut self,
        id: u32,
        node: &Node,
        src: &[u8],
        doc: &Document,
    ) -> Result<(), ProjectionError> {
        let entity = system_entity(id, node, src)?;
        let mut read = Vec::new();
        let mut placed = HashSet::new();
        for planet in bodies::planet_ids(entity, src) {
            if !placed.insert(planet) {
                continue;
            }
            let Some(anchor) = planet_statement(doc, planet)? else {
                continue;
            };
            let bytes = doc
                .current(anchor)
                .map_err(|e| ProjectionError::EntityField {
                    section: keys::PLANETS,
                    id: u64::from(planet),
                    reason: e.to_string(),
                })?;
            read.push(bodies::body(bytes));
        }
        if let Some(system) = self.systems.get_mut(&id) {
            system.bodies = Some(read);
        }
        Ok(())
    }

    /// Forget system `id`, which the document no longer holds: an op deleted it, or an undo
    /// took back the op that added it.
    pub(crate) fn drop_system(&mut self, id: u32) {
        self.skipped.forget_entry(keys::GALACTIC_OBJECT, id);
        if self.systems.remove(&id).is_some() {
            self.order.retain(|&held| held != id);
        }
    }

    /// Re-extract every nebula from the document's current bytes and reassign each
    /// system's membership. Returns the systems whose `nebula` changed.
    pub fn refresh_nebulae(&mut self, doc: &Document) -> Vec<u32> {
        self.skipped.forget(keys::NEBULA);
        self.nebulae = nebulae::extract(doc, &mut self.skipped);
        let reassigned = self.assign_nebulae();
        self.refresh_turbulence();
        reassigned
    }

    /// Re-read every bypass link from the rows the document now holds, once the systems
    /// hold their `bypasses` lists as they now stand.
    pub(crate) fn refresh_bypasses(&mut self, doc: &Document) {
        let mut skipped = std::mem::take(&mut self.skipped);
        skipped.forget(keys::BYPASSES);
        skipped.forget(keys::NATURAL_WORMHOLES);
        self.bypasses = bypasses::extract(doc, &self.systems, &mut skipped);
        self.skipped = skipped;
    }

    /// Re-read every waystation from the networks and the systems' `starbases` as they now
    /// stand. [`GalaxyGraph::refresh_stale`] derives the waylines from them.
    pub(crate) fn refresh_waystations(&mut self, doc: &Document) {
        self.skipped.forget(keys::WAYSTATION_NETWORKS);
        let mut systems = HashMap::new();
        each_row(
            doc,
            EntityKind::System.into(),
            &mut self.skipped,
            |row, _| {
                waylines::add_starbases(&mut systems, &row);
            },
        );
        self.waystations = waylines::extract(doc, &systems, &mut self.skipped);
    }

    /// Re-read the global flags, and what they say of the Kaleidoscope and the L-Gate, from
    /// `flags`, the `flags=` block as it now stands. A galaxy with no L-Gate keeps none,
    /// whatever the flags say.
    pub fn refresh_lgate(&mut self, flags: &Node, src: &[u8]) {
        self.global_flags = read::flag_list(flags, src);
        self.kaleidoscope = kaleidoscope(&self.global_flags);
        if self.lgate.is_some() {
            self.lgate = Some(lgate::read_flags(flags, src));
        }
    }

    /// Re-read the settings from `galaxy`, the `galaxy=` block as it now stands.
    pub(crate) fn refresh_settings(&mut self, galaxy: &Node, src: &[u8]) {
        self.settings = Some(archive::galaxy_settings(galaxy, src));
    }

    /// Re-read country `id` from `node`, its `<id>=` entity node as it now stands. One the
    /// graph had dropped as a tombstone goes back in file order. [`Self::refresh_owners`]
    /// follows it. Returns the systems whose capital came or went as the country's moved from
    /// one to the other.
    pub(crate) fn refresh_country(
        &mut self,
        doc: &Document,
        id: u32,
        node: &Node,
        src: &[u8],
    ) -> Vec<Subject> {
        self.skipped.forget_entry(keys::COUNTRY, id);
        let mut raw = read::country(id, node, src);
        self.owners
            .fleets
            .insert(id, std::mem::take(&mut raw.owned_fleets));
        let capital = raw.capital.filter(|&c| c != NULL_ID);
        if let Some(country) = self.countries.iter().find(|c| c.id == id) {
            let was = country.capital_system;
            let now = countries::capital_system(doc, capital, was, &mut self.skipped);
            countries::refresh(&mut self.countries, raw, now);
            let moved = if was == now { [None, None] } else { [was, now] };
            return moved.into_iter().flatten().map(Subject::System).collect();
        }
        let (mut back, _) = countries::extract(vec![raw]);
        let Some(mut country) = back.pop() else {
            return Vec::new();
        };
        country.capital_system = countries::capital_system(doc, capital, None, &mut self.skipped);
        let at = |country: u32| {
            doc.index()
                .entity(keys::COUNTRY, u64::from(country))
                .map(|e| e.stmt.start)
        };
        let here = at(id);
        let position = self
            .countries
            .iter()
            .position(|c| at(c.id) > here)
            .unwrap_or(self.countries.len());
        self.countries.insert(position, country);
        Vec::new()
    }

    /// Forget country `id`, which the document now holds as a tombstone.
    pub(crate) fn drop_country(&mut self, id: u32) {
        self.countries.retain(|country| country.id != id);
        self.owners.fleets.remove(&id);
    }

    /// Bring every system's owner, every country's system count and every capital's system up to
    /// date with an edit of `touched`, once its systems and countries are read again. Returns the
    /// systems whose owner changed and the countries whose count or capital did.
    pub(crate) fn refresh_owners(&mut self, doc: &Document, touched: &[Subject]) -> Vec<Subject> {
        starbases::refresh_owners(&mut self.owners, doc, touched, &mut self.skipped);
        let (systems, mut countries) = self.assign_owners();
        countries.extend(self.refresh_capitals(doc, touched));
        countries.sort_unstable();
        countries.dedup();
        let systems = systems.into_iter().map(Subject::System);
        systems
            .chain(countries.into_iter().map(Subject::Country))
            .collect()
    }

    /// Find again the system of each capital that stood in one of `touched` when a planet is
    /// among them too, because a planet takes the capital on it along. Returns the countries whose
    /// capital is elsewhere now.
    fn refresh_capitals(&mut self, doc: &Document, touched: &[Subject]) -> Vec<u32> {
        let planet = |subject: &Subject| matches!(subject, Subject::Planet { .. });
        if !touched.iter().any(planet) {
            return Vec::new();
        }
        let edited: HashSet<u32> = touched.iter().filter_map(|s| s.system()).collect();
        let mut moved = Vec::new();
        for country in &mut self.countries {
            let Some(was) = country.capital_system.filter(|was| edited.contains(was)) else {
                continue;
            };
            let read = row(doc, EntityKind::Country.into(), country.id);
            let Some(read) = self.skipped.keep(read).flatten() else {
                continue;
            };
            let capital = read::scalar_u32(&read.node, keys::CAPITAL, read.src);
            let now = countries::capital_system(doc, capital, Some(was), &mut self.skipped);
            if now != Some(was) {
                country.capital_system = now;
                moved.push(country.id);
            }
        }
        moved
    }
}

/// System `id`'s `<id>=` node: `node` itself, or the one it holds as `cst::parse` returns it.
fn system_entity<'n>(id: u32, node: &'n Node, src: &[u8]) -> Result<&'n Node, ProjectionError> {
    let key = id.to_string();
    if node.key_str(src) == Some(key.as_str()) {
        return Ok(node);
    }
    node.find(&key, src)
        .ok_or_else(|| ProjectionError::EntityField {
            section: keys::GALACTIC_OBJECT,
            id: u64::from(id),
            reason: "entity not found in the parsed node".to_owned(),
        })
}

/// The setup screen off `node`, the parsed top-level `galaxy` block: strings empty and
/// numbers `0` (`1.0` for a fraction) where the save omits a key.
fn game_setup(node: &Node, src: &[u8]) -> GameSetup {
    let string = |key| {
        node.find(key, src)
            .and_then(|n| n.scalar_str(src))
            .unwrap_or_default()
            .to_owned()
    };
    let count = |key| {
        node.find(key, src)
            .and_then(|n| n.scalar_str(src))
            .and_then(|s| s.parse().ok())
            .unwrap_or(0)
    };
    let fraction = |key| {
        node.find(key, src)
            .and_then(|n| n.scalar_str(src))
            .and_then(|s| s.parse().ok())
            .unwrap_or(1.0)
    };
    GameSetup {
        template: string(keys::TEMPLATE),
        shape: string(keys::SHAPE),
        num_empires: count(keys::NUM_EMPIRES),
        num_advanced_empires: count(keys::NUM_ADVANCED_EMPIRES),
        num_fallen_empires: count(keys::NUM_FALLEN_EMPIRES),
        num_marauder_empires: count(keys::NUM_MARAUDER_EMPIRES),
        num_nomad_empires: count(keys::NUM_NOMAD_EMPIRES),
        num_gateways: count(keys::NUM_GATEWAYS),
        num_wormhole_pairs: count(keys::NUM_WORMHOLE_PAIRS),
        num_hyperlanes: fraction(keys::NUM_HYPERLANES),
        primitive: fraction(keys::PRIMITIVE),
        habitability: fraction(keys::HABITABILITY),
        resource_abundance: node
            .find(keys::RESOURCE_ABUNDANCE, src)
            .and_then(|n| n.scalar_str(src))
            .and_then(|s| s.parse().ok()),
    }
}

/// Set by `situation.1999` on day one, three games in ten with Nemesis, for the Kaleidoscope
/// to come.
pub const KALEIDOSCOPE_FLAG: &str = "kaleidoscope_will_spawn";

fn kaleidoscope(flags: &[Flag]) -> bool {
    flags.iter().any(|flag| flag.name == KALEIDOSCOPE_FLAG)
}

fn scalar_f64(section: &Section, src: &[u8]) -> Result<f64, ProjectionError> {
    let Value::Scalar(span) = section.value else {
        return Err(ProjectionError::SectionField {
            section: keys::GALAXY_RADIUS,
            reason: "expected a scalar".to_owned(),
        });
    };
    std::str::from_utf8(span.slice(src))
        .ok()
        .and_then(|s| s.parse().ok())
        .filter(|radius: &f64| radius.is_finite())
        .ok_or_else(|| ProjectionError::SectionField {
            section: keys::GALAXY_RADIUS,
            reason: "not a number".to_owned(),
        })
}
