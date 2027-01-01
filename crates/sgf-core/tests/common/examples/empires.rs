//! The examples of the ops on empires.
use sgf_core::ops::{
    CurrentResearch, EmpireFlag, MapColorPair, Op, PreFtlRemains, ResearchArea, TechnologyLevel,
};
use sgf_core::session::Session;

use super::Example;
use super::precursors::{add_vultaum, remove_vultaum};

pub(super) fn examples() -> Vec<Example> {
    vec![
        Example::save_4_5(Op::SetSurveyed {
            country: 0,
            body: 585,
            surveyed: true,
        }),
        Example::save(Op::SetSurveyedBodies {
            country: 17,
            bodies: vec![749, 748],
            surveyed: false,
        }),
        Example::save_4_5(Op::AddVisitedSystem {
            country: 0,
            system: 12,
        }),
        Example::save_4_5(Op::AddVisitedSystems {
            country: 0,
            systems: vec![12, 11],
        }),
        Example::save_4_5(Op::SetEmpireMapColors {
            country: 1,
            colors: Some(MapColorPair {
                border: "blue".to_owned(),
                fill: "dark_blue".to_owned(),
            }),
        }),
        Example::save_4_5(Op::SetEmpireFlag {
            country: 0,
            flag: EmpireFlag {
                icon_category: "blocky".to_owned(),
                icon_file: "flag_blocky_18.dds".to_owned(),
                background: "flag_BG_12.dds".to_owned(),
                primary: "blue".to_owned(),
                secondary: "dark_blue".to_owned(),
            },
        }),
        Example::save_4_5(Op::SetPreFtlAge {
            country: 36,
            age: "bronze_age".to_owned(),
            name: None,
            start: Default::default(),
        }),
        Example::save(Op::DeletePreFtl {
            country: 43,
            leave: PreFtlRemains::Planet,
        }),
        Example::save(Op::RenameEmpire {
            country: 0,
            name: "Sgf Dominion".to_owned(),
        }),
        Example::save(Op::SetStoredResource {
            country: 0,
            resource: "energy".to_owned(),
            amount: 500.0,
            after: Vec::new(),
        }),
        Example::save(Op::SetTechnologies {
            country: 0,
            technologies: vec![TechnologyLevel {
                technology: "tech_lasers_3".to_owned(),
                level: 1,
            }],
        }),
        Example::save(Op::SetCurrentResearch {
            country: 0,
            area: ResearchArea::Physics,
            research: Some(CurrentResearch {
                technology: "tech_lasers_2".to_owned(),
                progress: 250.0,
            }),
        }),
        Example::save(Op::SetStoredResearch {
            country: 0,
            area: ResearchArea::Society,
            points: 1000.0,
        }),
        Example::save(Op::SetTechnologyOnOffer {
            country: 0,
            technology: "tech_lasers_3".to_owned(),
            keep: true,
        }),
        Example::save(add_trophy()),
        Example::added_relic(Op::RemoveRelic {
            country: 0,
            relic: "r_dragon_trophy".to_owned(),
        }),
        Example::added_relic(Op::MoveRelic {
            relic: "r_dragon_trophy".to_owned(),
            from: 0,
            to: 1,
        }),
        Example::save(Op::SetEmpireEthics {
            country: 0,
            ethics: crate::common::names(&["ethic_fanatic_pacifist", "ethic_xenophile"]),
        }),
        Example::save(Op::AddCivic {
            country: 0,
            civic: "civic_technocracy".to_owned(),
        }),
        Example::save(Op::RemoveCivic {
            country: 0,
            civic: "civic_idealistic_foundation".to_owned(),
            seat: None,
        }),
        Example::save_4_6(add_vultaum()),
        Example::added_precursor(remove_vultaum()),
    ]
}

/// The player's first relic.
pub(super) fn add_trophy() -> Op {
    Op::AddRelic {
        country: 0,
        relic: "r_dragon_trophy".to_owned(),
    }
}

pub(super) fn save_with_added_relic() -> Session {
    let mut session = crate::common::open();
    session.apply(add_trophy()).expect("add the trophy");
    session
}
