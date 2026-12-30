//! Per-system facts for the zoom-in map tier: planets, orbital deposits, the starbase,
//! the fleets present, megastructures and dig sites, projected from the `planets`,
//! `deposit`, `colony`, `starbase_mgr`, `ships`, `ship_design`, `fleet`, `country`,
//! `megastructures`, `archaeological_sites`, `natural_wormholes`, `bypasses` and
//! `galactic_object` sections.
//!
//! Built lazily (see `Session::details`) because it parses about half the file. The raw
//! projection keeps save keys (`d_energy_5`, `pc_continental`); [`DetailsProjection::resolve`]
//! turns them into resources and habitability through a [`DetailsResolver`], so game data
//! can plug in later without rebuilding.

mod extract;
mod fleets;
mod resolve;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::document::Document;
use crate::format::save::{planet_statement, planet_statements};
use crate::overlay::Anchor;
use crate::projections::galaxy::{GalaxyGraph, ProjectionError, Skipped, StarClasses};
use crate::projections::read;
use crate::validate::unread::unread_entry;
use crate::validate::{self, Issue};
use crate::views::details::SystemDetails;

pub use extract::{RawPlanet, RawStarbase, RawSystemDetails};
pub use resolve::{DetailsResolver, HeuristicResolver};

/// What one row of a save is drawn from: a megastructure's type, a starbase's level or a
/// planet's class, with its culture and where it stands, as the system view reads them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModelUse {
    pub kind: ModelUseKind,
    /// The megastructure's `type`, the starbase's level or the planet's class.
    pub key: String,
    pub culture: Option<String>,
    /// A planet's `entity_name`; `None` for anything else.
    pub entity: Option<String>,
    /// `coordinate` x/y, relative to its system's centre.
    pub at: Option<(f64, f64)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ModelUseKind {
    Megastructure,
    Starbase,
    Planet,
}

#[derive(Debug, Clone)]
pub struct DetailsProjection {
    by_system: HashMap<u32, RawSystemDetails>,
    /// [`validate::bodies::overlaps`] of each system, cached so `validate` never resolves
    /// every system again on an edit; kept up to date by [`Self::refresh_planets`],
    /// [`Self::refresh_systems`] and [`Self::refresh_owners`].
    overlaps: HashMap<u32, Vec<Issue>>,
    /// Which bodies are stars, as the session held it when this was built.
    stars: Arc<StarClasses>,
    countries: extract::Countries,
    /// What of the systems can't be read, so that the details go without it.
    skipped: Skipped,
}

impl DetailsProjection {
    /// Project every system in `graph`, and its planets, from the bytes now standing for
    /// each entry, a body being a star as `stars` says. An entry that can't be read is left out.
    pub fn build(doc: &Document, graph: &GalaxyGraph, stars: Arc<StarClasses>) -> Self {
        let mut skipped = Skipped::default();
        let mut details = Self {
            by_system: HashMap::new(),
            overlaps: HashMap::new(),
            stars,
            countries: extract::countries(&read::countries(doc, &mut skipped)),
            skipped,
        };
        let systems = graph.systems.keys().copied();
        let planets = details.skipped.keep(planet_statements(doc));
        details.read(doc, graph, systems, planets.unwrap_or_default());
        details
    }

    /// Project only `systems`, whose bodies are `planets`, as an op left them, as [`Self::build`]
    /// projects every system. What the countries are is taken from `before`, the details the
    /// document had before the op, and read from `doc` without them.
    pub(crate) fn of_added(
        doc: &Document,
        graph: &GalaxyGraph,
        stars: Arc<StarClasses>,
        before: Option<&Self>,
        systems: &[u32],
        planets: &HashSet<u32>,
    ) -> Result<Self, ProjectionError> {
        let mut skipped = Skipped::default();
        let countries = match before {
            Some(before) => before.countries.clone(),
            None => extract::countries(&read::countries(doc, &mut skipped)),
        };
        let mut details = Self {
            by_system: HashMap::new(),
            overlaps: HashMap::new(),
            stars,
            countries,
            skipped,
        };
        let mut statements = planet_statements(doc)?;
        statements.retain(|(id, _)| planets.contains(id));
        details.read(doc, graph, systems.iter().copied(), statements);
        Ok(details)
    }

    /// Read `systems` whole, `planets` being the statements of at least their bodies in file
    /// order.
    fn read(
        &mut self,
        doc: &Document,
        graph: &GalaxyGraph,
        systems: impl IntoIterator<Item = u32>,
        planets: Vec<(u32, Anchor)>,
    ) {
        let skipped = &mut self.skipped;
        let mut read: HashMap<u32, RawSystemDetails> = systems
            .into_iter()
            .map(|id| (id, RawSystemDetails::default()))
            .collect();
        let listed = extract::present(doc, graph, &mut read, skipped);
        let planet_system = extract::planets(
            doc,
            planets,
            &listed,
            &self.countries,
            &self.stars,
            &mut read,
            skipped,
        );
        extract::megastructures(doc, graph, &self.countries, &mut read, skipped);
        extract::sites(doc, &planet_system, &mut read, skipped);
        extract::wormholes(doc, graph, &mut read, skipped);
        for (id, raw) in read {
            self.overlaps
                .insert(id, validate::bodies::overlaps(id, &raw));
            self.by_system.insert(id, raw);
        }
    }

    /// Bring the details up to date with an edit of who owns the systems `systems`, which
    /// rewrote the countries `countries`: those systems, and any other a fleet, a starbase or a
    /// capital of which changed hands, are read again whole. The edit leaves every system the
    /// bodies it had, and every country its type and culture.
    pub fn refresh_owners(
        &mut self,
        doc: &Document,
        graph: &GalaxyGraph,
        systems: impl IntoIterator<Item = u32>,
        countries: impl IntoIterator<Item = u32>,
    ) {
        let capitals = self
            .countries
            .refresh_capitals(doc, countries, &mut self.skipped);
        let fleet_owner = graph.owners.fleet_owners();
        let changed = |id: u32, raw: &RawSystemDetails| {
            raw.fleets
                .iter()
                .any(|fleet| fleet.owner != fleet_owner.get(&fleet.id).copied())
                || raw
                    .starbases
                    .iter()
                    .any(|starbase| starbase.owner != graph.starbase_owner(id, starbase.id))
                || raw
                    .planets
                    .iter()
                    .any(|planet| planet.colony.is_some_and(|id| capitals.contains(&id)))
        };
        let mut stale: HashSet<u32> = systems.into_iter().collect();
        stale.extend(
            self.by_system
                .iter()
                .filter(|&(&id, raw)| changed(id, raw))
                .map(|(&id, _)| id),
        );
        let mut planets = Vec::new();
        for planet in stale
            .iter()
            .filter_map(|id| self.by_system.get(id))
            .flat_map(|raw| &raw.planets)
        {
            let statement = self.skipped.keep(planet_statement(doc, planet.id));
            planets.extend(statement.flatten().map(|anchor| (planet.id, anchor)));
        }
        self.read(doc, graph, stale, planets);
    }

    /// Read again each of `planets`, as (planet, system), from the bytes now standing for it,
    /// the point of each megastructure tied to one and of each starbase and fleet of their
    /// systems, then the overlap findings of every system touched. What other tables say of a
    /// planet, its capital, pre-FTL owner, deposits and pops, stays as the build read it.
    pub fn refresh_planets(
        &mut self,
        doc: &Document,
        planets: impl IntoIterator<Item = (u32, u32)>,
    ) {
        let skipped = &mut self.skipped;
        let mut touched = HashSet::new();
        let mut read = Vec::new();
        for (id, system) in planets {
            touched.insert(system);
            read.push(id);
            let Some(details) = self.by_system.get_mut(&system) else {
                continue;
            };
            let primary = details.primary == Some(id);
            let Some(planet) = details.planets.iter_mut().find(|p| p.id == id) else {
                continue;
            };
            let fresh = extract::planet(doc, id, primary, &self.stars);
            if let Some(fresh) = skipped.keep_in(&[system], fresh).flatten() {
                *planet = RawPlanet {
                    capital: planet.capital,
                    pre_ftl: planet.pre_ftl,
                    deposits: std::mem::take(&mut planet.deposits),
                    pops: planet.pops,
                    culture: planet.culture.take(),
                    ..fresh
                };
            }
        }
        for system in touched {
            if let Some(details) = self.by_system.get_mut(&system) {
                extract::refresh_megastructures(doc, &read, details, &mut self.skipped);
                extract::refresh_starbases(doc, system, details, &mut self.skipped);
                fleets::refresh_fleets(doc, system, details, &mut self.skipped);
            }
            self.refresh_overlaps(system);
        }
    }

    /// Read again the belts and `inner_radius` of each of the systems `ids` from the bytes
    /// now standing for its entry, and the point of each of its natural wormholes, then its
    /// overlap findings.
    pub fn refresh_systems(&mut self, doc: &Document, ids: impl IntoIterator<Item = u32>) {
        for id in ids {
            if let Some(details) = self.by_system.get_mut(&id) {
                extract::refresh_geometry(doc, id, details, &mut self.skipped);
            }
            self.refresh_overlaps(id);
        }
    }

    /// Recompute `system`'s cached overlap findings from its details as they now stand.
    fn refresh_overlaps(&mut self, system: u32) {
        if let Some(raw) = self.by_system.get(&system) {
            let issues = validate::bodies::overlaps(system, raw);
            self.overlaps.insert(system, issues);
        }
    }

    /// Every cached overlap finding, of every system, and everything that can't be read and that
    /// `graph` doesn't list too: [`crate::session::Session::validate`] appends these once the
    /// details are built.
    pub fn issues(&self, doc: &Document, graph: &GalaxyGraph) -> Vec<Issue> {
        let unread = self.skipped.beyond(graph.skipped());
        unread
            .map(|skip| unread_entry(doc, graph, skip))
            .chain(self.overlaps.values().flatten().cloned())
            .collect()
    }

    /// The system's details with each planet's deposits summed into resources by
    /// `resolver`, and the system's resources the sum of those rows.
    pub fn resolve(
        &self,
        id: u32,
        resolver: &dyn DetailsResolver,
        with_game_data: bool,
    ) -> Option<SystemDetails> {
        let raw = self.by_system.get(&id)?;
        Some(resolve::resolve(id, raw, resolver, with_game_data))
    }

    /// Every megastructure row, starbase and planet of every system, with what picks the
    /// model each is drawn from, in system order.
    pub fn models(&self) -> Vec<ModelUse> {
        let mut systems: Vec<(&u32, &RawSystemDetails)> = self.by_system.iter().collect();
        systems.sort_by_key(|(id, _)| **id);
        let mut uses = Vec::new();
        for (_, raw) in systems {
            uses.extend(raw.megastructures.iter().map(|m| ModelUse {
                kind: ModelUseKind::Megastructure,
                key: m.kind.clone(),
                culture: m.culture.clone(),
                entity: None,
                at: m.at,
            }));
            uses.extend(raw.starbases.iter().map(|s| ModelUse {
                kind: ModelUseKind::Starbase,
                key: s.level.clone(),
                culture: s.culture.clone(),
                entity: None,
                at: s.at,
            }));
            uses.extend(raw.planets.iter().map(|p| ModelUse {
                kind: ModelUseKind::Planet,
                key: p.class.clone(),
                culture: p.culture.clone(),
                entity: p.entity_name.clone(),
                at: p.at,
            }));
        }
        uses
    }

    /// Planet `id` and its moons as their own entities now read, as the details of a system
    /// that lists only them: the system the planet names, else `system`, resolved as
    /// [`Self::resolve`] resolves a system's. It answers for a
    /// body whose system's details don't list it, so it reads none of the tables a build
    /// joins: capitals, pre-FTL owners, deposits and pops are left empty. `None` when the
    /// save holds no such planet.
    pub fn unlisted_body(
        doc: &Document,
        id: u32,
        system: u32,
        stars: &StarClasses,
        resolver: &dyn DetailsResolver,
        with_game_data: bool,
    ) -> Result<Option<SystemDetails>, ProjectionError> {
        let Some(extract::PlanetAlone { origin, planets }) = extract::planet_alone(doc, id, stars)?
        else {
            return Ok(None);
        };
        let raw = RawSystemDetails {
            planets,
            ..RawSystemDetails::default()
        };
        let system = origin.unwrap_or(system);
        Ok(Some(resolve::resolve(
            system,
            &raw,
            resolver,
            with_game_data,
        )))
    }

    pub fn raw(&self, id: u32) -> Option<&RawSystemDetails> {
        self.by_system.get(&id)
    }

    /// Systems projected, whether or not anything was found in them.
    pub fn len(&self) -> usize {
        self.by_system.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_system.is_empty()
    }
}
