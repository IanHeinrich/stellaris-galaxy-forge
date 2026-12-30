//! `keep_system` on systems picked for what they hold: names as typed, companions and their
//! planets, orbits the stored radius does not reach, moons without their planet, and what a copy
//! leaves behind.

use std::sync::{LazyLock, Mutex, MutexGuard};

use sgf_core::ops::{
    BodyKind, BodyName, BodySpec, GivenName, MegastructureDismantle, NewModifier, Op, OpError,
    PrimaryName, SpecAnomaly, SpecBody, SpecOrbitLine, SpecStar, StarLetter, SystemSpec,
};
use sgf_core::saved_system::{Kept, KeptDigSite, KeptSystem, LayoutFlags, LeftBehind, LeftKind};
use sgf_core::session::Session;

use crate::common;
use common::edit::{ALARI, open_4_5_edited, replace_once, system_text};
use common::kept::{Entry, add, bodies, entry, keep, left, try_keep};
use common::spec::{body, star};
use common::{SAMPLE_4_5_LATE, SAMPLE_4_6_LATE, free_spots, holds, open_4_5};

const TYPED: &str = "O'Neill's Reach";

/// The late sample at `path`, opened once for the tests that only read it.
fn late(held: &'static LazyLock<Mutex<Session>>) -> MutexGuard<'static, Session> {
    held.lock().unwrap_or_else(|held| held.into_inner())
}

static LATE_4_5: LazyLock<Mutex<Session>> =
    LazyLock::new(|| Mutex::new(Session::open(SAMPLE_4_5_LATE).expect("open 4.5-late")));
static LATE_4_6: LazyLock<Mutex<Session>> =
    LazyLock::new(|| Mutex::new(Session::open(SAMPLE_4_6_LATE).expect("open 4.6-late")));

fn typed(name: &str) -> GivenName {
    GivenName {
        name: BodyName::Typed(name.to_owned()),
        fixed: false,
    }
}

fn unbitted(key: &str) -> GivenName {
    GivenName {
        name: BodyName::Fixed(key.to_owned()),
        fixed: false,
    }
}

/// A binary with typed names, its companion's planet and that planet's moon too.
fn typed_system(star_name: PrimaryName) -> KeptSystem {
    let moon = body("pc_barren", 5, 15.0, 90.0, 1);
    let planet = BodySpec {
        name: Some(typed("New Hope's End")),
        moons: vec![moon.clone()],
        ..body("pc_desert", 15, 40.0, 45.0, 0)
    };
    let companion = BodySpec {
        name: Some(typed("The Twin's Eye")),
        moons: vec![planet, body("pc_toxic", 12, 60.0, 0.0, 0)],
        ..star(body("pc_m_star", 15, 150.0, 30.0, 0))
    };
    let numbered = BodySpec {
        moons: vec![moon],
        ..body("pc_molten", 9, 60.0, 270.0, 0)
    };
    KeptSystem {
        name: BodyName::Typed(TYPED.to_owned()),
        star_class: "sc_g".to_owned(),
        initializer: "basic_init_01".to_owned(),
        star_name,
        star: star(body("pc_g_star", 20, 0.0, 0.0, 0)),
        planets: vec![numbered, companion],
        belts: Vec::new(),
        flags: Vec::new(),
        anomalies: Vec::new(),
        dig_sites: Vec::new(),
        orbit_lines: Vec::new(),
        inner_radius: Some(240.0),
    }
}

/// `session` with a typed system added at a free point, and its id.
fn with_typed(star_name: PrimaryName) -> (Session, u32) {
    let mut session = open_4_5();
    let at = free_spots(&session, 1, 20.0)[0];
    let id = add(&mut session, typed_system(star_name), at);
    (session, id)
}

/// `system` as it is kept once added: each lettered star with the letter it was given.
fn lettered(mut system: KeptSystem, star: Option<(u32, u32)>) -> KeptSystem {
    system.star.star_letter = star.map(|(k, n)| StarLetter { k, n });
    system
}

/// How often `text` holds `name` as a name typed, and how often in all.
fn counted(session: &Session, system: u32, name: &str) -> (usize, usize) {
    let mut names = vec![{
        let text = system_text(session, system);
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }];
    names.extend(
        bodies(session, system)
            .iter()
            .map(|&id| entry(session, id).name),
    );
    let of = |text: String| names.iter().map(|name| name.matches(&text).count()).sum();
    (
        of(format!("key=\"{name}\" literal=yes")),
        of(format!("key=\"{name}\"")),
    )
}

#[test]
fn a_typed_name_is_written_as_typed_wherever_the_system_is_named() {
    for star_name in [
        PrimaryName::Lettered,
        PrimaryName::System,
        PrimaryName::Named(typed("Old O'Dell")),
    ] {
        let (session, id) = with_typed(star_name.clone());
        let held = if matches!(star_name, PrimaryName::Named(_)) {
            3
        } else {
            4
        };
        assert_eq!(counted(&session, id, TYPED), (held, held), "{star_name:?}");
        for name in ["The Twin's Eye", "New Hope's End"] {
            let (literal, all) = counted(&session, id, name);
            assert!(literal > 0 && literal == all, "{name}: {literal} of {all}");
        }
        let ids = bodies(&session, id);
        assert!(ids.iter().all(|&id| entry(&session, id).flags & 1 == 0));
        let letter = (star_name == PrimaryName::Lettered).then_some((1, 1));
        let expected = lettered(typed_system(star_name), letter);
        assert_eq!(keep(&session, id).system, expected);
    }
}

#[test]
fn a_rename_reaches_every_name_made_from_a_typed_one() {
    for star_name in [PrimaryName::Lettered, PrimaryName::System] {
        let (mut session, id) = with_typed(star_name);
        let before = common::current(&session);
        let mut rename = |name: &str| {
            session
                .apply(Op::RenameSystem {
                    system: id,
                    name: name.to_owned(),
                })
                .expect("a rename");
            let (old, new) = (counted(&session, id, TYPED), counted(&session, id, name));
            session.undo().expect("undo").expect("an edit");
            assert!(holds(&session, &before), "{name}: undone");
            (old, new)
        };
        assert_eq!(rename("Finn's Rest"), ((0, 0), (4, 4)));
        assert_eq!(rename("NAME_Deneb"), ((0, 0), (0, 4)), "a key is looked up");
    }
}

#[test]
fn rolling_a_typed_system_again_writes_the_new_name_as_the_spec_says() {
    let (mut session, id) = with_typed(PrimaryName::Lettered);
    let before = common::current(&session);
    let spec = |name: &str, literal| SystemSpec {
        literal,
        ..common::spec::small(name, (0.0, 0.0), Vec::new())
    };
    let mut roll = |spec: SystemSpec| {
        let name = spec.name.clone();
        session
            .apply(Op::ReplaceSystemFromSpec { system: id, spec })
            .expect("a roll");
        let held = counted(&session, id, &name);
        (session.undo().expect("undo")).expect("an edit");
        assert!(holds(&session, &before), "{name}: undone");
        held
    };
    assert_eq!(roll(spec("NAME_Deneb", false)), (0, 3));
    assert_eq!(roll(spec("Finn's Rest", true)), (3, 3));
    assert_eq!(roll(spec(TYPED, true)), (3, 3));
}

/// Schlein, of 4.6-late: an unlettered planet system about each of two companions, and three
/// planets about the centre.
#[test]
fn a_companion_keeps_its_planets_and_their_moons() {
    let session = late(&LATE_4_6);
    let Kept { system, left } = keep(&session, 22);
    assert_eq!(system.name, BodyName::Fixed("Schlein".to_owned()));
    assert_eq!(
        (system.star_class.as_str(), system.initializer.as_str()),
        ("sc_trinary_4", "trinary_init_02")
    );
    assert_eq!(system.star_name, PrimaryName::Lettered);
    let letter = |k| Some(StarLetter { k, n: 3 });
    let stars = [&system.star, &system.planets[0], &system.planets[1]];
    assert_eq!(
        stars.map(|star| star.star_letter),
        [letter(1), letter(2), letter(3)]
    );
    assert_eq!(system.star.kind, BodyKind::Star);
    let shape = |body: &BodySpec| (body.class.clone(), body.moons.len());
    let shapes: Vec<_> = system.planets.iter().map(shape).collect();
    let expected = [
        ("pc_k_star", 4),
        ("pc_t_star", 3),
        ("pc_molten", 0),
        ("pc_molten", 0),
        ("pc_barren_cold", 0),
        ("pc_astral_scar", 0),
    ];
    assert_eq!(shapes, expected.map(|(class, n)| (class.to_owned(), n)));
    let companion = &system.planets[0];
    assert_eq!(companion.name, None);
    let moons: Vec<_> = companion.moons.iter().map(shape).collect();
    let expected = [
        ("pc_molten", 0),
        ("pc_barren", 0),
        ("pc_barren_cold", 1),
        ("pc_gas_giant", 1),
    ];
    assert_eq!(moons, expected.map(|(class, n)| (class.to_owned(), n)));
    assert_eq!(
        companion.moons[1].modifiers,
        [NewModifier {
            feature: Some("pm_carbon_world".to_owned()),
            ..NewModifier::permanent("carbon_world")
        }]
    );
    assert!(companion.moons[1].prevent_anomaly);
    assert_eq!(
        system.planets[5].name,
        Some(GivenName::fixed("NAME_Astral_Scar"))
    );
    let kinds: Vec<LeftKind> = left.iter().map(|left| left.kind).collect();
    assert_eq!(kinds, [LeftKind::Starbase, LeftKind::Fleet]);
}

#[test]
fn a_negative_orbit_is_kept_where_it_reaches_the_body() {
    let session = late(&LATE_4_5);
    let system = keep(&session, 356).system;
    assert_eq!(
        system.star_name,
        PrimaryName::Named(GivenName::fixed("NAME_Alpha_Centauri_A"))
    );
    let companion = &system.planets[0];
    assert_eq!(
        companion.name,
        Some(GivenName::fixed("NAME_Alpha_Centauri_B"))
    );
    assert!((companion.orbit - 20.0902).abs() < 1e-3, "{companion:?}");

    let mut session = open_4_5();
    let at = free_spots(&session, 1, 20.0)[0];
    let mut twin = typed_system(PrimaryName::Lettered);
    twin.planets[1].orbit = -150.0;
    let id = add(&mut session, twin.clone(), at);
    let companion = entry(&session, bodies(&session, id)[3]);
    assert_eq!(
        (companion.orbit.as_str(), companion.at.1.as_str()),
        ("-150", "-75")
    );
    assert_eq!(keep(&session, id).system, lettered(twin, Some((1, 1))));
}

/// Two moons of 4.6-late's system 172 name a planet the save no longer lists there.
#[test]
fn a_moon_without_its_planet_stands_about_the_centre() {
    let session = late(&LATE_4_6);
    let kept = keep(&session, 172);
    let orphans: Vec<&BodySpec> = kept.system.planets.iter().rev().take(2).collect();
    for (orphan, (x, y)) in orphans
        .into_iter()
        .zip([(52.12145, -242.72515), (21.98585, -242.7313)])
    {
        assert_eq!(orphan.class, "pc_broken");
        let angle = orphan.angle.to_radians();
        let at = (orphan.orbit * angle.cos(), orphan.orbit * angle.sin());
        assert!((at.0 - x).hypot(at.1 - y) < 1e-6, "{at:?}");
    }
    assert_eq!(left(&kept, LeftKind::Body), 0);
    assert_eq!(left(&kept, LeftKind::SystemModifier), 1);
    assert!(kept.system.star.ring);
    let feature = kept
        .system
        .planets
        .iter()
        .flat_map(|p| &p.moons)
        .find_map(|moon| (moon.class == "pc_barren_cold").then_some(&moon.modifiers));
    assert_eq!(
        feature,
        Some(&vec![NewModifier {
            modifier: "carbon_world".to_owned(),
            days: Vec::new(),
            multiplier: None,
            feature: Some("pm_carbon_world".to_owned()),
        }]),
        "a feature without days"
    );
    let gone = MegastructureDismantle {
        modifiers: vec!["nebula_cloaking".to_owned()],
        ..MegastructureDismantle::default()
    };
    let kept = try_keep(&session, 172, &gone).expect("kept");
    assert_eq!(left(&kept, LeftKind::SystemModifier), 0);
}

#[test]
fn a_moon_listed_before_its_planet_is_kept_under_it() {
    let listed = keep(&open_4_5(), ALARI);
    let session = open_4_5_edited(|text| {
        let planets = "\t\tplanet=1\n\t\tplanet=2\n\t\tplanet=3\n\t\tplanet=4\n";
        let moon_first = "\t\tplanet=1\n\t\tplanet=3\n\t\tplanet=2\n\t\tplanet=4\n";
        replace_once(text, planets, moon_first);
    });
    assert_eq!(bodies(&session, ALARI)[..4], [0, 1, 3, 2]);
    assert_eq!(keep(&session, ALARI), listed);
    assert_eq!(listed.system.planets[1].moons.len(), 1);
}

#[test]
fn the_days_left_of_a_modifier_are_kept() {
    let kept = keep(&late(&LATE_4_6), 14);
    assert_eq!(
        kept.system.planets[0].modifiers,
        [NewModifier {
            modifier: "harvested_resources_mining".to_owned(),
            days: vec![2788],
            multiplier: None,
            feature: None,
        }]
    );
}

#[test]
fn ring_sections_and_habitats_are_left_behind() {
    let session = late(&LATE_4_5);
    let ring = keep(&session, 474);
    assert_eq!(ring.system.star.class, "pc_m_giant_star");
    assert_eq!(ring.system.planets, []);
    let count = |kind, count| LeftBehind { kind, count };
    assert_eq!(left(&ring, LeftKind::RingSection), 9);
    assert_eq!(ring.left[1], count(LeftKind::Starbase, 4));

    let khor = keep(&session, 233);
    assert_eq!(left(&khor, LeftKind::Habitat), 1);
    assert_eq!(left(&khor, LeftKind::RingSection), 0);
    assert_eq!(khor.system.planets.len(), 6);
    assert!(khor.system.star.moons.is_empty());
}

#[test]
fn what_a_megastructure_left_on_a_body_is_not_kept() {
    let session = late(&LATE_4_5);
    let swarm = NewModifier::permanent("dyson_swarm_3_mod");
    let kept = keep(&session, 0).system;
    assert_eq!(kept.star.modifiers, [swarm]);
    assert_eq!(kept.star.deposits, ["d_physics_2"]);
    let gone = MegastructureDismantle {
        modifiers: vec!["dyson_swarm_3_mod".to_owned()],
        deposits: vec!["d_physics_2".to_owned()],
        variables: Vec::new(),
    };
    let stripped = try_keep(&session, 0, &gone).expect("kept").system;
    assert_eq!(stripped.star.modifiers, []);
    assert_eq!(stripped.star.deposits, [""; 0]);
    assert_eq!(stripped.planets, kept.planets);
}

/// A Grand Archive stands on 4.6-late's planet 2136, Lihua I.
#[test]
fn a_planet_a_megastructure_stands_on_is_kept() {
    let kept = keep(&late(&LATE_4_6), 188);
    let classes = || kept.system.planets.iter().map(|p| p.class.as_str());
    assert_eq!(classes().filter(|class| *class == "pc_molten").count(), 1);
    assert_eq!(left(&kept, LeftKind::Body), 0);
}

/// The gas giants of 4.5-late's Pillath each hold a chain of moons of moons.
#[test]
fn a_moon_of_a_moon_and_all_under_it_are_left_behind() {
    let kept = keep(&late(&LATE_4_5), 313);
    let moons: Vec<usize> = kept.system.planets.iter().map(|p| p.moons.len()).collect();
    assert_eq!(moons, [1, 1, 1]);
    assert_eq!(left(&kept, LeftKind::Body), 18);
}

#[test]
fn unsaved_edits_are_read() {
    let mut session = open_4_5();
    let before = keep(&session, ALARI).system;
    session
        .apply(Op::RenameBody {
            body: 1,
            name: "Finn's Forge".to_owned(),
        })
        .expect("a rename");
    session
        .apply(Op::AddDeposit {
            body: 1,
            kind: "d_minerals_5".to_owned(),
        })
        .expect("a deposit");
    let after = keep(&session, ALARI).system;
    assert_eq!(after.planets[0].name, Some(typed("Finn's Forge")));
    assert_eq!(after.planets[0].deposits, ["d_energy_2", "d_minerals_5"]);
    assert_eq!(after.planets[1..], before.planets[1..]);
}

/// Planet 14 of Alari given to its asteroid, a star or nothing: what the add has no place for.
#[test]
fn what_the_add_has_no_place_for_is_left_behind() {
    let whole = keep(&open_4_5(), ALARI).system;
    let edited = |edits: &[(&str, &str)]| {
        let session = open_4_5_edited(|text| {
            for (from, to) in edits {
                let at = text.find("\nplanets=\n").expect("the planets");
                let at = at + text[at..].find(from).unwrap_or_else(|| panic!("{from:?}"));
                text.replace_range(at..at + from.len(), to);
            }
        });
        try_keep(&session, ALARI, &MegastructureDismantle::default())
    };
    let ring = edited(&[(
        "\t\t0=\n\t\t{\n\t\t\tplanet_class=\"pc_g_star\"",
        "\t\t0=\n\t\t{\n\t\t\tplanet_class=\"pc_ringworld_seam\"",
    )]);
    assert!(matches!(ring, Err(OpError::Refused { .. })), "{ring:?}");
    let sizeless = edited(&[(
        "\t\t\tplanet_class=\"pc_barren_cold\"\n\t\t\tplanet_size=25\n",
        "\t\t\tplanet_class=\"pc_barren_cold\"\n\t\t\tplanet_size=0\n",
    )])
    .expect("kept");
    assert_eq!(left(&sizeless, LeftKind::Body), 1);
    assert_eq!(sizeless.system.planets.len(), whole.planets.len() - 1);
}

#[test]
fn a_system_the_save_lacks_is_refused() {
    let refused = try_keep(&open_4_5(), 60_000, &MegastructureDismantle::default());
    assert!(
        matches!(refused, Err(OpError::UnknownSystem(60_000))),
        "{refused:?}"
    );
}

/// A star named by a key without the fixed-name bit keeps both.
#[test]
fn a_key_without_the_fixed_name_bit_stays_so() {
    let mut session = open_4_5();
    let at = free_spots(&session, 1, 20.0)[0];
    let mut system = typed_system(PrimaryName::Named(unbitted("Cowhig")));
    system.name = BodyName::Fixed("Mura".to_owned());
    system.planets[1].name = Some(unbitted("Katz"));
    let id = add(&mut session, system.clone(), at);
    let Entry { flags, name, .. } = entry(&session, bodies(&session, id)[0]);
    assert_eq!((flags, name.as_str()), (0, "{ key=\"Cowhig\" }"));
    assert_eq!(keep(&session, id).system, system);
}

/// A planet or moon the game or a player renamed still stands where its numeral or letter was; one
/// its layout named never had one.
#[test]
fn a_renamed_planet_keeps_its_numeral() {
    let mut session = open_4_5();
    let at = free_spots(&session, 1, 20.0)[0];
    let planet = |orbit, name: Option<GivenName>| BodySpec {
        name,
        ..body("pc_barren", 10, orbit, 0.0, 0)
    };
    let mut system = typed_system(PrimaryName::Lettered);
    system.planets = vec![
        planet(40.0, Some(unbitted("HUMAN1_PLANET_Bounty"))),
        planet(60.0, Some(GivenName::fixed("NAME_Vermilion"))),
        BodySpec {
            moons: vec![
                planet(10.0, None),
                planet(15.0, Some(typed("Finn's Rest"))),
                planet(20.0, None),
            ],
            ..planet(80.0, None)
        },
    ];
    let id = add(&mut session, system, at);
    let numerals: Vec<Option<String>> = bodies(&session, id)
        .into_iter()
        .map(|body| entry(&session, body).numeral)
        .collect();
    let numerals: Vec<Option<&str>> = numerals.iter().map(Option::as_deref).collect();
    assert_eq!(
        numerals,
        [None, None, None, Some("II"), Some("a"), None, Some("c")]
    );
}

/// Whichever star of a binary has another name now, the other keeps its letter.
#[test]
fn a_star_keeps_its_own_letter_beside_a_renamed_one() {
    let mut session = open_4_5();
    let spots = free_spots(&session, 3, 20.0);
    let letter = |k, n| Some(StarLetter { k, n });
    let mut systems = [
        (
            typed_system(PrimaryName::Named(typed("Old O'Dell"))),
            ["Old O'Dell", "STAR_NAME_2_OF_2"],
        ),
        (
            lettered(typed_system(PrimaryName::Lettered), Some((1, 2))),
            ["STAR_NAME_1_OF_2", "The Twin's Eye"],
        ),
        (
            typed_system(PrimaryName::Named(GivenName::fixed("NAME_Magnus"))),
            ["NAME_Magnus", "STAR_NAME_1_OF_1"],
        ),
    ];
    for (at, held) in [(0, letter(2, 2)), (2, letter(1, 1))] {
        let companion = &mut systems[at].0.planets[1];
        (companion.name, companion.star_letter) = (None, held);
    }
    for ((system, keys), at) in systems.into_iter().zip(spots) {
        let id = add(&mut session, system.clone(), at);
        let ids = bodies(&session, id);
        assert_eq!(
            [ids[0], ids[3]].map(|id| entry(&session, id).name_key),
            keys
        );
        // The numbered planet before the companion, which takes no numeral.
        assert_eq!(entry(&session, ids[1]).numeral.as_deref(), Some("I"));
        assert_eq!(keep(&session, id).system, system);
    }
}

/// Alari's second to sixth planets as a save could hold them, each with something the add refuses.
#[test]
fn an_odd_part_of_a_body_is_left_out_without_the_body() {
    let whole = keep(&open_4_5(), ALARI);
    let item = |modifier: &str, days: i32| format!("{{ modifier=\"{modifier}\" days={days} }}\n");
    let copies: String = (1..=20).map(|days| item("many", days)).collect();
    let long = "x".repeat(300);
    let edits = [
        (
            "\t\t\tkey=\"HUM1_PLANET_YltarsBulwark\"",
            "\t\t\tkey=\"The \\\"Old\\\" Forge\"".to_owned(),
        ),
        (
            "\t\t\tkey=\"HUM1_PLANET_LastargavinsShelter\"",
            "\t\t\tkey=\"Bell\u{7}\"".to_owned(),
        ),
        (
            "\t\t\tkey=\"HUM1_PLANET_MondaksRetreat\"",
            format!("\t\t\tkey=\"{long}\""),
        ),
        (
            "\t\t\torbit=50\n",
            "\t\t\torbit=50\n\t\t\tplanet_modifier=\"pm_stratovents\"\n\t\t\tplanet_modifier=\"pm_stratovents\"\n".to_owned(),
        ),
        (
            "\t\t\torbit=95\n",
            format!(
                "\t\t\torbit=95\n\t\t\ttimed_modifier={{ items={{ {}{}{}{copies}}} }}\n\t\t\tentity_name=\"odd one\"\n",
                item("spent", 0),
                item("odd one", -1),
                item("good", -1),
            ),
        ),
    ];
    let session = open_4_5_edited(|text| {
        let at = text.find("\nplanets=\n").expect("the planets");
        let mut planets = text.split_off(at);
        for (from, to) in &edits {
            assert!(planets.contains(from), "{from:?}");
            planets = planets.replacen(from, to, 1);
        }
        text.push_str(&planets);
    });
    let kept = keep(&session, ALARI);
    assert_eq!(kept.left, whole.left);
    let [forge, capital, retreat] = &kept.system.planets[..3] else {
        panic!("{:?}", kept.system.planets);
    };
    assert_eq!(forge.name, Some(unbitted("The 'Old' Forge")));
    let feature = |m: &NewModifier| m.feature.clone();
    let features: Vec<_> = forge.modifiers.iter().filter_map(feature).collect();
    assert_eq!(features, ["pm_stratovents"]);
    assert_eq!(capital.moons[0].name, None);
    assert_eq!((&retreat.name, &retreat.entity_name), (&None, &None));
    let timed: Vec<_> = retreat
        .modifiers
        .iter()
        .map(|m| (m.modifier.as_str(), m.days.len()))
        .collect();
    assert_eq!(timed, [("good", 1), ("many", 16)]);
}

#[test]
fn a_system_name_no_save_can_hold_is_refused() {
    let named = |name: &str| {
        let session = open_4_5_edited(|text| {
            let at = text.find("\ngalactic_object=\n").expect("the systems");
            let key = "key=\"SPEC_Alari_system\"";
            let at = at + text[at..].find(key).expect("Alari");
            text.replace_range(at..at + key.len(), &format!("key=\"{name}\""));
        });
        try_keep(&session, ALARI, &MegastructureDismantle::default())
    };
    let quoted = named("The \\\"Old\\\" Forge").expect("kept").system;
    assert_eq!(quoted.name, BodyName::Fixed("The 'Old' Forge".to_owned()));
    let refused = named("Bell\u{7}");
    assert!(
        matches!(refused, Err(OpError::InvalidText { .. })),
        "{refused:?}"
    );
}

/// What is found on a system's bodies comes back with it, on the same bodies; of its flags, only
/// those its layout sets.
#[test]
fn what_is_found_in_a_system_is_kept_with_it() {
    let moon = SpecBody::Moon { of: 0, index: 0 };
    let far = SpecBody::Satellite {
        star: SpecStar::Companion(1),
        index: 1,
    };
    let anomaly = |body, category: &str| SpecAnomaly {
        body,
        category: category.to_owned(),
    };
    let site = |body, site_type: &str| KeptDigSite {
        body,
        site_type: site_type.to_owned(),
    };
    let line = |orbit, around| SpecOrbitLine { orbit, around };
    let mut system = KeptSystem {
        flags: vec!["layout_star".to_owned(), "event_star".to_owned()],
        anomalies: vec![
            anomaly(SpecBody::Star, "star_cat"),
            anomaly(moon, "moon_cat"),
        ],
        dig_sites: vec![site(moon, "site_a"), site(far, "site_b")],
        orbit_lines: vec![line(200.0, None), line(25.0, Some(far))],
        inner_radius: Some(400.0),
        ..typed_system(PrimaryName::System)
    };
    system.planets[0].moons[0].flags = vec!["event_moon".to_owned(), "layout_moon".to_owned()];

    let mut session = open_4_5();
    let at = free_spots(&session, 1, 20.0)[0];
    // A line written twice is drawn once.
    let mut twice = system.clone();
    twice.orbit_lines.push(line(25.0, Some(far)));
    let id = add(&mut session, twice, at);

    let flags = LayoutFlags {
        star: vec!["layout_star".to_owned(), "unset_star".to_owned()],
        planet: vec!["layout_moon".to_owned()],
    };
    let again = session
        .save("errors.doing.keep_system")
        .expect("a save")
        .keep_system(id, &MegastructureDismantle::default(), &flags)
        .expect("kept");
    system.flags = vec!["layout_star".to_owned()];
    system.planets[0].moons[0].flags = vec!["layout_moon".to_owned()];
    assert_eq!(again.left, []);
    assert_eq!(again.system.flags, system.flags);
    assert_eq!(again.system.planets[0].moons, system.planets[0].moons);
    assert_eq!(again.system.anomalies, system.anomalies);
    assert_eq!(again.system.dig_sites, system.dig_sites);
    assert_eq!(again.system.orbit_lines, system.orbit_lines);
    assert_eq!(again.system.inner_radius, system.inner_radius);
    assert_eq!(keep(&session, id).system.flags, Vec::<String>::new());

    session.undo().expect("undo");
    assert!(holds(&session, session.doc().original()), "undone at once");
}

/// A radius the bodies reach past gives way to the one the add works out.
#[test]
fn a_radius_too_small_for_the_bodies_is_not_written() {
    let mut session = open_4_5();
    let at = free_spots(&session, 1, 20.0)[0];
    let system = KeptSystem {
        inner_radius: Some(10.0),
        ..typed_system(PrimaryName::System)
    };
    let id = add(&mut session, system, at);
    let radius = keep(&session, id).system.inner_radius.expect("a radius");
    assert!(radius > 200.0, "{radius}");
}
