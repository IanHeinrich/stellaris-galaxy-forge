//! The edits of lanes, nebulae, several systems at once, surveys, flags and precursors, and
//! the batch, that `op_sequences` draws.

use sgf_core::entity::EntityKind;
use sgf_core::message::Message;
use sgf_core::ops::{
    EmpireFlag, EventTargetOf, FlagHolder, GalaxySetting, LanePair, MapColorPair, Op, SystemMove,
};
use sgf_core::projections::galaxy::{GalaxyGraph, LGateOutcome};
use sgf_core::session::Session;

use super::sample::{block, distance, ids, unvisited};
use super::{ANY_BODY, BODIES, Kind, Sample, Step, any, fuzz_spec, nudge, pick};
use crate::common::entity_text;
use crate::common::examples::precursors::{
    add_on, add_vultaum, baol_start, jinxon_start, remove_on, remove_vultaum, scoped_start,
    zroni_start,
};
use crate::common::spec::rerolled;

const COLOURS: [&str; 4] = ["blue", "dark_blue", "red", "green"];
const OUTCOMES: [LGateOutcome; 4] = [
    LGateOutcome::GrayTempest,
    LGateOutcome::LDrakes,
    LGateOutcome::DessanuConsonance,
    LGateOutcome::Empty,
];

/// What a batch puts together, each aimed at the system or body the others are.
const BATCHED: [Kind; 6] = [
    Kind::MoveSystem,
    Kind::RemoveLane,
    Kind::MoveBody,
    Kind::AddDeposit,
    Kind::DeleteBody,
    Kind::AddFlag,
];

/// The six systems nearest `system` that it has no lane to.
pub(super) fn unlinked(graph: &GalaxyGraph, system: u32) -> Vec<u32> {
    let node = &graph.systems[&system];
    let far = |id: u32| distance(&graph.systems[&id], node.position());
    let mut near: Vec<u32> = graph
        .systems
        .keys()
        .copied()
        .filter(|&other| other != system && node.lanes.iter().all(|lane| lane.to != other))
        .collect();
    near.sort_by(|&p, &q| far(p).total_cmp(&far(q)).then(p.cmp(&q)));
    near.truncate(6);
    near
}

/// How many precursors a step starts.
const STARTS: u32 = 5;

/// The precursors a step starts: a start on the empire alone and four that each place
/// something on a planet.
fn precursor(which: u32, country: u32, body: Option<u32>, add: bool) -> Op {
    let (key, name, start) = match which % STARTS {
        0 => {
            let mut op = if add { add_vultaum() } else { remove_vultaum() };
            if let Op::AddPrecursor { country: to, .. } | Op::RemovePrecursor { country: to, .. } =
                &mut op
            {
                *to = country;
            }
            return op;
        }
        1 => ("precursor_baol_1", "Baol", baol_start()),
        2 => ("precursor_zroni_1", "Zroni", zroni_start()),
        3 => ("precursor_inetian", "Inetians", jinxon_start()),
        _ => ("precursor_2", "Fuzz", scoped_start()),
    };
    if add {
        add_on(country, key, name, start, body)
    } else {
        remove_on(country, key, name, start, None)
    }
}

/// The op `step` makes of what `session` holds now, aimed at `system` of `systems`, or `None`
/// when it finds no target.
pub(super) fn op(
    sample: &Sample,
    session: &Session,
    (systems, system): (&[u32], u32),
    (kind, a, b): Step,
) -> Option<Op> {
    let graph = session.graph();
    let node = &graph.systems[&system];
    let next = *pick(systems, a.wrapping_add(1))?;
    let nebula = a as usize % graph.nebulae.len().max(1);
    let country = |at: u32| Some(pick(&graph.countries, at)?.id);
    let empire = |at: u32| {
        let empires = graph.countries.iter();
        let empires: Vec<_> = empires.filter(|c| c.country_type == "default").collect();
        pick(&empires, at).copied()
    };
    let moved = |system: u32, by: u32| SystemMove {
        system,
        x: nudge(graph.systems[&system].x, by),
        y: nudge(graph.systems[&system].y, by / 400),
    };
    let stale = || {
        let start = systems.iter().position(|&id| id == system)?;
        let turned = systems[start..].iter().chain(&systems[..start]);
        turned
            .flat_map(|&id| graph.systems[&id].lanes.iter().map(move |lane| (id, lane)))
            .find(|(_, lane)| lane.stale)
            .map(|(id, lane)| (id, lane.to))
    };
    Some(match kind {
        Kind::MoveSystems => Op::MoveSystems {
            moves: vec![moved(system, b), moved(next, b / 7)],
        },
        Kind::RotateSystems => Op::RotateSystems {
            systems: vec![system, next],
            pivot: (nudge(node.x, b), nudge(node.y, b / 400)),
            degrees: f64::from(b % 359 + 1),
            nebulae: b % 2 == 0,
        },
        Kind::AddLanes => {
            let near = unlinked(graph, system);
            Op::AddLanes {
                from: system,
                to: (near.iter().take(1 + b as usize % 3))
                    .map(|&to| (to, b % 5 == 0))
                    .collect(),
            }
        }
        Kind::RemoveLanes => Op::RemoveLanes {
            from: system,
            to: (node.lanes.iter().take(1 + b as usize % 3))
                .map(|lane| lane.to)
                .collect(),
        },
        Kind::AddLanePairs => {
            let pair = |a: u32, by: u32| {
                let b = *pick(&unlinked(graph, a), by)?;
                let bridge = by.is_multiple_of(5);
                Some(LanePair { a, b, bridge })
            };
            Op::AddLanePairs {
                lanes: vec![pair(system, b)?, pair(next, b / 6)?],
            }
        }
        Kind::RemoveLanePairs => Op::RemoveLanePairs {
            lanes: vec![
                (system, pick(&node.lanes, b)?.to),
                (next, pick(&graph.systems[&next].lanes, b / 6)?.to),
            ],
        },
        Kind::IsolateSystems => Op::IsolateSystems {
            systems: vec![system, next],
        },
        Kind::NormaliseLaneLength => {
            let (a, b) = stale()?;
            Op::NormaliseLaneLength { a, b }
        }
        Kind::NormaliseLaneLengths => {
            let (a, b) = stale()?;
            Op::NormaliseLaneLengths {
                systems: vec![a, b],
            }
        }
        Kind::AddNebula => Op::AddNebula {
            x: nudge(node.x, b),
            y: nudge(node.y, b / 400),
            radius: f64::from(10 + b % 60),
            name: (b % 3 > 0).then(|| format!("Fuzz Cloud {}", b % 100)),
        },
        Kind::RemoveNebula => Op::RemoveNebula {
            index: graph.nebulae.get(nebula).map(|_| nebula)?,
        },
        Kind::RemoveSystems => {
            let added = systems.iter().copied().filter(|id| graph.systems[id].added);
            let systems: Vec<u32> = added.take(1 + b as usize % 2).collect();
            (!systems.is_empty()).then_some(Op::RemoveSystems { systems })?
        }
        Kind::ReplaceSystemFromSpec => {
            let added: Vec<u32> = (systems.iter().copied())
                .filter(|id| graph.systems[id].added)
                .collect();
            Op::ReplaceSystemFromSpec {
                system: *pick(&added, a)?,
                spec: match b % 2 {
                    0 => fuzz_spec(sample, a, b)?,
                    _ => rerolled(fuzz_spec(sample, a, b)?),
                },
            }
        }
        Kind::SetLGateOutcome => Op::SetLGateOutcome {
            outcome: *pick(&OUTCOMES, b)?,
        },
        Kind::SetGalaxySetting => Op::SetGalaxySetting {
            setting: match b % 4 {
                0 => GalaxySetting::Difficulty("cadet".to_owned()),
                1 => GalaxySetting::DifficultyAdjustedAiModifiers(b % 8 < 4),
                2 => GalaxySetting::CrisisStrength(f64::from(b % 100) / 4.0),
                _ => GalaxySetting::VictoryYear(300 + b % 400),
            },
        },
        Kind::SetSurveyedBodies => {
            let text = entity_text(session, EntityKind::System, system);
            Op::SetSurveyedBodies {
                country: country(b / 2)?,
                bodies: ids(&text, "planet"),
                surveyed: b % 2 == 0,
            }
        }
        Kind::AddVisitedSystems => {
            let (country, new) = unvisited(session, systems, b)?;
            Op::AddVisitedSystems {
                country,
                systems: vec![*pick(&new, a)?, system],
            }
        }
        Kind::SetEmpireMapColors => Op::SetEmpireMapColors {
            country: empire(a)?.id,
            colors: match b % 3 {
                0 => None,
                _ => Some(MapColorPair {
                    border: (*pick(&COLOURS, b)?).to_owned(),
                    fill: (*pick(&COLOURS, b / 4)?).to_owned(),
                }),
            },
        },
        Kind::SetEmpireFlag => Op::SetEmpireFlag {
            country: empire(a)?.id,
            flag: EmpireFlag {
                icon_category: "blocky".to_owned(),
                icon_file: format!("flag_blocky_{}.dds", 10 + b % 9),
                background: "flag_BG_12.dds".to_owned(),
                primary: (*pick(&COLOURS, b)?).to_owned(),
                secondary: (*pick(&COLOURS, b / 4)?).to_owned(),
            },
        },
        Kind::AddEventTarget => Op::AddEventTarget {
            name: format!("sgf_fuzz_target_{}", b / 3 % 20),
            target: match b % 3 {
                0 => EventTargetOf::System { system },
                1 => EventTargetOf::Country {
                    country: country(a)?,
                },
                _ => EventTargetOf::Body {
                    body: sample.body(session, &ANY_BODY, a, any)?.0,
                },
            },
        },
        Kind::AddFlag => Op::AddFlag {
            holder: match b % 4 {
                0 => FlagHolder::Galaxy,
                1 => FlagHolder::System { system },
                2 => FlagHolder::Country {
                    country: country(a)?,
                },
                _ => FlagHolder::Body {
                    body: sample.body(session, &ANY_BODY, a, any)?.0,
                },
            },
            name: format!("sgf_fuzz_flag_{}", b / 4 % 20),
        },
        Kind::RemoveFlag => {
            let (holder, name) = match b % 4 {
                0 => (
                    FlagHolder::Galaxy,
                    pick(&graph.global_flags, b / 4)?.name.clone(),
                ),
                1 => (
                    FlagHolder::System { system },
                    pick(&node.flags, b / 4)?.name.clone(),
                ),
                2 => {
                    let holder = pick(&graph.countries, a)?;
                    let country = holder.id;
                    let name = pick(&holder.flags, b / 4)?.name.clone();
                    (FlagHolder::Country { country }, name)
                }
                _ => {
                    let (body, _) = sample.body(session, &ANY_BODY, a, |page| page.flags > 0)?;
                    let text = entity_text(session, EntityKind::Planet, body);
                    let flags = block(&text, "flags");
                    let (name, _) = pick(&flags, b / 4)?.split_once('=')?;
                    (FlagHolder::Body { body }, name.to_owned())
                }
            };
            Op::RemoveFlag { holder, name }
        }
        Kind::AddPrecursor => {
            let body = sample.body(session, &BODIES, a, any)?.0;
            precursor(b, empire(b / STARTS)?.id, Some(body), true)
        }
        Kind::RemovePrecursor => {
            let of =
                |country: u32| (0..STARTS).map(move |which| precursor(which, country, None, false));
            let mut held = (graph.countries.iter())
                .filter(|country| country.flags.iter().any(|f| f.name.ends_with("_intro")))
                .flat_map(|country| of(country.id))
                .filter(|op| session.refusal(op).is_none());
            held.next()?
        }
        Kind::Batch => {
            let first = *pick(&BATCHED, b)?;
            let second = *pick(&BATCHED, b / 6)?;
            Op::Batch {
                description: Message::text("Fuzz batch"),
                ops: [(first, a, b / 36), (second, a, b / 7)]
                    .into_iter()
                    .filter_map(|step| super::op(sample, session, step))
                    .collect(),
            }
        }
        other => panic!("{other:?} is another module's"),
    })
}
