//! The edits of what a system holds, its bodies, belts, orbit lines, wormholes, dig sites and
//! megastructures, that `op_sequences` draws.

use sgf_core::entity::EntityKind;
use sgf_core::ops::{
    HabitatOrbital, MegastructurePlace, NewBody, NewBypass, NewMegastructure,
    NewMegastructurePlace, Op, Parent,
};
use sgf_core::projections::galaxy::BypassLink;
use sgf_core::session::Session;
use sgf_core::views::OrbitPlacement;

use super::sample::{block, ids};
use super::{ANY_BODY, BODIES, CLASSES, Kind, Sample, Step, any, nudge, pick};
use crate::common::edit::base_marks;
use crate::common::entity_text;
use crate::common::examples::{chors_ring, sol_habitat, sol_shipyard};

const MODELS: [&str; 2] = ["ocean_paradise_planet_01_entity", "gas_giant_01_entity"];
const BELTS: [&str; 3] = ["rocky_asteroid_belt", "icy_asteroid_belt", "sgf_fuzz_belt"];
const CATEGORIES: [&str; 2] = ["asteroid_uninhabitable_category", "sgf_fuzz_category"];
const SITES: [&str; 2] = ["site_lost_moments", "sgf_fuzz_site"];
/// The types an edited megastructure becomes.
const STAGES: [&str; 3] = ["think_tank_3", "orbital_ring_tier_1", "gateway_final"];

/// A place about a body or a system's centre.
fn placed(b: u32) -> OrbitPlacement {
    OrbitPlacement {
        radius: 15.0 + f64::from(b % 2000) / 10.0,
        angle: f64::from(b / 2000 % 3600) / 10.0,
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
    let text = |system: u32| entity_text(session, EntityKind::System, system);
    // From `system` on, the first system whose text gives `held` something.
    let holding = |held: &dyn Fn(&str) -> Vec<u32>| {
        let start = systems.iter().position(|&id| id == system)?;
        let mut turned = systems[start..].iter().chain(&systems[..start]);
        turned.find_map(|&id| {
            let found = held(&text(id));
            (!found.is_empty()).then_some((id, found))
        })
    };
    let listing = |key: &'static str| holding(&|text| ids(text, key));
    // A system's belts by their place in its list.
    let belt = || {
        let (system, belts) = holding(&|text| {
            let belts = block(text, "asteroid_belts");
            let types = belts.iter().filter(|line| line.starts_with("type="));
            (0..).zip(types).map(|(place, _)| place).collect()
        })?;
        Some((system, *pick(&belts, b)? as usize))
    };
    let place = placed(b);
    let body = |at: u32| sample.body(session, &BODIES, at, any);
    let megastructure = || {
        let (_, rows) = listing("megastructures")?;
        // The last is the newest.
        rows.iter().rev().nth(b as usize % rows.len()).copied()
    };
    Some(match kind {
        Kind::AddBody => {
            // A third are moons of a body the other steps aim at too.
            let host = (b % 3 == 0).then(|| body(a)).flatten();
            Op::AddBody {
                system: host
                    .as_ref()
                    .map_or(Some(system), |(_, page)| page.system)?,
                spec: NewBody {
                    class: pick(&CLASSES, b)?.0.to_owned(),
                    size: 1 + b % 25,
                    moon_of: host.map(|(host, _)| host),
                    deposits: vec!["d_minerals_2".to_owned(); b as usize / 3 % 3],
                    ring: b % 7 == 0,
                    ..NewBody::default()
                },
                at: place,
            }
        }
        Kind::SetBodyParent => {
            let (body, page) = body(a)?;
            let system = page.system?;
            let parent = match b % 3 {
                0 => Parent::Centre,
                _ => Parent::Body(*pick(&ids(&text(system), "planet"), b / 3)?),
            };
            Op::SetBodyParent {
                system,
                body,
                parent,
                radius: place.radius,
                angle: place.angle,
            }
        }
        Kind::MoveBodyToSystem => {
            // A third of the time to a system the sequence added.
            let added = systems.iter().filter(|id| graph.systems[id].added);
            let added: Vec<u32> = added.copied().filter(|_| b % 3 == 0).collect();
            Op::MoveBodyToSystem {
                body: body(a)?.0,
                to: *pick(&added, b / 3).or_else(|| pick(systems, b))?,
                at: (b % 2 == 0).then_some(place),
            }
        }
        Kind::SetBodyModel => Op::SetBodyModel {
            body: body(a)?.0,
            entity: match b % 3 {
                0 => None,
                _ => Some((*pick(&MODELS, b)?).to_owned()),
            },
        },
        Kind::RemoveColony => Op::RemoveColony {
            body: sample
                .body(session, &BODIES, a, |page| page.colony.is_some())?
                .0,
        },
        Kind::AddDigSite => Op::AddDigSite {
            body: body(a)?.0,
            site_type: (*pick(&SITES, b)?).to_owned(),
            difficulty: b as i32 / 2 % 5,
            days: None,
        },
        Kind::RemoveDigSite => {
            let (_, page) = sample.body(session, &BODIES, a, |page| page.dig_site.is_some())?;
            Op::RemoveDigSite {
                site: page.dig_site?.id,
            }
        }
        Kind::AddAnomaly => Op::AddAnomaly {
            body: body(a)?.0,
            category: (*pick(&CATEGORIES, b)?).to_owned(),
        },
        Kind::RemoveAnomaly => Op::RemoveAnomaly {
            body: sample
                .body(session, &ANY_BODY, a, |page| page.anomaly.is_some())?
                .0,
        },
        Kind::AddOrbitalLine => Op::AddOrbitalLine {
            system,
            orbit: place.radius,
            around: match b % 2 {
                0 => None,
                _ => Some(*pick(&ids(&text(system), "planet"), b / 2)?),
            },
        },
        Kind::RemoveOrbitalLine => {
            let (system, lines) = listing("orbital_line")?;
            Op::RemoveOrbitalLine {
                system,
                line: *pick(&lines, b)?,
            }
        }
        Kind::AddBelt => Op::AddBelt {
            system,
            kind: (*pick(&BELTS, b)?).to_owned(),
            radius: place.radius,
        },
        Kind::RemoveBelt => {
            let (system, index) = belt()?;
            Op::RemoveBelt { system, index }
        }
        Kind::SetBeltRadius => {
            let (system, index) = belt()?;
            Op::SetBeltRadius {
                system,
                index,
                radius: place.radius,
            }
        }
        Kind::SetBeltKind => {
            let (system, index) = belt()?;
            Op::SetBeltKind {
                system,
                index,
                kind: (*pick(&BELTS, b / 7)?).to_owned(),
            }
        }
        Kind::SetInnerRadius => Op::SetInnerRadius {
            system,
            radius: f64::from(150 + b % 400),
        },
        Kind::AddWormholePair => Op::AddWormholePair {
            a: system,
            b: *pick(systems, b)?,
            at: None,
        },
        Kind::MoveWormhole => {
            let (_, wormholes) = listing("natural_wormholes")?;
            Op::MoveWormhole {
                wormhole: *pick(&wormholes, b)?,
                radius: place.radius,
                angle: place.angle,
            }
        }
        Kind::RemoveWormholePair => {
            let pairs: Vec<(u32, u32)> = (graph.bypasses.iter())
                .filter_map(|link| match *link {
                    BypassLink::Wormhole { a, b } => Some((a, b)),
                    _ => None,
                })
                .collect();
            let &(a, b) = pick(&pairs, b)?;
            Op::RemoveWormholePair { a, b }
        }
        Kind::AddHabitat => {
            let Op::AddHabitat { mut habitat, .. } = sol_habitat() else {
                panic!("a habitat");
            };
            habitat.orbital = (b % 2 == 0).then(|| HabitatOrbital {
                kind: "habitat_major_orbital".to_owned(),
                owner: Some(graph.countries[0].id),
                culture: None,
                name: None,
                system_name: None,
            });
            Op::AddHabitat {
                body: sample.body(session, &ANY_BODY, a, any)?.0,
                habitat,
            }
        }
        Kind::AddRingWorld => {
            let owner = (b % 2 == 0).then_some(pick(&graph.countries, b / 2)?.id);
            let Op::AddRingWorld { ring, .. } = chors_ring(owner) else {
                panic!("a ring world");
            };
            Op::AddRingWorld {
                system,
                owner,
                ring,
            }
        }
        Kind::DeleteRingWorld => {
            let ringed = |id: &u32| {
                let bodies = graph.systems[id].bodies.iter().flatten();
                bodies.clone().any(|body| body.class.contains("ringworld"))
            };
            let ringed: Vec<u32> = systems.iter().copied().filter(ringed).collect();
            Op::DeleteRingWorld {
                system: *pick(&ringed, a)?,
                radius: (b % 2 == 0).then_some(45.0),
                rings: None,
            }
        }
        Kind::AddMegastructure => {
            let owner = (b % 2 == 0).then_some(pick(&graph.countries, b / 6)?.id);
            let on = |flags: &[&str]| {
                Some(NewMegastructurePlace::Body {
                    body: *pick(&ids(&text(system), "planet"), b / 6)?,
                    body_flags: flags.iter().map(|&flag| flag.to_owned()).collect(),
                    star_only: false,
                })
            };
            let spec = match b % 3 {
                0 => NewMegastructure {
                    kind: "gateway_final".to_owned(),
                    at: MegastructurePlace::Free {
                        x: nudge(0.0, b),
                        y: -260.0,
                    }
                    .into(),
                    owner,
                    bypass: Some(NewBypass {
                        kind: "gateway".to_owned(),
                        active: b % 4 < 2,
                    }),
                    ..NewMegastructure::default()
                },
                1 => NewMegastructure {
                    kind: "think_tank_3".to_owned(),
                    at: on(&["has_megastructure"])?,
                    owner,
                    ..NewMegastructure::default()
                },
                _ => {
                    let Op::AddMegastructure { spec, .. } = sol_shipyard() else {
                        panic!("a megastructure");
                    };
                    NewMegastructure {
                        at: on(&[])?,
                        owner,
                        ..spec
                    }
                }
            };
            Op::AddMegastructure { system, spec }
        }
        Kind::RemoveMegastructure => {
            let (_, rows) = holding(&|text| {
                let rows = ids(text, "megastructures").into_iter();
                rows.filter(|id| !sample.megastructures.contains(id))
                    .collect()
            })?;
            Op::RemoveMegastructure {
                megastructure: *pick(&rows, b)?,
            }
        }
        Kind::DeleteMegastructure => Op::DeleteMegastructure {
            megastructure: megastructure()?,
            dismantle: None,
            marks: base_marks(),
        },
        Kind::MoveMegastructure => {
            let id = megastructure()?;
            let standing = session.save("fuzz").ok()?.megastructure_standing(id)?;
            Op::MoveMegastructure {
                megastructure: id,
                at: match standing.body {
                    None => MegastructurePlace::Free {
                        x: nudge(0.0, b),
                        y: nudge(200.0, b / 400),
                    },
                    Some(_) => MegastructurePlace::Body {
                        body: *pick(&ids(&text(standing.system), "planet"), b / 3)?,
                    },
                },
                marks: base_marks(),
            }
        }
        Kind::SetMegastructureType => {
            let id = megastructure()?;
            let held = session.save("fuzz").ok()?.megastructure_kind(id)?;
            let kind = (*pick(&STAGES, b)?).to_owned();
            Op::SetMegastructureType {
                megastructure: id,
                kinds: vec![held, kind.clone()],
                kind,
                marks: base_marks(),
                from: Default::default(),
                to: Default::default(),
            }
        }
        other => panic!("{other:?} is another module's"),
    })
}
