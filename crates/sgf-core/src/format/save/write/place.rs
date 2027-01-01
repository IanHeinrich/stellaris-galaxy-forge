//! Where the game writes a key an entity lacks, as one table per entity kind, and the one
//! helper that writes it there.

use crate::cst::Node;
use crate::keys;
use crate::ops::{Edit, OpError};

/// Where the game writes `key` in a block that lacks it: after the first of `after` the block
/// holds, else before the first of `before` it holds, each list in order of preference, else last
/// in the block, where the game reads it and from where it writes it back in its own place.
pub(crate) struct Place {
    pub key: &'static str,
    pub after: &'static [&'static str],
    pub before: &'static [&'static str],
}

impl Place {
    /// `key` last in its block.
    pub(crate) const fn last(key: &'static str) -> Self {
        Self {
            key,
            after: &[],
            before: &[],
        }
    }
}

/// The keys of a `galactic_object` entity.
pub(crate) mod system {
    use super::{Place, keys};

    pub(crate) const PREVIOUS_OWNER: Place = Place {
        key: keys::PREVIOUS_OWNER,
        after: &[],
        before: &[keys::STARBASES],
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
    };
    /// The game writes hyperlane, then asteroid_belts, then discovery, arm, flags and
    /// initializer.
    pub(crate) const ASTEROID_BELTS: Place = Place {
        key: keys::ASTEROID_BELTS,
        after: &[],
        before: &[keys::DISCOVERY, keys::ARM, keys::FLAGS, keys::INITIALIZER],
    };
    pub(crate) const TIMED_MODIFIER: Place = Place {
        key: keys::TIMED_MODIFIER,
        after: &[keys::INDEX],
        before: &[],
    };
    /// Inside the system's `coordinate`.
    pub(crate) const VISUAL_HEIGHT: Place = Place::last(keys::VISUAL_HEIGHT);
}

/// The keys of a `planets.planet` entity.
pub(crate) mod planet {
    use super::{Place, keys};

    pub(crate) const BINARY_FLAGS: Place = Place {
        key: keys::BINARY_FLAGS,
        after: &[],
        before: &[keys::ENTITY_PLANET_CLASS, keys::COORDINATE],
    };
    pub(crate) const MOON_OF: Place = Place {
        key: keys::MOON_OF,
        after: &[],
        before: &[keys::MOONS, keys::PLANET_ORBITALS],
    };
    pub(crate) const CONTROLLER: Place = Place {
        key: keys::CONTROLLER,
        after: &[keys::OWNER, keys::LAST_BOMBARDMENT],
        before: &[keys::MOON_OF, keys::MOONS, keys::PLANET_ORBITALS],
    };
    /// The fleet of the starbase orbiting the planet.
    pub(crate) const ORBITAL_DEFENCE: Place = Place {
        key: keys::ORBITAL_DEFENCE,
        after: &[keys::SHIPCLASS_ORBITAL_STATION, keys::PLANET_ORBITALS],
        before: &[keys::BOMBARDMENT_DAMAGE],
    };
    pub(crate) const ANOMALY: Place = Place {
        key: keys::ANOMALY,
        after: &[keys::PLANET_ORBITALS],
        before: &[keys::BOMBARDMENT_DAMAGE],
    };
    /// After `planet_orbitals` and the `orbital_defence` a star's starbase writes, which
    /// every planet follows with `bombardment_damage`.
    pub(crate) const MEGASTRUCTURE: Place = Place {
        key: keys::MEGASTRUCTURE,
        after: &[],
        before: &[keys::BOMBARDMENT_DAMAGE],
    };
    pub(crate) const FLAGS: Place = Place {
        key: keys::FLAGS,
        after: &[keys::TIMED_MODIFIER, keys::BOMBARDMENT_DAMAGE],
        before: &[keys::PLANET_MODIFIER, keys::ENTITY],
    };
    pub(crate) const PLANET_MODIFIER: Place = Place {
        key: keys::PLANET_MODIFIER,
        after: &[],
        before: &[keys::ENTITY],
    };
    pub(crate) const PICTURE: Place = Place {
        key: keys::PICTURE,
        after: &[keys::PLANET_SIZE],
        before: &[keys::CARRIER_BINARY_FLAGS, keys::NAME],
    };
    pub(crate) const ENTITY_NAME: Place = Place {
        key: keys::ENTITY_NAME,
        after: &[keys::ENTITY],
        before: &[],
    };
    pub(crate) const TIMED_MODIFIER: Place = Place {
        key: keys::TIMED_MODIFIER,
        after: &[keys::BOMBARDMENT_DAMAGE],
        before: &[],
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
    };
    /// Where 3.10 to 3.14 write `surveyed_by`.
    pub(crate) const SURVEYED_BY_3_X: Place = Place {
        key: keys::SURVEYED_BY,
        after: &[],
        before: SURVEYED_BEFORE_3_X,
    };
    pub(crate) const SURVEYED: Place = Place {
        key: keys::SURVEYED,
        after: &[keys::SURVEYED_BY],
        before: SURVEYED_BEFORE_3_X,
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
}

/// The keys of a `country` entity.
pub(crate) mod country {
    use super::{Place, keys};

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
    };
    /// Inside the `standard_event_module` of the country's `modules`, for one that holds nothing
    /// else.
    pub(crate) const DELAYED_EVENT: Place = Place::last(keys::DELAYED_EVENT);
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
    };
    pub(crate) const PREFTL_AGE: Place = Place {
        key: keys::PREFTL_AGE,
        after: &[keys::CUSTOMIZATION],
        before: &[keys::LAST_CHANGED_COUNTRY_TYPE, keys::USABLE_BYPASSES],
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
    };
    pub(crate) const CAPITAL: Place = Place {
        key: keys::CAPITAL,
        after: &[],
        before: &[keys::FOUNDER_SPECIES_REF],
    };
    /// Inside the country's `fleets_manager`, which holds nothing else.
    pub(crate) const OWNED_FLEETS: Place = Place::last(keys::OWNED_FLEETS);
}

/// The keys of a `leaders` row.
pub(crate) mod leader {
    use super::{Place, keys};

    pub(crate) const LEADER_FLAGS: Place = Place {
        key: keys::LEADER_FLAGS,
        after: &[],
        before: &[keys::DATE_ADDED, keys::DATE],
    };

    /// How many picks wait behind the offer, straight before it.
    pub(crate) const AVAILABLE_TRAIT_SELECTIONS: Place = Place {
        key: keys::AVAILABLE_TRAIT_SELECTIONS,
        after: &[],
        before: &[keys::AVAILABLE_TRAIT, keys::TRAITS, keys::LEVEL],
    };
    /// The traits offered, straight before the ones the leader has.
    pub(crate) const AVAILABLE_TRAIT: Place = Place {
        key: keys::AVAILABLE_TRAIT,
        after: &[],
        before: &[keys::TRAITS, keys::LEVEL],
    };
    /// The game writes every trait straight before the leader's `level`.
    pub(crate) const TRAITS: Place = Place {
        key: keys::TRAITS,
        after: &[],
        before: &[keys::LEVEL],
    };
}

/// The keys of a `species_db` row.
pub(crate) mod species {
    use super::{Place, keys};

    pub(crate) const TRAITS: Place = Place {
        key: keys::TRAITS,
        after: &[keys::PORTRAIT, keys::CLASS],
        before: &[keys::HOME_PLANET, keys::GENDER],
    };
    /// One of the lines in its `traits`.
    pub(crate) const TRAIT: Place = Place::last(keys::TRAIT);
}

/// The keys of a `fleet` entity's `properties`, which 4.4 writes in `settings`.
pub(crate) mod fleet {
    use super::{Place, keys};

    pub(crate) const VALID_FOR_COMBAT: Place = Place {
        key: keys::VALID_FOR_COMBAT,
        after: &[keys::MOBILE],
        before: &[],
    };
}

/// The block at `path` below the entity, or the entity itself for none.
fn block_at<'e>(edit: &'e Edit, path: &[&str]) -> Result<&'e Node, OpError> {
    let mut block = edit.entity()?;
    for (i, key) in path.iter().enumerate() {
        block = block
            .find(key, &edit.buf)
            .ok_or_else(|| edit.parse_error(0, format!("missing {}", path[..=i].join("."))))?;
    }
    Ok(block)
}

/// [`block_at`], or `None` where the entity has no such block.
pub(crate) fn find_at<'e>(edit: &'e Edit, path: &[&str]) -> Result<Option<&'e Node>, OpError> {
    let entity = edit.entity()?;
    Ok(path
        .iter()
        .try_fold(entity, |block, key| block.find(key, &edit.buf)))
}

/// Make `place.key` of the block at `path` (see [`block_at`]) read `value`: rewritten where it is
/// written, put where `place` says where it is not, and taken out for `None`.
pub(crate) fn write_key(
    edit: &mut Edit,
    path: &[&str],
    place: &Place,
    value: Option<&str>,
) -> Result<(), OpError> {
    let written = block_at(edit, path)?.find(place.key, &edit.buf);
    match (written.map(Node::span), value) {
        (Some(_), Some(value)) => edit.set_scalar(&[path, &[place.key]].concat(), value),
        (Some(span), None) => {
            edit.bytes().remove_statement(span);
            Ok(())
        }
        (None, Some(value)) => insert_key(edit, path, place, |_| format!("{}={value}", place.key)),
        (None, None) => Ok(()),
    }
}

/// Write `place.key` where `place` puts it in the block at `path` (see [`block_at`]), as the
/// statement `text` returns for the indentation of the line it lands beside, without that
/// indentation or a closing newline.
pub(crate) fn insert_key(
    edit: &mut Edit,
    path: &[&str],
    place: &Place,
    text: impl FnOnce(&[u8]) -> String,
) -> Result<(), OpError> {
    let block = block_at(edit, path)?;
    // An entry that went reads `7=none`, and nothing is written into it.
    if let Some(value) = block.scalar_span() {
        return Err(edit.parse_error(value.start, format!("nowhere to write {}", place.key)));
    }
    let first_of = |keys: &'static [&'static str]| {
        keys.iter().find_map(|&key| match key {
            // A system names each of its bodies on a line of its own, and nothing goes between them.
            keys::PLANET => block.find_all(key, &edit.buf).last(),
            _ => block.find(key, &edit.buf),
        })
    };
    let (after, before) = (first_of(place.after), first_of(place.before));
    let last = block.children().last();
    let value = block.value_span();
    match (after, before, last) {
        (Some(after), _, _) | (None, None, Some(after)) => {
            let after = after.span();
            let text = text(&edit.indent(after.start));
            edit.bytes().insert_after(after.end, &text);
        }
        (None, Some(before), _) => {
            let before = before.span();
            let text = text(&edit.indent(before.start));
            edit.bytes().insert_before(before, &text);
        }
        // An empty block written on one line, `events={ }`, opens onto lines of its own.
        (None, None, None) if !edit.starts_line(value.end - 1) => {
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
        (None, None, None) => {
            let close = value.end - 1;
            let mut indent = edit.indent(close);
            indent.push(b'\t');
            let line = [&indent[..], text(&indent).as_bytes(), b"\n"].concat();
            edit.insert(edit.line_start(close), line);
        }
    }
    Ok(())
}
