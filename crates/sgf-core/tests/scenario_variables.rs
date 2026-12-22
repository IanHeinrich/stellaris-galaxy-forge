//! Positions a scenario writes with `@name` variables, read as the game reads them.

use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_core::validate::IssueCode;

use crate::common::fixture::from_scenario_text;

const SCENARIO: &str = "\u{feff}# A map placed by variables.
@core_x = 120
@core_y = -35.5
@twice = 50
@twice = 55

static_galaxy_scenario = {
	name = \"sgf_variables\"
	@inner = 91
	system = { id = \"1\" name = \"Grugmora\" position = { x = @core_x y = 38 } }
	system = { id = \"2\" name = \"Both\" position = { x = @inner y = @core_y } }
	system = { id = \"3\" name = \"Twice\" position = { x = @twice y = 0 } }
	system = { id = \"4\" name = \"Range\" position = { x = { min = @twice max = @core_x } y = 1 } }
	system = { id = \"10\" name = \"Half\" position = { x = { min = @nowhere max = 80 } y = 4 } }
	system = { id = \"5\" name = \"Maths\" position = { x = @[ core_x / 2 + 3 ] y = @[core_y*2] } }
	system = { id = \"8\" name = \"Early\" position = { x = @late y = 2 } }
	@late = 66
	system = { id = \"6\" name = \"Elsewhere\" position = { x = 12 y = @other_file } }
	system = { id = \"9\" name = \"Quoted\" position = { x = \"@core_x\" y = 3 } }
	system = { id = \"7\" name = \"Plain\" position = { x = 7 y = 8 } }
	add_hyperlane = { from = \"1\" to = \"7\" }
	nebula = { name = \"Cloud\" position = { x = @core_x y = 40 } radius = @twice }
	nebula = { name = \"Lost\" position = { x = @other_file y = 300 } radius = 5 }
	nebula = { name = \"Shapeless\" position = { x = 0 y = 300 } radius = @other_file }
}
";

fn at(session: &Session, system: u32) -> (f64, f64) {
    session.graph().systems[&system].position()
}

fn text(session: &Session) -> String {
    let pieces: Vec<&[u8]> = session.doc().pieces().collect();
    String::from_utf8(pieces.concat()).expect("a UTF-8 scenario")
}

/// Each unread position's systems and sentence.
fn unread(session: &Session) -> Vec<(Vec<u32>, String)> {
    session
        .validate()
        .into_iter()
        .filter(|issue| issue.code == IssueCode::PositionUnread)
        .map(|issue| (issue.systems, issue.message.to_string()))
        .collect()
}

#[test]
fn a_position_written_with_variables_shows_where_they_put_it() {
    let session = from_scenario_text(SCENARIO);
    assert_eq!(at(&session, 1), (120.0, 38.0));
    assert_eq!(at(&session, 2), (91.0, -35.5));
    assert_eq!(at(&session, 3), (50.0, 0.0), "the first definition stands");
    assert_eq!(at(&session, 4), (85.0, 1.0));
    assert_eq!(at(&session, 7), (7.0, 8.0));

    let lane = session.graph().lane(1, 7).expect("the lane between them");
    assert_eq!(lane.length, 116.0, "measured from the resolved position");

    let cloud = &session.graph().nebulae[0];
    assert_eq!((cloud.x, cloud.y, cloud.radius), (120.0, 40.0, 50.0));
    assert!(cloud.systems.contains(&1), "{cloud:?}");
}

#[test]
fn a_position_the_file_gives_no_value_for_is_an_issue_naming_the_variable() {
    let session = from_scenario_text(SCENARIO);
    assert_eq!(at(&session, 6), (12.0, 0.0));
    let found = unread(&session);
    assert_eq!(found.len(), 7, "{found:#?}");
    let of = |systems: &[u32]| {
        let (_, message) = found
            .iter()
            .find(|(held, _)| held == systems)
            .expect("an issue for it");
        message
    };
    assert_eq!(at(&session, 8), (0.0, 2.0), "defined below its use");
    assert_eq!(at(&session, 9), (0.0, 3.0), "a name in quotes");
    assert_eq!(at(&session, 5), (0.0, 0.0), "inline maths");
    assert!(of(&[5]).contains("@[ core_x / 2 + 3 ]"), "{found:#?}");
    assert!(of(&[8]).contains("@late"), "{found:#?}");
    assert!(of(&[6]).contains("Elsewhere"), "{found:#?}");
    assert!(of(&[6]).contains("@other_file"), "{found:#?}");
    assert_eq!(at(&session, 10), (40.0, 4.0), "the range starts at 0");
    for nebula in ["Lost", "Shapeless"] {
        let named = |(_, message): &(Vec<u32>, String)| message.contains(nebula);
        assert!(found.iter().any(named), "{nebula}: {found:#?}");
    }
}

#[test]
fn moving_a_system_writes_numbers_over_the_whole_of_what_was_there() {
    let mut session = from_scenario_text(SCENARIO);
    for system in [5, 6] {
        session
            .apply(Op::MoveSystem {
                system,
                x: 10.0,
                y: -20.0,
            })
            .expect("move a system placed by variables");
        assert_eq!(at(&session, system), (10.0, -20.0));
    }
    let moved = SCENARIO
        .replace("x = @[ core_x / 2 + 3 ] y = @[core_y*2]", "x = 10 y = -20")
        .replace("x = 12 y = @other_file", "x = 10 y = -20");
    assert_eq!(text(&session), moved);
    assert!(
        unread(&session).iter().all(|(systems, _)| *systems != [6]),
        "a moved system is placed by numbers"
    );

    session.undo().expect("undo").expect("an edit to undo");
    session.undo().expect("undo").expect("an edit to undo");
    assert_eq!(at(&session, 5), (0.0, 0.0));
    assert_eq!(text(&session), SCENARIO);
}

#[test]
fn two_systems_placed_by_variables_trade_places() {
    let mut session = from_scenario_text(SCENARIO);
    session
        .apply(Op::SwapSystems { system: 1, with: 2 })
        .expect("swap them");
    assert_eq!(at(&session, 1), (91.0, -35.5));
    assert_eq!(at(&session, 2), (120.0, 38.0));
    assert!(text(&session).contains("name = \"Grugmora\" position = { x = @inner y = @core_y }"));
}

#[test]
fn a_swap_past_a_definition_writes_what_the_variable_gave() {
    let source = "static_galaxy_scenario = {
	system = { id = \"1\" name = \"Above\" position = { x = 7 y = @late } }
	@late = 66
	system = { id = \"2\" name = \"Below\" position = { x = { min = @late max = 70 } y = @gone } }
}
";
    let mut session = from_scenario_text(source);
    session
        .apply(Op::SwapSystems { system: 1, with: 2 })
        .expect("swap them");
    assert_eq!(at(&session, 1), (68.0, 0.0));
    assert_eq!(at(&session, 2), (7.0, 0.0));
    let swapped = text(&session);
    assert!(swapped.contains("\"Above\" position = { x = { min = 66 max = 70 } y = @gone }"));
    assert!(swapped.contains("\"Below\" position = { x = 7 y = 0 }"));
    session.undo().expect("undo").expect("an edit to undo");
    assert_eq!(text(&session), source);
}

#[test]
fn changing_a_variable_in_the_block_moves_what_it_places() {
    let source = SCENARIO.replace("radius = 5 }", "radius = @inner }");
    let mut session = from_scenario_text(&source);
    let sent = |session: &Session, result| {
        let delta = session.edit_result(result).delta;
        let systems: Vec<_> = delta.systems.iter().map(|s| (s.id, s.x)).collect();
        let radius = delta.nebulae.map(|nebulae| nebulae[1].radius);
        (systems, radius)
    };
    let set = session
        .apply(Op::SetHeaderField {
            key: "@inner".to_owned(),
            value: Some("14".to_owned()),
        })
        .expect("set the variable");
    assert_eq!(sent(&session, set), (vec![(2, 14.0)], Some(14.0)));
    let undone = session.undo().expect("undo").expect("an edit to undo");
    assert_eq!(sent(&session, undone), (vec![(2, 91.0)], Some(91.0)));
}

#[test]
fn a_file_of_variables_alone_is_not_a_scenario() {
    use sgf_core::document::Document;
    assert!(Document::from_scenario_bytes(b"@core_x = 120\n".to_vec()).is_err());
}
