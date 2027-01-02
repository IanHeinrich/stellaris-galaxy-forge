//! The wars and federations of a late save as their pages show them, without the game's words and
//! then with those of the real Stellaris install when this machine has one.

use std::path::Path;

use sgf_core::session::Session;
use sgf_gamedata::views::{DiplomacyView, federation_view, powers, standings, war_view};

use crate::common;

const WAR: u32 = 67_108_865;

fn open(path: &str) -> Session {
    Session::open(Path::new(path)).expect("open the sample")
}

#[test]
fn a_war_says_who_leads_it_and_what_each_side_has_lost() {
    let war = war_view(&open(common::SAMPLE_4_5_LATE), WAR, None).expect("the war");
    assert_eq!(
        war.since.map(|day| day.to_string()).as_deref(),
        Some("2390.06.12")
    );
    let (attackers, defenders) = (&war.attackers, &war.defenders);
    assert_eq!(attackers.leader, Some(16_777_219));
    assert_eq!((attackers.members.len(), defenders.members.len()), (7, 2));
    assert_eq!(defenders.members[0], 16_777_221);
    assert_eq!((defenders.colonies, defenders.occupied), (30, 28));
    assert_eq!(attackers.occupied, 1);
    assert_eq!(defenders.held.len(), 2);
    let goal = attackers.goal.as_ref().expect("a goal");
    assert_eq!((goal.name.as_str(), goal.rules), ("Subjugation", None));
}

#[test]
fn the_list_has_every_war_and_federation_and_each_opens() {
    let session = open(common::SAMPLE_4_5_LATE);
    let all = powers(&session, None);
    assert_eq!(all.wars.len(), 1);
    let sizes: Vec<u32> = all.federations.iter().map(|each| each.members).collect();
    assert_eq!(sizes, [7, 2]);
    assert_eq!(all.fallen.iter().filter(|each| each.awake).count(), 1);
    for row in &all.federations {
        let view = federation_view(&session, row.id, None).expect("the federation");
        assert_eq!(view.members.first().copied(), view.president);
    }
    assert!(war_view(&session, 1, None).is_none());
    assert!(federation_view(&session, 4_000_000, None).is_none());
}

#[test]
fn every_two_empires_that_met_are_there_once_as_either_would_see_it() {
    let session = open(common::SAMPLE_4_6_LATE);
    let all = standings(&session, None);
    let mut seen = std::collections::BTreeSet::new();
    for pair in &all.pairs {
        assert!(seen.insert((pair.country.min(pair.other), pair.country.max(pair.other))));
    }
    let mut met = 0;
    for empire in &all.empires {
        let view = DiplomacyView::without_game_data(&session, empire.country)
            .expect("the country")
            .expect("an empire");
        met += view.empires.len();
        for pair in all
            .pairs
            .iter()
            .filter(|each| each.country == empire.country)
        {
            let other = (view.empires.iter()).find(|each| each.country == pair.other);
            let other = other.expect("it has met it");
            assert_eq!(
                (pair.tie, pair.level, pair.at_war, &pair.truce),
                (other.tie, other.level, other.at_war, &other.truce)
            );
        }
    }
    assert_eq!(met, all.pairs.len() * 2);
    for bloc in &all.blocs {
        assert!(
            bloc.members
                .iter()
                .all(|each| bloc.countries.contains(each))
        );
        assert_eq!(bloc.name.is_some(), !bloc.members.is_empty());
    }
}

#[test]
fn the_install_names_a_war_goal_and_says_what_peace_it_allows() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let war = war_view(&open(common::SAMPLE_4_5_LATE), WAR, Some(gd)).expect("the war");
    assert_eq!(
        war.name,
        "League of Star Nations - Stellar League Great War"
    );
    let goal = war.attackers.goal.expect("a goal");
    assert_eq!(goal.name, "Vassalize");
    let rules = goal.rules.expect("the install has it");
    assert!(!rules.total_war && !rules.no_peace && rules.runs_at_end);

    let goals = &gd.empires.war_goals;
    assert!(
        goals
            .get("wg_cleansing")
            .expect("it is vanilla's")
            .total_war
    );
    // No other goal that both sides have changes a flag of the galaxy.
    let sharing = goals.iter().filter(|goal| !goal.flags.is_empty());
    assert_eq!(sharing.count(), 1);
    let heaven = goals.get("wg_war_in_heaven").expect("it");
    assert_eq!(heaven.flags.cleared, ["war_in_heaven_ongoing"]);
    assert_eq!(heaven.flags.set, ["war_in_heaven_ended"]);
    assert!(goals.get("wg_declared_crisis").expect("it").can_end);
    for key in ["wg_end_threat_synth_queen", "wg_psionic_war"] {
        assert!(!goals.get(key).expect(key).can_end, "{key}");
    }
    for key in [
        "wg_declared_crisis",
        "wg_end_threat_synth_queen",
        "wg_psionic_war",
    ] {
        assert!(goals.get(key).expect(key).without_peace(), "{key}");
    }
    assert!(
        !goals
            .get("wg_payback_tribute")
            .expect("it is vanilla's")
            .without_peace()
    );
    assert!(goals.len() > 80);
}
