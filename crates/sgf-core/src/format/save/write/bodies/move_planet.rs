//! `MoveBodyToSystem`: a save planet and its moons taken from one system into another. The
//! `planet=` lines move between the two `galactic_object` entities, and each body's `coordinate`
//! takes the new `origin`. A moon moved on its own leaves its parent's `moons` and becomes a
//! planet. The colony of each colonised body moves between the two systems' `colonies`, and the
//! station fleet of each body with one moves between their `fleet_presence`, its ships with it. So
//! does each fleet parked in orbit of a moved body or docked at a starbase that moves, and the
//! starbase of an Orbital Ring's fleet between their `starbases`. A megastructure at a moved body
//! goes along, from one system's `megastructures` to the other's, and so does an ambient object at
//! one. The game re-anchors no fleet or megastructure on load. No other fleet moves, but an order
//! to build a megastructure at a moved body takes its new point. The orbit lines drawn about a
//! moved body move with it, and so does a planet's line at its old orbit, as [`super::move_body`]
//! carries one.

use std::collections::BTreeSet;

use crate::emit::coord;
use crate::emit::system::MOON_FLAG;
use crate::format::save::read::bodies::{Stored, frame, frame_bodies};
use crate::format::save::read::body_specs::normalised_set;
use crate::format::save::read::colony::colony_of;
use crate::format::save::read::megastructures::Tied;
use crate::format::save::read::planet_entry::{
    body_is_star, check_segment_stays, label_planet, named_planet_as, star_refused,
};
use crate::format::save::read_spec::bodies as listed;
use crate::format::save::write::bodies::ambient_objects::carry_ambient_objects;
use crate::format::save::write::bodies::belts;
use crate::format::save::write::bodies::move_body::grow;
use crate::format::save::write::bodies::orbital_lines::{carry_lines, list_lines, move_lines};
use crate::format::save::write::bodies::planet_entry::{
    and_its_moons, set_flag, set_moon_of, unlist_moon,
};
use crate::format::save::write::fleets::standing_fleets::{
    Orbiting, carry_build_orders, move_fleets, move_starbases, orbiting, stationed,
};
use crate::format::save::write::id_list::{Emptied, append, list_planets, unlist, unlist_planets};
use crate::format::save::write::map::move_system::splice_coordinate;
use crate::format::save::write::megastructures::carried_rows::{carry_rows, going_with};
use crate::format::save::write::place;
use crate::format::save::{planet_entity, planet_system};
use crate::keys;
use crate::message::Message;
use crate::message::MessageArg;
use crate::ops::rules::bodies::check_placement;
use crate::ops::rules::named;
use crate::ops::rules::{BodyWord, with_parts};
use crate::ops::{Op, OpError, Plan, StarEdit, plan_one};
use crate::projections::geometry::{
    Body, angle_about, descendants, drawn_radius, normalised, point, system_reach,
};
use crate::projections::read;
use crate::session::Session;
use crate::views::{
    OrbitPlacement, PlanetMoveCheck, PlanetMoveTarget, PlanetMoveTargets, PlanetMoveWarning,
    PlanetMoveWarningKind, PlanetRefusal,
};

/// A save planet and its moons taken from their system into system `to`: their `planet=` lines
/// leave the old system and follow the new one's last, and their `origin` becomes `to`. The planet
/// keeps its angle about the centre on an orbit the inner radius offset past the new system's
/// reach, or goes to `at` when given, as `MoveBody` places a body. Its moons keep their places
/// about it, and the new system's `inner_radius` grows as a moved body's does. A moon, or a planet
/// of a companion star, becomes a planet of the new system's centre: it leaves its parent's `moons`
/// and loses `moon_of` and the moon bit. The colony of each colonised body moves between the two
/// systems' `colonies`, and the station fleet of each body with one between their `fleet_presence`,
/// it and its ships taking the new `origin`, their points shifted with the body. So does each fleet
/// parked in orbit of a moved body, with the starbase of an Orbital Ring or a citadel among them,
/// which goes last in the new system's `starbases`, and each fleet docked at such a starbase. The
/// first of the old system's `starbases` owns it and stays, as every other fleet does. A
/// construction ship's order to build a megastructure at a moved body has its `coordinate` carried
/// the same way, and each `megastructures` row tied to one goes from the old system's
/// `megastructures` to the new one's, its point shifted with the body. Refused for a body with a
/// row whose build works on its whole system. Each orbit line drawn about a moved body leaves the
/// old system's `orbital_line` for the new one's, taking `to` as its `origin` and its point shifted
/// with the body. A planet's line at its old orbit about the centre moves to the new system at its
/// new orbit, by `MoveBody`'s rule, the new system's lines standing for the old one's.
pub(crate) fn plan_move(
    plan: &mut Plan,
    s: &Session,
    planet: u32,
    to: u32,
    at: Option<OrbitPlacement>,
) -> Result<Message, OpError> {
    let from = origin(s, planet)?;
    if !s.graph.systems.contains_key(&to) {
        return Err(OpError::UnknownSystem(to));
    }
    if from == to {
        return Err(OpError::refused(
            Message::new("errors.op.already_in_system")
                .arg("body", label_planet(s, planet))
                .arg("system", named(&s.graph, to)),
        ));
    }
    if let Some(at) = at {
        check_placement(at.radius, at.angle)?;
    }
    let Leaving {
        body,
        moon,
        source,
        moons,
        moved,
        colonies,
        stations,
        orbiting: Orbiting { fleets, starbases },
        megastructures,
        ..
    } = leaving(s, planet, from)?;
    if listed(&s.doc, to)?.is_empty() {
        return Err(OpError::NoBodies(named(&s.graph, to)));
    }

    let before = frame_bodies(s, to)?;
    let (orbit, angle) = match at {
        Some(at) => (at.radius, normalised(at.angle)),
        None => {
            let edit = plan.edit(&s.doc, to)?;
            let belt_radii = belts::belt_radii(edit, edit.entity()?);
            let extent = moons
                .iter()
                .filter_map(|&m| source.iter().find(|b| b.id == m))
                .map(|m| drawn_radius(m.at, body.at, Some(m.orbit)))
                .fold(0.0, f64::max);
            let reach = system_reach(&before, &belt_radii);
            let orbit = (reach + s.radii().inner_offset + extent).ceil();
            (orbit, angle_about((0.0, 0.0), body.at))
        }
    };
    let at = point((0.0, 0.0), orbit, angle);
    let step = (at.0 - body.at.0, at.1 - body.at.1);

    unlist_planets(plan.edit(&s.doc, from)?, &moved)?;
    list_planets(plan.edit(&s.doc, to)?, &moved)?;
    unlist(
        plan.edit(&s.doc, from)?,
        keys::COLONIES,
        &colonies,
        Emptied::Drop,
    )?;
    append(plan.edit(&s.doc, to)?, &place::system::COLONIES, &colonies)?;
    let going = [&stations[..], &fleets].concat();
    move_fleets(plan, s, &going, [from, to], step)?;
    let starbases: Vec<u32> = starbases.iter().map(|starbase| starbase.id).collect();
    move_starbases(plan, s, &starbases, [from, to])?;
    let steps: Vec<(u32, (f64, f64))> = moved.iter().map(|&id| (id, step)).collect();
    carry_build_orders(plan, s, [from, to], &steps)?;
    if let Some(parent) = body.parent.filter(|&p| source.iter().any(|b| b.id == p)) {
        unlist_moon(plan.edit_planet(&s.doc, parent, from)?, planet)?;
    }

    let edit = plan.edit_planet(&s.doc, planet, to)?;
    if body.parent.is_some() {
        set_moon_of(edit, None)?;
        set_flag(edit, MOON_FLAG, false)?;
    }
    edit.set_scalar(&[keys::ORBIT], coord(orbit))?;
    splice_coordinate(edit, at.0, at.1)?;
    edit.set_scalar(&[keys::COORDINATE, keys::ORIGIN], to.to_string())?;
    let mut after = before.clone();
    after.push(Body {
        at,
        parent: None,
        ..body
    });
    for &id in &moons {
        let moon = source
            .iter()
            .find(|b| b.id == id)
            .expect("a moon of the frame");
        let moon_at = (moon.at.0 + step.0, moon.at.1 + step.1);
        let edit = plan.edit_planet(&s.doc, id, to)?;
        splice_coordinate(edit, moon_at.0, moon_at.1)?;
        edit.set_scalar(&[keys::COORDINATE, keys::ORIGIN], to.to_string())?;
        after.push(Body {
            at: moon_at,
            ..*moon
        });
    }
    let new_point = |id| after.iter().find(|b| b.id == id).map(|b| b.at);
    carry_rows(plan, s, &megastructures, [from, to], step, new_point)?;
    let about = move_lines(plan, &s.doc, [from, to], &moved, step)?;
    // A moon's line is about the planet it leaves behind.
    let carried = match body.parent {
        None => carry_lines(plan, &s.doc, [from, to], &source, &body, orbit)?,
        Some(_) => Vec::new(),
    };
    list_lines(plan.edit(&s.doc, to)?, &[&about[..], &carried].concat())?;
    carry_ambient_objects(plan, s, [from, to], &steps)?;
    let reach = moved
        .iter()
        .filter_map(|&id| after.iter().find(|b| b.id == id))
        .map(|b| crate::projections::geometry::reach(&after, b))
        .fold(0.0, f64::max);

    let (label, moved) = match moon {
        true => (BodyWord::Moon, Message::new("ops.moved_moon_to_system")),
        false => (BodyWord::Planet, Message::new("ops.moved_planet_to_system")),
    };
    let subject = and_its_moons(named_planet_as(&s.doc, label, planet)?.into(), moons.len());
    let (subject, counted_stations): (MessageArg, _) = match (stations.len(), moons.is_empty()) {
        (0, _) => (subject, None),
        (1, true) => {
            let both = Message::new("ops.and_its_station").arg("subject", subject);
            (both.into(), None)
        }
        (n, _) => (subject, Some(Message::new("counts.station").count(n))),
    };
    let subject: MessageArg = match carried.is_empty() {
        true => subject,
        false => Message::new("ops.subject_with_orbit_line")
            .arg("subject", subject)
            .into(),
    };
    let description = with_parts(
        moved
            .arg("planet", subject)
            .arg("from", named(&s.graph, from))
            .arg("to", named(&s.graph, to))
            .arg("orbit", coord(orbit)),
        [
            counted_stations,
            counted("counts.starbase", starbases.len()),
            counted("counts.fleet", fleets.len() - starbases.len()),
            counted("counts.megastructure", megastructures.len()),
        ]
        .into_iter()
        .flatten()
        .collect(),
    );
    grow(plan, s, to, &before, reach, description)
}

/// `n` of what the message `key` counts, or nothing for none.
fn counted(key: &'static str, n: usize) -> Option<Message> {
    (n > 0).then(|| Message::new(key).count(n))
}

/// Where the planets of `planets` may move together: see [`PlanetMoveTargets`].
pub(crate) fn targets(s: &Session, planets: &[u32]) -> PlanetMoveTargets {
    let planets = normalised_set(s, planets);
    let mut refused = Vec::new();
    let mut sources = Vec::new();
    let mut claims = Vec::new();
    for &planet in &planets {
        let checked = origin(s, planet).and_then(|from| Ok((from, leaving(s, planet, from)?)));
        match checked {
            Ok((from, leaving)) => {
                sources.push(from);
                claims.extend(leaving.claims);
            }
            Err(error) => refused.push(PlanetRefusal {
                planet,
                reason: error.message(),
            }),
        }
    }
    if !refused.is_empty() || planets.is_empty() {
        return PlanetMoveTargets {
            planets,
            refused,
            ..PlanetMoveTargets::default()
        };
    }
    let mut systems: Vec<PlanetMoveTarget> = s
        .graph
        .systems
        .values()
        .filter(|system| !sources.contains(&system.id))
        .filter(|system| listed(&s.doc, system.id).is_ok_and(|bodies| !bodies.is_empty()))
        .map(|system| PlanetMoveTarget {
            system: system.id,
            warnings: handed_over(&claims, system.owner),
        })
        .collect();
    systems.sort_unstable_by_key(|target| target.system);
    PlanetMoveTargets {
        planets,
        systems,
        ..PlanetMoveTargets::default()
    }
}

/// What moving `planets` to system `to` does to who owns what goes along; nothing for a
/// planet that cannot move.
pub(crate) fn warnings(s: &Session, planets: &[u32], to: u32) -> Vec<PlanetMoveWarning> {
    let claims: Vec<Claim> = normalised_set(s, planets)
        .into_iter()
        .filter_map(|planet| leaving(s, planet, origin(s, planet).ok()?).ok())
        .flat_map(|leaving| leaving.claims)
        .collect();
    handed_over(&claims, s.graph.systems.get(&to).and_then(|n| n.owner))
}

/// The claims of `claims` that change hands in a system owned by `holder`. In a system nobody
/// owns only a megastructure does, which loses its owner.
fn handed_over(claims: &[Claim], holder: Option<u32>) -> Vec<PlanetMoveWarning> {
    claims
        .iter()
        .filter(|claim| match holder {
            Some(holder) => claim.owner != holder && claim.occupier != Some(holder),
            None => claim.kind == PlanetMoveWarningKind::Megastructure,
        })
        .map(|claim| PlanetMoveWarning {
            planet: claim.planet,
            kind: claim.kind,
            owner: claim.owner,
            new_owner: holder,
        })
        .collect()
}

/// A moved body's colony, the station through which a country controls it, the starbase in orbit
/// of it, or a country's megastructures at it.
struct Claim {
    planet: u32,
    kind: PlanetMoveWarningKind,
    owner: u32,
    /// The country occupying the colony. In a system of its own the game leaves owner and
    /// occupier as they are.
    occupier: Option<u32>,
}

/// The op that moves `planets` to system `to`, as [`targets`] lists them: the first at
/// `at` when given, the rest each on the next free outer orbit.
pub(crate) fn move_op(
    s: &Session,
    planets: &[u32],
    to: u32,
    at: Option<OrbitPlacement>,
) -> Result<Op, OpError> {
    let mut ops = member_ops(s, planets, to, at)?;
    if ops.len() == 1 {
        return Ok(ops.remove(0));
    }
    Ok(Op::Batch {
        description: Message::new("ops.moved_planets")
            .count(ops.len())
            .arg("system", named(&s.graph, to)),
        ops,
    })
}

/// Why [`move_op`] would be refused, or else what changes hands in `to`.
/// Each member is planned against the session as it stands and the plan dropped: once
/// the set is normalised, no member's refusal depends on the members before it.
pub(crate) fn check(
    s: &Session,
    planets: &[u32],
    to: u32,
    at: Option<OrbitPlacement>,
) -> PlanetMoveCheck {
    let refusal = member_ops(s, planets, to, at).and_then(|ops| {
        ops.iter()
            .try_for_each(|op| plan_one(&mut Plan::new(), s, op).map(drop))
    });
    match refusal {
        Ok(()) => PlanetMoveCheck {
            refusal: None,
            warnings: warnings(s, planets, to),
        },
        Err(e) => PlanetMoveCheck {
            refusal: Some(e.message()),
            warnings: Vec::new(),
        },
    }
}

/// One [`Op::MoveBodyToSystem`] per planet of the normalised set, the first at `at`.
fn member_ops(
    s: &Session,
    planets: &[u32],
    to: u32,
    at: Option<OrbitPlacement>,
) -> Result<Vec<Op>, OpError> {
    let planets = normalised_set(s, planets);
    if planets.is_empty() {
        return Err(OpError::refused(Message::new("errors.op.no_planets")));
    }
    Ok(planets
        .iter()
        .enumerate()
        .map(|(i, &planet)| Op::MoveBodyToSystem {
            body: planet,
            to,
            at: if i == 0 { at } else { None },
        })
        .collect())
}

/// The system planet `planet` stands in.
fn origin(s: &Session, planet: u32) -> Result<u32, OpError> {
    let (node, src) = planet_entity(&s.doc, planet)?;
    planet_system(&node, src, planet)
}

/// A planet that may leave its system, and what goes with it.
struct Leaving {
    body: Body,
    /// It holds the moon bit.
    moon: bool,
    /// The bodies of its system.
    source: Vec<Body>,
    moons: Vec<u32>,
    /// The planet, then its moons.
    moved: Vec<u32>,
    colonies: Vec<u32>,
    stations: Vec<u32>,
    orbiting: Orbiting,
    /// The rows tied to them.
    megastructures: Vec<Tied>,
    claims: Vec<Claim>,
}

/// Check that `planet` may leave system `from`, wherever it goes.
fn leaving(s: &Session, planet: u32, from: u32) -> Result<Leaving, OpError> {
    let stored = frame(s, from)?;
    let source: Vec<Body> = stored.iter().map(|b| b.body).collect();
    let body = *source
        .iter()
        .find(|b| b.id == planet)
        .ok_or(OpError::NotABody {
            body: planet,
            system: from,
        })?;
    let moons = descendants(&source, planet);
    let moon = check_movable(s, &stored, &body, &moons)?;
    let moved: Vec<u32> = std::iter::once(planet)
        .chain(moons.iter().copied())
        .collect();
    let mut colonies = Vec::new();
    let mut stations = Vec::new();
    let mut megastructures = Vec::new();
    let mut claims = Vec::new();
    for &id in &moved {
        let (node, src) = planet_entity(&s.doc, id)?;
        check_segment_stays(&node, src, id)?;
        let going = going_with(s, id, &node, src)?;
        let owners: BTreeSet<u32> = going.iter().filter_map(|tied| tied.owner).collect();
        claims.extend(owners.into_iter().map(|owner| Claim {
            planet: id,
            kind: PlanetMoveWarningKind::Megastructure,
            owner,
            occupier: None,
        }));
        megastructures.extend(going);
        let owner = read::scalar_u32(&node, keys::OWNER, src);
        let controller = read::scalar_u32(&node, keys::CONTROLLER, src);
        let colony = colony_of(&s.doc, &node, src);
        if let (Some(owner), Some(_)) = (owner, colony) {
            claims.push(Claim {
                planet: id,
                kind: PlanetMoveWarningKind::Colony,
                owner,
                occupier: controller.filter(|&controller| controller != owner),
            });
        }
        colonies.extend(colony);
        let station = read::scalar_u32(&node, keys::SHIPCLASS_ORBITAL_STATION, src)
            .filter(|&fleet| stationed(s, fleet, from));
        if let (Some(_), Some(controller)) = (station, controller) {
            claims.push(Claim {
                planet: id,
                kind: PlanetMoveWarningKind::Station,
                owner: controller,
                occupier: None,
            });
        }
        stations.extend(station);
    }
    let orbiting = orbiting(s, from, &moved, &stations)?;
    for starbase in &orbiting.starbases {
        if let Some(owner) = s.graph.starbase_owner(from, starbase.id) {
            claims.push(Claim {
                planet: starbase.body,
                kind: PlanetMoveWarningKind::Station,
                owner,
                occupier: None,
            });
        }
    }
    Ok(Leaving {
        body,
        moon,
        source,
        moons,
        moved,
        colonies,
        stations,
        orbiting,
        megastructures,
        claims,
    })
}

/// Refuse a star: the system's primary, a body of a star's class, or a body others orbit
/// without the moon bit. Returns whether the body is a moon: it orbits a planet, or holds
/// the moon bit and orbits a body the save has lost.
fn check_movable(
    s: &Session,
    stored: &[Stored],
    body: &Body,
    moons: &[u32],
) -> Result<bool, OpError> {
    let (node, src) = planet_entity(&s.doc, body.id)?;
    let refused = || star_refused(&node, src, body.id, StarEdit::Move);
    if body_is_star(s, stored, body.id)? {
        return Err(refused());
    }
    let moon = match body.parent.map(|p| (p, planet_entity(&s.doc, p))) {
        None => false,
        Some((parent, Ok(_))) => !body_is_star(s, stored, parent)?,
        Some((_, Err(_))) => {
            read::scalar_u32(&node, keys::BINARY_FLAGS, src).is_some_and(|f| f & MOON_FLAG != 0)
        }
    };
    for &id in moons {
        let (node, src) = planet_entity(&s.doc, id)?;
        let flags = read::scalar_u32(&node, keys::BINARY_FLAGS, src).unwrap_or(0);
        if flags & MOON_FLAG == 0 {
            return Err(refused());
        }
    }
    Ok(moon)
}
