//! Adding a megastructure to the 4.5 sample, and taking an added one out again: the diff,
//! what the details read back, the ids the rows take and what is refused.

use sgf_core::entity::views::EntityKind;
use sgf_core::format::save::details::HeuristicResolver;
use sgf_core::ops::{MegastructurePlace, NewBypass, NewMegastructure, NewMegastructurePlace, Op};
use sgf_core::projections::galaxy::BypassLink;
use sgf_core::session::Session;
use sgf_core::views::details::MegastructureSummary;

use crate::common;
use common::diff::{round_trip, snapshot_step};
use common::edit::{ALARI, insert_after, open_4_5_edited, system_text};
use common::examples::sol_nexus;
use common::{assert_refusals, current, entity_text, open_4_5};

pub(crate) fn add(system: u32, spec: NewMegastructure) -> Op {
    Op::AddMegastructure { system, spec }
}

/// A row of type `kind` on body `body`, which leaves nothing on it.
pub(crate) fn on(kind: &str, body: u32) -> NewMegastructure {
    NewMegastructure {
        kind: kind.to_owned(),
        at: MegastructurePlace::Body { body }.into(),
        ..NewMegastructure::default()
    }
}

/// A row of type `kind` on body `body`, which gives it the planet flags `flags`.
pub(crate) fn flagging(kind: &str, body: u32, flags: &[&str]) -> NewMegastructure {
    NewMegastructure {
        at: NewMegastructurePlace::Body {
            body,
            body_flags: flags.iter().map(|&flag| flag.to_owned()).collect(),
            star_only: false,
        },
        ..on(kind, body)
    }
}

/// A row of type `kind` at a point of its own, standing for an open or closed `bypass`.
pub(crate) fn at_point(kind: &str, bypass: &str, active: bool) -> NewMegastructure {
    NewMegastructure {
        kind: kind.to_owned(),
        at: MegastructurePlace::Free { x: 0.0, y: -260.0 }.into(),
        bypass: Some(NewBypass {
            kind: bypass.to_owned(),
            active,
        }),
        ..NewMegastructure::default()
    }
}

pub(crate) fn on_body(system: u32, kind: &str, body: u32) -> Op {
    add(system, on(kind, body))
}

fn ruin(system: u32, body: u32) -> Op {
    add(
        system,
        flagging("orbital_ring_ruined", body, &["ruined_orbital_ring_planet"]),
    )
}

fn free(system: u32, kind: &str, bypass: &str, active: bool) -> Op {
    add(system, at_point(kind, bypass, active))
}

pub(crate) fn remove(megastructure: u32) -> Op {
    Op::RemoveMegastructure { megastructure }
}

fn megastructures(session: &Session, system: u32) -> Vec<MegastructureSummary> {
    session
        .details()
        .expect("details")
        .resolve(system, &HeuristicResolver, false)
        .expect("the system's details")
        .megastructures
}

/// The 4.5 sample's megastructure table holds slots up to 15, so the first add takes 16.
#[test]
fn a_science_nexus_added_on_a_gas_giant() {
    let mut session = open_4_5();
    let result = snapshot_step(&mut session, "megastructure_nexus_added", sol_nexus());
    assert_eq!(result.details_stale, [ALARI]);
    let added = megastructures(&session, ALARI);
    let nexus = added.iter().find(|m| m.id == 16).expect("row 16");
    assert_eq!(nexus.kind, "think_tank_3");
    assert_eq!((nexus.owner, nexus.planet), (Some(0), Some(6)));
    assert_eq!(nexus.culture.as_deref(), Some("mammalian_01"));
    assert!(entity_text(&session, EntityKind::Megastructure, 16).contains("think_tank_3"));

    let planet = common::planets(&session, ALARI)
        .into_iter()
        .find(|p| p.id == 6)
        .expect("planet 6");
    assert_eq!(nexus.at, planet.at, "the row stands at the planet's point");
    session
        .apply(Op::MoveBody {
            system: ALARI,
            body: 6,
            radius: 140.0,
            angle: 90.0,
        })
        .expect("move the gas giant");
    let moved = common::planets(&session, ALARI)
        .into_iter()
        .find(|p| p.id == 6)
        .expect("planet 6");
    let row = megastructures(&session, ALARI)
        .into_iter()
        .find(|m| m.id == 16)
        .expect("row 16");
    assert_eq!(row.at, moved.at, "the added row moves with its planet");
}

#[test]
fn a_ruined_orbital_ring_flags_its_planet() {
    let mut session = open_4_5();
    snapshot_step(
        &mut session,
        "megastructure_ruin_flags_created",
        ruin(ALARI, 4),
    );
    let mut session = open_4_5();
    snapshot_step(
        &mut session,
        "megastructure_ruin_flags_appended",
        ruin(ALARI, 2),
    );
}

/// The relays stand in Dristmak (0) and its neighbour 148, and their bypasses take 23 and
/// 24, past the sample's 22.
#[test]
fn two_relays_in_neighbouring_systems_connect_both_ways() {
    let mut session = open_4_5();
    session
        .apply(free(0, "hyper_relay", "relay_bypass", true))
        .expect("the first relay");
    snapshot_step(
        &mut session,
        "megastructure_relays_added",
        free(148, "hyper_relay", "relay_bypass", true),
    );
    for system in [0, 148] {
        assert!(session.graph().bypasses.contains(&BypassLink::Other {
            system,
            kind: "relay_bypass".to_owned(),
        }));
    }
    session.apply(remove(17)).expect("take the second out");
    session.apply(remove(16)).expect("take the first out");
    assert_eq!(current(&session), session.doc().original());
}

/// The 4.5 sample's ruined gateways are bypasses 3 to 6.
#[test]
fn a_gateway_connects_to_every_other_gateway() {
    let mut session = open_4_5();
    snapshot_step(
        &mut session,
        "megastructure_gateway_added",
        free(1, "gateway_final", "gateway", true),
    );
    assert!(session.graph().bypasses.contains(&BypassLink::Gateway {
        system: 1,
        active: true,
    }));
}

/// An L-Gate in Xu Nur (1), which has no `lgate` flag: its bypass, 23, is closed and
/// connects to nothing, and the system gets the flag dated day one, as the game's own L-Gate
/// systems have it. Taking it out, by a removal or a delete, leaves the save as it was.
#[test]
fn an_lgate_flags_its_system_and_connects_to_nothing() {
    let lgate = free(1, "lgate_base", "lgate", false);
    let mut session = open_4_5();
    snapshot_step(&mut session, "megastructure_lgate_added", lgate.clone());
    let system = system_text(&session, 1);
    assert!(
        system.contains(
            "			lgate=62808000
"
        ),
        "{system}"
    );
    for removal in [
        remove(16),
        Op::DeleteMegastructure {
            megastructure: 16,
            dismantle: None,
            marks: Default::default(),
        },
    ] {
        let mut session = open_4_5();
        session.apply(lgate.clone()).expect("the add");
        session.apply(removal.clone()).expect("the removal");
        assert_eq!(current(&session), session.doc().original(), "{removal:?}");
    }
}

/// Alari (169) with an `lgate` flag the file held and no L-Gate: the add leaves the flag as
/// it is, and its removal leaves it there.
#[test]
fn an_lgate_keeps_the_flag_its_system_had() {
    let flagged = || {
        open_4_5_edited(|text| {
            insert_after(
                text,
                &[
                    "
galactic_object=
",
                    "
	169=
",
                    "
		flags=
		{
",
                ],
                "			lgate=62000000
",
            );
        })
    };
    let mut session = flagged();
    session
        .apply(free(ALARI, "lgate_base", "lgate", false))
        .expect("the add");
    let system = system_text(&session, ALARI);
    assert_eq!(system.matches("lgate=").count(), 1, "{system}");
    assert!(system.contains("lgate=62000000"), "{system}");
    session.apply(remove(16)).expect("the removal");
    assert_eq!(current(&session), session.doc().original());
}

#[test]
fn a_dyson_sphere_on_a_star_round_trips() {
    round_trip(open_4_5(), on_body(1, "dyson_sphere_5", 584));
    let mut session = open_4_5();
    session
        .apply(on_body(1, "dyson_sphere_5", 584))
        .expect("the sphere");
    let sphere = megastructures(&session, 1);
    assert_eq!(sphere.len(), 1);
    assert_eq!((sphere[0].id, sphere[0].planet), (16, Some(584)));
    assert_eq!((sphere[0].owner, sphere[0].at), (None, Some((0.0, 0.0))));
}

/// [`on_body`] for a Science Nexus owned by `owner` in the culture `culture`.
fn nexus_in(system: u32, body: u32, owner: Option<u32>, culture: &str) -> Op {
    add(
        system,
        NewMegastructure {
            owner,
            culture: Some(culture.to_owned()),
            ..on("think_tank_3", body)
        },
    )
}

/// A Nexus on planet 585 of Xu Nur (1), which nobody owns, names the culture its add gives
/// it and no owner. Taking it out, by a removal or a delete, leaves the save as it was.
#[test]
fn an_unowned_row_is_written_in_the_culture_its_add_names() {
    let mut session = open_4_5();
    let op = nexus_in(1, 585, None, "mammalian_01");
    snapshot_step(&mut session, "megastructure_unowned_culture", op.clone());
    let nexus = megastructures(&session, 1);
    assert_eq!(nexus[0].owner, None);
    assert_eq!(nexus[0].culture.as_deref(), Some("mammalian_01"));
    for removal in [
        remove(16),
        Op::DeleteMegastructure {
            megastructure: 16,
            dismantle: None,
            marks: Default::default(),
        },
    ] {
        let mut session = open_4_5();
        session.apply(op.clone()).expect("the add");
        session.apply(removal.clone()).expect("the removal");
        assert_eq!(current(&session), session.doc().original(), "{removal:?}");
    }

    let mut session = open_4_5();
    session.apply(on_body(1, "think_tank_3", 585)).expect("add");
    let row = entity_text(&session, EntityKind::Megastructure, 16);
    assert!(!row.contains("graphical_culture"), "{row}");
}

/// A Nexus of country 0, whose culture is `mammalian_01`, in a culture of its own names that
/// one, and in country 0's is the Nexus that names none.
#[test]
fn an_owned_rows_own_culture_goes_before_its_owners() {
    let mut session = open_4_5();
    let op = nexus_in(ALARI, 6, Some(0), "reptilian_01");
    session.apply(op.clone()).expect("the add");
    let row = entity_text(&session, EntityKind::Megastructure, 16);
    assert!(
        row.contains("\t\towner=0\n\t\tgraphical_culture=\"reptilian_01\"\n"),
        "{row}"
    );
    session.apply(remove(16)).expect("the removal");

    let owners = nexus_in(ALARI, 6, Some(0), "mammalian_01");
    session.apply(owners).expect("the add");
    let named = current(&session);
    session.apply(remove(16)).expect("the removal");
    assert_eq!(current(&session), session.doc().original());
    let unnamed = NewMegastructure {
        owner: Some(0),
        ..on("think_tank_3", 6)
    };
    session.apply(add(ALARI, unnamed)).expect("the add");
    assert_eq!(current(&session), named);
}

#[test]
fn an_added_row_gives_its_slot_back() {
    let mut session = open_4_5();
    session.apply(sol_nexus()).expect("16");
    session
        .apply(on_body(1, "dyson_sphere_5", 584))
        .expect("17");
    session.apply(remove(17)).expect("take 17 out");
    session
        .apply(on_body(1, "dyson_sphere_5", 584))
        .expect("17 again");

    session
        .apply(remove(16))
        .expect("take 16 out while 17 stands");
    let text = String::from_utf8(current(&session)).expect("text");
    assert!(text.contains("\n\t16=none\n"), "16 is left as a tombstone");
    assert!(megastructures(&session, ALARI).iter().all(|m| m.id != 16));

    session.apply(remove(17)).expect("take 17 out");
    assert_eq!(
        current(&session),
        session.doc().original(),
        "the tombstone goes with the last row after it"
    );
}

#[test]
fn a_removal_takes_back_the_ruin_flag_and_the_bypass() {
    for op in [ruin(ALARI, 2), free(1, "gateway_final", "gateway", true)] {
        let mut session = open_4_5();
        session.apply(op.clone()).expect("the add");
        session.apply(remove(16)).expect("the removal");
        assert_eq!(current(&session), session.doc().original(), "{op:?}");
    }
}

/// Row 4 of the 4.5 sample is the ruined Orbital Ring on planet 936, in system 38.
#[test]
fn what_an_add_and_a_removal_refuse() {
    let mut session = open_4_5();
    session
        .apply(free(0, "hyper_relay", "relay_bypass", true))
        .expect("a relay in Dristmak");
    let owned = add(
        ALARI,
        NewMegastructure {
            owner: Some(999),
            ..on("think_tank_3", 6)
        },
    );
    let two_words = nexus_in(ALARI, 6, None, "two words");
    let nan = add(
        1,
        NewMegastructure {
            at: NewMegastructurePlace::Free {
                x: f64::NAN,
                y: 0.0,
            },
            ..at_point("gateway_final", "gateway", true)
        },
    );
    let other_flag = add(ALARI, flagging("think_tank_3", 6, &["foo"]));
    let twice = add(
        ALARI,
        flagging(
            "think_tank_3",
            6,
            &["has_megastructure", "has_megastructure"],
        ),
    );
    assert_refusals(
        &mut session,
        [
            (
                free(0, "hyper_relay", "relay_bypass", true),
                "Can't add hyper_relay there, because Dristmak #0 already has a relay_bypass.",
            ),
            (
                free(1, "shroud_seal", "shroud_tunnel", true),
                "Can't add shroud_seal there, because adding it hasn't been tested in game.",
            ),
            (
                free(4, "lgate_base", "lgate", false),
                "Can't add lgate_base there, because Gaping Maw #4 already has a lgate.",
            ),
            (owned, "Country #999 doesn't exist."),
            (
                two_words,
                "Can't use \"two words\" as a graphical culture. Take out any spaces, quotation marks, curly brackets, backslashes, = and # signs, and anything that isn't an English letter, a digit or a plain symbol.",
            ),
            (
                on_body(1, "think_tank_3", 6),
                "Planet #6 isn't in system #1.",
            ),
            (
                other_flag,
                "Can't add think_tank_3 there, because foo is not a planet flag a megastructure leaves.",
            ),
            (twice, "Can't use \"has_megastructure\" twice as a flag."),
            (nan, "Use a finite number."),
            (
                on_body(ALARI, "", 6),
                "Nothing was entered for a megastructure type.",
            ),
            (
                remove(4),
                "Can't remove megastructure #4 this way, because it was in the save when you opened it.",
            ),
        ],
    );
}

#[test]
fn deleting_an_added_row_removes_it() {
    for op in [
        sol_nexus(),
        ruin(ALARI, 2),
        free(1, "gateway_final", "gateway", true),
    ] {
        let mut session = open_4_5();
        session.apply(op.clone()).expect("the add");
        session
            .apply(Op::DeleteMegastructure {
                megastructure: 16,
                dismantle: None,
                marks: Default::default(),
            })
            .expect("the delete");
        assert_eq!(current(&session), session.doc().original(), "{op:?}");
    }
    let mut session = open_4_5();
    assert_refusals(&mut session, [(remove(99), "There's no megastructure 99.")]);
}

/// The second relay's bypass, 24, is left with no connections when the first goes.
#[test]
fn the_first_of_two_linked_relays_removed_while_the_second_stands() {
    let mut session = open_4_5();
    session
        .apply(free(0, "hyper_relay", "relay_bypass", true))
        .expect("the first relay");
    session
        .apply(free(148, "hyper_relay", "relay_bypass", true))
        .expect("the second relay");
    session.apply(remove(16)).expect("take the first out");
    let text = String::from_utf8(current(&session)).expect("text");
    assert!(
        text.contains(
            "
	16=none
"
        ),
        "16 is left as a tombstone"
    );
    let bypasses = text
        .split(
            "
bypasses=
{",
        )
        .nth(1)
        .and_then(|rest| {
            rest.split(
                "
}
",
            )
            .next()
        })
        .expect("the bypasses table");
    let second = bypasses
        .split(
            "
	24=
",
        )
        .nth(1)
        .and_then(|rest| {
            rest.split(
                "
	}",
            )
            .next()
        })
        .expect("bypass 24");
    assert!(
        !second.contains("connections"),
        "24 keeps no list naming 23: {second}"
    );
    assert!(
        !bypasses.contains(
            "
	23=
"
        ),
        "bypass 23 is erased"
    );
    let relays: Vec<&BypassLink> = session
        .graph()
        .bypasses
        .iter()
        .filter(|link| matches!(link, BypassLink::Other { kind, .. } if kind == "relay_bypass"))
        .collect();
    assert_eq!(
        relays,
        [&BypassLink::Other {
            system: 148,
            kind: "relay_bypass".to_owned()
        }]
    );
    session.apply(remove(17)).expect("take the second out");
    assert_eq!(current(&session), session.doc().original());
}

/// Planet 585 of Xu Nur (1) is not its star, 584.
#[test]
fn a_star_only_type_off_a_star_is_refused() {
    let mut session = open_4_5();
    let sphere = |body| {
        add(
            1,
            NewMegastructure {
                at: NewMegastructurePlace::Body {
                    body,
                    body_flags: Vec::new(),
                    star_only: true,
                },
                ..on("dyson_sphere_5", body)
            },
        )
    };
    assert_refusals(
        &mut session,
        [(
            sphere(585),
            "Can't add dyson_sphere_5 there, because it is built only around a star, and Xu Nur I #585 is not one.",
        )],
    );
    session.apply(sphere(584)).expect("the sphere on the star");
}

/// The 4.5 sample was saved on 2201.03.25, which a planet flag dates 62818656.
#[test]
fn a_flagged_add_is_read_back_by_its_removal() {
    let mut session = open_4_5();
    session.apply(sol_nexus()).expect("the Nexus");
    let planet = entity_text(&session, EntityKind::Planet, 6);
    assert!(planet.contains("has_megastructure=62818656"), "{planet}");
    session.apply(remove(16)).expect("the removal");
    assert_eq!(current(&session), session.doc().original());
}
