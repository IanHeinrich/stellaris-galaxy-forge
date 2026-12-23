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
mod nebulae;
pub(super) mod starbases;
pub(crate) mod systems;
mod waylines;

use std::collections::{HashMap, HashSet};

use crate::archive;
use crate::cst::Node;
use crate::document::Document;
use crate::format::save::planet_statement;
use crate::ops::Subject;
use crate::projections::galaxy::{Galaxy, GalaxyGraph, GameSetup, Owners, ProjectionError};
use crate::projections::read;
use crate::scan::{Index, Section, Value};
use crate::views::{DocumentKind, Flag};
use crate::{NULL_ID, keys};

impl Galaxy {
    /// Project the galaxy from indexed bytes; `src` is what `index` was scanned over, so
    /// a document with edits must pass its current bytes and index, not the originals.
    ///
    /// `owners` resolves each system's owner. `planets`, the inner index of the `planets`
    /// section over the same `src`, gives each system its bodies.
    pub(crate) fn build(
        index: &Index,
        planets: Option<&Index>,
        src: &[u8],
        owners: &Owners,
    ) -> Result<Self, ProjectionError> {
        let mut systems = HashMap::new();
        let mut order = Vec::new();
        let mut starbase_system: HashMap<u32, u32> = HashMap::new();
        // A planet stands in one system. Read again for each line that names it, one with a
        // long class would take memory without end.
        let mut placed = HashSet::new();
        for entity in index.entities(keys::GALACTIC_OBJECT) {
            let Some(node) = read::entity_node(entity, src, keys::GALACTIC_OBJECT)? else {
                continue;
            };
            let id = u32::try_from(entity.id).map_err(|_| ProjectionError::EntityField {
                section: keys::GALACTIC_OBJECT,
                id: entity.id,
                reason: "id does not fit in u32".to_owned(),
            })?;
            for starbase in read::ids(&node, keys::STARBASES, src) {
                if starbase != NULL_ID {
                    starbase_system.entry(starbase).or_insert(id);
                }
            }
            let mut system = systems::extract(id, &node, src, owners)?;
            system.bodies = Some(
                bodies::planet_ids(&node, src)
                    .into_iter()
                    .filter(|&planet| placed.insert(planet))
                    .filter_map(|planet| planets.and_then(|p| bodies::planet(p, planet)))
                    .map(|entity| bodies::body(entity.stmt.slice(src)))
                    .collect(),
            );
            order.push(system.id);
            systems.insert(system.id, system);
        }

        let nebulae = nebulae::extract(index, src)?;
        let ids: Vec<u32> = systems.keys().copied().collect();

        let bypasses = bypasses::extract(index, src, &systems)?;
        let lgate = lgate::extract(index, src, &bypasses)?;
        let galaxy_radius = index
            .section(keys::GALAXY_RADIUS)
            .map(|s| scalar_f64(s, src))
            .transpose()?
            .unwrap_or(0.0);
        let galaxy_node = index
            .section(keys::GALAXY)
            .map(|section| read::section_node(keys::GALAXY, section, src))
            .transpose()?;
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
        let player_countries: Vec<u32> = index
            .section(keys::PLAYER)
            .map(|section| read::section_node(keys::PLAYER, section, src))
            .transpose()?
            .as_ref()
            .map(|n| {
                n.children()
                    .iter()
                    .filter_map(|entry| read::scalar_u32(entry, keys::COUNTRY, src))
                    .collect()
            })
            .unwrap_or_default();
        let player_country = player_countries.first().copied();

        let mut galaxy = Self {
            systems,
            order,
            nebulae,
            bypasses,
            waystations: waylines::extract(index, src, &starbase_system)?,
            // Derived from the waystations and the lanes by the refresh below.
            waylines: Vec::new(),
            galaxy_radius,
            core_radius,
            header: Vec::new(),
            kind: DocumentKind::Save,
            setup,
            player_country,
            player_countries,
            lgate,
            kaleidoscope: kaleidoscope(index, src)?,
            global_flags: global_flags_of_index(index, src)?,
            settings,
            names: Default::default(),
        };
        galaxy.assign_nebulae();
        galaxy.refresh_turbulence();
        galaxy.refresh_stale(&ids);
        Ok(galaxy)
    }
}

impl GalaxyGraph {
    /// Project the galaxy from a freshly indexed document, one no op has edited: the
    /// countries, sectors, starbases and stations are read from the current bytes and the
    /// rest from the original ones, so an edited document would project a mix of the two.
    /// After an op, the format's refresh brings what it touched up to date.
    pub fn build(doc: &Document) -> Result<Self, ProjectionError> {
        let src = doc.original();
        let index = doc.index();

        let raw_countries = read::countries(doc)?;
        let owners = starbases::owners(doc, &raw_countries)?;
        let (mut countries, capitals) = countries::extract(raw_countries);

        let planets = doc.inner_index(keys::PLANETS)?;
        let galaxy = Galaxy::build(index, planets, src, &owners)?;

        let wanted = capitals
            .values()
            .copied()
            .filter(|&c| c != NULL_ID)
            .collect();
        let colony_system = countries::colony_systems(doc, &wanted)?;
        for country in &mut countries {
            country.capital_system = capitals
                .get(&country.id)
                .and_then(|colony| colony_system.get(colony).copied());
        }

        let mut graph = Self::new(galaxy, countries, owners);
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
        let mut refreshed = systems::extract(id, entity, src, &self.owners)?;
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
        if self.systems.remove(&id).is_some() {
            self.order.retain(|&held| held != id);
        }
    }

    /// Re-extract every nebula from the document's current bytes and reassign each
    /// system's membership. Returns the systems whose `nebula` changed.
    pub fn refresh_nebulae(&mut self, doc: &Document) -> Result<Vec<u32>, ProjectionError> {
        self.nebulae = nebulae::extract_current(doc)?;
        let reassigned = self.assign_nebulae();
        self.refresh_turbulence();
        Ok(reassigned)
    }

    /// Re-read every bypass link from the rows the document now holds, once the systems
    /// hold their `bypasses` lists as they now stand.
    pub(crate) fn refresh_bypasses(&mut self, doc: &Document) -> Result<(), ProjectionError> {
        self.bypasses = bypasses::extract_current(doc, &self.systems)?;
        Ok(())
    }

    /// Re-read every waystation from the networks and the systems' `starbases` as they now
    /// stand. [`GalaxyGraph::refresh_stale`] derives the waylines from them.
    pub(crate) fn refresh_waystations(&mut self, doc: &Document) -> Result<(), ProjectionError> {
        self.waystations = waylines::extract_current(doc)?;
        Ok(())
    }

    /// Re-read the global flags, and the L-Gate, from `flags`, the `flags=` block as it now
    /// stands. A galaxy with no L-Gate keeps none, whatever the flags say.
    pub fn refresh_lgate(&mut self, flags: &Node, src: &[u8]) {
        self.global_flags = read::flag_list(flags, src);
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
    ) -> Result<Vec<Subject>, ProjectionError> {
        let mut raw = read::country(id, node, src);
        self.owners
            .fleets
            .insert(id, std::mem::take(&mut raw.owned_fleets));
        let capital = raw.capital.filter(|&c| c != NULL_ID);
        if let Some(country) = self.countries.iter().find(|c| c.id == id) {
            let was = country.capital_system;
            let now = countries::capital_system(doc, capital, was)?;
            countries::refresh(&mut self.countries, raw, now);
            let moved = if was == now { [None, None] } else { [was, now] };
            return Ok(moved.into_iter().flatten().map(Subject::System).collect());
        }
        let (mut back, _) = countries::extract(vec![raw]);
        let Some(mut country) = back.pop() else {
            return Ok(Vec::new());
        };
        country.capital_system = countries::capital_system(doc, capital, None)?;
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
        Ok(Vec::new())
    }

    /// Forget country `id`, which the document now holds as a tombstone.
    pub(crate) fn drop_country(&mut self, id: u32) {
        self.countries.retain(|country| country.id != id);
        self.owners.fleets.remove(&id);
    }

    /// Bring every system's owner and every country's system count up to date with an edit
    /// of `touched`, once its systems and countries are read again. Returns the systems whose
    /// owner changed and the countries whose count did.
    pub(crate) fn refresh_owners(
        &mut self,
        doc: &Document,
        touched: &[Subject],
    ) -> Result<Vec<Subject>, ProjectionError> {
        starbases::refresh_owners(&mut self.owners, doc, touched)?;
        let (systems, countries) = self.assign_owners();
        let systems = systems.into_iter().map(Subject::System);
        Ok(systems
            .chain(countries.into_iter().map(Subject::Country))
            .collect())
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
const KALEIDOSCOPE_FLAG: &str = "kaleidoscope_will_spawn";

fn kaleidoscope(index: &Index, src: &[u8]) -> Result<bool, ProjectionError> {
    let Some(section) = index.section(keys::FLAGS) else {
        return Ok(false);
    };
    let flags = read::section_node(keys::FLAGS, section, src)?;
    Ok(flags.find(KALEIDOSCOPE_FLAG, src).is_some())
}

fn global_flags_of_index(index: &Index, src: &[u8]) -> Result<Vec<Flag>, ProjectionError> {
    let Some(section) = index.section(keys::FLAGS) else {
        return Ok(Vec::new());
    };
    let flags = read::section_node(keys::FLAGS, section, src)?;
    Ok(read::flag_list(&flags, src))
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
        .ok_or_else(|| ProjectionError::SectionField {
            section: keys::GALAXY_RADIUS,
            reason: "not a number".to_owned(),
        })
}
