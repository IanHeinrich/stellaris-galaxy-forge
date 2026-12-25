//! `AddHabitat`: a finished habitat round a save body, as the game's `spawn_habitat_effect`
//! leaves one, and what `RemoveBody` takes back with it. The habitat takes a planet slot as
//! an added body does, orbits its body without the moon bit, and is tied to it by the body's
//! `habitat<id>` flag and the system's `has_habitat`. The game builds its construction queue
//! when it loads. A restored complex's habitat also has the orbital `spawn_orbital_effect`
//! leaves, a `megastructures` row at the host's coordinates tied to the host. A body takes
//! several habitats, each new one placed as far round it from the others as it can be.

use crate::cst::Node;
use crate::entity::views::EntityKind;
use crate::format::save::added::row;
use crate::format::save::alloc::SlotTable;
use crate::format::save::write::bodies::{Stored, frame, grow_past};
use crate::format::save::write::flags::{add_flags, drop_flags, today};
use crate::format::save::write::megastructure_links::{
    self, HAS_ORBITAL, MEGASTRUCTURES, NewRow, Tied, newest_besides, rows_on, takes_orbital,
    unlink, write_rows,
};
use crate::format::save::write::place;
use crate::format::save::write::planet_entry::body_is_star;
use crate::format::save::write::shared::{check_culture, row_culture, tie, unname_rows};
use crate::format::save::write::spawned_planet::{self, Spawned, add_round};
use crate::format::save::{planet_entity, planet_system};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{BodyWord, Form, check_text, named, named_as, with_parts};
use crate::ops::{
    AddedKind, HabitatOrbital, HabitatPlacement, NewHabitat, Op, OpError, ParseAt, Plan, Planned,
    RefusedStructure, Subject,
};
use crate::projections::geometry::{Body, angle_about, normalised};
use crate::projections::name::{NameTemplate, format};
use crate::projections::read;
use crate::session::Session;

/// The planet flag a habitat has, and what its host's flag for it starts with.
pub const HABITAT: &str = "habitat";

/// The system flag the game sets when a habitat is built there.
pub const HAS_HABITAT: &str = "has_habitat";

/// The class of a habitat.
const PC_HABITAT: &str = "pc_habitat";

/// The types `spawn_orbital_effect` spawns, one of which a restored complex leaves.
pub const ORBITAL_TYPES: [&str; 2] = ["habitat_major_orbital", "habitat_minor_orbital"];

/// A finished habitat round save body `body`, a planet or a star, as the game's
/// `spawn_habitat_effect` leaves one: a new planet entry, taking a slot as `AddBody` does, with no
/// owner and no colony. It names `body` in `moon_of` without the moon bit, and has the planet flags
/// `habitat.flags`, each dated the save's date. `body` lists it in `moons` and gets the flag
/// `habitat<id>`, the system lists it after its last `planet=` line and gets `has_habitat` when it
/// has none, and the inner radius grows when the habitat lies past it. The game builds its
/// construction queue when it loads. With `habitat.orbital`, as a restored Habitat Central Complex
/// leaves one, a finished `megastructures` row of that type also stands at `body`'s coordinates,
/// named with the system's name, with its owner and its own culture or else the owner's: the system
/// and the owner list it, and `body` names it in `megastructure=<id>`, or from 4.6 its
/// `megastructures` list, and gets the flag `has_orbital`. A body that has `has_orbital` already
/// gets the habitat without the orbital.
pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    body: u32,
    habitat: &NewHabitat,
) -> Result<Planned, OpError> {
    check(habitat)?;
    let (node, src) = planet_entity(&s.doc, body)?;
    let system = planet_system(&node, src, body)?;
    let stored = frame(s, system)?;
    let host = spawned_planet::host(s, &stored, system, body, &RefusedStructure::Habitat)?;
    let orbital = match &habitat.orbital {
        Some(orbital) if takes_orbital(&node, src) => Some(orbital),
        _ => None,
    };

    let away = match habitat.placed {
        HabitatPlacement::AtAngle => None,
        HabitatPlacement::AwayFromHabitats => farthest(habitat_angles(s, &stored, host)?),
    };
    let angle = away.unwrap_or_else(|| normalised(habitat.planet.at.angle));
    let name = system_named(
        s,
        system,
        &habitat.planet.name,
        habitat.system_name.as_deref(),
    )?;
    let date = today(&s.doc)?.hours().to_string();
    let spawned = Spawned::round(host, &habitat.planet, &name, angle);
    let (id, reached) = add_round(plan, s, system, &stored, &spawned, &date)?;
    let orbital = match orbital {
        Some(orbital) => {
            let at = read::coordinate(&node, src)
                .map_err(|reason| OpError::parse(ParseAt::Body(body), 0, reason))?;
            Some(add_orbital(plan, s, system, body, at, orbital)?)
        }
        None => None,
    };
    plan.created().planets.push(id);
    plan.created().megastructures.extend(orbital);
    let host_edit = plan.edit_planet(&s.doc, body, system)?;
    let host_flag = format!("{HABITAT}{id}");
    let mut host_flags = vec![(host_flag.as_str(), date.clone())];
    match orbital {
        Some(orbital) => {
            host_flags.push((HAS_ORBITAL, date.clone()));
            tie(&s.doc, host_edit, orbital, &host_flags)?;
        }
        None => add_flags(host_edit, &host_flags, &place::planet::FLAGS)?,
    }
    let system_edit = plan.edit(&s.doc, system)?;
    if !read::has_flag(system_edit.entity()?, &system_edit.buf, HAS_HABITAT) {
        add_flags(system_edit, &[(HAS_HABITAT, date)], &place::system::FLAGS)?;
    }

    let kind = if body_is_star(s, &stored, body)? {
        BodyWord::Star
    } else {
        BodyWord::Planet
    };
    let added = Message::new("ops.added_planet_round")
        .arg("planet", named_as(BodyWord::Habitat, &name, id))
        .arg("body", named_as(kind, &read::name(&node, src), body))
        .arg("system", named(&s.graph, system));
    let with =
        orbital.map(|orbital| Message::new("ops.orbital").arg("orbital", format!("#{orbital}")));
    let description = with_parts(added, with.into_iter().collect());
    grow_past(
        plan,
        s,
        system,
        reached,
        description,
        Op::RemoveBody { body: id },
    )
}

/// Refuse a habitat whose values cannot be written.
fn check(habitat: &NewHabitat) -> Result<(), OpError> {
    spawned_planet::check(&habitat.planet, Form::Bare)?;
    if let Some(variable) = &habitat.system_name {
        check_text("errors.what.name_variable", variable, Form::Bare)?;
    }
    if let Some(orbital) = &habitat.orbital {
        check_text("errors.what.megastructure_type", &orbital.kind, Form::Bare)?;
        check_culture(orbital.culture.as_deref())?;
        if let Some(name) = &orbital.name {
            check_text("errors.what.name_key", name, Form::Bare)?;
        }
        if let Some(variable) = &orbital.system_name {
            check_text("errors.what.name_variable", variable, Form::Bare)?;
        }
    }
    Ok(())
}

/// Name key `key`, with `variable` filled in by system `system`'s name.
fn system_named(
    s: &Session,
    system: u32,
    key: &str,
    variable: Option<&str>,
) -> Result<NameTemplate, OpError> {
    let Some(variable) = variable else {
        return Ok(NameTemplate::plain(key));
    };
    let system_name = s
        .graph
        .systems
        .get(&system)
        .map(|node| node.name.clone())
        .ok_or(OpError::UnknownSystem(system))?;
    Ok(format(key, vec![(variable, system_name)]))
}

/// Write `orbital` as a finished row at `at`, the coordinates of body `body` of `system`,
/// listed by the system and its owner, and return its id. The body's link and flag are the
/// caller's.
fn add_orbital(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    body: u32,
    at: (f64, f64),
    orbital: &HabitatOrbital,
) -> Result<u32, OpError> {
    let name = match &orbital.name {
        Some(key) => Some(system_named(
            s,
            system,
            key,
            orbital.system_name.as_deref(),
        )?),
        None => None,
    };
    let culture = row_culture(plan, &s.doc, orbital.owner, orbital.culture.as_deref())?;
    let row = NewRow {
        name: name.as_ref(),
        kind: &orbital.kind,
        at,
        owner: orbital.owner,
        culture: culture.as_deref(),
        planet: Some(body),
        bypass: None,
    };
    let ids = write_rows(plan, s, system, &[row])?;
    Ok(ids[0])
}

/// The angles about `host` at which the habitats round it stand.
fn habitat_angles(s: &Session, stored: &[Stored], host: &Stored) -> Result<Vec<f64>, OpError> {
    let mut angles = Vec::new();
    for round in stored
        .iter()
        .filter(|b| b.body.parent == Some(host.body.id))
    {
        let (node, src) = planet_entity(&s.doc, round.body.id)?;
        if is_habitat(&node, src) {
            angles.push(angle_about(host.body.at, round.body.at));
        }
    }
    Ok(angles)
}

/// The angle farthest round from each of `taken`, halfway across the widest gap between
/// them; `None` when nothing is taken.
fn farthest(mut taken: Vec<f64>) -> Option<f64> {
    taken.sort_by(f64::total_cmp);
    let ends = taken
        .iter()
        .skip(1)
        .copied()
        .chain([taken.first()? + 360.0]);
    let (from, gap) = taken
        .iter()
        .zip(ends)
        .map(|(&from, to)| (from, to - from))
        .reduce(|widest, gap| if gap.1 > widest.1 { gap } else { widest })?;
    Some(normalised(from + gap / 2.0))
}

/// Whether planet `node` is a habitat: by its class, or the flag the game sets on one.
pub(crate) fn is_habitat(node: &Node, src: &[u8]) -> bool {
    read::text(node, keys::PLANET_CLASS, src) == PC_HABITAT || read::has_flag(node, src, HABITAT)
}

/// The ids the body's `habitat<id>` flags name, each a habitat round it.
fn habitat_ids(node: &Node, src: &[u8]) -> Vec<u32> {
    read::flags(node, src)
        .filter_map(|flag| flag.strip_prefix(HABITAT))
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        .filter_map(|id| id.parse().ok())
        .collect()
}

/// Whether planet `habitat` was added as one round `host`: the host has its `habitat<id>`
/// flag.
pub(crate) fn hosted(s: &Session, habitat: u32, host: u32) -> Result<bool, OpError> {
    let (node, src) = match planet_entity(&s.doc, host) {
        Ok(found) => found,
        Err(OpError::UnknownPlanet(_)) => return Ok(false),
        Err(error) => return Err(error),
    };
    Ok(read::has_flag(&node, src, &format!("{HABITAT}{habitat}")))
}

/// The orbital that goes with the last habitat added round `host`: a row on the host added
/// since the file was opened that is one of the habitat orbital types, when the host has
/// `has_orbital` and names no more than one habitat added since then. An add writes the orbital
/// only round a host without the flag, so it stays while another habitat added with or after
/// it stands. An orbital [`Op::AddMegastructure`] added is no habitat's and stays.
pub(crate) fn orbital_of(s: &Session, host: u32) -> Result<Option<Tied>, OpError> {
    let (node, src) = planet_entity(&s.doc, host)?;
    let added = habitat_ids(&node, src)
        .into_iter()
        .filter(|&habitat| s.doc.added().get(EntityKind::Planet, habitat).is_some())
        .count();
    if added > 1 || !read::has_flag(&node, src, HAS_ORBITAL) {
        return Ok(None);
    }
    for id in rows_on(&s.doc, host)? {
        let added = s.doc.added();
        if added.get(EntityKind::Megastructure, id).is_none() || added.written(id).is_some() {
            continue;
        }
        if let Some(tied) = megastructure_links::read(&s.doc, id)?
            && ORBITAL_TYPES.contains(&tied.kind.as_str())
        {
            return Ok(Some(tied));
        }
    }
    Ok(None)
}

/// Take habitat `habitat` off its host `host` and its system: the host's `habitat<id>` flag,
/// and the system's `has_habitat` when none of the system's other bodies is a habitat. With
/// `orbital`, its row goes too, out of its system's and its owner's lists, and the host no longer
/// names it and loses `has_orbital`.
pub(crate) fn untie(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    stored: &[Stored],
    habitat: u32,
    host: u32,
    orbital: Option<&Tied>,
) -> Result<(), OpError> {
    let flag = format!("{HABITAT}{habitat}");
    let host_edit = plan.edit_planet(&s.doc, host, system)?;
    drop_flags(host_edit, |f| {
        f == flag || (orbital.is_some() && f == HAS_ORBITAL)
    })?;
    if let Some(orbital) = orbital {
        let newest = newest_besides(&s.doc, host, &[orbital.id])?;
        unname_rows(host_edit, &[orbital.id], newest)?;
        let mut table = SlotTable::megastructures(&s.doc)?;
        let anchor = orbital.anchor;
        table.free(plan, &s.doc, Subject::Record(anchor), orbital.id, anchor)?;
        table.settle(plan, &s.doc)?;
        let listed = Tied {
            planet: None,
            ..orbital.clone()
        };
        unlink(plan, s, &listed, None)?;
    }
    let mut others = false;
    for body in stored.iter().filter(|b| b.body.id != habitat) {
        let (node, src) = planet_entity(&s.doc, body.body.id)?;
        others |= is_habitat(&node, src);
    }
    if !others {
        drop_flags(plan.edit(&s.doc, system)?, |f| f == HAS_HABITAT)?;
    }
    Ok(())
}

/// The orbital row `orbital`, as [`Op::AddHabitat`] would write it back.
pub(crate) fn orbital_back(s: &Session, orbital: &Tied) -> Result<HabitatOrbital, OpError> {
    let found = row(&s.doc, MEGASTRUCTURES, orbital.id)?.ok_or(OpError::NotAdded {
        kind: AddedKind::Megastructure,
        id: orbital.id,
    })?;
    let name = found
        .node
        .find(keys::NAME, found.src)
        .map(|_| read::name(&found.node, found.src));
    Ok(HabitatOrbital {
        kind: orbital.kind.clone(),
        owner: orbital.owner,
        culture: orbital.own_culture(&s.doc)?,
        system_name: name
            .as_ref()
            .and_then(|name| name.variables.first())
            .map(|variable| variable.name.clone()),
        name: name.map(|name| name.key),
    })
}

/// The habitat the entry `node` holds, as [`Op::AddHabitat`] would write it back round
/// `host`, with `orbital`.
pub(crate) fn read_back(
    node: &Node,
    src: &[u8],
    stored: &[Stored],
    own: &Body,
    host: u32,
    orbital: Option<HabitatOrbital>,
) -> NewHabitat {
    NewHabitat {
        system_name: read::name(node, src)
            .variables
            .first()
            .map(|variable| variable.name.clone()),
        planet: spawned_planet::read_back(node, src, stored, own, host),
        orbital,
        placed: HabitatPlacement::AtAngle,
    }
}
