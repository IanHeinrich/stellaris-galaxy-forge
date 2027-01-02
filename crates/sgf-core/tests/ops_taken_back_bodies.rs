//! What takes back the edits of bodies, empires and leaders, for `ops_taken_back`.

use sgf_core::entity::EntityKind;
use sgf_core::ops::{CurrentResearch, EmpireFlag, Op, Parent, StarBody};
use sgf_core::session::{OpResult, Session};
use sgf_core::views::OrbitPlacement;

use crate::common;
use crate::ops_taken_back::Back::{self, But, Exactly, Undo};
use common::examples::precursors;

const A_TYPED_NAME: &str = "a typed name is a literal, not the name's parts";
const A_DRAWN_ORBIT: &str =
    "the orbit is the one the body was drawn at, not the file's rounded one";

/// The one row of `kind` an edit wrote, which it added.
fn added(result: &OpResult, kind: EntityKind) -> u32 {
    let mut rows = result.rows.iter().filter(|row| row.kind == kind);
    rows.next().expect("an added row").id
}

/// What takes back `op`, an edit `ops_taken_back` leaves to this file.
pub fn back(op: &Op, opened: &Session, result: &OpResult) -> Back {
    match op.clone() {
        Op::SetStarClass { system, bodies, .. } => Exactly(vec![Op::SetStarClass {
            system,
            class: "sc_g".to_owned(),
            bodies: vec![StarBody {
                class: "pc_g_star".to_owned(),
                ..bodies[0].clone()
            }],
        }]),
        Op::SetBodySize { body, .. } => Exactly(vec![Op::SetBodySize { body, size: 25 }]),
        Op::AddBodyModifier { body, modifier, .. } => Exactly(vec![Op::RemoveBodyModifier {
            body,
            modifier,
            feature: None,
            flags: Vec::new(),
        }]),
        Op::RemoveBodyModifier {
            body,
            modifier,
            feature,
            flags,
        } => Exactly(vec![Op::AddBodyModifier {
            body,
            modifier,
            days: vec![-1],
            feature,
            flags,
        }]),
        Op::AddAnomaly { body, .. } => Exactly(vec![Op::RemoveAnomaly { body }]),
        Op::RemoveAnomaly { body } => But(
            "the add lists the anomaly for the player alone, who has not surveyed the planet",
            vec![Op::AddAnomaly {
                body,
                category: "AIANOM_RESEARCHDEPO_CAT".to_owned(),
            }],
        ),
        Op::SetSurveyed {
            country,
            body,
            surveyed,
            ..
        } => But(
            "the game leaves binary_flags as a survey set it",
            vec![Op::SetSurveyed {
                country,
                body,
                surveyed: !surveyed,
            }],
        ),
        Op::SetSurveyedBodies {
            country,
            bodies,
            surveyed,
        } => Exactly(vec![Op::SetSurveyedBodies {
            country,
            bodies,
            surveyed: !surveyed,
        }]),
        Op::SetEmpireMapColors { country, .. } => Exactly(vec![Op::SetEmpireMapColors {
            country,
            colors: None,
        }]),
        Op::SetEmpireFlag { country, .. } => Exactly(vec![Op::SetEmpireFlag {
            country,
            flag: EmpireFlag {
                icon_category: "pointy".to_owned(),
                icon_file: "flag_pointy_9.dds".to_owned(),
                background: "double_hemispheres.dds".to_owned(),
                primary: "grey".to_owned(),
                secondary: "dark_blue".to_owned(),
            },
        }]),
        Op::RenameEmpire { country, .. } => But(
            A_TYPED_NAME,
            vec![Op::RenameEmpire {
                country,
                name: "United Nations of Earth 2".to_owned(),
            }],
        ),
        Op::SetStoredResource {
            country, resource, ..
        } => Exactly(vec![Op::SetStoredResource {
            country,
            resource,
            amount: 6934.42371,
            after: Vec::new(),
        }]),
        Op::SetTechnologies {
            country,
            mut technologies,
        } => {
            technologies.iter_mut().for_each(|each| each.level = 0);
            Exactly(vec![Op::SetTechnologies {
                country,
                technologies,
            }])
        }
        Op::SetCurrentResearch { country, area, .. } => Exactly(vec![Op::SetCurrentResearch {
            country,
            area,
            research: Some(CurrentResearch {
                technology: "tech_fusion_power".to_owned(),
                progress: 80.04474,
            }),
        }]),
        Op::SetStoredResearch { country, area, .. } => Exactly(vec![Op::SetStoredResearch {
            country,
            area,
            points: 1.5393,
        }]),
        Op::SetTechnologyOnOffer {
            country,
            technology,
            ..
        } => Exactly(vec![Op::SetTechnologyOnOffer {
            country,
            technology,
            keep: false,
        }]),
        Op::AddRelic { country, relic } => Exactly(vec![Op::RemoveRelic { country, relic }]),
        Op::RemoveRelic { country, relic } => Exactly(vec![Op::AddRelic { country, relic }]),
        Op::MoveRelic { relic, from, to } => Exactly(vec![Op::MoveRelic {
            relic,
            from: to,
            to: from,
        }]),
        Op::RemoveTruce { .. } => Undo("no edit makes a truce"),
        Op::DeleteWar { .. } | Op::RemoveFromWar { .. } => Undo("no edit starts or joins a war"),
        Op::AddToFederation {
            federation,
            country,
        } => But(
            "an associate that joined and left is no associate any more",
            vec![Op::RemoveFromFederation {
                federation,
                country,
            }],
        ),
        Op::RemoveFromFederation {
            federation,
            country,
        } => Exactly(vec![Op::AddToFederation {
            federation,
            country,
        }]),
        Op::SetFederationPresident { federation, .. } => {
            Exactly(vec![Op::SetFederationPresident {
                federation,
                country: 16_777_223,
            }])
        }
        Op::SetOverlord { subject, .. } => Exactly(vec![Op::SetOverlord {
            subject,
            overlord: Some(16_777_223),
        }]),
        Op::SetLeaderLevel { leader, .. } => But(
            "a leader sent down a level drops its experience, which a raise leaves",
            vec![Op::SetLeaderLevel {
                leader,
                level: 2,
                offer: Vec::new(),
                top_level: None,
            }],
        ),
        Op::SetLeaderAge { leader, .. } => Exactly(vec![Op::SetLeaderAge { leader, age: 37 }]),
        Op::SetLeaderTier { leader, .. } => Exactly(vec![Op::SetLeaderTier {
            leader,
            tier: "leader_tier_default".to_owned(),
        }]),
        Op::SetLeaderImmortal { leader, .. } => Exactly(vec![Op::SetLeaderImmortal {
            leader,
            immortal: false,
        }]),
        Op::RenameLeader { leader, .. } => But(
            A_TYPED_NAME,
            vec![Op::RenameLeader {
                leader,
                name: "Guo Ouyang".to_owned(),
            }],
        ),
        Op::SetPreFtlAge { country, .. } => But(
            "a new age is an empire's whole start, which the install says",
            vec![Op::SetPreFtlAge {
                country,
                age: "stone_age".to_owned(),
                name: None,
                start: Default::default(),
            }],
        ),
        Op::SetEmpireEthics { country, .. } => Exactly(vec![Op::SetEmpireEthics {
            country,
            ethics: common::names(&["ethic_fanatic_egalitarian", "ethic_xenophile"]),
        }]),
        Op::AddCivic { country, civic } => Exactly(vec![Op::RemoveCivic {
            country,
            civic,
            seat: None,
        }]),
        Op::RemoveCivic { country, civic, .. } => Exactly(vec![Op::AddCivic { country, civic }]),
        Op::AddLeaderTrait {
            leader, r#trait, ..
        } => Exactly(vec![Op::RemoveLeaderTrait { leader, r#trait }]),
        Op::RemoveLeaderTrait { leader, r#trait } => Exactly(vec![Op::AddLeaderTrait {
            leader,
            r#trait,
            replaces: Vec::new(),
        }]),
        Op::AddSpeciesTrait { species, r#trait } => {
            Exactly(vec![Op::RemoveSpeciesTrait { species, r#trait }])
        }
        Op::RemoveSpeciesTrait { species, r#trait } => But(
            "a new trait goes last",
            vec![Op::AddSpeciesTrait { species, r#trait }],
        ),
        Op::AddLeader { .. } => Exactly(vec![Op::RemoveLeader {
            leader: added(result, EntityKind::Leader),
        }]),
        Op::AddParagon { .. } => But(
            "a paragon's species, the flag that stops a second offer and their event target outlive them",
            vec![Op::RemoveLeader { leader: 16_777_394 }],
        ),
        Op::SetLeaderEmpire { leader, .. } => But(
            "a leader leaves their ship and council seat with the empire, and joins one last",
            vec![Op::SetLeaderEmpire { leader, country: 0 }],
        ),
        Op::AddDeposit { .. } => Exactly(vec![Op::RemoveDeposit {
            deposit: added(result, EntityKind::Deposit),
        }]),
        Op::RemoveDeposit { .. } => But(
            "a new deposit takes a dead slot, one generation on",
            vec![Op::AddDeposit {
                body: 5,
                kind: "d_minerals_3".to_owned(),
            }],
        ),
        Op::AddOrbitalLine { system, .. } => {
            Exactly(vec![Op::RemoveOrbitalLine { system, line: 0 }])
        }
        Op::RemoveOrbitalLine { system, .. } => But(
            "a new line takes the id past the highest",
            vec![Op::AddOrbitalLine {
                system,
                orbit: 30.0,
                around: None,
            }],
        ),
        Op::MoveBody { system, body, .. } => {
            let OrbitPlacement { radius, angle } = common::orbit_of(opened, system, body, None);
            But(
                A_DRAWN_ORBIT,
                vec![Op::MoveBody {
                    system,
                    body,
                    radius,
                    angle,
                }],
            )
        }
        Op::SetBodyParent { system, body, .. } => {
            let OrbitPlacement { radius, angle } = common::orbit_of(opened, system, body, None);
            But(
                A_DRAWN_ORBIT,
                vec![Op::SetBodyParent {
                    system,
                    body,
                    parent: Parent::Centre,
                    radius,
                    angle,
                }],
            )
        }
        Op::MoveBodyToSystem { body, .. } => But(
            "both systems grow to reach the planet and a system never shrinks, and the orbit is the one it was drawn at",
            vec![Op::MoveBodyToSystem {
                body,
                to: 140,
                at: Some(common::orbit_of(opened, 140, body, None)),
            }],
        ),
        Op::MoveWormhole { wormhole, .. } => {
            let (x, y): (f64, f64) = (4.20498, 459.52851);
            Exactly(vec![Op::MoveWormhole {
                wormhole,
                radius: x.hypot(y),
                angle: y.atan2(x).to_degrees(),
            }])
        }
        Op::AddWormholePair { a, b, .. } => Exactly(vec![Op::RemoveWormholePair { a, b }]),
        Op::RemoveWormholePair { a, b } => But(
            "a new pair takes new ids just past each inner radius, and the game fills in its links on load",
            vec![Op::AddWormholePair { a, b, at: None }],
        ),
        Op::SetBodyRing { body, ring } => Exactly(vec![Op::SetBodyRing { body, ring: !ring }]),
        Op::SetBodyModel { body, .. } => Exactly(vec![Op::SetBodyModel { body, entity: None }]),
        Op::SetBodyLandscape { body, .. } => Exactly(vec![Op::SetBodyLandscape {
            body,
            landscape: None,
        }]),
        Op::SetBodyClass { body, from, to, .. } => Exactly(vec![Op::SetBodyClass {
            body,
            from: to,
            to: from,
            districts: Vec::new(),
            model: None,
        }]),
        Op::RenameBody { body, .. } => But(
            A_TYPED_NAME,
            vec![Op::RenameBody {
                body,
                name: "Shuckon I".to_owned(),
            }],
        ),
        Op::AddBelt { system, .. } => Exactly(vec![Op::RemoveBelt { system, index: 2 }]),
        Op::RemoveBelt { system, .. } => Exactly(vec![Op::AddBelt {
            system,
            kind: "icy_asteroid_belt".to_owned(),
            radius: 90.0,
        }]),
        Op::SetBeltRadius { system, index, .. } => Exactly(vec![Op::SetBeltRadius {
            system,
            index,
            radius: 40.0,
        }]),
        Op::SetBeltKind { system, index, .. } => Exactly(vec![Op::SetBeltKind {
            system,
            index,
            kind: "rocky_asteroid_belt".to_owned(),
        }]),
        Op::SetInnerRadius { system, .. } => Exactly(vec![Op::SetInnerRadius {
            system,
            radius: 186.71,
        }]),
        Op::MoveFleet { fleet, .. } => But(
            "a moved fleet drops its script's actions and its order",
            vec![Op::MoveFleet {
                fleet,
                system: 35,
                at: (-22.0284, -4.7523),
                body: Some(692),
            }],
        ),
        Op::AddBody { .. } | Op::AddHabitat { .. } => Exactly(vec![Op::DeleteBody {
            body: result.created.planets[0],
        }]),
        Op::AddRingWorld { system, .. } => But(
            "the deletion leaves a dead slot for each planet and megastructure, as the game does",
            vec![Op::DeleteRingWorld {
                system,
                radius: None,
                rings: None,
            }],
        ),
        Op::AddDigSite { .. } => Exactly(vec![Op::RemoveDigSite { site: 5 }]),
        Op::RemoveDigSite { .. } => But(
            "a new site takes the id past the highest",
            vec![Op::AddDigSite {
                body: 1023,
                site_type: "site_tiyanki_graveyard".to_owned(),
                difficulty: 3,
                days: None,
            }],
        ),
        Op::AddFlag { holder, name, .. } => Exactly(vec![Op::RemoveFlag { holder, name }]),
        Op::RemoveFlag { holder, name } => But(
            "a new flag goes last, with the save's own date",
            vec![Op::AddFlag { holder, name }],
        ),
        Op::AddPrecursor { .. } => Exactly(vec![precursors::remove_vultaum()]),
        Op::RemovePrecursor { .. } => Exactly(vec![precursors::add_vultaum()]),
        other => panic!("{other:?} is not an edit of a body, an empire or a leader"),
    }
}
