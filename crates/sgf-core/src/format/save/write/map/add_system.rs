//! `AddSystemFromSpec`: a new `galactic_object` entry with its belts, its bodies in
//! `planets.planet`, their deposits in `deposit`, its lanes on both ends, the system
//! counter raised, a capped layout counted, the name taken out of the pool of unused star
//! or black hole names and each asteroid's out of the pool of asteroid names. A system
//! standing inside a nebula's radius then joins it, with its member line and footprint.
//! The game builds everything else a spawned system has (construction queues, intel,
//! terra incognita) when it loads.

use std::collections::BTreeMap;

use crate::NULL_ID;
use crate::document::Document;
use crate::emit::system::{
    Orbiting, PlanetEntry, SystemEntry, items_and_features, planet_entry, system_entry,
};
use crate::emit::{coord, roman, rounded};
use crate::entity::views::EntityKind;
use crate::format::save::alloc::{self, Slot, SlotTable, TableEnd};
use crate::format::save::read::asteroid_names::Pool;
use crate::format::save::read::dates::day_one;
use crate::format::save::read::initializer_counter::{anchor, counted};
use crate::format::save::spec_checks::check_contents;
use crate::format::save::system_spec::{
    BodyKind, BodySpec, PrimaryName, SpecBody, SpecStar, StarLetter, SystemExtras, SystemSpec,
    polar,
};
use crate::format::save::write::bodies::deposits::write_deposit;
use crate::format::save::write::map::initializer_counter;
use crate::format::save::write::map::lanes::insert_entries;
use crate::format::save::write::map::nebula::{plan_membership, written_literal};
use crate::format::save::write::name_pool::{self, SYSTEM_POOLS};
use crate::format::save::write::shared::write_slot;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::nebula::{Membership, describe_membership, prospective};
use crate::ops::rules::systems::{check_place_known, check_reach};
use crate::ops::rules::{labelled, named, with_clauses};
use crate::ops::{Emitted, OpError, Plan, Subject, SystemMove};
use crate::projections::galaxy::{GalaxyGraph, lane_length, nearest_prospective};
use crate::projections::geometry::{self, SystemRadii, point, system_reach};
use crate::projections::name::{
    MOON_NAME, NameTemplate, PLANET_NAME, format, letter, literal, star_name_keys,
};
use crate::session::Session;

pub(crate) const NAME_VAR: &str = "NAME";
pub(crate) const PARENT_VAR: &str = "PARENT";
pub(crate) const NUMERAL_VAR: &str = "NUMERAL";

/// The system takes `last_created_system + 1`, which must be the number of systems the save holds,
/// and takes that number when the counter holds the null id; planets and deposits take the lowest
/// dead slot of their tables first.
pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    spec: &SystemSpec,
) -> Result<Message, OpError> {
    check_spec(spec)?;
    check_capped(s, spec, None)?;
    let id = alloc::next_system(&s.doc)?;
    let (x, y) = (rounded(spec.x), rounded(spec.y));
    check_place(&s.graph, x, y)?;
    let lanes = lane_lengths(&s.graph, id, x, y, &spec.lanes)?;

    plan.created().systems.push(id);
    let written = write_bodies(plan, s, id, spec)?;
    let mut end = TableEnd::of(&s.doc, EntityKind::System)?;
    let text = system_text(&s.doc, end.indent(), id, (x, y), spec, &written, &lanes)?;
    let text = end.shape(text);
    plan.emit(Emitted::System(id), end.at(), text);
    for &(to, length) in &lanes {
        insert_entries(plan.edit(&s.doc, to)?, &[(id, length, false)])?;
    }

    alloc::system_counter(&s.doc)?.set(plan, &s.doc, id)?;
    count_layout(plan, &s.doc, spec)?;
    name_pool::take(plan, &s.doc, SYSTEM_POOLS, &spec.name)?;

    Ok(add_description(s, id, spec, lanes.len()))
}

/// What an add of `spec` as system `id` with `lanes` lanes says in the undo list, the nebula
/// it joins named: "Added Mura #601 at (-292.2, -137.6) with 7 bodies and 1 lane".
pub(crate) fn add_description(s: &Session, id: u32, spec: &SystemSpec, lanes: usize) -> Message {
    let (x, y) = (rounded(spec.x), rounded(spec.y));
    let joins = nearest_prospective(&prospective(&s.graph), x, y).map(|nebula| Membership {
        system: id,
        nebula,
        joined: true,
    });
    let joins = describe_membership(&s.graph, joins.as_slice(), false);
    let added = Message::new("ops.added_system")
        .arg(
            "system",
            labelled(&s.graph, &spec.name, shown_literal(spec), id),
        )
        .arg("x", coord(x))
        .arg("y", coord(y))
        .arg("bodies", bodies(spec, spec.order().len()))
        .arg("lanes", Message::new("counts.lane").count(lanes));
    with_clauses(added, joins)
}

/// The system's name as its entry holds it.
pub(crate) fn system_name(spec: &SystemSpec) -> NameTemplate {
    match spec.literal {
        true => literal(&spec.name),
        false => NameTemplate::plain(&spec.name),
    }
}

/// Whether a description shows the system's name as it is written.
pub(crate) fn shown_literal(spec: &SystemSpec) -> bool {
    spec.literal || written_literal(&spec.name)
}

/// The second step of an add, once the graph holds the new system: it joins the nebula
/// whose radius it stands in, as a system moved there does. `None` when it stands in none.
pub(crate) fn plan_join(
    plan: &mut Plan,
    s: &Session,
    spec: &SystemSpec,
) -> Result<Option<Message>, OpError> {
    let id = alloc::system_counter(&s.doc)?.last;
    let (x, y) = (rounded(spec.x), rounded(spec.y));
    let joined = plan_membership(plan, s, &[SystemMove { system: id, x, y }], &[])?;
    Ok(describe_membership(&s.graph, &joined, true)
        .into_iter()
        .next())
}

/// What [`write_bodies`] wrote: the planets the system lists, star first, and how far
/// from its star its inner and outer radii lie.
pub(crate) struct Written {
    pub ids: Vec<u32>,
    pub inner_radius: f64,
    pub outer_radius: f64,
}

/// Write the spec's bodies and their deposits as bodies of system `id`, each in the slot
/// its table hands out next, list them among what the op adds, and take their asteroids'
/// names out of the pool.
pub(crate) fn write_bodies(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    spec: &SystemSpec,
) -> Result<Written, OpError> {
    let asteroids = spec
        .order()
        .iter()
        .filter(|(_, body)| body.kind == BodyKind::Asteroid)
        .count();
    let picks = Pool::read(&s.doc).pick(&s.doc, &spec.name, asteroids);
    let names: Vec<NameTemplate> = picks.iter().map(|pick| pick.name.clone()).collect();
    let layout = layout(spec, names);
    let mut planets = SlotTable::planets(&s.doc)?;
    let mut deposits = match layout.iter().any(|b| !b.spec.deposits.is_empty()) {
        true => Some(SlotTable::deposits(&s.doc)?),
        false => None,
    };
    let slots: Vec<Slot> = layout.iter().map(|_| planets.take()).collect();
    let ids: Vec<u32> = slots.iter().map(|slot| slot.id()).collect();
    for (i, placed) in layout.iter().enumerate() {
        let body = Body {
            spec: placed.spec,
            star: placed.star,
            name: &placed.name,
            fixed_name: placed.fixed,
            x: placed.x,
            y: placed.y,
            moon_of: placed.parent.map(|p| Orbiting::new(ids[p], layout[p].star)),
            moons: layout
                .iter()
                .enumerate()
                .filter(|(_, moon)| moon.parent == Some(i))
                .map(|(m, _)| ids[m])
                .collect(),
        };
        write_body(
            plan,
            &s.doc,
            id,
            &body,
            slots[i],
            &mut planets,
            deposits.as_mut(),
        )?;
    }
    plan.created().planets.extend(&ids);
    for entry in picks.iter().filter_map(|pick| pick.entry) {
        plan.erase(&s.doc, Subject::Record(entry), entry)?;
    }
    let inner_radius = worked_radius(s.radii(), &layout);
    Ok(Written {
        ids,
        inner_radius,
        outer_radius: s.radii().outer(inner_radius),
    })
}

/// The inner radius an add gives a system of the bodies `layout`.
fn worked_radius(radii: SystemRadii, layout: &[Placed<'_>]) -> f64 {
    radii.inner_about(layout.iter().map(|b| b.reach).fold(0.0, f64::max))
}

/// Whether `radius` differs from the inner radius an add gives `spec` with the habitats and the kept
/// ring world sections of `extras`, and [`crate::ops::Op::SetInnerRadius`] takes it for the system
/// once they are added.
pub(crate) fn takes_inner_radius(
    s: &Session,
    spec: &SystemSpec,
    extras: &SystemExtras,
    radius: f64,
) -> bool {
    let layout = layout(spec, Vec::new());
    let id = |place: usize| u32::try_from(place).unwrap_or(NULL_ID);
    let mut frame: Vec<geometry::Body> = layout
        .iter()
        .enumerate()
        .map(|(place, body)| geometry::Body {
            id: id(place),
            parent: body.parent.map(id),
            at: (rounded(body.x), rounded(body.y)),
            orbit: rounded(body.spec.orbit),
        })
        .collect();
    let belts: Vec<f64> = (spec.belts.iter())
        .map(|belt| rounded(belt.inner_radius))
        .collect();
    let mut worked = worked_radius(s.radii(), &layout);
    for habitat in &extras.habitats {
        let Some(host) = spec.body_place(habitat.host).map(|host| frame[host]) else {
            continue;
        };
        let (x, y) = point(host.at, habitat.orbit, habitat.angle);
        let body = geometry::Body {
            id: id(frame.len()),
            parent: Some(host.id),
            at: (rounded(x), rounded(y)),
            orbit: rounded(habitat.orbit),
        };
        frame.push(body);
        let reach = geometry::reach(&frame, &body);
        if reach > worked {
            worked = s.radii().inner_about(reach);
        }
    }
    // The add grows the system once for all the sections of a ring.
    let sections = extras.ring_world.iter().flat_map(|ring| &ring.sections);
    let mut farthest = 0.0;
    for section in sections {
        let (x, y) = point((0.0, 0.0), section.orbit, section.angle);
        let body = geometry::Body {
            id: id(frame.len()),
            parent: None,
            at: (rounded(x), rounded(y)),
            orbit: rounded(section.orbit),
        };
        frame.push(body);
        farthest = f64::max(farthest, geometry::reach(&frame, &body));
    }
    if farthest > worked {
        worked = s.radii().inner_about(farthest);
    }
    let least = s
        .radii()
        .inner_floor(system_reach(&frame, &belts), rounded(worked));
    coord(radius) != coord(worked) && radius >= least
}

/// System `id`'s `galactic_object` entry, indented with `indent`, at (`x`, `y`) with
/// the bodies `written` holds and `lanes` as (other end, length).
pub(crate) fn system_text(
    doc: &Document,
    indent: &[u8],
    id: u32,
    (x, y): (f64, f64),
    spec: &SystemSpec,
    written: &Written,
    lanes: &[(u32, u32)],
) -> Result<Vec<u8>, OpError> {
    let flag_date = flag_date(doc, &spec.flags)?;
    let belts = belts(spec);
    Ok(system_entry(
        indent,
        &SystemEntry {
            id,
            x,
            y,
            name: &system_name(spec),
            planets: &written.ids,
            star_class: &spec.star_class,
            lanes,
            belts: &belts,
            flags: &spec.flags,
            flag_date: &flag_date,
            initializer: &spec.initializer,
            inner_radius: written.inner_radius,
            outer_radius: written.outer_radius,
        },
    ))
}

/// The date a spec's star or planet flags `flags` are written with: the save's day one, as
/// the game dates the flags of a generated galaxy. Empty when there are none.
pub(crate) fn flag_date(doc: &Document, flags: &[String]) -> Result<String, OpError> {
    match flags.is_empty() {
        true => Ok(String::new()),
        false => Ok(day_one(doc)),
    }
}

/// The spec's belts as the emitter takes them.
pub(crate) fn belts(spec: &SystemSpec) -> Vec<(&str, f64)> {
    spec.belts
        .iter()
        .map(|belt| (belt.kind.as_str(), belt.inner_radius))
        .collect()
}

/// Refuse a spec whose `capped` differs from that of a system added since the file was
/// opened with the same layout, other than `except`. The core cannot read `max_instances`,
/// so it holds the flag to one value per layout, and a removal can tell from the count
/// alone whether the system it takes out was counted. A save without a counter counts none.
pub(crate) fn check_capped(
    s: &Session,
    spec: &SystemSpec,
    except: Option<u32>,
) -> Result<(), OpError> {
    if anchor(&s.doc).is_none() {
        return Ok(());
    }
    let other = s
        .doc
        .added()
        .entries(EntityKind::System)
        .map(|(id, _)| id)
        .filter(|&id| Some(id) != except)
        .find(|id| {
            s.graph
                .systems
                .get(id)
                .is_some_and(|system| system.initializer == spec.initializer)
        });
    let Some(other) = other else {
        return Ok(());
    };
    let capped = counted(&s.doc, &spec.initializer);
    if capped == spec.capped {
        return Ok(());
    }
    let key = match capped {
        true => "errors.op.capped_mismatch.capped",
        false => "errors.op.capped_mismatch.uncapped",
    };
    Err(OpError::refused(
        Message::new(key)
            .arg("initializer", &spec.initializer)
            .arg("system", named(&s.graph, other)),
    ))
}

/// Count one more of the spec's layout when it is capped.
pub(crate) fn count_layout(
    plan: &mut Plan,
    doc: &Document,
    spec: &SystemSpec,
) -> Result<(), OpError> {
    if !spec.capped {
        return Ok(());
    }
    let changes = BTreeMap::from([(spec.initializer.as_str(), 1)]);
    initializer_counter::count(plan, doc, &changes)
}

/// `7 bodies`, and the belts after them: `7 bodies, 2 belts`.
pub(crate) fn bodies(spec: &SystemSpec, count: usize) -> Message {
    let bodies = Message::new("counts.body").count(count);
    match spec.belts.len() {
        0 => bodies,
        belts => Message::new("ops.bodies_and_belts")
            .arg("bodies", bodies)
            .arg("belts", Message::new("counts.belt").count(belts)),
    }
}

/// One body as its entry reads, once every body of the system has its id.
pub(crate) struct Body<'a> {
    pub spec: &'a BodySpec,
    pub star: bool,
    pub name: &'a NameTemplate,
    /// The name takes the fixed-name bit.
    pub fixed_name: bool,
    /// Relative to the system's centre.
    pub x: f64,
    pub y: f64,
    pub moon_of: Option<Orbiting>,
    pub moons: Vec<u32>,
}

/// Write one body of `system` into planet `slot`: a deposit per key into the slots
/// `deposits` gives them, then the body's own entry naming them. `deposits` is only read
/// when the body has some, so a save without the table takes bodies without deposits.
pub(crate) fn write_body(
    plan: &mut Plan,
    doc: &Document,
    system: u32,
    body: &Body<'_>,
    slot: Slot,
    planets: &mut SlotTable,
    mut deposits: Option<&mut SlotTable>,
) -> Result<(), OpError> {
    let planet = slot.id();
    let mut held = Vec::with_capacity(body.spec.deposits.len());
    for kind in &body.spec.deposits {
        let deposits = deposits
            .as_deref_mut()
            .ok_or(OpError::MissingKey(keys::DEPOSIT))?;
        held.push(write_deposit(plan, doc, deposits, kind, planet)?);
    }
    let (modifiers, features) = items_and_features(&body.spec.modifiers);
    let flag_date = flag_date(doc, &body.spec.flags)?;
    let entry = PlanetEntry {
        id: planet,
        class: &body.spec.class,
        size: body.spec.size,
        star: body.star || body.spec.kind == BodyKind::Star,
        name: body.name,
        x: body.x,
        y: body.y,
        system,
        orbit: body.spec.orbit,
        moon_of: body.moon_of,
        moons: &body.moons,
        fixed_name: body.fixed_name,
        ring: body.spec.ring,
        modifiers: &modifiers,
        features: &features,
        entity: body.spec.entity,
        entity_name: body.spec.entity_name.as_deref(),
        picture: body.spec.picture.as_deref(),
        prevent_anomaly: body.spec.prevent_anomaly,
        deposits: &held,
        flags: &body.spec.flags,
        flag_date: &flag_date,
    };
    let text = |indent: &[u8]| planet_entry(indent, &entry);
    let emitted = Emitted::Planet { id: planet, system };
    write_slot(plan, doc, slot, planets, emitted, text)
}

/// A body of the spec with its name and position, in the order the system lists them:
/// the star, then each body about the centre followed by what orbits it. An asteroid takes
/// the next of `asteroid_names` and no numeral, a body with a fixed name of its own takes that
/// and none, and one with another name leaves the numeral it stood for unused.
struct Placed<'a> {
    spec: &'a BodySpec,
    /// Of a star class: the system's star, a companion, or a star written as a moon.
    star: bool,
    name: NameTemplate,
    /// The name takes the fixed-name bit.
    fixed: bool,
    x: f64,
    y: f64,
    /// The place of the body it orbits.
    parent: Option<usize>,
    /// How far from the centre its orbits reach: the length of each step of its chain,
    /// summed.
    reach: f64,
}

/// The ids [`write_bodies`] gives the bodies of each of `specs`, added one after another to
/// `doc` as it stands, each in [`SystemSpec::order`]: every body takes the next slot of the planet
/// table, and nothing else an add writes takes one.
pub(crate) fn body_ids(doc: &Document, specs: &[&SystemSpec]) -> Result<Vec<Vec<u32>>, OpError> {
    let mut planets = SlotTable::planets(doc)?;
    Ok(specs
        .iter()
        .map(|spec| spec.order().iter().map(|_| planets.take().id()).collect())
        .collect())
}

/// The name of the `n`th numbered body, from 1, orbiting the body named `parent`: a star's
/// planets take roman numerals, and a planet's moons letters.
pub(crate) fn satellite_name(parent: &NameTemplate, of_star: bool, n: usize) -> NameTemplate {
    let numeral = match of_star {
        true => roman(n),
        false => letter(n - 1),
    };
    format(
        MOON_NAME,
        vec![
            (PARENT_VAR, parent.clone()),
            (NUMERAL_VAR, literal(&numeral)),
        ],
    )
}

/// Each body of `spec` placed and named. When the star is lettered, each star about the
/// centre without a name of its own is lettered with it; otherwise such a star is numbered as a
/// planet is, unless it has a letter of its own.
fn layout(spec: &SystemSpec, asteroid_names: Vec<NameTemplate>) -> Vec<Placed<'_>> {
    let order = spec.order();
    let system = system_name(spec);
    let lettered = spec.star_name == PrimaryName::Lettered;
    // The stars a lettered system names `STAR_NAME_k_OF_n`: its own and those about the centre.
    let lettering = |at: SpecBody, body: &BodySpec| match at {
        SpecBody::Star => lettered,
        SpecBody::Planet { .. } => lettered && body.kind == BodyKind::Star,
        _ => false,
    };
    let named = order
        .iter()
        .filter(|&&(at, body)| lettering(at, body))
        .map(|&(at, body)| at != SpecBody::Star && body.name.is_some());
    let mut star_keys = star_name_keys(named).into_iter();
    let mut asteroid_names = asteroid_names.into_iter();
    // How many numbered bodies orbit the centre, and how many orbit each placed body.
    let mut about_centre = 0;
    let mut numbered = vec![0; order.len()];
    // The places of the latest body about the centre and of the latest satellite.
    let (mut top, mut satellite) = (0, 0);
    let mut placed: Vec<Placed<'_>> = Vec::with_capacity(order.len());
    for (at, body) in order {
        let parent = match at {
            SpecBody::Star | SpecBody::Planet { .. } => None,
            SpecBody::Satellite {
                star: SpecStar::Primary,
                ..
            } => Some(0),
            SpecBody::Moon { .. } | SpecBody::Satellite { .. } => Some(top),
            SpecBody::SatelliteMoon { .. } => Some(satellite),
        };
        let star = at == SpecBody::Star || body.kind == BodyKind::Star;
        let key = match lettering(at, body) {
            true => star_keys.next().flatten(),
            false => None,
        };
        let key = body.star_letter.map(StarLetter::key).or(key);
        let given = match (at, &spec.star_name) {
            (SpecBody::Star, PrimaryName::Named(given)) => Some(given),
            (SpecBody::Star, PrimaryName::Lettered | PrimaryName::System) => None,
            _ => body.name.as_ref(),
        };
        let name = match (at, key, given, body.kind) {
            (_, Some(key), _, _) => format(&key, vec![(NAME_VAR, system.clone())]),
            (_, None, Some(given), kind) => {
                // A star's was given in place of a letter.
                if at != SpecBody::Star && kind != BodyKind::Star && !given.fixed {
                    *parent.map_or(&mut about_centre, |p| &mut numbered[p]) += 1;
                }
                given.name.written()
            }
            (SpecBody::Star, None, None, _) => system.clone(),
            (_, None, None, BodyKind::Asteroid) => asteroid_names.next().unwrap_or_default(),
            (_, None, None, _) => match parent {
                None => {
                    about_centre += 1;
                    format(
                        PLANET_NAME,
                        vec![
                            (PARENT_VAR, system.clone()),
                            (NUMERAL_VAR, literal(&roman(about_centre))),
                        ],
                    )
                }
                Some(p) => {
                    numbered[p] += 1;
                    satellite_name(&placed[p].name, placed[p].star, numbered[p])
                }
            },
        };
        let (from_x, from_y, reach) = match parent {
            None => (0.0, 0.0, 0.0),
            Some(p) => (placed[p].x, placed[p].y, placed[p].reach),
        };
        let (x, y) = polar(from_x, from_y, body);
        match at {
            SpecBody::Planet { .. } => top = placed.len(),
            SpecBody::Satellite { .. } => satellite = placed.len(),
            _ => {}
        }
        placed.push(Placed {
            spec: body,
            star,
            name,
            fixed: given.is_some_and(|given| given.fixed),
            x,
            y,
            parent,
            reach: reach + body.orbit.abs(),
        });
    }
    placed
}

fn check_spec(spec: &SystemSpec) -> Result<(), OpError> {
    if !spec.x.is_finite() || !spec.y.is_finite() {
        return Err(OpError::NotFinite);
    }
    check_contents(spec)
}

/// Within the galaxy's reach (see [`check_reach`]) and on no other system's point, where the two
/// couldn't be told apart. Any nearer than the game spawns one is taken: the game runs systems
/// that stand 4 units apart.
fn check_place(graph: &GalaxyGraph, x: f64, y: f64) -> Result<(), OpError> {
    check_reach(graph, x, y)?;
    check_point_free(
        graph,
        (x, y),
        graph
            .systems
            .values()
            .filter(|other| other.knows_place())
            .map(|other| (other.id, other.x, other.y)),
    )
}

/// [`check_place`] for each of several new systems, rounded as the op writes them, and each on no
/// point of the new ones before it, the `j`th taking id `first + j`. Nothing is written.
pub(crate) fn check_places(
    graph: &GalaxyGraph,
    first: u32,
    points: &[(f64, f64)],
) -> Result<(), OpError> {
    match place_refusals(graph, first, points)
        .into_iter()
        .flatten()
        .next()
    {
        Some(refused) => Err(refused),
        None => Ok(()),
    }
}

/// Why [`check_places`] refuses each of `points`, or `None` for one it takes.
pub(crate) fn place_refusals(
    graph: &GalaxyGraph,
    first: u32,
    points: &[(f64, f64)],
) -> Vec<Option<OpError>> {
    let points: Vec<(f64, f64)> = points
        .iter()
        .map(|&(x, y)| (rounded(x), rounded(y)))
        .collect();
    points
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| {
            let earlier = (first..)
                .zip(&points[..i])
                .map(|(id, &(ox, oy))| (id, ox, oy));
            check_place(graph, x, y)
                .and_then(|()| check_point_free(graph, (x, y), earlier))
                .err()
        })
        .collect()
}

/// Whether none of `others`, each an id and a position, stands on `point`, itself rounded.
fn check_point_free(
    graph: &GalaxyGraph,
    point: (f64, f64),
    others: impl Iterator<Item = (u32, f64, f64)>,
) -> Result<(), OpError> {
    let standing = others
        .filter(|&(_, x, y)| (rounded(x), rounded(y)) == point)
        .map(|(id, ..)| id)
        .min();
    match standing {
        Some(id) => Err(OpError::SamePoint {
            id,
            name: graph.systems.contains_key(&id).then(|| named(graph, id)),
        }),
        None => Ok(()),
    }
}

/// Each lane's other end with the floor of its length, as the generator writes it. One whose
/// place can't be read gets no lane.
fn lane_lengths(
    graph: &GalaxyGraph,
    id: u32,
    x: f64,
    y: f64,
    targets: &[u32],
) -> Result<Vec<(u32, u32)>, OpError> {
    let mut lanes: Vec<(u32, u32)> = Vec::with_capacity(targets.len());
    for &to in targets {
        let other = graph.systems.get(&to).ok_or(OpError::UnknownSystem(to))?;
        check_place_known(graph, to)?;
        if lanes.iter().any(|&(seen, _)| seen == to) {
            return Err(OpError::DuplicateLane(id, to));
        }
        lanes.push((to, lane_length(other.position(), (x, y)) as u32));
    }
    Ok(lanes)
}
