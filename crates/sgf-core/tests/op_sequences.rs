//! Random sequences of edits on the sample saves, each edit aimed at what the save holds at
//! that step: every edit leaves bytes the scanner reads, a refused one writes nothing, the
//! sequence leaves every link between the parts of the save standing, undoing them all
//! gives back the bytes the save opened with, and redoing them all the bytes the sequence
//! wrote.

use std::env;
use std::str::FromStr;

use sgf_core::date::GameDate;
use sgf_core::entity::{EntityKind, PlanetPage};
use sgf_core::ops::{
    ClassChange, ConvertedDistrict, DistrictChange, Kinds, Op, PlanetClassRule, StarBody,
    SystemHeight, SystemSpec,
};
use sgf_core::session::Session;
use sgf_core::views::DocumentKind;
use sgf_core::views::details::BodyRole;
use strum::{EnumIter, VariantNames};

use crate::common;
use crate::op_sequences_empires;
use common::entity_text;
use common::examples::bodies::built_world;
use common::spec::small;

mod contents;
mod galaxy;
mod run;
mod sample;

use run::run;
use sample::{Sample, building, ids, unvisited};

/// How many sequences to run on each sample, and the seed they come from.
const CASES: &str = "SGF_SEQUENCES";
const SEED: &str = "SGF_SEQUENCES_SEED";

/// Which edit a step makes, named for its op. A step's two numbers pick its target and its
/// values. Kinds that work on the same thing stand together, because half a sequence's steps
/// come from kinds near each other.
#[derive(Clone, Copy, Debug, PartialEq, EnumIter, VariantNames)]
#[allow(clippy::enum_variant_names)]
pub enum Kind {
    MoveSystem,
    MoveSystems,
    SwapSystems,
    RotateSystems,
    SetSystemHeights,
    AddLane,
    AddLanes,
    AddLanePairs,
    RemoveLane,
    RemoveLanes,
    RemoveLanePairs,
    IsolateSystem,
    IsolateSystems,
    NormaliseLaneLength,
    NormaliseLaneLengths,
    AddNebula,
    RemoveNebula,
    MoveNebula,
    SetNebulaRadius,
    RenameNebula,
    SetNebulaTurbulent,
    SetStarClass,
    SetBodySize,
    SetBodyClass,
    SetBodyLandscape,
    SetBodyModel,
    SetBodyRing,
    RenameBody,
    AddDeposit,
    RemoveDeposit,
    AddBodyModifier,
    RemoveBodyModifier,
    AddBody,
    MoveBody,
    SetBodyParent,
    MoveBodyToSystem,
    DeleteBody,
    RemoveColony,
    SetSurveyed,
    SetSurveyedBodies,
    AddAnomaly,
    RemoveAnomaly,
    AddDigSite,
    RemoveDigSite,
    AddPrecursor,
    RemovePrecursor,
    AddEventTarget,
    AddFlag,
    RemoveFlag,
    AddSystemFromSpec,
    RenameSystem,
    ReplaceSystemFromSpec,
    RemoveSystem,
    RemoveSystems,
    DeleteSystem,
    SetSystemOwner,
    AddVisitedSystem,
    AddVisitedSystems,
    AddHabitat,
    AddMegastructure,
    RemoveMegastructure,
    DeleteMegastructure,
    MoveMegastructure,
    SetMegastructureType,
    AddRingWorld,
    DeleteRingWorld,
    AddWormholePair,
    MoveWormhole,
    RemoveWormholePair,
    AddOrbitalLine,
    RemoveOrbitalLine,
    AddBelt,
    RemoveBelt,
    SetBeltRadius,
    SetBeltKind,
    SetInnerRadius,
    MoveFleet,
    DeleteFleet,
    RenameEmpire,
    SetEmpireFlag,
    SetEmpireMapColors,
    SetStoredResource,
    SetTechnologies,
    SetCurrentResearch,
    SetStoredResearch,
    SetTechnologyOnOffer,
    AddRelic,
    RemoveRelic,
    MoveRelic,
    RemoveTruce,
    SetOverlord,
    DeleteWar,
    RemoveFromWar,
    AddToFederation,
    RemoveFromFederation,
    SetFederationPresident,
    AddWarInHeaven,
    SetEmpireEthics,
    AddCivic,
    RemoveCivic,
    AddSpeciesTrait,
    RemoveSpeciesTrait,
    SetPreFtlAge,
    DeletePreFtl,
    SetLeaderLevel,
    SetLeaderAge,
    SetLeaderTier,
    SetLeaderImmortal,
    RenameLeader,
    AddLeaderTrait,
    RemoveLeaderTrait,
    RecruitLeader,
    AddLeader,
    AddParagon,
    AddGray,
    RemoveLeader,
    SetLeaderEmpire,
    SetDate,
    SetGalaxySetting,
    SetLGateOutcome,
    Batch,
}

/// The ops of a save no sequence draws, each with its reason.
const LEFT_OUT: [(&str, &str); 0] = [];

/// How many times as often as another a step makes `kind`: an added system because the other
/// edits aim at one when there is one, and an owner because that edit hands over, gives and
/// takes away a system.
fn weight(kind: Kind) -> usize {
    match kind {
        Kind::AddSystemFromSpec | Kind::SetSystemOwner => 3,
        _ => 1,
    }
}

pub type Step = (Kind, u32, u32);

/// A system's class and its star body's.
const STARS: [(&str, &str); 7] = [
    ("sc_g", "pc_g_star"),
    ("sc_k", "pc_k_star"),
    ("sc_m", "pc_m_star"),
    ("sc_b", "pc_b_star"),
    ("sc_pulsar", "pc_pulsar"),
    ("sc_neutron_star", "pc_neutron_star"),
    ("sc_black_hole", "pc_black_hole"),
];

/// What the install says of each class, as the app sends it: who may take it and how many
/// models it has.
const CLASSES: [(&str, ClassChange, u32); 12] = [
    ("pc_continental", ClassChange::Any, 4),
    ("pc_ocean", ClassChange::Any, 3),
    ("pc_arid", ClassChange::Any, 3),
    ("pc_tropical", ClassChange::Any, 3),
    ("pc_desert", ClassChange::Any, 3),
    ("pc_tundra", ClassChange::Any, 3),
    ("pc_barren", ClassChange::Uncolonised, 3),
    ("pc_barren_cold", ClassChange::Uncolonised, 3),
    ("pc_frozen", ClassChange::Uncolonised, 3),
    ("pc_molten", ClassChange::Uncolonised, 3),
    ("pc_toxic", ClassChange::Uncolonised, 3),
    ("pc_gas_giant", ClassChange::Uncolonised, 5),
];

const RINGS: [&str; 2] = ["pc_ringworld_habitable", "pc_shattered_ring_habitable"];
const LANDSCAPES: [&str; 3] = ["pc_junkheap", "pc_gaia", "pc_nuked"];
const DEPOSITS: [&str; 3] = ["d_minerals_3", "d_energy_2", "d_physics_1"];
const MODIFIERS: [&str; 3] = [
    "terraforming_candidate",
    "mineral_poor",
    "sgf_fuzz_modifier",
];
const DAYS: [i32; 3] = [-1, 360, 1800];

pub fn pick<T>(items: &[T], at: u32) -> Option<&T> {
    items.get(at as usize % items.len().max(1))
}

fn rule(class: &str) -> Option<PlanetClassRule> {
    let (class, change, models) = CLASSES.iter().find(|(name, ..)| *name == class)?;
    Some(PlanetClassRule {
        class: (*class).to_owned(),
        change: change.clone(),
        models: *models,
    })
}

/// A ring a colony settles made the other kind, half its district types converted and the
/// others gone.
fn ring_change(sample: &Sample, session: &Session, a: u32, b: u32) -> Option<Op> {
    let ring = |page: &PlanetPage| RINGS.contains(&page.class.as_str());
    let (body, page) = sample.body(session, &BODIES, a, ring)?;
    let to = RINGS.into_iter().find(|&class| class != page.class)?;
    let held = page.colony.map(|colony| colony.districts);
    let districts = held.unwrap_or_default().into_iter().zip(b..);
    Some(Op::SetBodyClass {
        body,
        from: built_world(&page.class)?,
        to: built_world(to)?,
        districts: districts
            .map(|(district, at)| DistrictChange {
                from: district.kind,
                to: (at % 2 == 0).then(|| ConvertedDistrict {
                    kind: "district_sgf_fuzz".to_owned(),
                    ratio: 0.5,
                }),
            })
            .collect(),
        model: b.is_multiple_of(3).then(|| "sgf_fuzz_entity".to_owned()),
    })
}

fn any(_: &PlanetPage) -> bool {
    true
}

/// A small system to add at one of the sample's clear places.
fn fuzz_spec(sample: &Sample, a: u32, b: u32) -> Option<SystemSpec> {
    let &(spot, near) = pick(&sample.spots, b)?;
    Some(small(&format!("Fuzz {}", a % 1000), spot, vec![near]))
}

/// `at` moved by up to 20 either way, in tenths.
fn nudge(at: f64, by: u32) -> f64 {
    at + (f64::from(by % 400) - 200.0) / 10.0
}

const BODIES: [BodyRole; 2] = [BodyRole::Planet, BodyRole::Moon];
const ANY_BODY: [BodyRole; 4] = [
    BodyRole::Primary,
    BodyRole::Star,
    BodyRole::Planet,
    BodyRole::Moon,
];

/// The kind that adds what `kind` renames, replaces or takes out.
fn adding(kind: Kind) -> Option<Kind> {
    Some(match kind {
        Kind::RenameSystem
        | Kind::ReplaceSystemFromSpec
        | Kind::RemoveSystem
        | Kind::RemoveSystems => Kind::AddSystemFromSpec,
        Kind::RemoveBodyModifier => Kind::AddBodyModifier,
        Kind::RemoveAnomaly => Kind::AddAnomaly,
        Kind::RemoveDigSite => Kind::AddDigSite,
        Kind::RemovePrecursor => Kind::AddPrecursor,
        Kind::RemoveMegastructure => Kind::AddMegastructure,
        _ => return None,
    })
}

/// The op `step` makes of what `session` holds now, or the add it needs first when there is
/// nothing for it yet; `None` when it finds no target.
fn op(sample: &Sample, session: &Session, (kind, a, b): Step) -> Option<Op> {
    aimed(sample, session, (kind, a, b)).or_else(|| aimed(sample, session, (adding(kind)?, a, b)))
}

/// The op `step` makes of what `session` holds now, or `None` when it finds no target.
fn aimed(sample: &Sample, session: &Session, (kind, a, b): Step) -> Option<Op> {
    let graph = session.graph();
    let systems: Vec<u32> = graph
        .order
        .iter()
        .copied()
        .filter(|id| graph.systems.contains_key(id))
        .collect();
    let added: Vec<u32> = systems
        .iter()
        .copied()
        .filter(|id| graph.systems[id].added)
        .collect();
    // A third of the time a system the sequence added.
    let system = match pick(&added, a / 3) {
        Some(&system) if a % 3 == 0 => system,
        _ => *pick(&systems, a)?,
    };
    let node = &graph.systems[&system];
    let nebula = a as usize % graph.nebulae.len().max(1);
    Some(match kind {
        Kind::MoveSystem => Op::MoveSystem {
            system,
            x: nudge(node.x, b),
            y: nudge(node.y, b / 400),
        },
        Kind::SwapSystems => Op::SwapSystems {
            system,
            with: *pick(&systems, b)?,
        },
        Kind::AddLane => Op::AddLane {
            a: system,
            b: *pick(&galaxy::unlinked(graph, system), b)?,
            bridge: false,
        },
        Kind::RemoveLane => Op::RemoveLane {
            a: system,
            b: pick(&node.lanes, b)?.to,
        },
        Kind::IsolateSystem => Op::IsolateSystem { system },
        Kind::SetSystemHeights => Op::SetSystemHeights {
            heights: vec![SystemHeight {
                system,
                height: Some(f64::from(b % 200) / 10.0 - 10.0),
            }],
        },
        Kind::MoveNebula => {
            let cloud = graph.nebulae.get(nebula)?;
            Op::MoveNebula {
                index: nebula,
                x: nudge(cloud.x, b),
                y: nudge(cloud.y, b / 400),
            }
        }
        Kind::SetNebulaRadius => Op::SetNebulaRadius {
            index: graph.nebulae.get(nebula).map(|_| nebula)?,
            radius: f64::from(10 + b % 60),
        },
        Kind::RenameNebula => Op::RenameNebula {
            index: graph.nebulae.get(nebula).map(|_| nebula)?,
            name: format!("Fuzz Cloud {}", b % 100),
        },
        Kind::SetNebulaTurbulent => Op::SetNebulaTurbulent {
            nebula: graph.nebulae.get(nebula).map(|_| nebula)?,
            turbulent: b % 2 == 0,
        },
        Kind::SetStarClass => {
            let text = entity_text(session, EntityKind::System, system);
            let (class, body_class) = *pick(&STARS, b)?;
            Op::SetStarClass {
                system,
                class: class.to_owned(),
                bodies: vec![StarBody {
                    body: *ids(&text, "planet").first()?,
                    class: body_class.to_owned(),
                }],
            }
        }
        Kind::SetBodySize => Op::SetBodySize {
            body: sample.body(session, &ANY_BODY, a, any)?.0,
            size: 1 + b % 30,
        },
        Kind::SetBodyClass => {
            if b % 4 == 0
                && let Some(change) = ring_change(sample, session, a, b / 4)
            {
                return Some(change);
            }
            let (body, page) = sample.body(session, &BODIES, a, |p| rule(&p.class).is_some())?;
            Op::SetBodyClass {
                body,
                from: rule(&page.class)?,
                to: rule(pick(&CLASSES, b)?.0)?,
                districts: Vec::new(),
                model: None,
            }
        }
        Kind::SetBodyLandscape => {
            let (body, page) = sample.body(session, &ANY_BODY, a, any)?;
            Op::SetBodyLandscape {
                body,
                landscape: match page.landscape {
                    Some(_) if b % 2 == 0 => None,
                    _ => Some((*pick(&LANDSCAPES, b)?).to_owned()),
                },
            }
        }
        Kind::SetBodyRing => Op::SetBodyRing {
            body: sample.body(session, &BODIES, a, any)?.0,
            ring: b % 2 == 0,
        },
        Kind::MoveBody => {
            let (body, page) = sample.body(session, &BODIES, a, |p| p.system.is_some())?;
            Op::MoveBody {
                system: page.system?,
                body,
                radius: 15.0 + f64::from(b % 2000) / 10.0,
                angle: f64::from(b / 2000 % 3600) / 10.0,
            }
        }
        Kind::RenameBody => Op::RenameBody {
            body: sample.body(session, &BODIES, a, any)?.0,
            name: format!("Fuzz {}", b % 1000),
        },
        Kind::AddDeposit => Op::AddDeposit {
            body: sample.body(session, &ANY_BODY, a, any)?.0,
            kind: (*pick(&DEPOSITS, b)?).to_owned(),
        },
        Kind::RemoveDeposit => {
            let (_, page) = sample.body(session, &ANY_BODY, a, |p| !p.deposits.is_empty())?;
            Op::RemoveDeposit {
                deposit: pick(&page.deposits, b)?.id,
            }
        }
        Kind::AddBodyModifier => Op::AddBodyModifier {
            body: sample.body(session, &BODIES, a, any)?.0,
            modifier: (*pick(&MODIFIERS, b)?).to_owned(),
            days: vec![*pick(&DAYS, b / 3)?],
            feature: None,
            flags: Vec::new(),
        },
        Kind::RemoveBodyModifier => {
            let (body, page) =
                sample.body(session, &BODIES, a, |p| !p.timed_modifiers.is_empty())?;
            Op::RemoveBodyModifier {
                body,
                modifier: pick(&page.timed_modifiers, b)?.modifier.clone(),
                feature: None,
                flags: Vec::new(),
            }
        }
        Kind::DeleteBody => Op::DeleteBody {
            body: sample.body(session, &BODIES, a, any)?.0,
        },
        Kind::AddSystemFromSpec => Op::AddSystemFromSpec {
            spec: fuzz_spec(sample, a, b)?,
        },
        Kind::RenameSystem => Op::RenameSystem {
            system: *pick(&added, a)?,
            name: format!("Fuzz Renamed {}", b % 1000),
        },
        Kind::RemoveSystem => Op::RemoveSystem {
            system: *pick(&added, a)?,
        },
        Kind::DeleteSystem => Op::DeleteSystem { system },
        Kind::SetSystemOwner => {
            let of = |owned: bool| -> Vec<u32> {
                let systems = systems.iter().copied();
                systems
                    .filter(|id| graph.systems[id].owner.is_some() == owned)
                    .collect()
            };
            let country = pick(&graph.countries, b / 4)?.id;
            let (system, country) = match b % 4 {
                0 | 1 => (*pick(&of(true), a)?, None),
                2 => (*pick(&of(true), a)?, Some(country)),
                _ => (*pick(&of(false), a)?, Some(country)),
            };
            Op::SetSystemOwner { system, country }
        }
        Kind::SetSurveyed => Op::SetSurveyed {
            country: pick(&graph.countries, b / 2)?.id,
            body: sample.body(session, &ANY_BODY, a, any)?.0,
            surveyed: b % 2 == 0,
        },
        Kind::AddVisitedSystem => {
            let (country, new) = unvisited(session, &systems, b)?;
            Op::AddVisitedSystem {
                country,
                system: *pick(&new, a)?,
            }
        }
        Kind::MoveFleet => Op::MoveFleet {
            fleet: *pick(&sample.fleets, b)?,
            system,
            at: (nudge(0.0, a), nudge(0.0, b)),
            body: None,
        },
        Kind::DeleteFleet => Op::DeleteFleet {
            fleet: *pick(&sample.fleets, b)?,
        },
        Kind::SetDate => Op::SetDate {
            date: GameDate::START.add_days(i64::from(b % 200_000) - 100_000)?,
        },
        Kind::MoveSystems
        | Kind::RotateSystems
        | Kind::AddLanes
        | Kind::AddLanePairs
        | Kind::RemoveLanes
        | Kind::RemoveLanePairs
        | Kind::IsolateSystems
        | Kind::NormaliseLaneLength
        | Kind::NormaliseLaneLengths
        | Kind::AddNebula
        | Kind::RemoveNebula
        | Kind::SetSurveyedBodies
        | Kind::AddPrecursor
        | Kind::RemovePrecursor
        | Kind::AddEventTarget
        | Kind::AddFlag
        | Kind::RemoveFlag
        | Kind::ReplaceSystemFromSpec
        | Kind::RemoveSystems
        | Kind::AddVisitedSystems
        | Kind::SetEmpireFlag
        | Kind::SetEmpireMapColors
        | Kind::SetGalaxySetting
        | Kind::SetLGateOutcome
        | Kind::Batch => {
            return galaxy::op(sample, session, (&systems, system), (kind, a, b));
        }
        Kind::SetBodyModel
        | Kind::AddBody
        | Kind::SetBodyParent
        | Kind::MoveBodyToSystem
        | Kind::RemoveColony
        | Kind::AddAnomaly
        | Kind::RemoveAnomaly
        | Kind::AddDigSite
        | Kind::RemoveDigSite
        | Kind::AddHabitat
        | Kind::AddMegastructure
        | Kind::RemoveMegastructure
        | Kind::DeleteMegastructure
        | Kind::MoveMegastructure
        | Kind::SetMegastructureType
        | Kind::AddRingWorld
        | Kind::DeleteRingWorld
        | Kind::AddWormholePair
        | Kind::MoveWormhole
        | Kind::RemoveWormholePair
        | Kind::AddOrbitalLine
        | Kind::RemoveOrbitalLine
        | Kind::AddBelt
        | Kind::RemoveBelt
        | Kind::SetBeltRadius
        | Kind::SetBeltKind
        | Kind::SetInnerRadius => {
            return contents::op(sample, session, (&systems, system), (kind, a, b));
        }
        Kind::RenameEmpire
        | Kind::SetStoredResource
        | Kind::SetTechnologies
        | Kind::SetCurrentResearch
        | Kind::SetStoredResearch
        | Kind::SetTechnologyOnOffer
        | Kind::AddRelic
        | Kind::RemoveRelic
        | Kind::MoveRelic
        | Kind::RemoveTruce
        | Kind::SetOverlord
        | Kind::DeleteWar
        | Kind::RemoveFromWar
        | Kind::AddToFederation
        | Kind::RemoveFromFederation
        | Kind::SetFederationPresident
        | Kind::AddWarInHeaven
        | Kind::SetLeaderLevel
        | Kind::SetLeaderAge
        | Kind::SetLeaderTier
        | Kind::SetLeaderImmortal
        | Kind::RenameLeader
        | Kind::SetEmpireEthics
        | Kind::AddCivic
        | Kind::RemoveCivic
        | Kind::AddLeaderTrait
        | Kind::RemoveLeaderTrait
        | Kind::AddSpeciesTrait
        | Kind::RemoveSpeciesTrait
        | Kind::SetPreFtlAge
        | Kind::DeletePreFtl => return op_sequences_empires::op(session, (kind, a, b)),
        Kind::RecruitLeader
        | Kind::AddLeader
        | Kind::AddParagon
        | Kind::AddGray
        | Kind::RemoveLeader
        | Kind::SetLeaderEmpire => return op_sequences_empires::op(session, (kind, a, b)),
    })
}

/// The number the variable `name` holds, or `usual` when it is unset.
fn asked<T: FromStr>(name: &str, usual: T) -> T {
    let Ok(value) = env::var(name) else {
        return usual;
    };
    (value.parse()).unwrap_or_else(|_| panic!("{name}={value} is not a number"))
}

#[test]
fn edits_on_the_4_6_sample_scan_undo_and_redo_exactly() {
    let sample = Sample::new(
        "4.6",
        building(common::SAMPLE_4_6, common::open_4_6()),
        true,
    );
    run(&sample, asked(SEED, 46), asked(CASES, 13), 10);
}

#[test]
fn edits_on_the_4_5_sample_scan_undo_and_redo_exactly() {
    let sample = Sample::new(
        "4.5",
        building(common::SAMPLE_4_5, common::open_4_5()),
        false,
    );
    run(&sample, asked(SEED, 45), asked(CASES, 13), 10);
}

#[test]
fn a_sequence_draws_every_op_of_a_save_or_says_why_not() {
    for name in Op::VARIANTS {
        let drawn = Kind::VARIANTS.contains(name);
        let left_out = LEFT_OUT.iter().any(|(left, _)| left == name);
        let of_save = Kinds::of_op(name).contains(DocumentKind::Save);
        assert_eq!(
            usize::from(drawn) + usize::from(left_out),
            usize::from(of_save),
            "{name} joins Kind, or LEFT_OUT with a reason"
        );
    }
}
