//! Every system of a save kept and added back to it, on the 4.4, the late 4.5 and the late 4.6
//! sample: its megastructures, each copied body's entry against the entry it was read from, what a
//! copy lacks, a copy kept again, and undo.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::iter;
use std::mem::take;

use sgf_core::entity::EntityKind;
use sgf_core::ops::{BULK_ADD_CAP, BodySpec};
use sgf_core::projections::geometry::STORED_ORBIT_SLACK;
use sgf_core::saved_system::{FORMAT, Kept, KeptSystem, LeftKind, SavedSystem};
use sgf_core::session::Session;

use crate::common;
use common::kept::{
    Entry, FIXED_NAME, ICON, MOON, PREVENT_ANOMALY, RING, add_op, bodies, carried, differ, entry,
    keep_with, key_set, left, lines, system_lines,
};
use common::{SAMPLE, SAMPLE_4_5_LATE, SAMPLE_4_6_LATE, free_spots, holds};

/// The keys an entry has and its copy lacks, in each of the three samples.
const NOT_CARRIED: &[&str] = &[
    // Who lives on it, and what they hold there.
    "colony",
    "colonize_date",
    "owner",
    "original_owner",
    "controller",
    "orbital_defence",
    "shipclass_orbital_station",
    // Who surveyed it.
    "surveyed_by",
    // The game makes a body its own when it loads.
    "build_queue",
    // What the save's events left on it, and what an empire's start gave it. The flags a ring
    // world's build sets are kept.
    "flags",
    "save_on_death",
    // The sky its layout gives it, as Sol's does its planets.
    "atmosphere_color",
    "atmosphere_intensity",
    "atmosphere_width",
    // Bits of play alone: that it was surveyed, and that it is a capital. The ring, moon, fixed
    // name, prevent anomaly and megastructure icon bits are compared.
    "binary_flags",
];

/// The keys a system has and its copy lacks, in any of the samples.
const NOT_OF_SYSTEM: &[&str] = &[
    // The add lays lanes of its own, and a wormhole, counted, or a relay leads elsewhere.
    "hyperlane",
    "natural_wormholes",
    "bypasses",
    "has_access_to_relay_network",
    // Counted as fleets, colonies and system modifiers.
    "fleet_presence",
    "colonies",
    "ship_colonies",
    "timed_modifier",
    // Who held it, claims it or bars the way.
    "claims",
    "previous_owner",
    "ideology",
    "inhibitor_owners",
    "ftl_inhibitor_presence",
    "aura_presence",
    // Who has seen it.
    "discovery",
    // What play brought over it.
    "storm_influence_fields",
    "psionic_aura",
    // The neighbour whose layout rolled it.
    "init_parent",
    // The marks of the save's events: only what its layout, a megastructure or a ring world sets is
    // kept.
    "flags",
    "variables",
    // Debris and the like, and astral rifts, which no add writes. Nothing counts them.
    "ambient_object",
    "astral_rifts",
];

/// The keys a megastructure has and its copy lacks, in any of the samples.
const NOT_OF_ROW: &[&str] = &[
    // No empire owns the copy, which is drawn as its owner's was.
    "owner",
    // It stands at the stage it has reached, without the work on the next.
    "upgrade",
    // What its owner runs on it.
    "modules",
    "overclock_type",
    "save_on_death",
];

/// How a copy may differ from its original in one sample.
struct Expected {
    path: &'static str,
    /// How many bodies are written with the distance to their point as their orbit, because the
    /// orbit the save stores is more than [`STORED_ORBIT_SLACK`] off it.
    drawn: usize,
    /// How many more have it as their orbit because the stored one, though that near, gives other
    /// coordinates.
    rounded: usize,
    /// The bodies whose bits differ, with the bits.
    bits: &'static [(u32, u32)],
    /// The bodies with another numeral or letter than their original's.
    renumbered: &'static [&'static [u32]],
    /// How many more are numbered after what their parent is called now, where the save still has
    /// what it was called when they were named.
    parent_renamed: usize,
    /// How many copies are wider than their original, whose stored radius is less than its own
    /// bodies need, so the add keeps the one it works out.
    radii: usize,
    /// The bodies and megastructures no copy has, by what they are left out as.
    left: [(LeftKind, u32); 4],
    /// The keys its copies lack besides [`NOT_CARRIED`].
    lacks: &'static [&'static str],
}

fn sorted(entry: &Entry) -> BTreeSet<&str> {
    entry.features.iter().map(String::as_str).collect()
}

/// Take the orbit and angle of every body off `system`, in its order, its habitats and ring world
/// last.
fn orbits(system: &mut KeptSystem) -> Vec<(f64, f64)> {
    fn of(body: &mut BodySpec, orbits: &mut Vec<(f64, f64)>) {
        orbits.push((take(&mut body.orbit), take(&mut body.angle)));
        body.moons.iter_mut().for_each(|moon| of(moon, orbits));
    }
    let mut orbits = Vec::new();
    let bodies = iter::once(&mut system.star).chain(&mut system.planets);
    bodies.for_each(|body| of(body, &mut orbits));
    for habitat in &mut system.habitats {
        orbits.push((take(&mut habitat.orbit), take(&mut habitat.angle)));
    }
    for section in &mut system.sections {
        orbits.push((take(&mut section.orbit), take(&mut section.angle)));
    }
    orbits
}

/// Whether both put a body on one point, but for the rounding of what the save holds.
fn meet(&(a, at_a): &(f64, f64), &(b, at_b): &(f64, f64)) -> bool {
    let point = |orbit: f64, angle: f64| {
        let (sin, cos) = angle.to_radians().sin_cos();
        (orbit * cos, orbit * sin)
    };
    let (a, b) = (point(a, at_a), point(b, at_b));
    (a.0 - b.0).hypot(a.1 - b.1) < 1e-4
}

fn every_system_is_kept_and_added_back(expected: &Expected) {
    let mut session = Session::open(expected.path).expect("open the sample");
    let opened: Vec<u32> = session.graph().systems.keys().copied().collect();
    let types = carried(&session);
    let keep = |session: &Session, id| keep_with(session, id, &types);
    let kept: Vec<(u32, Kept)> = opened.iter().map(|&id| (id, keep(&session, id))).collect();
    let spots = free_spots(&session, kept.len(), 8.0);

    let mut copies = Vec::new();
    for batch in kept
        .iter()
        .zip(spots)
        .collect::<Vec<_>>()
        .chunks(BULK_ADD_CAP)
    {
        let systems = batch
            .iter()
            .map(|((_, kept), at)| (kept.system.clone(), *at));
        let op = add_op(&session, systems).expect("an op");
        copies.extend(session.apply(op).expect("the adds").created.systems);
    }

    let (mut drawn, mut rounded) = (0, 0);
    let mut bits = Vec::new();
    let mut renumbered = Vec::new();
    let (mut parent_renamed, mut radii) = (0, 0);
    let mut lacks = BTreeSet::new();
    let mut of_system: [BTreeSet<String>; 3] = Default::default();
    let mut of_row: [BTreeSet<String>; 3] = Default::default();
    let mut missing: BTreeMap<LeftKind, u32> = BTreeMap::new();
    for ((id, kept), &copy) in kept.iter().zip(&copies) {
        for kind in expected.left.map(|(kind, _)| kind) {
            *missing.entry(kind).or_default() += left(kept, kind);
        }
        let mut originals: Vec<(u32, Entry)> = bodies(&session, *id)
            .into_iter()
            .map(|body| (body, entry(&session, body)))
            .collect();
        let alike = ["name", "star_class", "initializer", "asteroid_belts"];
        assert_eq!(
            system_lines(&session, *id, alike),
            system_lines(&session, copy, alike),
            "system {id}"
        );
        let [held, written] = [*id, copy].map(|system| {
            system_lines(&session, system, ["inner_radius", "outer_radius"])
                .map(|(_, radius)| radius.expect("a radius").parse::<f64>().expect("a number"))
        });
        let apart = [0, 1].map(|i| (held[i] - written[i]).abs());
        assert!((apart[0] - apart[1]).abs() < 1e-3, "system {id}: {apart:?}");
        assert!(
            held[0] <= written[0] + 1e-3,
            "system {id}: {held:?} {written:?}"
        );
        let wider = apart[0] > 1e-3;
        radii += usize::from(wider);
        let whole = |id| lines(&session, EntityKind::System, id);
        differ(&whole(*id), &whole(copy), &mut of_system);
        // The copy of each original, and what each copy orbits beside what its original does.
        let mut copy_of: HashMap<u32, u32> = HashMap::new();
        let mut parents = Vec::new();
        for body in bodies(&session, copy) {
            let written = entry(&session, body);
            let at = originals
                .iter()
                .position(|(_, held)| {
                    (&held.class, &held.size, &held.at)
                        == (&written.class, &written.size, &written.at)
                })
                .unwrap_or_else(|| panic!("system {id}: no original of {written:?}"));
            let (original, held) = originals.remove(at);
            assert_eq!(held.entity, written.entity, "{original}");
            assert_eq!(held.entity_name, written.entity_name, "{original}");
            assert_eq!(held.picture, written.picture, "{original}");
            assert_eq!(held.deposits, written.deposits, "{original}");
            // A spec pairs a feature with the modifier it names, which can reorder the lines.
            assert_eq!(sorted(&held), sorted(&written), "{original}");
            assert_eq!(held.timed, written.timed, "{original}");
            copy_of.insert(original, body);
            parents.push((original, held.moon_of, written.moon_of));
            // The add takes an asteroid's name out of the save's pool.
            if held.name_key != "ASTEROID_NAME_FORMAT" && held.name != written.name {
                assert!(
                    held.numeral.is_some() && written.numeral.is_some(),
                    "{original}: {} is now {}",
                    held.name,
                    written.name
                );
                match (&held.name_key, &held.numeral) == (&written.name_key, &written.numeral) {
                    true => parent_renamed += 1,
                    false => renumbered.push(original),
                }
            }
            let number = |orbit: &str| orbit.parse::<f64>().expect("a number");
            let apart = (number(&held.orbit) - number(&written.orbit)).abs();
            drawn += usize::from(apart > STORED_ORBIT_SLACK);
            rounded += usize::from(apart > 0.0 && apart <= STORED_ORBIT_SLACK);
            let compared = RING | MOON | FIXED_NAME | PREVENT_ANOMALY | ICON;
            let differ = (held.flags ^ written.flags) & compared;
            if differ != 0 {
                bits.push((original, differ));
            }
            lacks.extend(held.keys.difference(&written.keys).cloned());
        }
        for (original, held, written) in parents {
            // A parent the system does not list is one the save no longer has.
            let expected = held.and_then(|parent| copy_of.get(&parent).copied());
            assert_eq!(written, expected, "what the copy of {original} orbits");
        }
        let rows = |system: u32| {
            let details = session.details().expect("details");
            let raw = details.raw(system).expect("the system");
            raw.megastructures.clone()
        };
        let mut held = rows(*id);
        for written in rows(copy) {
            assert_eq!(written.owner, None, "system {id}");
            let same = held.iter().position(|row| {
                let on = row.planet.and_then(|planet| copy_of.get(&planet).copied());
                (&row.kind, row.at, on, &row.culture)
                    == (&written.kind, written.at, written.planet, &written.culture)
            });
            let same = same.unwrap_or_else(|| panic!("system {id}: no original of {written:?}"));
            let row = |id| lines(&session, EntityKind::Megastructure, id);
            differ(&row(held.remove(same).id), &row(written.id), &mut of_row);
        }
        let stayed = left(kept, LeftKind::Megastructure);
        assert_eq!(held.len() as u32, stayed, "system {id}: {held:?}");
        let left_out: u32 = kept
            .left
            .iter()
            .filter(|l| {
                matches!(
                    l.kind,
                    LeftKind::RingSection | LeftKind::Habitat | LeftKind::Body
                )
            })
            .map(|l| l.count)
            .sum();
        assert_eq!(originals.len() as u32, left_out, "system {id}");

        let file = SavedSystem {
            format: FORMAT,
            app: String::new(),
            game: String::new(),
            saved: "2026-12-27".to_owned(),
            mods: BTreeMap::new(),
            system: kept.system.clone(),
        };
        let read = SavedSystem::from_json(file.to_json().as_bytes());
        assert_eq!(read.as_ref(), Ok(&file), "system {id}");

        let again = keep(&session, copy);
        assert_eq!(again.left, [], "system {id}");
        let (mut again, mut first) = (again.system, kept.system.clone());
        if wider {
            again.inner_radius = first.inner_radius;
        }
        // Relays are written last.
        for system in [&mut again, &mut first] {
            (system.megastructures).sort_by_key(|row| (row.kind.clone(), format!("{:?}", row.at)));
        }
        let (points, held) = (orbits(&mut again), orbits(&mut first));
        assert_eq!(again, first, "system {id}");
        let stand = points.iter().zip(&held).all(|(a, b)| meet(a, b));
        assert!(stand, "system {id}: {points:?} {held:?}");
    }
    for (entry, lacked, explained) in [
        ("system", &of_system, NOT_OF_SYSTEM),
        ("megastructure", &of_row, NOT_OF_ROW),
    ] {
        let lost = lacked[0].iter();
        let lost: Vec<&String> = lost
            .filter(|key| !explained.contains(&key.as_str()))
            .collect();
        assert!(lost.is_empty(), "{}: {entry} {lost:?}", expected.path);
    }
    // A row drawn in its owner's culture is written with it.
    let more = key_set(&["graphical_culture"]);
    assert_eq!((&of_system[1], &of_row[1]), (&BTreeSet::new(), &more));
    assert_eq!(drawn, expected.drawn, "{}: drawn", expected.path);
    assert_eq!(rounded, expected.rounded, "{}: rounded", expected.path);
    bits.sort_unstable();
    let mut known = expected.bits.to_vec();
    known.sort_unstable();
    assert_eq!(bits, known, "{}: bits", expected.path);
    renumbered.sort_unstable();
    let mut known = expected.renumbered.concat();
    known.sort_unstable();
    assert_eq!(
        (renumbered, parent_renamed, radii),
        (known, expected.parent_renamed, expected.radii),
        "{}: names and radii",
        expected.path
    );
    assert_eq!(missing, BTreeMap::from(expected.left), "{}", expected.path);
    let lacks: BTreeSet<&str> = lacks.iter().map(String::as_str).collect();
    let listed: BTreeSet<&str> = NOT_CARRIED.iter().chain(expected.lacks).copied().collect();
    assert_eq!(lacks, listed, "{}", expected.path);

    while session.undo().expect("undo").is_some() {}
    assert!(holds(&session, session.doc().original()), "undone");
}

#[test]
fn every_system_of_the_4_4_sample() {
    every_system_is_kept_and_added_back(&Expected {
        path: SAMPLE,
        // With its 22 ring world sections, which the game spawns a little past their orbit.
        drawn: 5958,
        rounded: 1718,
        bits: &[],
        renumbered: &[
            // The first planet of an empire's start has a fixed name and took a numeral all the
            // same, and here the moons are lettered from one planet on to the next.
            &[
                149, 150, 151, 155, 158, 162, 163, 164, 165, 168, 169, 170, 171, 172, 173,
            ],
            // Another planet with a fixed name that took the first numeral.
            &[1400, 1401, 1402],
        ],
        parent_renamed: 10,
        radii: 80,
        left: [
            (LeftKind::RingSection, 0),
            (LeftKind::Habitat, 0),
            (LeftKind::Body, 0),
            (LeftKind::Megastructure, 0),
        ],
        lacks: &[
            // An event waiting on it.
            "delayed_event",
        ],
    });
}

#[test]
fn every_system_of_the_late_4_5_sample() {
    every_system_is_kept_and_added_back(&Expected {
        path: SAMPLE_4_5_LATE,
        // With its 14 ring world sections.
        drawn: 4424,
        // With its 29 habitats.
        rounded: 1326,
        bits: &[
            // A moon the save has without the bit.
            (1268, MOON),
        ],
        renumbered: &[
            // As in the 4.4 sample: an empire's start, and the letters of its moons.
            &[29, 30, 31, 32, 44],
            // The planets of a hive's three stars, lettered as moons.
            &[547, 549, 550, 554, 556, 557, 561, 563, 564],
            // Past a planet that had a fixed name until a colony gave it another without the bit.
            &[522, 525, 1221, 1228],
        ],
        parent_renamed: 42,
        radii: 20,
        left: [
            (LeftKind::RingSection, 0),
            (LeftKind::Habitat, 0),
            // Moons of moons, and what orbits those.
            (LeftKind::Body, 18),
            // Quantum catapults, whose bypass no add writes.
            (LeftKind::Megastructure, 3),
        ],
        lacks: &[
            // The quantum catapult on it.
            "megastructure",
            // Its one moon is among the bodies left behind.
            "moons",
            // An event waiting on it.
            "delayed_event",
            // What the save's events counted on it.
            "variables",
            // Who terraformed it, and the class it is still drawn as.
            "terraformed_by",
            "entity_planet_class",
            // A war over it.
            "ground_support_stance",
            "orbital_bombardment_damage_armies",
            "orbital_bombardment_damage_pops",
            "orbital_devastation",
        ],
    });
}

#[test]
fn every_system_of_the_late_4_6_sample() {
    every_system_is_kept_and_added_back(&Expected {
        path: SAMPLE_4_6_LATE,
        // With its 14 ring world sections.
        drawn: 4168,
        rounded: 1271,
        bits: &[
            // Moons whose planet the save no longer has, which stand about the centre.
            (58, MOON),
            (59, MOON),
            (5895, MOON),
            (5897, MOON),
            (5899, MOON),
            (5901, MOON),
            // A moon of the planet at the centre, which the add writes as a star's planet.
            (5893, MOON),
        ],
        renumbered: &[
            // As in the 4.4 sample. This start numbers the planets of its three stars in one run,
            // and names them as planets of the centre.
            &[109, 110, 112, 113, 114, 115, 118, 119],
            // Past a planet that had a fixed name until a colony gave it another without the bit.
            &[941, 948],
            // The save lacks the planet with the numeral before.
            &[1568, 1569, 1571],
        ],
        parent_renamed: 16,
        radii: 49,
        left: [
            (LeftKind::RingSection, 0),
            (LeftKind::Habitat, 0),
            (LeftKind::Body, 0),
            (LeftKind::Megastructure, 0),
        ],
        lacks: &[
            // The planet the save no longer has.
            "moon_of",
            // What the save's events counted on it.
            "variables",
            // Who terraformed it, and the class it is still drawn as.
            "terraformed_by",
            "entity_planet_class",
        ],
    });
}
