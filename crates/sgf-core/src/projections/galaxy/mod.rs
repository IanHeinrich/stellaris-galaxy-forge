//! The galaxy graph: systems, hyperlanes, nebulae and bypasses, whichever document they
//! were read from.
//!
//! The types here are what the map, the ops and the validator work in; reading a document
//! into them belongs to its format (`format::save::galaxy` for a `.sav`,
//! `format::scenario` for a scenario script).

mod bypasses;
mod countries;
mod header;
mod lgate;
mod nebulae;
mod owners;
mod spawn;
mod systems;
mod waylines;

use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::archive::GalaxySettings;
use crate::cst::CstError;
use crate::message::Message;
use crate::projections::name::NameTemplate;
use crate::views::{DocumentKind, Flag};

pub use bypasses::BypassLink;
pub use countries::{CountryNode, FlagRef};
pub use lgate::{LGate, LGateOutcome};
pub(crate) use nebulae::nearest_prospective;
pub use nebulae::{Nebula, Turbulence};
pub(crate) use owners::{Owners, Station};
pub use spawn::{PaintSpawnKind, SpawnModifier, SpawnScript};
pub(crate) use systems::draw_scenario_stars;
pub use systems::{Lane, StarClasses, SystemBody, SystemNode, lane_length};
pub(crate) use waylines::bypass_between;
pub use waylines::{Wayline, Waystation};

#[derive(Debug, thiserror::Error)]
pub enum ProjectionError {
    Section {
        section: &'static str,
        #[source]
        source: CstError,
    },
    Entity {
        section: &'static str,
        id: u64,
        #[source]
        source: CstError,
    },
    EntityField {
        section: &'static str,
        id: u64,
        reason: String,
    },
    SectionField {
        section: &'static str,
        reason: String,
    },
}

impl ProjectionError {
    /// A section the projection could not read, as the player reads it; `Display` is its
    /// English.
    pub fn message(&self) -> Message {
        match self {
            Self::Section { section, source } => Message::new("errors.projection.section")
                .arg("section", *section)
                .arg("error", source.message()),
            Self::Entity {
                section,
                id,
                source,
            } => Message::new("errors.projection.entity")
                .arg("section", *section)
                .arg("id", id.to_string())
                .arg("error", source.message()),
            Self::EntityField {
                section,
                id,
                reason,
            } => Message::new("errors.projection.entity")
                .arg("section", *section)
                .arg("id", id.to_string())
                .arg("error", reason),
            Self::SectionField { section, reason } => Message::new("errors.projection.section")
                .arg("section", *section)
                .arg("error", reason),
        }
    }
}

impl fmt::Display for ProjectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message().fmt(f)
    }
}

/// One header key as it currently reads, for the app's header list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HeaderField {
    /// As written; a key such as `supports_shape` may repeat.
    pub key: String,
    /// The raw text right of `=`, scalar or block, exactly as the file holds it.
    pub value: String,
    /// The 1-based line the statement starts on in the file as opened.
    pub line: u32,
}

/// The galaxy as any document holding one describes it: where the systems are, what
/// connects them and what clouds them. Nothing here is particular to a `.sav`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Galaxy {
    pub systems: HashMap<u32, SystemNode>,
    /// System ids in file order.
    pub order: Vec<u32>,
    pub nebulae: Vec<Nebula>,
    pub bypasses: Vec<BypassLink>,
    /// The waystations the document holds, sorted by network then system. They
    /// change when an edit takes a starbase out of its network.
    pub waystations: Vec<Waystation>,
    /// The waylines [`Waystation`]s currently run, derived from the connections between
    /// them and so recomputed whenever the lanes change.
    pub waylines: Vec<Wayline>,
    pub galaxy_radius: f64,
    pub core_radius: f64,
    /// A scenario's header keys as they currently read, in file order; empty for a save.
    pub header: Vec<HeaderField>,
    /// Which document the galaxy was read from, for the checks that apply to one kind.
    pub kind: DocumentKind,
    /// The setup screen the save was started with, read from its top-level `galaxy`
    /// block; `None` for a scenario.
    pub setup: Option<GameSetup>,
    /// The `country` of the first `player` entry; `None` for a scenario or a save with
    /// none.
    pub player_country: Option<u32>,
    /// The `country` of every `player` entry, in the order the save lists them: each human
    /// empire of a multiplayer save. Empty for a scenario or a save with none.
    pub player_countries: Vec<u32>,
    /// What day-one's L-Cluster roll landed on; `None` when the galaxy has no L-Gate, or
    /// for a scenario.
    pub lgate: Option<LGate>,
    /// Day one's roll set the global flag `kaleidoscope_will_spawn`; `false` for a scenario.
    pub kaleidoscope: bool,
    /// The save's top-level `flags` block, in file order; empty for a scenario.
    pub global_flags: Vec<Flag>,
    /// The save's `galaxy` block as the Open dialog reads it; `None` for a scenario.
    pub settings: Option<GalaxySettings>,
    /// The loaded install's text for name keys, which the session sets.
    #[serde(skip)]
    pub(crate) names: LocalisedNames,
}

type Resolve = dyn Fn(&str) -> Option<String> + Send + Sync;

/// The localised text of a name key as the loaded install gives it, which is what the map
/// shows; none is known without an install.
#[derive(Clone, Default)]
pub struct LocalisedNames(Option<Arc<Resolve>>);

impl LocalisedNames {
    pub fn new(resolve: impl Fn(&str) -> Option<String> + Send + Sync + 'static) -> Self {
        Self(Some(Arc::new(resolve)))
    }

    /// The text of `key`; `None` without an install or when it has no entry.
    pub fn get(&self, key: &str) -> Option<String> {
        self.0.as_ref().and_then(|resolve| resolve(key))
    }
}

impl fmt::Debug for LocalisedNames {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.0 {
            Some(_) => "LocalisedNames(install)",
            None => "LocalisedNames(none)",
        })
    }
}

/// The setup screen a save was started with, as its top-level `galaxy` block still holds
/// it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameSetup {
    pub template: String,
    pub shape: String,
    pub num_empires: u32,
    pub num_advanced_empires: u32,
    pub num_fallen_empires: u32,
    pub num_marauder_empires: u32,
    pub num_nomad_empires: u32,
    pub num_gateways: u32,
    pub num_wormhole_pairs: u32,
    pub num_hyperlanes: f64,
    pub primitive: f64,
    pub habitability: f64,
    /// The Resource Abundance multiplier as saved: `0` for 0x, `0.25` for 0.25x. `None`
    /// for a save that does not write it.
    pub resource_abundance: Option<f64>,
}

/// A save's galaxy: the plain values plus the state only a `.sav` carries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GalaxyGraph {
    galaxy: Galaxy,
    pub countries: Vec<CountryNode>,
    /// Connected components (undirected, over lanes) counted at build.
    pub baseline_components: usize,
    /// System id → index of the component it belonged to at build (`components()` order).
    pub baseline_component: HashMap<u32, usize>,
    /// What `SystemNode::owner` resolves through.
    pub(crate) owners: Owners,
}

/// A name key as the UI shows it until real localisation exists: key prefix dropped,
/// underscores as spaces.
pub fn display_name(key: &str) -> String {
    let stripped = ["NAME_", "STAR_NAME_", "SPEC_"]
        .iter()
        .find_map(|prefix| key.strip_prefix(prefix))
        .unwrap_or(key);
    stripped.replace('_', " ").trim().to_owned()
}

/// A name as the UI shows it until real localisation exists: a literal name as written,
/// any other key through [`display_name`].
pub fn display_template(name: &NameTemplate) -> String {
    if name.literal {
        name.key.clone()
    } else {
        display_name(&name.key)
    }
}

impl Galaxy {
    /// A system's `name` as the map shows it: a literal as written, a key by the loaded
    /// install's text, and any other through [`display_name`].
    pub fn shown_name(&self, name: &NameTemplate) -> String {
        match name.literal {
            true => name.key.clone(),
            false => self
                .names
                .get(&name.key)
                .unwrap_or_else(|| display_name(&name.key)),
        }
    }

    /// The lane from `a` to `b` as listed on `a`.
    pub fn lane(&self, a: u32, b: u32) -> Option<&Lane> {
        self.systems.get(&a)?.lanes.iter().find(|l| l.to == b)
    }

    /// The first header `key` as a whole number, as the game reads it; `None` for a
    /// save, a key the header lacks, a block, or a value that is not one.
    pub fn header_count(&self, key: &str) -> Option<u32> {
        header::count(&self.header, key)
    }

    /// `field` of the first header `key = { … }` block as a whole number; `None` for a
    /// save, a key the header lacks, or a field that is not one.
    pub fn header_block_count(&self, key: &str, field: &str) -> Option<u32> {
        header::block_count(&self.header, key, field)
    }

    /// Replace the nebulae and derive each one's members from its radius, as a document
    /// that stores no member lists needs. Returns the systems whose membership changed.
    pub fn set_nebulae_by_radius(&mut self, mut nebulae: Vec<Nebula>) -> Vec<u32> {
        nebulae::fill_by_radius(&mut nebulae, &self.systems);
        self.nebulae = nebulae;
        self.assign_nebulae()
    }

    /// Place each of `ids` in the nebula [`Self::set_nebulae_by_radius`] would give it,
    /// the rest of the map as it stands; one the map no longer holds leaves its nebula.
    pub(crate) fn place_by_radius(&mut self, ids: impl IntoIterator<Item = u32>) {
        for id in ids {
            for nebula in &mut self.nebulae {
                if let Ok(at) = nebula.systems.binary_search(&id) {
                    nebula.systems.remove(at);
                }
            }
            let Some(system) = self.systems.get_mut(&id) else {
                continue;
            };
            system.nebula = nebulae::nearest_covering(&self.nebulae, system.x, system.y);
            if let Some(i) = system.nebula
                && let Err(at) = self.nebulae[i].systems.binary_search(&id)
            {
                self.nebulae[i].systems.insert(at, id);
            }
        }
    }

    /// Drop each nebula's members the map does not hold, as a removal leaves them listed,
    /// and point each system at the nebula listing it. Returns the systems whose membership
    /// changed, ascending.
    pub(crate) fn assign_nebulae(&mut self) -> Vec<u32> {
        nebulae::assign(&mut self.systems, &mut self.nebulae)
    }

    /// Read each nebula's [`Turbulence`] again from its members, as a save needs after any
    /// edit. Returns the nebulae whose turbulence changed.
    pub(crate) fn refresh_turbulence(&mut self) -> Vec<usize> {
        nebulae::set_turbulence(&mut self.nebulae, &self.systems)
    }

    /// Re-measure the lanes of `ids` and of their neighbours against [`lane_length`], and
    /// derive the waylines again from the connections the edit leaves; run once those
    /// systems hold their new positions, because staleness depends on both ends.
    pub fn refresh_stale(&mut self, ids: &[u32]) {
        systems::mark_stale(&mut self.systems, ids);
        let waylines = waylines::compute(self);
        self.waylines = waylines;
    }

    /// Each system's neighbours over hyperlanes, both ways round; a system with none maps to
    /// an empty list.
    pub fn lane_adjacency(&self) -> HashMap<u32, Vec<u32>> {
        let mut adjacent: HashMap<u32, Vec<u32>> = HashMap::with_capacity(self.systems.len());
        for system in self.systems.values() {
            adjacent.entry(system.id).or_default();
            for lane in &system.lanes {
                if self.systems.contains_key(&lane.to) {
                    adjacent.entry(system.id).or_default().push(lane.to);
                    adjacent.entry(lane.to).or_default().push(system.id);
                }
            }
        }
        adjacent
    }

    /// `from` and every system within `jumps` hyperlanes of it. A wormhole, a gateway or an
    /// L-Gate is not a jump.
    pub fn within_jumps(&self, from: &BTreeSet<u32>, jumps: usize) -> BTreeSet<u32> {
        self.jumps_up_to(from, Some(jumps)).into_keys().collect()
    }

    /// The hyperlane jumps from the nearest of `from` to each system a lane reaches, `from`
    /// itself at 0. A wormhole, a gateway or an L-Gate is not a jump.
    pub fn jumps_from(&self, from: &BTreeSet<u32>) -> HashMap<u32, usize> {
        self.jumps_up_to(from, None)
    }

    fn jumps_up_to(&self, from: &BTreeSet<u32>, limit: Option<usize>) -> HashMap<u32, usize> {
        let adjacent = self.lane_adjacency();
        let mut reached: HashMap<u32, usize> = from.iter().map(|&id| (id, 0)).collect();
        let mut frontier: Vec<u32> = from.iter().copied().collect();
        let mut step = 0;
        while !frontier.is_empty() && limit.is_none_or(|limit| step < limit) {
            step += 1;
            let mut next = Vec::new();
            for id in frontier {
                for &to in adjacent.get(&id).map(Vec::as_slice).unwrap_or_default() {
                    if let Entry::Vacant(slot) = reached.entry(to) {
                        slot.insert(step);
                        next.push(to);
                    }
                }
            }
            frontier = next;
        }
        reached
    }

    /// Connected components over lanes and wormholes (undirected); each sorted by id,
    /// largest first, and the one holding the lowest id first among equals.
    pub fn components(&self) -> Vec<Vec<u32>> {
        self.components_over(true)
    }

    /// [`Self::components`] over hyperlanes alone.
    pub fn lane_components(&self) -> Vec<Vec<u32>> {
        self.components_over(false)
    }

    fn components_over(&self, wormholes: bool) -> Vec<Vec<u32>> {
        let mut adjacent = self.lane_adjacency();
        // A wormhole names both its ends and works from the start; a gateway or an L-Gate
        // reaches anywhere only once it is open, so neither is an edge here.
        for link in &self.bypasses {
            if let BypassLink::Wormhole { a, b } = *link
                && wormholes
                && self.systems.contains_key(&a)
                && self.systems.contains_key(&b)
            {
                adjacent.entry(a).or_default().push(b);
                adjacent.entry(b).or_default().push(a);
            }
        }
        let mut seen = HashSet::with_capacity(self.systems.len());
        let mut components = Vec::new();
        let mut ids: Vec<u32> = self.systems.keys().copied().collect();
        ids.sort_unstable();
        for start in ids {
            if !seen.insert(start) {
                continue;
            }
            let mut component = vec![start];
            let mut stack = vec![start];
            while let Some(id) = stack.pop() {
                for &next in adjacent.get(&id).map(Vec::as_slice).unwrap_or(&[]) {
                    if seen.insert(next) {
                        component.push(next);
                        stack.push(next);
                    }
                }
            }
            component.sort_unstable();
            components.push(component);
        }
        components.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a[0].cmp(&b[0])));
        components
    }
}

impl GalaxyGraph {
    /// The graph a format projected, with the components as they stand counted as the
    /// baseline the validator measures later separations against.
    pub(crate) fn new(galaxy: Galaxy, countries: Vec<CountryNode>, owners: Owners) -> Self {
        let mut graph = Self {
            galaxy,
            countries,
            baseline_components: 0,
            baseline_component: HashMap::new(),
            owners,
        };
        let components = graph.components();
        graph.baseline_components = components.len();
        graph.baseline_component = membership(&components);
        graph
    }

    /// Wrap a galaxy from a document that carries no empires.
    pub fn from_galaxy(galaxy: Galaxy) -> Self {
        Self::new(galaxy, Vec::new(), Owners::default())
    }

    /// Resolve every system's owner and every country's system count again, once the systems
    /// or what they resolve through changed. Returns the systems whose owner changed and the
    /// countries whose count did.
    pub(crate) fn assign_owners(&mut self) -> (Vec<u32>, Vec<u32>) {
        let mut systems = Vec::new();
        let mut owned: HashMap<u32, u32> = HashMap::new();
        for system in self.galaxy.systems.values_mut() {
            let owner = self.owners.system(system.first_starbase, system.sector);
            if system.owner != owner {
                system.owner = owner;
                systems.push(system.id);
            }
            if let Some(owner) = owner {
                *owned.entry(owner).or_default() += 1;
            }
        }
        let mut countries = Vec::new();
        for country in &mut self.countries {
            let count = owned.get(&country.id).copied().unwrap_or(0);
            if country.system_count != count {
                country.system_count = count;
                countries.push(country.id);
            }
        }
        (systems, countries)
    }

    /// Who runs starbase `starbase`, which `system` lists: the country whose fleet its station
    /// is in, or else the system's owner.
    pub(crate) fn starbase_owner(&self, system: u32, starbase: u32) -> Option<u32> {
        let holder = self.systems.get(&system).and_then(|s| s.owner);
        self.owners.system(Some(starbase), None).or(holder)
    }

    /// The owner of a megastructure in `system` whose row names `named`: the system's owner,
    /// whom the game gives it to on load, before the one the row names. A row that names none
    /// has none.
    pub(crate) fn megastructure_owner(
        &self,
        system: Option<u32>,
        named: Option<u32>,
    ) -> Option<u32> {
        let holder = system.and_then(|id| self.systems.get(&id)?.owner);
        named.map(|named| holder.unwrap_or(named))
    }

    /// Systems no longer connected to the bulk of the component they were in at build:
    /// for each baseline component, the current component holding most of its members is
    /// its home; members anywhere else are separated, and so is a system added since build
    /// that stands in no home. Sorted by id. O(V+E).
    pub fn separated_systems(&self, components: &[Vec<u32>]) -> Vec<u32> {
        let current = membership(components);
        // Per baseline component, how many members each current component holds.
        let mut counts: HashMap<(usize, usize), usize> = HashMap::new();
        for (id, &baseline) in &self.baseline_component {
            if let Some(&now) = current.get(id) {
                *counts.entry((baseline, now)).or_default() += 1;
            }
        }
        // Home = the current component with the most members; ties go to the one that sorts
        // first in `components` (largest, then smallest id), which is deterministic.
        let mut home: HashMap<usize, (usize, usize)> = HashMap::new();
        let mut keys: Vec<_> = counts.keys().copied().collect();
        keys.sort_unstable();
        for (baseline, now) in keys {
            let n = counts[&(baseline, now)];
            let best = home.entry(baseline).or_insert((now, n));
            if n > best.1 {
                *best = (now, n);
            }
        }
        let mut separated: Vec<u32> = self
            .baseline_component
            .iter()
            .filter(|(id, baseline)| {
                current
                    .get(id)
                    .is_some_and(|now| home.get(baseline).is_some_and(|h| h.0 != *now))
            })
            .map(|(&id, _)| id)
            .collect();
        let homes: HashSet<usize> = home.values().map(|&(now, _)| now).collect();
        separated.extend(current.iter().filter_map(|(&id, now)| {
            (!self.baseline_component.contains_key(&id) && !homes.contains(now)).then_some(id)
        }));
        separated.sort_unstable();
        separated
    }
}

impl Deref for GalaxyGraph {
    type Target = Galaxy;

    fn deref(&self) -> &Self::Target {
        &self.galaxy
    }
}

impl DerefMut for GalaxyGraph {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.galaxy
    }
}

/// System id → index of its component in `components`.
fn membership(components: &[Vec<u32>]) -> HashMap<u32, usize> {
    components
        .iter()
        .enumerate()
        .flat_map(|(i, c)| c.iter().map(move |&id| (id, i)))
        .collect()
}
