//! `RemoveSystem` and `RemoveSystems` on a save, for the systems [`super::add_system`]
//! wrote since the file was opened; a system the file held when it was opened is refused.
//!
//! What the add wrote comes out again: the `galactic_object` entry, each body's entry and
//! its deposits' entries, where a tombstone's slot gets the tombstone back and an appended
//! slot below the end of its table becomes a tombstone, the lanes on
//! the other ends, the nebula member lines, the count of a capped layout, the name taken
//! from the pool of unused star or black hole names and the asteroids' names taken from the pool of
//! asteroid names. `last_created_system` goes down by one per system removed, and back to
//! what the file held once no added system is left. Every system
//! added after the first one removed takes the id below its own for each removed before
//! it, so the ids stay dense: its entry's key, its bodies' `coordinate.origin`, the origin
//! of the fleets it lists in `fleet_presence` and of their ships, of the orbit lines it lists
//! about its bodies, the lanes and the nebula member lines naming it, the nebula cloud it
//! lists and a country's `visited_objects`. Planet and deposit ids do not change. A removed
//! system's orbit lines go too, and so do its id in `visited_objects` and its bodies' in
//! `surveyed_deposit_holders`. Its nebula cloud gives its slot back. A system with a
//! wormhole pair is refused, whether it would be removed or renumbered.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::as_u32;
use crate::document::Document;
use crate::emit::DEFAULT_SYSTEM_HEIGHT;
use crate::entity::views::EntityKind;
use crate::format::save::alloc::{self, SlotTable};
use crate::format::save::galaxy::bypasses::natural_wormholes;
use crate::format::save::read_spec::{bodies, spec_of};
use crate::format::save::write::asteroid_names::{self, Pool};
use crate::format::save::write::fleets::{move_fleet, present_fleets};
use crate::format::save::write::footprint::{Footprints, is_bare};
use crate::format::save::write::initializer_counter::{self, counted};
use crate::format::save::write::lanes::{remove_entries, retarget_entries};
use crate::format::save::write::name_pool::{self, SYSTEM_POOLS};
use crate::format::save::write::orbital_lines::{remove_lines, renumber_lines};
use crate::format::save::write::{surveys, visited};
use crate::format::save::{check_version, entity, system_statement};
use crate::keys;
use crate::message::MessageArg;
use crate::message::{Message, MessageList};
use crate::ops::rules::{each_once, named, systems, with_clauses};
use crate::ops::{
    AddedKind, LaneLength, NebulaFootprint, Op, OpError, Plan, Planned, Subject, SystemHeight,
};
use crate::overlay::Anchor;
use crate::projections::galaxy::lane_length;
use crate::projections::read;
use crate::session::Session;

/// A reused slot gets its tombstone back, the name returns to the pool of unused star or black hole
/// names the add took it from, and `last_created_system` goes down, or back to what the file held
/// once no added system is left. Its orbit lines go with it, and a renumbered system's lines about
/// its bodies take its new id as their `origin`. The inverse adds the system again, read back as a
/// spec, at the end of the list, which joins it to the nebula it stands in; then its bridges, the
/// lane lengths that are not `floor(distance)`, its nebula footprint and its height are put back.
/// The bytes come back exactly only for the last system added, with nothing written to its
/// neighbours since. A lane's entry on the other end comes back last in that system's list. A
/// system taken from among the added ones comes back at the next id, its bodies and deposits one
/// generation on in the slots they had. A lane whose two ends disagreed comes back with one length.
/// Undo through history is byte-exact either way.
pub(crate) fn plan_remove(plan: &mut Plan, s: &Session, ids: &[u32]) -> Result<Planned, OpError> {
    each_once(ids, |&id| id)?;
    for &id in ids {
        check_added(s, id)?;
        check_own_bodies(s, id)?;
        check_outpost(s, id)?;
        check_own_fleets(s, id)?;
    }
    let removed: BTreeSet<u32> = ids.iter().copied().collect();
    let counter = alloc::system_counter(&s.doc)?;
    let renumber = renumbering(s, &removed, counter.last)?;
    check_wormholes(s, removed.iter().chain(renumber.keys()))?;
    let inverse = restoring(s, &removed, &renumber)?;
    let description = describe(s, &removed, &renumber);

    for &id in &removed {
        remove_lines(plan, &s.doc, id, None)?;
    }
    erase_systems(plan, &s.doc, &removed)?;
    for &id in &removed {
        plan.renumber(id, None);
    }
    for (&old, &new) in &renumber {
        plan.renumber(old, Some(new));
        renumber_lines(plan, &s.doc, old, new)?;
        for planet in bodies(&s.doc, old)? {
            plan.edit_planet(&s.doc, planet, new)?
                .set_scalar(&[keys::COORDINATE, keys::ORIGIN], new.to_string())?;
        }
        for fleet in present_fleets(s, old)? {
            move_fleet(plan, s, fleet, [old, new], None)?;
        }
    }
    rewrite_lanes(plan, s, &removed, &renumber)?;
    rewrite_members(plan, s, &removed, &renumber)?;
    rewrite_clouds(plan, s, &removed, &renumber)?;
    visited::renumber(plan, &s.doc, &removed, &renumber)?;
    let none_left = s.doc.added().entries(EntityKind::System).count() == removed.len();
    let last = if none_left {
        counter.loaded(&s.doc)
    } else {
        counter
            .last
            .checked_sub(as_u32(removed.len()))
            .ok_or(OpError::SystemIdsNotDense {
                last: counter.last,
                count: alloc::system_count(&s.doc),
            })?
    };
    counter.set(plan, &s.doc, last)?;
    uncount(plan, s, &removed)?;
    return_names(plan, s, &removed)?;
    return_asteroid_names(plan, s, &removed)?;
    Ok(Planned {
        description,
        inverse,
    })
}

pub(crate) fn check_added(s: &Session, id: u32) -> Result<(), OpError> {
    if s.doc.added().get(EntityKind::System, id).is_some() {
        Ok(())
    } else if s.graph.systems.contains_key(&id) {
        Err(OpError::NotAdded {
            kind: AddedKind::System,
            id,
        })
    } else {
        Err(OpError::UnknownSystem(id))
    }
}

/// Refuse a system that lists a planet the save held when it was opened: removing the
/// system would leave that planet in no system.
fn check_own_bodies(s: &Session, id: u32) -> Result<(), OpError> {
    let held = bodies(&s.doc, id)?
        .into_iter()
        .find(|&planet| s.doc.added().get(EntityKind::Planet, planet).is_none());
    match held {
        Some(planet) => Err(OpError::HoldsBody {
            system: id,
            body: planet,
        }),
        None => Ok(()),
    }
}

/// Refuse a system an empire's outpost holds: its fleet orbits the star, which would be gone,
/// wherever that fleet has been moved to.
pub(crate) fn check_outpost(s: &Session, id: u32) -> Result<(), OpError> {
    let first = s.graph.systems.get(&id).and_then(|s| s.first_starbase);
    match first.is_some_and(|starbase| s.graph.owners.stations.contains_key(&starbase)) {
        true => Err(OpError::HoldsOutpost(named(&s.graph, id))),
        false => Ok(()),
    }
}

/// Refuse a system a fleet of the save stands in: removing the system would leave that fleet
/// in no system.
fn check_own_fleets(s: &Session, id: u32) -> Result<(), OpError> {
    match present_fleets(s, id)?.first() {
        Some(&fleet) => Err(OpError::HoldsFleet { system: id, fleet }),
        None => Ok(()),
    }
}

/// Refuse a system with a natural wormhole among `ids`, the systems a removal takes out or
/// renumbers: its entry would name a system that is gone, or another one.
fn check_wormholes<'a>(s: &Session, ids: impl Iterator<Item = &'a u32>) -> Result<(), OpError> {
    let standing = natural_wormholes(&s.doc, &s.graph.systems)?;
    for &id in ids {
        if standing.iter().any(|wormhole| wormhole.system == id) {
            return Err(OpError::HoldsWormhole(id));
        }
    }
    Ok(())
}

/// The id each system after the first removed one takes, refused unless every one of them
/// is a system an op added: the ones the file held come first, so that cannot happen while
/// the ids are dense.
fn renumbering(
    s: &Session,
    removed: &BTreeSet<u32>,
    last: u32,
) -> Result<BTreeMap<u32, u32>, OpError> {
    let not_dense = || OpError::SystemIdsNotDense {
        last,
        count: alloc::system_count(&s.doc),
    };
    let (Some(&first), Some(&highest)) = (removed.first(), removed.last()) else {
        return Ok(BTreeMap::new());
    };
    if highest > last {
        return Err(not_dense());
    }
    let mut renumber = BTreeMap::new();
    let mut gone = 0;
    for id in first..=last {
        if removed.contains(&id) {
            gone += 1;
        } else if s.doc.added().get(EntityKind::System, id).is_some() {
            renumber.insert(id, id - gone);
        } else {
            return Err(not_dense());
        }
    }
    Ok(renumber)
}

/// Take out each system's entry and its bodies' and their deposits' entries.
fn erase_systems(plan: &mut Plan, doc: &Document, ids: &BTreeSet<u32>) -> Result<(), OpError> {
    erase_bodies(plan, doc, ids)?;
    for &id in ids {
        let anchor = system_statement(doc, id).ok_or(OpError::UnknownSystem(id))?;
        plan.erase(doc, Subject::System(id), anchor)?;
    }
    Ok(())
}

/// Take out the entries of each system's bodies an op added, and their deposits'.
pub(crate) fn erase_bodies(
    plan: &mut Plan,
    doc: &Document,
    ids: &BTreeSet<u32>,
) -> Result<(), OpError> {
    let mut planets = SlotTable::planets(doc)?;
    let mut deposits: Option<SlotTable> = None;
    let mut freed = Vec::new();
    for &id in ids {
        for planet in bodies(doc, id)? {
            let Some(slot) = doc.added().get(EntityKind::Planet, planet) else {
                continue;
            };
            let subject = Subject::Planet {
                id: planet,
                system: id,
            };
            let (node, src) = entity(doc, subject, slot)?;
            for deposit in read::ids(&node, keys::DEPOSITS, src) {
                if let Some(held) = doc.added().get(EntityKind::Deposit, deposit) {
                    let table = match &mut deposits {
                        Some(table) => table,
                        None => deposits.insert(SlotTable::deposits(doc)?),
                    };
                    table.free(plan, doc, Subject::Record(held), deposit, held)?;
                }
            }
            planets.free(plan, doc, subject, planet, slot)?;
            freed.push(planet);
        }
    }
    surveys::forget(plan, doc, &freed)?;
    planets.settle(plan, doc)?;
    if let Some(deposits) = deposits {
        deposits.settle(plan, doc)?;
    }
    Ok(())
}

/// Every surviving system's lanes: an entry to a removed system goes, and one to a
/// renumbered system names its new id. A renumbered system's own key changes too.
pub(crate) fn rewrite_lanes(
    plan: &mut Plan,
    s: &Session,
    removed: &BTreeSet<u32>,
    renumber: &BTreeMap<u32, u32>,
) -> Result<(), OpError> {
    for &id in &s.graph.order {
        if removed.contains(&id) {
            continue;
        }
        let Some(system) = s.graph.systems.get(&id) else {
            continue;
        };
        let cut: Vec<u32> = system
            .lanes
            .iter()
            .map(|lane| lane.to)
            .filter(|to| removed.contains(to))
            .collect();
        let retarget = system.lanes.iter().any(|l| renumber.contains_key(&l.to));
        let new = renumber.get(&id).copied();
        if cut.is_empty() && !retarget && new.is_none() {
            continue;
        }
        let edit = plan.edit(&s.doc, id)?;
        if !cut.is_empty() {
            remove_entries(edit, &cut)?;
        }
        if retarget {
            retarget_entries(edit, renumber)?;
        }
        if let Some(new) = new {
            let key = edit
                .entity()?
                .key
                .ok_or_else(|| edit.parse_error(0, "the system has no key"))?;
            edit.replace_span(key, new.to_string());
        }
    }
    Ok(())
}

/// Every nebula's member lines: a removed system's goes, and a renumbered one's names its
/// new id, which keeps the list ascending.
fn rewrite_members(
    plan: &mut Plan,
    s: &Session,
    removed: &BTreeSet<u32>,
    renumber: &BTreeMap<u32, u32>,
) -> Result<(), OpError> {
    for (index, nebula) in s.graph.nebulae.iter().enumerate() {
        let named = |id: &u32| removed.contains(id) || renumber.contains_key(id);
        if !nebula.systems.iter().any(named) {
            continue;
        }
        let edit = plan.edit_nebula(&s.doc, index)?;
        let mut cut = Vec::new();
        let mut splices = Vec::new();
        for member in edit.entity()?.find_all(keys::GALACTIC_OBJECT, &edit.buf) {
            let (Some(span), Some(id)) = (
                member.scalar_span(),
                member
                    .scalar_str(&edit.buf)
                    .and_then(|t| t.parse::<u32>().ok()),
            ) else {
                continue;
            };
            if removed.contains(&id) {
                cut.push(member.span());
            } else if let Some(new) = renumber.get(&id) {
                splices.push((span, *new));
            }
        }
        for &span in &cut {
            edit.require_alone_on_line(span, "member line")?;
        }
        for span in cut {
            edit.bytes().remove_lines(span);
        }
        for (span, new) in splices {
            edit.replace_span(span, new.to_string());
        }
    }
    Ok(())
}

/// Give back the nebula cloud of each removed system, and point a renumbered system's at
/// its new id.
fn rewrite_clouds(
    plan: &mut Plan,
    s: &Session,
    removed: &BTreeSet<u32>,
    renumber: &BTreeMap<u32, u32>,
) -> Result<(), OpError> {
    if check_version(&s.doc).is_err() {
        return Ok(());
    }
    let mut footprints = Footprints::new(&s.doc, &s.graph);
    for &id in removed {
        if let Some((cloud, at)) = footprints.read(id)?.cloud() {
            footprints.release(plan, cloud, at)?;
        }
    }
    for (&old, &new) in renumber {
        if let Some((_, at)) = footprints.read(old)?.cloud() {
            footprints.renumber(plan, at, new)?;
        }
    }
    footprints.finish(plan)
}

/// Take one off the count of each removed system's layout that its add counted.
pub(crate) fn uncount(
    plan: &mut Plan,
    s: &Session,
    removed: &BTreeSet<u32>,
) -> Result<(), OpError> {
    let mut changes: BTreeMap<&str, i64> = BTreeMap::new();
    for id in removed {
        let Some(system) = s.graph.systems.get(id) else {
            continue;
        };
        if counted(&s.doc, &system.initializer) {
            *changes.entry(system.initializer.as_str()).or_default() -= 1;
        }
    }
    initializer_counter::count(plan, &s.doc, &changes)
}

/// Put a removed system's name back in the pool of unused star or black hole names its
/// add took it from. Adds take the pools' entries for a name first to last, so of the
/// entries taken, as many stay taken as systems of that name stay, and the rest come back,
/// last first, as the bytes they were loaded as.
fn return_names(plan: &mut Plan, s: &Session, removed: &BTreeSet<u32>) -> Result<(), OpError> {
    let name = |id: &u32| {
        s.graph
            .systems
            .get(id)
            .map(|system| system.name.key.as_str())
    };
    let names: BTreeSet<&str> = removed.iter().filter_map(name).collect();
    let leaving: Vec<u32> = removed.iter().copied().collect();
    for pooled in names {
        let staying = name_pool::holders(s, pooled, &leaving);
        name_pool::give_back(plan, &s.doc, SYSTEM_POOLS, pooled, staying)?;
    }
    Ok(())
}

/// Put a removed asteroid's name back in its prefix's block when its add took it from
/// there, as [`return_names`] does for a star name: of the entries taken for a name, as
/// many stay taken as the asteroids an add wrote that stay hold it.
pub(crate) fn return_asteroid_names(
    plan: &mut Plan,
    s: &Session,
    removed: &BTreeSet<u32>,
) -> Result<(), OpError> {
    let mut leaving_planets = BTreeSet::new();
    for &id in removed {
        leaving_planets.extend(bodies(&s.doc, id)?);
    }
    return_asteroid_names_of(plan, s, &leaving_planets)
}

/// [`return_asteroid_names`] for the planets `leaving_planets` names, whatever their systems.
pub(crate) fn return_asteroid_names_of(
    plan: &mut Plan,
    s: &Session,
    leaving_planets: &BTreeSet<u32>,
) -> Result<(), OpError> {
    let mut leaving = BTreeSet::new();
    let mut staying: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (planet, slot) in s.doc.added().entries(EntityKind::Planet) {
        let Ok((node, src)) = entity(&s.doc, Subject::Record(slot), slot) else {
            continue;
        };
        let name = read::name(&node, src);
        let Some((prefix, suffix)) = asteroid_names::parts(&name) else {
            continue;
        };
        let held = (prefix.to_owned(), suffix.to_owned());
        if leaving_planets.contains(&planet) {
            leaving.insert(held);
        } else {
            *staying.entry(held).or_default() += 1;
        }
    }
    if leaving.is_empty() {
        return Ok(());
    }
    let pool = Pool::read(&s.doc);
    let src = s.doc.original();
    for held in leaving {
        let taken: Vec<Anchor> = pool
            .entries(&held.0, &held.1, src)
            .into_iter()
            .filter(|&entry| s.doc.overlay().removed(entry, src))
            .collect();
        let keep = staying.get(&held).copied().unwrap_or(0);
        name_pool::put_back(plan, &s.doc, taken.iter().skip(keep))?;
    }
    Ok(())
}

fn describe(s: &Session, removed: &BTreeSet<u32>, renumber: &BTreeMap<u32, u32>) -> Message {
    let ids: Vec<u32> = removed.iter().copied().collect();
    let what: MessageArg = match ids.as_slice() {
        &[id] => named(&s.graph, id).into(),
        ids => Message::new("ops.systems_by_id")
            .arg("systems", systems(ids.len()))
            .arg(
                "ids",
                MessageList::comma(ids.iter().map(|id| format!("#{id}"))),
            )
            .into(),
    };
    let removed = Message::new("ops.removed_with_lanes")
        .arg("what", what)
        .arg(
            "lanes",
            Message::new("counts.lane").count(lane_count(s, removed)),
        );
    let renumbered = (!renumber.is_empty()).then(|| {
        let moves = renumber.iter().map(|(old, new)| {
            Message::new("ops.renumbered_to")
                .arg("old", old.to_string())
                .arg("new", new.to_string())
        });
        Message::new("ops.clause.renumbered").arg("what", MessageList::comma(moves))
    });
    with_clauses(removed, renumbered)
}

/// How many lanes the systems `ids` list, one between two of them counted once.
pub(crate) fn lane_count(s: &Session, ids: &BTreeSet<u32>) -> usize {
    let lanes: BTreeSet<(u32, u32)> = ids
        .iter()
        .filter_map(|id| s.graph.systems.get(id))
        .flat_map(|system| {
            system
                .lanes
                .iter()
                .map(move |lane| (system.id.min(lane.to), system.id.max(lane.to)))
        })
        .collect();
    lanes.len()
}

/// The op that adds the removed systems back: each read back as a spec, in id order, at
/// the ids that then follow the last one, with its lanes to the systems that stay (at
/// their new ids) and to the ones re-added before it. The spec's lanes run up to the
/// first bridge, and an `AddLanes` after the add writes the rest in order, bridges
/// included. A `SetLaneLengths` puts back each length that is not `floor(distance)`, a
/// `SetNebulaFootprints` each footprint, the join the add makes aside, and a
/// `SetSystemHeights` each height other than the one a spawned system is written with.
/// What this leaves different from the bytes removed is listed on [`Op::RemoveSystem`].
fn restoring(
    s: &Session,
    removed: &BTreeSet<u32>,
    renumber: &BTreeMap<u32, u32>,
) -> Result<Op, OpError> {
    let staying = as_u32(alloc::system_count(&s.doc) - removed.len());
    let readded: HashMap<u32, u32> = removed
        .iter()
        .enumerate()
        .map(|(i, &id)| (id, staying + as_u32(i)))
        .collect();
    let mut footprints = check_version(&s.doc)
        .is_ok()
        .then(|| Footprints::new(&s.doc, &s.graph));
    let mut ops = Vec::with_capacity(removed.len());
    let mut lengths = Vec::new();
    let mut dressed = Vec::new();
    let mut heights = Vec::new();
    for &id in removed {
        let system = s.graph.systems.get(&id).ok_or(OpError::UnknownSystem(id))?;
        let again = readded[&id];
        let mut lanes: Vec<(u32, bool)> = Vec::new();
        for lane in &system.lanes {
            let to = match readded.get(&lane.to) {
                Some(&other) if other < again => other,
                Some(_) => continue,
                None if s.graph.systems.contains_key(&lane.to) => {
                    renumber.get(&lane.to).copied().unwrap_or(lane.to)
                }
                None => continue,
            };
            if lanes.iter().any(|&(seen, _)| seen == to) {
                continue;
            }
            lanes.push((to, lane.bridge));
            let other = &s.graph.systems[&lane.to];
            if lane.length != lane_length(system.position(), other.position()) {
                lengths.push(LaneLength {
                    a: again,
                    b: to,
                    length: lane.length,
                });
            }
        }
        let plain = lanes.iter().take_while(|&&(_, bridge)| !bridge).count();
        let rest = lanes.split_off(plain);
        let spec_lanes = lanes.into_iter().map(|(to, _)| to).collect();
        ops.push(Op::AddSystemFromSpec {
            spec: spec_of(s, id, spec_lanes)?,
        });
        if !rest.is_empty() {
            ops.push(Op::AddLanes {
                from: again,
                to: rest,
            });
        }
        if system.height != Some(DEFAULT_SYSTEM_HEIGHT) {
            heights.push(SystemHeight {
                system: again,
                height: system.height,
            });
        }
        if let Some(footprints) = &mut footprints {
            let footprint = footprints.read(id)?.footprint;
            if !is_bare(&footprint) {
                dressed.push(NebulaFootprint {
                    system: again,
                    ..footprint
                });
            }
        }
    }
    if !lengths.is_empty() {
        ops.push(Op::SetLaneLengths { lanes: lengths });
    }
    if !dressed.is_empty() {
        ops.push(Op::SetNebulaFootprints {
            footprints: dressed,
        });
    }
    if !heights.is_empty() {
        ops.push(Op::SetSystemHeights { heights });
    }
    Ok(match ops.len() {
        1 => ops.remove(0),
        _ => Op::Batch {
            description: Message::new("ops.added").arg("what", systems(removed.len())),
            ops,
        },
    })
}
