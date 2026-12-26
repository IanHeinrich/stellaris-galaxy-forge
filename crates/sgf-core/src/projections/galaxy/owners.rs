//! What a save says of who owns what, from which each system's owner resolves.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use crate::NULL_ID;

/// The station of one starbase.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(crate) struct Station {
    pub ship: u32,
    /// The fleet the station ship is in; `None` while the ship is gone or in none.
    pub fleet: Option<u32>,
}

/// A save's owners as its document now stands; empty for a scenario.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct Owners {
    /// Sector id → owning country id, from the top-level `sectors` section.
    pub sectors: HashMap<u32, u32>,
    /// Country id → the fleets of its `fleets_manager.owned_fleets`.
    pub fleets: BTreeMap<u32, Vec<u32>>,
    /// Starbase id → its station; one that names none is left out.
    pub stations: HashMap<u32, Station>,
    /// Starbase id → the country running it, which [`Self::derive_starbases`] keeps.
    starbases: HashMap<u32, u32>,
}

impl Owners {
    pub fn new(
        sectors: HashMap<u32, u32>,
        fleets: BTreeMap<u32, Vec<u32>>,
        stations: HashMap<u32, Station>,
    ) -> Self {
        let mut owners = Self {
            sectors,
            fleets,
            stations,
            starbases: HashMap::new(),
        };
        owners.derive_starbases();
        owners
    }

    /// Fleet id → the country that lists it.
    pub fn fleet_owners(&self) -> HashMap<u32, u32> {
        self.fleets
            .iter()
            .flat_map(|(&country, fleets)| fleets.iter().map(move |&fleet| (fleet, country)))
            .collect()
    }

    /// The starbase whose station is one of `ships`, the lowest id of several.
    pub fn starbase_of(&self, ships: &[u32]) -> Option<u32> {
        let named = (self.stations.iter()).filter(|(_, station)| ships.contains(&station.ship));
        named.map(|(&starbase, _)| starbase).min()
    }

    /// Work out who runs each starbase again, once the fleets or the stations changed.
    pub fn derive_starbases(&mut self) {
        let fleet_owner = self.fleet_owners();
        self.starbases = self
            .stations
            .iter()
            .filter_map(|(&starbase, station)| Some((starbase, *fleet_owner.get(&station.fleet?)?)))
            .collect();
    }

    /// The owner of a system whose first starbase is `starbase` and whose sector is `sector`.
    /// The null id there says that no one owns it, even in a sector it has yet to leave.
    pub fn system(&self, starbase: Option<u32>, sector: Option<u32>) -> Option<u32> {
        if starbase == Some(NULL_ID) {
            return None;
        }
        starbase
            .and_then(|id| self.starbases.get(&id))
            .or_else(|| self.sectors.get(&sector?))
            .copied()
    }
}
