//! The examples of the ops on empires.
use sgf_core::ops::{
    CurrentResearch, EmpireFlag, MapColorPair, Op, PreFtlRemains, ResearchArea, TechnologyLevel,
    WarFlags,
};
use sgf_core::session::Session;

use super::Example;
use super::precursors::{add_vultaum, remove_vultaum};
use crate::common::damage::{rewrite, section};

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
        Example::on(
            save_with_subject,
            Op::RemoveTruce {
                country: 51,
                other: 52,
            },
        ),
        Example::on(
            save_with_war,
            Op::DeleteWar {
                war: 3,
                truce: true,
                flags: WarFlags::default(),
            },
        ),
        Example::on(
            save_with_war,
            Op::RemoveFromWar {
                war: 3,
                country: 51,
                truce: true,
            },
        ),
        Example::on(
            save_with_subject,
            Op::SetOverlord {
                subject: 51,
                overlord: Some(52),
            },
        ),
        Example::on(
            save_with_associate,
            Op::AddToFederation {
                federation: 0,
                country: 52,
            },
        ),
        Example::save(Op::RemoveFromFederation {
            federation: 0,
            country: 52,
        }),
        Example::save(Op::SetFederationPresident {
            federation: 0,
            country: 52,
        }),
        Example::save(Op::AddWarInHeaven {
            first: 15,
            rival: 16,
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

/// The 4.4 sample, in which no empire has a truce or a subject, with country 51 the subject of
/// 16777223 and in a truce with 52. The lines are as 4.6.2 writes them.
pub fn save_with_subject() -> Session {
    crate::common::open_edited_sample(crate::common::SAMPLE, |gamestate, _| {
        let mut hold = |country: u32, other: u32, line: &str| {
            let owner = format!("\t\t\t\towner={country}\n\t\t\t\tcountry={other}\n");
            let (before, after) = match line {
                "truce=7" => (format!("\t\t\t\t{line}\n"), String::new()),
                _ => (String::new(), format!("\t\t\t\t{line}\n")),
            };
            let met = "\t\t\t\tcontact=yes\n\t\t\t\talliance=yes\n";
            let with = format!("{owner}{before}{met}{after}");
            rewrite(
                gamestate,
                "country",
                country,
                &format!("{owner}{met}"),
                &with,
            );
        };
        hold(51, 52, "truce=7");
        hold(52, 51, "truce=7");
        hold(51, 16_777_223, "subject=yes");
        hold(16_777_223, 51, "subject=yes");
        let leaders = "\t\towned_leaders=";
        let bound = "\t\toverlord=16777223\n\t\tsubject_date=\t\t\"2203.01.01\"\n\t\tloyalty=40\n";
        rewrite(
            gamestate,
            "country",
            51,
            leaders,
            &format!("{bound}{leaders}"),
        );
        let start = "\t\tstarting_system=";
        let subjects = "\t\tsubjects=\n\t\t{\n\t\t\t51 \n\t\t}\n";
        rewrite(
            gamestate,
            "country",
            16_777_223,
            start,
            &format!("{subjects}{start}"),
        );
        let truces = section(gamestate, "truce");
        let row = "\t7=\n\t{\n\t\tstart_date=\"2205.01.01\"\n\t\ttruce_type=war\n\t}\n";
        gamestate.replace_range(truces, &format!("truce=\n{{\n{row}}}"));
        let agreements = section(gamestate, "agreements");
        let row = "\t\t0=\n\t\t{\n\t\t\towner=16777223\n\t\t\ttarget=51\n\t\t\tactive_status=active\n\t\t\t\
                   date_added=\"2203.01.01\"\n\t\t\tterm_data=\n\t\t\t{\n\t\t\t\t\
                   agreement_preset=\"preset_vassal\"\n\t\t\t}\n\t\t}\n";
        gamestate.replace_range(
            agreements,
            &format!("agreements=\n{{\n\tagreements=\n\t{{\n{row}\t}}\n}}"),
        );
    })
}

/// The 4.4 sample, which has no war, with 16777223 and its ally 51 at war with 52. The lines are as
/// 4.6.2 writes them.
pub fn save_with_war() -> Session {
    crate::common::open_edited_sample(crate::common::SAMPLE, |gamestate, _| {
        let list = |tabs: &str, key: &str, ids: &str| {
            format!("{tabs}{key}=\n{tabs}{{\n{tabs}\t{ids} \n{tabs}}}\n")
        };
        for (country, other) in [(16_777_223, 52), (52, 16_777_223), (51, 52), (52, 51)] {
            let met = format!(
                "\t\t\t\towner={country}\n\t\t\t\tcountry={other}\n\t\t\t\tcontact=yes\n\t\t\t\talliance=yes\n"
            );
            let wars = list("\t\t\t\t", "wars", "3");
            let at_war = format!("{met}\t\t\t\thostile=yes\n{wars}");
            rewrite(gamestate, "country", country, &met, &at_war);
        }
        for (country, allies) in [(16_777_223, "51"), (51, "16777223"), (52, "")] {
            let manager = "\t\trelations_manager=\n\t\t{\n";
            let wars = list("\t\t\t", "wars", "3");
            rewrite(
                gamestate,
                "country",
                country,
                manager,
                &format!("{manager}{wars}"),
            );
            if allies.is_empty() {
                continue;
            }
            let leaders = "\t\towned_leaders=";
            let allies = list("\t\t", "war_allies", allies);
            rewrite(
                gamestate,
                "country",
                country,
                leaders,
                &format!("{allies}{leaders}"),
            );
        }
        let side = |members: &[(&str, u32, u32)]| -> String {
            (members.iter())
                .map(|(call, country, caller)| {
                    format!(
                        "\t\t\t\n\t\t\t{{\n\t\t\t\tcall_type={call}\n\t\t\t\tcountry={country}\n\
                         \t\t\t\tcaller={caller}\n\t\t\t\tfleets_gone_mia=0\n\t\t\t}}\n \n"
                    )
                })
                .collect()
        };
        let attackers = side(&[
            ("primary", 16_777_223, 4_294_967_295),
            ("alliance", 51, 16_777_223),
        ]);
        let defenders = side(&[("primary", 52, 4_294_967_295)]);
        let wars = section(gamestate, "war");
        gamestate.replace_range(
            wars,
            &format!(
                "war=\n{{\n\t3=\n\t{{\n\t\tname=\n\t\t{{\n\t\t\tkey=\"Border War\"\n\t\t}}\n\
                 \t\tstart_date=\t\t\"2204.02.03\"\n\
                 \t\tattackers=\n\t\t{{\n{attackers}\t\t}}\n\
                 \t\tdefenders=\n\t\t{{\n{defenders}\t\t}}\n\
                 \t\tattacker_war_goal=\n\t\t{{\n\t\t\ttype=\"wg_conquest\"\n\t\t}}\n\
                 \t\tattacker_war_exhaustion=0.1\n\t\tdefender_war_exhaustion=0.2\n\t}}\n}}"
            ),
        );
    })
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

/// The 4.4 sample, with 52, a member of its federation, turned into a country of type `kind`.
pub fn save_with_fallen_member(kind: &str) -> Session {
    crate::common::open_edited_sample(crate::common::SAMPLE, |gamestate, _| {
        let fallen = format!("\t\ttype=\"{kind}\"\n");
        rewrite(gamestate, "country", 52, "\t\ttype=\"default\"\n", &fallen);
    })
}

/// The 4.4 sample, in which 16777223, 51 and 52 are a federation, with 52 an associate of it and no
/// member. The lines are as 4.6.2 writes them.
pub fn save_with_associate() -> Session {
    crate::common::open_edited_sample(crate::common::SAMPLE, |gamestate, _| {
        for (country, other) in [(16_777_223, 52), (52, 16_777_223), (51, 52), (52, 51)] {
            let met =
                format!("\t\t\t\towner={country}\n\t\t\t\tcountry={other}\n\t\t\t\tcontact=yes\n");
            let allied = format!("{met}\t\t\t\talliance=yes\n");
            rewrite(gamestate, "country", country, &allied, &met);
        }
        let (member, associate) = ("\t\tfederation=0\n", "\t\tassociated_federation=0\n");
        rewrite(gamestate, "country", 52, member, associate);
        rewrite(
            gamestate,
            "federation",
            0,
            "\t\tmembers=\n\t\t{\n\t\t\t16777223 51 52 \n\t\t}\n",
            "\t\tmembers=\n\t\t{\n\t\t\t16777223 51 \n\t\t}\n\t\tassociates=\n\t\t{\n\t\t\t52 \n\t\t}\n",
        );
    })
}
