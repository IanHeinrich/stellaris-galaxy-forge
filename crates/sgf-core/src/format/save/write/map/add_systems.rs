//! Adding systems to a save as one undo step: a `Batch` of `AddSystemFromSpec`, the
//! anomalies, dig sites, megastructures and global event targets their layouts' scripts make,
//! and the lanes between them.

use crate::ops::rules::systems::BULK_ADD_CAP;
use std::collections::BTreeSet;

use crate::format::save::alloc;
use crate::format::save::event_targets;
use crate::format::save::system_spec::{SpecMegastructurePlace, SpecTarget, SystemAdd, SystemSpec};
use crate::format::save::write::map::add_system::{
    add_description, body_ids, body_place, check_places,
};
use crate::format::save::write::map::nebula::written_literal;
use crate::message::Message;
use crate::ops::rules::{Form, check_text, labelled, listed, systems as counted_systems};
use crate::ops::{
    EventTargetOf, LaneEnd, LanePair, NewMegastructure, NewMegastructurePlace, Op, OpError,
    SpecBody, SpecStar,
};
use crate::session::Session;

/// The op that adds `systems` to the save: an [`Op::AddSystemFromSpec`] per system in order,
/// the `j`th taking the next system id plus `j` and each spec's own lanes dropped; then for
/// each system, with `extras`, an [`Op::AddAnomaly`] and an [`Op::AddDigSite`] per one its
/// extras plant, an [`Op::AddMegastructure`] per row they spawn and an [`Op::AddRingWorld`] for
/// their ring world, and whatever `extras` says an [`Op::AddEventTarget`] per target they save
/// whose name the save does not hold yet, the last of a name saved twice; then one
/// [`Op::AddLanePairs`] laying `lanes` when there are any. The new bodies' ids are those the
/// planet table hands out next, in the order the specs list them. All of it is one
/// [`Op::Batch`] described as `description`. Without one it is described by what it adds,
/// and a lone system with nothing beside it is its [`Op::AddSystemFromSpec`] alone. Refused
/// with nothing applied when there are no systems, more than [`BULK_ADD_CAP`], a system
/// nearer than the game spawns one to another or to a new one before it, a lane end that
/// names neither a new system nor one the document holds, or an extra on a body its spec
/// lacks.
pub(crate) fn add_op(
    s: &Session,
    mut systems: Vec<SystemAdd>,
    lanes: &[(LaneEnd, LaneEnd)],
    extras: bool,
    description: Option<Message>,
) -> Result<Op, OpError> {
    if systems.is_empty() {
        return Err(OpError::EmptyBatch);
    }
    if systems.len() > BULK_ADD_CAP {
        return Err(OpError::TooManySystems {
            count: systems.len(),
            cap: BULK_ADD_CAP,
        });
    }
    let first = alloc::next_system(&s.doc)?;
    let points: Vec<(f64, f64)> = systems.iter().map(|add| (add.spec.x, add.spec.y)).collect();
    check_places(&s.graph, first, &points)?;
    let id = |end: LaneEnd| match end {
        LaneEnd::New { index } => {
            let id = first.saturating_add(index);
            match usize::try_from(index) {
                Ok(index) if index < systems.len() => Ok(id),
                _ => Err(OpError::UnknownSystem(id)),
            }
        }
        LaneEnd::Held { system } if s.graph.systems.contains_key(&system) => Ok(system),
        LaneEnd::Held { system } => Err(OpError::UnknownSystem(system)),
    };
    let lanes = lanes
        .iter()
        .map(|&(a, b)| {
            Ok(LanePair {
                a: id(a)?,
                b: id(b)?,
                bridge: false,
            })
        })
        .collect::<Result<Vec<_>, OpError>>()?;

    for add in &mut systems {
        add.spec.lanes.clear();
    }
    let planted = planted(s, first, &systems, extras)?;
    let described = description.is_some();
    let description =
        description.unwrap_or_else(|| describe(s, first, &systems, &planted, lanes.len()));
    let mut ops: Vec<Op> = systems
        .into_iter()
        .map(|add| Op::AddSystemFromSpec { spec: add.spec })
        .collect();
    ops.extend(planted);
    if !lanes.is_empty() {
        ops.push(Op::AddLanePairs { lanes });
    }
    if ops.len() == 1 && !described {
        return Ok(ops.remove(0));
    }
    Ok(Op::Batch { description, ops })
}

/// The ops that write each system's extras, the `j`th system taking id `first + j`: its anomalies,
/// dig sites, megastructures and ring world when `extras`, and its event targets but those whose
/// name the save holds, a name saved twice taking the last.
fn planted(
    s: &Session,
    first: u32,
    systems: &[SystemAdd],
    extras: bool,
) -> Result<Vec<Op>, OpError> {
    let any = systems.iter().any(|add| {
        let planted = &add.extras;
        !planted.event_targets.is_empty() || (extras && planted.optional())
    });
    if !any {
        return Ok(Vec::new());
    }
    let specs: Vec<&SystemSpec> = systems.iter().map(|add| &add.spec).collect();
    let ids = body_ids(&s.doc, &specs)?;
    let held: BTreeSet<String> = event_targets::targets(&s.doc)
        .into_iter()
        .map(|(_, target)| target.name)
        .collect();
    let mut ops = Vec::new();
    let mut targets: Vec<Op> = Vec::new();
    for ((add, bodies), system) in systems.iter().zip(&ids).zip(first..) {
        let body = |at: SpecBody| {
            body_place(&add.spec, at)
                .map(|place| bodies[place])
                .ok_or_else(|| {
                    let name = &add.spec.name;
                    let system = labelled(&s.graph, name, written_literal(name), system);
                    OpError::refused(
                        Message::new("errors.op.no_spec_body")
                            .arg("system", system)
                            .arg("body", spec_body_named(at)),
                    )
                })
        };
        for saved in &add.extras.event_targets {
            check_text("errors.what.event_target_name", &saved.name, Form::Bare)?;
        }
        if extras {
            for anomaly in &add.extras.anomalies {
                ops.push(Op::AddAnomaly {
                    body: body(anomaly.body)?,
                    category: anomaly.category.clone(),
                });
            }
            for site in &add.extras.dig_sites {
                ops.push(Op::AddDigSite {
                    body: body(site.body)?,
                    site_type: site.site_type.clone(),
                    difficulty: site.difficulty,
                    days: site.days,
                });
            }
            for row in &add.extras.megastructures {
                let at = match &row.at {
                    SpecMegastructurePlace::Body {
                        body: at,
                        body_flags,
                        star_only,
                    } => NewMegastructurePlace::Body {
                        body: body(*at)?,
                        body_flags: body_flags.clone(),
                        star_only: *star_only,
                    },
                    &SpecMegastructurePlace::Free { x, y } => NewMegastructurePlace::Free { x, y },
                };
                let spec = NewMegastructure {
                    kind: row.kind.clone(),
                    at,
                    culture: row.culture.clone(),
                    ..NewMegastructure::default()
                };
                ops.push(Op::AddMegastructure { system, spec });
            }
            if let Some(ring) = &add.extras.ring_world {
                ops.push(Op::AddRingWorld {
                    system,
                    owner: None,
                    ring: ring.clone(),
                });
            }
        }
        for saved in &add.extras.event_targets {
            if held.contains(&saved.name) {
                continue;
            }
            let target = match saved.target {
                SpecTarget::System => EventTargetOf::System { system },
                SpecTarget::Body(at) => EventTargetOf::Body { body: body(at)? },
            };
            targets
                .retain(|op| !matches!(op, Op::AddEventTarget { name, .. } if *name == saved.name));
            targets.push(Op::AddEventTarget {
                name: saved.name.clone(),
                target,
            });
        }
    }
    ops.extend(targets);
    Ok(ops)
}

/// What the add says in the undo list: "Added Seddom #601 with 1 anomaly and 1 lane", or
/// "Added 3 systems with 2 anomalies" for several, naming the anomalies, dig sites,
/// megastructures and ring worlds `planted` writes and counting the `lanes`. A lone system
/// with none of those extras says what its add says, its lanes counted.
fn describe(
    s: &Session,
    first: u32,
    systems: &[SystemAdd],
    planted: &[Op],
    lanes: usize,
) -> Message {
    let count = |matches: fn(&Op) -> bool| planted.iter().filter(|op| matches(op)).count();
    let anomalies = count(|op| matches!(op, Op::AddAnomaly { .. }));
    let sites = count(|op| matches!(op, Op::AddDigSite { .. }));
    let rows = count(|op| matches!(op, Op::AddMegastructure { .. }));
    let rings = count(|op| matches!(op, Op::AddRingWorld { .. }));
    let parts: Vec<Message> = [
        (anomalies, "counts.anomaly"),
        (sites, "counts.dig_site"),
        (rows, "counts.megastructure"),
        (rings, "counts.ring_world"),
    ]
    .into_iter()
    .filter(|&(n, _)| n > 0)
    .map(|(n, key)| Message::new(key).count(n))
    .collect();
    if let [one] = systems
        && parts.is_empty()
    {
        return add_description(s, first, &one.spec, lanes);
    }
    let mut parts = parts;
    if lanes > 0 {
        parts.push(Message::new("counts.lane").count(lanes));
    }
    let added = match systems {
        [one] => labelled(
            &s.graph,
            &one.spec.name,
            written_literal(&one.spec.name),
            first,
        ),
        many => counted_systems(many.len()),
    };
    match listed(parts) {
        None => Message::new("ops.added").arg("what", added),
        Some(what) => Message::new("ops.added_with")
            .arg("what", added)
            .arg("extras", what),
    }
}

/// What the refusal of an extra calls the star `star` of a spec: "the star", or "star 2"
/// for the companion that is its second planet.
fn star_named(star: SpecStar) -> Message {
    match star {
        SpecStar::Primary => Message::new("errors.what.the_star"),
        SpecStar::Companion(index) => {
            Message::new("errors.spec.companion").arg("index", (index + 1).to_string())
        }
    }
}

/// What the refusal of an extra calls the body `at` of a spec: "moon 3 of planet 2".
fn spec_body_named(at: SpecBody) -> Message {
    let ordinal = |index: usize| (index + 1).to_string();
    match at {
        SpecBody::Star => Message::new("errors.spec.star"),
        SpecBody::Planet { index } => {
            Message::new("errors.spec.planet").arg("index", ordinal(index))
        }
        SpecBody::Moon { of, index } => Message::new("errors.spec.moon")
            .arg("index", ordinal(index))
            .arg("planet", ordinal(of)),
        SpecBody::Satellite { star, index } => Message::new("errors.spec.satellite")
            .arg("index", ordinal(index))
            .arg("star", star_named(star)),
        SpecBody::SatelliteMoon {
            star,
            satellite,
            index,
        } => Message::new("errors.spec.satellite_moon")
            .arg("index", ordinal(index))
            .arg("planet", ordinal(satellite))
            .arg("star", star_named(star)),
    }
}
