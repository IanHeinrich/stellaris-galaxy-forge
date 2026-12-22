//! `AddVisitedSystem` and its plural on the samples: the one id a reveal writes, every byte
//! back through undo and the inverse, and the ids following the systems an op renumbers.

use sgf_core::entity::EntityKind;
use sgf_core::ops::Op;
use sgf_core::session::Session;

use crate::common;
use common::diff::{consistent_step, snapshot_step};
use common::spec::SAMPLE_4_5;
use common::{assert_refusals, current, entity_text, open, open_3_4, open_4_5, open_4_6};

const PLAYER: u32 = 0;

fn reveal(country: u32, system: u32) -> Op {
    Op::AddVisitedSystem { country, system }
}

/// The country's `visited_objects`, in the order written.
fn visited(session: &Session, country: u32) -> Vec<u32> {
    let text = entity_text(session, EntityKind::Country, country);
    let (_, rest) = text.split_once("\n\t\tvisited_objects=").expect("the list");
    let (_, rest) = rest.split_once('{').expect("it opens");
    let (ids, _) = rest.split_once('}').expect("it closes");
    ids.split_whitespace()
        .map(|id| id.parse().expect("an id"))
        .collect()
}

#[test]
fn a_reveal_puts_the_system_last_and_writes_nothing_else() {
    for (mut session, name) in [
        (open_4_6(), "reveal_4_6"),
        (open_4_5(), "reveal_4_5"),
        (open(), "reveal_4_4"),
        (open_3_4(), "reveal_3_4"),
    ] {
        let mut expected = visited(&session, PLAYER);
        assert!(!expected.contains(&12), "{name}");
        expected.push(12);
        let result = snapshot_step(&mut session, name, reveal(PLAYER, 12));
        assert_eq!(visited(&session, PLAYER), expected, "{name}");
        assert_eq!(
            result.inverse,
            Op::RemoveVisitedSystem {
                country: PLAYER,
                system: 12
            }
        );
        let hidden = session.apply_inverse(result.inverse).expect("the inverse");
        assert_eq!(hidden.inverse, reveal(PLAYER, 12));
        assert_eq!(current(&session), session.doc().original(), "{name}");
    }
}

#[test]
fn every_system_revealed_at_once_goes_in_as_given() {
    let mut session = open_4_5();
    let systems = session.graph().order.clone();
    let before = visited(&session, PLAYER);
    let mut expected = before.clone();
    expected.extend(systems.iter().filter(|id| !before.contains(id)));
    let op = Op::AddVisitedSystems {
        country: PLAYER,
        systems,
    };
    let result = consistent_step(&mut session, "reveal all", op);
    assert_eq!(visited(&session, PLAYER), expected);
    assert!(
        result
            .entry
            .description
            .to_string()
            .contains(&format!("{} systems", expected.len() - before.len())),
        "{}",
        result.entry.description
    );
    session.apply_inverse(result.inverse).expect("the inverse");
    assert!(current(&session) == session.doc().original());
}

#[test]
fn a_reveal_is_refused_only_for_what_is_not_there_or_is_so_already() {
    let empire = "Test Empire #0";
    let several = |systems: &[u32]| Op::AddVisitedSystems {
        country: PLAYER,
        systems: systems.to_vec(),
    };
    assert_refusals(
        &mut open_4_5(),
        [
            (reveal(999_999, 12), "country 999999 does not exist"),
            (reveal(PLAYER, 999_999), "system 999999 does not exist"),
            (
                reveal(PLAYER, 169),
                &format!("{empire} has already visited Alari system #169"),
            ),
            (several(&[]), "no entries given"),
            (several(&[12, 999_999]), "system 999999 does not exist"),
            (
                several(&[169, 59]),
                &format!("{empire} has already visited 2 systems"),
            ),
            (
                Op::RemoveVisitedSystem {
                    country: PLAYER,
                    system: 169,
                },
                "RemoveVisitedSystem is only an inverse: undo writes it back",
            ),
        ],
    );
}

/// Removing an added system renumbers those added after it, and a later add takes the last id.
#[test]
fn a_visit_goes_with_an_added_system_and_follows_a_renumbered_one() {
    let mut session = open_4_5();
    let mut spec = (SAMPLE_4_5.spike)();
    session
        .apply(Op::AddSystemFromSpec { spec: spec.clone() })
        .expect("the first");
    (spec.x, spec.y) = SAMPLE_4_5.spots[0];
    spec.lanes = vec![SAMPLE_4_5.near[0]];
    session
        .apply(Op::AddSystemFromSpec { spec })
        .expect("the second");
    let first = SAMPLE_4_5.id;
    let opened = visited(&session, PLAYER);
    for system in [first + 1, first] {
        session.apply(reveal(PLAYER, system)).expect("reveal");
    }
    consistent_step(&mut session, "remove", Op::RemoveSystem { system: first });
    assert_eq!(
        visited(&session, PLAYER),
        [opened.clone(), vec![first]].concat()
    );
    consistent_step(&mut session, "remove", Op::RemoveSystem { system: first });
    assert_eq!(visited(&session, PLAYER), opened);
}
