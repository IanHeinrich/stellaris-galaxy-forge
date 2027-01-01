//! The relics `common/relics` defines, from a throwaway install, then from the real Stellaris
//! install when this machine has one.

use std::collections::HashMap;

use sgf_core::ops::Op;
use sgf_gamedata::views::RelicView;

use crate::common;

const RELICS: &str = r#"
r_plain = {
	portrait = "GFX_relic_plain"
	triggered_country_modifier = { potential = { always = yes } planet_jobs_produces_mult = 0.1 }
	active_effect = { set_country_flag = own_flag }
	possible = { NOT = { has_country_flag = own_flag } }
}
r_flagged = {
	triggered_country_modifier = { potential = { has_country_flag = story_flag } planet_jobs_produces_mult = 0.1 }
}
r_counted = { active_effect = { add_resource = { alloys = 1000 mult = story_count } } }
r_measured = { active_effect = { add_resource = { alloys = 1000 mult = 2 } } }
r_welcomed = { }
"#;
const ON_ACTIONS: &str = "on_relic_received = {\n\tevents = {\n\t\trelic.1\n\t}\n}\n";
const EVENTS: &str = "namespace = relic\ncountry_event = {\n\tid = relic.1\n\tis_triggered_only = yes\n\t\
                      trigger = { last_received_relic = r_welcomed }\n}\n";

#[test]
fn a_relic_that_leans_on_the_events_that_give_it_says_so() {
    let (_dir, gd) = common::hand_written(&[
        ("common/relics/relics.txt", RELICS),
        ("common/on_actions/00_on_actions.txt", ON_ACTIONS),
        ("events/relic_events.txt", EVENTS),
    ]);
    let bound: Vec<(String, bool)> = (gd.relic_views().into_iter())
        .map(|view| (view.key, view.event_bound))
        .collect();
    let expected = [
        ("r_plain", false),
        ("r_flagged", true),
        ("r_counted", true),
        ("r_measured", false),
        ("r_welcomed", true),
    ];
    assert_eq!(bound, expected.map(|(key, bound)| (key.to_owned(), bound)));
}

#[test]
fn a_description_the_game_fills_in_is_left_out() {
    let text = "l_english:\n r_plain_desc:0 \"Made by [Owner.GetName].\"\n \
                r_flagged_desc:0 \"The winners:[contest.GetWinner1][contest.GetWinner2]\"\n \
                r_counted_desc:0 \"$r_flagged_desc$ No more.\"\n";
    let (_dir, gd) = common::hand_written(&[
        ("common/relics/relics.txt", RELICS),
        ("localisation/english/relics_l_english.yml", text),
    ]);
    let described: Vec<(String, Option<String>)> = (gd.relic_views().into_iter())
        .map(|view| (view.key, view.description))
        .take(3)
        .collect();
    let expected = [
        ("r_plain", Some("Made by your empire.")),
        ("r_flagged", None),
        ("r_counted", None),
    ];
    assert_eq!(
        described,
        expected.map(|(key, text)| (key.to_owned(), text.map(str::to_owned)))
    );
}

#[test]
fn the_real_relics_have_a_name_and_a_picture_and_say_what_they_do_for_an_empire() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let views: HashMap<String, RelicView> = (gd.relic_views().into_iter())
        .map(|view| (view.key.clone(), view))
        .collect();
    assert!(views.len() > 50, "{}", views.len());
    for view in views.values() {
        assert!(
            !view.name.contains('$') && !view.name.starts_with("r_"),
            "{view:?}"
        );
        assert!(view.icon.is_some(), "{view:?}");
        // The game fills in the winners' names and what befell the Baol.
        let filled = ["r_cfl_trophy", "r_tarnished_cfl_trophy", "r_the_last_baol"];
        assert_eq!(
            view.description.is_none(),
            filled.contains(&view.key.as_str()),
            "{view:?}"
        );
    }
    for bound in [
        "r_celestial_tear",
        "r_galatron",
        "r_infinity_root",
        "r_the_rulerchip",
        "r_war_forge",
    ] {
        assert!(views[bound].event_bound, "{bound}");
    }
    for free in ["r_dragon_trophy", "r_plasmic_core", "r_omnicodex"] {
        assert!(!views[free].event_bound, "{free}");
    }

    let mut session = common::open_4_6();
    let relic = "r_dragon_trophy".to_owned();
    session
        .apply(Op::AddRelic { country: 0, relic })
        .expect("add the trophy");
    let view = gd
        .relics_view(&session, 0)
        .expect("the player")
        .expect("an empire");
    assert_eq!(view.held, ["r_dragon_trophy"]);
    let lines = |key: &str| {
        let found = view.effects.iter().find(|each| each.relic == key);
        found.map(|each| each.lines.clone()).unwrap_or_default()
    };
    assert_eq!(
        lines("r_dragon_trophy").len(),
        1,
        "{:?}",
        lines("r_dragon_trophy")
    );
    // The game says "N/A" of it.
    assert!(lines("r_celestial_chart_0").is_empty());
    // Its bonus for nomads is not one this empire gets.
    assert_eq!(
        lines("r_khans_throne").len(),
        2,
        "{:?}",
        lines("r_khans_throne")
    );
}
