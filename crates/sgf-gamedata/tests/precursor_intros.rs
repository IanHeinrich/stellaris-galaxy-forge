//! A precursor's intro replayed from a throwaway install written in the base game's shape:
//! what it writes, what it leaves out on purpose, what it does not know, and the progress
//! its chain's events mark; then what an empire of a sample save holds, judged by the ops.

use crate::common;

use sgf_core::ops::{FlagHolder, Op, PrecursorStart};
use sgf_gamedata::GameData;
use sgf_gamedata::empires::empire_precursor::{
    EmpirePrecursor, HeldPrecursor, PrecursorOffer, PrecursorRefusal,
};
use sgf_gamedata::empires::precursor_intros::IntroError;

const EVENTS: &str = "events/fx_precursor_events.txt";

/// Two precursors, the survey on_action firing an intro for each, and an artifact reward
/// in the base game's shape.
fn install(events: &str) -> (tempfile::TempDir, GameData) {
    common::hand_written(&[
        (
            "localisation/english/fx_l_english.yml",
            "\u{feff}l_english:\n precursor_1:0 \"Vultaum\"\n",
        ),
        (
            "common/precursor_civilizations/00_precursors.txt",
            "precursor_1 = {\n}\nprecursor_2 = {\n}\n",
        ),
        (
            "common/on_actions/00_on_actions.txt",
            "on_survey_planet = {\n\trandom_events = {\n\t\t100 = 0\n\t\t6 = fx.1\n\t\t6 = fx.2\n\t}\n}\n",
        ),
        (
            "common/scripted_effects/00_effects.txt",
            r#"sgf_artifact_reward = {
	if = {
		limit = { has_ancrel = yes }
		custom_tooltip = minor_artifacts_found
		locked_random_list = {
			50 = { owner = { add_resource = { minor_artifacts = 50 } } }
			50 = { owner = { add_resource = { minor_artifacts = 150 } } }
		}
		hidden_effect = {
			owner = { country_event = { id = fx.900 days = 5 } }
		}
	}
}
"#,
        ),
        (EVENTS, events),
    ])
}

/// An intro in the shape of the base game's Vultaum intro, `precursor.1`, for `name` on the
/// region `flag`, with `option` in its option and `after` in its `after`; then an event of
/// its chain whose progress flag does not share the intro flag's stem, and an event that one
/// fires, whose flag marks no progress.
fn intro(id: &str, flag: &str, name: &str, option: &str, after: &str) -> String {
    format!(
        r#"ship_event = {{
	id = {id}
	is_triggered_only = yes
	event_chain = {name}_chain
	trigger = {{
		owner = {{
			is_ai = no
			has_precursor_intro = no
			NOT = {{ has_country_flag = sgf_never }}
		}}
		solar_system = {{ has_star_flag = {flag} }}
		owner = {{
			if = {{
				limit = {{ has_origin = origin_lost_makers }}
				has_country_flag = lost_makers_{flag}_selected
			}}
		}}
	}}
	immediate = {{
		owner = {{
			begin_event_chain = {{
				event_chain = "{name}_chain"
				target = THIS
			}}
			set_country_flag = {name}_intro
		}}
	}}
	option = {{
		name = INTERESTING
		hidden_effect = {{ owner = {{ country_event = {{ id = fx.800 days = 30 }} }} }}
		owner = {{
			tooltip = {{
				begin_event_chain = {{
					event_chain = "{name}_chain"
					target = THIS
				}}
			}}
			if = {{
				limit = {{ has_ancrel = yes }}
				sgf_artifact_reward = yes
			}}
		}}
		{option}
	}}
	after = {{
		hidden_effect = {{
			owner = {{
				if = {{
					limit = {{
						has_origin = origin_lost_makers
					}}
					set_country_flag = lost_maker_precursor_{name}
					country_event = {{ id = fx.700 days = 30 }}
				}}
			}}
		}}
		{after}
	}}
}}

ship_event = {{
	id = {id}0
	is_triggered_only = yes
	event_chain = {name}_chain
	immediate = {{
		hidden_effect = {{
			owner = {{ set_country_flag = {name}s_1 }}
		}}
	}}
	option = {{
		name = OK
		owner = {{ country_event = {{ id = {id}1 }} }}
	}}
}}

country_event = {{
	id = {id}1
	is_triggered_only = yes
	immediate = {{ set_country_flag = {name}_world_found }}
}}
"#
    )
}

fn events(option: &str, after: &str) -> String {
    format!(
        "namespace = fx\n\n{}\n{}",
        intro("fx.1", "precursor_1", "vultaum", option, after),
        intro("fx.2", "precursor_2", "yuht", "", "")
    )
}

fn vultaum() -> PrecursorStart {
    PrecursorStart {
        country_flags: vec!["vultaum_intro".to_owned()],
        global_flags: Vec::new(),
        event_chains: vec!["vultaum_chain".to_owned()],
        progress_flags: vec!["vultaums_1".to_owned()],
        chosen_flags: vec!["lost_makers_precursor_1_selected".to_owned()],
        ..PrecursorStart::default()
    }
}

#[test]
fn the_intro_writes_its_flags_and_chain_and_leaves_out_what_it_grants_and_delays() {
    let (_dir, gd) = install(&events(
        "set_global_flag = vultaum_started\n\t\tfrom = { set_planet_name = { key = Ruin } }",
        "",
    ));
    let intro = gd.precursor_intro("precursor_1").expect("an intro");
    assert_eq!(intro.event, "fx.1");
    assert_eq!(intro.chosen_flags, ["lost_makers_precursor_1_selected"]);
    assert_eq!(
        intro.skipped,
        [
            "country_event fx.800, delayed",
            "add_resource",
            "country_event fx.900, delayed",
            "set_planet_name on the planet surveyed",
            "if {has_origin=origin_lost_makers}, which no empire without a precursor meets",
        ]
    );
    assert!(intro.unknown.is_empty(), "{:?}", intro.unknown);
    assert_eq!(
        gd.precursor_start("precursor_1"),
        Ok(PrecursorStart {
            global_flags: vec!["vultaum_started".to_owned()],
            ..vultaum()
        })
    );
}

#[test]
fn the_ops_carry_the_start_and_the_name_the_legend_shows() {
    let (_dir, gd) = install(&events("", ""));
    let Ok(Op::AddPrecursor { name, start, .. }) = gd.add_precursor(0, "precursor_1") else {
        panic!("an add")
    };
    assert_eq!(name.as_deref(), Some("Vultaum"));
    assert_eq!(start, vultaum());
    let Ok(Op::RemovePrecursor { name, start, .. }) = gd.remove_precursor(0, "precursor_2") else {
        panic!("a removal")
    };
    assert_eq!(name.as_deref(), Some("Precursor 2"));
    assert_eq!(start.country_flags, ["yuht_intro"]);
}

#[test]
fn an_effect_the_replay_does_not_know_refuses_the_start_and_is_named() {
    let (_dir, gd) = install(&events(
        "owner = { add_modifier = { modifier = sgf_boon days = 360 } }\n\t\tif = { limit = { always = yes } owner = { set_country_flag = sgf_maybe } }\n\t\towner = { add_deposit = d_sgf }\n\t\towner = { country_event = { id = fx.600 } }",
        "owner = { add_opinion_modifier = { who = root modifier = sgf } set_country_flag = sgf_seen_@fromfrom }",
    ));
    let refused = IntroError::Unknown {
        precursor: "precursor_1".to_owned(),
        event: "fx.1".to_owned(),
        effects: [
            "add_modifier",
            "set_country_flag sgf_maybe behind a condition",
            "add_deposit on the empire",
            "country_event fx.600",
            "add_opinion_modifier",
            "set_country_flag sgf_seen_@fromfrom, named by its scope",
        ]
        .map(str::to_owned)
        .to_vec(),
    };
    assert_eq!(gd.precursor_start("precursor_1"), Err(refused.clone()));
    assert_eq!(gd.add_precursor(0, "precursor_1"), Err(refused.clone()));
    assert_eq!(
        refused.to_string(),
        "fx.1, the intro of precursor_1, does what Galaxy Forge can't write: add_modifier, set_country_flag sgf_maybe behind a condition, add_deposit on the empire, country_event fx.600, add_opinion_modifier, set_country_flag sgf_seen_@fromfrom, named by its scope"
    );
    assert!(gd.precursor_start("precursor_2").is_ok());
}

#[test]
fn the_intro_follows_a_scope_that_may_not_exist() {
    let (_dir, gd) = install(&events(
        "owner? = { set_country_flag = vultaum_seen }\n\t\tfrom.owner? = { add_modifier = { modifier = sgf_boon } }",
        "",
    ));
    let intro = gd.precursor_intro("precursor_1").expect("an intro");
    assert_eq!(intro.start.country_flags, ["vultaum_intro", "vultaum_seen"]);
    assert_eq!(intro.unknown, ["add_modifier"]);
}

/// An intro on the empire is the one these would refuse: what the replay does not know on the
/// surveying ship is only left out.
#[test]
fn what_an_option_says_of_itself_is_no_effect() {
    let fields = "exclusive_trigger = { is_ai = no }\n\t\thide_option_if_not_allowed = yes\n\t\tsound = event_ship_bridge\n\t\ttag = sgf_tag";
    for kind in ["ship_event", "country_event"] {
        let replayed = |option: &str| {
            let written = events(option, "").replacen("ship_event", kind, 1);
            let (_dir, gd) = install(&written);
            let start = gd.precursor_start("precursor_1");
            (gd.precursor_intro("precursor_1").expect("an intro"), start)
        };
        let (intro, start) = replayed(fields);
        assert_eq!(start, Ok(vultaum()), "{kind}");
        assert_eq!(intro, replayed("").0, "{kind}");

        let unknown = "owner = { add_modifier = { modifier = sgf_boon } }";
        let (intro, start) = replayed(&format!("{fields}\n\t\t{unknown}"));
        assert_eq!(intro.unknown, ["add_modifier"], "{kind}");
        assert!(start.is_err(), "{kind}");
    }
}

#[test]
fn a_precursor_no_survey_event_starts_has_no_start() {
    let (_dir, gd) = install(&events("", ""));
    assert_eq!(
        gd.precursor_start("precursor_3"),
        Err(IntroError::NoIntro {
            precursor: "precursor_3".to_owned()
        })
    );
}

#[test]
fn the_offers_say_which_intros_cannot_give_their_precursor() {
    let (_dir, gd) = install(&events(
        "owner = { add_modifier = { modifier = sgf_boon } }",
        "",
    ));
    assert_eq!(
        gd.precursor_offers(),
        [
            PrecursorOffer {
                key: "precursor_1".to_owned(),
                refused: Some(PrecursorRefusal::Unwritable),
                places: None,
                catch_up: false,
            },
            PrecursorOffer {
                key: "precursor_2".to_owned(),
                refused: None,
                places: None,
                catch_up: false,
            },
        ]
    );
}

/// The base game's catch-up events in their shape: `precursor.301` testing the Vultaum chain
/// as a condition, `precursor.320` switching on the Yuht chain.
const CATCH_UP: &str = r#"
namespace = precursor

country_event = {
	id = precursor.301
	is_triggered_only = yes
	trigger = {
		OR = {
			AND = { has_event_chain = "vultaum_chain" }
		}
	}
}

country_event = {
	id = precursor.320
	is_triggered_only = yes
	immediate = {
		switch = {
			trigger = has_event_chain
			yuht_chain = { set_country_flag = sgf_caught_up }
			default = { }
		}
	}
}
"#;

#[test]
fn an_offer_says_whether_the_catch_up_events_name_its_chain() {
    let (_dir, gd) = install(&format!(
        "{}\n{CATCH_UP}",
        events("owner = { add_modifier = { modifier = sgf_boon } }", "")
    ));
    assert_eq!(gd.catch_up_chains(), ["vultaum_chain", "yuht_chain"]);
    let caught: Vec<bool> = gd.precursor_offers().iter().map(|o| o.catch_up).collect();
    assert_eq!(caught, [true, true], "a refused intro is still named");

    let (_dir, without) = install(&events("", ""));
    assert!(without.catch_up_chains().is_empty());
    assert!(without.precursor_offers().iter().all(|o| !o.catch_up));
}

/// What the 4.5 sample's country 0 holds once `edits` have been applied to it.
fn held_after(gd: &GameData, edits: Vec<Op>) -> Vec<HeldPrecursor> {
    let mut session = common::open_4_5();
    for op in edits {
        session.apply(op).expect("the edit applies");
    }
    gd.empire_precursor(&session, 0).held.expect("read")
}

fn country_flag(name: &str) -> Op {
    Op::AddFlag {
        holder: FlagHolder::Country { country: 0 },
        name: name.to_owned(),
    }
}

#[test]
fn an_empire_holds_each_precursor_the_removal_would_take_back_or_whose_marks_it_has() {
    let (_dir, gd) = install(&events("", ""));
    assert_eq!(held_after(&gd, Vec::new()), []);
    let give = |precursor: &str| gd.add_precursor(0, precursor).expect("an add");
    let given = |precursor: &str| HeldPrecursor::Given {
        precursor: precursor.to_owned(),
    };
    let other = |precursor: &str| HeldPrecursor::Other {
        precursor: precursor.to_owned(),
    };
    assert_eq!(
        held_after(&gd, vec![give("precursor_2")]),
        [given("precursor_2")]
    );
    assert_eq!(
        held_after(&gd, vec![give("precursor_2"), give("precursor_1")]),
        [given("precursor_1"), given("precursor_2")],
        "in definition order"
    );
    assert_eq!(
        held_after(&gd, vec![give("precursor_2"), country_flag("yuhts_1")]),
        [HeldPrecursor::Progressed {
            precursor: "precursor_2".to_owned()
        }]
    );
    for chosen in ["precursor_1", "precursor_2"] {
        let n = &chosen["precursor_".len()..];
        let flag = format!("lost_makers_precursor_{n}_selected");
        assert_eq!(held_after(&gd, vec![country_flag(&flag)]), [other(chosen)]);
    }
    assert_eq!(
        held_after(
            &gd,
            vec![
                country_flag("lost_makers_precursor_2_selected"),
                give("precursor_1")
            ]
        ),
        [given("precursor_1"), other("precursor_2")]
    );
    assert_eq!(
        gd.empire_precursor(&common::open_4_5(), 0),
        EmpirePrecursor {
            country: 0,
            held: Some(Vec::new())
        }
    );
}
