//! The lists of ids and texts the entities of a save hold: where the game writes each, and what one becomes
//! when its last id goes.

use crate::format::save::write::id_list::List;
use crate::format::save::write::place::{self, Place};
use crate::keys;

/// The lists of a `galactic_object` entity.
pub(crate) mod system {
    use super::{List, Place, keys};

    pub(crate) const COLONIES: List = List::goes(Place {
        key: keys::COLONIES,
        after: &[keys::INDEX],
        before: &[keys::STORM],
    });
    pub(crate) const FLEET_PRESENCE: List = List::goes(Place {
        key: keys::FLEET_PRESENCE,
        after: &[keys::INIT_PARENT, keys::INITIALIZER],
        before: &[keys::INNER_RADIUS],
    });
    /// The ships in the system with an aura.
    pub(crate) const AURA_PRESENCE: List = List::goes(Place {
        key: keys::AURA_PRESENCE,
        after: &[keys::FLEET_PRESENCE, keys::INIT_PARENT, keys::INITIALIZER],
        before: &[keys::FTL_INHIBITOR_PRESENCE, keys::INNER_RADIUS],
    });
    /// The ships in the system that stop fleets passing through it.
    pub(crate) const FTL_INHIBITOR_PRESENCE: List = List::goes(Place {
        key: keys::FTL_INHIBITOR_PRESENCE,
        after: &[
            keys::AURA_PRESENCE,
            keys::FLEET_PRESENCE,
            keys::INIT_PARENT,
            keys::INITIALIZER,
        ],
        before: &[keys::INNER_RADIUS],
    });
    /// The colonies aboard the ships in the system.
    pub(crate) const SHIP_COLONIES: List = List::goes(Place {
        key: keys::SHIP_COLONIES,
        after: &[keys::COLONIES, keys::INDEX],
        before: &[keys::STORM],
    });
    pub(crate) const NATURAL_WORMHOLES: List = List::goes(Place {
        key: keys::NATURAL_WORMHOLES,
        after: &[keys::HYPERLANE, keys::STAR_CLASS],
        before: &[],
    });
    pub(crate) const MEGASTRUCTURES: List = List::goes(Place {
        key: keys::MEGASTRUCTURES,
        after: &[],
        before: &[keys::CLAIMS, keys::STAR_CLASS],
    });
    pub(crate) const ORBITAL_LINE: List = List::goes(Place {
        key: keys::ORBITAL_LINE,
        after: &[keys::PLANET],
        before: &[
            keys::AMBIENT_OBJECT,
            keys::MEGASTRUCTURES,
            keys::CLAIMS,
            keys::STAR_CLASS,
        ],
    });
    pub(crate) const AMBIENT_OBJECT: List = List::goes(Place {
        key: keys::AMBIENT_OBJECT,
        after: &[keys::ORBITAL_LINE, keys::PLANET],
        before: &[keys::MEGASTRUCTURES, keys::CLAIMS, keys::STAR_CLASS],
    });
    pub(crate) const BYPASSES: List = List::goes(Place {
        key: keys::BYPASSES,
        after: &[
            keys::ASTRAL_RIFTS,
            keys::NATURAL_WORMHOLES,
            keys::HYPERLANE,
            keys::STAR_CLASS,
        ],
        before: &[keys::ARM, keys::FLAGS, keys::INITIALIZER],
    });
    /// The first owns the system, which holds the null id when none does.
    pub(crate) const STARBASES: List = List::nulled(Place::last(keys::STARBASES));
}

/// The lists of a `planets.planet` entity.
pub(crate) mod planet {
    use super::{List, Place, keys, place};

    pub(crate) const MOONS: List = List::goes(Place {
        key: keys::MOONS,
        after: &[],
        before: &[keys::PLANET_ORBITALS],
    });
    pub(crate) const MEGASTRUCTURES: List = List::goes(Place {
        key: keys::MEGASTRUCTURES,
        ..place::planet::MEGASTRUCTURE
    });
    pub(crate) const DEPOSITS: List = List::goes(Place::last(keys::DEPOSITS));
}

/// The lists of a colony.
pub(crate) mod colony {
    use super::{List, Place, keys};

    pub(crate) const DISTRICTS: List = List::stays(Place::last(keys::DISTRICTS));
    pub(crate) const BUILDINGS_CACHE: List = List::stays(Place::last(keys::BUILDINGS_CACHE));
}

/// The lists of a `country` entity.
pub(crate) mod country {
    use super::{List, Place, keys};

    pub(crate) const ANOMALIES: List = List::goes(Place {
        key: keys::ANOMALIES,
        after: &[],
        before: &[keys::SITUATIONS],
    })
    .inside(&[keys::EVENTS]);
    pub(crate) const VISITED_OBJECTS: List = List::goes(Place {
        key: keys::VISITED_OBJECTS,
        after: &[],
        before: &[keys::INTEL_LEVEL],
    });
    pub(crate) const OWNED_MEGASTRUCTURES: List = List::goes(Place {
        key: keys::OWNED_MEGASTRUCTURES,
        after: &[keys::OWNED_LEADERS],
        before: &[keys::SHIP_DESIGN_COLLECTION, keys::TRADITION_CATEGORIES],
    });
    pub(crate) const SENSOR_RANGE_FLEETS: List = List::stays(Place {
        key: keys::SENSOR_RANGE_FLEETS,
        after: &[keys::TRADE_CONVERSIONS],
        before: &[],
    });
    /// The sectors it has.
    pub(crate) const SECTORS: List = List::goes(Place::last(keys::OWNED)).inside(&[keys::SECTORS]);
    pub(crate) const OWNED_ARMIES: List = List::stays(Place {
        key: keys::OWNED_ARMIES,
        after: &[],
        before: &[
            keys::OWNED_PLANETS,
            keys::RESTRICTED_SYSTEMS,
            keys::CONTROLLED_COLONIES,
            keys::CONTROLLED_PLANETS,
            keys::SHIP_DESIGN_COLLECTION,
        ],
    });
    pub(crate) const OWNED_PLANETS: List = List::stays(Place {
        key: keys::OWNED_PLANETS,
        after: &[],
        before: &[
            keys::RESTRICTED_SYSTEMS,
            keys::CONTROLLED_COLONIES,
            keys::CONTROLLED_PLANETS,
            keys::SHIP_DESIGN_COLLECTION,
        ],
    });
    pub(crate) const CONTROLLED_COLONIES: List = List::stays(Place {
        key: keys::CONTROLLED_COLONIES,
        after: &[],
        before: &[keys::CONTROLLED_PLANETS, keys::SHIP_DESIGN_COLLECTION],
    });
    pub(crate) const CONTROLLED_PLANETS: List = List::stays(Place {
        key: keys::CONTROLLED_PLANETS,
        after: &[],
        before: &[keys::SHIP_DESIGN_COLLECTION],
    });
    /// Between the government's `authority` and its `origin`.
    pub(crate) const CIVICS: List = List::goes(Place {
        key: keys::CIVICS,
        after: &[keys::AUTHORITY, keys::TYPE],
        before: &[keys::ORIGIN],
    })
    .inside(&[keys::GOVERNMENT]);
    pub(crate) const PICKED_COUNCIL_TYPES: List =
        List::goes(Place::last(keys::PICKED_COUNCIL_TYPES)).inside(&[keys::GOVERNMENT]);
    /// After what it has seen and before what it can use.
    pub(crate) const RELICS: List = List::goes(Place {
        key: keys::RELICS,
        after: &[keys::SEEN_BYPASSES],
        before: &[keys::USABLE_BYPASSES],
    });
    /// The countries it is the overlord of.
    pub(crate) const SUBJECTS: List = List::goes(Place {
        key: keys::SUBJECTS,
        after: &[],
        before: &[keys::STARTING_SYSTEM, keys::OWNED_LEADERS],
    });
    /// The wars it is in.
    pub(crate) const WARS: List =
        List::goes(Place::last(keys::WARS)).inside(&[keys::RELATIONS_MANAGER]);
    /// The wars it and the other country of one `relation` are on two sides of.
    pub(crate) const RELATION_WARS: List = List::goes(Place::last(keys::WARS));
    /// Those beside it in its wars.
    pub(crate) const WAR_ALLIES: List = List::goes(Place::last(keys::WAR_ALLIES));
    pub(crate) const OWNED_LEADERS: List = List::stays(Place::last(keys::OWNED_LEADERS));
    pub(crate) const PSIONIC_AURAS: List = List::stays(Place::last(keys::PSIONIC_AURAS));
    pub(crate) const FLEET_TEMPLATE: List =
        List::goes(Place::last(keys::FLEET_TEMPLATE)).inside(&[keys::FLEET_TEMPLATE_MANAGER]);
    pub(crate) const COUNCIL_POSITIONS: List =
        List::goes(Place::last(keys::COUNCIL_POSITIONS)).inside(&[keys::GOVERNMENT]);
    /// The leaders for hire.
    pub(crate) const POOL: List = List::goes(Place::last(keys::LEADERS))
        .inside(&[keys::MODULES, keys::STANDARD_LEADER_MODULE]);
    /// In each `relation` of the country's `relations_manager`.
    pub(crate) const FOREIGN_ENVOYS: List = List::goes(Place::last(keys::FOREIGN_ENVOYS));
}

/// The lists of a `bypasses` row.
pub(crate) mod bypass {
    use super::{List, Place, keys};

    pub(crate) const CONNECTIONS: List = List::goes(Place {
        key: keys::CONNECTIONS,
        after: &[keys::LINKED_TO, keys::ACTIVE],
        before: &[keys::OWNER],
    });
    pub(crate) const ACTIVE_CONNECTIONS: List = List::goes(Place {
        key: keys::ACTIVE_CONNECTIONS,
        after: &[keys::CONNECTIONS],
        before: &[keys::OWNER],
    });
}

/// The lists of the rows and blocks that hold one or two.
pub(crate) mod other {
    use super::{List, Place, keys};

    /// A construction queue's.
    pub(crate) const QUEUE_ITEMS: List = List::goes(Place::last(keys::ITEMS));
    /// The fleets on their way to merge into a fleet.
    pub(crate) const INCOMING_MERGES: List = List::goes(Place::last(keys::INCOMING_MERGES));
    /// A sector's.
    pub(crate) const SECTOR_SYSTEMS: List = List::stays(Place::last(keys::SYSTEMS));
    /// A waystation network's.
    pub(crate) const WAYSTATIONS: List = List::stays(Place::last(keys::WAYSTATIONS));
    /// A federation's members.
    pub(crate) const MEMBERS: List = List::stays(Place::last(keys::MEMBERS));
    /// The empires beside a federation that are not in it.
    pub(crate) const ASSOCIATES: List = List::goes(Place {
        key: keys::ASSOCIATES,
        after: &[keys::MEMBERS],
        before: &[],
    });
    /// A federation's envoys.
    pub(crate) const ENVOY: List =
        List::goes(Place::last(keys::ENVOY)).inside(&[keys::FEDERATION_PROGRESSION]);
    /// The galactic community's.
    pub(crate) const EMISSARIES: List = List::goes(Place::last(keys::EMISSARIES));
    /// An ideology's.
    pub(crate) const ADVOCATES: List = List::goes(Place::last(keys::ADVOCATES));
    /// The systems a storm covers.
    pub(crate) const STORM_OBJECTS: List =
        List::stays(Place::last(keys::OBJECTS)).inside(&[keys::CLUSTER]);
    /// The systems a storm passes.
    pub(crate) const STORM_PATH: List = List::stays(Place::last(keys::PATH));
    /// In each block of the top-level `clusters`.
    pub(crate) const CLUSTER_OBJECTS: List = List::goes(Place::last(keys::OBJECTS));
}
