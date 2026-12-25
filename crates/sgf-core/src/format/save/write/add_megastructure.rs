//! `AddMegastructure` and `RemoveMegastructure`: one `megastructures` row written finished,
//! with the `bypasses` row a gateway, a relay or an L-Gate stands for, and taken out again.
//!
//! A row takes the slot past the highest the table has used, never a dead one: a dead
//! slot's old id may be named in the save's record of destroyed structures. Its bypass
//! takes the id past the highest the `bypasses` table has held this session, and is
//! connected both ways to the bypasses it reaches: every other gateway, or the relays of
//! the systems a lane joins to its own. An L-Gate's reaches none: the game links it when it
//! opens. The game fills in the lock fields on load.

use std::collections::BTreeMap;

use crate::document::Document;
use crate::emit::coord;
use crate::emit::megastructure::{BypassRow, bypass_row};
use crate::entity::facts::megastructure;
use crate::entity::views::EntityKind;
use crate::format::save::added::{Table, Written, row, rows};
use crate::format::save::alloc::{SlotTable, TableEnd, next_id};
use crate::format::save::write::bodies::{Stored, frame, grow_past};
use crate::format::save::write::construction;
use crate::format::save::write::flags::{add_flags, day_one, drop_flags, today};
use crate::format::save::write::id_list::append;
use crate::format::save::write::megastructure_links::{
    self, BODY_FLAGS, BYPASS_KINDS, GATEWAY, HAS_ORBITAL, MEGASTRUCTURES, NewRow, RELAY, Takes,
    drop_bypass, system_flag, taken, takes_orbital, unlink_beside, write_rows,
};
use crate::format::save::write::place;
use crate::format::save::write::planet_entry::{body_is_star, named_entity};
use crate::format::save::write::restore::Gone;
use crate::format::save::write::shared::{check_culture, row_culture, tie};
use crate::format::save::write::spawned_planet::{self, Spawned, add_round};
use crate::format::save::{entity_in, planet_entity, planet_system, system_statement};
use crate::keys;
use crate::message::{Message, MessageArg};
use crate::ops::rules::BodyWord;
use crate::ops::rules::modifiers::listed_once;
use crate::ops::rules::{Form, check_text, listed, named, named_as, with_parts};
use crate::ops::{
    AddedKind, BodyMarks, Emitted, MegastructureConstruction, MegastructurePlace,
    MegastructureRefusal, NewBypass, NewMegastructure, NewMegastructurePlace, Op, OpError, ParseAt,
    Plan, Planned, RefusedStructure, SavedTable, Subject,
};
use crate::overlay::Anchor;
use crate::projections::geometry::normalised;
use crate::projections::name::NameTemplate;
use crate::projections::read;
use crate::session::Session;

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
/// other gateway, and to nothing for an L-Gate, which the game links when it opens. The system
/// lists it in `bypasses`, and for an L-Gate gets the flag `lgate`, dated the save's day one, when
/// it has none; the game fills in the bypass's lock fields on load.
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
/// a bypass other than a gateway, a relay or an L-Gate, a second bypass of that kind in the system,
/// a type or culture that is not an identifier, a point that is not finite and a save before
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
) -> Result<Planned, OpError> {
    check_text("errors.what.megastructure_type", &new.kind, Form::Bare)?;
    if let Some(name) = &new.name {
        check_name(name)?;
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
                        planet: named_entity(&node, src, body),
                    },
                ));
            }
            if star_only && !body_is_star(s, &frame(s, system)?, body)? {
                return Err(refuse(
                    Message::new("errors.reason.star_only")
                        .arg("body", named_entity(&node, src, body)),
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
        if !BYPASS_KINDS.contains(&bypass.kind.as_str()) {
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
        name: new.name.as_ref(),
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
        left_out: new.left_out,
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
            .map(|(planet, name, _)| named_as(BodyWord::Planet, name, *planet).into()),
    );
    let added = Message::new("ops.added_megastructure")
        .arg("id", id.to_string())
        .arg("kind", &new.kind)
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
    let remove = Op::RemoveMegastructure {
        megastructure: id,
        construction: new.construction.clone(),
        left_out: new.left_out,
        body_flags: body.map(|_| body_flags.clone()),
    };
    let Some((planet, _, reached)) = spawned else {
        return Ok(Planned {
            description,
            inverse: remove,
        });
    };
    let inverse = Op::Batch {
        description: Message::new("ops.undo_of").arg("edit", description.clone()),
        ops: vec![Op::RemoveBody { body: planet }, remove],
    };
    grow_past(plan, s, system, reached, description, inverse)
}

/// A `megastructures` row `AddMegastructure` or `AddHabitat` added since the file was opened, taken
/// out again: it gives its slot back as an added body does, and it is unlinked as
/// `DeleteMegastructure` unlinks a row: its id leaves the system's `megastructures`, the owner's
/// `owned_megastructures` and the body's `megastructure` or `megastructures`, and the body loses
/// the planet flags its add wrote, `body_flags` or the add's record of them, or without either,
/// those `DeleteMegastructure` takes without marks. The row's bypass is erased, and its id leaves
/// the system's `bypasses` and every other bypass's lists; an L-Gate's system loses the flag
/// `lgate` unless it had the flag when the file was opened. What the add's construction wrote goes
/// too, as much of it as is still there: each modifier item, each deposit, a body's deleted since
/// included, which gives its slot back as `RemoveDeposit` gives back an added one, and each
/// variable lowered, its line going at 0 and the owner's `variables` with its last line when the
/// file held neither. The inverse is the `AddMegastructure` that adds it back as it stood: its
/// type, name, place, owner, its culture when that is not the owner's, and bypass, the body flags
/// the removal took, what was taken back as its construction, and `left_out`.
pub(crate) fn plan_remove(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    built: Option<&MegastructureConstruction>,
    left_out: u32,
    body_flags: Option<&[String]>,
    marks: &BodyMarks,
) -> Result<Planned, OpError> {
    let tied = megastructure_links::read(&s.doc, id)?.ok_or(OpError::UnknownEntity {
        table: SavedTable::Megastructure,
        id,
    })?;
    if s.doc.added().get(EntityKind::Megastructure, id).is_none() {
        return Err(OpError::NotAdded {
            kind: AddedKind::Megastructure,
            id,
        });
    }
    let system = tied
        .system
        .ok_or_else(|| OpError::parse(ParseAt::Record, 0, "missing coordinate.origin"))?;
    let bypass = match tied.bypass {
        Some(bypass) => row(&s.doc, Table::Bypass, bypass)?.map(|row| NewBypass {
            kind: read::text(&row.node, keys::TYPE, row.src),
            active: read::scalar(&row.node, keys::ACTIVE, row.src) == Some("yes"),
        }),
        None => None,
    };
    let found = row(&s.doc, MEGASTRUCTURES, id)?.ok_or(OpError::NotAdded {
        kind: AddedKind::Megastructure,
        id,
    })?;
    let name = found
        .node
        .find(keys::NAME, found.src)
        .map(|_| read::name(&found.node, found.src));
    let (x, y) = read::coordinate(&found.node, found.src)
        .map_err(|reason| OpError::parse(ParseAt::Record, 0, reason))?;
    let written = body_flags
        .map(<[String]>::to_vec)
        .or_else(|| s.doc.added().written(id)?.body_flags.clone());
    let takes = match &written {
        Some(flags) => Takes::Written { flags, marks },
        None => Takes::Marks(marks),
    };
    let at = match tied.planet {
        Some(body) => {
            let (node, src) = planet_entity(&s.doc, body)?;
            let home = read::coordinate(&node, src)
                .map_err(|reason| OpError::parse(ParseAt::Body(body), 0, reason))?;
            let body_flags = taken(&s.doc, body, &node, src, &[id], &[id], takes)?.flags;
            match same_point(home, (x, y)) {
                true => NewMegastructurePlace::Body {
                    body,
                    body_flags,
                    star_only: false,
                },
                false => NewMegastructurePlace::Beside {
                    body,
                    x,
                    y,
                    body_flags,
                    star_only: false,
                },
            }
        }
        None => NewMegastructurePlace::Free { x, y },
    };

    let found = match built {
        Some(_) => None,
        None => construction::of_session(s, id),
    };
    let built = built
        .cloned()
        .or_else(|| found.as_ref().and_then(|(built, _)| built.clone()));
    let left_out = match (left_out, &found) {
        (0, Some((_, found))) => *found,
        _ => left_out,
    };
    let taken = match &built {
        Some(built) => construction::take_back(plan, s, system, tied.owner, built)?,
        None => MegastructureConstruction::default(),
    };
    let mut table = SlotTable::megastructures(&s.doc)?;
    table.free(plan, &s.doc, Subject::Record(tied.anchor), id, tied.anchor)?;
    table.settle(plan, &s.doc)?;
    unlink_beside(
        plan,
        s,
        std::slice::from_ref(&tied),
        None,
        Gone::default(),
        takes,
    )?;
    if let Some(bypass) = tied.bypass {
        drop_bypass(plan, s, system, bypass, None)?;
    }
    if let Some(flag) = bypass.as_ref().and_then(|bypass| system_flag(&bypass.kind))
        && !held_when_opened(&s.doc, system, flag)?
    {
        drop_flags(plan.edit(&s.doc, system)?, |f| f == flag)?;
    }
    let inverse = Op::AddMegastructure {
        system,
        spec: NewMegastructure {
            kind: tied.kind.clone(),
            name,
            at,
            owner: tied.owner,
            culture: tied.own_culture(&s.doc)?,
            bypass,
            construction: (!taken.is_empty()).then(|| taken.clone()),
            planet: None,
            left_out,
        },
    };
    let removed = Message::new("ops.removed_megastructure")
        .arg("id", id.to_string())
        .arg("kind", &tied.kind)
        .arg("system", named(&s.graph, system));
    Ok(Planned {
        description: with_parts(removed, listed(counts(&taken)).into_iter().collect()),
        inverse,
    })
}

/// Refuse a row name with a key or variable that cannot be written.
fn check_name(name: &NameTemplate) -> Result<(), OpError> {
    check_text("errors.what.name_key", &name.key, Form::Quoted)?;
    for variable in &name.variables {
        check_text("errors.what.name_variable", &variable.name, Form::Quoted)?;
        check_name(&variable.value)?;
    }
    Ok(())
}

/// Whether system `system` had the flag `flag` when the file was opened. A system an op
/// added had none.
fn held_when_opened(doc: &Document, system: u32, flag: &str) -> Result<bool, OpError> {
    let Some(Anchor::Original(span)) = system_statement(doc, system) else {
        return Ok(false);
    };
    let src = span.slice(doc.original());
    let entity =
        entity_in(src).map_err(|e| OpError::parse(ParseAt::System(system), e.offset, e.reason))?;
    Ok(entity.is_some_and(|node| read::has_flag(&node, src, flag)))
}

/// Whether `a` and `b` are written as the same point.
pub(crate) fn same_point(a: (f64, f64), b: (f64, f64)) -> bool {
    (coord(a.0), coord(a.1)) == (coord(b.0), coord(b.1))
}

/// "12 modifiers, 12 deposits and a counter", or nothing for an empty construction.
fn counts(built: &MegastructureConstruction) -> Vec<Message> {
    let mut parts = Vec::new();
    if !built.modifiers.is_empty() {
        parts.push(Message::new("counts.modifier").count(built.modifiers.len()));
    }
    if !built.deposits.is_empty() {
        parts.push(Message::new("counts.deposit").count(built.deposits.len()));
    }
    if !built.variables.is_empty() {
        parts.push(Message::new("counts.counter").count(built.variables.len()));
    }
    parts
}

/// Write the new bypass `bypass_id`, owned by row `id` in `system`, and its id into the
/// lists of every bypass it connects to: every other gateway for a gateway, the relays of
/// the systems a lane joins to `system` for a relay, and none for an L-Gate.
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
        GATEWAY => live
            .bypasses
            .values()
            .filter(|b| b.kind == GATEWAY)
            .collect(),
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
            },
        )
    };
    let mut end = TableEnd::of(&s.doc, Table::Bypass)?;
    let entry = text(end.indent());
    plan.emit(Emitted::Record, end.at(), end.shape(entry));
    for partner in partners {
        let edit = plan.edit_record(&s.doc, partner.anchor)?;
        append(edit, &place::bypass::CONNECTIONS, &[bypass_id])?;
        if partner.active && bypass.active {
            append(edit, &place::bypass::ACTIVE_CONNECTIONS, &[bypass_id])?;
        }
    }
    append(
        plan.edit(&s.doc, system)?,
        &place::system::BYPASSES,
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
        for row in rows(doc, Table::Entity(EntityKind::Megastructure))? {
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
        .arg("planet", named_entity(&node, src, body));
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
