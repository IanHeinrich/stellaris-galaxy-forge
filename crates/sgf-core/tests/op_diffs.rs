//! What five edits write whose own tests check them without showing it: a system handed over
//! on the 4.5 sample, the player's last colony handed over, a marauder clan's home deleted,
//! every system revealed at once, and the wormhole pairs of two systems set apart.

use sgf_core::ops::Op;

use crate::common;
use crate::ops_delete_system::delete;
use crate::ops_remove_planet::footprint;
use crate::ops_set_system_owner::hand;
use common::diff::{meta_diff, plain_snapshot};
use common::fixture::PAINTED;
use common::{open, open_4_5, open_4_6, reopened, written};

/// Country 16777220 gets system 174 and its colony first, so it has one left when its capital
/// goes. A pre-FTL world stands beside that capital and stays its own.
#[test]
fn a_system_handed_over_in_4_5() {
    let mut session = open_4_5();
    session
        .apply(hand(174, 16_777_220))
        .expect("a second colony");
    plain_snapshot("hand_over_4_5", reopened(&mut session), hand(40, 0));
}

#[test]
fn the_players_last_colony_handed_over() {
    plain_snapshot("hand_over_the_players_last_colony", open(), hand(217, 1));
}

/// Its whole diff is too long to read, so the snapshot has the ids of what goes and the hunks
/// that write more than tombstones, with a hash of the whole.
#[test]
fn a_marauder_home_deleted() {
    let mut session = open_4_6();
    let result = session.apply(delete(2)).expect("delete Bir Zun");
    let report = footprint(&session, &result, false);
    let meta = meta_diff(&session);
    let hash = written::hash(&session);
    common::snapshot(
        "delete_a_marauder_home",
        &format!("{report}{meta}\nthe whole save: {hash}\n"),
    );
}

#[test]
fn every_system_revealed() {
    let session = open_4_5();
    let systems = session.graph().order.clone();
    let op = Op::AddVisitedSystems {
        country: 0,
        systems,
    };
    plain_snapshot("reveal_every_system", session, op);
}

/// Ingress (7) leaves pair 1, and Low Seat (13) goes to it from pair 2.
#[test]
fn two_wormhole_ends_set_apart() {
    let op = Op::SetWormholeEnds {
        entries: vec![(7, None), (13, Some(1))],
    };
    plain_snapshot("set_wormhole_ends", PAINTED.open(), op);
}
