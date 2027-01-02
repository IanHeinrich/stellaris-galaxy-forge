//! Moving a planet with megastructures to another system: the rows that go along, those that keep
//! the planet where it is, and the issue for one that a planet left behind.

use sgf_core::entity::views::EntityKind;
use sgf_core::format::save::ring_world::RingWorldTypes;
use sgf_core::session::Session;
use sgf_core::validate::{IssueCode, Severity};

use crate::common;
use crate::ops_move_planet::{body, move_planet};
use common::diff::{consistent_step, round_trip, snapshot_step};
use common::edit::{insert_after, megastructure_row, open_4_5_edited, planet_text, system_text};
use common::{assert_refusals, coded, current, entity_text, open_4_5, open_edited_sample};
use sgf_core::views::{PlanetMoveWarning, PlanetMoveWarningKind};

/// The point and system of megastructure row `id`.
fn stands(session: &Session, id: u32) -> (f64, f64, u32) {
    let row = entity_text(session, EntityKind::Megastructure, id);
    let value = |key: &str| {
        let at = row.find(&format!("\t{key}=")).expect("the key") + key.len() + 2;
        row[at..].split('\n').next().expect("a value").to_owned()
    };
    (
        value("x").parse().expect("x"),
        value("y").parse().expect("y"),
        value("origin").parse().expect("origin"),
    )
}

/// The ids system `id` lists in `megastructures`.
fn listed(session: &Session, id: u32) -> Vec<u32> {
    let text = system_text(session, id);
    let Some((_, list)) = text.split_once("\n\t\tmegastructures=\n\t\t{\n") else {
        return Vec::new();
    };
    let (ids, _) = list.split_once('}').expect("its end");
    ids.split_whitespace()
        .map(|id| id.parse().expect("an id"))
        .collect()
}

/// A row of type `kind` with id `id` at planet 99 of system 140, whose moons are 100 and 101,
/// listed by the system.
fn at_99(text: &mut String, id: u32, kind: &str, tie: &str) {
    megastructure_row(text, id, kind, 140, &format!("\t\tplanet=99\n{tie}"));
}

fn list_in(text: &mut String, system: u32, ids: &str) {
    insert_after(
        text,
        &["\ngalactic_object=\n", &format!("\n\t{system}=\n\t{{\n")],
        &format!("\t\tmegastructures=\n\t\t{{\n\t\t\t{ids} \n\t\t}}\n"),
    );
}

/// Sargas II (936) of system 38 has the ruined orbital ring 4, which stands at its point.
#[test]
fn a_ruined_orbital_ring_goes_with_its_planet_and_back() {
    let mut session = open_4_5();
    let result = snapshot_step(&mut session, "ruined_orbital_ring", move_planet(936, 216));
    let description = result.entry.description.to_string();
    assert!(description.contains("1 megastructure"), "{description}");
    let at = body(&session, 216, 936).at.expect("a point");
    assert_eq!(stands(&session, 4), (at.0, at.1, 216));
    assert!(listed(&session, 38).is_empty());
    assert_eq!(listed(&session, 216), [4]);
    assert!(planet_text(&session, 936).contains("ruined_orbital_ring_planet="));

    consistent_step(&mut session, "back", move_planet(936, 38));
    assert_eq!(stands(&session, 4).2, 38);
    assert_eq!(
        (listed(&session, 38), listed(&session, 216)),
        (vec![4], vec![])
    );
}

/// Row 16 stands at (10, 20), beside planet 99, and row 17 on its moon 100, so both keep their
/// place beside their body.
#[test]
fn rows_beside_a_planet_and_on_its_moon_keep_their_distance() {
    let save = || {
        open_4_5_edited(|text| {
            at_99(text, 16, "think_tank_2", "\t\towner=0\n");
            megastructure_row(text, 17, "think_tank_1", 140, "\t\tplanet=100\n");
            list_in(text, 140, "16 17");
        })
    };
    let mut session = save();
    let before = [99, 100].map(|id| body(&session, 140, id).at.expect("a point"));
    session.apply(move_planet(99, 216)).expect("the move");
    let after = [99, 100].map(|id| body(&session, 216, id).at.expect("a point"));
    for (row, i) in [(16, 0), (17, 1)] {
        let (x, y, origin) = stands(&session, row);
        assert_eq!(origin, 216);
        assert!(
            (x - 10.0 - (after[i].0 - before[i].0)).abs() < 0.001,
            "{row}: {x}"
        );
        assert!(
            (y - 20.0 - (after[i].1 - before[i].1)).abs() < 0.001,
            "{row}: {y}"
        );
    }
    assert_eq!(
        (listed(&session, 140), listed(&session, 216)),
        (vec![], vec![16, 17])
    );
    round_trip(save(), move_planet(99, 216));
}

fn types() -> RingWorldTypes {
    RingWorldTypes::new(["wide_type", "planet_type"].map(|kind| (kind.to_owned(), false)))
        .with_system_wide(["wide_type".to_owned()])
}

/// Planet 99 with row 16 of type `kind` and the planet flag an Arc Furnace leaves when `furnace`.
fn with_row(kind: &str, furnace: bool) -> Session {
    open_4_5_edited(|text| {
        at_99(text, 16, kind, "");
        list_in(text, 140, "16");
        if furnace {
            insert_after(
                text,
                &["\nplanets=\n", "\n\t\t99=\n\t\t{\n"],
                "\t\t\tflags=\n\t\t\t{\n\t\t\t\thas_arc_furnace=62808000\n\t\t\t}\n",
            );
        }
    })
}

/// The install says which types work on their whole system. The planet's flag says it only for a
/// type no install defines.
#[test]
fn a_row_that_works_on_its_system_keeps_the_planet() {
    let refused = |kind: &str| {
        format!(
            "Can't move planet #99 to another system, because {kind} #16 there works on its whole system."
        )
    };
    let mut wide = with_row("wide_type", false);
    assert_eq!(wide.check_op(&move_planet(99, 216)), None, "no install");
    wide.set_ring_world_types(types());
    assert_refusals(
        &mut wide,
        [(move_planet(99, 216), refused("Wide type").as_str())],
    );

    let mut unknown = with_row("unknown_type", true);
    unknown.set_ring_world_types(types());
    assert_refusals(
        &mut unknown,
        [(move_planet(99, 216), refused("Unknown type").as_str())],
    );

    let mut known = with_row("planet_type", true);
    known.set_ring_world_types(types());
    assert_eq!(known.check_op(&move_planet(99, 216)), None);
}

/// Row 16 at planet 99 as a gateway standing for bypass 3, then as the first stage of a ring world.
#[test]
fn a_bypass_or_a_ring_section_keeps_the_planet() {
    let mut session = open_4_5_edited(|text| at_99(text, 16, "gateway_ruined", "\t\tbypass=3\n"));
    assert_refusals(
        &mut session,
        [(
            move_planet(99, 216),
            "Can't move planet #99 to another system, because Gateway ruined #16 there links its system to others.",
        )],
    );
    let mut session = with_row("ring_world_1", false);
    assert_refusals(
        &mut session,
        [(
            move_planet(99, 216),
            "Can't move planet #99 to another system, because Ring world 1 #16 there is part of a ring world.",
        )],
    );
}

/// The game leaves a megastructure where its planet left it. Moving the planet again takes it
/// along from there.
#[test]
fn a_megastructure_left_behind_is_an_issue_the_next_move_settles() {
    let save = || {
        open_edited_sample(common::SAMPLE_4_5, |text, _| {
            megastructure_row(text, 16, "think_tank_2", 1, "\t\tplanet=99\n");
            list_in(text, 1, "16");
        })
    };
    let mut session = save();
    let issues = session.validate();
    let [issue] = coded(&issues, IssueCode::MegastructureAwayFromPlanet)[..] else {
        panic!("{issues:?}");
    };
    assert_eq!(issue.severity, Severity::Warning);
    assert_eq!(issue.systems, [1, 140]);
    assert_eq!(
        issue.message.to_string(),
        "Think tank 2 #16 stands in Xu Nur #1, but planet #99, which it is built at, is in Tharbarite system #140."
    );

    let original = current(&session);
    consistent_step(&mut session, "the move", move_planet(99, 216));
    let at = body(&session, 216, 99).at.expect("a point");
    assert_eq!(stands(&session, 16), (at.0, at.1, 216));
    assert_eq!(
        (listed(&session, 1), listed(&session, 216)),
        (vec![], vec![16])
    );
    assert!(coded(&session.validate(), IssueCode::MegastructureAwayFromPlanet).is_empty());
    session.undo().expect("undo").expect("an op");
    assert_eq!(current(&session), original);
}

#[test]
fn an_unedited_sample_has_none_left_behind() {
    for sample in [common::SAMPLE, common::SAMPLE_4_5, common::SAMPLE_4_6] {
        let session = open_edited_sample(sample, |_, _| ());
        assert!(coded(&session.validate(), IssueCode::MegastructureAwayFromPlanet).is_empty());
    }
}

/// Planet 2136 of system 188 has Grand Archive 64 of empire 6. The game gives every row to the
/// owner of its system, or to nobody.
#[test]
fn a_megastructure_warns_of_another_countrys_system_and_of_nobodys() {
    let session = Session::open(common::SAMPLE_4_6_LATE).expect("open the late sample");
    let owner = |system: u32| session.graph().systems[&system].owner;
    let save = session.save("errors.doing.move_planets").expect("a save");
    let targets = save.planet_move_targets(&[2136]).systems;
    let (mut others, mut unowned, mut own) = (0, 0, 0);
    for target in &targets {
        let new_owner = owner(target.system);
        match new_owner {
            Some(6) => own += 1,
            Some(_) => others += 1,
            None => unowned += 1,
        }
        let expected: Vec<_> = (new_owner != Some(6))
            .then_some(PlanetMoveWarning {
                planet: 2136,
                kind: PlanetMoveWarningKind::Megastructure,
                owner: 6,
                new_owner,
            })
            .into_iter()
            .collect();
        let warnings: Vec<_> = target
            .warnings
            .iter()
            .filter(|warning| warning.kind == PlanetMoveWarningKind::Megastructure)
            .cloned()
            .collect();
        assert_eq!(warnings, expected, "{}", target.system);
    }
    assert!(
        others > 0 && unowned > 0 && own > 0,
        "{others} {unowned} {own}"
    );
    let first = targets.first().expect("a system");
    assert_eq!(
        save.planet_move_check(&[2136], first.system, None).warnings,
        first.warnings
    );
}

/// Two rows of country 0 at planet 99 make one warning, and one of nobody's none.
#[test]
fn a_planets_megastructures_warn_once() {
    let mut warnings = Vec::new();
    for owner in ["\t\towner=0\n", ""] {
        let session = open_4_5_edited(|text| {
            at_99(text, 16, "think_tank_2", owner);
            at_99(text, 17, "think_tank_1", owner);
            list_in(text, 140, "16 17");
        });
        let save = session.save("errors.doing.move_planets").expect("a save");
        warnings.push(save.planet_move_check(&[99], 216, None).warnings);
    }
    let lost = PlanetMoveWarning {
        planet: 99,
        kind: PlanetMoveWarningKind::Megastructure,
        owner: 0,
        new_owner: None,
    };
    assert_eq!(warnings, [vec![lost], vec![]]);
}
