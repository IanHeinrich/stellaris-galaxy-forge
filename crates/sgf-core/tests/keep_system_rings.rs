//! The ring world of a kept system: each section and row as it is added again against the entry it
//! was read from, what the ring left on the system, what is counted, and undo.

use std::collections::BTreeSet;
use std::sync::{LazyLock, Mutex, MutexGuard};

use sgf_core::entity::EntityKind;
use sgf_core::ops::{
    BodyName, GivenName, KeptSection, NewModifier, NewRingWorld, Op, PrimaryName, RowName,
    ScriptVariable,
};
use sgf_core::saved_system::{KeptSystem, LeftKind};
use sgf_core::session::Session;

use crate::common;
use crate::keep_system::typed_system;
use common::diff::consistent_step;
use common::kept::{
    Entry, RING, add, add_op, bodies, carried, differ, entry, keep, keep_with, key_set, left,
    lines, system_lines, with_entry,
};
use common::{SAMPLE_4_5_LATE, entity_text, free_spots, holds, open_4_5};

static LATE_4_5: LazyLock<Mutex<Session>> =
    LazyLock::new(|| Mutex::new(Session::open(SAMPLE_4_5_LATE).expect("open 4.5-late")));

/// Three finished quadrants of a fallen empire's, with three colonies, and a ruined row.
const RINGED: u32 = 474;
/// A fallen empire's with a colony on a shattered section, two damaged ones and three ruined rows.
const SHATTERED: u32 = 537;
/// Its capital, in [`RINGED`].
const CAPITAL: u32 = 615;
/// A binary system of the 4.5 sample.
const TUZHIK: u32 = 5;

fn late() -> MutexGuard<'static, Session> {
    LATE_4_5.lock().unwrap_or_else(|e| e.into_inner())
}

fn sections(session: &Session, system: u32) -> Vec<u32> {
    let all = bodies(session, system).into_iter();
    all.filter(|&id| entry(session, id).class.contains("ring"))
        .collect()
}

/// The ring world rows of system `system` as (point, id), in order.
fn rows(session: &Session, system: u32) -> Vec<(String, u32)> {
    let details = session.details().expect("details");
    let raw = details.raw(system).expect("the system");
    let rows = raw.megastructures.iter();
    let mut held: Vec<_> = rows
        .filter(|row| row.kind.starts_with("ring_world"))
        .map(|row| (format!("{:?}", row.at), row.id))
        .collect();
    held.sort();
    held
}

/// Each written entry against the one it was read from, key by key.
#[test]
fn a_ring_worlds_sections_and_rows_are_written_as_they_were() {
    let mut session = late().clone();
    let types = carried(&session);
    let spots = free_spots(&session, 4, 20.0);
    let mut section: [BTreeSet<String>; 3] = Default::default();
    let mut row: [BTreeSet<String>; 3] = Default::default();
    let systems = [(RINGED, 9, 1), (SHATTERED, 3, 3), (390, 0, 4), (330, 2, 0)];
    for ((system, planets, structures), at) in systems.into_iter().zip(spots) {
        let kept = keep_with(&session, system, &types);
        assert_eq!(kept.system.sections.len(), planets, "system {system}");
        assert_eq!(left(&kept, LeftKind::RingSection), 0, "system {system}");
        assert_eq!(left(&kept, LeftKind::Megastructure), 0, "system {system}");
        let copy = add(&mut session, kept.system.clone(), at);

        let (held, written) = (sections(&session, system), sections(&session, copy));
        assert_eq!(written.len(), planets, "system {system}");
        for (held, written) in held.into_iter().zip(written) {
            let of = |id| lines(&session, EntityKind::Planet, id);
            differ(&of(held), &of(written), &mut section);
            let [held, copied] = [held, written].map(|id| entry(&session, id));
            let looks = |entry: &Entry| {
                let (class, at, name) = (&entry.class, &entry.at, &entry.name);
                (class.clone(), at.clone(), name.clone())
            };
            assert_eq!(looks(&held), looks(&copied), "system {system}");
        }

        let (held, written) = (rows(&session, system), rows(&session, copy));
        assert_eq!(
            (held.len(), written.len()),
            (structures, structures),
            "system {system}"
        );
        for ((stood, held), (stands, written)) in held.into_iter().zip(written) {
            assert_eq!(stood, stands, "system {system}");
            let of = |id| lines(&session, EntityKind::Megastructure, id);
            differ(&of(held), &of(written), &mut row);
        }
        assert_eq!(
            keep_with(&session, copy, &types).left,
            [],
            "system {system}"
        );
    }
    let [gone, more, other] = section;
    // The colony and its flags, its owner and what they did, who surveyed it, and the queue the
    // game builds when it loads.
    let colony = [
        "build_queue",
        "colonize_date",
        "colony",
        "controller",
        "flags",
        "orbital_defence",
        "original_owner",
        "owner",
        "surveyed_by",
    ];
    assert_eq!(gone, key_set(&colony));
    assert_eq!(more, key_set(&[]));
    // The system's id, the orbit as measured, and the bits of the survey and of a capital.
    let changed = ["binary_flags", "coordinate", "orbit"];
    assert_eq!(other, key_set(&changed));
    let [gone, more, other] = row;
    // No empire owns the copy, which is drawn in the culture its owner's was.
    assert_eq!(gone, key_set(&["owner"]));
    assert_eq!(more, key_set(&["graphical_culture"]));
    assert_eq!(other, key_set(&["coordinate"]));
}

/// What the game reads to go on with a ring, once it is kept, added and kept again.
#[test]
fn the_flags_a_ring_is_built_on_by_come_with_it() {
    let mut session = late().clone();
    let types = carried(&session);
    let spots = free_spots(&session, 2, 20.0);
    let ring = keep_with(&session, RINGED, &types).system;
    let mut made = typed_system(PrimaryName::System);
    made.sections = vec![ring.sections[0].clone()];
    let set = ["ring_world_built", "ring_section_1", "ring_section_3"];
    made.flags = set.map(str::to_owned).to_vec();
    for (system, flags, at) in [(ring, &set[..1], spots[0]), (made, &set[..], spots[1])] {
        assert_eq!(system.flags, flags);
        let copy = add(&mut session, system, at);
        let [(_, held)] = system_lines(&session, copy, ["flags"]);
        let held = held.expect("flags");
        for flag in flags {
            assert_eq!(held.matches(&format!("{flag}=")).count(), 1, "{held}");
        }
        assert_eq!(keep_with(&session, copy, &types).system.flags, flags);
    }
}

/// The flags and the variable a ring world sets come with it, those of the fallen empire do not,
/// and a system with no ring world keeps none of them.
#[test]
fn what_the_ring_left_on_its_system_comes_with_it() {
    let session = late();
    let system = entity_text(&session, EntityKind::System, RINGED);
    let flagged = system.replacen(
        "ring_world_built=62808000",
        "ring_world_built=62808000\n\t\t\tring_section_2=62808000",
        1,
    );
    let end = flagged.rfind("\n\t}").expect("its end");
    let more = "\n\t\tvariables=\n\t\t{\n\t\t\tother=1\n\t\t\tring_segments=3\n\t\t}";
    let counted = format!("{}{more}{}", &flagged[..end], &flagged[end..]);
    let mut session = with_entry(&session, &system, &counted);
    let types = carried(&session);
    let kept = keep_with(&session, RINGED, &types).system;
    assert_eq!(kept.flags, ["ring_world_built", "ring_section_2"]);
    let segments = |value| ScriptVariable {
        name: "ring_segments".to_owned(),
        value,
    };
    assert_eq!(kept.variables, [segments(3.0)]);

    let at = free_spots(&session, 2, 20.0);
    let copy = add(&mut session, kept.clone(), at[0]);
    let written = system_lines(&session, copy, ["flags", "variables"]);
    let [flags, variables] = written.map(|(_, line)| line.expect("a line"));
    assert!(flags.contains("ring_section_2="), "{flags}");
    assert_eq!(variables, "{ ring_segments=3 }");

    let bare = KeptSystem {
        sections: Vec::new(),
        megastructures: Vec::new(),
        ..kept
    };
    let bare = add(&mut session, bare, at[1]);
    let again = keep_with(&session, bare, &types).system;
    assert_eq!((again.flags, again.variables), (Vec::new(), Vec::new()));
}

/// All a section can have, on two of them so that both take deposits, in a system whose ring is
/// said once; removing the system and undoing leave nothing.
#[test]
fn a_section_keeps_all_that_is_its_own() {
    let mut session = late().clone();
    let types = carried(&session);
    let at = free_spots(&session, 1, 20.0)[0];
    let mut system = keep_with(&session, SHATTERED, &types).system;
    for (section, fixed) in system.sections.iter_mut().zip([true, false]) {
        section.size = 17;
        section.name = Some(GivenName {
            name: BodyName::Typed("New Rim".to_owned()),
            fixed,
        });
        section.entity = 2;
        section.entity_name = Some("mammalian_01_ringworld_tech_entity_01_entity".to_owned());
        section.picture = Some("pc_ringworld".to_owned());
        section.prevent_anomaly = !fixed;
        section.ring = fixed;
        section.megastructure_icon = fixed;
        section.flags = vec!["megastructure".to_owned()];
        section.deposits = vec!["d_minerals_3".to_owned(), "d_energy_5".to_owned()];
        section.modifiers = vec![NewModifier {
            days: vec![360],
            feature: Some("pm_lamp".to_owned()),
            ..NewModifier::permanent("lamp")
        }];
    }
    system.sections[2].name = None;
    let op = add_op(&session, [(system.clone(), at)]).expect("an op");
    let result = consistent_step(&mut session, "the add", op);
    let said = result.entry.description.to_string();
    assert!(said.contains("1 ring world"), "{said}");
    assert!(!said.contains("megastructure"), "{said}");

    let copy = result.created.systems[0];
    let written = sections(&session, copy);
    let first = entry(&session, written[0]);
    // A fixed name, the icon, a ring, and the bit beside any. The bit of a model, 2, is for one a
    // layout sets; a build's effect sets none.
    assert_eq!(first.flags, 1 + 16 + 64 + RING);
    let model = first.entity_name.as_deref();
    assert_eq!(model, system.sections[0].entity_name.as_deref());
    assert_eq!(first.deposits, ["d_minerals_3", "d_energy_5"]);
    assert_eq!(entry(&session, written[1]).deposits, first.deposits);
    let last = entry(&session, written[2]);
    assert_eq!(last.name, "{ key=\"NAME_Ring_Section\" }");

    let mut again = keep_with(&session, copy, &types).system.sections;
    let plain = GivenName::fixed("NAME_Ring_Section");
    assert_eq!(again[2].name.take(), Some(plain));
    for (held, written) in system.sections.iter().zip(&mut again) {
        assert!((held.orbit - written.orbit).abs() < 1e-3, "{written:?}");
        assert!((held.angle - written.angle).abs() < 1e-3, "{written:?}");
        (written.orbit, written.angle) = (held.orbit, held.angle);
        assert_eq!(written, held);
    }

    let remove = Op::RemoveSystem { system: copy };
    consistent_step(&mut session, "its removal", remove);
    assert!(holds(&session, session.doc().original()), "nothing left");
    session.undo().expect("undo");
    session.undo().expect("undo");
    assert!(holds(&session, session.doc().original()), "undone at once");
}

/// A frame has a name of its own, `NAME_Ring_Section_A`.
#[test]
fn a_frame_keeps_its_name() {
    let mut session = late().clone();
    let types = carried(&session);
    let row = rows(&session, 390)[0].1;
    let held = entity_text(&session, EntityKind::Megastructure, row);
    let name = "\n\t\tname=\n\t\t{\n\t\t\tkey=\"NAME_Ring_Section_A\"\n\t\t}";
    let open = held.find('{').expect("a block") + 1;
    let named = format!("{}{name}{}", &held[..open], &held[open..]);
    session = with_entry(&session, &held, &named);
    let kept = keep_with(&session, 390, &types);
    assert_eq!(left(&kept, LeftKind::Megastructure), 0);
    let names = |system: &KeptSystem| -> Vec<RowName> {
        let rows = system.megastructures.iter();
        rows.filter_map(|row| row.name.clone()).collect()
    };
    let key = BodyName::Fixed("NAME_Ring_Section_A".to_owned());
    assert_eq!(names(&kept.system), [RowName::Own(key)]);
    let at = free_spots(&session, 1, 20.0)[0];
    let copy = add(&mut session, kept.system.clone(), at);
    let again = keep_with(&session, copy, &types).system;
    assert_eq!(names(&again), names(&kept.system));
}

/// A colony on a section that comes is a colony, a section no add writes is counted, and so is
/// what orbits one. The sections come without an install, which the rows need.
#[test]
fn what_of_a_ring_the_copy_cannot_have_is_counted() {
    let session = late();
    let bare = keep(&session, RINGED);
    assert_eq!(bare.system.sections.len(), 9);
    assert_eq!(bare.system.flags, [""; 0]);
    assert_eq!(left(&bare, LeftKind::Colony), 3);
    assert_eq!(left(&bare, LeftKind::Starbase), 4);
    assert_eq!(left(&bare, LeftKind::Megastructure), 1);
    let flags = |system: &KeptSystem| -> usize {
        let sections = system.sections.iter();
        sections.map(|section| section.flags.len()).sum()
    };
    assert_eq!(flags(&bare.system), 0, "none of a fallen empire's");

    let held = entity_text(&session, EntityKind::Planet, CAPITAL);
    let edits = [
        ("planet_size=", "planet_size=0"),
        (
            "planet_class=\"pc_ringworld_",
            "planet_class=\"pc_ringworld_}",
        ),
    ];
    for (from, to) in edits {
        let other = with_entry(&session, &held, &held.replacen(from, to, 1));
        let Ok(kept) = common::kept::try_keep(&other, RINGED, &Default::default()) else {
            panic!("{to}");
        };
        let counted = left(&kept, LeftKind::RingSection);
        assert_eq!(kept.system.sections.len() as u32 + counted, 9, "{to}");
    }

    // A section made to orbit another.
    let line = "\n\t\t\torbit=";
    let orbiting = held.replacen(line, &format!("\n\t\t\tmoon_of=613{line}"), 1);
    let other = with_entry(&session, &held, &orbiting);
    let kept = keep(&other, RINGED);
    assert_eq!(left(&kept, LeftKind::RingSection), 1);
    assert_eq!(kept.system.sections.len(), 8);

    // A planet of another class there is left out with the section it orbits.
    let class = entry(&session, CAPITAL).class;
    let planet = orbiting.replacen(&class, "pc_barren", 1);
    let other = with_entry(&session, &held, &planet);
    let kept = keep(&other, RINGED);
    assert_eq!(left(&kept, LeftKind::Body), 1);
    assert_eq!(kept.system.planets, []);
}

/// The op takes sections alone whatever star the system has, and refuses a ring of nothing.
#[test]
fn sections_alone_need_no_single_star() {
    let mut session = open_4_5();
    let section = |angle: f64, class: &str| KeptSection {
        class: class.to_owned(),
        size: 10,
        orbit: 300.0,
        angle,
        ..KeptSection::default()
    };
    let add = |sections: Vec<KeptSection>| Op::AddRingWorld {
        system: TUZHIK,
        owner: None,
        ring: NewRingWorld {
            sections,
            ..NewRingWorld::default()
        },
    };
    let before = bodies(&session, TUZHIK).len();
    let two = vec![
        section(0.0, "pc_ringworld_seam"),
        section(30.0, "pc_shattered_ring_habitable"),
    ];
    let result = consistent_step(&mut session, "the sections", add(two));
    let said = result.entry.description.to_string();
    assert!(said.contains("2 ring world sections"), "{said}");
    assert_eq!(result.created.planets.len(), 2);
    assert_eq!(bodies(&session, TUZHIK).len(), before + 2);
    let mut sizeless = section(0.0, "pc_ringworld_seam");
    sizeless.size = 0;
    let refused = [
        (Vec::new(), "it has no quadrants"),
        (vec![sizeless], "size can't be zero"),
        (
            vec![section(0.0, "pc_barren")],
            "not a ring world section's class",
        ),
    ];
    for (sections, why) in refused {
        let error = session.apply(add(sections)).expect_err(why).to_string();
        assert!(error.contains(why), "{error}");
    }
}
