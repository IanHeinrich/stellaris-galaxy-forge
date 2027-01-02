//! Adding a habitat round a body of the 4.5 sample and deleting it again: the diff, the
//! flags the host and the system take and give back, and what is refused.

use sgf_core::entity::views::EntityKind;
use sgf_core::ops::{HabitatOrbital, NewHabitat, NewMegastructure, NewPlanet, Op};
use sgf_core::projections::name::{NameTemplate, NameVariable};
use sgf_core::views::OrbitPlacement;

use crate::common;
use crate::ops_add_megastructure::{add as add_megastructure, flagging};
use common::diff::snapshot_step;
use common::edit::{ALARI, open_4_5_edited, planet_text, system_text};
use common::examples::{ADDED_MEGASTRUCTURE, sol_habitat, sol_nexus};
use common::{
    SAMPLE_4_5, assert_refusals, current, entity_text, open_4_5, open_edited_sample, orbit_of, text,
};

/// Ithomes Gate, whose three habitats the event that made them left with no `habitat<id>`
/// flag on their hosts and no `has_habitat` on the system. Habitat 6268 orbits gas giant
/// 6267; gas giant 6269 orbits the black hole.
const ITHOMES_GATE: u32 = 596;

/// The habitat [`sol_habitat`] adds, standing `radius` out.
fn habitat_at(radius: f64) -> NewHabitat {
    let Op::AddHabitat { habitat, .. } = sol_habitat() else {
        unreachable!("sol_habitat adds a habitat");
    };
    NewHabitat {
        planet: NewPlanet {
            at: OrbitPlacement {
                radius,
                angle: 315.0,
            },
            ..habitat.planet
        },
        ..habitat
    }
}
fn add(body: u32, habitat: NewHabitat) -> Op {
    Op::AddHabitat { body, habitat }
}

/// [`sol_habitat`] as the restored Habitat Central Complex leaves it round `body`: with the
/// major orbital owned by country 0, which owns Alari.
fn restored(body: u32) -> Op {
    let Op::AddHabitat { habitat, .. } = sol_habitat() else {
        unreachable!("sol_habitat adds a habitat");
    };
    add(
        body,
        NewHabitat {
            orbital: Some(HabitatOrbital {
                kind: "habitat_major_orbital".to_owned(),
                owner: Some(0),
                culture: None,
                name: Some("TARGET_ORBITAL_NAME".to_owned()),
                system_name: Some("prevprev.GetName".to_owned()),
            }),
            ..habitat
        },
    )
}

fn added_id(result: &sgf_core::session::OpResult) -> u32 {
    result.created.planets[0]
}

#[test]
fn what_an_add_refuses() {
    let mut session = open_4_5();
    let first = session
        .apply(sol_habitat())
        .expect("a habitat round planet 4");
    let id = added_id(&first);
    let mut no_size = habitat_at(9.899);
    no_size.planet.size = 0;
    let mut twice = habitat_at(9.899);
    twice.planet.flags = ["habitat", "habitat"].map(str::to_owned).to_vec();
    let mut nan = habitat_at(9.899);
    nan.planet.at.angle = f64::NAN;
    let mut model = habitat_at(9.899);
    model.planet.model = Some("two words".to_owned());
    assert_refusals(
        &mut session,
        [
            (
                add(3, habitat_at(9.899)),
                "Can't add a habitat there, because planet #3 orbits Alari planet #2, and Galaxy Forge can't put a planet round anything that orbits a planet.",
            ),
            (
                add(6268, habitat_at(9.899)),
                "Can't add a habitat there, because paradisiacal habitat science #6268 orbits Ithomes Gate I #6267, and Galaxy Forge can't put a planet round anything that orbits a planet.",
            ),
            (
                add(id, habitat_at(9.899)),
                &format!(
                    "Can't add a habitat there, because Alari system #{id} orbits planet #4, and Galaxy Forge can't put a planet round anything that orbits a planet."
                ),
            ),
            (add(5, no_size), "A planet's size can't be zero."),
            (add(5, twice), "Can't use \"habitat\" twice as a flag."),
            (add(5, nan), "Use a finite number."),
            (
                add(5, model),
                "Can't use \"two words\" as a model. Take out any spaces, quotation marks, curly brackets, backslashes, = and # signs, and anything that isn't an English letter, a digit or a plain symbol.",
            ),
            (
                add(999_999, habitat_at(9.899)),
                "Planet #999999 doesn't exist.",
            ),
        ],
    );
}

/// A second habitat round planet 4 goes to the far side of the first, which stands at 315°,
/// and the host keeps a `habitat<id>` flag for each. Deleting the first leaves the second's
/// flag and the system's `has_habitat`; deleting the second, the last, leaves the save as it
/// was opened.
#[test]
fn a_second_habitat_goes_opposite_the_first() {
    let mut session = open_4_5();
    let first = added_id(&session.apply(sol_habitat()).expect("the first"));
    let result = snapshot_step(&mut session, "habitat_second_round_a_planet", sol_habitat());
    let second = added_id(&result);
    let host = planet_text(&session, 4);
    for id in [first, second] {
        assert!(host.contains(&format!("habitat{id}=")), "{id}: {host}");
    }

    for (id, degrees) in [(first, -45.0), (second, 135.0)] {
        let angle = orbit_of(&session, ALARI, id, Some(4)).angle;
        assert!((angle - degrees).abs() < 1e-3, "{id}: {angle}");
    }
    let delete = |body| Op::DeleteBody { body };
    session.apply(delete(first)).expect("the first deleted");
    let host = planet_text(&session, 4);
    assert!(!host.contains(&format!("habitat{first}=")), "{host}");
    assert!(host.contains(&format!("habitat{second}=")), "{host}");
    assert!(system_text(&session, ALARI).contains("has_habitat="));
    session.apply(delete(second)).expect("the second deleted");
    assert_eq!(current(&session), session.doc().original());
}

/// A habitat orbits its planet without the moon bit, as a planet orbits a star.
#[test]
fn a_planet_with_a_habitat_is_moved_as_a_planet() {
    let mut session = open_4_5();
    let habitat = added_id(&session.apply(sol_habitat()).expect("a habitat"));
    let moved = session
        .apply(Op::MoveBody {
            system: ALARI,
            body: 4,
            radius: 200.0,
            angle: 0.0,
        })
        .expect("moved");
    let moved = moved.entry.description.to_string();
    assert!(moved.starts_with("Moved planet #4 from"), "{moved}");
    let with = format!(", with Alari system #{habitat}");
    assert!(moved.contains(&with), "{moved}");
}

/// Three habitats stand at 315°, 135° and the middle of a gap, and undoing the deletion of
/// the first puts the bytes back.
#[test]
fn a_deleted_habitat_comes_back_where_it_stood() {
    let mut session = open_4_5();
    let ids: Vec<u32> = (0..3)
        .map(|_| added_id(&session.apply(sol_habitat()).expect("a habitat")))
        .collect();
    let after_three = current(&session);
    session
        .apply(Op::DeleteBody { body: ids[0] })
        .expect("the first");
    session.undo().expect("undo").expect("the deletion to undo");
    assert_eq!(current(&session), after_three);
}

/// A habitat added round a planet whose restored habitat has its orbital comes without one,
/// and the orbital stays while either habitat stands: it goes with the last of them.
#[test]
fn a_restored_habitats_orbital_goes_with_the_last_habitat() {
    let mut session = open_4_5();
    let first = added_id(&session.apply(restored(4)).expect("the restored habitat"));
    let after_first = current(&session);
    let added = session.apply(restored(4)).expect("a second");
    let second = added_id(&added);
    assert!(
        !added.entry.description.to_string().contains("orbital"),
        "{}",
        added.entry.description
    );
    session.undo().expect("undo").expect("the second to undo");
    assert_eq!(current(&session), after_first);
    session.redo().expect("redo").expect("the second to redo");

    session
        .apply(Op::DeleteBody { body: first })
        .expect("the first");
    let host = planet_text(&session, 4);
    assert!(
        host.contains("has_orbital=") && host.contains("megastructure="),
        "{host}"
    );
    session
        .apply(Op::DeleteBody { body: second })
        .expect("the second");
    assert_eq!(current(&session), session.doc().original());
}

/// An orbital added on its own is no habitat's: a restored habitat added round the same planet
/// comes without one, and deleting that habitat, or undoing its add, leaves the orbital.
#[test]
fn an_orbital_added_on_its_own_outlives_the_habitat() {
    let mut session = open_4_5();
    let own = flagging("habitat_major_orbital", 4, &["has_orbital"]);
    session
        .apply(add_megastructure(ALARI, own))
        .expect("the orbital");
    let alone = current(&session);
    let habitat = added_id(&session.apply(restored(4)).expect("the habitat"));
    let both = current(&session);

    session
        .apply(Op::DeleteBody { body: habitat })
        .expect("the delete");
    assert!(current(&session) == alone);
    session.undo().expect("undo").expect("the delete to undo");
    assert!(current(&session) == both);
    session.undo().expect("undo").expect("the habitat to undo");
    assert!(current(&session) == alone);

    // The habitat's own orbital, added once the first is undone, still goes with it.
    session.undo().expect("undo").expect("the orbital to undo");
    let habitat = added_id(&session.apply(restored(4)).expect("the habitat"));
    session
        .apply(Op::DeleteBody { body: habitat })
        .expect("the delete");
    assert!(current(&session) == session.doc().original());
}

/// Deleting an added habitat takes its host's flag and the system's `has_habitat` with it,
/// so the save is as it was opened.
#[test]
fn deleting_an_added_habitat_leaves_the_save_as_it_was() {
    let mut session = open_4_5();
    let added = session.apply(sol_habitat()).expect("the add");
    let body = added_id(&added);
    session.apply(Op::DeleteBody { body }).expect("the delete");
    assert_eq!(current(&session), session.doc().original());
}

/// Round a planet with neither moons nor flags, both blocks are written; the system's flags
/// gain `has_habitat`. Undo puts the bytes back.
#[test]
fn a_habitat_round_a_planet() {
    let mut session = open_4_5();
    let result = snapshot_step(&mut session, "habitat_round_a_planet", sol_habitat());
    let id = added_id(&result);
    assert_eq!(result.details_stale, [ALARI]);
    let host = planet_text(&session, 4);
    assert!(host.contains(&format!("habitat{id}=")), "{host}");
    assert!(system_text(&session, ALARI).contains("has_habitat="));
    session.undo().expect("undo").expect("an op to undo");
    assert_eq!(current(&session), session.doc().original());
}

/// Round a star the habitat stands twice as far out, and the star's flags gain the host
/// flag after its own.
#[test]
fn a_habitat_round_a_star() {
    let mut session = open_4_5();
    snapshot_step(
        &mut session,
        "habitat_round_a_star",
        add(0, habitat_at(19.798)),
    );
}

/// Ithomes Gate keeps `has_habitat` while the added habitat stands, though its file-held
/// habitat goes; deleting the added one, the last, takes the flag and the host's flag.
#[test]
fn the_last_habitat_deleted_takes_the_systems_flag() {
    let mut session = open_4_5();
    let added = session
        .apply(add(6269, habitat_at(9.899)))
        .expect("a habitat round gas giant 6269");
    let id = added_id(&added);
    for held in [6268, 6270, 6272] {
        session
            .apply(Op::DeleteBody { body: held })
            .expect("a habitat the file held");
        assert!(system_text(&session, ITHOMES_GATE).contains("has_habitat="));
    }
    session
        .apply(Op::DeleteBody { body: id })
        .expect("the added habitat");
    let system = system_text(&session, ITHOMES_GATE);
    assert!(!system.contains("has_habitat"), "{system}");
    let host = planet_text(&session, 6269);
    assert!(!host.contains("habitat"), "{host}");
}

/// The game dates a flag in hours on a 360-day year of twelve 30-day months, from
/// 2200.01.01 at 62808000. The 4.5 sample was saved on 2201.03.25, which is 62818656, and
/// 2202.09.19 is 62831472.
#[test]
fn the_flags_are_dated_in_the_games_360_day_years() {
    for (date, hours) in [("2201.03.25", "62818656"), ("2202.09.19", "62831472")] {
        let mut session = open_edited_sample(SAMPLE_4_5, |_, meta| {
            *meta = meta.replace("date=\"2201.03.25\"", &format!("date=\"{date}\""));
        });
        session.apply(sol_habitat()).expect("the habitat");
        let host = planet_text(&session, 4);
        assert!(host.contains(&format!("={hours}")), "{date}: {host}");
    }
}

/// Alari with its `flags` block taken out: the system's new block of `has_habitat` goes
/// where the game writes one, after `arm`'s neighbours and before `initializer`.
#[test]
fn a_system_with_no_flags_gets_its_block() {
    let mut session = open_4_5_edited(|gamestate| {
        let objects = gamestate
            .find("\ngalactic_object=\n")
            .expect("galactic_object");
        let system = objects + gamestate[objects..].find("\n\t169=\n").expect("Alari");
        let start = system
            + gamestate[system..]
                .find("\n\t\tflags=\n")
                .expect("its flags");
        let end = start + gamestate[start..].find("\n\t\t}\n").expect("their end") + 4;
        gamestate.replace_range(start..end, "");
    });
    assert!(!system_text(&session, ALARI).contains("flags="));
    snapshot_step(&mut session, "habitat_system_flags_created", sol_habitat());
    let system = system_text(&session, ALARI);
    let flags = system.find("\t\tflags=").expect("a flags block");
    assert!(
        flags < system.find("initializer=").expect("initializer"),
        "{system}"
    );
}

/// A restored complex's habitat round planet 4 also writes its major orbital: a row at
/// planet 4's coordinates named from Alari, in country 0's culture, listed by Alari and
/// country 0, with planet 4 naming it and flagged `has_orbital`. Undo puts the bytes back.
#[test]
fn a_restored_habitat_has_its_orbital() {
    let mut session = open_4_5();
    let result = snapshot_step(&mut session, "habitat_restored_with_orbital", restored(4));
    let id = added_id(&result);
    assert!(
        result
            .entry
            .description
            .to_string()
            .contains(", with orbital #"),
        "{}",
        result.entry.description
    );
    let host = planet_text(&session, 4);
    for key in [format!("habitat{id}="), "has_orbital=".to_owned()] {
        assert!(host.contains(&key), "{key}: {host}");
    }
    let [orbital] = result.created.megastructures[..] else {
        panic!("one orbital: {:?}", result.created);
    };
    assert_eq!(result.created.planets, [id]);
    assert!(
        host.contains(&format!(
            "megastructure={orbital}
"
        )),
        "{host}"
    );
    session.undo().expect("undo").expect("an op to undo");
    assert_eq!(current(&session), session.doc().original());
}

/// [`restored`] round planet 4 with nobody owning the orbital, whose row names `culture`.
fn restored_unowned(culture: Option<&str>) -> Op {
    let Op::AddHabitat { body, mut habitat } = restored(4) else {
        unreachable!("an AddHabitat");
    };
    let orbital = habitat.orbital.as_mut().expect("the major orbital");
    orbital.owner = None;
    orbital.culture = culture.map(str::to_owned);
    add(body, habitat)
}

/// An orbital nobody owns is written in the culture the add gives it and with no owner.
#[test]
fn an_unowned_orbital_is_written_in_its_own_culture() {
    for culture in [Some("reptilian_01"), None] {
        let mut session = open_4_5();
        let added = session.apply(restored_unowned(culture)).expect("the add");
        let [orbital] = added.created.megastructures[..] else {
            panic!("one orbital: {:?}", added.created);
        };
        let row = entity_text(&session, EntityKind::Megastructure, orbital);
        let named = culture.map(|c| format!("\t\tgraphical_culture=\"{c}\"\n"));
        assert_eq!(
            row.contains("graphical_culture"),
            culture.is_some(),
            "{row}"
        );
        assert!(row.contains(&named.unwrap_or_default()), "{row}");
        assert!(!row.contains("owner="), "{row}");
        session
            .apply(Op::DeleteBody {
                body: added_id(&added),
            })
            .expect("the removal");
        assert_eq!(current(&session), session.doc().original());
    }
    assert_refusals(
        &mut open_4_5(),
        [(
            restored_unowned(Some("two words")),
            "Can't use \"two words\" as a graphical culture. Take out any spaces, quotation marks, curly brackets, backslashes, = and # signs, and anything that isn't an English letter, a digit or a plain symbol.",
        )],
    );
}

/// Deleting a restored complex's habitat takes its orbital row, the lists naming it and the
/// host's link and flag with it, and undo puts them back.
#[test]
fn deleting_a_restored_habitat_takes_its_orbital() {
    let mut session = open_4_5();
    let added = session.apply(restored(4)).expect("the add");
    let body = added_id(&added);
    session.apply(Op::DeleteBody { body }).expect("the delete");
    assert_eq!(current(&session), session.doc().original());
    session.undo().expect("undo").expect("the delete to undo");
    assert!(planet_text(&session, 4).contains("has_orbital="));
}

/// An orbital shares its body with any other megastructure, so a restored habitat round the
/// Science Nexus's gas giant is added with its orbital, which the 4.5 planet's key names as the
/// newest row. Undo hands the key back to the Nexus and puts the bytes back.
#[test]
fn a_restored_habitat_round_a_megastructure_has_its_orbital() {
    let mut session = open_4_5();
    session
        .apply(sol_nexus())
        .expect("the Science Nexus on planet 6");
    let before = current(&session);
    let added = session.apply(restored(6)).expect("the habitat");
    let [orbital] = added.created.megastructures[..] else {
        panic!("one orbital: {:?}", added.created);
    };
    let host = planet_text(&session, 6);
    assert!(host.contains("has_orbital="), "{host}");
    assert!(host.contains("has_megastructure="), "{host}");
    assert!(
        host.contains(&format!("\tmegastructure={orbital}\n")),
        "{host}"
    );
    session.undo().expect("undo").expect("the add to undo");
    assert_eq!(current(&session), before);
}

/// Removing a restored habitat's orbital on its own takes the host's `has_orbital` with it.
/// The habitat can then be deleted, which leaves the save as it was opened, and undo puts
/// each step back.
#[test]
fn a_restored_habitats_orbital_removed_on_its_own() {
    let mut session = open_4_5();
    session.apply(restored(4)).expect("the add");
    let after_add = current(&session);
    let orbital = Op::RemoveMegastructure {
        megastructure: ADDED_MEGASTRUCTURE,
    };
    session.apply(orbital.clone()).expect("the orbital");
    let host = planet_text(&session, 4);
    assert!(
        !host.contains("has_orbital") && !host.contains("megastructure="),
        "{host}"
    );
    assert!(host.contains("habitat16777273="), "{host}");
    let after_orbital = current(&session);

    session
        .apply(Op::DeleteBody { body: 16777273 })
        .expect("the habitat");
    assert_eq!(current(&session), session.doc().original());
    session.undo().expect("undo").expect("the delete to undo");
    assert_eq!(current(&session), after_orbital);
    session.undo().expect("undo").expect("the removal to undo");
    assert_eq!(current(&session), after_add);

    session.apply(orbital).expect("the orbital again");
    session
        .apply(add_megastructure(
            ALARI,
            NewMegastructure {
                name: Some(NameTemplate {
                    key: "TARGET_ORBITAL_NAME".to_owned(),
                    literal: false,
                    variables: vec![NameVariable {
                        name: "prevprev.GetName".to_owned(),
                        value: NameTemplate {
                            key: "SPEC_Alari_system".to_owned(),
                            literal: false,
                            variables: Vec::new(),
                        },
                    }],
                }),
                owner: Some(0),
                ..flagging("habitat_major_orbital", 4, &["has_orbital"])
            },
        ))
        .expect("an orbital like it");
    assert_eq!(current(&session), after_add);
}

/// Planet 4 with a `has_orbital` the file held and no megastructure: the restored habitat
/// is added without its orbital, and deleting it leaves the file's flag and the save as it
/// was opened.
#[test]
fn a_restored_habitat_round_an_orphan_orbital_flag_has_no_orbital() {
    let mut session = open_edited_sample(SAMPLE_4_5, |gamestate, _| {
        let planets = gamestate
            .find(
                "
planets=
",
            )
            .expect("planets");
        let planet = planets
            + gamestate[planets..]
                .find(
                    "
		4=
",
                )
                .expect("planet 4");
        let at = planet
            + gamestate[planet..]
                .find(
                    "			bombardment_damage=0
",
                )
                .expect("its bombardment damage")
            + "			bombardment_damage=0
"
            .len();
        gamestate.insert_str(
            at,
            "			flags=
			{
				has_orbital=62808000
			}
",
        );
    });
    assert!(planet_text(&session, 4).contains("has_orbital=62808000"));
    let added = session.apply(restored(4)).expect("the habitat");
    assert!(
        !added.entry.description.to_string().contains("orbital"),
        "{}",
        added.entry.description
    );
    assert!(!text(&session).contains("habitat_major_orbital"));
    let id = added_id(&added);
    session
        .apply(Op::DeleteBody { body: id })
        .expect("the habitat");
    assert_eq!(current(&session), session.doc().original());
}
