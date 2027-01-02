//! Adding systems to a save as one undo step: a `Batch` of `AddSystemFromSpec`, the
//! anomalies, dig sites, megastructures and global event targets their layouts' scripts make,
//! and the lanes between them.

use crate::ops::rules::systems::BULK_ADD_CAP;
use std::collections::BTreeSet;

use crate::NULL_ID;
use crate::emit::rounded;
use crate::format::save::alloc;
use crate::format::save::event_targets;
use crate::format::save::galaxy::systems::NEBULA_MODIFIERS;
use crate::format::save::read::megastructures::RELAY;
use crate::format::save::system_spec::{
    SpecMegastructure, SpecMegastructurePlace, SpecTarget, SystemAdd, SystemSpec,
};
use crate::format::save::write::map::add_system::{
    add_description, body_ids, check_places, shown_literal, takes_inner_radius,
};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text, counted, labelled, listed, systems as counted_systems};
use crate::ops::{
    ConstructionModifier, EventTargetOf, LaneEnd, LanePair, MegastructureConstruction,
    ModifierHost, NewMegastructure, NewMegastructurePlace, Op, OpError, RowName, SpecBody,
};
use crate::session::Session;
use crate::views::details::OrbitLine;

/// The op that adds `systems` to the save: an [`Op::AddSystemFromSpec`] per system in order, the
/// `j`th taking the next system id plus `j` and each spec's own lanes dropped; then for each
/// system, with `extras`, an [`Op::AddAnomaly`] and an [`Op::AddDigSite`] per one its extras plant,
/// an [`Op::AddHabitat`] per habitat, an [`Op::AddMegastructure`] per row they spawn, an
/// [`Op::AddRingWorld`] for their ring world and an [`Op::AddOrbitalLine`] per line they draw, and
/// whatever `extras` says an
/// [`Op::AddEventTarget`] per target they save whose name the save does not hold yet, the last of a
/// name saved twice; then one [`Op::AddLanePairs`] laying `lanes` when there are any, and with
/// `extras` the rows of the relays, which join the relays the lanes lead to as they are written,
/// and an [`Op::SetInnerRadius`] per system whose own radius the bodies fit in. The new bodies' ids
/// are those the planet table hands out next, in the order the specs list them. All of it is one
/// [`Op::Batch`] described as `description`. Without one it is described by what it adds, and a
/// lone system with nothing beside it is its [`Op::AddSystemFromSpec`] alone. Refused with nothing
/// applied when there are no systems, more than [`BULK_ADD_CAP`], a system on the point of another
/// or of a new one before it, a lane end that names neither a new system nor one the document
/// holds, or an extra on a body its spec lacks.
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
    let radii: Vec<Op> = (systems.iter().zip(first..))
        .filter(|_| extras)
        .filter_map(|(add, system)| {
            let radius = add.extras.inner_radius?;
            takes_inner_radius(s, &add.spec, &add.extras, radius)
                .then_some(Op::SetInnerRadius { system, radius })
        })
        .collect();
    let relay = |op: &Op| {
        matches!(op, Op::AddMegastructure { spec, .. }
            if spec.bypass.as_ref().is_some_and(|bypass| bypass.kind == RELAY))
    };
    let described = description.is_some();
    let description =
        description.unwrap_or_else(|| describe(s, first, &systems, &planted, lanes.len()));
    let mut ops: Vec<Op> = systems
        .into_iter()
        .map(|add| Op::AddSystemFromSpec { spec: add.spec })
        .collect();
    let (relays, planted): (Vec<Op>, Vec<Op>) = planted.into_iter().partition(relay);
    ops.extend(planted);
    if !lanes.is_empty() {
        ops.push(Op::AddLanePairs { lanes });
    }
    ops.extend(relays);
    ops.extend(radii);
    Ok(match described {
        true => Op::Batch { description, ops },
        false => Op::one_or_batch(description, ops),
    })
}

/// The ops that write each system's extras, the `j`th system taking id `first + j`: its anomalies,
/// dig sites, habitats, megastructures, ring world and orbit lines when `extras`, and its event
/// targets but those whose name the save holds, a name saved twice taking the last.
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
            add.spec
                .body_place(at)
                .map(|place| bodies[place])
                .ok_or_else(|| {
                    let literal = shown_literal(&add.spec);
                    let system = labelled(&s.graph, &add.spec.name, literal, system);
                    OpError::refused(
                        Message::new("errors.op.no_spec_body")
                            .arg("system", system)
                            .arg("body", at.named()),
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
            for habitat in &add.extras.habitats {
                ops.push(Op::AddHabitat {
                    body: body(habitat.host)?,
                    habitat: habitat.as_new(),
                });
            }
            let mut flagged: Vec<(SpecBody, &str)> = (add.spec.order().into_iter())
                .flat_map(|(at, body)| body.flags.iter().map(move |flag| (at, flag.as_str())))
                .collect();
            for row in &add.extras.megastructures {
                let spec = new_row(row, &mut flagged, body)?;
                ops.push(Op::AddMegastructure { system, spec });
            }
            if let Some(ring) = &add.extras.ring_world {
                ops.push(Op::AddRingWorld {
                    system,
                    owner: None,
                    ring: ring.clone(),
                });
            }
            let lines = match s.doc.index().section(keys::ORBITAL_LINE) {
                Some(_) => &add.extras.orbit_lines[..],
                None => &[],
            };
            let mut drawn: Vec<OrbitLine> = Vec::new();
            for line in lines {
                let around = line.around.map(body).transpose()?;
                if drawn.iter().any(|drawn| drawn.at(line.orbit, around)) {
                    continue;
                }
                drawn.push(OrbitLine {
                    id: NULL_ID,
                    orbit: rounded(line.orbit),
                    around,
                    at: (0.0, 0.0),
                });
                ops.push(Op::AddOrbitalLine {
                    system,
                    orbit: line.orbit,
                    around,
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

/// `row` as [`Op::AddMegastructure`] takes it, `id` giving the id of its body. Left out is what the
/// op would refuse a second time: a body flag in `flagged`, the flags on the bodies so far, which
/// gains the row's, and a modifier a nebula gives the systems it covers.
fn new_row<'r>(
    row: &'r SpecMegastructure,
    flagged: &mut Vec<(SpecBody, &'r str)>,
    id: impl Fn(SpecBody) -> Result<u32, OpError>,
) -> Result<NewMegastructure, OpError> {
    let mut body_flags = Vec::new();
    if let Some(body) = row.at.body() {
        for flag in row.at.body_flags() {
            if !flagged.contains(&(body, flag)) {
                flagged.push((body, flag));
                body_flags.push(flag.clone());
            }
        }
    }
    let at = match row.at {
        SpecMegastructurePlace::Body {
            body, star_only, ..
        } => NewMegastructurePlace::Body {
            body: id(body)?,
            body_flags,
            star_only,
        },
        SpecMegastructurePlace::Beside { body, x, y, .. } => NewMegastructurePlace::Beside {
            body: id(body)?,
            x,
            y,
            body_flags,
            star_only: false,
        },
        SpecMegastructurePlace::Free { x, y } => NewMegastructurePlace::Free { x, y },
    };
    let modifiers: Vec<ConstructionModifier> = (row.system_modifiers.iter())
        .filter(|timed| !NEBULA_MODIFIERS.contains(&timed.modifier.as_str()))
        .map(|timed| ConstructionModifier {
            on: ModifierHost::System,
            timed: timed.clone(),
        })
        .collect();
    let (name, built_name) = match &row.name {
        Some(RowName::Own(name)) => (Some(name.written()), None),
        Some(RowName::Built(name)) => (None, Some(name.clone())),
        None => (None, None),
    };
    Ok(NewMegastructure {
        kind: row.kind.clone(),
        name,
        built_name,
        at,
        culture: row.culture.clone(),
        bypass: row.bypass.clone(),
        construction: (!modifiers.is_empty()).then(|| MegastructureConstruction {
            modifiers,
            ..MegastructureConstruction::default()
        }),
        ..NewMegastructure::default()
    })
}

/// What the add says in the undo list: "Added Seddom #601 with 1 anomaly and 1 lane", or
/// "Added 3 systems with 2 anomalies" for several, naming the anomalies, dig sites,
/// habitats, megastructures and ring worlds `planted` writes and counting the `lanes`. The rows of
/// a system's ring world count as that one ring world. A lone system with none of those extras says
/// what its add says, its lanes counted.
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
    let habitats = count(|op| matches!(op, Op::AddHabitat { .. }));
    let types = s.ring_world_types();
    let mut ringed: BTreeSet<u32> = BTreeSet::new();
    let mut rows = 0;
    for op in planted {
        match op {
            Op::AddMegastructure { system, spec } if types.is_ring_row(&spec.kind) => {
                ringed.insert(*system);
            }
            Op::AddMegastructure { .. } => rows += 1,
            Op::AddRingWorld { system, .. } => {
                ringed.insert(*system);
            }
            _ => {}
        }
    }
    let mut parts = counted(&[
        (anomalies, "counts.anomaly"),
        (sites, "counts.dig_site"),
        (habitats, "counts.habitat"),
        (rows, "counts.megastructure"),
        (ringed.len(), "counts.ring_world"),
    ]);
    if let [one] = systems
        && parts.is_empty()
    {
        return add_description(s, first, &one.spec, lanes);
    }
    if lanes > 0 {
        parts.push(Message::new("counts.lane").count(lanes));
    }
    let added = match systems {
        [one] => labelled(&s.graph, &one.spec.name, shown_literal(&one.spec), first),
        many => counted_systems(many.len()),
    };
    match listed(parts) {
        None => Message::new("ops.added").arg("what", added),
        Some(what) => Message::new("ops.added_with")
            .arg("what", added)
            .arg("extras", what),
    }
}
