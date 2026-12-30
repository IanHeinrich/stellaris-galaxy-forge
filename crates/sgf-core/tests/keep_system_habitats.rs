//! The habitats of a kept system and the orbitals on its bodies: each as it is added again against
//! the entry it was read from, what it is named after, what is refused, and undo.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{LazyLock, Mutex, MutexGuard};

use sgf_core::cst;
use sgf_core::entity::EntityKind;
use sgf_core::ops::{BodyName, NamedAfter, NewModifier, Op, SpecBody};
use sgf_core::saved_system::LeftKind;
use sgf_core::session::Session;

use crate::common;
use common::diff::consistent_step;
use common::kept::{add, add_op, bodies, carried, entry, keep, keep_with, left, system_lines};
use common::{SAMPLE_4_5_LATE, entity_text, free_spots, from_text, holds, text};

static LATE_4_5: LazyLock<Mutex<Session>> =
    LazyLock::new(|| Mutex::new(Session::open(SAMPLE_4_5_LATE).expect("open 4.5-late")));

/// Khor, whose habitat 16783514 round planet 298 has no colony.
const KHOR: u32 = 233;

fn late() -> MutexGuard<'static, Session> {
    LATE_4_5.lock().unwrap_or_else(|e| e.into_inner())
}

/// The save of `session` with its one entry `held` written as `edited`.
fn with(session: &Session, held: &str, edited: &str) -> Session {
    let save = text(session);
    assert_eq!(save.matches(held).count(), 1);
    from_text(save.replace(held, edited), session.doc().meta().to_vec())
}

/// Each key of an entry with its values, on one line.
fn lines(session: &Session, kind: EntityKind, id: u32) -> BTreeMap<String, Vec<String>> {
    let text = entity_text(session, kind, id);
    let src = text.as_bytes();
    let root = cst::parse(src, 0).expect("the entry parses");
    let mut held: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in root.children()[0].children() {
        let value = std::str::from_utf8(line.value_span().slice(src)).expect("utf-8");
        let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
        let key = line.key_str(src).expect("a key").to_owned();
        held.entry(key).or_default().push(value);
    }
    held
}

/// The keys only `held` has, only `written` has, and those with another value.
fn differ(
    held: &BTreeMap<String, Vec<String>>,
    written: &BTreeMap<String, Vec<String>>,
    into: &mut [BTreeSet<String>; 3],
) {
    for (key, value) in held {
        match written.get(key) {
            None => into[0].insert(key.clone()),
            Some(other) if other != value => into[2].insert(key.clone()),
            Some(_) => continue,
        };
    }
    let more = written.keys().filter(|key| !held.contains_key(*key));
    into[1].extend(more.cloned());
}

fn habitats(session: &Session, system: u32) -> Vec<u32> {
    let all = bodies(session, system).into_iter();
    all.filter(|&id| entry(session, id).class == "pc_habitat")
        .collect()
}

/// The orbitals of system `system` as (point, type, id), in order.
fn orbitals(session: &Session, system: u32) -> Vec<(String, String, u32)> {
    let details = session.details().expect("details");
    let raw = details.raw(system).expect("the system");
    let rows = raw.megastructures.iter();
    let mut held: Vec<_> = rows
        .filter(|row| row.kind.ends_with("_orbital"))
        .map(|row| (format!("{:?}", row.at), row.kind.clone(), row.id))
        .collect();
    held.sort();
    held
}

fn listed(keys: &[&str]) -> BTreeSet<String> {
    keys.iter().map(|key| (*key).to_owned()).collect()
}

/// Each written entry against the one it was read from, key by key: habitats round a star with 7
/// or 8 orbitals, one round a planet, one with deposits and the one no colony has named.
#[test]
fn a_habitat_and_its_orbitals_are_written_as_they_were() {
    let mut session = late().clone();
    let types = carried(&session);
    let spots = free_spots(&session, 5, 20.0);
    let mut habitat: [BTreeSet<String>; 3] = Default::default();
    let mut orbital: [BTreeSet<String>; 3] = Default::default();
    let systems = [(43, 8), (193, 7), (61, 7), (211, 4), (KHOR, 0)];
    let mut hosts = Vec::new();
    for ((system, rows), at) in systems.into_iter().zip(spots) {
        let kept = keep_with(&session, system, &types);
        assert_eq!(kept.system.habitats.len(), 1, "system {system}");
        hosts.push(kept.system.habitats[0].host);
        assert_eq!(left(&kept, LeftKind::Habitat), 0, "system {system}");
        assert_eq!(left(&kept, LeftKind::Megastructure), 0, "system {system}");
        let copy = add(&mut session, kept.system.clone(), at);

        let (held, written) = (habitats(&session, system), habitats(&session, copy));
        assert_eq!(written.len(), 1, "system {system}");
        for (held, written) in held.into_iter().zip(written) {
            let of = |id| lines(&session, EntityKind::Planet, id);
            differ(&of(held), &of(written), &mut habitat);
            let (held, copied) = (entry(&session, held), entry(&session, written));
            assert_eq!(held.at, copied.at, "system {system}");
            assert_eq!(held.deposits, copied.deposits, "system {system}");
            let host = copied.moon_of.expect("a host");
            let host = entity_text(&session, EntityKind::Planet, host);
            assert!(host.contains(&format!("habitat{written}=")), "{host}");
        }
        let [(_, flags)] = system_lines(&session, copy, ["flags"]);
        assert!(flags.expect("flags").contains("has_habitat="));

        let (held, written) = (orbitals(&session, system), orbitals(&session, copy));
        assert_eq!((held.len(), written.len()), (rows, rows), "system {system}");
        for (held, written) in held.into_iter().zip(written) {
            assert_eq!((&held.0, &held.1), (&written.0, &written.1));
            let of = |id| lines(&session, EntityKind::Megastructure, id);
            differ(&of(held.2), &of(written.2), &mut orbital);
            let row = of(written.2);
            let body = row["planet"][0].parse().expect("an id");
            let name = &entry(&session, body).name;
            assert!(row["name"][0].contains(name), "{name}: {row:?}");
            let body = entity_text(&session, EntityKind::Planet, body);
            assert_eq!(body.matches("has_orbital=").count(), 1, "{body}");
        }
        assert_eq!(
            keep_with(&session, copy, &types).left,
            [],
            "system {system}"
        );
    }
    assert_eq!(hosts[0], SpecBody::Star);
    assert!(matches!(hosts[3], SpecBody::Planet { .. }), "{hosts:?}");
    let [gone, more, other] = habitat;
    // The colony, its owner and what they did, and the queue the game builds when it loads.
    let colony = [
        "binary_flags",
        "build_queue",
        "colonize_date",
        "colony",
        "controller",
        "original_owner",
        "owner",
        "save_on_death",
    ];
    assert_eq!(gone, listed(&colony));
    assert_eq!(more, listed(&[]));
    // Ids of the save, the dates of the flags, the orbit as measured and the colony's flags.
    let ids = [
        "coordinate",
        "deposits",
        "flags",
        "moon_of",
        "orbit",
        "planet_orbitals",
    ];
    assert_eq!(other, listed(&ids));
    let [gone, more, other] = orbital;
    assert_eq!(gone, listed(&["owner"]));
    assert_eq!(more, listed(&[]));
    // The copy's name has the numerals and the asteroids' names its bodies have now.
    assert_eq!(other, listed(&["coordinate", "name", "planet"]));
}

/// Khor's habitat has no colony's name, so it takes that of the system it is added in, and another
/// round the same body stands where it is put, as does an orbital on it.
#[test]
fn habitats_round_one_body_stand_where_they_did() {
    let mut session = late().clone();
    let types = carried(&session);
    let at = free_spots(&session, 1, 20.0)[0];
    let mut system = keep_with(&session, KHOR, &types).system;
    let [habitat] = &system.habitats[..] else {
        panic!("one habitat: {:?}", system.habitats);
    };
    assert_eq!((habitat.host, &habitat.name), (SpecBody::Star, &None));
    let mut close = habitat.clone();
    close.angle += 20.0;
    system.habitats.push(close);
    let major = keep_with(&session, 43, &types).system;
    let mut rows = major.megastructures.into_iter();
    let star = rows.find(|row| row.at.body() == Some(SpecBody::Star));
    system
        .megastructures
        .push(star.expect("an orbital on the star"));
    system.name = BodyName::Typed("Emberfall".to_owned());
    let op = add_op(&session, [(system.clone(), at)]).expect("an op");
    let result = consistent_step(&mut session, "the add", op);
    let said = result.entry.description.to_string();
    assert!(said.contains("2 habitats"), "{said}");
    let copy = result.created.systems[0];
    for id in habitats(&session, copy) {
        let name = entry(&session, id).name;
        assert!(name.contains("\"HABITAT_PLANET_NAME\""), "{name}");
        assert!(name.contains("\"Emberfall\""), "{name}");
    }
    let again = keep_with(&session, copy, &types).system;
    assert_eq!(again.habitats.len(), 2);
    for (held, written) in system.habitats.iter().zip(&again.habitats) {
        assert!((held.angle - written.angle).abs() < 1e-3, "{written:?}");
        assert!((held.orbit - written.orbit).abs() < 1e-3, "{written:?}");
    }
    assert_eq!(orbitals(&session, copy).len(), 1);

    let remove = Op::RemoveSystem { system: copy };
    consistent_step(&mut session, "its removal", remove);
    assert!(holds(&session, session.doc().original()), "nothing left");
    session.undo().expect("undo");
    session.undo().expect("undo");
    assert!(holds(&session, session.doc().original()), "undone at once");
}

/// Its timed modifiers and planet features come with it, as a planet's do.
#[test]
fn a_habitat_keeps_its_modifiers() {
    let mut session = late().clone();
    let at = free_spots(&session, 1, 20.0)[0];
    let mut system = keep(&session, 274).system;
    let held = &mut system.habitats[0].modifiers;
    assert_eq!(
        held[..],
        [NewModifier::permanent("storm_hunkered_down_modifier")]
    );
    held.push(NewModifier {
        days: vec![360],
        feature: Some("pm_lamp".to_owned()),
        ..NewModifier::permanent("lamp")
    });
    let copy = add(&mut session, system.clone(), at);
    let again = keep(&session, copy).system;
    assert_eq!(again.habitats[0].modifiers, system.habitats[0].modifiers);
}

/// An orbital is named after what its name in the save holds: its body, whose name the add may
/// change, or its system. One with any other name stays behind unless its type is an orbital's,
/// whose body has been renamed.
#[test]
fn an_orbital_is_named_after_its_body_or_its_system() {
    let session = late();
    let types = carried(&session);
    let after = |session: &Session, system| -> Vec<NamedAfter> {
        let kept = keep_with(session, system, &types).system;
        let names = kept.megastructures.into_iter().filter_map(|row| row.name);
        names.map(|name| name.after).collect()
    };
    assert_eq!(after(&session, 43), [NamedAfter::Body; 8]);

    let row = orbitals(&session, 356)[0].2;
    let held = entity_text(&session, EntityKind::Megastructure, row);
    let [(_, name)] = system_lines(&session, 356, ["name"]);
    let name = name.expect("a name");
    let start = held.find("key=\"prevprev.GetName\"").expect("a variable");
    let from = start + held[start..].find("value=").expect("a value");
    let mut depth = 0;
    let open = from + held[from..].find('{').expect("a block");
    let len = held[open..].find(|c| {
        depth += i32::from(c == '{') - i32::from(c == '}');
        depth == 0
    });
    let end = open + len.expect("its end") + 1;
    let renamed = format!("{}{name}{}", &held[..open], &held[end..]);
    let other = with(&session, &held, &renamed);
    let names = after(&other, 356);
    let system = names.iter().filter(|after| **after == NamedAfter::System);
    assert_eq!((names.len(), system.count()), (5, 1));
}

/// One of a class or size the add refuses is counted, a colony on one that comes is a colony, and
/// the habitat comes without an install, which its orbitals need.
#[test]
fn a_habitat_the_copy_cannot_have_is_counted() {
    let session = late();
    let bare = keep(&session, 43);
    assert_eq!(bare.system.habitats.len(), 1);
    assert_eq!(left(&bare, LeftKind::Colony), 1);
    assert_eq!(left(&bare, LeftKind::Megastructure), 10);
    let id = habitats(&session, KHOR)[0];
    let held = entity_text(&session, EntityKind::Planet, id);
    let edits = [
        (
            "planet_class=\"pc_habitat\"",
            "planet_class=\"pc_fx_habitat\"",
        ),
        ("planet_size=6", "planet_size=0"),
    ];
    for (from, to) in edits {
        let other = with(&session, &held, &held.replace(from, to));
        let kept = keep(&other, KHOR);
        assert_eq!(kept.system.habitats, [], "{to}");
        assert_eq!(left(&kept, LeftKind::Habitat), 1, "{to}");
    }
}
