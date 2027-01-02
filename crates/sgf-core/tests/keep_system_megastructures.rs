//! What `keep_system` keeps of the megastructures standing in a system, how they are added again,
//! and which stay behind.

use std::sync::{LazyLock, Mutex, MutexGuard};

use sgf_core::ops::{
    BodyKind, BodyMarks, BodyName, LaneEnd, NewBypass, NewMegastructure, NewMegastructurePlace, Op,
    PrimaryName, RowName, SpecBody, SpecMegastructure, SpecMegastructurePlace, TimedModifier,
};
use sgf_core::projections::name::{NameTemplate, NameVariable};
use sgf_core::saved_system::{KeptSystem, LeftKind, SavedSystem};
use sgf_core::session::Session;

use crate::common;
use crate::keep_system::typed_system;
use common::kept::{
    add, add_op, add_op_with, bodies, carried, keep, keep_with, left, system_lines,
};
use common::{
    SAMPLE_4_5, SAMPLE_4_5_LATE, SAMPLE_4_6_LATE, current, free_spots, holds, open_4_5,
    open_edited_sample, text,
};

static LATE_4_5: LazyLock<Mutex<Session>> =
    LazyLock::new(|| Mutex::new(Session::open(SAMPLE_4_5_LATE).expect("open 4.5-late")));

fn late() -> MutexGuard<'static, Session> {
    LATE_4_5.lock().unwrap_or_else(|e| e.into_inner())
}

fn kinds(system: &KeptSystem) -> Vec<&str> {
    let rows = system.megastructures.iter();
    rows.map(|row| row.kind.as_str()).collect()
}

fn one<'k>(system: &'k KeptSystem, kind: &str) -> &'k SpecMegastructure {
    let mut rows = system.megastructures.iter().filter(|row| row.kind == kind);
    let row = rows.next().unwrap_or_else(|| panic!("no {kind}"));
    assert!(rows.next().is_none(), "one {kind}");
    row
}

fn bypass(kind: &str, active: bool) -> Option<NewBypass> {
    let kind = kind.to_owned();
    Some(NewBypass { kind, active })
}

/// The ids in the list `key` of system `id`.
fn listed(session: &Session, id: u32, key: &'static str) -> Vec<u32> {
    let [(_, ids)] = system_lines(session, id, [key]);
    let ids = ids.unwrap_or_default();
    ids.split_whitespace()
        .filter_map(|id| id.parse().ok())
        .collect()
}

/// Row `id` of the save's `bypasses`, on one line.
fn bypass_row(session: &Session, id: u32) -> String {
    let text = text(session);
    let table = text.split("\nbypasses=\n{").nth(1).expect("bypasses");
    let row = table.split(&format!("\n\t{id}=\n")).nth(1).expect("a row");
    let row = row.split("\n\t}").next().expect("its end");
    row.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Types the late 4.5 sample holds, from the systems they stand in, with the bodies, points, flags,
/// cultures and bypasses the save's own text gives.
#[test]
fn each_kind_of_megastructure_is_read_as_it_stands() {
    let session = late();
    let types = carried(&session);
    let kept = |id| keep_with(&session, id, &types).system;
    let on = |row: &SpecMegastructure| match &row.at {
        SpecMegastructurePlace::Body {
            body, body_flags, ..
        } => (*body, body_flags.clone()),
        at => panic!("{at:?}"),
    };

    // A Grand Archive and an Arc Furnace stand on one planet.
    let system = kept(296);
    let mut held = kinds(&system);
    held.sort_unstable();
    let four = [
        "dyson_swarm_3",
        "grand_archive_0",
        "hyper_relay",
        "orbital_arc_furnace_2",
    ];
    assert_eq!(held, four);
    let swarm = one(&system, "dyson_swarm_3");
    assert_eq!(on(swarm).0, SpecBody::Star);
    assert_eq!(swarm.culture.as_deref(), Some("toxoid_01"));
    assert_eq!(swarm.bypass, None);
    let furnace = on(one(&system, "orbital_arc_furnace_2"));
    assert_eq!(on(one(&system, "grand_archive_0")).0, furnace.0);
    assert!(
        furnace.1.contains(&"has_arc_furnace".to_owned()),
        "{furnace:?}"
    );
    let relay = one(&system, "hyper_relay");
    assert_eq!(relay.bypass, bypass("relay_bypass", true));
    assert!(matches!(relay.at, SpecMegastructurePlace::Free { .. }));

    let lgate = kept(5);
    let lgate = one(&lgate, "lgate_base");
    assert_eq!(lgate.bypass, bypass("lgate", false));
    let (x, y) = (21.2148, 21.2142);
    assert_eq!(lgate.at, SpecMegastructurePlace::Free { x, y });
    let gateway = kept(154);
    let gateway = one(&gateway, "gateway_ruined");
    assert_eq!(gateway.bypass, bypass("gateway", false));
    // The row has no culture of its own: it is drawn in its owner's.
    assert!(gateway.culture.is_some());

    let ruin = kept(136);
    let ruin = on(one(&ruin, "orbital_ring_ruined"));
    assert_eq!(ruin.1, ["ruined_orbital_ring_planet"]);
    // A row being upgraded is kept at the stage it has.
    assert_eq!(on(one(&kept(92), "dyson_gun_1")).0, SpecBody::Star);
}

/// The new relay and that of the system a lane leads to name each other, the gateway every other,
/// and the L-Gate none; what else is written is as it was, and one undo takes it all out.
#[test]
fn a_system_is_added_with_its_bypasses_joined() {
    let mut session = late().clone();
    let types = carried(&session);
    let near = 22;
    let spots = free_spots(&session, 3, 20.0);
    let lanes = [(LaneEnd::Held { system: near }, LaneEnd::New { index: 0 })];
    let mut kept = Vec::new();
    for (system, &at) in [5, 154, 296].into_iter().zip(&spots) {
        kept.push((keep_with(&session, system, &types).system, at));
    }
    let op = add_op_with(&session, kept.clone(), &lanes).expect("an op");
    let result = session.apply(op).expect("the add");
    let said = result.entry.description.to_string();
    assert!(said.contains("8 megastructures"), "{said}");
    let [first, second, third] = result.created.systems[..] else {
        panic!("three systems");
    };

    let of_kind = |system, kind: &str| {
        let ids = listed(&session, system, "bypasses").into_iter();
        let held: Vec<(u32, String)> = ids
            .map(|id| (id, bypass_row(&session, id)))
            .filter(|(_, row)| row.contains(&format!("type=\"{kind}\"")))
            .collect();
        let [one] = &held[..] else {
            panic!("one {kind} in {system}: {held:?}");
        };
        one.clone()
    };
    let (relay, row) = of_kind(first, "relay_bypass");
    let (old, joined) = of_kind(near, "relay_bypass");
    assert!(row.contains(&format!(" connections= {{ {old} }}")), "{row}");
    let names = |row: &str, id: u32| row.split_whitespace().any(|word| word == id.to_string());
    assert!(names(&joined, relay), "{joined}");
    let (_, lgate) = of_kind(first, "lgate");
    assert!(!lgate.contains("connections="), "{lgate}");
    let [(_, flags)] = system_lines(&session, first, ["flags"]);
    assert!(flags.expect("flags").contains("lgate="));
    let (gateway, _) = of_kind(second, "gateway");
    let (_, other) = of_kind(154, "gateway");
    assert!(names(&other, gateway), "{other}");
    // No lane leads to it.
    let (_, alone) = of_kind(third, "relay_bypass");
    assert!(!alone.contains("connections="), "{alone}");

    let star = bodies(&session, third)[0];
    let details = session.details().expect("details");
    let rows = &details.raw(third).expect("the system").megastructures;
    let swarm = rows.iter().find(|row| row.kind == "dyson_swarm_3");
    assert_eq!(swarm.expect("the swarm").planet, Some(star));
    assert!(rows.iter().all(|row| row.owner.is_none()));
    drop(details);

    session.undo().expect("undo");
    assert!(holds(&session, session.doc().original()), "undone at once");
}

/// The Shroud Seals of the late samples, whose build marks their system.
#[test]
fn a_modifier_a_megastructure_gave_its_system_comes_with_it() {
    let late_4_6 = Session::open(SAMPLE_4_6_LATE).expect("open 4.6-late");
    for (mut session, id) in [(late().clone(), 32), (late_4_6, 49)] {
        let mut types = carried(&session);
        let kept = keep_with(&session, id, &types);
        let modifier = "shroud_seal_modifier".to_owned();
        let days = None;
        let seal = one(&kept.system, "shroud_seal");
        assert_eq!(seal.system_modifiers, [TimedModifier { modifier, days }]);
        assert_eq!(left(&kept, LeftKind::SystemModifier), 0);
        let at = free_spots(&session, 1, 20.0)[0];
        let copy = add(&mut session, kept.system.clone(), at);
        let held = system_lines(&session, id, ["timed_modifier"]);
        assert!(held[0].1.is_some());
        assert_eq!(system_lines(&session, copy, ["timed_modifier"]), held);
        assert_eq!(keep_with(&session, copy, &types).left, []);

        types.0.remove("shroud_seal");
        let without = keep_with(&session, id, &types);
        assert_eq!(left(&without, LeftKind::Megastructure), 1);
        assert_eq!(left(&without, LeftKind::SystemModifier), 1);
    }
}

#[test]
fn a_megastructure_the_copy_cannot_have_is_counted() {
    let mut session = late();
    let types = carried(&session);
    let counted = |session: &Session, id| {
        let kept = keep_with(session, id, &types);
        let mut held = kinds(&kept.system);
        held.sort_unstable();
        (held.join(" "), left(&kept, LeftKind::Megastructure))
    };
    let bare = keep(&session, 296);
    assert_eq!(bare.system.megastructures, []);
    assert_eq!(left(&bare, LeftKind::Megastructure), 4);
    // Its quantum catapult stands for a bypass no add writes.
    let (held, stayed) = counted(&session, 489);
    assert!(!held.contains("quantum_catapult"), "{held}");
    assert_eq!(stayed, 1);

    // One on a body left behind: Pillath's last, a moon of a moon.
    let before = counted(&session, 313);
    let details = session.details().expect("details");
    let raw = details.raw(313).expect("Pillath");
    let body = raw.planets.last().expect("a moon").id;
    drop(details);
    let spec = NewMegastructure {
        kind: "dyson_swarm_1".to_owned(),
        at: NewMegastructurePlace::Body {
            body,
            body_flags: Vec::new(),
            star_only: false,
        },
        ..NewMegastructure::default()
    };
    let system = 313;
    session
        .apply(Op::AddMegastructure { system, spec })
        .expect("a row");
    assert_eq!(counted(&session, 313), (before.0, before.1 + 1));
    session.undo().expect("undo");
}

/// The ruined gateway of system 116, its bypass given a mod's type: the system is kept without it.
#[test]
fn a_gateway_of_a_mods_own_type_stays_behind() {
    let gateway = "type=\"gateway\"";
    let modded = open_edited_sample(SAMPLE_4_5, |text, _| {
        assert!(text.contains(gateway));
        *text = text.replace(gateway, "type=\"fx_gateway\"");
    });
    let kept = keep_with(&modded, 116, &carried(&modded));
    assert!(!kinds(&kept.system).contains(&"gateway_ruined"));
    assert_eq!(left(&kept, LeftKind::Megastructure), 1);
    let plain = open_4_5();
    let kept = keep_with(&plain, 116, &carried(&plain));
    let gateway = one(&kept.system, "gateway_ruined");
    assert_eq!(gateway.bypass, bypass("gateway", false));
    assert_eq!(left(&kept, LeftKind::Megastructure), 0);
}

/// A row beside its body keeps its own point, one named after nothing the copy has stays behind,
/// one with a name of its own keeps it, and star flags are kept for the types that come.
#[test]
fn a_row_keeps_its_own_point_and_the_flags_its_type_sets() {
    let mut session = open_4_5();
    let at = free_spots(&session, 1, 20.0)[0];
    let mut system = typed_system(PrimaryName::System);
    let beside = |kind: &str, flags: &[&str]| SpecMegastructure {
        kind: kind.to_owned(),
        name: None,
        at: SpecMegastructurePlace::Beside {
            body: SpecBody::Moon { of: 0, index: 0 },
            x: -12.5,
            y: 33.25,
            body_flags: flags.iter().map(|f| (*f).to_owned()).collect(),
        },
        culture: Some("mammalian_01".to_owned()),
        bypass: None,
        system_modifiers: Vec::new(),
    };
    system.flags = vec!["fx_built".to_owned(), "fx_event".to_owned()];
    // Two orbitals on a body, and a nebula's own modifier, which a file may ask for.
    let mut second = beside("fx_other", &["has_orbital"]);
    second.system_modifiers = vec![TimedModifier {
        modifier: "nebula_cloaking".to_owned(),
        days: None,
    }];
    let first = beside("fx_kind", &["has_megastructure", "has_orbital"]);
    system.megastructures = vec![first, second];
    let id = add(&mut session, system, at);
    let mut types = BodyMarks::default();
    let marks = types.0.entry("fx_kind".to_owned()).or_default();
    marks.flags = vec!["has_megastructure".to_owned()];
    marks.system_flags = vec!["fx_built".to_owned()];
    let kept = keep_with(&session, id, &types);
    assert_eq!(
        kept.system.megastructures,
        [beside("fx_kind", &["has_megastructure"])],
        "with the flag its own type leaves"
    );
    assert_eq!(kept.system.flags, ["fx_built"]);
    assert_eq!(left(&kept, LeftKind::Megastructure), 1);

    let mut named = |name: NameTemplate| {
        let spec = NewMegastructure {
            kind: "fx_kind".to_owned(),
            name: Some(name),
            ..NewMegastructure::default()
        };
        session
            .apply(Op::AddMegastructure { system: id, spec })
            .expect("a named row");
        keep_with(&session, id, &types)
    };
    let mut elsewhere = NameTemplate::plain("fx_format");
    elsewhere.variables.push(NameVariable {
        name: "fx_of".to_owned(),
        value: NameTemplate::plain("fx_elsewhere"),
    });
    let again = named(elsewhere);
    assert_eq!(again.system, kept.system);
    assert_eq!(left(&again, LeftKind::Megastructure), 2);
    let again = named(NameTemplate::plain("fx_name"));
    assert_eq!(left(&again, LeftKind::Megastructure), 2);
    let own = &again.system.megastructures[1].name;
    let key = BodyName::Fixed("fx_name".to_owned());
    assert_eq!(own, &Some(RowName::Own(key)));
}

/// A file may put on a planet what the game builds round a star, and says nothing of that.
#[test]
fn a_file_with_a_megastructure_on_the_wrong_kind_of_body_is_added() {
    let mut session = open_4_5();
    let at = free_spots(&session, 1, 20.0)[0];
    let system = typed_system(PrimaryName::System);
    let bare = add_op(&session, [(system.clone(), at)]).expect("an op");
    let names: Vec<&str> = match &bare {
        Op::Batch { ops, .. } => ops.iter().map(Op::name).collect(),
        op => vec![op.name()],
    };
    assert!(!names.contains(&"AddMegastructure"), "{names:?}");

    let original = current(&session);
    let mut saved = SavedSystem::new(system, "v4.5", "2026-12-30".to_owned(), [].into());
    assert_eq!(saved.system.planets[0].kind, BodyKind::Planet);
    saved.system.megastructures = vec![SpecMegastructure {
        kind: "dyson_swarm_1".to_owned(),
        name: None,
        at: SpecMegastructurePlace::Body {
            body: SpecBody::Planet { index: 0 },
            body_flags: Vec::new(),
            star_only: true,
        },
        culture: None,
        bypass: None,
        system_modifiers: Vec::new(),
    }];
    let read = SavedSystem::from_json(saved.to_json().as_bytes()).expect("read");
    add(&mut session, read.system, at);
    session.undo().expect("undo");
    assert_eq!(current(&session), original);
}
