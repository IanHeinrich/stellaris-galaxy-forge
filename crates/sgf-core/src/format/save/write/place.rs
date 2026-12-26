//! Where the game writes a key an entity lacks, as one table per entity kind, and the one
//! helper that writes it there.

use crate::Span;
use crate::cst::Node;
use crate::keys;
use crate::ops::{Edit, OpError};

/// Where the game writes `key` in a block that lacks it: after the first of `after` the
/// block holds, else before the first of `before` it holds, each list in order of
/// preference, else after its last statement when `last`.
pub(crate) struct Place {
    pub key: &'static str,
    pub after: &'static [&'static str],
    pub before: &'static [&'static str],
    pub last: bool,
}

/// The keys of a `galactic_object` entity.
pub(crate) mod system {
    use super::{Place, keys};

    pub(crate) const COLONIES: Place = Place {
        key: keys::COLONIES,
        after: &[keys::INDEX],
        before: &[keys::STORM],
        last: false,
    };
    pub(crate) const FLEET_PRESENCE: Place = Place {
        key: keys::FLEET_PRESENCE,
        after: &[keys::INIT_PARENT, keys::INITIALIZER],
        before: &[keys::INNER_RADIUS],
        last: false,
    };
    /// The ships in the system with an aura.
    pub(crate) const AURA_PRESENCE: Place = Place {
        key: keys::AURA_PRESENCE,
        after: &[keys::FLEET_PRESENCE, keys::INIT_PARENT, keys::INITIALIZER],
        before: &[keys::FTL_INHIBITOR_PRESENCE, keys::INNER_RADIUS],
        last: false,
    };
    /// The ships in the system that stop fleets passing through it.
    pub(crate) const FTL_INHIBITOR_PRESENCE: Place = Place {
        key: keys::FTL_INHIBITOR_PRESENCE,
        after: &[
            keys::AURA_PRESENCE,
            keys::FLEET_PRESENCE,
            keys::INIT_PARENT,
            keys::INITIALIZER,
        ],
        before: &[keys::INNER_RADIUS],
        last: false,
    };
    /// The colonies aboard the ships in the system.
    pub(crate) const SHIP_COLONIES: Place = Place {
        key: keys::SHIP_COLONIES,
        after: &[keys::COLONIES, keys::INDEX],
        before: &[keys::STORM],
        last: false,
    };
    pub(crate) const PREVIOUS_OWNER: Place = Place {
        key: keys::PREVIOUS_OWNER,
        after: &[],
        before: &[keys::STARBASES],
        last: true,
    };
    pub(crate) const NATURAL_WORMHOLES: Place = Place {
        key: keys::NATURAL_WORMHOLES,
        after: &[keys::HYPERLANE, keys::STAR_CLASS],
        before: &[],
        last: false,
    };
    pub(crate) const MEGASTRUCTURES: Place = Place {
        key: keys::MEGASTRUCTURES,
        after: &[],
        before: &[keys::CLAIMS, keys::STAR_CLASS],
        last: false,
    };
    /// After the last `planet` line, which [`super::insert_key`] cannot find, so this is the
    /// place for a system that lists no body.
    pub(crate) const ORBITAL_LINE: Place = Place {
        key: keys::ORBITAL_LINE,
        after: &[],
        before: &[
            keys::AMBIENT_OBJECT,
            keys::MEGASTRUCTURES,
            keys::CLAIMS,
            keys::STAR_CLASS,
        ],
        last: false,
    };
    /// After the last `planet` line when the system lists no orbit line: see
    /// [`append_past_planets`](crate::format::save::write::id_list::append_past_planets).
    pub(crate) const AMBIENT_OBJECT: Place = Place {
        key: keys::AMBIENT_OBJECT,
        after: &[keys::ORBITAL_LINE],
        before: &[keys::MEGASTRUCTURES, keys::CLAIMS, keys::STAR_CLASS],
        last: false,
    };
    pub(crate) const BYPASSES: Place = Place {
        key: keys::BYPASSES,
        after: &[
            keys::ASTRAL_RIFTS,
            keys::NATURAL_WORMHOLES,
            keys::HYPERLANE,
            keys::STAR_CLASS,
        ],
        before: &[keys::ARM, keys::FLAGS, keys::INITIALIZER],
        last: false,
    };
    pub(crate) const ARM: Place = Place {
        key: keys::ARM,
        after: &[
            keys::DISCOVERY,
            keys::ASTEROID_BELTS,
            keys::BYPASSES,
            keys::ASTRAL_RIFTS,
            keys::NATURAL_WORMHOLES,
            keys::HYPERLANE,
            keys::STAR_CLASS,
        ],
        before: &[keys::FLAGS, keys::INITIALIZER],
        last: false,
    };
    pub(crate) const FLAGS: Place = Place {
        key: keys::FLAGS,
        after: &[
            keys::ARM,
            keys::DISCOVERY,
            keys::ASTEROID_BELTS,
            keys::BYPASSES,
        ],
        before: &[keys::INITIALIZER],
        last: false,
    };
    /// After `flags`, as Gigastructural Engineering's ring world leaves `ring_segments`.
    pub(crate) const VARIABLES: Place = Place {
        key: keys::VARIABLES,
        after: &[
            keys::FLAGS,
            keys::ARM,
            keys::DISCOVERY,
            keys::ASTEROID_BELTS,
            keys::BYPASSES,
        ],
        before: &[keys::INITIALIZER],
        last: false,
    };
    /// The game writes hyperlane, then asteroid_belts, then discovery, arm, flags and
    /// initializer.
    pub(crate) const ASTEROID_BELTS: Place = Place {
        key: keys::ASTEROID_BELTS,
        after: &[],
        before: &[keys::DISCOVERY, keys::ARM, keys::FLAGS, keys::INITIALIZER],
        last: false,
    };
    pub(crate) const TIMED_MODIFIER: Place = Place {
        key: keys::TIMED_MODIFIER,
        after: &[keys::INDEX],
        before: &[],
        last: true,
    };
    /// Inside the system's `coordinate`.
    pub(crate) const VISUAL_HEIGHT: Place = Place {
        key: keys::VISUAL_HEIGHT,
        after: &[],
        before: &[],
        last: true,
    };
}

/// The keys of a `planets.planet` entity.
pub(crate) mod planet {
    use super::{Place, keys};

    pub(crate) const BINARY_FLAGS: Place = Place {
        key: keys::BINARY_FLAGS,
        after: &[],
        before: &[keys::ENTITY_PLANET_CLASS, keys::COORDINATE],
        last: false,
    };
    pub(crate) const MOON_OF: Place = Place {
        key: keys::MOON_OF,
        after: &[],
        before: &[keys::MOONS, keys::PLANET_ORBITALS],
        last: false,
    };
    pub(crate) const MOONS: Place = Place {
        key: keys::MOONS,
        after: &[],
        before: &[keys::PLANET_ORBITALS],
        last: false,
    };
    pub(crate) const CONTROLLER: Place = Place {
        key: keys::CONTROLLER,
        after: &[keys::OWNER, keys::LAST_BOMBARDMENT],
        before: &[keys::MOON_OF, keys::MOONS, keys::PLANET_ORBITALS],
        last: false,
    };
    /// The fleet of the starbase orbiting the planet.
    pub(crate) const ORBITAL_DEFENCE: Place = Place {
        key: keys::ORBITAL_DEFENCE,
        after: &[keys::SHIPCLASS_ORBITAL_STATION, keys::PLANET_ORBITALS],
        before: &[keys::BOMBARDMENT_DAMAGE],
        last: false,
    };
    pub(crate) const ANOMALY: Place = Place {
        key: keys::ANOMALY,
        after: &[keys::PLANET_ORBITALS],
        before: &[keys::BOMBARDMENT_DAMAGE],
        last: true,
    };
    /// After `planet_orbitals` and the `orbital_defence` a star's starbase writes, which
    /// every planet follows with `bombardment_damage`.
    pub(crate) const MEGASTRUCTURE: Place = Place {
        key: keys::MEGASTRUCTURE,
        after: &[],
        before: &[keys::BOMBARDMENT_DAMAGE],
        last: true,
    };
    pub(crate) const MEGASTRUCTURES: Place = Place {
        key: keys::MEGASTRUCTURES,
        ..MEGASTRUCTURE
    };
    pub(crate) const FLAGS: Place = Place {
        key: keys::FLAGS,
        after: &[keys::TIMED_MODIFIER, keys::BOMBARDMENT_DAMAGE],
        before: &[keys::PLANET_MODIFIER, keys::ENTITY],
        last: true,
    };
    pub(crate) const PLANET_MODIFIER: Place = Place {
        key: keys::PLANET_MODIFIER,
        after: &[],
        before: &[keys::ENTITY],
        last: true,
    };
    pub(crate) const PICTURE: Place = Place {
        key: keys::PICTURE,
        after: &[keys::PLANET_SIZE],
        before: &[keys::CARRIER_BINARY_FLAGS, keys::NAME],
        last: false,
    };
    pub(crate) const ENTITY_NAME: Place = Place {
        key: keys::ENTITY_NAME,
        after: &[keys::ENTITY],
        before: &[],
        last: false,
    };
    pub(crate) const TIMED_MODIFIER: Place = Place {
        key: keys::TIMED_MODIFIER,
        after: &[keys::BOMBARDMENT_DAMAGE],
        before: &[],
        last: true,
    };
    pub(crate) const SURVEYED_BY: Place = Place {
        key: keys::SURVEYED_BY,
        after: &[
            keys::ENTITY_NAME,
            keys::TERRAFORM_PROCESS,
            keys::ORBITAL_DEVASTATION,
            keys::ENTITY,
        ],
        before: &[keys::DEPOSITS],
        last: true,
    };
    /// Where 3.10 to 3.14 write `surveyed_by`.
    pub(crate) const SURVEYED_BY_3_X: Place = Place {
        key: keys::SURVEYED_BY,
        after: &[],
        before: SURVEYED_BEFORE_3_X,
        last: true,
    };
    pub(crate) const SURVEYED: Place = Place {
        key: keys::SURVEYED,
        after: &[keys::SURVEYED_BY],
        before: SURVEYED_BEFORE_3_X,
        last: true,
    };
    /// What 3.10 to 3.14 write after `surveyed_by`, in order; every planet has the last.
    const SURVEYED_BEFORE_3_X: &[&str] = &[
        keys::SURVEYED,
        keys::PREVENT_ANOMALY,
        keys::TRIGGER_MEGASTRUCTURE_ICON,
        keys::DEPOSITS,
        keys::GROWTH,
        keys::FAVORITE_JOBS,
    ];
    pub(crate) const DEPOSITS: Place = Place {
        key: keys::DEPOSITS,
        after: &[],
        before: &[],
        last: true,
    };
}

/// The keys of a `country` entity.
pub(crate) mod country {
    use super::{Place, keys};

    /// Inside the country's `events`.
    pub(crate) const ANOMALIES: Place = Place {
        key: keys::ANOMALIES,
        after: &[],
        before: &[keys::SITUATIONS],
        last: true,
    };
    /// Inside the country's `events`, after its special projects and before the chains it
    /// has completed, when it has no `event_chain` to follow.
    pub(crate) const EVENT_CHAIN: Place = Place {
        key: keys::EVENT_CHAIN,
        after: &[keys::NEXT_SPECIAL_PROJECT_ID],
        before: &[
            keys::COMPLETED_EVENT_CHAIN,
            keys::ANOMALIES,
            keys::SITUATIONS,
        ],
        last: true,
    };
    /// Inside the `standard_event_module` of the country's `modules`, for one that holds nothing
    /// else.
    pub(crate) const DELAYED_EVENT: Place = Place {
        key: keys::DELAYED_EVENT,
        after: &[],
        before: &[],
        last: true,
    };
    /// After its `timed_modifier`, else its planet automation settings, and before the
    /// variables, counters and lists the game writes next.
    pub(crate) const FLAGS: Place = Place {
        key: keys::FLAGS,
        after: &[
            keys::TIMED_MODIFIER,
            keys::DEFAULT_PLANET_AUTOMATION_SETTINGS,
        ],
        before: &[
            keys::VARIABLES,
            keys::NEXT_TRANSPORT_FLEET_NUMBER,
            keys::TRADE_CONVERSIONS,
            keys::SENSOR_RANGE_FLEETS,
        ],
        last: false,
    };
    /// After the country's `flags`, before the counters and lists the game writes next.
    pub(crate) const VARIABLES: Place = Place {
        key: keys::VARIABLES,
        after: &[keys::FLAGS, keys::TIMED_MODIFIER],
        before: &[
            keys::NEXT_TRANSPORT_FLEET_NUMBER,
            keys::TRADE_CONVERSIONS,
            keys::SENSOR_RANGE_FLEETS,
        ],
        last: false,
    };
    pub(crate) const PREFTL_AGE: Place = Place {
        key: keys::PREFTL_AGE,
        after: &[keys::CUSTOMIZATION],
        before: &[keys::LAST_CHANGED_COUNTRY_TYPE, keys::USABLE_BYPASSES],
        last: true,
    };
    /// After its `government_date` and before its `homeworld_name`, which only an empire has.
    pub(crate) const SURVEYED_DEPOSIT_HOLDERS: Place = Place {
        key: keys::SURVEYED_DEPOSIT_HOLDERS,
        after: &[],
        before: &[
            keys::HOMEWORLD_NAME,
            keys::VISITED_OBJECTS,
            keys::INTEL_LEVEL,
        ],
        last: true,
    };
    pub(crate) const VISITED_OBJECTS: Place = Place {
        key: keys::VISITED_OBJECTS,
        after: &[],
        before: &[keys::INTEL_LEVEL],
        last: true,
    };
    pub(crate) const OWNED_MEGASTRUCTURES: Place = Place {
        key: keys::OWNED_MEGASTRUCTURES,
        after: &[keys::OWNED_LEADERS],
        before: &[keys::SHIP_DESIGN_COLLECTION, keys::TRADITION_CATEGORIES],
        last: false,
    };
    pub(crate) const SENSOR_RANGE_FLEETS: Place = Place {
        key: keys::SENSOR_RANGE_FLEETS,
        after: &[keys::TRADE_CONVERSIONS],
        before: &[],
        last: true,
    };
    pub(crate) const CAPITAL: Place = Place {
        key: keys::CAPITAL,
        after: &[],
        before: &[keys::FOUNDER_SPECIES_REF],
        last: true,
    };
    pub(crate) const OWNED_ARMIES: Place = Place {
        key: keys::OWNED_ARMIES,
        after: &[],
        before: &[
            keys::OWNED_PLANETS,
            keys::RESTRICTED_SYSTEMS,
            keys::CONTROLLED_COLONIES,
            keys::CONTROLLED_PLANETS,
            keys::SHIP_DESIGN_COLLECTION,
        ],
        last: true,
    };
    pub(crate) const OWNED_PLANETS: Place = Place {
        key: keys::OWNED_PLANETS,
        after: &[],
        before: &[
            keys::RESTRICTED_SYSTEMS,
            keys::CONTROLLED_COLONIES,
            keys::CONTROLLED_PLANETS,
            keys::SHIP_DESIGN_COLLECTION,
        ],
        last: true,
    };
    pub(crate) const CONTROLLED_COLONIES: Place = Place {
        key: keys::CONTROLLED_COLONIES,
        after: &[],
        before: &[keys::CONTROLLED_PLANETS, keys::SHIP_DESIGN_COLLECTION],
        last: true,
    };
    pub(crate) const CONTROLLED_PLANETS: Place = Place {
        key: keys::CONTROLLED_PLANETS,
        after: &[],
        before: &[keys::SHIP_DESIGN_COLLECTION],
        last: true,
    };
    /// Inside the country's `fleets_manager`, which holds nothing else.
    pub(crate) const OWNED_FLEETS: Place = Place {
        key: keys::OWNED_FLEETS,
        after: &[],
        before: &[],
        last: true,
    };
}

/// The keys of a `leaders` row.
pub(crate) mod leader {
    use super::{Place, keys};

    /// How many picks wait behind the offer, straight before it.
    pub(crate) const AVAILABLE_TRAIT_SELECTIONS: Place = Place {
        key: keys::AVAILABLE_TRAIT_SELECTIONS,
        after: &[],
        before: &[keys::AVAILABLE_TRAIT, keys::TRAITS, keys::LEVEL],
        last: false,
    };
    /// The traits offered, straight before the ones the leader has.
    pub(crate) const AVAILABLE_TRAIT: Place = Place {
        key: keys::AVAILABLE_TRAIT,
        after: &[],
        before: &[keys::TRAITS, keys::LEVEL],
        last: false,
    };
    /// The game writes every trait straight before the leader's `level`.
    pub(crate) const TRAITS: Place = Place {
        key: keys::TRAITS,
        after: &[],
        before: &[keys::LEVEL],
        last: false,
    };
}

/// The keys of a `species_db` row.
pub(crate) mod species {
    use super::{Place, keys};

    pub(crate) const TRAITS: Place = Place {
        key: keys::TRAITS,
        after: &[keys::PORTRAIT, keys::CLASS],
        before: &[keys::HOME_PLANET, keys::GENDER],
        last: true,
    };
    /// One of the lines in its `traits`.
    pub(crate) const TRAIT: Place = Place {
        key: keys::TRAIT,
        after: &[],
        before: &[],
        last: true,
    };
}

/// The keys of a `bypasses` row.
pub(crate) mod bypass {
    use super::{Place, keys};

    pub(crate) const CONNECTIONS: Place = Place {
        key: keys::CONNECTIONS,
        after: &[keys::LINKED_TO, keys::ACTIVE],
        before: &[keys::OWNER],
        last: false,
    };
    pub(crate) const ACTIVE_CONNECTIONS: Place = Place {
        key: keys::ACTIVE_CONNECTIONS,
        after: &[keys::CONNECTIONS],
        before: &[keys::OWNER],
        last: false,
    };
}

/// The keys of a `fleet` entity's `properties`, which 4.4 writes in `settings`.
pub(crate) mod fleet {
    use super::{Place, keys};

    pub(crate) const VALID_FOR_COMBAT: Place = Place {
        key: keys::VALID_FOR_COMBAT,
        after: &[keys::MOBILE],
        before: &[],
        last: true,
    };
}

/// Write `place.key` where `place` puts it in the block at `path` below the entity (the
/// entity itself for none), as the statement `text` returns for the indentation of the
/// line it lands beside, without that indentation or a closing newline.
pub(crate) fn insert_key(
    edit: &mut Edit,
    path: &[&str],
    place: &Place,
    text: impl FnOnce(&[u8]) -> String,
) -> Result<(), OpError> {
    let (after, before, last, value) = {
        let mut block = edit.entity()?;
        for (i, key) in path.iter().enumerate() {
            block = block
                .find(key, &edit.buf)
                .ok_or_else(|| edit.parse_error(0, format!("missing {}", path[..=i].join("."))))?;
        }
        let first_of = |keys: &[&str]| {
            keys.iter()
                .find_map(|key| block.find(key, &edit.buf).map(Node::span))
        };
        let (after, before) = (first_of(place.after), first_of(place.before));
        let last = block.children().last().map(Node::span);
        (after, before, last, block.value_span())
    };
    match (after, before, last) {
        (Some(after), _, _) => insert_after(edit, after, text),
        (None, Some(before), _) => {
            let text = text(&edit.indent(before.start));
            edit.bytes().insert_before(before, &text);
        }
        (None, None, Some(last)) if place.last => insert_after(edit, last, text),
        // An empty block written on one line, `events={ }`, opens onto lines of its own.
        (None, None, None) if place.last && !edit.starts_line(value.end - 1) => {
            let indent = edit.indent(value.start);
            let eol = edit.eol(value.start);
            let mut inner = indent.clone();
            inner.push(b'\t');
            let block = [
                eol,
                &indent,
                b"{",
                eol,
                &inner,
                text(&inner).as_bytes(),
                eol,
                &indent,
                b"}",
            ]
            .concat();
            edit.replace_span(value, block);
        }
        (None, None, None) if place.last => {
            let close = value.end - 1;
            let mut indent = edit.indent(close);
            indent.push(b'\t');
            let line = [&indent[..], text(&indent).as_bytes(), b"\n"].concat();
            edit.insert(edit.line_start(close), line);
        }
        _ => {
            let reason = match place.before {
                [] => format!("nowhere to write {}", place.key),
                before => format!(
                    "nowhere to write {}: missing {}",
                    place.key,
                    before.join(" or ")
                ),
            };
            return Err(edit.parse_error(0, reason));
        }
    }
    Ok(())
}

fn insert_after(edit: &mut Edit, after: Span, text: impl FnOnce(&[u8]) -> String) {
    let text = text(&edit.indent(after.start));
    edit.bytes().insert_after(after.end, &text);
}
