//! The edits of empires and their leaders that `op_sequences` draws.

use sgf_core::entity::{get_government, get_leaders};
use sgf_core::ops::Op;
use sgf_core::session::Session;

use crate::op_sequences::{Kind, Step, pick};

/// In the order the install defines them.
const RESOURCES: [&str; 5] = ["energy", "minerals", "influence", "alloys", "sr_zro"];
const ETHICS: [&str; 4] = [
    "ethic_fanatic_egalitarian",
    "ethic_xenophile",
    "ethic_militarist",
    "ethic_materialist",
];
const CIVICS: [&str; 3] = ["civic_technocracy", "civic_meritocracy", "civic_sgf_fuzz"];
/// Each trait after the one it is a higher tier of.
const TRAITS: [&str; 4] = [
    "leader_trait_resilient",
    "leader_trait_resilient_2",
    "leader_trait_resilient_3",
    "subclass_scientist_explorer",
];

/// The op `step`, one of an empire or a leader, makes of what `session` holds now, or `None` when
/// it finds no target.
pub fn op(session: &Session, (kind, a, b): Step) -> Option<Op> {
    let graph = session.graph();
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
        pick(&leaders, a / 64).cloned()
    };
    Some(match kind {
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
            leader: leader()?.id,
            level: b % 12 + 1,
            offer: match b / 12 % 2 {
                0 => Vec::new(),
                _ => TRAITS[..2].iter().map(|&key| key.to_owned()).collect(),
            },
        },
        Kind::SetLeaderAge => Op::SetLeaderAge {
            leader: leader()?.id,
            age: b % 90,
        },
        Kind::RenameLeader => Op::RenameLeader {
            leader: leader()?.id,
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
        Kind::AddLeaderTrait => {
            let place = b as usize % TRAITS.len();
            let lower = if place < 3 { &TRAITS[..place] } else { &[] };
            Op::AddLeaderTrait {
                leader: leader()?.id,
                r#trait: TRAITS[place].to_owned(),
                replaces: lower.iter().map(|&key| key.to_owned()).collect(),
            }
        }
        Kind::RemoveLeaderTrait => {
            let leader = leader()?;
            Op::RemoveLeaderTrait {
                leader: leader.id,
                r#trait: pick(&leader.traits, b)?.clone(),
            }
        }
        other => panic!("{other:?} edits no empire or leader"),
    })
}
