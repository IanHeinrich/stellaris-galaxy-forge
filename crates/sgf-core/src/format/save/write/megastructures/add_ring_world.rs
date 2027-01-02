//! `AddRingWorld`: a ring world written round a save system's star as the game's build chain
//! leaves one, each quadrant at its own stage.
//!
//! A finished, restored or damaged quadrant is planets round the system's centre, written as
//! the game's `spawn_planet` writes them; a frame or ruined quadrant is a `megastructures`
//! row. The op clears nothing: [`clearing`] lists the deletions that clear the system as the
//! game's frame does, which go first in the same batch.

use crate::cst::Node;
use crate::entity::facts::megastructure;
use crate::format::save::added::rows;
use crate::format::save::read::bodies::{Stored, frame};
use crate::format::save::read::dates::today;
use crate::format::save::read::planet_entry::{body_is_star, label_planet, named_entity};
use crate::format::save::read::ring_world_clearing::clearing;
use crate::format::save::ring_world::{RING_SLACK, is_segment};
use crate::format::save::spec_checks::check_section;
use crate::format::save::write::bodies::move_body::grow_past;
use crate::format::save::write::flags::add_flags;
use crate::format::save::write::id_list::list_planets;
use crate::format::save::write::megastructures::kept_section;
use crate::format::save::write::megastructures::megastructure_links::{self, NewRow, write_rows};
use crate::format::save::write::megastructures::spawned_planet::{self, Slots, Spawned};
use crate::format::save::write::place;
use crate::format::save::write::shared::{check_culture, live_country};
use crate::format::save::write::variables;
use crate::format::save::{entity, planet_entity, system_statement};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::bodies::check_placement;
use crate::ops::rules::modifiers::{check_flags, check_variables};
use crate::ops::rules::{
    Form, check_text, counted, listed, named, named_megastructure, with_parts,
};
use crate::ops::{
    BodyMarks, MegastructureRefusal, NewRingWorld, Op, OpError, Plan, RefusedStructure, RingPart,
    RingQuadrant, RingRow, Subject,
};
use crate::projections::geometry::{Body, normalised, point, reach};
use crate::projections::name::NameTemplate;
use crate::projections::read;
use crate::session::Session;
use crate::validate::links::Table;
use crate::views::RingWorldClearing;

/// The radius the game spawns the base game's ring world at, which the points below are for.
const SPAWN_RADIUS: f64 = 45.0;
/// Where the game's spawn at [`SPAWN_RADIUS`] lands, by save angle: its polar maths
/// overshoots, by 0.45% on an axis and less between. A row is spawned round the centre; a
/// segment round its quadrant's row, whose distance it keeps as its `orbit`. Read from
/// Acahuabene's ring in a 4.5.2 save, built in game.
const ROW_POINTS: [(f64, (f64, f64)); 4] = [
    (180.0, (-45.20385, 0.0)),
    (270.0, (-0.00045, -45.20385)),
    (0.0, (45.20385, -0.00045)),
    (90.0, (0.00045, 45.20385)),
];
const SEGMENT_POINTS: [(f64, (f64, f64)); 12] = [
    (210.0, (-39.15873, -22.60463)),
    (180.0, (-45.40862, 0.0)),
    (150.0, (-39.15873, 22.60373)),
    (300.0, (22.60328, -39.15964)),
    (270.0, (-0.00226, -45.40862)),
    (240.0, (-22.60644, -39.15738)),
    (30.0, (39.15919, 22.60328)),
    (0.0, (45.40862, -0.00226)),
    (330.0, (39.15738, -22.60644)),
    (120.0, (-22.60373, 39.15873)),
    (90.0, (0.00045, 45.40862)),
    (60.0, (22.60508, 39.15828)),
];
/// The `orbit` of a segment spawned round a row at [`SPAWN_RADIUS`].
const SEGMENT_ORBIT: f64 = 45.20385;

/// A ring world round the single star of save system `system`, as the game's build chain leaves one
/// with each section at its own stage: each finished, restored or damaged section's planets written
/// as `AddHabitat` writes a planet, round the system's centre with no `moon_of`, no owner and no
/// colony, its flags dated the save's date and the habitable section's megastructure icon bit set;
/// each frame or ruined section a `megastructures` row as `AddMegastructure` writes one, at its
/// point and on no body, with its name, owned by `owner` when the row takes the owner and in its
/// `graphical_culture` when it has one. The system lists the planets after its last `planet=` line
/// and the rows in `megastructures`, the owner lists its rows in `owned_megastructures`, and the
/// system gets each of `ring.system_flags` it lacks, each of `ring.system_variables` at its value,
/// and the star each of `ring.star_flags` it lacks. Rows and segments on the base game's angles
/// stand where the game's spawn lands, which overshoots the radius a little. Every other body and
/// belt stays, and so does every other megastructure, a Dyson Sphere round the star included:
/// `DeleteBody` and `RemoveBelt` in the same `Batch` clear the system first, as the game's frame
/// does, after `DeleteMegastructure` for each row that names a body they delete; a ring world the
/// system holds already stays. Each segment's timed modifiers are written with their days. The
/// owner's country flags are not written. The inner radius grows when a segment lies past it.
///
/// Each of `ring.sections`, kept from a save, is written as a segment is, but at its own point
/// and with its own name, model, picture, deposits and modifiers. A ring of these alone needs no
/// star unless it flags one, and may stand on another ring.
pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    owner: Option<u32>,
    ring: &NewRingWorld,
) -> Result<Message, OpError> {
    check(ring)?;
    let anchor = system_statement(&s.doc, system).ok_or(OpError::UnknownSystem(system))?;
    let stored = frame(s, system)?;
    let star = match ring.quadrants.is_empty() && ring.star_flags.is_empty() {
        true => None,
        false => Some(the_star(s, system, &stored)?),
    };
    check_room(s, system, &stored, ring)?;
    if let Some(owner) = owner {
        live_country(plan, &s.doc, owner)?;
    }

    let date = today(&s.doc)?.hours().to_string();
    let mut slots = Slots::new(&s.doc)?;
    let mut added = Vec::new();
    let mut framed = Vec::new();
    for quadrant in &ring.quadrants {
        match quadrant {
            RingQuadrant::Finished { segments }
            | RingQuadrant::Restored { segments }
            | RingQuadrant::Damaged { segments } => {
                for segment in segments {
                    let (at, orbit) = spawned(
                        &SEGMENT_POINTS,
                        segment.planet.at.radius,
                        segment.planet.at.angle,
                    );
                    let name = NameTemplate::plain(&segment.planet.name);
                    let planet = Spawned {
                        megastructure_icon: segment.megastructure_icon,
                        ..Spawned::central(&segment.planet, &name, at, orbit)
                    };
                    let body =
                        spawned_planet::write(plan, &s.doc, system, &mut slots, &planet, &date)?;
                    added.push(body);
                }
            }
            RingQuadrant::Frame { row } | RingQuadrant::Ruined { row } => {
                let (at, _) = spawned(&ROW_POINTS, row.at.radius, row.at.angle);
                let name = row.name.as_deref().map(NameTemplate::plain);
                framed.push((row, at, name));
            }
        }
    }
    for section in &ring.sections {
        added.push(kept_section::write(
            plan, &s.doc, system, &mut slots, section, &date,
        )?);
    }
    let written: Vec<u32> = added.iter().map(|body| body.id).collect();
    if !written.is_empty() {
        list_planets(plan.edit(&s.doc, system)?, &written)?;
    }
    let rows: Vec<NewRow> = framed
        .iter()
        .map(|(row, at, name)| NewRow {
            name: name.as_ref(),
            kind: &row.kind,
            at: *at,
            owner: owner.filter(|_| row.owned),
            culture: row.culture.as_deref(),
            planet: None,
            bypass: None,
        })
        .collect();
    let row_ids = write_rows(plan, s, system, &rows)?;
    plan.created().planets.extend(&written);
    plan.created().megastructures.extend(&row_ids);
    let (node, src) = entity(&s.doc, Subject::System(system), anchor)?;
    let lines = missing_flags(&node, src, &ring.system_flags, &date);
    let system_edit = plan.edit(&s.doc, system)?;
    add_flags(system_edit, &lines, &place::system::FLAGS)?;
    variables::set(
        system_edit,
        &place::system::VARIABLES,
        &ring.system_variables,
    )?;
    if let Some(star) = star {
        let (node, src) = planet_entity(&s.doc, star)?;
        let lines = missing_flags(&node, src, &ring.star_flags, &date);
        add_flags(
            plan.edit_planet(&s.doc, star, system)?,
            &lines,
            &place::planet::FLAGS,
        )?;
    }

    let mut after: Vec<Body> = stored.iter().map(|b| b.body).collect();
    after.extend(added.iter().copied());
    let reached = added
        .iter()
        .map(|body| reach(&after, body))
        .fold(0.0, f64::max);
    let description = description(s, system, ring);
    grow_past(plan, s, system, reached, description)
}

/// The op that adds `ring` round `system`'s star for `owner`: the [`Op::AddRingWorld`] alone, or
/// with `clear`, a batch that first deletes the rows that name a body going, then every body that
/// is not a star and every belt, last first, as the game's frame does. Clearing a body a starbase
/// orbits is refused before any op is built.
pub(crate) fn add_op(
    s: &Session,
    system: u32,
    owner: Option<u32>,
    ring: NewRingWorld,
    clear: bool,
) -> Result<Op, OpError> {
    let cleared = clearing(s, system)?;
    let add_description = description(s, system, &ring);
    let add = Op::AddRingWorld {
        system,
        owner,
        ring,
    };
    if !clear || (cleared.bodies.is_empty() && cleared.belts == 0) {
        return Ok(add);
    }
    if let Some(&body) = cleared.starbase_bodies.first() {
        return Err(megastructure_links::refuse(RefusedStructure::RingWorld)(
            Message::new("errors.reason.starbase_in_the_way")
                .arg("body", label_planet(s, body))
                .arg("system", named(&s.graph, system)),
        ));
    }
    let mut ops: Vec<Op> = cleared
        .megastructures
        .iter()
        .map(|row| Op::DeleteMegastructure {
            megastructure: row.id,
            dismantle: None,
            marks: BodyMarks::default(),
        })
        .collect();
    ops.extend(cleared.bodies.iter().map(|&body| Op::DeleteBody { body }));
    ops.extend(
        (0..cleared.belts as usize)
            .rev()
            .map(|index| Op::RemoveBelt { system, index }),
    );
    ops.push(add);
    Ok(Op::Batch {
        description: cleared.removing(add_description),
        ops,
    })
}

impl RingWorldClearing {
    /// `edit`, "removing 4 planets, 1 moon and 1 belt, with the colony on planet #12 and
    /// megastructure #3", or `edit` alone when there is nothing to clear.
    fn removing(&self, edit: Message) -> Message {
        let planets = self.bodies.len() - self.moons as usize;
        let parts = counted(&[
            (planets, "counts.planet"),
            (self.moons as usize, "counts.moon"),
            (self.belts as usize, "counts.belt"),
        ]);
        let Some(listed) = listed(parts) else {
            return edit;
        };
        let colonies = match self.colonies.as_slice() {
            [] => None,
            [one] => {
                let planet = Message::new("core.entity_hash.planet").arg("id", one.to_string());
                Some(Message::new("ops.the_colony_on").arg("planet", planet))
            }
            many => Some(Message::new("counts.colony").count(many.len())),
        };
        let structures = match self.megastructures.as_slice() {
            [] => None,
            [one] => {
                Some(Message::new("core.entity_hash.megastructure").arg("id", one.id.to_string()))
            }
            many => Some(Message::new("counts.megastructure").count(many.len())),
        };
        let removing = Message::new("ops.removing")
            .arg("edit", edit)
            .arg("what", listed);
        with_parts(
            removing,
            [colonies, structures].into_iter().flatten().collect(),
        )
    }
}

/// "Added a ring world round Lachium #203", named for the quadrants' stages when they share
/// one, else with a count of each, and with how many sections it has when they were kept.
fn description(s: &Session, system: u32, ring: &NewRingWorld) -> Message {
    let place = named(&s.graph, system);
    let stage = |q: &RingQuadrant| match q {
        RingQuadrant::Finished { .. } | RingQuadrant::Restored { .. } => 0,
        RingQuadrant::Frame { .. } => 1,
        RingQuadrant::Ruined { .. } => 2,
        RingQuadrant::Damaged { .. } => 3,
    };
    let mut counts = [0usize; 4];
    for quadrant in &ring.quadrants {
        counts[stage(quadrant)] += 1;
    }
    let stages = counts.iter().filter(|&&n| n > 0).count();
    let kept = ring.sections.len();
    if stages <= 1 && kept == 0 {
        let added = match counts.iter().position(|&n| n > 0) {
            Some(1) => Message::new("ops.added_ring_world_frame"),
            Some(2) => Message::new("ops.added_ruined_ring_world"),
            Some(3) => Message::new("ops.added_damaged_ring_world"),
            _ => Message::new("ops.added_ring_world"),
        };
        return added.arg("system", place);
    }
    let [finished, frame, ruined, damaged] = counts;
    let parts = counted(&[
        (finished, "counts.finished_section"),
        (frame, "counts.frame_section"),
        (ruined, "counts.ruined_section"),
        (damaged, "counts.damaged_section"),
        (kept, "counts.ring_world_section"),
    ]);
    Message::new("ops.added_ring_world_with")
        .arg("system", place)
        .arg("sections", listed(parts).expect("a section"))
}

/// Refuse a ring whose values cannot be written.
fn check(ring: &NewRingWorld) -> Result<(), OpError> {
    let refuse = megastructure_links::refuse(RefusedStructure::RingWorld);
    let kept = !ring.sections.is_empty() || !ring.system_variables.is_empty();
    if ring.quadrants.is_empty() && !kept {
        return Err(refuse(Message::new("errors.reason.no_quadrants")));
    }
    for quadrant in &ring.quadrants {
        match quadrant {
            RingQuadrant::Finished { segments }
            | RingQuadrant::Restored { segments }
            | RingQuadrant::Damaged { segments } => {
                if segments.is_empty() {
                    return Err(refuse(Message::new("errors.reason.empty_quadrant")));
                }
                for segment in segments {
                    spawned_planet::check(&segment.planet, Form::Quoted)?;
                }
            }
            RingQuadrant::Frame { row } | RingQuadrant::Ruined { row } => check_row(row)?,
        }
    }
    ring.sections.iter().try_for_each(check_section)?;
    check_flags("errors.what.system_flag", &ring.system_flags)?;
    check_flags("errors.what.planet_flag", &ring.star_flags)?;
    check_variables(&ring.system_variables)
}

fn check_row(row: &RingRow) -> Result<(), OpError> {
    check_text("errors.what.megastructure_type", &row.kind, Form::Bare)?;
    check_culture(row.culture.as_deref())?;
    check_placement(row.at.radius, row.at.angle)?;
    if let Some(name) = &row.name {
        check_text("errors.what.name_key", name, Form::Quoted)?;
    }
    Ok(())
}

/// The system's one star body, refused for none or more than one.
fn the_star(s: &Session, system: u32, stored: &[Stored]) -> Result<u32, OpError> {
    let mut stars = Vec::new();
    for body in stored {
        if body_is_star(s, stored, body.body.id)? {
            stars.push(body.body.id);
        }
    }
    let place = named(&s.graph, system);
    let reason = match stars[..] {
        [star] => return Ok(star),
        [] => MegastructureRefusal::NoStar { place },
        _ => MegastructureRefusal::ManyStars {
            place,
            count: stars.len(),
        },
    };
    Err(megastructure_links::refused(
        &RefusedStructure::RingWorld,
        reason,
    ))
}

/// Refuse a ring that would overlap a ring world of the system: one with a segment or row
/// standing within [`RING_SLACK`] of a radius the new ring's sections stand at.
fn check_room(
    s: &Session,
    system: u32,
    stored: &[Stored],
    ring: &NewRingWorld,
) -> Result<(), OpError> {
    let radii = radii(ring);
    let overlaps = |distance: f64| {
        radii
            .iter()
            .any(|radius| (distance - radius).abs() <= RING_SLACK)
    };
    let place = named(&s.graph, system);
    let overlap = |part, orbit| {
        megastructure_links::refused(
            &RefusedStructure::RingWorld,
            MegastructureRefusal::RingOverlap {
                place: place.clone(),
                part,
                orbit,
            },
        )
    };
    for body in stored {
        let (node, src) = planet_entity(&s.doc, body.body.id)?;
        let distance = body.body.at.0.hypot(body.body.at.1);
        if is_segment(&read::text(&node, keys::PLANET_CLASS, src)) && overlaps(distance) {
            let planet = body.body.id;
            let name = named_entity(s, &node, src, planet);
            return Err(overlap(RingPart::Segment { planet, name }, distance));
        }
    }
    for row in rows(&s.doc, Table::Megastructure)? {
        let facts = megastructure::read(&row.node, row.src);
        if facts.origin != Some(system) || !s.ring_world_types().is_ring_row(&facts.kind) {
            continue;
        }
        if let Some((x, y)) = facts.at
            && overlaps(x.hypot(y))
        {
            let part = RingPart::Row {
                megastructure: row.id,
                name: named_megastructure(&s.graph.names, &facts.kind, row.id),
            };
            return Err(overlap(part, x.hypot(y)));
        }
    }
    Ok(())
}

/// Each radius a section of `ring` stands at, once.
fn radii(ring: &NewRingWorld) -> Vec<f64> {
    let mut radii: Vec<f64> = Vec::new();
    for quadrant in &ring.quadrants {
        let placed: Vec<f64> = match quadrant {
            RingQuadrant::Finished { segments }
            | RingQuadrant::Restored { segments }
            | RingQuadrant::Damaged { segments } => {
                segments.iter().map(|s| s.planet.at.radius).collect()
            }
            RingQuadrant::Frame { row } | RingQuadrant::Ruined { row } => vec![row.at.radius],
        };
        for radius in placed {
            if !radii.contains(&radius) {
                radii.push(radius);
            }
        }
    }
    radii
}

/// The flags of `flags` the entity `node` does not have yet, in order, each dated `date`.
fn missing_flags<'a>(
    node: &Node,
    src: &[u8],
    flags: &'a [String],
    date: &str,
) -> Vec<(&'a str, String)> {
    flags
        .iter()
        .filter(|flag| !read::has_flag(node, src, flag))
        .map(|flag| (flag.as_str(), date.to_owned()))
        .collect()
}

/// Where a spawn `radius` out at save `angle` lands and the `orbit` it keeps, as the game
/// places one: on the angles of `points`, their point scaled to the radius; elsewhere the
/// exact point.
fn spawned(points: &[(f64, (f64, f64))], radius: f64, angle: f64) -> ((f64, f64), f64) {
    let angle = normalised(angle);
    let on = points.iter().find(|(at, _)| {
        let off = (at - angle).abs();
        off.min(360.0 - off) < 1e-6
    });
    match on {
        Some(&(_, (x, y))) => {
            let scale = radius / SPAWN_RADIUS;
            ((x * scale, y * scale), SEGMENT_ORBIT * scale)
        }
        None => (point((0.0, 0.0), radius, angle), radius),
    }
}
