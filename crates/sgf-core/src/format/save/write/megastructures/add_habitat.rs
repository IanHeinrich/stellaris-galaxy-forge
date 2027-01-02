//! `AddHabitat`: a finished habitat round a save body, as the game's `spawn_habitat_effect`
//! leaves one, and what `DeleteBody` takes back with it. The habitat takes a planet slot as
//! an added body does, orbits its body without the moon bit, and is tied to it by the body's
//! `habitat<id>` flag and the system's `has_habitat`. The game builds its construction queue
//! when it loads. A restored complex's habitat also has the orbital `spawn_orbital_effect`
//! leaves, a `megastructures` row at the host's coordinates tied to the host. A body takes
//! several habitats, each new one placed as far round it from the others as it can be.

use std::collections::BTreeSet;

use crate::entity::views::EntityKind;
use crate::format::save::marks::HabitatMarks;
use crate::format::save::read::bodies::{Stored, frame};
use crate::format::save::read::dates::today;
use crate::format::save::read::flags::stands;
use crate::format::save::read::megastructures::{self, HAS_ORBITAL, Tied, rows_on, takes_orbital};
use crate::format::save::read::planet_entry::{body_is_star, is_habitat, named_planet_as};
use crate::format::save::read_spec::bodies;
use crate::format::save::write::bodies::move_body::grow_past;
use crate::format::save::write::flags::{add_flags, drop_flags, holder_edit};
use crate::format::save::write::megastructures::megastructure_links::{
    NewRow, Takes, newest_besides, write_rows,
};
use crate::format::save::write::megastructures::remove_megastructure;
use crate::format::save::write::megastructures::spawned_planet::{self, Spawned, add_round};
use crate::format::save::write::place;
use crate::format::save::write::shared::{
    FreedDeposits, check_culture, row_culture, tie, unname_rows,
};
use crate::format::save::write::table_rows::Gone;
use crate::format::save::{planet_entity, planet_system};
use crate::message::Message;
use crate::ops::rules::bodies::check_deposit_kind;
use crate::ops::rules::modifiers::check_new;
use crate::ops::rules::{BodyWord, Form, check_name, check_text, named, named_as, with_parts};
use crate::ops::{
    FlagHolder, HabitatOrbital, NewHabitat, OpError, ParseAt, Plan, RefusedStructure,
};
use crate::projections::geometry::{angle_about, normalised};
use crate::projections::name::{NameTemplate, format};
use crate::projections::read;
use crate::session::Session;

/// The planet flag a habitat has, and what its host's flag for it starts with.
pub const HABITAT: &str = "habitat";

/// The system flag the game sets when a habitat is built there.
pub const HAS_HABITAT: &str = "has_habitat";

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
/// gets the habitat without the orbital. One with `habitat.kept` stands at its own angle, with the
/// name, the deposits and the modifiers that gives.
pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    body: u32,
    habitat: &NewHabitat,
) -> Result<Message, OpError> {
    check(habitat)?;
    let (node, src) = planet_entity(&s.doc, body)?;
    let system = planet_system(&node, src, body)?;
    let stored = frame(s, system)?;
    let host = spawned_planet::host(s, &stored, system, body, &RefusedStructure::Habitat)?;
    let orbital = match &habitat.orbital {
        Some(orbital) if takes_orbital(&node, src) => Some(orbital),
        _ => None,
    };

    let gap = match habitat.kept {
        Some(_) => None,
        None => farthest(habitat_angles(s, &stored, host)?),
    };
    let angle = gap.unwrap_or_else(|| normalised(habitat.planet.at.angle));
    let given = habitat.kept.as_ref().and_then(|kept| kept.name.as_ref());
    let name = match given {
        Some(given) => given.name.written(),
        None => system_named(
            s,
            system,
            &habitat.planet.name,
            habitat.system_name.as_deref(),
        )?,
    };
    let date = today(&s.doc)?.hours().to_string();
    let spawned = Spawned {
        fixed_name: given.is_none_or(|given| given.fixed),
        deposits: habitat.kept.as_ref().map_or(&[], |kept| &kept.deposits),
        modifiers: habitat.kept.as_ref().map_or(&[], |kept| &kept.modifiers),
        ..Spawned::round(host, &habitat.planet, &name, angle)
    };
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
    plan.marks(&s.doc).habitats.push(HabitatMarks {
        habitat: id,
        host: Some(body),
        system: Some(system),
    });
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
        .arg(
            "planet",
            named_as(&s.graph.names, BodyWord::Habitat, &name, id),
        )
        .arg("body", named_planet_as(s, kind, body)?)
        .arg("system", named(&s.graph, system));
    let with =
        orbital.map(|orbital| Message::new("ops.orbital").arg("orbital", format!("#{orbital}")));
    let description = with_parts(added, with.into_iter().collect());
    grow_past(plan, s, system, reached, description)
}

/// Refuse a habitat whose values cannot be written.
fn check(habitat: &NewHabitat) -> Result<(), OpError> {
    spawned_planet::check(&habitat.planet, Form::Bare)?;
    if let Some(variable) = &habitat.system_name {
        check_text("errors.what.name_variable", variable, Form::Bare)?;
    }
    if let Some(kept) = &habitat.kept {
        kept.deposits
            .iter()
            .try_for_each(|deposit| check_deposit_kind(deposit))?;
        check_new(&kept.modifiers)?;
        if let Some(given) = &kept.name {
            check_name(given.name.text())?;
        }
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

/// A habitat's orbital that goes with it, and the body it stands on.
pub(crate) struct Orbital {
    row: Tied,
    host: u32,
}

impl Orbital {
    /// The row with its body left out, for its removal to leave the body to [`untie`].
    pub(crate) fn unhosted(&self) -> Tied {
        Tied {
            planet: None,
            ..self.row.clone()
        }
    }
}

/// The added habitats among the bodies `gone` takes, each with the body it was added round when
/// that stays.
fn going(s: &Session, gone: Gone) -> Result<Vec<(HabitatMarks, Option<u32>)>, OpError> {
    let marks = s.doc.added().marks().habitats.iter();
    let mut going = Vec::new();
    for marks in marks.filter(|marks| gone.planets.contains(&marks.habitat)) {
        let host = match marks.host.filter(|host| !gone.planets.contains(host)) {
            Some(body) if stands(s, FlagHolder::Body { body })? => Some(body),
            _ => None,
        };
        going.push((marks.clone(), host));
    }
    Ok(going)
}

/// The orbitals that go with the habitats among the bodies `gone` takes: on each body one of them
/// was added round, a row added since the file was opened that is one of the habitat orbital types,
/// when the body has `has_orbital` and no other added habitat stands that was added round it. An add
/// writes the orbital only round a body without the flag, so it stays while another habitat added
/// with or after it stands. An orbital `AddMegastructure` added is no habitat's and stays.
pub(crate) fn orbitals(s: &Session, gone: Gone) -> Result<Vec<Orbital>, OpError> {
    let hosts: BTreeSet<u32> = (going(s, gone)?.into_iter())
        .filter_map(|(_, host)| host)
        .collect();
    let added = s.doc.added();
    let mut orbitals = Vec::new();
    for host in hosts {
        let mut habitats = added.marks().habitats.iter();
        let kept = habitats
            .any(|marks| marks.host == Some(host) && !gone.planets.contains(&marks.habitat));
        let (node, src) = planet_entity(&s.doc, host)?;
        if kept || !read::has_flag(&node, src, HAS_ORBITAL) {
            continue;
        }
        for id in rows_on(&s.doc, host)? {
            if added.get(EntityKind::Megastructure, id).is_none() || added.written(id).is_some() {
                continue;
            }
            if let Some(row) = megastructures::read(&s.doc, id)?
                && ORBITAL_TYPES.contains(&row.kind.as_str())
            {
                orbitals.push(Orbital { row, host });
                break;
            }
        }
    }
    Ok(orbitals)
}

/// Take back what the adds of the habitats among the bodies `gone` takes wrote on what stays,
/// wherever the habitats have been moved since: their [`orbitals`] and what [`untie`] takes.
pub(crate) fn take_back(plan: &mut Plan, s: &Session, gone: Gone) -> Result<(), OpError> {
    let orbitals = orbitals(s, gone)?;
    if !orbitals.is_empty() {
        let rows: Vec<Tied> = orbitals.iter().map(Orbital::unhosted).collect();
        let deposits = &mut FreedDeposits::default();
        remove_megastructure::take_out(plan, s, &rows, gone, Takes::KNOWN_NONE, deposits)?;
    }
    untie(plan, s, gone, &orbitals)
}

/// Take the habitats among the bodies `gone` takes off what stays: off the body each was added
/// round its `habitat<id>` flag, with `orbitals` the link and the flag of the one there, and off the
/// system it was added in, and the one it stands in, `has_habitat` when no habitat is left there.
/// The rows of `orbitals` are the caller's.
pub(crate) fn untie(
    plan: &mut Plan,
    s: &Session,
    gone: Gone,
    orbitals: &[Orbital],
) -> Result<(), OpError> {
    let going = going(s, gone)?;
    for (HabitatMarks { habitat, .. }, host) in &going {
        if let &Some(body) = host {
            let flag = format!("{HABITAT}{habitat}");
            drop_flags(holder_edit(plan, s, FlagHolder::Body { body })?, |f| {
                f == flag
            })?;
        }
    }
    for Orbital { row, host } in orbitals {
        let newest = newest_besides(&s.doc, *host, &[row.id])?;
        let edit = holder_edit(plan, s, FlagHolder::Body { body: *host })?;
        drop_flags(edit, |flag| flag == HAS_ORBITAL)?;
        unname_rows(edit, &[row.id], newest)?;
    }
    let mut systems: BTreeSet<u32> = going.iter().filter_map(|(marks, _)| marks.system).collect();
    for (HabitatMarks { habitat, .. }, _) in &going {
        let (node, src) = planet_entity(&s.doc, *habitat)?;
        systems.insert(planet_system(&node, src, *habitat)?);
    }
    systems.retain(|system| !gone.systems.contains(system));
    for system in systems {
        if stands(s, FlagHolder::System { system })? && !habitat_left(s, system, gone)? {
            drop_flags(plan.edit(&s.doc, system)?, |flag| flag == HAS_HABITAT)?;
        }
    }
    let marks = &mut plan.marks(&s.doc).habitats;
    marks.retain(|marks| !gone.planets.contains(&marks.habitat));
    for marks in marks {
        marks.host = marks.host.filter(|host| !gone.planets.contains(host));
        marks.system = marks.system.filter(|system| !gone.systems.contains(system));
    }
    Ok(())
}

/// Whether a body of `system` that `gone` leaves is a habitat.
fn habitat_left(s: &Session, system: u32, gone: Gone) -> Result<bool, OpError> {
    for body in bodies(&s.doc, system)? {
        if gone.planets.contains(&body) {
            continue;
        }
        let (node, src) = planet_entity(&s.doc, body)?;
        if is_habitat(&node, src) {
            return Ok(true);
        }
    }
    Ok(false)
}
