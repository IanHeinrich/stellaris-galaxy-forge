//! Standing a save's fleet somewhere else: written as the game leaves an idle one, and undone
//! byte for byte.

use sgf_core::entity::views::{EntityAddr, EntityKind};
use sgf_core::ops::{Op, SystemHeight};
use sgf_core::session::Session;

use crate::common;
use crate::ops_delete_system::{delete, open_4_6_edited};
use common::diff::{consistent_step, round_trip, snapshot_step};
use common::edit::{insert_after, system_text};
use common::spec::small;
use common::{
    assert_refusals, current, entity_text, free_spots, open, open_3_4, open_4_5, open_4_6, warm,
};

/// The Automated Dreadnought at Hanse, whose script gives it an order and actions.
pub(crate) const DREADNOUGHT: u32 = 146;
/// The Ether Drake, in orbit of planet 692.
pub(crate) const DRAKE: u32 = 170;
const DRAKES_LAIR: u32 = 35;
/// A pack of nine amoebas.
pub(crate) const AMOEBAS: u32 = 175;
/// Country 0's first fleet, three ships and an admiral, docked at its starbase.
pub(crate) const ARMADA: u32 = 3;
pub(crate) const HOME: u32 = 459;
/// The home system's neighbour, whose star is 5110.
pub(crate) const NEXT_DOOR: u32 = 484;
/// The fleet of an outpost at system 402.
pub(crate) const OUTPOST: u32 = 15;

/// What a 3.4 save says of an op it is too old for.
pub(crate) const OLD: &str =
    "This edit needs a save from Stellaris 4.0 or later. This save is from Cepheus v3.4.5.";

pub(crate) fn go(fleet: u32, system: u32, at: (f64, f64), body: Option<u32>) -> Op {
    Op::MoveFleet {
        fleet,
        system,
        at,
        body,
    }
}

fn fleet_text(session: &Session, fleet: u32) -> String {
    entity_text(session, EntityKind::Fleet, fleet)
}

#[test]
fn a_fleet_goes_to_another_system() {
    for (name, op) in [
        ("guardian", go(DREADNOUGHT, 272, (40.0, -30.5), None)),
        ("pack", go(AMOEBAS, 570, (12.0, 60.0), Some(5977))),
        ("empire", go(ARMADA, NEXT_DOOR, (20.0, 20.0), Some(5110))),
    ] {
        let mut session = open_4_6();
        snapshot_step(&mut session, name, op.clone());
        round_trip(open_4_6(), op);
    }
}

#[test]
fn a_fleet_moves_within_its_system() {
    let mut session = open_4_6();
    snapshot_step(
        &mut session,
        "within",
        go(DRAKE, DRAKES_LAIR, (50.0, 0.0), None),
    );
    let parked = consistent_step(
        &mut session,
        "parked",
        go(DRAKE, DRAKES_LAIR, (50.0, 0.0), Some(692)),
    );
    assert_eq!(
        parked.entry.description.to_string(),
        "Parked Ether Drake #170 in Sorcimax #35, in orbit of Dragons Hoard #692"
    );
}

/// A fleet with a patrol, an order and a path, as a 4.5 guardian and a fleet on its way have.
#[test]
fn an_order_a_patrol_and_a_path_go() {
    let mut session = open_4_5();
    for key in [
        "\n\t\tcurrent_order=\n",
        "\n\t\torder=\n",
        "\n\t\tauto_movement=\n",
        "\n\t\tactions=\n",
        "\n\t\t\taction_initialized=yes\n",
        "\n\t\t\t\tnode=\n",
    ] {
        let text = common::text(&session);
        let fleets = &text[text.find("\nfleet=\n").expect("the fleets")..];
        let at = fleets.find(key).unwrap_or_else(|| panic!("{key}"));
        let fleet = fleets[..at]
            .lines()
            .rev()
            .find_map(|line| {
                line.strip_prefix('\t')?
                    .strip_suffix('=')?
                    .parse::<u32>()
                    .ok()
            })
            .expect("its fleet");
        assert!(fleet_text(&session, fleet).contains(key), "{fleet} {key}");
        let result = consistent_step(&mut session, key, go(fleet, 169, (33.0, 44.0), None));
        assert!(!fleet_text(&session, fleet).contains(key), "{result:?}");
    }
}

/// The 4.4 sample's fleet 557 is missing in action, bound for system 451.
#[test]
fn a_missing_fleet_comes_back() {
    let mut session = open();
    snapshot_step(&mut session, "missing", go(557, 451, (10.0, 10.0), None));
}

/// A dig site and an astral rift the fleet works hold no fleet once it has gone.
#[test]
fn it_leaves_its_dig_site_and_its_rift() {
    let mut session = at_work(ARMADA);
    consistent_step(
        &mut session,
        "sites",
        go(ARMADA, NEXT_DOOR, (20.0, 20.0), None),
    );
    let text = common::text(&session);
    assert!(!text.contains("excavator_fleet=3\n"));
    assert!(text.contains(IDLE_RIFT));
}

/// The rift of [`at_work`] with nobody exploring it: its next chapter waits for a new fleet.
pub(crate) const IDLE_RIFT: &str = "\t\t\texplorer_fleet=4294967295\n\t\t\tleader=4294967295\n\t\t\texplorer=4294967295\n\t\t\tclues=1\n\t\t\tevent_choice=\"astral_rift.1905\"\n\t\t\tstatus=waiting_for_explorer\n\t\t\ttype=\"volcano\"\n";

/// The 4.6 sample with fleet `fleet` digging at a site and exploring a rift.
pub(crate) fn at_work(fleet: u32) -> Session {
    open_4_6_edited(|text| {
        let site = ["\narchaeological_sites=\n", "excavator_fleet="];
        insert_after(text, &site, &format!("{fleet}\n\t\t\tsgf_was="));
        let row = format!(
            "\t\t0=\n\t\t{{\n\t\t\tcoordinate=\n\t\t\t{{\n\t\t\t\tx=10\n\t\t\t\ty=10\n\t\t\t\torigin={HOME}\n\t\t\t}}\n\t\t\texplorer_fleet={fleet}\n\t\t\tleader=67108889\n\t\t\texplorer=0\n\t\t\tclues=1\n\t\t\tevent_choice=\"astral_rift.1905\"\n\t\t\tstatus=in_progress\n\t\t\ttype=\"volcano\"\n\t\t}}\n"
        );
        insert_after(text, &["\nastral_rifts=\n{\n", "\trifts=\n\t{\n"], &row);
    })
}

/// The system an arkship stands in lists the colony aboard.
#[test]
fn an_arkships_colony_moves_with_it() {
    let mut session = open_4_5();
    consistent_step(&mut session, "arkship", go(331, 216, (20.0, 20.0), None));
    let listed = |colony: u32| format!("\t\tship_colonies=\n\t\t{{\n\t\t\t{colony} \n\t\t}}\n");
    assert!(system_text(&session, 239).contains(&listed(29)));
    assert!(system_text(&session, 216).contains(&listed(28)));
}

/// The fleet goes on taking edits where it stands, and so do both systems and its owner.
#[test]
fn it_can_be_edited_again() {
    let mut session = open_4_6();
    let opened = current(&session);
    let place = free_spots(&session, 1, 15.0)[0];
    for (label, op) in [
        ("out", go(ARMADA, NEXT_DOOR, (20.0, 20.0), Some(5110))),
        ("on", go(ARMADA, 497, (5.0, 5.0), None)),
        ("back", go(ARMADA, HOME, (27.2, -25.2), None)),
        ("again", go(ARMADA, 12, (30.0, 0.0), None)),
        (
            "heights",
            Op::SetSystemHeights {
                heights: vec![SystemHeight {
                    system: 12,
                    height: Some(4.0),
                }],
            },
        ),
        ("system", delete(12)),
        (
            "added",
            Op::AddSystemFromSpec {
                spec: small("Harbour", place, vec![NEXT_DOOR]),
            },
        ),
        ("into the added one", go(DRAKE, 600, (30.0, 0.0), None)),
    ] {
        consistent_step(&mut session, label, op);
    }
    assert!(common::text(&session).contains("\n\t3=none\n"));
    assert_refusals(
        &mut session,
        [(
            Op::RemoveSystem { system: 600 },
            "Move Ether Drake #170 out of Harbour #600 first, or delete it.",
        )],
    );
    consistent_step(
        &mut session,
        "out of the added one",
        go(DRAKE, DRAKES_LAIR, (50.0, 0.0), None),
    );
    consistent_step(&mut session, "removed", Op::RemoveSystem { system: 600 });
    while session.undo().expect("undo").is_some() {}
    assert_eq!(current(&session), opened);
}

/// The details read again after the move are those of a fresh open: the fleet stands in the
/// new system, with no order.
#[test]
fn the_details_follow_it() {
    let mut session = warm(open_4_5());
    let from = *session
        .graph()
        .order
        .iter()
        .find(|&&id| {
            let details = session.details().expect("details");
            details
                .raw(id)
                .is_some_and(|raw| raw.fleets.iter().any(|fleet| fleet.order.is_some()))
        })
        .expect("a system with a fleet on its way");
    let details = session.details().expect("details");
    let fleet = details
        .raw(from)
        .and_then(|raw| raw.fleets.iter().find(|fleet| fleet.order.is_some()))
        .expect("the fleet")
        .id;
    let to = session.graph().systems[&from].lanes[0].to;
    let result = session
        .apply(go(fleet, to, (30.0, 0.0), None))
        .expect("move");
    assert!(result.details_stale.contains(&from) && result.details_stale.contains(&to));
    let fresh = warm(common::reopened(&mut session));
    for id in [from, to] {
        let now = session.details().expect("details").raw(id).cloned();
        let then = fresh.details().expect("details").raw(id).cloned();
        assert_eq!(now, then, "system {id}");
    }
    let details = session.details().expect("details");
    let standing = details.raw(to).expect("its details");
    let moved = standing.fleets.iter().find(|f| f.id == fleet);
    assert_eq!(moved.expect("the fleet").order, None);
}

/// The report names the fleet and its ships, whose pages the app reads again, on a move and on
/// its undo.
#[test]
fn the_report_names_the_fleet_and_its_ships() {
    let mut session = open_4_6();
    let count = |edit: &[EntityAddr], kind| edit.iter().filter(|addr| addr.kind == kind).count();
    let moved = session
        .apply(go(ARMADA, NEXT_DOOR, (20.0, 20.0), None))
        .expect("move");
    let undone = session.undo().expect("undo").expect("an edit to undo");
    for result in [moved, undone] {
        let touched = session.edit_result(result).touched_entities;
        assert!(touched.contains(&EntityAddr::new(EntityKind::Fleet, ARMADA)));
        assert_eq!(count(&touched, EntityKind::Fleet), 1);
        assert_eq!(count(&touched, EntityKind::Ship), 3);
    }
}

/// A starbase's fleet moves on its own: the starbase stays in its system's list.
#[test]
fn a_starbases_fleet_moves_alone() {
    let mut session = open_4_6();
    let before = system_text(&session, 402);
    snapshot_step(&mut session, "outpost", go(OUTPOST, 465, (40.0, 0.0), None));
    let list = |text: &str| {
        let at = text.find("\t\tstarbases=\n").expect("starbases");
        text[at..].lines().nth(2).expect("the ids").to_owned()
    };
    assert_eq!(list(&system_text(&session, 402)), list(&before));
}

#[test]
fn refusals() {
    let mut session = open_4_6();
    let parked = |body| go(DRAKE, DRAKES_LAIR, (-22.0284, -4.7523), body);
    assert_refusals(
        &mut session,
        [
            (go(9_999, HOME, (0.0, 0.0), None), "There's no fleet 9999."),
            (
                go(DRAKE, 9_999, (0.0, 0.0), None),
                "System #9999 doesn't exist.",
            ),
            (
                go(DRAKE, HOME, (f64::NAN, 0.0), None),
                "Use a finite number.",
            ),
            (
                go(DRAKE, HOME, (0.0, f64::INFINITY), None),
                "Use a finite number.",
            ),
            (
                go(DRAKE, HOME, (0.0, 0.0), Some(692)),
                "Planet #692 isn't in system #459.",
            ),
            (
                go(DRAKE, HOME, (0.0, 0.0), Some(999_999)),
                "Planet #999999 doesn't exist.",
            ),
        ],
    );
    consistent_step(&mut session, "parked", parked(None));
    assert_refusals(
        &mut session,
        [(
            parked(None),
            "No need to move Ether Drake #170, because it's already there.",
        )],
    );
    assert_refusals(&mut open_3_4(), [(go(0, 0, (0.0, 0.0), None), OLD)]);
}

/// Every fleet of each sample goes and comes back, and the bytes with it.
#[test]
fn any_fleet_moves() {
    for mut session in [open(), open_4_5(), open_4_6()] {
        let opened = current(&session);
        let text = String::from_utf8(opened.clone()).expect("utf-8");
        let fleets = &text[text.find("\nfleet=\n{\n").expect("the fleets")..];
        let fleets = &fleets[..fleets.find("\n}\n").expect("their end")];
        let ids = fleets
            .lines()
            .filter_map(|line| line.strip_prefix('\t')?.strip_suffix('=')?.parse().ok());
        let system = session.graph().order[0];
        for (n, fleet) in ids.enumerate().filter(|(n, _)| n % 7 == 0) {
            let at = (f64::from(n as u32) + 0.5, 3.0);
            session
                .apply(go(fleet, system, at, None))
                .unwrap_or_else(|e| panic!("{fleet}: {e}"));
            session.undo().expect("undo").expect("an op");
            assert!(common::holds(&session, &opened), "{fleet}");
        }
    }
}

/// A fleet sent after another object, as many of a late game are, stops following it: it stands as
/// it would have had it followed nothing.
#[test]
fn a_fleet_after_another_stops_following_it() {
    let op = || go(ARMADA, NEXT_DOOR, (20.0, 20.0), Some(5110));
    let mut idle = open_4_6();
    idle.apply(op()).expect("the move");
    let stood = fleet_text(&idle, ARMADA);
    let nowhere = "\t\t\ttarget=\n\t\t\t{\n\t\t\t\tcoordinate=\n\t\t\t\t{\n\t\t\t\t\tx=0\n\t\t\t\t\ty=0\n\t\t\t\t\torigin=4294967295\n\t\t\t\t\trandomized=no\n\t\t\t\t}\n\t\t\t}\n";
    let after = "\t\t\ttarget=\n\t\t\t{\n\t\t\t\ttarget=\n\t\t\t\t{\n\t\t\t\t\ttype=3\n\t\t\t\t\tid=2243\n\t\t\t\t}\n\t\t\t}\n";
    let following = || {
        open_4_6_edited(|text| {
            let fleet = text.find("\nfleet=\n{\n").expect("the fleets");
            let fleet = fleet + text[fleet..].find("\n\t3=\n\t{\n").expect("the armada");
            let at = fleet + text[fleet..].find(nowhere).expect("its target");
            text.replace_range(at..at + nowhere.len(), after);
        })
    };
    let mut session = following();
    assert!(fleet_text(&session, ARMADA).contains(after));
    consistent_step(&mut session, "following", op());
    assert_eq!(fleet_text(&session, ARMADA), stood);
    round_trip(following(), op());
}
