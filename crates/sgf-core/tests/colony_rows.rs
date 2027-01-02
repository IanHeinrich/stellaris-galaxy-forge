//! The rows a colony's districts lead to, which go when the colony does, copied from each sample
//! save's own text.

use std::collections::BTreeSet;

use sgf_core::ops::Op;
use sgf_core::scan::{self, Value};
use sgf_core::session::Session;

use crate::common;
use common::{current, open, open_4_5, open_4_6};

/// What a colony's districts lead to, by table.
const TABLES: [&str; 4] = ["districts", "zone_slots", "zones", "buildings"];

/// The ids of the live rows of each of [`TABLES`].
fn live(session: &Session) -> [BTreeSet<u64>; 4] {
    let gamestate = current(session);
    let index = scan::scan(&gamestate).expect("scan the save");
    TABLES.map(|table| {
        let rows = index.entities(table).iter();
        rows.filter(|row| matches!(row.value, Value::Block { .. }))
            .map(|row| row.id)
            .collect()
    })
}

/// `op` takes `rows` of [`TABLES`] and no others, and an undo brings them back.
#[track_caller]
fn takes(mut session: Session, op: Op, rows: [&[u64]; 4]) {
    let label = format!("{op:?}");
    let before = live(&session);
    session.apply(op).unwrap_or_else(|e| panic!("{label}: {e}"));
    let after = live(&session);
    for (at, table) in TABLES.into_iter().enumerate() {
        let gone: Vec<u64> = before[at].difference(&after[at]).copied().collect();
        let mut expected = rows[at].to_vec();
        expected.sort_unstable();
        assert_eq!(gone, expected, "{label}: {table}");
        assert!(after[at].is_subset(&before[at]), "{label}: {table}");
    }
    session.undo().expect("undo").expect("an op to undo");
    assert_eq!(live(&session), before, "{label} undone");
}

/// The colony on `body` gone alone, and with its planet.
#[track_caller]
fn both_take(open: fn() -> Session, body: u32, rows: [&[u64]; 4]) {
    takes(open(), Op::RemoveColony { body }, rows);
    takes(open(), Op::DeleteBody { body }, rows);
}

#[test]
fn a_colony_goes_with_the_zones_its_districts_name() {
    both_take(open, 3, [&[0, 1, 2, 3], &[], &[0, 1, 2], &[0, 1, 2, 3]]);
    both_take(
        open_4_5,
        18,
        [&[4, 5, 6, 7], &[], &[3, 4, 5], &[5, 6, 7, 8, 9]],
    );
}

/// An empire's capital with an empty slot in two districts, a fallen empire's world with three
/// zones in one district, and a pre-FTL world with two empty slots.
#[test]
fn a_4_6_colony_goes_with_the_zones_its_slots_name() {
    both_take(
        open_4_6,
        3,
        [
            &[39, 40, 41],
            &[16, 100_663_299, 134_217_742, 134_217_743, 218_103_819],
            &[39, 40, 41],
            &[0, 1, 2, 3, 4, 5, 6],
        ],
    );
    takes(
        open_4_6(),
        Op::RemoveColony { body: 71 },
        [
            &[45, 46, 47, 48],
            &[22, 23, 24, 25, 26, 27],
            &[46, 47, 48, 49, 50, 51],
            &[11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24],
        ],
    );
    // Its moon, planet 72, goes with it, and so does colony 3 there.
    takes(
        open_4_6(),
        Op::DeleteBody { body: 71 },
        [
            &[45, 46, 47, 48, 49, 50, 51, 52],
            &[22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33],
            &[46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57],
            &[
                11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
                32, 33, 34, 35, 36, 37, 38,
            ],
        ],
    );
    both_take(
        open_4_6,
        1170,
        [&[93], &[94, 95, 96], &[118], &[169, 170, 171, 172]],
    );
}
