//! What an edit tells the app it changed: every row whose text it wrote, added or took out, by the
//! id its page has, on apply, undo and redo.

use std::collections::{BTreeMap, BTreeSet};

use sgf_core::entity::{EntityAddr, EntityKind, get_new_leader_defaults};
use sgf_core::ops::Op;
use sgf_core::scan::{self, Index, Value};
use sgf_core::session::{OpResult, Session};

use crate::common;
use common::examples::one_of_each;
use common::{current, open, open_4_5};

/// Where each kind's rows stand in a save.
const TABLES: [(EntityKind, &str, Option<&str>); 14] = [
    (EntityKind::System, "galactic_object", None),
    (EntityKind::Planet, "planets", Some("planet")),
    (EntityKind::Colony, "colony", None),
    (EntityKind::Fleet, "fleet", None),
    (EntityKind::Ship, "ships", None),
    (EntityKind::Starbase, "starbase_mgr", Some("starbases")),
    (EntityKind::Megastructure, "megastructures", None),
    (EntityKind::Country, "country", None),
    (EntityKind::PopGroup, "pop_groups", None),
    (EntityKind::Sector, "sectors", None),
    (EntityKind::Deposit, "deposit", None),
    (EntityKind::Wormhole, "natural_wormholes", None),
    (EntityKind::Leader, "leaders", None),
    (EntityKind::Species, "species_db", None),
];

type Rows = BTreeMap<EntityAddr, Vec<u8>>;

/// Every live row of `gamestate` with its text; a tombstone is none.
fn rows(gamestate: &[u8]) -> Rows {
    let index = scan::scan(gamestate).expect("scan the save");
    let mut rows = Rows::new();
    for (kind, section, inner) in TABLES {
        match inner {
            None => add_rows(&mut rows, kind, &index, section, gamestate),
            Some(inner) => {
                let Some(table) = index.section(section) else {
                    continue;
                };
                let Value::Block { open, close } = table.value else {
                    continue;
                };
                let index = scan::scan_range(gamestate, open + 1..close).expect("scan the table");
                add_rows(&mut rows, kind, &index, inner, gamestate);
            }
        }
    }
    rows
}

fn add_rows(rows: &mut Rows, kind: EntityKind, index: &Index, key: &str, gamestate: &[u8]) {
    for row in index.entities(key) {
        if matches!(row.value, Value::Block { .. }) {
            let id = u32::try_from(row.id).expect("a row's id");
            let text = row.stmt.slice(gamestate).to_vec();
            rows.insert(EntityAddr::new(kind, id), text);
        }
    }
}

/// The rows that only one of `before` and `after` has, or that they write differently.
fn changed(before: &Rows, after: &Rows) -> BTreeSet<EntityAddr> {
    let ids: BTreeSet<EntityAddr> = before.keys().chain(after.keys()).copied().collect();
    ids.into_iter()
        .filter(|id| before.get(id) != after.get(id))
        .collect()
}

/// The rows an edit wrote, and the wider list the app is told, which also has the systems, planets
/// and countries whose pages the edit changed without writing their rows.
struct Named {
    rows: Vec<EntityAddr>,
    touched: Vec<EntityAddr>,
}

fn touched(session: &Session, result: OpResult) -> Named {
    let rows = result.rows.clone();
    let touched = session.edit_result(result).touched_entities;
    Named { rows, touched }
}

fn undo(session: &mut Session) -> Named {
    let undone = session.undo().expect("undo").expect("an op to undo");
    touched(session, undone)
}

fn redo(session: &mut Session) -> Named {
    let redone = session.redo().expect("redo").expect("an op to redo");
    touched(session, redone)
}

#[track_caller]
fn check(label: &str, expected: &BTreeSet<EntityAddr>, held: &Rows, result: &Named) {
    let rows: BTreeSet<EntityAddr> = result.rows.iter().copied().collect();
    assert_eq!(&rows, expected, "{label}, the rows");
    let named: BTreeSet<EntityAddr> = result.touched.iter().copied().collect();
    let missed: Vec<_> = expected.difference(&named).collect();
    assert!(missed.is_empty(), "{label} leaves out {missed:?}");
    assert_eq!(named.len(), result.touched.len(), "{label} names one twice");
    let unknown: Vec<_> = named
        .iter()
        .filter(|id| !expected.contains(id) && !held.contains_key(id))
        .collect();
    assert!(unknown.is_empty(), "{label} names {unknown:?}, never a row");
}

/// One op of each kind on a sample save. `SetDate` moves the dates in thousands of rows, and names
/// only the systems, planets and countries among them.
#[test]
fn every_op_names_the_rows_it_writes() {
    for example in one_of_each() {
        let Some(op) = example.save.clone() else {
            continue;
        };
        if matches!(op, Op::SetDate { .. }) {
            continue;
        }
        let name = op.name().to_owned();
        let mut session = (example.open_save)();
        let before = rows(&current(&session));
        let applied = session
            .apply_inverse(op)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let applied = touched(&session, applied);
        let after = rows(&current(&session));
        let expected = changed(&before, &after);
        check(&name, &expected, &before, &applied);

        let undone = undo(&mut session);
        check(&format!("{name} undone"), &expected, &before, &undone);
        let redone = redo(&mut session);
        check(&format!("{name} redone"), &expected, &before, &redone);
    }
}

/// The 4.4 sample's first dead leader is `178=none`, and the next leader takes the slot one
/// generation on.
#[test]
fn a_row_in_a_dead_rows_slot_is_named_by_its_own_id() {
    const ADDED: u32 = 16_777_394;
    let mut session = open();
    let defaults = get_new_leader_defaults(session.doc(), 0).expect("the country");
    let leader = Box::new(common::new_leader(defaults.expect("leaders").species));
    let applied = session
        .apply(Op::AddLeader { country: 0, leader })
        .expect("a new leader");
    let steps = [
        ("applied", touched(&session, applied)),
        ("undone", undo(&mut session)),
        ("redone", redo(&mut session)),
    ];
    for (step, named) in steps {
        let leaders: Vec<u32> = named
            .touched
            .iter()
            .filter(|row| row.kind == EntityKind::Leader)
            .map(|row| row.id)
            .collect();
        assert_eq!(leaders, [ADDED], "{step}");
    }
}

#[test]
fn a_move_of_the_date_names_no_row_of_the_other_tables() {
    let mut session = open_4_5();
    let date = "2301.03.25".parse().expect("a date");
    let applied = session.apply(Op::SetDate { date }).expect("the date");
    let steps = [
        touched(&session, applied),
        undo(&mut session),
        redo(&mut session),
    ];
    for named in steps {
        let kinds: BTreeSet<EntityKind> = named.touched.iter().map(|row| row.kind).collect();
        assert_eq!(
            kinds,
            BTreeSet::from([EntityKind::System, EntityKind::Planet, EntityKind::Country])
        );
    }
}
