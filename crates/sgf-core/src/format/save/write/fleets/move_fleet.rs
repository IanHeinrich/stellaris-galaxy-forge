//! `MoveFleet`: a fleet stood at a point of a system with its ships, parked as the game leaves an
//! idle one.
//!
//! An order would send the fleet on from there, and `auto_movement` or a scripted patrol back
//! to where it came from: the game plots a path home for a guardian it moves with either
//! standing. So each goes with the path and target. A fleet in hyperspace stands at a point of
//! the galaxy's own frame, with a date it returns on, and comes out as one that never left.

use std::collections::BTreeMap;

use crate::NULL_ID;
use crate::cst::Node;
use crate::document::Document;
use crate::emit::{Lines, inline, rounded};
use crate::entity::facts::leader::carrier;
use crate::format::save::galaxy::fleets::{IDLE, orbited_planet, position};
use crate::format::save::read::colony::colony_of;
use crate::format::save::read::planet_entry::named_planet;
use crate::format::save::read::table_rows::{live, some_id, some_ids};
use crate::format::save::write::fleets::fleet_teardown::leave_sites;
use crate::format::save::write::fleets::standing_fleets::{
    fleet_owners, move_fleet, named_fleet, present_fleets,
};
use crate::format::save::write::id_list::{Emptied, append, unlist};
use crate::format::save::write::megastructures::add_megastructure::same_point;
use crate::format::save::write::place;
use crate::format::save::{fleet_kind_block, planet_entity, planet_system, system_statement};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{named, polar};
use crate::ops::{Edit, OpError, Plan, SavedTable, Subject};
use crate::projections::read;
use crate::session::Session;

/// A system and a point in it.
type Point = (u32, (f64, f64));

/// The fleet is left as the game leaves an idle fleet: `move_idle`, with no path, target or order.
/// Its patrol (`auto_movement`) and its script's `actions` go too, because the game sends a fleet
/// home for either, and a dig site or an astral rift it works holds no fleet, a rift still being
/// explored keeping its progress for the next explorer. The fleet's coordinate and each ship's
/// `coordinate` and `target_coordinate` take the point, the ships keeping their places about the
/// fleet, and `combat.coordinate` the system. The fleet leaves the old system's `fleet_presence`
/// for the new one's, and its ships the old one's `aura_presence` and `ftl_inhibitor_presence` for
/// the new one's, as a colony aboard does `ship_colonies`. A fleet missing in action comes back
/// from hyperspace, its `return_date` and `mia_from` cleared. Any fleet moves, a station's, a
/// starbase's and one in combat among them, and a starbase whose fleet moves stays in its system's
/// list.
pub(crate) fn plan_move(
    plan: &mut Plan,
    s: &Session,
    fleet: u32,
    to: u32,
    at: (f64, f64),
    body: Option<u32>,
) -> Result<Message, OpError> {
    let doc = &s.doc;
    let found = live(doc, SavedTable::Fleet, fleet)?.ok_or(OpError::UnknownEntity {
        table: SavedTable::Fleet,
        id: fleet,
    })?;
    system_statement(doc, to).ok_or(OpError::UnknownSystem(to))?;
    if !(at.0.is_finite() && at.1.is_finite()) {
        return Err(OpError::NotFinite);
    }
    if let Some(body) = body {
        let (node, src) = planet_entity(doc, body)?;
        if planet_system(&node, src, body)? != to {
            return Err(OpError::NotABody { body, system: to });
        }
    }
    let Some((from, Some(point))) = position(doc, fleet) else {
        let reason = "missing movement_manager.coordinate";
        return Err(Subject::Record(found.anchor).parse_error(0, reason));
    };
    let at = (rounded(at.0), rounded(at.1));
    let stays = from == to && same_point(point, at);
    let ships = some_ids(&found.node, keys::SHIPS, found.src);

    if !stays {
        carry(plan, s, fleet, &ships, (from, point), (to, at))?;
    }
    let parked = park(plan.edit_record(doc, found.anchor)?, body)?;
    let left = leave_sites(plan, s, fleet)?;
    let listed = present_fleets(s, to)?.contains(&fleet);
    if stays && listed && !parked && !left {
        return Err(OpError::Unchanged(
            Message::new("errors.unchanged.fleet_there")
                .arg("fleet", named_fleet(&found.node, found.src, fleet)),
        ));
    }

    let leaves = from != to && system_statement(doc, from).is_some();
    let mut colonies = Vec::new();
    for &ship in &ships {
        colonies.extend(
            live(doc, SavedTable::Ship, ship)?
                .and_then(|ship| colony_of(doc, &ship.node, ship.src)),
        );
    }
    let mut carried = Vec::new();
    if leaves {
        let edit = plan.edit(doc, from)?;
        unlist(edit, keys::FLEET_PRESENCE, &[fleet], Emptied::Drop)?;
        unlist(edit, keys::SHIP_COLONIES, &colonies, Emptied::Drop)?;
        for place in [
            &place::system::AURA_PRESENCE,
            &place::system::FTL_INHIBITOR_PRESENCE,
        ] {
            let mut here = read::ids(edit.entity()?, place.key, &edit.buf);
            here.retain(|ship| ships.contains(ship));
            unlist(edit, place.key, &here, Emptied::Drop)?;
            carried.push((place, here));
        }
    }
    if !listed {
        let edit = plan.edit(doc, to)?;
        append(edit, &place::system::FLEET_PRESENCE, &[fleet])?;
        for (place, here) in &carried {
            append(edit, place, here)?;
        }
        append(edit, &place::system::SHIP_COLONIES, &colonies)?;
    }
    plan.stale(Subject::System(to));

    let name = named_fleet(&found.node, found.src, fleet);
    let system = named(&s.graph, to);
    let moved = match (stays, from == to) {
        (true, _) => Message::new("ops.parked_fleet")
            .arg("fleet", name)
            .arg("system", system),
        (false, true) => Message::new("ops.moved_fleet_in_system")
            .arg("fleet", name)
            .arg("system", system)
            .arg("from", polar(point))
            .arg("to", polar(at)),
        (false, false) if leaves => Message::new("ops.moved_fleet")
            .arg("fleet", name)
            .arg("from", named(&s.graph, from))
            .arg("to", system),
        (false, false) => Message::new("ops.moved_fleet_from_hyperspace")
            .arg("fleet", name)
            .arg("to", system),
    };
    Ok(match body {
        Some(body) => Message::new("ops.in_orbit_of")
            .arg("edit", moved)
            .arg("body", named_planet(s, body)?),
        None => moved,
    })
}

/// Stand `fleet` and its `ships`, which are at the first point, at the second.
fn carry(
    plan: &mut Plan,
    s: &Session,
    fleet: u32,
    ships: &[u32],
    (from, point): Point,
    (to, at): Point,
) -> Result<(), OpError> {
    let step = (at.0 - point.0, at.1 - point.1);
    move_fleet(plan, s, fleet, [from, to], Some(step))?;
    if from == NULL_ID {
        leave_hyperspace(plan, s, fleet, ships, to)?;
    }
    Ok(())
}

/// Bring each of `fleets` back from the astral rift it was exploring, as [`come_back`] does, and
/// list those that come out in one system there together.
pub(crate) fn bring_back(
    plan: &mut Plan,
    s: &Session,
    fleets: &[u32],
    but: Option<u32>,
) -> Result<(), OpError> {
    let mut joining: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for &fleet in fleets {
        if let Some(to) = come_back(plan, s, fleet, but)? {
            joining.entry(to).or_default().push(fleet);
        }
    }
    for (to, mut fleets) in joining {
        let present = present_fleets(s, to)?;
        fleets.retain(|fleet| !present.contains(fleet));
        append(
            plan.edit(&s.doc, to)?,
            &place::system::FLEET_PRESENCE,
            &fleets,
        )?;
        plan.stale(Subject::System(to));
    }
    Ok(())
}

/// Bring fleet `fleet` back from the astral rift it was exploring, which keeps a fleet missing
/// in action until 9999: idle at the point it went missing from, else at its owner's capital,
/// else at the centre of the system nearest to where it is missing. None is in system `but`,
/// which a caller deletes. Returns the system, whose `fleet_presence` is the caller's, or `None`
/// for a fleet that is not missing, which stays where it is.
fn come_back(
    plan: &mut Plan,
    s: &Session,
    fleet: u32,
    but: Option<u32>,
) -> Result<Option<u32>, OpError> {
    let doc = &s.doc;
    let Some(found) = live(doc, SavedTable::Fleet, fleet)? else {
        return Ok(None);
    };
    let Some((NULL_ID, Some(point))) = position(doc, fleet) else {
        return Ok(None);
    };
    let stands =
        |&(system, _): &Point| s.graph.systems.contains_key(&system) && Some(system) != but;
    let left = found
        .node
        .find(keys::MIA_FROM, found.src)
        .and_then(|from| place_at(from, found.src))
        .filter(stands);
    let place = match left {
        Some(place) => Some(place),
        None => match fleet_owners(s, &[fleet])?.get(&fleet) {
            Some(&owner) => capital(doc, owner)?.filter(stands),
            None => None,
        },
    };
    let nearest = || Some((nearest_system(s, point, but)?, (0.0, 0.0)));
    let Some((to, at)) = place.or_else(nearest) else {
        return Ok(None);
    };
    let ships = some_ids(&found.node, keys::SHIPS, found.src);
    carry(plan, s, fleet, &ships, (NULL_ID, point), (to, at))?;
    let edit = plan.edit_record(doc, found.anchor)?;
    park(edit, None)?;
    // Every fleet has it but one missing in action.
    let block = fleet_kind_block(doc);
    let missing = found.node.find(block, found.src);
    if missing.is_some_and(|block| block.find(keys::MIA, found.src).is_some()) {
        place::insert_key(edit, &[block], &place::fleet::VALID_FOR_COMBAT, |_| {
            format!("{}=yes", keys::VALID_FOR_COMBAT)
        })?;
    }
    Ok(Some(to))
}

/// The system and point the coordinate block `at` names.
fn place_at(at: &Node, src: &[u8]) -> Option<Point> {
    let axis = |key| read::scalar_f64(at, key, src);
    let point = (axis(keys::X)?, axis(keys::Y)?);
    Some((some_id(at, keys::ORIGIN, src)?, point))
}

/// The system closest to the point `at` of the galaxy, the lower id on a tie, and not `but`.
fn nearest_system(s: &Session, at: (f64, f64), but: Option<u32>) -> Option<u32> {
    let systems = s.graph.systems.values();
    let systems = systems.filter(|to| to.knows_place() && Some(to.id) != but);
    systems
        .map(|to| ((to.x - at.0).hypot(to.y - at.1), to.id))
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
        .map(|(_, id)| id)
}

/// The system and point of the planet or the arkship the capital of country `country` is on;
/// `None` for a country with no capital, or one whose arkship is between systems.
fn capital(doc: &Document, country: u32) -> Result<Option<Point>, OpError> {
    let Some(country) = live(doc, SavedTable::Country, country)? else {
        return Ok(None);
    };
    let on =
        some_id(&country.node, keys::CAPITAL, country.src).and_then(|colony| carrier(doc, colony));
    let Some((kind, id)) = on else {
        return Ok(None);
    };
    let (node, src) = if kind == keys::PLANET {
        planet_entity(doc, id)?
    } else if let Some(ship) = live(doc, SavedTable::Ship, id)? {
        (ship.node, ship.src)
    } else {
        return Ok(None);
    };
    Ok(node
        .find(keys::COORDINATE, src)
        .and_then(|at| place_at(at, src)))
}

/// Give the fleet the shape of an idle one: `move_idle`, no path, target, order, patrol or
/// return from hyperspace, and `body` as what it orbits. Returns whether any of it changed.
fn park(edit: &mut Edit, body: Option<u32>) -> Result<bool, OpError> {
    let before = edit.splices.len();
    let fleet = edit.entity()?.clone();
    for key in [
        keys::CURRENT_ORDER,
        keys::ORDER,
        keys::AUTO_MOVEMENT,
        keys::ACTIONS,
        keys::RETURN_DATE,
    ] {
        remove_all(edit, &fleet, key);
    }
    // 4.4 writes what later versions write in `properties` in `settings`.
    for block in [keys::PROPERTIES, keys::SETTINGS] {
        if let Some(block) = fleet.find(block, &edit.buf).cloned() {
            remove_all(edit, &block, keys::ACTION_INITIALIZED);
            remove_all(edit, &block, keys::MIA);
        }
    }
    if let Some(mia) = fleet.find(keys::MIA_FROM, &edit.buf) {
        nowhere(edit, mia);
    }
    let find = |edit: &Edit, key: &'static str| {
        fleet
            .find(keys::MOVEMENT_MANAGER, &edit.buf)
            .and_then(|movement| movement.find(key, &edit.buf))
            .cloned()
            .ok_or_else(|| edit.parse_error(0, format!("missing movement_manager.{key}")))
    };
    let target = find(edit, keys::TARGET)?;
    match (target.children(), target.find(keys::COORDINATE, &edit.buf)) {
        ([_], Some(coordinate)) => nowhere(edit, coordinate),
        _ => {
            let here = find(edit, keys::COORDINATE)?;
            let randomized = here.find(keys::RANDOMIZED, &edit.buf).is_some();
            let mut w = Lines::new(&edit.indent(target.span().start));
            w.open(0, keys::TARGET);
            w.open(1, keys::COORDINATE);
            w.pair(2, keys::X, "0");
            w.pair(2, keys::Y, "0");
            w.pair(2, keys::ORIGIN, &NULL_ID.to_string());
            if randomized {
                w.pair(2, keys::RANDOMIZED, "no");
            }
            w.close(1);
            w.close(0);
            replace(edit, &target, w);
        }
    }
    let target_coordinate = find(edit, keys::TARGET_COORDINATE)?;
    nowhere(edit, &target_coordinate);
    let state = find(edit, keys::STATE)?;
    set(edit, &state, IDLE);
    let path = find(edit, keys::PATH)?;
    for step in path.children() {
        if step.key_str(&edit.buf) != Some(keys::DATE) {
            edit.bytes().remove_statement(step.span());
        }
    }
    orbit(edit, &find(edit, keys::ORBIT)?, body);
    Ok(edit.splices.len() > before)
}

/// Take fleet `fleet`'s order away: it stands idle where it is, in the orbit it was in. One
/// between systems has nowhere to stand, so it loses the order alone and comes out where it was
/// going.
pub(crate) fn stand_down(plan: &mut Plan, doc: &Document, fleet: u32) -> Result<(), OpError> {
    let Some(found) = live(doc, SavedTable::Fleet, fleet)? else {
        return Ok(());
    };
    let edit = plan.edit_record(doc, found.anchor)?;
    match position(doc, fleet) {
        Some((system, _)) if system != NULL_ID => {
            park(edit, orbited_planet(doc, fleet))?;
        }
        _ => remove_all(edit, &found.node, keys::CURRENT_ORDER),
    }
    Ok(())
}

/// Have fleet `fleet` orbit nothing, where it stands.
pub(crate) fn leave_orbit(plan: &mut Plan, doc: &Document, fleet: u32) -> Result<(), OpError> {
    let Some(found) = live(doc, SavedTable::Fleet, fleet)? else {
        return Ok(());
    };
    let held = found
        .node
        .find(keys::MOVEMENT_MANAGER, found.src)
        .and_then(|movement| movement.find(keys::ORBIT, found.src));
    if let Some(held) = held {
        orbit(plan.edit_record(doc, found.anchor)?, held, None);
    }
    Ok(())
}

/// Make `orbit`, a fleet's `movement_manager.orbit`, name planet `body`, or nothing.
fn orbit(edit: &mut Edit, orbit: &Node, body: Option<u32>) {
    let planet = orbit
        .find(keys::ORBITABLE, &edit.buf)
        .and_then(|orbitable| orbitable.find(keys::PLANET, &edit.buf));
    match (body, planet) {
        (None, _) => {
            for child in orbit.children() {
                edit.bytes().remove_statement(child.span());
            }
        }
        (Some(body), Some(planet)) => set(edit, planet, &body.to_string()),
        (Some(body), None) => {
            let mut w = Lines::new(&edit.indent(orbit.span().start));
            w.open(0, keys::ORBIT);
            w.open(1, keys::ORBITABLE);
            w.pair(2, keys::PLANET, &body.to_string());
            w.close(1);
            w.pair(1, keys::INDEX, "0");
            w.close(0);
            replace(edit, orbit, w);
        }
    }
}

/// Make the coordinates of a fleet and its ships, which stood in the galaxy's frame, a
/// system's: [`move_fleet`] has moved them, and this drops the height they had there. The
/// fleet's `combat.coordinate`, left at the system it went missing from, goes to `to`.
fn leave_hyperspace(
    plan: &mut Plan,
    s: &Session,
    fleet: u32,
    ships: &[u32],
    to: u32,
) -> Result<(), OpError> {
    let doc = &s.doc;
    if let Some(found) = live(doc, SavedTable::Fleet, fleet)? {
        let edit = plan.edit_record(doc, found.anchor)?;
        level(edit, &[keys::MOVEMENT_MANAGER, keys::COORDINATE])?;
        let combat = found
            .node
            .find(keys::COMBAT, found.src)
            .and_then(|combat| combat.find(keys::COORDINATE, found.src));
        if let Some(combat) = combat {
            let origin = read::scalar_u32(combat, keys::ORIGIN, found.src);
            for (key, value) in [(keys::X, "0"), (keys::Y, "0")] {
                if let Some(axis) = combat.find(key, found.src) {
                    set(edit, axis, value);
                }
            }
            if origin != Some(NULL_ID)
                && let Some(origin) = combat.find(keys::ORIGIN, found.src)
            {
                set(edit, origin, &to.to_string());
            }
        }
    }
    for &ship in ships {
        if let Some(found) = live(doc, SavedTable::Ship, ship)? {
            let edit = plan.edit_record(doc, found.anchor)?;
            level(edit, &[keys::COORDINATE])?;
            level(edit, &[keys::TARGET_COORDINATE])?;
        }
    }
    Ok(())
}

/// Take the galaxy's `visual_height` and `randomized=yes` off the coordinate at `path`.
fn level(edit: &mut Edit, path: &[&str]) -> Result<(), OpError> {
    let mut node = Some(edit.entity()?);
    for key in path {
        node = node.and_then(|node| node.find(key, &edit.buf));
    }
    if let Some(node) = node.cloned() {
        unscattered(edit, &node);
    }
    Ok(())
}

fn unscattered(edit: &mut Edit, coordinate: &Node) {
    remove_all(edit, coordinate, keys::VISUAL_HEIGHT);
    if let Some(randomized) = coordinate.find(keys::RANDOMIZED, &edit.buf) {
        set(edit, randomized, "no");
    }
}

/// Make `coordinate` the one the game writes for no place: the centre of no system.
fn nowhere(edit: &mut Edit, coordinate: &Node) {
    let null = NULL_ID.to_string();
    for (key, value) in [(keys::X, "0"), (keys::Y, "0"), (keys::ORIGIN, &null)] {
        if let Some(scalar) = coordinate.find(key, &edit.buf) {
            set(edit, scalar, value);
        }
    }
    unscattered(edit, coordinate);
}

/// Write `value` over the scalar `node` when it holds another.
fn set(edit: &mut Edit, node: &Node, value: &str) {
    if let Some(span) = node.scalar_span().filter(|&span| edit.text(span) != value) {
        edit.replace_span(span, value);
    }
}

fn remove_all(edit: &mut Edit, block: &Node, key: &str) {
    let spans: Vec<_> = block.find_all(key, &edit.buf).map(Node::span).collect();
    for span in spans {
        edit.bytes().remove_statement(span);
    }
}

fn replace(edit: &mut Edit, statement: &Node, lines: Lines) {
    let span = statement.span();
    let text = inline(&edit.indent(span.start), &lines.into_bytes());
    edit.bytes().replace_statement(span, &text);
}
