//! The edits of empires, their leaders and pre-FTL civilisations that `op_sequences` draws.

use sgf_core::entity::{
    get_diplomacy, get_empire_species, get_government, get_leader_candidates, get_leaders,
    get_new_leader_defaults, get_relics, get_species, get_technologies,
};
use sgf_core::ops::{
    CurrentResearch, NewParagon, Op, PreFtlAgeStart, PreFtlRemains, ResearchArea, TechnologyLevel,
    TombWorld, WarFlags,
};
use sgf_core::session::Session;
use sgf_core::views::diplomacy::Relation;
use sgf_core::views::leader_roster::PendingEvent;

use crate::common::{jariden, new_leader};
use crate::op_sequences::{Kind, Step, pick};

/// In the order the install defines them.
const RESOURCES: [&str; 5] = ["energy", "minerals", "influence", "alloys", "sr_zro"];
const TECHNOLOGIES: [&str; 4] = [
    "tech_lasers_2",
    "tech_destroyers",
    "tech_planetary_unification",
    "tech_sgf_fuzz",
];
const RELICS: [&str; 3] = ["r_dragon_trophy", "r_galatron", "r_sgf_fuzz"];
const ETHICS: [&str; 4] = [
    "ethic_fanatic_egalitarian",
    "ethic_xenophile",
    "ethic_militarist",
    "ethic_materialist",
];
const CIVICS: [&str; 3] = ["civic_technocracy", "civic_meritocracy", "civic_sgf_fuzz"];
const TIERS: [&str; 3] = [
    "leader_tier_default",
    "leader_tier_renowned",
    "leader_tier_legendary",
];
/// Each trait after the one it is a higher tier of.
const TRAITS: [&str; 4] = [
    "leader_trait_resilient",
    "leader_trait_resilient_2",
    "leader_trait_resilient_3",
    "subclass_scientist_explorer",
];
const SPECIES_TRAITS: [&str; 3] = ["trait_organic", "trait_slow_breeders", "trait_sgf_fuzz"];
const AGES: [&str; 3] = ["stone_age", "steam_age", "sgf_fuzz_age"];

/// The op `step`, one of a country or a leader, makes of what `session` holds now, or `None` when
/// it finds no target.
pub fn op(session: &Session, (kind, a, b): Step) -> Option<Op> {
    let graph = session.graph();
    let countries = |kind: &str| -> Vec<u32> {
        graph
            .countries
            .iter()
            .filter(|country| country.country_type == kind)
            .map(|country| country.id)
            .collect()
    };
    let empires = || countries("default");
    let pre_ftls = || countries("primitive");
    let leader = || {
        let leaders = get_leaders(session.doc(), graph, *pick(&empires(), a)?).ok()?;
        pick(&leaders, a / 64).cloned()
    };
    let species = || {
        let held = get_empire_species(session.doc(), *pick(&empires(), a)?).ok()?;
        get_species(session.doc(), pick(&held, a / 64)?.id).ok()
    };
    Some(match kind {
        Kind::RenameEmpire => Op::RenameEmpire {
            country: *pick(&empires(), a)?,
            name: format!("Fuzz Empire {}", b % 100),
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
        Kind::SetTechnologies => {
            let country = *pick(&empires(), a)?;
            let held = get_technologies(session.doc(), country).ok()??.technologies;
            // Two of the list and one it has, each given, raised or taken out.
            let mut technologies = vec![TechnologyLevel {
                technology: pick(&held, b / 16)?.technology.clone(),
                level: b / 4 % 3,
            }];
            for at in [b, b + 1] {
                let technology = TECHNOLOGIES[at as usize % TECHNOLOGIES.len()].to_owned();
                if technologies[0].technology != technology {
                    technologies.push(TechnologyLevel {
                        technology,
                        level: at / 4 % 3,
                    });
                }
            }
            Op::SetTechnologies {
                country,
                technologies,
            }
        }
        Kind::SetCurrentResearch => Op::SetCurrentResearch {
            country: *pick(&empires(), a)?,
            area: *pick(&ResearchArea::ALL, b)?,
            research: (b / 3 % 4 != 0).then(|| CurrentResearch {
                technology: TECHNOLOGIES[b as usize / 12 % TECHNOLOGIES.len()].to_owned(),
                progress: f64::from(b % 100_000) / 100.0,
            }),
        },
        Kind::SetStoredResearch => Op::SetStoredResearch {
            country: *pick(&empires(), a)?,
            area: *pick(&ResearchArea::ALL, b)?,
            points: f64::from(b % 1_000_000) / 1000.0,
        },
        Kind::AddRelic => Op::AddRelic {
            country: *pick(&empires(), a)?,
            relic: RELICS[b as usize % RELICS.len()].to_owned(),
        },
        Kind::RemoveRelic => {
            let held = get_relics(session.doc()).ok()?;
            let empire = pick(&held, a)?;
            Op::RemoveRelic {
                country: empire.country,
                relic: pick(&empire.relics, b)?.clone(),
            }
        }
        Kind::MoveRelic => {
            let held = get_relics(session.doc()).ok()?;
            let empire = pick(&held, a)?;
            Op::MoveRelic {
                relic: pick(&empire.relics, b)?.clone(),
                from: empire.country,
                to: *pick(&empires(), b / 16)?,
            }
        }
        Kind::RemoveTruce => {
            let found = get_diplomacy(session.doc());
            let truces: Vec<&Relation> = (found.relations.iter())
                .filter(|each| each.truce.is_some())
                .collect();
            let truce = pick(&truces, a)?;
            Op::RemoveTruce {
                country: truce.country,
                other: truce.other,
            }
        }
        Kind::DeleteWar => Op::DeleteWar {
            war: pick(&get_diplomacy(session.doc()).wars, a)?.id,
            truce: b % 2 == 0,
            flags: WarFlags::default(),
        },
        Kind::RemoveFromWar => {
            let wars = get_diplomacy(session.doc()).wars;
            let war = pick(&wars, a)?;
            let members: Vec<u32> = (war.attackers.members.iter())
                .chain(&war.defenders.members)
                .map(|member| member.country)
                .collect();
            Op::RemoveFromWar {
                war: war.id,
                country: *pick(&members, b / 2)?,
                truce: b % 2 == 0,
            }
        }
        Kind::AddWarInHeaven => {
            let fallen = countries("fallen_empire");
            Op::AddWarInHeaven {
                first: *pick(&fallen, a)?,
                rival: *pick(&fallen, b)?,
            }
        }
        Kind::AddToFederation => Op::AddToFederation {
            federation: pick(&get_diplomacy(session.doc()).federations, a)?.id,
            country: *pick(&empires(), b)?,
        },
        Kind::RemoveFromFederation | Kind::SetFederationPresident => {
            let found = get_diplomacy(session.doc()).federations;
            let federation = pick(&found, a)?;
            let (country, federation) = (*pick(&federation.members, b)?, federation.id);
            match kind {
                Kind::RemoveFromFederation => Op::RemoveFromFederation {
                    federation,
                    country,
                },
                _ => Op::SetFederationPresident {
                    federation,
                    country,
                },
            }
        }
        Kind::SetOverlord => Op::SetOverlord {
            subject: pick(&get_diplomacy(session.doc()).subjects, a)?.subject,
            overlord: (b % 2 == 0)
                .then(|| pick(&empires(), b / 2).copied())
                .flatten(),
        },
        Kind::SetTechnologyOnOffer => {
            let country = *pick(&empires(), a)?;
            let kept = get_technologies(session.doc(), country)
                .ok()??
                .kept_on_offer;
            match pick(&kept, b / 2).filter(|_| b % 2 == 0) {
                Some(technology) => Op::SetTechnologyOnOffer {
                    country,
                    technology: technology.clone(),
                    keep: false,
                },
                None => Op::SetTechnologyOnOffer {
                    country,
                    technology: pick(&TECHNOLOGIES, b / 2).map(|&key| key.to_owned())?,
                    keep: true,
                },
            }
        }
        Kind::SetLeaderLevel => Op::SetLeaderLevel {
            leader: leader()?.id,
            level: b % 12 + 1,
            offer: match b / 12 % 2 {
                0 => Vec::new(),
                _ => TRAITS[..2].iter().map(|&key| key.to_owned()).collect(),
            },
            top_level: None,
        },
        Kind::SetLeaderAge => Op::SetLeaderAge {
            leader: leader()?.id,
            age: b % 90,
        },
        Kind::SetLeaderTier => Op::SetLeaderTier {
            leader: leader()?.id,
            tier: (*pick(&TIERS, b)?).to_owned(),
        },
        Kind::SetLeaderImmortal => Op::SetLeaderImmortal {
            leader: leader()?.id,
            immortal: b.is_multiple_of(2),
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
        Kind::AddSpeciesTrait => Op::AddSpeciesTrait {
            species: species()?.id,
            r#trait: (*pick(&SPECIES_TRAITS, b)?).to_owned(),
        },
        Kind::RemoveSpeciesTrait => {
            let species = species()?;
            Op::RemoveSpeciesTrait {
                species: species.id,
                r#trait: pick(&species.traits, b)?.clone(),
            }
        }
        Kind::SetPreFtlAge => Op::SetPreFtlAge {
            country: *pick(&pre_ftls(), a)?,
            age: (*pick(&AGES, b)?).to_owned(),
            name: None,
            start: PreFtlAgeStart {
                cleared_flags: AGES.map(str::to_owned).to_vec(),
                deposits: vec!["d_minerals_3".to_owned(); b as usize / 3 % 3],
                ..PreFtlAgeStart::default()
            },
        },
        Kind::DeletePreFtl => Op::DeletePreFtl {
            country: *pick(&pre_ftls(), a)?,
            leave: match b % 2 {
                0 => PreFtlRemains::Planet,
                _ => PreFtlRemains::TombWorld(TombWorld {
                    class: None,
                    deposits: vec!["d_minerals_3".to_owned()],
                    flags: vec!["fuzz_ruined".to_owned()],
                }),
            },
        },
        Kind::RecruitLeader => {
            let pool = get_leader_candidates(session.doc(), *pick(&empires(), a)?).ok()?;
            Op::RecruitLeader {
                leader: pick(&pool.leaders, b)?.id,
            }
        }
        Kind::AddLeader => {
            let country = *pick(&empires(), a)?;
            let defaults = get_new_leader_defaults(session.doc(), country).ok()??;
            Op::AddLeader {
                country,
                leader: Box::new(new_leader(defaults.species)),
            }
        }
        Kind::AddParagon => {
            // Few enough people that one who left is added again.
            let person = format!("sgf_fuzz_paragon_{}", b % 3);
            let storied = b % 3 == 0;
            Op::AddParagon {
                country: *pick(&empires(), a)?,
                paragon: Box::new(NewParagon {
                    immortal: b / 3 % 2 == 0,
                    custom_description: Some(person.clone()),
                    flags: (storied.then(|| "nomadic_princess".to_owned()).into_iter())
                        .chain([person.clone()])
                        .collect(),
                    event_target: (b / 6 % 4 > 0).then_some(person.clone()),
                    global_flags: vec![person.clone()],
                    country_flags: (storied.then(|| "hired_nomadic_princess".to_owned()))
                        .into_iter()
                        .chain([person])
                        .collect(),
                    events: (storied.then(|| PendingEvent {
                        event: "nomads.1585".to_owned(),
                        days: 720,
                    }))
                    .into_iter()
                    .collect(),
                    ..jariden()
                }),
            }
        }
        Kind::AddGray => Op::AddGray {
            country: *pick(&empires(), a)?,
        },
        Kind::RemoveLeader => Op::RemoveLeader {
            leader: leader()?.id,
        },
        Kind::SetLeaderEmpire => Op::SetLeaderEmpire {
            leader: leader()?.id,
            country: *pick(&empires(), b)?,
        },
        other => panic!("{other:?} edits no country or leader"),
    })
}
