//! Random sequences of edits on the sample saves, each edit aimed at what the save holds at
//! that step: every edit leaves bytes the scanner reads, a refused one writes nothing, the
//! sequence leaves every link between the parts of the save standing,
//! undoing them all gives back the bytes the save opened with, and redoing them all the
//! bytes the sequence wrote.

use std::cell::Cell;

use proptest::prelude::*;
use proptest::test_runner::{Config, RngSeed, TestCaseError, TestRunner};
use sgf_core::date::GameDate;
use sgf_core::entity::{PlanetPage, get_government, get_leaders, get_planet_page};
use sgf_core::ops::{ClassChange, NewName, Op, PlanetClassRule, StarBody, SystemHeight};
use sgf_core::projections::galaxy::SystemNode;
use sgf_core::scan::scan;
use sgf_core::session::Session;
use sgf_core::views::details::BodyRole;

use crate::common;
use common::line_diff::line_diff;
use common::references::introduced;
use common::spec::small;
use common::{current, holds};

/// Which edit a step makes. The step's two numbers pick its target and its values.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    MoveSystem,
    SwapSystems,
    AddLane,
    RemoveLane,
    IsolateSystem,
    SetSystemHeights,
    MoveNebula,
    SetNebulaRadius,
    RenameNebula,
    SetNebulaTurbulent,
    SetStarClass,
    SetBodySize,
    SetBodyClass,
    SetBodyLandscape,
    SetBodyRing,
    MoveBody,
    RenameBody,
    AddDeposit,
    RemoveDeposit,
    AddBodyModifier,
    RemoveBodyModifier,
    DeleteBody,
    AddSystemFromSpec,
    RenameSystem,
    RemoveSystem,
    DeleteSystem,
    MoveFleet,
    DeleteFleet,
    RenameEmpire,
    SetStoredResource,
    SetLeaderLevel,
    SetLeaderAge,
    RenameLeader,
    SetEmpireEthics,
    AddCivic,
    RemoveCivic,
    SetSurveyed,
    AddVisitedSystem,
    SetDate,
}

/// Every kind once, `AddSystemFromSpec` three times so that the edits of an added system
/// find one often enough.
const KINDS: [Kind; 41] = [
    Kind::MoveSystem,
    Kind::SwapSystems,
    Kind::AddLane,
    Kind::RemoveLane,
    Kind::IsolateSystem,
    Kind::SetSystemHeights,
    Kind::MoveNebula,
    Kind::SetNebulaRadius,
    Kind::RenameNebula,
    Kind::SetNebulaTurbulent,
    Kind::SetStarClass,
    Kind::SetBodySize,
    Kind::SetBodyClass,
    Kind::SetBodyLandscape,
    Kind::SetBodyRing,
    Kind::MoveBody,
    Kind::RenameBody,
    Kind::AddDeposit,
    Kind::RemoveDeposit,
    Kind::AddBodyModifier,
    Kind::RemoveBodyModifier,
    Kind::DeleteBody,
    Kind::AddSystemFromSpec,
    Kind::AddSystemFromSpec,
    Kind::AddSystemFromSpec,
    Kind::RenameSystem,
    Kind::RemoveSystem,
    Kind::DeleteSystem,
    Kind::MoveFleet,
    Kind::DeleteFleet,
    Kind::RenameEmpire,
    Kind::SetStoredResource,
    Kind::SetLeaderLevel,
    Kind::SetLeaderAge,
    Kind::RenameLeader,
    Kind::SetEmpireEthics,
    Kind::AddCivic,
    Kind::RemoveCivic,
    Kind::SetSurveyed,
    Kind::AddVisitedSystem,
    Kind::SetDate,
];

type Step = (Kind, u32, u32);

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

const LANDSCAPES: [&str; 3] = ["pc_junkheap", "pc_gaia", "pc_nuked"];
const DEPOSITS: [&str; 3] = ["d_minerals_3", "d_energy_2", "d_physics_1"];
const MODIFIERS: [&str; 3] = [
    "terraforming_candidate",
    "mineral_poor",
    "sgf_fuzz_modifier",
];
/// In the order the install defines them.
const RESOURCES: [&str; 5] = ["energy", "minerals", "influence", "alloys", "sr_zro"];
const ETHICS: [&str; 4] = [
    "ethic_fanatic_egalitarian",
    "ethic_xenophile",
    "ethic_militarist",
    "ethic_materialist",
];
const CIVICS: [&str; 3] = ["civic_technocracy", "civic_meritocracy", "civic_sgf_fuzz"];
const DAYS: [i32; 3] = [-1, 360, 1800];

/// A body of the save as it opened.
struct Body {
    id: u32,
    system: u32,
    role: BodyRole,
}

/// A sample save and what the generators pick from that a step cannot cheaply read.
struct Sample {
    label: &'static str,
    /// The save as it opened, its details not built: many ops rebuild them when they are,
    /// which costs tens of times what writing the bytes does.
    session: Session,
    bodies: Vec<Body>,
    fleets: Vec<u32>,
    /// Clear places for an added system, each with the system nearest it to lay a lane to.
    spots: Vec<((f64, f64), u32)>,
    kinds: Vec<Kind>,
}

impl Sample {
    fn new(label: &'static str, session: Session, delete_system: bool) -> Self {
        let details = common::warm(session.clone()).details().expect("details");
        let graph = session.graph();
        let bodies = graph
            .order
            .iter()
            .filter_map(|&system| Some((system, details.raw(system)?)))
            .flat_map(|(system, raw)| {
                raw.planets.iter().map(move |planet| Body {
                    id: planet.id,
                    system,
                    role: planet.role,
                })
            })
            .collect();
        let fleets = graph
            .order
            .iter()
            .filter_map(|&system| details.raw(system))
            .flat_map(|raw| raw.fleets.iter().map(|fleet| fleet.id))
            .collect();
        let spots = common::free_spots(&session, 6, 40.0)
            .into_iter()
            .map(|(x, y)| {
                let near = graph
                    .systems
                    .values()
                    .min_by(|a, b| distance(a, (x, y)).total_cmp(&distance(b, (x, y))))
                    .expect("a system");
                ((x, y), near.id)
            })
            .collect();
        let kinds = KINDS
            .into_iter()
            .filter(|&kind| delete_system || kind != Kind::DeleteSystem)
            .collect();
        Self {
            label,
            session,
            bodies,
            fleets,
            spots,
            kinds,
        }
    }

    /// The first of up to 32 bodies of `roles`, from the `at`th on, whose page `wanted`
    /// accepts.
    fn body(
        &self,
        session: &Session,
        roles: &[BodyRole],
        at: u32,
        wanted: impl Fn(&PlanetPage) -> bool,
    ) -> Option<(u32, PlanetPage)> {
        let ids: Vec<u32> = self
            .bodies
            .iter()
            .filter(|body| roles.contains(&body.role))
            .map(|body| body.id)
            .collect();
        let start = at as usize % ids.len().max(1);
        ids.iter()
            .cycle()
            .skip(start)
            .take(ids.len().min(32))
            .find_map(|&id| {
                let page = get_planet_page(session.doc(), id).ok()?;
                wanted(&page).then_some((id, page))
            })
    }
}

fn distance(system: &SystemNode, (x, y): (f64, f64)) -> f64 {
    (system.x - x).hypot(system.y - y)
}

fn pick<T>(items: &[T], at: u32) -> Option<&T> {
    items.get(at as usize % items.len().max(1))
}

fn rule(class: &str) -> Option<PlanetClassRule> {
    let &(class, change, models) = CLASSES.iter().find(|(name, ..)| *name == class)?;
    Some(PlanetClassRule {
        class: class.to_owned(),
        change,
        models,
    })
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

/// The op `step` makes of what `session` holds now, or `None` when it finds no target.
fn op(sample: &Sample, session: &Session, (kind, a, b): Step) -> Option<Op> {
    let graph = session.graph();
    let systems: Vec<u32> = graph
        .order
        .iter()
        .copied()
        .filter(|id| graph.systems.contains_key(id))
        .collect();
    let system = *pick(&systems, a)?;
    let node = &graph.systems[&system];
    let nebula = a as usize % graph.nebulae.len().max(1);
    let added: Vec<u32> = systems
        .iter()
        .copied()
        .filter(|id| graph.systems[id].added)
        .collect();
    let any = |_: &PlanetPage| true;
    let empires = || -> Vec<u32> {
        graph
            .countries
            .iter()
            .filter(|country| country.country_type == "default")
            .map(|country| country.id)
            .collect()
    };
    let leader = || {
        let leaders = get_leaders(session.doc(), graph, *pick(&empires(), a)?).ok()?;
        pick(&leaders, a / 64).map(|leader| leader.id)
    };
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
        Kind::AddLane => {
            let mut near: Vec<&SystemNode> = graph
                .systems
                .values()
                .filter(|other| other.id != system && node.lanes.iter().all(|l| l.to != other.id))
                .collect();
            near.sort_by(|p, q| {
                distance(p, node.position())
                    .total_cmp(&distance(q, node.position()))
                    .then(p.id.cmp(&q.id))
            });
            near.truncate(6);
            Op::AddLane {
                a: system,
                b: pick(&near, b)?.id,
                bridge: false,
            }
        }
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
            let primary = sample
                .bodies
                .iter()
                .find(|body| body.system == system && body.role == BodyRole::Primary)?;
            let (class, body_class) = *pick(&STARS, b)?;
            Op::SetStarClass {
                system,
                class: class.to_owned(),
                bodies: vec![StarBody {
                    body: primary.id,
                    class: body_class.to_owned(),
                    picture: None,
                }],
            }
        }
        Kind::SetBodySize => Op::SetBodySize {
            body: sample.body(session, &ANY_BODY, a, any)?.0,
            size: 1 + b % 30,
        },
        Kind::SetBodyClass => {
            let (body, page) = sample.body(session, &BODIES, a, |p| rule(&p.class).is_some())?;
            Op::SetBodyClass {
                body,
                from: rule(&page.class)?,
                to: rule(pick(&CLASSES, b)?.0)?,
                look: None,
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
            name: NewName::Literal(format!("Fuzz {}", b % 1000)),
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
        Kind::AddSystemFromSpec => {
            let &(spot, near) = pick(&sample.spots, b)?;
            Op::AddSystemFromSpec {
                spec: small(&format!("Fuzz {}", a % 1000), spot, vec![near]),
            }
        }
        Kind::RenameSystem => Op::RenameSystem {
            system: *pick(&added, a)?,
            name: format!("Fuzz Renamed {}", b % 1000),
        },
        Kind::RemoveSystem => Op::RemoveSystem {
            system: *pick(&added, a)?,
        },
        Kind::DeleteSystem => Op::DeleteSystem { system },
        Kind::SetSurveyed => Op::SetSurveyed {
            country: pick(&graph.countries, b / 2)?.id,
            body: sample.body(session, &ANY_BODY, a, any)?.0,
            surveyed: b % 2 == 0,
            marks: None,
        },
        Kind::AddVisitedSystem => Op::AddVisitedSystem {
            country: pick(&graph.countries, b)?.id,
            system,
        },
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
        Kind::RenameEmpire => Op::RenameEmpire {
            country: *pick(&empires(), a)?,
            name: format!("Fuzz Empire {}", b % 100),
            value: None,
            custom_name: true,
        },
        Kind::SetStoredResource => {
            let place = b as usize % RESOURCES.len();
            Op::SetStoredResource {
                country: *pick(&empires(), a)?,
                resource: RESOURCES[place].to_owned(),
                // A third of them take the line out, and a third are debts.
                amount: match b / 7 % 3 {
                    0 => 0.0,
                    1 => f64::from(b % 1_000_000) / -1000.0,
                    _ => f64::from(b % 1_000_000) / 1000.0,
                },
                after: RESOURCES[..place].iter().map(|&r| r.to_owned()).collect(),
            }
        }
        Kind::SetLeaderLevel => Op::SetLeaderLevel {
            leader: leader()?,
            level: b % 12 + 1,
        },
        Kind::SetLeaderAge => Op::SetLeaderAge {
            leader: leader()?,
            age: b % 90,
        },
        Kind::RenameLeader => Op::RenameLeader {
            leader: leader()?,
            name: format!("Fuzz Leader {}", b % 100),
        },
        Kind::SetEmpireEthics => {
            let start = b as usize % ETHICS.len();
            let turned = ETHICS[start..].iter().chain(&ETHICS[..start]);
            Op::SetEmpireEthics {
                country: *pick(&empires(), a)?,
                ethics: turned
                    .take(b as usize / 8 % 3 + 1)
                    .map(|&ethic| ethic.to_owned())
                    .collect(),
            }
        }
        Kind::AddCivic => Op::AddCivic {
            country: *pick(&empires(), a)?,
            civic: (*pick(&CIVICS, b)?).to_owned(),
        },
        Kind::RemoveCivic => {
            let country = *pick(&empires(), a)?;
            let government = get_government(session.doc(), country).ok()??;
            let civic = pick(&government.civics, b)?.clone();
            let seat = civic.replacen("civic_", "councilor_", 1);
            Op::RemoveCivic {
                country,
                seat: government.seats.contains(&seat).then_some(seat),
                civic,
            }
        }
    })
}

/// How many steps a run tried and how many it applied.
#[derive(Default)]
struct Tally {
    steps: Cell<usize>,
    applied: Cell<usize>,
}

/// Apply `sequence`, then undo and redo it all, failing with the ops applied so far.
fn check(sample: &Sample, sequence: &[Step], tally: &Tally) -> Result<(), TestCaseError> {
    let mut session = sample.session.clone();
    let mut done: Vec<Op> = Vec::new();
    let mut bytes = current(&session);
    let fail = |done: &[Op], what: String| {
        let ops: Vec<String> = done.iter().map(|op| format!("  {op:?}")).collect();
        TestCaseError::fail(format!(
            "{}: {what}\nops applied:\n{}",
            sample.label,
            ops.join("\n")
        ))
    };
    for &step in sequence {
        tally.steps.set(tally.steps.get() + 1);
        let Some(op) = op(sample, &session, step) else {
            continue;
        };
        let depth = session.history().undo.len();
        if let Err(error) = session.apply(op.clone()) {
            if !holds(&session, &bytes) || session.history().undo.len() != depth {
                done.push(op);
                return Err(fail(
                    &done,
                    format!("the last op was refused ({error}) but wrote"),
                ));
            }
            continue;
        }
        tally.applied.set(tally.applied.get() + 1);
        done.push(op);
        bytes = current(&session);
        if let Err(error) = scan(&bytes) {
            return Err(fail(&done, format!("the bytes no longer scan: {error:?}")));
        }
    }

    let broken = introduced(&session);
    if !broken.is_empty() {
        return Err(fail(&done, format!("the edits broke links: {broken:#?}")));
    }

    let edited_meta = session.doc().meta().to_vec();
    for _ in &done {
        if session
            .undo()
            .map_err(|e| fail(&done, format!("undo: {e}")))?
            .is_none()
        {
            return Err(fail(&done, "undo found nothing to undo".to_owned()));
        }
    }
    let original = session.doc().original().to_vec();
    if !holds(&session, &original) {
        let diff = excerpt(&original, &current(&session));
        return Err(fail(&done, format!("undoing every op left\n{diff}")));
    }
    if session.doc().meta() != session.doc().original_meta() {
        return Err(fail(
            &done,
            "undoing every op left a different meta".to_owned(),
        ));
    }
    for _ in &done {
        if session
            .redo()
            .map_err(|e| fail(&done, format!("redo: {e}")))?
            .is_none()
        {
            return Err(fail(&done, "redo found nothing to redo".to_owned()));
        }
    }
    if !holds(&session, &bytes) {
        let diff = excerpt(&bytes, &current(&session));
        return Err(fail(&done, format!("redoing every op wrote\n{diff}")));
    }
    if session.doc().meta() != edited_meta {
        return Err(fail(
            &done,
            "redoing every op wrote a different meta".to_owned(),
        ));
    }
    Ok(())
}

/// The first 80 lines of the line diff of `expected` against `found`.
fn excerpt(expected: &[u8], found: &[u8]) -> String {
    let diff = line_diff(
        &String::from_utf8_lossy(expected),
        &String::from_utf8_lossy(found),
        ("expected", "found"),
    );
    diff.lines().take(80).collect::<Vec<_>>().join("\n")
}

/// Run `cases` sequences of up to `steps` edits on `sample` from a fixed seed, and require
/// that at least half the steps found a target the session took.
fn run(sample: &Sample, seed: u64, cases: u32, steps: usize) {
    let config = Config {
        cases,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(seed),
        max_shrink_iters: 512,
        ..Config::default()
    };
    let step = (
        prop::sample::select(sample.kinds.clone()),
        any::<u32>(),
        any::<u32>(),
    );
    let tally = Tally::default();
    let result = TestRunner::new(config).run(&prop::collection::vec(step, 1..=steps), |sequence| {
        check(sample, &sequence, &tally)
    });
    if let Err(error) = result {
        panic!("{} (seed {seed}): {error}", sample.label);
    }
    let (tried, applied) = (tally.steps.get(), tally.applied.get());
    assert!(
        applied * 2 >= tried,
        "{}: only {applied} of {tried} steps applied; the generators miss their targets",
        sample.label
    );
}

#[test]
fn edits_on_the_4_6_sample_scan_undo_and_redo_exactly() {
    let sample = Sample::new("4.6", common::open_4_6(), true);
    run(&sample, 46, 10, 10);
}

#[test]
fn edits_on_the_4_5_sample_scan_undo_and_redo_exactly() {
    let sample = Sample::new("4.5", common::open_4_5(), false);
    run(&sample, 45, 10, 10);
}
