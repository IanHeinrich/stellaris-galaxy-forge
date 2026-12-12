//! An intro that places its start on the planet surveyed, replayed from a throwaway install in
//! the shape of the base game's Zroni and Jinxon intros: what it places, the scopes it names
//! flags by, what it leaves out, what it does not know, the chains its site and anomaly go on
//! to, what the offers say it places, and the planets of its region it can go on.

use crate::common;

use sgf_core::ops::PrecursorPlanetRefusal;
use sgf_core::ops::{
    FlagHolder, Op, PrecursorFlag, PrecursorPlanet, PrecursorScope, PrecursorSite,
};
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::empire_precursor::{PrecursorPlaces, TakenBy};

/// Precursor `precursor_1`, whose intro `fx.1` runs `immediate` and `option`, with a dig site
/// type and an anomaly category whose finishing events begin a chain.
fn install(immediate: &str, option: &str) -> (tempfile::TempDir, GameData) {
    let events = format!(
        r#"namespace = fx

ship_event = {{
	id = fx.1
	is_triggered_only = yes
	trigger = {{
		owner = {{ is_ai = no }}
		solar_system = {{ has_star_flag = precursor_1 }}
		OR = {{
			NOT = {{ has_global_flag = fx_started }}
			owner = {{
				has_origin = origin_lost_makers
				has_country_flag = lost_makers_precursor_1_selected
			}}
		}}
	}}
	immediate = {{
		set_global_flag = fx_started
		owner = {{ set_country_flag = fx_intro }}
		{immediate}
	}}
	option = {{
		name = CURIOUS
		{option}
	}}
}}

fleet_event = {{
	id = fx.2
	is_triggered_only = yes
	immediate = {{
		owner = {{
			begin_event_chain = {{ event_chain = fx_chain target = this }}
			set_country_flag = fx_site_dug
		}}
	}}
}}
"#
    );
    common::hand_written(&[
        (
            "common/precursor_civilizations/00_precursors.txt",
            "precursor_1 = {\n}\n",
        ),
        (
            "common/on_actions/00_on_actions.txt",
            "on_survey_planet = {\n\trandom_events = {\n\t\t6 = fx.1\n\t}\n}\n",
        ),
        (
            "common/archaeological_site_types/00_sites.txt",
            "fx_digsite = {\n\tstages = 1\n\tstage = {\n\t\tdifficulty = 3\n\t\tevent = fx.2\n\t}\n}\n",
        ),
        (
            "common/anomalies/00_categories.txt",
            "FX_CAT = {\n\tlevel = 6\n\tspawn_chance = { base = 0 }\n\ton_spawn = { set_planet_flag = precursor_world }\n\ton_success = fx.2\n}\n",
        ),
        ("events/fx_events.txt", &events),
    ])
}

fn flag(holder: PrecursorScope, name: &str, suffix: Option<PrecursorScope>) -> PrecursorFlag {
    PrecursorFlag {
        holder,
        name: name.to_owned(),
        suffix,
    }
}

#[test]
fn a_dig_site_deposit_and_flags_named_by_scope_are_placed_and_research_is_left_out() {
    let (_dir, gd) = install(
        "solar_system = { set_star_flag = first_fx_site@root.owner }\n\t\tfrom = { prevent_anomaly = yes }",
        "from = {\n\t\t\tcreate_archaeological_site = fx_digsite\n\t\t\troot.owner = { set_country_flag = fx_arc_@prev }\n\t\t\tadd_deposit = d_fx\n\t\t}\n\t\towner = { add_monthly_resource_mult = { resource = engineering_research value = 5 } }",
    );
    let intro = gd.precursor_intro("precursor_1").expect("an intro");
    assert!(intro.unknown.is_empty(), "{:?}", intro.unknown);
    assert!(
        intro
            .skipped
            .contains(&"add_monthly_resource_mult".to_owned())
    );
    let start = gd.precursor_start("precursor_1").expect("a start");
    assert_eq!(
        start.planet,
        PrecursorPlanet {
            dig_site: Some(PrecursorSite {
                site_type: "fx_digsite".to_owned(),
                difficulty: 3,
            }),
            deposit: Some("d_fx".to_owned()),
            anomaly: None,
            prevent_anomaly: true,
            flags: vec![
                flag(
                    PrecursorScope::System,
                    "first_fx_site",
                    Some(PrecursorScope::Country)
                ),
                flag(
                    PrecursorScope::Country,
                    "fx_arc_",
                    Some(PrecursorScope::Planet)
                ),
            ],
        }
    );
    assert_eq!(start.country_flags, ["fx_intro"]);
    assert_eq!(start.global_flags, ["fx_started"]);
    assert_eq!(start.chosen_flags, ["lost_makers_precursor_1_selected"]);
    assert_eq!(start.progress_chains, ["fx_chain"]);
    assert_eq!(start.progress_flags, ["fx_site_dug"]);
    assert!(
        gd.precursor_marks()
            .event_chains
            .contains(&"fx_chain".to_owned())
    );
}

#[test]
fn an_anomaly_for_the_owner_is_placed_without_its_on_spawn() {
    let (_dir, gd) = install(
        "from = { add_anomaly = { category = FX_CAT target = prev.owner } }",
        "",
    );
    let start = gd.precursor_start("precursor_1").expect("a start");
    assert_eq!(start.planet.anomaly.as_deref(), Some("FX_CAT"));
    assert!(start.planet.flags.is_empty(), "on_spawn does not run");
    assert_eq!(start.progress_chains, ["fx_chain"]);
    let Ok(Op::AddPrecursor { body, .. }) = gd.add_precursor_on(0, "precursor_1", Some(7)) else {
        panic!("an add")
    };
    assert_eq!(body, Some(7));
}

#[test]
fn what_the_start_cannot_place_is_named() {
    let (_dir, gd) = install(
        "from = {\n\t\t\tadd_anomaly = { category = FX_CAT target = prev }\n\t\t\tadd_deposit = d_one\n\t\t\tadd_deposit = d_two\n\t\t\tcreate_archaeological_site = fx_nowhere\n\t\t}\n\t\tset_planet_flag = on_the_ship\n\t\tsolar_system = { set_star_flag = fx_seen@fromfrom }",
        "",
    );
    let intro = gd.precursor_intro("precursor_1").expect("an intro");
    assert_eq!(
        intro.unknown,
        [
            "add_anomaly FX_CAT for no empire",
            "a second add_deposit",
            "create_archaeological_site fx_nowhere, a site type with no stage to start at",
            "set_planet_flag on the surveying ship",
            "set_star_flag fx_seen@fromfrom, named by its scope",
        ]
    );
}

/// The 4.5 sample with each of `flags` added, `None` holding it in the galaxy's flags and
/// `Some` in that country's.
fn flagged(flags: &[(Option<u32>, &str)]) -> sgf_core::session::Session {
    let mut session = common::open_4_5();
    for &(country, name) in flags {
        let holder = match country {
            Some(country) => FlagHolder::Country { country },
            None => FlagHolder::Galaxy,
        };
        session
            .apply(Op::AddFlag {
                holder,
                name: name.to_owned(),
                value: None,
            })
            .expect("the flag");
    }
    session
}

#[test]
fn a_precursor_the_galaxy_has_given_or_an_origin_chose_is_taken_by_that_empire() {
    let (_dir, gd) = install("from = { add_deposit = d_fx }", "");
    let taken = |session: &sgf_core::session::Session| {
        let taken = gd.taken_precursors(session);
        assert!(
            taken.iter().all(|taken| taken.key == "precursor_1"),
            "{taken:?}"
        );
        taken.into_iter().map(|taken| taken.by).collect::<Vec<_>>()
    };
    let chosen = "lost_makers_precursor_1_selected";
    assert_eq!(taken(&flagged(&[])), []);
    assert_eq!(
        taken(&flagged(&[(Some(0), chosen)])),
        [],
        "no global flag, not taken"
    );
    assert_eq!(
        taken(&flagged(&[(None, "fx_started"), (Some(1), chosen)])),
        [TakenBy::Reserved { country: 1 }]
    );
    assert_eq!(
        taken(&flagged(&[
            (None, "fx_started"),
            (Some(1), chosen),
            (Some(0), "fx_intro")
        ])),
        [TakenBy::Given { country: 0 }],
        "the empire given it comes before the one that chose it"
    );
    assert_eq!(taken(&flagged(&[(None, "fx_started")])), [TakenBy::Unknown]);
}

const ANOMALY_INTRO: &str = "from = { add_anomaly = { category = FX_CAT target = prev.owner } }";
const SITE_INTRO: &str = "from = { create_archaeological_site = fx_digsite }";

#[test]
fn an_offer_says_what_its_start_places_on_the_planet() {
    let places = |immediate: &str| {
        let (_dir, gd) = install(immediate, "");
        let offers = gd.precursor_offers();
        assert_eq!(offers.len(), 1, "{offers:?}");
        assert_eq!(offers[0].refused, None, "{offers:?}");
        offers[0].places.clone()
    };
    assert_eq!(
        places(SITE_INTRO),
        Some(PrecursorPlaces::DigSite {
            site_type: "fx_digsite".to_owned()
        })
    );
    assert_eq!(
        places(ANOMALY_INTRO),
        Some(PrecursorPlaces::Anomaly {
            category: "FX_CAT".to_owned()
        })
    );
    assert_eq!(
        places("from = { add_deposit = d_fx }"),
        Some(PrecursorPlaces::Marks)
    );
    assert_eq!(places(""), None);
}

/// The 4.5 sample with country 0's capital system and every system a lane joins to it added
/// to `precursor_1`'s region, and that capital system.
fn region_round_capital() -> (Session, u32) {
    let mut session = common::open_4_5();
    let graph = session.graph();
    let capital = graph
        .countries
        .iter()
        .find(|country| country.id == 0)
        .and_then(|country| country.capital_system)
        .expect("country 0's capital");
    let mut systems = vec![capital];
    systems.extend(graph.lane_adjacency()[&capital].iter().copied());
    systems.sort_unstable();
    systems.dedup();
    // The sample already holds a `precursor_1` region, some of it beside the capital.
    systems.retain(|id| {
        let flags = &graph.systems[id].flags;
        !flags.iter().any(|flag| flag.name == "precursor_1")
    });
    for system in systems {
        session
            .apply(Op::AddFlag {
                holder: FlagHolder::System { system },
                name: "precursor_1".to_owned(),
                value: None,
            })
            .expect("the region flag");
    }
    (session, capital)
}

#[test]
fn the_planets_of_a_region_are_listed_nearest_first_with_what_the_add_refuses() {
    let (_dir, gd) = install(ANOMALY_INTRO, "");
    let (mut session, capital) = region_round_capital();
    let before = gd
        .precursor_planets(&session, 0, "precursor_1")
        .expect("the planets");
    let cut = before
        .iter()
        .find(|p| p.system != capital)
        .expect("a planet beside the capital")
        .system;
    session
        .apply(Op::IsolateSystem { system: cut })
        .expect("no lane reaches it");
    let planets = gd
        .precursor_planets(&session, 0, "precursor_1")
        .expect("the planets");
    assert!(planets.iter().any(|p| p.jumps == Some(0)), "{planets:?}");
    assert!(planets.iter().any(|p| p.jumps == Some(1)), "{planets:?}");
    assert!(
        planets
            .iter()
            .all(|p| (p.jumps == Some(0)) == (p.system == capital))
    );
    assert!(
        planets
            .iter()
            .all(|p| (p.jumps.is_none()) == (p.system == cut)),
        "{planets:?}"
    );
    let order: Vec<(u32, &str)> = planets
        .iter()
        .map(|p| (p.jumps.unwrap_or(u32::MAX), p.name.as_str()))
        .collect();
    let mut sorted = order.clone();
    sorted.sort();
    assert_eq!(
        order, sorted,
        "nearest first, unreachable last, then by name"
    );
    assert!(planets.iter().all(|p| !p.name.is_empty()));
    assert!(planets.iter().all(|p| !p.class_name.is_empty()));
    assert!(
        planets.iter().all(|p| !p.class.ends_with("_star")),
        "no stars: {planets:?}"
    );
    let held: Vec<_> = planets.iter().filter(|p| p.refused.is_some()).collect();
    let free = planets
        .iter()
        .find(|p| p.refused.is_none())
        .expect("a free planet");
    session
        .apply(Op::AddAnomaly {
            body: free.body,
            category: "FX_OTHER".to_owned(),
            found_by: None,
        })
        .expect("an anomaly");
    let after = gd
        .precursor_planets(&session, 0, "precursor_1")
        .expect("the planets");
    let refused = after.iter().find(|p| p.body == free.body).expect("listed");
    assert_eq!(
        refused.refused,
        Some(PrecursorPlanetRefusal::Anomaly {
            category: "FX_OTHER".to_owned()
        })
    );
    assert_eq!(
        after.iter().filter(|p| p.refused.is_some()).count(),
        held.len() + 1
    );
    let none = gd.precursor_planets(&session, 0, "precursor_2");
    assert!(
        none.is_ok_and(|planets| planets.is_empty()),
        "no such precursor"
    );
}

#[test]
fn a_dig_site_start_refuses_a_planet_holding_a_site() {
    let (_dir, gd) = install(SITE_INTRO, "");
    let (mut session, _) = region_round_capital();
    let planets = gd
        .precursor_planets(&session, 0, "precursor_1")
        .expect("the planets");
    let free = planets
        .iter()
        .find(|p| p.refused.is_none())
        .expect("a free planet");
    session
        .apply(Op::AddDigSite {
            body: free.body,
            site_type: "fx_other_site".to_owned(),
            difficulty: 1,
        })
        .expect("a site");
    let after = gd
        .precursor_planets(&session, 0, "precursor_1")
        .expect("the planets");
    let refused = after.iter().find(|p| p.body == free.body).expect("listed");
    assert_eq!(
        refused.refused,
        Some(PrecursorPlanetRefusal::DigSite {
            site_type: "fx_other_site".to_owned()
        })
    );
}
