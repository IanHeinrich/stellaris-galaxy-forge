//! What a paragon's hire leaves beside them: the variables their traits count by, a deposit on the
//! empire's capital, and a species the save has already.

use sgf_core::entity::views::EntityKind;
use sgf_core::entity::{get_leaders, get_target_species};
use sgf_core::ops::{Op, ScriptVariable};
use sgf_core::session::Session;
use sgf_core::views::leader_roster::{NewParagon, ParagonSpecies};

use crate::common;
use crate::ops_paragon::{ADDED, add};
use common::diff::snapshot_step;
use common::{assert_refusals, entity_text, holds, jariden, open, open_4_5, open_4_6};

const PLAYER: u32 = 0;
/// An empire of the 4.6 sample whose capital is aboard a ship.
const OTHER: u32 = 1;
/// One whose capital is on a planet.
const SETTLED: u32 = 251_658_242;
const HALL: &str = "d_trophy_hall";

fn variable(name: &str, value: f64) -> ScriptVariable {
    ScriptVariable {
        name: name.to_owned(),
        value,
    }
}

/// Jariden as someone whose hire sets a flag and two variables on the empire.
fn counting() -> NewParagon {
    NewParagon {
        country_flags: vec!["hired_nomadic_revenant".to_owned()],
        variables: vec![variable("revenant_oath", 1.0), variable("sgf_a", 0.0)],
        ..jariden()
    }
}

/// Jariden as someone whose hire builds a hall in the capital.
fn building() -> NewParagon {
    NewParagon {
        capital_deposits: vec![HALL.to_owned()],
        ..jariden()
    }
}

/// The 4.6 sample with the player's country as `edit` leaves its text.
fn with_player(edit: impl FnOnce(&mut String)) -> Session {
    common::open_edited_sample(common::SAMPLE_4_6, |gamestate, _| {
        let head = "\ncountry=\n{\n";
        let start = gamestate.find(head).expect("the countries") + head.len();
        let end = start + gamestate[start..].find("\n\t}\n").expect("their end");
        let mut country = gamestate[start..end].to_owned();
        edit(&mut country);
        gamestate.replace_range(start..end, &country);
    })
}

fn country(session: &Session, id: u32) -> String {
    entity_text(session, EntityKind::Country, id)
}

/// The lines of the `variables` block of country `id`.
fn variables(session: &Session, id: u32) -> Vec<String> {
    let text = country(session, id);
    let head = "\n\t\tvariables=\n\t\t{\n";
    assert_eq!(text.matches(head).count(), 1);
    let block = text.split(head).nth(1).expect("the variables");
    let lines = block.split("\n\t\t}").next().expect("their end").lines();
    lines.map(|line| line.trim().to_owned()).collect()
}

#[test]
fn the_variables_go_among_the_empires_own_by_name() {
    for (mut session, name) in [
        (open(), "added_variables_4_4"),
        (open_4_6(), "added_variables_4_6"),
    ] {
        let held = variables(&session, PLAYER);
        snapshot_step(&mut session, name, add(PLAYER, counting()));
        let now = variables(&session, PLAYER);
        assert_eq!(now.len(), held.len() + 2);
        assert!(now.is_sorted());
        assert!(now.contains(&"revenant_oath=1".to_owned()));
        assert!(now.contains(&"sgf_a=0".to_owned()));
    }
}

#[test]
fn an_empire_without_variables_gets_a_block_of_them() {
    let mut session = with_player(|text| {
        let at = text.find("\n\t\tvariables=\n").expect("the variables") + 1;
        let close = "\n\t\t}\n";
        let end = at + text[at..].find(close).expect("their end") + close.len();
        text.replace_range(at..end, "");
    });
    snapshot_step(
        &mut session,
        "added_first_variables",
        add(PLAYER, counting()),
    );
    assert_eq!(variables(&session, PLAYER), ["revenant_oath=1", "sgf_a=0"]);
}

/// Someone who served before left their count behind.
#[test]
fn a_variable_the_empire_has_keeps_its_value() {
    let mut session = with_player(|text| {
        let line = "\t\t\tconquest_subjects=0\n";
        assert!(text.contains(line));
        *text = text.replacen(line, &format!("{line}\t\t\trevenant_oath=3\n"), 1);
    });
    snapshot_step(&mut session, "added_held_variable", add(PLAYER, counting()));
    let now = variables(&session, PLAYER);
    let counts = now.iter().filter(|line| line.starts_with("revenant_oath="));
    assert_eq!(counts.collect::<Vec<_>>(), ["revenant_oath=3"]);
    assert!(now.contains(&"sgf_a=0".to_owned()));
}

#[test]
fn a_deposit_goes_on_the_capital_in_the_same_step() {
    for (mut session, name) in [
        (open(), "added_deposit_4_4"),
        (open_4_6(), "added_deposit_4_6"),
    ] {
        let result = snapshot_step(&mut session, name, add(PLAYER, building()));
        let Op::Batch { ops, .. } = &result.inverse else {
            panic!("{name}: {:?}", result.inverse);
        };
        assert!(matches!(
            ops[..],
            [Op::RemoveDeposit { .. }, Op::RestoreEntities { .. }]
        ));
        assert_eq!(session.history().undo.len(), 1);
    }
}

#[test]
fn a_capital_that_has_the_deposit_gets_no_second() {
    let mut once = open_4_6();
    once.apply(add(PLAYER, building())).expect("added");
    let mut session = common::reopened(&mut once);
    let held = halls(&session);
    session
        .apply(Op::RemoveLeader { leader: ADDED })
        .expect("dismissed");
    let mut session = common::reopened(&mut session);
    common::diff::round_trip_step(&mut session, "again", add(PLAYER, building()));
    assert_eq!(halls(&session), held);
}

#[test]
fn an_empire_without_a_capital_gets_them_without_the_deposit() {
    let mut session = with_player(|text| {
        let at = text.find("\n\t\tcapital=").expect("the capital") + 1;
        let end = at + text[at..].find('\n').expect("its end") + 1;
        text.replace_range(at..end, "");
    });
    let result = common::diff::round_trip_step(&mut session, "homeless", add(PLAYER, building()));
    assert!(matches!(result.inverse, Op::RestoreEntities { .. }));
    assert!(!common::text(&session).contains(HALL));
    let leaders = get_leaders(session.doc(), session.graph(), PLAYER).expect("the player");
    assert!(leaders.iter().any(|leader| leader.id == ADDED));
}

/// The scripts name a species by the target a fallen empire's saves.
#[test]
fn a_paragon_of_a_species_the_save_has_adds_no_row() {
    let target = "fallen_4_species";
    assert_eq!(get_target_species(open().doc(), target), None);
    assert_eq!(get_target_species(open_4_6().doc(), "renowned"), None);
    for (mut session, name) in [
        (open_4_5(), "added_held_species_4_5"),
        (open_4_6(), "added_held_species_4_6"),
    ] {
        let species = get_target_species(session.doc(), target).expect("the species");
        let paragon = NewParagon {
            species: ParagonSpecies::Held {
                species: species.id,
            },
            portrait: species.portrait,
            ..jariden()
        };
        snapshot_step(&mut session, name, add(PLAYER, paragon));
        let leaders = get_leaders(session.doc(), session.graph(), PLAYER).expect("the player");
        let of_it = leaders.iter().filter(|l| l.species == Some(species.id));
        assert_eq!(of_it.count(), 1);
    }
}

/// The 4.6 sample with a leader in the player's empire of a trait, whose hire sets a flag and a
/// count.
fn served([trait_key, flag, count]: [&str; 3]) -> Session {
    let mut session = open_4_6();
    let paragon = NewParagon {
        traits: vec![trait_key.to_owned()],
        country_flags: vec![flag.to_owned()],
        variables: vec![variable(count, 3.0), variable("sgf_a", 7.0)],
        ..jariden()
    };
    session.apply(add(PLAYER, paragon)).expect("the paragon");
    common::reopened(&mut session)
}

const REVENANT: [&str; 3] = [
    "leader_trait_nomadic_revenant",
    "hired_nomadic_revenant",
    "revenant_oath",
];
const CAREGIVER: [&str; 3] = [
    "leader_trait_nomadic_caregiver",
    "hired_nomadic_caregiver",
    "caregiver_contracts_completed",
];
const CHAMPION: [&str; 3] = [
    "leader_trait_nomadic_champion",
    "hired_nomadic_champion",
    "champion_trophies_collected",
];

fn moved(country: u32) -> Op {
    Op::SetLeaderEmpire {
        leader: ADDED,
        country,
    }
}

/// How many halls the save has.
fn halls(session: &Session) -> usize {
    common::text(session).matches(HALL).count()
}

/// How far they have come is a count the empire keeps, beside the hire's flag.
#[test]
fn a_leader_whose_trait_counts_takes_the_count_along() {
    for progress in [REVENANT, CAREGIVER, CHAMPION] {
        let [_, flag, count] = progress;
        let mut session = served(progress);
        let kept = country(&session, PLAYER).matches(count).count();
        snapshot_step(&mut session, &format!("moved_{flag}"), moved(OTHER));
        assert!(variables(&session, OTHER).contains(&format!("{count}=3")));
        assert!(country(&session, OTHER).contains(&format!("\t\t\t{flag}=")));
        assert!(!country(&session, OTHER).contains("sgf_a"));
        assert_eq!(country(&session, PLAYER).matches(count).count(), kept);
    }

    let [_, flag, count] = REVENANT;
    let mut session = served(["leader_trait_sgf", flag, count]);
    session.apply(moved(OTHER)).expect("moved");
    assert!(!country(&session, OTHER).contains("revenant"));
}

/// One who served there before left a count, a flag and a hall behind. The leader brings 3.
#[test]
fn an_empire_that_counts_already_has_the_larger_count() {
    for progress in [REVENANT, CAREGIVER, CHAMPION] {
        let [_, flag, count] = progress;
        for (held_count, after) in [(5.0, "5"), (0.0, "3"), (3.0, "3")] {
            let mut session = served(progress);
            let theirs = NewParagon {
                country_flags: vec![flag.to_owned()],
                variables: vec![variable(count, held_count)],
                capital_deposits: vec![HALL.to_owned()],
                custom_description: Some("sgf_someone_else".to_owned()),
                event_target: None,
                flags: Vec::new(),
                ..jariden()
            };
            session.apply(add(SETTLED, theirs)).expect("another");
            let mut session = common::reopened(&mut session);
            let held = halls(&session);
            let result = common::diff::round_trip_step(&mut session, count, moved(SETTLED));
            assert!(matches!(result.inverse, Op::RestoreEntities { .. }));
            let now = variables(&session, SETTLED);
            let counts = now.iter().filter(|line| line.starts_with(count));
            assert_eq!(counts.collect::<Vec<_>>(), [&format!("{count}={after}")]);
            assert_eq!(country(&session, SETTLED).matches(flag).count(), 1);
            assert_eq!(halls(&session), held);
        }
    }
}

/// Th'aal's trophies do nothing without the hall.
#[test]
fn the_hall_a_count_works_through_is_added_where_they_go() {
    let mut session = served(CHAMPION);
    let capital = session
        .save("capital_planet")
        .and_then(|save| save.capital_planet(PLAYER));
    let hall = Op::AddDeposit {
        body: capital.expect("a save").expect("a planet"),
        kind: HALL.to_owned(),
    };
    session.apply(hall).expect("the player's hall");
    let mut session = common::reopened(&mut session);
    let held = halls(&session);
    let result = snapshot_step(&mut session, "moved_with_hall", moved(SETTLED));
    let Op::Batch { ops, .. } = &result.inverse else {
        panic!("{:?}", result.inverse);
    };
    assert!(matches!(
        ops[..],
        [Op::RemoveDeposit { .. }, Op::RestoreEntities { .. }]
    ));
    assert_eq!(halls(&session), held + 1);
    assert_eq!(session.history().undo.len(), 1);

    let mut session = served(REVENANT);
    session.apply(moved(SETTLED)).expect("moved");
    assert_eq!(halls(&session), 0);
}

#[test]
fn a_leader_moves_without_the_hall_to_an_empire_aboard_a_ship() {
    let mut session = served(CHAMPION);
    let result = common::diff::round_trip_step(&mut session, "aboard", moved(OTHER));
    assert!(matches!(result.inverse, Op::RestoreEntities { .. }));
    assert_eq!(halls(&session), 0);
}

#[test]
fn what_the_save_cannot_hold_is_refused() {
    let mut session = open_4_6();
    let with = |change: fn(&mut NewParagon)| {
        let mut paragon = counting();
        change(&mut paragon);
        add(PLAYER, paragon)
    };
    assert_refusals(
        &mut session,
        [
            (
                with(|p| p.variables[0].name.clear()),
                "empty text for: a variable",
            ),
            (
                with(|p| p.variables[0].name = "a}b".to_owned()),
                "\"a}b\" cannot be written as a variable",
            ),
            (
                with(|p| p.variables[0].value = f64::NAN),
                "value is not a finite number",
            ),
            (
                with(|p| p.variables[1].name = "revenant_oath".to_owned()),
                "\"revenant_oath\" is listed twice as a variable",
            ),
            (
                with(|p| p.capital_deposits.push(String::new())),
                "empty text for: a deposit type",
            ),
            (
                with(|p| p.species = ParagonSpecies::Held { species: 999_999 }),
                "species 999999 does not exist",
            ),
        ],
    );
    assert!(holds(&session, session.doc().original()));
}
