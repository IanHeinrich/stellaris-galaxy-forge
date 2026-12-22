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
mod resolve;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::document::Document;
use crate::projections::galaxy::{GalaxyGraph, ProjectionError, StarClasses};
use crate::projections::read;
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
    /// every system again on an edit; kept up to date by [`Self::refresh_planets`] and
    /// [`Self::refresh_systems`].
    overlaps: HashMap<u32, Vec<Issue>>,
    /// Which bodies are stars, as the session held it when this was built.
    stars: Arc<StarClasses>,
}

impl DetailsProjection {
    /// Project every system in `graph`, and its planets, from the bytes now standing for
    /// each entry, a body being a star as `stars` says.
    pub fn build(
        doc: &Document,
        graph: &GalaxyGraph,
        stars: Arc<StarClasses>,
    ) -> Result<Self, ProjectionError> {
        let src = doc.original();
        let index = doc.index();
        let countries = extract::countries(&read::countries(doc)?, graph.owners.fleet_owners());
        let deposit_kind = extract::deposit_kinds(doc)?;
        let colony_pops = extract::colony_pops(index, src)?;
        let ship_sizes = extract::ship_sizes(index, src)?;

        let mut by_system: HashMap<u32, RawSystemDetails> = graph
            .systems
            .keys()
            .map(|&id| (id, RawSystemDetails::default()))
            .collect();
        extract::present(doc, graph, &countries, &ship_sizes, &mut by_system)?;
        let tables = extract::PlanetTables {
            countries: &countries,
            deposit_kind: &deposit_kind,
            colony_pops: &colony_pops,
            stars: &stars,
        };
        let planet_system = extract::planets(doc, &tables, &mut by_system)?;
        extract::megastructures(doc, graph, &countries, &mut by_system)?;
        extract::sites(doc, &planet_system, &mut by_system)?;
        extract::wormholes(doc, graph, &mut by_system)?;
        let overlaps = by_system
            .iter()
            .map(|(&id, raw)| (id, validate::bodies::overlaps(id, raw)))
            .collect();
        Ok(Self {
            by_system,
            overlaps,
            stars,
        })
    }

    /// Read again each of `planets`, as (planet, system), from the bytes now standing for it,
    /// the point of each megastructure tied to one and of each starbase and fleet of their
    /// systems, then the overlap findings of every system touched. What other tables say of a
    /// planet, its capital, pre-FTL owner, deposits and pops, stays as the build read it.
    pub fn refresh_planets(
        &mut self,
        doc: &Document,
        planets: impl IntoIterator<Item = (u32, u32)>,
    ) -> Result<(), ProjectionError> {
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
            if let Some(fresh) = extract::planet(doc, id, primary, &self.stars)? {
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
                extract::refresh_megastructures(doc, &read, details)?;
                extract::refresh_starbases(doc, system, details)?;
                extract::refresh_fleets(doc, system, details)?;
            }
            self.refresh_overlaps(system);
        }
        Ok(())
    }

    /// Read again the belts and `inner_radius` of each of the systems `ids` from the bytes
    /// now standing for its entry, and the point of each of its natural wormholes, then its
    /// overlap findings.
    pub fn refresh_systems(
        &mut self,
        doc: &Document,
        ids: impl IntoIterator<Item = u32>,
    ) -> Result<(), ProjectionError> {
        for id in ids {
            if let Some(details) = self.by_system.get_mut(&id) {
                extract::refresh_geometry(doc, id, details)?;
            }
            self.refresh_overlaps(id);
        }
        Ok(())
    }

    /// Recompute `system`'s cached overlap findings from its details as they now stand.
    fn refresh_overlaps(&mut self, system: u32) {
        if let Some(raw) = self.by_system.get(&system) {
            let issues = validate::bodies::overlaps(system, raw);
            self.overlaps.insert(system, issues);
        }
    }

    /// Every cached overlap finding, of every system: [`crate::session::Session::validate`]
    /// appends these once the details are built.
    pub fn overlap_issues(&self) -> Vec<Issue> {
        self.overlaps.values().flatten().cloned().collect()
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
