//! `AddMegastructure`: one `megastructures` row written finished, with the `bypasses` row a
//! gateway, a relay or an L-Gate stands for.
//!
//! A row takes the slot past the highest the table has used, never a dead one: a dead
//! slot's old id may be named in the save's record of destroyed structures. Its bypass
//! takes the id past the highest the `bypasses` table has held this session, and is
//! connected both ways to the bypasses it reaches: every other gateway, or the relays of
//! the systems a lane joins to its own. An L-Gate's reaches none: the game links it when it
//! opens. A gateway of another type reaches every other of its type, or none when the type leads
//! to one other, which only a script links. The game fills in the lock fields on load.

use std::collections::BTreeMap;

use crate::document::Document;
use crate::emit::coord;
use crate::emit::megastructure::{BypassRow, bypass_row};
use crate::entity::facts::megastructure;
use crate::format::save::added::{Written, rows};
use crate::format::save::alloc::{TableEnd, next_id};
use crate::format::save::read::bodies::{Stored, frame};
use crate::format::save::read::dates::{day_one, today};
use crate::format::save::read::megastructures::{
    BODY_FLAGS, BYPASS_KINDS, GATEWAY, HAS_ORBITAL, RELAY, system_flag, takes_bypass, takes_orbital,
};
use crate::format::save::read::planet_entry::{body_is_star, named_entity, planet_word};
use crate::format::save::reference::MEGASTRUCTURE_BYPASS;
use crate::format::save::write::bodies::move_body::grow_past;
use crate::format::save::write::flags::add_flags;
use crate::format::save::write::id_list::append;
use crate::format::save::write::lists;
use crate::format::save::write::megastructures::construction;
use crate::format::save::write::megastructures::megastructure_links::{self, NewRow, write_rows};
use crate::format::save::write::megastructures::row_name::{built_name, check_built, check_name};
use crate::format::save::write::megastructures::spawned_planet::{self, Spawned, add_round};
use crate::format::save::write::place;
use crate::format::save::write::shared::{check_culture, row_culture, tie};
use crate::format::save::{planet_entity, planet_system};
use crate::keys;
use crate::message::{Message, MessageArg};
use crate::ops::rules::counted;
use crate::ops::rules::modifiers::listed_once;
use crate::ops::rules::{Form, check_text, listed, named, named_as, type_name, with_parts};
use crate::ops::{
    Emitted, MegastructureConstruction, MegastructurePlace, MegastructureRefusal, NewBypass,
    NewMegastructure, NewMegastructurePlace, OpError, ParseAt, Plan, RefusedStructure,
};
use crate::overlay::Anchor;
use crate::projections::geometry::normalised;
use crate::projections::name::NameTemplate;
use crate::projections::read;
use crate::session::Session;
use crate::validate::links::Table;

/// A new `megastructures` row of type `spec.kind` in save system `system`, written finished: at the
/// slot past the highest the table has used, at generation 0, with no `save_on_death`. With an
/// `owner`, the row names it and its `graphical_culture`, and the owner lists it in
/// `owned_megastructures`; on load the game gives every row to the owner of its system, whatever
/// the row names. With a `culture`, the row names that `graphical_culture` in place of the owner's,
/// owned or not. A row on a `NewMegastructurePlace::Body` stands at the body's point and names it,
/// one `NewMegastructurePlace::Beside` a body at its own point, and the body names it in
/// `megastructure=<id>`, in place of another row it named, or from 4.6 last in its `megastructures`
/// list, and gets the place's `body_flags`. The body may hold other rows. The system lists the row
/// in `megastructures`. With `bypass`, a `bypasses` row owned by the new row is written past the
/// highest, connected both ways to the relays of the systems a lane joins to `system` or to every
/// other of its type for a gateway, and to nothing for an L-Gate, which the game links when it opens,
/// or for a type that leads to one other, which only a script links. The system lists it in
/// `bypasses`, and for an L-Gate gets the flag `lgate`, dated the save's day one, when it has none;
/// the game fills in the bypass's lock fields on load.
///
/// With `construction`, what the type's construction adds is written as the game leaves it: each
/// modifier as an item of its body's or the system's `timed_modifier`, which the entity gains when
/// it has none, each deposit as `AddDeposit` writes one, and each owner variable raised, written in
/// its place among the owner's `variables` when the owner has none of it. A deposit on a body the
/// file held and a deletion has left as `<id>=none` is written naming it, with no planet to list
/// it, as the deletion left it.
///
/// With `spec.planet`, the planet its completion spawns is written round the body as `AddHabitat`
/// writes a habitat, with no owner and no colony: `moon_of` the body without the moon bit, its
/// flags dated the save's date and each of its timed modifiers with its days, listed by the system
/// after its last `planet=` line and by the body in `moons`, and the inner radius grows when it
/// lies past it. The game's other build effects do not run.
///
/// An unknown country, a body outside the system, a row whose `body_flags` hold `has_orbital` on a
/// body that has that flag, as the game keeps one orbital to a body, a body that is not a star for
/// a `star_only` type, a body flag that is not one a megastructure leaves or that is listed twice,
/// a bypass other than a gateway of any type, a relay or an L-Gate, a second bypass of that kind in
/// the system, a type or culture that is not an identifier, a point that is not finite and a save before
/// Stellaris 4.0 are refused, and so are a construction modifier the entity has already or that is
/// listed twice, one that lasts no days, a construction body outside the system, a variable with no
/// owner or raised by 0, and a modifier, deposit type or variable that is not an identifier. With a
/// planet, a point of its own with no body, a body that orbits a planet, a size of 0, a placement
/// that is not finite or not past 0, a modifier of 0 days, of more than a save holds or listed
/// twice, and a class, name, model, flag or modifier that cannot be written are refused too.
pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    new: &NewMegastructure,
) -> Result<Message, OpError> {
    check_text("errors.what.megastructure_type", &new.kind, Form::Bare)?;
    if let Some(name) = &new.name {
        check_name(name)?;
    }
    if let Some(built) = &new.built_name {
        check_built(built)?;
    }
    check_culture(new.culture.as_deref())?;
    if let Some(planet) = &new.planet {
        spawned_planet::check(planet, Form::Quoted)?;
    }
    if !s.graph.systems.contains_key(&system) {
        return Err(OpError::UnknownSystem(system));
    }
    let kind = RefusedStructure::Type(new.kind.clone());
    let refuse = megastructure_links::refuse(kind.clone());
    let bypass = match &new.bypass {
        Some(bypass) => Some((bypass, Live::read(&s.doc)?)),
        None => None,
    };
    let (at, body, body_flags) = match &new.at {
        &NewMegastructurePlace::Free { x, y } => {
            if !(x.is_finite() && y.is_finite()) {
                return Err(OpError::NotFinite);
            }
            ((x, y), None, Vec::new())
        }
        NewMegastructurePlace::Body {
            body,
            body_flags,
            star_only,
        }
        | NewMegastructurePlace::Beside {
            body,
            body_flags,
            star_only,
            ..
        } => {
            let (body, star_only) = (*body, *star_only);
            if let Some(flag) = body_flags
                .iter()
                .find(|flag| !BODY_FLAGS.contains(&flag.as_str()))
            {
                return Err(refuse(
                    Message::new("errors.reason.not_a_megastructure_flag").arg("flag", flag),
                ));
            }
            listed_once("errors.what.flag", body_flags, String::clone)?;
            let (node, src) = planet_entity(&s.doc, body)?;
            if planet_system(&node, src, body)? != system {
                return Err(OpError::NotABody { body, system });
            }
            if body_flags.iter().any(|flag| flag == HAS_ORBITAL) && !takes_orbital(&node, src) {
                return Err(megastructure_links::refused(
                    &kind,
                    MegastructureRefusal::HoldsOrbital {
                        body,
                        planet: named_entity(s, &node, src, body),
                    },
                ));
            }
            if star_only && !body_is_star(s, &frame(s, system)?, body)? {
                return Err(refuse(
                    Message::new("errors.reason.star_only")
                        .arg("body", named_entity(s, &node, src, body)),
                ));
            }
            let at = match new.at.place() {
                MegastructurePlace::Beside { x, y, .. } if !(x.is_finite() && y.is_finite()) => {
                    return Err(OpError::NotFinite);
                }
                MegastructurePlace::Beside { x, y, .. } => (x, y),
                _ => read::coordinate(&node, src)
                    .map_err(|reason| OpError::parse(ParseAt::Body(body), 0, reason))?,
            };
            // A flag the body has already stays as it is.
            let fresh = body_flags
                .iter()
                .filter(|flag| !read::has_flag(&node, src, flag))
                .cloned()
                .collect::<Vec<String>>();
            (at, Some(body), fresh)
        }
    };
    let stored: Vec<Stored> = match &new.planet {
        Some(_) => frame(s, system)?,
        None => Vec::new(),
    };
    let host = match (&new.planet, body) {
        (None, _) => None,
        (Some(_), None) => {
            return Err(refuse(Message::new("errors.reason.spawns_round_nothing")));
        }
        (Some(_), Some(body)) => Some(spawned_planet::host(s, &stored, system, body, &kind)?),
    };
    if let Some((bypass, live)) = &bypass {
        if !takes_bypass(s, &BYPASS_KINDS, &bypass.kind) {
            return Err(refuse(Message::new("errors.reason.add_untested")));
        }
        if live.bypass_in(system, &bypass.kind).is_some() {
            return Err(megastructure_links::refused(
                &kind,
                MegastructureRefusal::BypassPresent {
                    place: named(&s.graph, system),
                    kind: bypass.kind.clone(),
                },
            ));
        }
    }
    if let Some(built) = &new.construction {
        construction::check(s, &new.kind, system, new.owner, built)?;
    }
    let built = match &new.built_name {
        Some(name) => Some(built_name(s, system, body, name, &refuse)?),
        None => None,
    };
    let culture = row_culture(plan, &s.doc, new.owner, new.culture.as_deref())?;

    // The planet goes first, so that the system lists it with its other bodies, before a
    // `megastructures` block the row adds.
    let spawned = match (&new.planet, host) {
        (Some(planet), Some(host)) => {
            let name = NameTemplate::plain(&planet.name);
            let at = Spawned::round(host, planet, &name, normalised(planet.at.angle));
            let (planet_id, reached) = add_round(
                plan,
                s,
                system,
                &stored,
                &at,
                &today(&s.doc)?.hours().to_string(),
            )?;
            Some((planet_id, name, reached))
        }
        _ => None,
    };
    let bypass_id = match &bypass {
        Some(_) => Some(next_id(&s.doc, Table::Bypass)?),
        None => None,
    };
    let row = NewRow {
        name: built.as_ref().or(new.name.as_ref()),
        kind: &new.kind,
        at,
        owner: new.owner,
        culture: culture.as_deref(),
        planet: body,
        bypass: bypass_id,
    };
    let id = write_rows(plan, s, system, &[row])?[0];
    plan.created().megastructures.push(id);
    let planet_id = spawned.as_ref().map(|(planet, ..)| *planet);
    plan.created().planets.extend(planet_id);
    let written = Written {
        construction: new.construction.clone(),
        body_flags: body.map(|_| body_flags.clone()),
    };
    plan.keep_written(id, written);
    if let (Some((bypass, live)), Some(bypass_id)) = (&bypass, bypass_id) {
        connect(plan, s, live, system, id, bypass_id, bypass)?;
        if let Some(flag) = system_flag(&bypass.kind) {
            let edit = plan.edit(&s.doc, system)?;
            if !read::has_flag(edit.entity()?, &edit.buf, flag) {
                // The game sets the flag when it makes the galaxy.
                add_flags(edit, &[(flag, day_one(&s.doc))], &place::system::FLAGS)?;
            }
        }
    }
    if let Some(built) = &new.construction {
        construction::write_modifiers(plan, s, &new.kind, system, built)?;
        construction::write_rest(plan, s, system, new.owner, built)?;
    }
    if let Some(body) = body {
        let flags = body_flags
            .iter()
            .map(|flag| {
                // The game sets a ruined Orbital Ring's flag when it makes the galaxy.
                let date = match flag == keys::RUINED_ORBITAL_RING_PLANET {
                    true => day_one(&s.doc),
                    false => today(&s.doc)?.hours().to_string(),
                };
                Ok((flag.as_str(), date))
            })
            .collect::<Result<Vec<_>, OpError>>()?;
        tie(&s.doc, plan.edit_planet(&s.doc, body, system)?, id, &flags)?;
    }
    let mut with: Vec<MessageArg> = bypass_id
        .map(|bypass| {
            Message::new("ops.bypass")
                .arg("bypass", format!("#{bypass}"))
                .into()
        })
        .into_iter()
        .collect();
    with.extend(new.construction.as_ref().and_then(|c| listed(counts(c))));
    with.extend(
        spawned
            .as_ref()
            .zip(new.planet.as_ref())
            .map(|((id, name, _), planet)| {
                named_as(&s.graph.names, planet_word(s, &planet.class), name, *id).into()
            }),
    );
    let added = Message::new("ops.added_megastructure")
        .arg("id", id.to_string())
        .arg("kind", type_name(&s.graph.names, &new.kind))
        .arg("system", named(&s.graph, system));
    let mut description = with_parts(added, with);
    if new.left_out > 0 {
        description = Message::new("ops.leaving_out_construction")
            .arg("edit", description)
            .arg(
                "effects",
                Message::new("counts.effect").count(new.left_out as usize),
            );
    }
    match spawned {
        Some((_, _, reached)) => grow_past(plan, s, system, reached, description),
        None => Ok(description),
    }
}

/// Whether `a` and `b` are written as the same point.
pub(crate) fn same_point(a: (f64, f64), b: (f64, f64)) -> bool {
    (coord(a.0), coord(a.1)) == (coord(b.0), coord(b.1))
}

/// "12 modifiers, 12 deposits and a counter", or nothing for an empty construction.
pub(crate) fn counts(built: &MegastructureConstruction) -> Vec<Message> {
    counted(&[
        (built.modifiers.len(), "counts.modifier"),
        (built.deposits.len(), "counts.deposit"),
        (built.variables.len(), "counts.counter"),
    ])
}

/// Write the new bypass `bypass_id`, owned by row `id` in `system`, and its id into the
/// lists of every bypass it connects to: every other of its type for a gateway and for a type
/// the install says leads to every other, the relays of the systems a lane joins to `system` for a
/// relay, and none for an L-Gate or a type that leads to one other.
fn connect(
    plan: &mut Plan,
    s: &Session,
    live: &Live,
    system: u32,
    id: u32,
    bypass_id: u32,
    bypass: &NewBypass,
) -> Result<(), OpError> {
    let partners: Vec<&LiveBypass> = match bypass.kind.as_str() {
        kind if kind == GATEWAY || s.ring_world_types().leads_to_every_other(kind) => {
            let others = live.bypasses.values();
            others.filter(|b| b.kind == kind).collect()
        }
        RELAY => {
            let neighbours: Vec<u32> = s
                .graph
                .systems
                .get(&system)
                .map(|node| node.lanes.iter().map(|lane| lane.to).collect())
                .unwrap_or_default();
            live.bypasses
                .values()
                .filter(|b| b.kind == RELAY && b.system.is_some_and(|s| neighbours.contains(&s)))
                .collect()
        }
        _ => Vec::new(),
    };
    let connections: Vec<u32> = partners.iter().map(|b| b.id).collect();
    let active_connections: Vec<u32> = partners
        .iter()
        .filter(|b| b.active && bypass.active)
        .map(|b| b.id)
        .collect();
    let owner_type = MEGASTRUCTURE_BYPASS.kind_in(&s.doc);
    let text = |indent: &[u8]| {
        bypass_row(
            indent,
            &BypassRow {
                id: bypass_id,
                kind: &bypass.kind,
                active: bypass.active,
                connections: &connections,
                active_connections: &active_connections,
                owner: id,
                owner_type: &owner_type,
            },
        )
    };
    let mut end = TableEnd::of(&s.doc, Table::Bypass)?;
    let entry = text(end.indent());
    plan.emit(Emitted::Record, end.at(), end.shape(entry));
    for partner in partners {
        let edit = plan.edit_record(&s.doc, partner.anchor)?;
        append(edit, &lists::bypass::CONNECTIONS, &[bypass_id])?;
        if partner.active && bypass.active {
            append(edit, &lists::bypass::ACTIVE_CONNECTIONS, &[bypass_id])?;
        }
    }
    append(
        plan.edit(&s.doc, system)?,
        &lists::system::BYPASSES,
        &[bypass_id],
    )?;
    Ok(())
}

/// One live `bypasses` row, and the system its megastructure stands in.
struct LiveBypass {
    id: u32,
    anchor: Anchor,
    kind: String,
    active: bool,
    system: Option<u32>,
}

/// The live `bypasses` rows an add looks at.
struct Live {
    bypasses: BTreeMap<u32, LiveBypass>,
}

impl Live {
    fn read(doc: &Document) -> Result<Self, OpError> {
        let mut bypass_system = BTreeMap::new();
        for row in rows(doc, Table::Megastructure)? {
            let facts = megastructure::read(&row.node, row.src);
            if let (Some(bypass), Some(system)) = (facts.bypass, facts.origin) {
                bypass_system.insert(bypass, system);
            }
        }
        let bypasses = rows(doc, Table::Bypass)?
            .into_iter()
            .map(|row| {
                let bypass = LiveBypass {
                    id: row.id,
                    anchor: row.anchor,
                    kind: read::text(&row.node, keys::TYPE, row.src),
                    active: read::scalar(&row.node, keys::ACTIVE, row.src) == Some("yes"),
                    system: bypass_system.get(&row.id).copied(),
                };
                (row.id, bypass)
            })
            .collect();
        Ok(Self { bypasses })
    }

    /// The bypass of type `kind` a megastructure in `system` stands for.
    fn bypass_in(&self, system: u32, kind: &str) -> Option<u32> {
        self.bypasses
            .values()
            .find(|b| b.system == Some(system) && b.kind == kind)
            .map(|b| b.id)
    }
}

/// What an edit that adds megastructure `shown` at planet `body`, gives the planet the
/// class named `class` and the size `size` and deletes `moons` of its moons says: "Added the
/// Yggdrasil Orchid at Gas Giant Beta #6 and made it a Food Giant", with "and size 6" after a
/// class, "made it size 6" for a size alone and ", removing its 3 moons" after either.
pub(crate) fn planet_change_description(
    s: &Session,
    shown: &str,
    body: u32,
    class: Option<&str>,
    size: Option<u32>,
    moons: usize,
) -> Result<Message, OpError> {
    let (node, src) = planet_entity(&s.doc, body)?;
    let added = Message::new("ops.added_at_planet")
        .arg("megastructure", shown)
        .arg("planet", named_entity(s, &node, src, body));
    let made = match (class, size) {
        (Some(class), Some(size)) => Message::new("ops.made_class_and_size")
            .arg("class", class)
            .arg("size", size),
        (Some(class), None) => Message::new("ops.made_class").arg("class", class),
        (None, Some(size)) => Message::new("ops.made_size").arg("size", size),
        (None, None) => return Ok(removing(added, moons)),
    };
    Ok(removing(made.arg("edit", added), moons))
}

/// `edit`, then that it removes the planet's `moons` moons when there are any.
fn removing(edit: Message, moons: usize) -> Message {
    match moons {
        0 => edit,
        moons => Message::new("ops.removing_moons")
            .arg("edit", edit)
            .count(moons),
    }
}
