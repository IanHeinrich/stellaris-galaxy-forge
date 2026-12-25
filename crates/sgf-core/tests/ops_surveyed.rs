//! The survey ops on the 4.x samples: the diffs a survey writes, on a body nobody surveyed,
//! one another country surveyed first and one of the home system, the country's list in order,
//! and every byte back through undo and the inverse.

use sgf_core::entity::{EntityKind, get_planet_page};
use sgf_core::ops::{BinaryFlagsBefore, Op, SurveyMarks};
use sgf_core::session::Session;

use crate::common;
use common::diff::{consistent_step, snapshot_step};
use common::examples::{CHORS_COMPASS, meissa_v, save_4_5_with_added_ring_world};
use common::spec::{SAMPLE_4_5, rerolled};
use common::{
    assert_refusals, current, entity_text, field_step, from_text, open, open_3_4, open_4_5,
    open_4_6, open_edited_sample, text,
};

const PLAYER: u32 = 0;

fn survey(country: u32, body: u32) -> Op {
    Op::SetSurveyed {
        country,
        body,
        surveyed: true,
        marks: None,
    }
}

fn unsurvey(country: u32, body: u32) -> Op {
    Op::SetSurveyed {
        country,
        body,
        surveyed: false,
        marks: None,
    }
}

fn surveyor(session: &Session, body: u32) -> Option<u32> {
    let page = get_planet_page(session.doc(), body).unwrap_or_else(|e| panic!("{body}: {e}"));
    page.surveyed_by
}

/// The `(type, id)` of every entry of the country's `surveyed_deposit_holders`.
fn list(session: &Session, country: u32) -> Vec<(u32, u32)> {
    let text = entity_text(session, EntityKind::Country, country);
    let Some((_, rest)) = text.split_once("\n\t\tsurveyed_deposit_holders=\n\t\t{\n") else {
        return Vec::new();
    };
    let (block, _) = rest.split_once("\n\t\t}").expect("the list closes");
    let numbers: Vec<u32> = block
        .split_whitespace()
        .filter_map(|word| word.split_once('=')?.1.parse().ok())
        .collect();
    numbers
        .chunks(2)
        .map(|entry| (entry[0], entry[1]))
        .collect()
}

#[test]
fn a_body_nobody_surveyed_gets_the_list_entry_the_name_and_the_bit() {
    for (open, body, name, named, flags) in [
        (
            open_4_5 as fn() -> Session,
            585,
            "unsurveyed_4_5",
            "Xu Nur I #585",
            BinaryFlagsBefore::Absent,
        ),
        (
            open_4_6,
            585,
            "unsurveyed_4_6",
            "Soiu VII b #585",
            BinaryFlagsBefore::Held { value: 584 },
        ),
    ] {
        let mut session = common::warm(open());
        let step = field_step(&mut session, name, survey(PLAYER, body), |session| {
            surveyor(session, body)
        });
        assert_eq!(step.before, None);
        assert_eq!(step.after, Some(PLAYER));
        assert!(
            step.result.entry.description.to_string().contains(named),
            "{}",
            step.result.entry.description
        );
        let index = list(&session, PLAYER)
            .iter()
            .position(|&entry| entry == (0, body))
            .expect("listed");
        assert_eq!(
            step.result.inverse,
            Op::SetSurveyed {
                country: PLAYER,
                body,
                surveyed: false,
                marks: Some(SurveyMarks {
                    named: true,
                    binary_flags: Some(flags),
                    line: false,
                    index: Some(index as u32),
                }),
            }
        );
        session.apply(unsurvey(PLAYER, body)).expect("unsurvey");
        assert_eq!(list(&session, PLAYER), list(&open(), PLAYER), "{name}");
        // The bit the survey set stays, as the game's own `set_surveyed` leaves it.
        let opened = entity_text(&open(), EntityKind::Planet, body);
        let bit = match flags {
            BinaryFlagsBefore::Held { value } => format!("binary_flags={}", value | 4),
            BinaryFlagsBefore::Absent => "binary_flags=68".to_owned(),
        };
        let now = entity_text(&session, EntityKind::Planet, body);
        assert!(
            now.contains(&bit) && !opened.contains(&bit),
            "{name}: {now}"
        );
        assert_eq!(surveyor(&session, body), None, "{name}");
    }
}

#[test]
fn a_body_another_country_surveyed_first_keeps_its_name() {
    let mut session = open();
    snapshot_step(&mut session, "second_surveyor_4_4", survey(PLAYER, 749));
    assert_eq!(surveyor(&session, 749), Some(17));
    session.apply(unsurvey(PLAYER, 749)).expect("unsurvey");
    assert_eq!(current(&session), session.doc().original());

    // The first surveyor's survey going takes its name along, and the bit stays.
    snapshot_step(&mut session, "first_surveyor_4_4", unsurvey(17, 749));
    assert_eq!(surveyor(&session, 749), None);
    session.apply(survey(17, 749)).expect("survey");
    assert_eq!(current(&session), session.doc().original());
}

#[test]
fn a_home_body_unsurveyed_leaves_the_list_alone_and_surveyed_again_names_the_country() {
    let mut session = open_4_5();
    snapshot_step(&mut session, "home_body_4_5", unsurvey(PLAYER, 3));
    consistent_step(&mut session, "survey", survey(PLAYER, 3));
    assert_eq!(list(&session, PLAYER), list(&open_4_5(), PLAYER));
    assert_eq!(surveyor(&session, 3), Some(PLAYER));
}

/// Body 16 is a star of country 1's home system, listed by it from the start.
#[test]
fn a_body_another_country_lists_gets_the_list_entry_alone() {
    let mut session = open_4_5();
    snapshot_step(&mut session, "foreign_home_body_4_5", survey(PLAYER, 16));
    assert_eq!(surveyor(&session, 16), None);
    let surveyed = current(&session);
    session.apply(unsurvey(PLAYER, 16)).expect("unsurvey");
    assert_eq!(current(&session), session.doc().original());
    session.apply(survey(PLAYER, 16)).expect("survey again");
    assert!(current(&session) == surveyed);

    // Listed by an op of this session, then by nobody.
    let mut session = open_4_5();
    session.apply(survey(1, 585)).expect("survey");
    let planet = entity_text(&session, EntityKind::Planet, 585);
    session.apply(survey(PLAYER, 585)).expect("survey");
    assert_eq!(entity_text(&session, EntityKind::Planet, 585), planet);
    session.apply(unsurvey(1, 585)).expect("unsurvey");
    session.apply(unsurvey(PLAYER, 585)).expect("unsurvey");
    session.apply(survey(PLAYER, 585)).expect("survey");
    assert_eq!(surveyor(&session, 585), Some(PLAYER));
}

/// Whether the body stands before every entry, between two or after the last, the list is in
/// the order the game keeps, also past entries of another type.
#[test]
fn a_country_s_list_stays_in_type_and_id_order() {
    let mut session = open_4_5();
    // 16777218 holds planets and three entries of type 2.
    for country in [PLAYER, 16_777_218] {
        let mut expected = list(&session, country);
        assert!(expected.is_sorted());
        for body in [6000, 0, 700, 585, 1131] {
            if expected.contains(&(0, body)) {
                session.apply(unsurvey(country, body)).expect("unsurvey");
            } else {
                expected.push((0, body));
            }
            session.apply(survey(country, body)).expect("survey");
        }
        expected.sort_unstable();
        assert_eq!(list(&session, country), expected, "{country}");
    }
}

#[test]
fn a_country_with_no_survey_gets_the_list_and_loses_it_with_the_last() {
    // 22 is an enclave without the list, 42 a pre-FTL country with one survey.
    let mut session = open();
    snapshot_step(&mut session, "first_survey_4_4", survey(22, 585));
    session.apply(unsurvey(22, 585)).expect("unsurvey");
    assert_eq!(current(&session), session.doc().original());

    let mut session = open_4_5();
    snapshot_step(&mut session, "last_survey_4_5", unsurvey(42, 2447));
    // Nobody else lists it now, so the survey is a first one.
    session.apply(survey(42, 2447)).expect("survey");
    assert_eq!(list(&session, 42), [(0, 2447)]);
    assert_eq!(surveyor(&session, 2447), Some(42));
}

#[test]
fn several_bodies_change_as_one_by_one_and_those_that_are_so_are_passed_over() {
    let bodies = [6000, 3, 585, 700, 749, 1129, 586];
    let plural = |surveyed| Op::SetSurveyedBodies {
        country: PLAYER,
        bodies: bodies.to_vec(),
        surveyed,
    };
    for (surveyed, changed) in [(true, "5 bodies"), (false, "2 bodies")] {
        let mut one_by_one = open_4_5();
        for body in bodies {
            let op = Op::SetSurveyed {
                country: PLAYER,
                body,
                surveyed,
                marks: None,
            };
            let _ = one_by_one.apply(op);
        }
        let mut session = open_4_5();
        let result = consistent_step(&mut session, "the plural", plural(surveyed));
        assert!(current(&session) == current(&one_by_one), "{surveyed}");
        let description = result.entry.description.to_string();
        assert!(description.contains(changed), "{description}");
        session.undo().expect("undo").expect("an edit");
        assert!(current(&session) == session.doc().original(), "{surveyed}");
    }
}

#[test]
fn a_survey_is_refused_only_for_what_is_not_there_or_is_so_already() {
    let empire = "Test Empire #0";
    assert_refusals(
        &mut open_4_5(),
        [
            (survey(999_999, 585), "country 999999 does not exist"),
            (survey(PLAYER, 999_999), "planet 999999 does not exist"),
            (
                survey(PLAYER, 3),
                &format!("{empire} has already surveyed planet #3"),
            ),
            (
                unsurvey(PLAYER, 585),
                &format!("{empire} has not surveyed Xu Nur I #585"),
            ),
        ],
    );
    let bodies = |bodies: &[u32]| Op::SetSurveyedBodies {
        country: PLAYER,
        bodies: bodies.to_vec(),
        surveyed: true,
    };
    assert_refusals(
        &mut open_4_5(),
        [
            (bodies(&[]), "no entries given"),
            (bodies(&[585, 999_999]), "planet 999999 does not exist"),
            (
                bodies(&[3, 4]),
                &format!("{empire} has already surveyed 2 bodies"),
            ),
        ],
    );
    assert_refusals(
        &mut open_3_4(),
        [(
            survey(PLAYER, 3),
            "this edit needs a save from Stellaris 3.10 or later, not Cepheus v3.4.5",
        )],
    );
}

#[test]
fn a_country_that_went_with_its_homeworld_is_refused() {
    let mut session = open_4_6();
    let countries = |session: &Session| -> Vec<u32> {
        let countries = &session.graph().countries;
        countries.iter().map(|country| country.id).collect()
    };
    let before = countries(&session);
    // The system of a pre-FTL homeworld.
    session
        .apply(Op::DeleteSystem { system: 457 })
        .expect("delete");
    let left = countries(&session);
    let country = before
        .into_iter()
        .find(|id| !left.contains(id))
        .expect("the country went");
    let gone = format!("country {country} does not exist");
    let reveal = Op::AddVisitedSystem {
        country,
        system: 12,
    };
    assert_refusals(
        &mut session,
        [(survey(country, 585), &*gone), (reveal, &*gone)],
    );
}

/// The 3.10 to 3.14 shape: the list of 4.x, no `binary_flags`, and `surveyed=yes` on the body.
/// Country 1 lists its star and its homeworld.
#[test]
fn a_3_14_body_gets_a_line_in_place_of_the_bit() {
    let open = || from_text(CUT_DOWN_3_14.to_owned(), META_3_14.to_vec());
    for (name, body) in [
        ("deposits_3_14", 2),
        ("bare_3_14", 3),
        ("home_star_3_14", 0),
    ] {
        snapshot_step(&mut open(), name, survey(PLAYER, body));
    }

    for body in [2, 3] {
        let mut session = open();
        let listed = list(&session, PLAYER);
        session.apply(survey(PLAYER, body)).expect("survey");
        session.apply(unsurvey(PLAYER, body)).expect("unsurvey");
        assert_eq!(list(&session, PLAYER), listed);
        let planet = entity_text(&session, EntityKind::Planet, body);
        assert!(!planet.contains("surveyed_by"));
        assert!(planet.contains("\n\t\t\tsurveyed=yes\n"), "{planet}");
    }

    // Country 1 lists the star, so a survey writes nothing on it.
    let mut session = open();
    let listed = list(&session, PLAYER);
    session.apply(survey(PLAYER, 0)).expect("survey");
    assert_ne!(list(&session, PLAYER), listed);
    session.apply(unsurvey(PLAYER, 0)).expect("unsurvey");
    assert_eq!(list(&session, PLAYER), listed);
    assert_eq!(text(&session), CUT_DOWN_3_14);
}

#[test]
fn a_surveyor_that_does_not_list_the_body_loses_the_name() {
    const FIRST: u32 = 16_777_221;
    let country = entity_text(&open_4_5(), EntityKind::Country, FIRST);
    let entry = "\t\t\t{\n\t\t\t\ttype=0\n\t\t\t\tid=185\n\t\t\t}\n \n";
    let cut = country.replacen(entry, "", 1);
    assert_ne!(cut, country);
    let mut session = open_edited_sample(common::SAMPLE_4_5, |gamestate, _| {
        *gamestate = gamestate.replacen(&country, &cut, 1);
    });
    consistent_step(&mut session, "unsurvey", unsurvey(FIRST, 185));
    assert_eq!(surveyor(&session, 185), None);
    session.undo().expect("undo").expect("an edit");
    assert!(current(&session) == session.doc().original());
}

/// A list this editor could not edit does not stop an edit that leaves it alone.
#[test]
fn removing_a_body_no_list_holds_reads_no_list_s_shape() {
    let entry = "\t\t\t{\n\t\t\t\ttype=0\n\t\t\t\tid=3\n\t\t\t}\n";
    let mut session = open_edited_sample(common::SAMPLE_4_5, |gamestate, _| {
        assert!(gamestate.contains(entry));
        *gamestate = gamestate.replacen(entry, "\t\t\t{ type=0 id=3 }\n", 1);
    });
    let reveal = Op::AddVisitedSystem {
        country: PLAYER,
        system: 12,
    };
    session.apply(reveal).expect("reveal");
    let before = current(&session);
    let added = session.apply(meissa_v()).expect("add");
    let body = added.created.planets[0];
    session.apply(Op::RemoveBody { body }).expect("remove");
    assert!(current(&session) == before);
    let error = session.apply(survey(PLAYER, 585)).expect_err("the shape");
    assert!(error.to_string().contains("multi-line shape"), "{error}");
}

/// A body the next add takes the id of must not load surveyed.
#[test]
fn the_surveys_of_an_added_body_go_with_it() {
    let mut session = open_4_5();
    let added = session.apply(meissa_v()).expect("add");
    let body = added.created.planets[0];
    session.apply(survey(PLAYER, body)).expect("survey");
    session.apply(Op::RemoveBody { body }).expect("remove");
    assert!(!list(&session, PLAYER).contains(&(0, body)));
    assert!(current(&session) == session.doc().original());

    let mut session = open_4_5();
    let system = SAMPLE_4_5.id;
    session
        .apply(Op::AddSystemFromSpec {
            spec: (SAMPLE_4_5.spike)(),
        })
        .expect("add");
    for body in common::planet_ids(&session, system) {
        session.apply(survey(PLAYER, body)).expect("survey");
    }
    session
        .apply(Op::ReplaceSystemFromSpec {
            system,
            spec: rerolled((SAMPLE_4_5.spike)()),
        })
        .expect("replace");
    assert_eq!(list(&session, PLAYER), list(&open_4_5(), PLAYER));
    for body in common::planet_ids(&session, system) {
        session.apply(survey(PLAYER, body)).expect("survey");
    }
    session.apply(Op::RemoveSystem { system }).expect("remove");
    assert!(current(&session) == session.doc().original());

    let mut session = save_4_5_with_added_ring_world();
    let ring: Vec<u32> = common::planet_ids(&session, CHORS_COMPASS)
        .into_iter()
        .filter(|id| !common::planet_ids(&open_4_5(), CHORS_COMPASS).contains(id))
        .collect();
    assert_eq!(ring.len(), 6);
    for body in ring {
        session.apply(survey(PLAYER, body)).expect("survey");
    }
    session
        .apply(Op::DeleteRingWorld {
            system: CHORS_COMPASS,
            radius: None,
            rings: None,
        })
        .expect("delete the ring");
    // A deleted planet's entries are left to the game, and no planet added later takes its id.
    let added = session.apply(meissa_v()).expect("a planet");
    let &[planet] = added.created.planets.as_slice() else {
        panic!("{:?}", added.created);
    };
    assert!(!list(&session, PLAYER).contains(&(0, planet)));
}

const META_3_14: &[u8] =
    b"version=\"Circinus v3.14.15926\"\nname=\"Test Empire\"\ndate=\"2210.01.01\"\n";

const CUT_DOWN_3_14: &str = r#"version="Circinus v3.14.15926"
name="Test Empire"
date="2210.01.01"
galactic_object=
{
	0=
	{
		coordinate=
		{
			x=0
			y=0
			origin=4294967295
			randomized=yes
		}
		type=star
		name=
		{
			key="Home"
			literal=yes
		}
		planet=0
		planet=1
		planet=2
		planet=3
		star_class="sc_g"
		inner_radius=100
		outer_radius=200
	}
}
planets=
{
	planet=
	{
		0=
		{
			name=
			{
				key="Body 0"
				literal=yes
			}
			planet_class="pc_g_star"
			coordinate=
			{
				x=0
				y=0
				origin=0
				randomized=no
				visual_height=0.000000
			}
			orbit=0
			planet_size=12
			kill_pop="0.01.01"
			entity=0
			surveyed_by=1
			favorite_jobs=
			{
			}
			recalc_pops=yes
		}
		1=
		{
			name=
			{
				key="Body 1"
				literal=yes
			}
			planet_class="pc_continental"
			coordinate=
			{
				x=-40
				y=0
				origin=0
				randomized=no
				visual_height=0.000000
			}
			orbit=40
			planet_size=12
			kill_pop="0.01.01"
			entity=0
			favorite_jobs=
			{
			}
			recalc_pops=yes
		}
		2=
		{
			name=
			{
				key="Body 2"
				literal=yes
			}
			planet_class="pc_barren"
			coordinate=
			{
				x=-60
				y=0
				origin=0
				randomized=no
				visual_height=0.000000
			}
			orbit=60
			planet_size=12
			kill_pop="0.01.01"
			entity=0
			trigger_megastructure_icon=yes
			deposits=
			{
				0 
			}
			favorite_jobs=
			{
			}
			recalc_pops=yes
		}
		3=
		{
			name=
			{
				key="Body 3"
				literal=yes
			}
			planet_class="pc_barren_cold"
			coordinate=
			{
				x=-80
				y=0
				origin=0
				randomized=no
				visual_height=0.000000
			}
			orbit=80
			planet_size=12
			kill_pop="0.01.01"
			entity=0
			picture="pc_barren_cold"
			favorite_jobs=
			{
			}
			recalc_pops=yes
		}
	}
}
country=
{
	0=
	{
		name=
		{
			key="Empire 0"
			literal=yes
		}
		government_date="2200.01.01"
		homeworld_name=
		{
			key="Home 0"
			literal=yes
		}
		visited_objects=
		{
			0 
		}
		type="default"
	}
	1=
	{
		name=
		{
			key="Empire 1"
			literal=yes
		}
		government_date="2200.01.01"
		surveyed_deposit_holders=
		{
			
			{
				type=0
				id=0
			}
 
			{
				type=0
				id=1
			}
 
		}
		homeworld_name=
		{
			key="Home 1"
			literal=yes
		}
		visited_objects=
		{
			0 
		}
		type="default"
	}
}
"#;
