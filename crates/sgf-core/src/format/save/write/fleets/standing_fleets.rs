//! The fleets standing in a system, and moving one with its ships from one system to
//! another.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::NULL_ID;
use crate::cst::Node;
use crate::document::Document;
use crate::emit::coord;
use crate::entity::views::EntityKind;
use crate::format::save::added::{Row, Table, rows_containing, rows_where};
use crate::format::save::galaxy::fleets::{IDLE, position, record};
use crate::format::save::read::colony::colony_of;
use crate::format::save::read::table_rows::{IdLines, live, some_ids};
use crate::format::save::write::fleets::move_fleet::stand_down;
use crate::format::save::write::id_list::{Emptied, append, append_in, held, unlist};
use crate::format::save::write::place;
use crate::format::save::write::teardown::StarbaseTeardown;
use crate::format::save::{entity, entity_at, system_statement};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::name_and_id;
use crate::ops::{Edit, OpError, Plan, SavedTable, Subject};
use crate::projections::galaxy::ProjectionError;
use crate::projections::read;
use crate::session::Session;

/// The key of an `orbitable` naming the starbase a fleet is docked at.
const STARBASE: &str = "starbase";

/// Whether fleet `fleet` is a fleet of the save standing in system `from`: its
/// `movement_manager.coordinate` names `from`. A station fleet that is gone, or stands
/// elsewhere, stays out of both systems' `fleet_presence`.
pub(crate) fn stationed(s: &Session, fleet: u32, from: u32) -> bool {
    position(&s.doc, fleet).is_some_and(|(origin, _)| origin == from)
}

/// The fleets of system `system`'s `fleet_presence` parked in orbit of a body of `bodies`,
/// each with the body: its `movement_manager` stands in the system, is `move_idle`, and
/// names the body in `orbit.orbitable.planet`. A fleet on its way, to the body or from
/// it, is left out.
pub(crate) fn parked(s: &Session, system: u32, bodies: &[u32]) -> Result<Vec<(u32, u32)>, OpError> {
    idle_at(s, system, keys::PLANET, bodies)
}

/// The idle fleets of system `system` whose `orbit.orbitable.<key>` is one of `ids`, each with
/// that id.
fn idle_at(s: &Session, system: u32, key: &str, ids: &[u32]) -> Result<Vec<(u32, u32)>, OpError> {
    let mut idle_fleets = Vec::new();
    for fleet in present_fleets(s, system)? {
        let Some(anchor) = record(&s.doc, EntityKind::Fleet, fleet) else {
            continue;
        };
        let Ok(Some((node, src))) = entity_at(&s.doc, anchor) else {
            continue;
        };
        let Some(movement) = node.find(keys::MOVEMENT_MANAGER, src) else {
            continue;
        };
        let at = movement
            .find(keys::ORBIT, src)
            .and_then(|orbit| orbit.find(keys::ORBITABLE, src))
            .and_then(|orbitable| read::scalar_u32(orbitable, key, src));
        let idle = read::scalar(movement, keys::STATE, src) == Some(IDLE);
        let here = read::origin(movement, src) == Some(system);
        if let Some(at) = at.filter(|id| idle && here && ids.contains(id)) {
            idle_fleets.push((fleet, at));
        }
    }
    Ok(idle_fleets)
}

/// What is parked in orbit of the bodies a move takes, their mining and research stations left
/// out.
pub(crate) struct Orbiting {
    /// The fleets, the `starbases`' and those docked at one of them included.
    pub(crate) fleets: Vec<u32>,
    pub(crate) starbases: Vec<OrbitingStarbase>,
}

/// A starbase in orbit of a body: the system's own, an Orbital Ring or a citadel.
pub(crate) struct OrbitingStarbase {
    pub(crate) id: u32,
    fleet: u32,
    pub(crate) body: u32,
    /// It is the first of the system's `starbases`, which owns the system.
    owns: bool,
}

/// The starbases of system `system` whose fleets are among `parked`, fleets parked at a body.
pub(crate) fn starbases_at(
    s: &Session,
    system: u32,
    parked: &[(u32, u32)],
) -> Result<Vec<OrbitingStarbase>, OpError> {
    let mut starbases = Vec::new();
    if parked.is_empty() {
        return Ok(starbases);
    }
    let anchor = system_statement(&s.doc, system).ok_or(OpError::UnknownSystem(system))?;
    let (node, src) = entity(&s.doc, Subject::System(system), anchor)?;
    let listed = read::ids(&node, keys::STARBASES, src);
    for (i, id) in listed.into_iter().enumerate() {
        let starbase = StarbaseTeardown::read(&s.doc, id)?;
        let fleet = starbase.and_then(|starbase| starbase.fleet);
        if let Some(&(fleet, body)) = parked.iter().find(|&&(other, _)| Some(other) == fleet) {
            starbases.push(OrbitingStarbase {
                id,
                fleet,
                body,
                owns: i == 0,
            });
        }
    }
    Ok(starbases)
}

/// The idle fleets of system `system` docked at one of `starbases`, each with the body the
/// starbase orbits.
pub(crate) fn docked(
    s: &Session,
    system: u32,
    starbases: &[OrbitingStarbase],
) -> Result<Vec<(u32, u32)>, OpError> {
    if starbases.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<u32> = starbases.iter().map(|starbase| starbase.id).collect();
    let at = idle_at(s, system, STARBASE, &ids)?;
    let body_of = |id| starbases.iter().find(|starbase| starbase.id == id);
    Ok(at
        .into_iter()
        .filter_map(|(fleet, id)| Some((fleet, body_of(id)?.body)))
        .collect())
}

/// What of system `from` is parked at `moved` besides `stations`. The first of a system's
/// `starbases` owns it, so that one stays when it orbits a moved body, and so do the fleets
/// docked at it.
pub(crate) fn orbiting(
    s: &Session,
    from: u32,
    moved: &[u32],
    stations: &[u32],
) -> Result<Orbiting, OpError> {
    let mut parked = parked(s, from, moved)?;
    parked.retain(|(fleet, _)| !stations.contains(fleet));
    let (own, starbases): (Vec<_>, Vec<_>) = starbases_at(s, from, &parked)?
        .into_iter()
        .partition(|starbase| starbase.owns);
    parked.retain(|&(fleet, _)| own.iter().all(|starbase| starbase.fleet != fleet));
    parked.extend(docked(s, from, &starbases)?);
    Ok(Orbiting {
        fleets: parked.into_iter().map(|(fleet, _)| fleet).collect(),
        starbases,
    })
}

/// Take `starbases` out of system `from`'s list and put them last in `to`'s, whose first place
/// is its owner's, held by the null id when it has none.
pub(crate) fn move_starbases(
    plan: &mut Plan,
    s: &Session,
    starbases: &[u32],
    [from, to]: [u32; 2],
) -> Result<(), OpError> {
    if starbases.is_empty() {
        return Ok(());
    }
    let edit = plan.edit(&s.doc, from)?;
    unlist(edit, keys::STARBASES, starbases, Emptied::Keep)?;
    let edit = plan.edit(&s.doc, to)?;
    let Some(list) = edit.entity()?.find(keys::STARBASES, &edit.buf).cloned() else {
        return Err(edit.parse_error(0, "missing starbases"));
    };
    let joining = match list.children().is_empty() {
        true => [&[NULL_ID], starbases].concat(),
        false => starbases.to_vec(),
    };
    append_in(edit, &list, keys::STARBASES, &joining)
}

/// The country owning each of `fleets` that a country's `fleets_manager.owned_fleets` lists.
pub(crate) fn fleet_owners(s: &Session, fleets: &[u32]) -> Result<HashMap<u32, u32>, OpError> {
    let mut owners = HashMap::new();
    if fleets.is_empty() {
        return Ok(owners);
    }
    let lines = IdLines::new(keys::FLEET, fleets);
    let countries = rows_where(&s.doc, Table::Entity(EntityKind::Country), |bytes| {
        lines.found_in(bytes)
    })?;
    for country in countries {
        for fleet in read::owned_fleets(&country.node, country.src) {
            if fleets.contains(&fleet) {
                owners.insert(fleet, country.id);
            }
        }
    }
    Ok(owners)
}

/// The fleets system `id`'s `fleet_presence` lists.
pub(crate) fn present_fleets(s: &Session, id: u32) -> Result<Vec<u32>, OpError> {
    let anchor = system_statement(&s.doc, id).ok_or(OpError::UnknownSystem(id))?;
    let (node, src) = entity(&s.doc, Subject::System(id), anchor)?;
    Ok(read::ids(&node, keys::FLEET_PRESENCE, src))
}

/// What a description calls fleet `id`: its name and id, or "fleet #12" when the name is a
/// format, such as a station's, whose words are the install's.
pub(crate) fn named_fleet(node: &Node, src: &[u8], id: u32) -> Message {
    let name = read::name(node, src);
    let shown = match name.variables.is_empty() {
        true => name.shown(),
        false => String::new(),
    };
    match shown.is_empty() {
        true => Message::new("core.entity_hash.fleet").arg("id", id.to_string()),
        false => name_and_id(shown, id),
    }
}

/// What a refusal calls fleet `id`: [`named_fleet`], or the id alone for one the save has not.
pub(crate) fn label_fleet(doc: &Document, id: u32) -> Message {
    match live(doc, SavedTable::Fleet, id) {
        Ok(Some(found)) => named_fleet(&found.node, found.src, id),
        _ => Message::new("core.entity_hash.fleet").arg("id", id.to_string()),
    }
}

/// Move fleet `fleet` and its ships from system `from` to `to`, by `step` when given: the
/// fleet's `movement_manager.coordinate` and each ship's `coordinate` and
/// `target_coordinate` shift, and the fleet's `combat.coordinate`, which stands at the
/// system's centre, only takes the new `origin`. A coordinate with any other origin, the
/// null one included, is left as it stands, and so is every `origin` when `from` is `to`.
pub(crate) fn move_fleet(
    plan: &mut Plan,
    s: &Session,
    fleet: u32,
    [from, to]: [u32; 2],
    step: Option<(f64, f64)>,
) -> Result<(), OpError> {
    let Some(anchor) = record(&s.doc, EntityKind::Fleet, fleet) else {
        return Ok(());
    };
    let edit = plan.edit_record(&s.doc, anchor)?;
    let systems = [from, to];
    shift(
        edit,
        &[keys::MOVEMENT_MANAGER, keys::COORDINATE],
        systems,
        step,
    )?;
    shift(edit, &[keys::COMBAT, keys::COORDINATE], systems, None)?;
    let ships = read::ids(edit.entity()?, keys::SHIPS, &edit.buf);
    for ship in ships {
        let Some(anchor) = record(&s.doc, EntityKind::Ship, ship) else {
            continue;
        };
        let edit = plan.edit_record(&s.doc, anchor)?;
        shift(edit, &[keys::COORDINATE], systems, step)?;
        shift(edit, &[keys::TARGET_COORDINATE], systems, step)?;
    }
    Ok(())
}

/// [`move_fleet`] each of `fleets`, and move it between the two systems' `fleet_presence` and
/// its ships and their colonies between the other lists that hold them.
pub(crate) fn move_fleets(
    plan: &mut Plan,
    s: &Session,
    fleets: &[u32],
    [from, to]: [u32; 2],
    step: (f64, f64),
) -> Result<(), OpError> {
    let mut ships = Vec::new();
    let mut colonies = Vec::new();
    for &fleet in fleets {
        move_fleet(plan, s, fleet, [from, to], Some(step))?;
        let Some(found) = live(&s.doc, SavedTable::Fleet, fleet)? else {
            continue;
        };
        for ship in some_ids(&found.node, keys::SHIPS, found.src) {
            ships.push(ship);
            if let Some(ship) = live(&s.doc, SavedTable::Ship, ship)? {
                colonies.extend(colony_of(&s.doc, &ship.node, ship.src));
            }
        }
    }
    let edit = plan.edit(&s.doc, from)?;
    unlist(edit, keys::FLEET_PRESENCE, fleets, Emptied::Drop)?;
    let edit = plan.edit(&s.doc, to)?;
    append(edit, &place::system::FLEET_PRESENCE, fleets)?;
    for (place, moving) in [
        (&place::system::AURA_PRESENCE, &ships),
        (&place::system::FTL_INHIBITOR_PRESENCE, &ships),
        (&place::system::SHIP_COLONIES, &colonies),
    ] {
        let edit = plan.edit(&s.doc, from)?;
        let mut here = held(edit, place.key)?;
        here.retain(|id| moving.contains(id));
        unlist(edit, place.key, &here, Emptied::Drop)?;
        append(plan.edit(&s.doc, to)?, place, &here)?;
    }
    Ok(())
}

/// Shift by its body's step the `coordinate` of every fleet's
/// `current_order.build_megastructure_fleet_order` at a body of `steps`, which goes from system
/// `from` to `to`, or moves within one.
/// Until the construction ship lays the site the build has no `megastructures` row, and the
/// game writes the row at that coordinate.
pub(crate) fn carry_build_orders(
    plan: &mut Plan,
    s: &Session,
    systems: [u32; 2],
    steps: &[(u32, (f64, f64))],
) -> Result<(), OpError> {
    if steps.is_empty() {
        return Ok(());
    }
    for fleet in building(&s.doc)? {
        let body = fleet
            .node
            .find(keys::CURRENT_ORDER, fleet.src)
            .and_then(|order| order.find(keys::BUILD_MEGASTRUCTURE_FLEET_ORDER, fleet.src))
            .and_then(|build| read::scalar_u32(build, keys::PLANET, fleet.src));
        let Some(&(_, step)) = body.and_then(|body| steps.iter().find(|(b, _)| *b == body)) else {
            continue;
        };
        shift(
            plan.edit_record(&s.doc, fleet.anchor)?,
            &BUILD_AT,
            systems,
            Some(step),
        )?;
    }
    Ok(())
}

/// Have every fleet's `current_order.build_megastructure_fleet_order` in a system of `renumber`
/// name its new id, and take away one in a system of `removed`, whose id the next system takes,
/// wherever the fleet stands.
pub(crate) fn renumber_build_orders(
    plan: &mut Plan,
    s: &Session,
    removed: &BTreeSet<u32>,
    renumber: &BTreeMap<u32, u32>,
) -> Result<(), OpError> {
    for fleet in building(&s.doc)? {
        let origin = (BUILD_AT.iter())
            .try_fold(&fleet.node, |node, key| node.find(key, fleet.src))
            .and_then(|at| read::scalar_u32(at, keys::ORIGIN, fleet.src));
        let Some(origin) = origin else {
            continue;
        };
        if removed.contains(&origin) {
            stand_down(plan, &s.doc, fleet.id)?;
        } else if let Some(&new) = renumber.get(&origin) {
            let edit = plan.edit_record(&s.doc, fleet.anchor)?;
            shift(edit, &BUILD_AT, [origin, new], None)?;
        }
    }
    Ok(())
}

/// Where a construction ship's order holds the point the game builds at.
const BUILD_AT: [&str; 3] = [
    keys::CURRENT_ORDER,
    keys::BUILD_MEGASTRUCTURE_FLEET_ORDER,
    keys::COORDINATE,
];

/// The fleets under order to build a megastructure.
fn building(doc: &Document) -> Result<Vec<Row<'_>>, ProjectionError> {
    let order = keys::BUILD_MEGASTRUCTURE_FLEET_ORDER.as_bytes();
    rows_containing(doc, Table::Entity(EntityKind::Fleet), order)
}

/// Give the coordinate at `path` origin `to` when its origin is `from`, and shift its point
/// by `step` when there is one.
fn shift(
    edit: &mut Edit,
    path: &[&str],
    [from, to]: [u32; 2],
    step: Option<(f64, f64)>,
) -> Result<(), OpError> {
    let mut node = edit.entity()?;
    for key in path {
        match node.find(key, &edit.buf) {
            Some(child) => node = child,
            None => return Ok(()),
        }
    }
    if read::scalar_u32(node, keys::ORIGIN, &edit.buf) != Some(from) {
        return Ok(());
    }
    let point = (
        read::scalar_f64(node, keys::X, &edit.buf),
        read::scalar_f64(node, keys::Y, &edit.buf),
    );
    let axis = |key| [path, &[key]].concat();
    if let (Some(step), (Some(x), Some(y))) = (step, point) {
        edit.set_scalar(&axis(keys::X), coord(x + step.0))?;
        edit.set_scalar(&axis(keys::Y), coord(y + step.1))?;
    }
    if from == to {
        return Ok(());
    }
    edit.set_scalar(&axis(keys::ORIGIN), to.to_string())
}
