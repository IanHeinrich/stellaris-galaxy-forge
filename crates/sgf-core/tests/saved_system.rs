//! A system kept in a file of its own: written, read back, refused when it is not one or would
//! put text into a save, and the first format's file still opened and added.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sgf_core::ops::{BodyKind, BodyName, GivenName};
use sgf_core::saved_system::{FORMAT, MAX_BYTES, SavedSystem, SavedSystemError};
use sgf_core::session::Session;

use crate::common;
use common::edit::ALARI;
use common::kept::{RING, add, bodies, entry, keep};
use common::{SAMPLE_4_6_LATE, free_spots, open_4_5};

const FIRST: &[u8] = include_bytes!("../../../testdata/saved-system-1.json");

fn saved() -> SavedSystem {
    SavedSystem {
        format: FORMAT,
        app: "1.0.0".to_owned(),
        game: "Pegasus v4.5.0".to_owned(),
        saved: "2026-12-26".to_owned(),
        mods: BTreeMap::from([("pc_modded".to_owned(), "A \"Mod\"".to_owned())]),
        system: keep(&open_4_5(), ALARI).system,
    }
}

fn text(error: &SavedSystemError) -> String {
    error.message("Emberfall.json").to_string()
}

fn edited(edit: impl FnOnce(&mut Value)) -> Result<SavedSystem, SavedSystemError> {
    let mut json = serde_json::from_slice(FIRST).expect("json");
    edit(&mut json);
    SavedSystem::from_json(&serde_json::to_vec(&json).expect("bytes"))
}

/// Give the field at the path `at` of `json` `value`, whether it was there or not.
fn set(json: &mut Value, at: &str, value: Value) {
    let (held, field) = at.rsplit_once('/').expect("a path");
    let held = json.pointer_mut(held).expect(at);
    match (held, field.parse::<usize>()) {
        (Value::Array(items), Ok(index)) => items[index] = value,
        (held, _) => held[field] = value,
    }
}

/// A habitat round the star, with the fields of `more` in place of its own.
fn habitat(more: Value) -> Value {
    let mut habitat = json!({
        "host": "Star", "class": "pc_habitat", "size": 6, "orbit": 19.798, "angle": 315.0,
    });
    let more = more.as_object().expect("fields").clone();
    habitat.as_object_mut().expect("a habitat").extend(more);
    habitat
}

/// A ring world section, with the fields of `more` in place of its own.
fn section(more: Value) -> Value {
    let mut section = json!({
        "class": "pc_ringworld_seam", "size": 10, "orbit": 45.0, "angle": 30.0,
    });
    let more = more.as_object().expect("fields").clone();
    section.as_object_mut().expect("a section").extend(more);
    section
}

#[test]
fn a_saved_system_reads_back_as_it_was_written() {
    let saved = saved();
    let json = saved.to_json();
    assert!(json.contains("\n  \"system\": {\n"), "{json}");
    assert_eq!(
        SavedSystem::from_json(json.as_bytes()).expect("read"),
        saved
    );
}

#[test]
fn a_file_of_a_newer_format_says_so_whatever_else_it_holds() {
    let newer = format!("{{ \"format\": {}, \"stars\": [] }}", FORMAT + 1);
    let error = SavedSystem::from_json(newer.as_bytes()).expect_err("newer");
    assert!(matches!(error, SavedSystemError::Newer), "{error:?}");
    assert_eq!(
        text(&error),
        "\"Emberfall.json\" was saved by a newer version of Galaxy Forge. Update the app to \
         use it."
    );
}

#[test]
fn a_file_that_is_no_saved_system_is_refused() {
    for junk in [
        &b""[..],
        b"PK\x03\x04",
        b"[]",
        b"{}",
        b"{ \"format\": \"1\" }",
        b"{ \"format\": 0 }",
        b"{ \"format\": -1 }",
        b"{ \"format\": 1 }",
    ] {
        let error = SavedSystem::from_json(junk).expect_err("junk");
        assert!(matches!(error, SavedSystemError::NotASystem), "{error:?}");
        assert_eq!(
            text(&error),
            "\"Emberfall.json\" isn't a Galaxy Forge system."
        );
    }
    for unknown in ["/system", "/system/star", "/system/planets/0/name"] {
        let error = edited(|json| {
            let held = json.pointer_mut(unknown).expect("held");
            held["later"] = 1.into();
        })
        .expect_err("a field this version does not know");
        assert!(
            matches!(error, SavedSystemError::NotASystem),
            "{unknown}: {error:?}"
        );
    }
}

#[test]
fn a_file_over_the_limit_is_refused_unread() {
    let mut big = FIRST.to_vec();
    big.resize(MAX_BYTES + 1, b' ');
    let error = SavedSystem::from_json(&big).expect_err("too large");
    assert!(matches!(error, SavedSystemError::TooLarge), "{error:?}");
    big.pop();
    SavedSystem::from_json(&big).expect("at the limit");
}

#[test]
fn text_that_would_break_out_of_its_place_in_a_save_is_refused() {
    let breaks = [
        ("/system/name/Typed", "Reach\" } evil={ \""),
        ("/system/planets/0/name/name/Typed", "End\nowner=0"),
        ("/system/star_class", "sc_g}"),
        ("/system/initializer", "basic { }"),
        ("/system/star/class", "pc_g_star\""),
        ("/system/star/deposits/0", "d_energy=5"),
        ("/system/planets/0/picture", "pc_{"),
        ("/system/planets/0/modifiers/0/modifier", "a b"),
        ("/system/planets/0/modifiers/1/feature", "pm_}"),
        ("/system/planets/2/moons/0/entity_name", "e#"),
        ("/system/planets/2/moons/0/moons/0/class", "pc_\\"),
        ("/system/belts/0/kind", "}"),
        ("/system/name/Typed", "Bell\u{0}"),
    ];
    for (at, text) in breaks {
        let error = edited(|json| *json.pointer_mut(at).expect(at) = text.into())
            .expect_err("text no save can hold");
        assert!(
            matches!(error, SavedSystemError::Contents(_)),
            "{at}: {error:?}"
        );
    }
    let body = json!({ "Planet": { "index": 0 } });
    for (at, value) in [
        ("/system/flags", json!(["a } b"])),
        ("/system/planets/0/flags", json!(["a=b"])),
        (
            "/system/anomalies",
            json!([{ "body": body, "category": "cat_a }" }]),
        ),
        (
            "/system/dig_sites",
            json!([{ "body": body, "site_type": "site\"" }]),
        ),
        (
            "/system/megastructures",
            json!([{ "kind": "a }", "at": { "Free": { "x": 1.0, "y": 2.0 } } }]),
        ),
        (
            "/system/megastructures",
            json!([{ "kind": "a", "at": { "Free": { "x": 1.0, "y": 2.0 } }, "culture": "c\"" }]),
        ),
        (
            "/system/megastructures",
            json!([{ "kind": "a", "at": { "Free": { "x": 1.0, "y": 2.0 } },
                "name": { "key": "K\" }", "variable": "v", "after": "System" } }]),
        ),
        (
            "/system/megastructures",
            json!([{ "kind": "a", "at": { "Free": { "x": 1.0, "y": 2.0 } },
                "name": { "Fixed": "K\nowner=0" } }]),
        ),
        (
            "/system/sections",
            json!([section(json!({ "class": "pc_ringworld }" }))]),
        ),
        (
            "/system/sections",
            json!([section(json!({ "picture": "p }" }))]),
        ),
        (
            "/system/variables",
            json!([{ "name": "a=1 b", "value": 1.0 }]),
        ),
        (
            "/system/habitats",
            json!([habitat(json!({ "entity_name": "e }" }))]),
        ),
        (
            "/system/habitats",
            json!([habitat(json!({ "deposits": ["d_a=5"] }))]),
        ),
        (
            "/system/habitats",
            json!([habitat(
                json!({ "name": { "name": { "Typed": "a\nb" }, "fixed": false } })
            )]),
        ),
    ] {
        let error = edited(|json| set(json, at, value)).expect_err(at);
        assert!(
            matches!(error, SavedSystemError::Contents(_)),
            "{at}: {error:?}"
        );
    }
    let days = edited(|json| {
        *json
            .pointer_mut("/system/planets/0/modifiers/0/days/0")
            .expect("days") = 0.into();
    });
    assert!(
        matches!(days, Err(SavedSystemError::Contents(_))),
        "{days:?}"
    );
}

#[test]
fn what_would_make_a_save_huge_or_break_its_numbers_is_refused() {
    let long = "x".repeat(257);
    let planet =
        json!({ "class": "pc_barren", "size": 9, "orbit": 9.0, "angle": 0.0, "entity": 0 });
    let belt = json!({ "kind": "rocky_asteroid_belt", "inner_radius": 50.0 });
    let modifier = |n: usize| json!({ "modifier": format!("m{n}"), "days": [-1] });
    let line = |orbit: f64| json!({ "orbit": orbit, "around": null });
    let anomaly = json!({ "body": { "Planet": { "index": 0 } }, "category": "cat_a" });
    let site = json!({ "body": { "Planet": { "index": 0 } }, "site_type": "site_a" });
    let above = "above 0";
    let far = "can't be further out than 100000";
    let name = "can't be longer than 256 characters";
    let much = "than a saved system can hold";
    let relay = json!({ "kind": "relay_bypass", "active": true });
    let row = |more: Value| {
        let mut row = json!({ "kind": "a", "at": { "Free": { "x": 1.0, "y": 2.0 } } });
        let more = more.as_object().expect("fields").clone();
        row.as_object_mut().expect("a row").extend(more);
        row
    };
    let timed = |days: u32| json!([{ "modifier": "m", "days": days }]);
    let rows = "/system/megastructures";
    let held = "/system/habitats";
    let ring = "/system/sections";
    let variable = json!({ "name": "ring_segments", "value": 1.0 });
    let edits = [
        (ring, json!(vec![section(json!({})); 101]), much),
        (
            ring,
            json!([section(json!({ "deposits": vec!["d_a"; 101] }))]),
            much,
        ),
        (
            ring,
            json!([section(json!({ "class": "pc_barren" }))]),
            "not a ring world section's class",
        ),
        (
            ring,
            json!([section(json!({ "size": 0 }))]),
            "size can't be zero",
        ),
        (ring, json!([section(json!({ "orbit": 0.0 }))]), above),
        (ring, json!([section(json!({ "orbit": 1e9 }))]), far),
        (
            ring,
            json!([section(json!({ "flags": ["a", "a"] }))]),
            "twice",
        ),
        (
            ring,
            json!([section(
                json!({ "name": { "name": { "Typed": long }, "fixed": true } })
            )]),
            name,
        ),
        (
            "/system/variables",
            json!([variable.clone(), variable]),
            "twice",
        ),
        (
            rows,
            json!([row(json!({ "name": { "Typed": long } }))]),
            name,
        ),
        (rows, json!(vec![row(json!({})); 101]), much),
        (rows, json!(vec![row(json!({ "bypass": relay })); 2]), much),
        (
            rows,
            json!(vec![row(json!({ "system_modifiers": timed(9) })); 2]),
            much,
        ),
        (
            rows,
            json!([row(json!({ "system_modifiers": timed(0) }))]),
            "0 days",
        ),
        (
            rows,
            json!([row(
                json!({ "bypass": { "kind": "quantum_catapult", "active": true } })
            )]),
            "hasn't been tested in game",
        ),
        (
            rows,
            json!([row(json!({
                "at": { "Body": { "body": "Star", "body_flags": ["megastructure"] } },
            }))]),
            "not a planet flag a megastructure leaves",
        ),
        (
            rows,
            json!([row(json!({ "at": { "Free": { "x": 1e9, "y": 0.0 } } }))]),
            far,
        ),
        (
            rows,
            json!([row(
                json!({ "name": { "key": "K", "variable": "v", "after": "Body" } })
            )]),
            "it stands at none",
        ),
        (held, json!(vec![habitat(json!({})); 101]), much),
        (
            held,
            json!([habitat(json!({ "deposits": vec!["d_a"; 101] }))]),
            much,
        ),
        (
            held,
            json!([habitat(json!({ "class": "pc_barren" }))]),
            "not a habitat's class",
        ),
        (
            held,
            json!([habitat(json!({ "size": 0 }))]),
            "size can't be zero",
        ),
        (
            held,
            json!([habitat(
                json!({ "modifiers": vec![json!({ "modifier": "m", "days": [-1] }); 2] })
            )]),
            "twice as",
        ),
        (held, json!([habitat(json!({ "orbit": 0.0 }))]), "above 0"),
        (held, json!([habitat(json!({ "orbit": 1e9 }))]), far),
        (
            held,
            json!([habitat(json!({ "flags": ["habitat_level_11"] }))]),
            "not a planet flag a habitat has",
        ),
        (
            held,
            json!([habitat(json!({ "flags": ["habitat", "habitat"] }))]),
            "twice",
        ),
        (
            held,
            json!([habitat(
                json!({ "host": { "Moon": { "of": 2, "index": 0 } } })
            )]),
            "put a habitat round a moon",
        ),
        (
            held,
            json!([habitat(
                json!({ "name": { "name": { "Typed": long }, "fixed": true } })
            )]),
            name,
        ),
        ("/system/planets/0/orbit", json!(1.7e308), far),
        ("/system/planets/0/orbit", json!(-100_001.0), far),
        ("/system/belts/0/inner_radius", json!(100_001.0), far),
        ("/system/name/Typed", json!(long), name),
        ("/system/planets/0/name/name/Typed", json!(long), name),
        (
            "/system/star_name",
            json!({ "Named": { "name": { "Typed": long } } }),
            name,
        ),
        ("/system/planets", json!(vec![planet.clone(); 1_000]), much),
        (
            "/system/planets/2/moons/0/moons",
            json!(vec![planet; 1_000]),
            much,
        ),
        ("/system/belts", json!(vec![belt; 101]), much),
        (
            "/system/star/deposits",
            json!(vec!["d_energy_5"; 101]),
            much,
        ),
        ("/system/flags", json!(vec!["a"; 101]), much),
        ("/system/star/flags", json!(vec!["a"; 101]), much),
        ("/system/orbit_lines", json!(vec![line(9.0); 101]), much),
        ("/system/anomalies", json!(vec![anomaly.clone(); 2]), much),
        ("/system/dig_sites", json!(vec![site; 2]), much),
        ("/system/orbit_lines", json!([line(100_001.0)]), far),
        ("/system/orbit_lines", json!([line(0.0)]), above),
        // It would be written as 0.
        ("/system/orbit_lines", json!([line(1e-9)]), above),
        ("/system/flags", json!(["a", "a"]), much),
        ("/system/planets/0/flags", json!(["a", "a"]), much),
        ("/system/inner_radius", json!(100_001.0), far),
        ("/system/inner_radius", json!(-1.0), above),
        (
            "/system/planets/0/modifiers",
            json!((0..101).map(modifier).collect::<Vec<_>>()),
            much,
        ),
        (
            "/system/planets/0/modifiers/0/multiplier",
            json!(1e300),
            "multiplier must be between -1000000 and 1000000",
        ),
    ];
    for (at, value, why) in edits {
        let error = edited(|json| set(json, at, value)).expect_err(at);
        assert!(text(&error).contains(why), "{at}: {error:?}");
    }
    // The fixture has three planets, and the first has no moon.
    let nowhere = [
        json!({ "Planet": { "index": 3 } }),
        json!({ "Moon": { "of": 0, "index": 0 } }),
        json!({ "Satellite": { "star": "Primary", "index": usize::MAX } }),
    ];
    for body in nowhere {
        let mut hosted = vec![(
            "/system/habitats",
            json!([habitat(json!({ "host": body }))]),
        )];
        // A moon is refused as a host whether or not it is there.
        hosted.retain(|_| body.get("Moon").is_none());
        for (at, held) in hosted.into_iter().chain([
            (
                "/system/anomalies",
                json!([{ "body": body, "category": "cat_a" }]),
            ),
            (
                "/system/dig_sites",
                json!([{ "body": body, "site_type": "site_a" }]),
            ),
            (
                "/system/orbit_lines",
                json!([{ "orbit": 9.0, "around": body }]),
            ),
            (
                "/system/megastructures",
                json!([{ "kind": "a", "at": { "Body": { "body": body } } }]),
            ),
        ]) {
            let error = edited(|json| set(json, at, held)).expect_err(at);
            assert!(
                text(&error).contains("in it for something"),
                "{at}: {error:?}"
            );
        }
    }
    // The fixture's star is 1 of 2.
    let letters = [
        ("/system/star/star_letter", json!({ "k": 3, "n": 2 })),
        ("/system/star/star_letter", json!({ "k": 0, "n": 2 })),
        ("/system/star/star_letter", json!({ "k": 1, "n": 100 })),
        ("/system/star_name", json!("System")),
        ("/system/planets/1/star_letter", json!({ "k": 1, "n": 2 })),
        ("/system/planets/2/star_letter", json!({ "k": 1, "n": 2 })),
    ];
    for (at, value) in letters {
        let error = edited(|json| set(json, at, value)).expect_err(at);
        assert!(
            text(&error).contains("No star here can be star"),
            "{at}: {error:?}"
        );
    }
    for (at, value) in [
        ("/system/planets/0/orbit", json!(-100_000.0)),
        ("/system/name/Typed", json!("x".repeat(256))),
    ] {
        edited(|json| set(json, at, value)).expect(at);
    }
}

#[test]
fn what_the_file_says_of_itself_is_a_date_and_short_plain_text() {
    let long = "x".repeat(257);
    let mods = |n: usize| -> Value {
        let mods = (0..n).map(|i| (format!("pc_{i}"), json!("A mod")));
        Value::Object(mods.collect())
    };
    for (at, value) in [
        ("/saved", json!("")),
        ("/saved", json!("yesterday")),
        ("/saved", json!("2026-12-27 ")),
        ("/saved", json!("2026-1-2")),
        ("/saved", json!("+026-01-02")),
        ("/saved", json!("2026/12/27")),
        ("/saved", json!("2026-13-01")),
        ("/saved", json!("2026-02-29")),
        ("/saved", json!("2026-12-\u{e9}")),
        ("/game", json!(long)),
        ("/game", json!("v4.5\n")),
        ("/app", json!(long)),
        ("/app", json!("1.0\u{7}")),
        ("/mods", json!({ "pc_modded": long })),
        ("/mods", json!({ "pc_modded": "A\u{1b}Mod" })),
        ("/mods", json!({ long.as_str(): "A mod" })),
        ("/mods", json!({ "pc\u{0}": "A mod" })),
        ("/mods", mods(1_303)),
    ] {
        let error = edited(|json| set(json, at, value)).expect_err(at);
        assert!(
            matches!(error, SavedSystemError::NotASystem),
            "{at}: {error:?}"
        );
    }
    for (at, value) in [
        ("/saved", json!("2024-02-29")),
        ("/game", json!("")),
        ("/game", json!("\u{e9}".repeat(256))),
        ("/mods", json!({ "pc_modded": "A \"Mod\" \u{592a}" })),
        ("/mods", mods(1_302)),
    ] {
        edited(|json| set(json, at, value)).expect(at);
    }
}

#[test]
fn a_system_is_kept_without_what_its_file_may_not_say() {
    let system = saved().system;
    let mods = [
        ("pc_modded".to_owned(), format!("A\n{}", "x".repeat(300))),
        ("pc_".repeat(100), "A mod".to_owned()),
    ];
    let game = format!("v4.5\u{0}{}", "x".repeat(300));
    let kept = SavedSystem::new(system, &game, "2026-12-27".to_owned(), mods.into());
    assert_eq!(kept.game, format!("v4.5{}", "x".repeat(252)));
    let named = ("pc_modded".to_owned(), format!("A{}", "x".repeat(255)));
    assert_eq!(kept.mods, BTreeMap::from([named]));
    let read = SavedSystem::from_json(kept.to_json().as_bytes()).expect("read");
    assert_eq!(read, kept);
}

#[test]
fn what_no_kept_system_holds_is_refused() {
    for (at, value) in [
        (
            "/system/dig_sites",
            json!([{ "body": "Star", "site_type": "site_a" }]),
        ),
        (
            "/system/dig_sites",
            json!([{ "body": { "Planet": { "index": 2 } }, "site_type": "site_a" }]),
        ),
        ("/system/planets/0/flags", json!(["habitat"])),
        ("/system/planets/0/class", json!("pc_ringworld_habitable")),
        ("/system/planets/0/class", json!("pc_habitat")),
        (
            "/system/planets/2/moons/0/moons/0/class",
            json!("pc_habitat"),
        ),
    ] {
        let error = edited(|json| set(json, at, value)).expect_err(at);
        assert!(
            text(&error).contains("can't be saved with a system"),
            "{at}: {error:?}"
        );
    }
}

/// The first format's file opens in every later version, and goes into a save.
#[test]
fn the_first_formats_file_opens_and_is_added() {
    let saved = SavedSystem::from_json(FIRST).expect("the first format");
    assert_eq!(saved.format, 1);
    let mut session = Session::open(SAMPLE_4_6_LATE).expect("open 4.6-late");
    let at = free_spots(&session, 1, 20.0)[0];
    let id = add(&mut session, saved.system.clone(), at);
    // The first files say nothing of a radius, so the add works one out.
    let mut kept = keep(&session, id).system;
    assert!(kept.inner_radius.take().is_some());
    assert_eq!(kept, saved.system);

    let [star, planet, asteroid, companion, giant, moon] = bodies(&session, id)[..] else {
        panic!("six bodies");
    };
    assert!(
        entry(&session, star)
            .name
            .contains("key=\"O'Neill's Reach\" literal=yes")
    );
    let planet = entry(&session, planet);
    assert_eq!(planet.name, "{ key=\"New Hope's End\" literal=yes }");
    assert_eq!(planet.picture.as_deref(), Some("pc_junkheap"));
    assert_eq!(planet.features, ["pm_atmospheric_hallucinogen"]);
    assert_eq!(entry(&session, asteroid).deposits, ["d_minerals_3"]);
    assert_eq!(entry(&session, giant).moon_of, Some(companion));
    assert_eq!(entry(&session, giant).flags & RING, RING);
    assert_eq!(entry(&session, moon).moon_of, Some(giant));
    let companion = &saved.system.planets[2];
    assert_eq!(companion.kind, BodyKind::Star);
    assert_eq!(
        companion.name,
        Some(GivenName::fixed("NAME_Proxima_Centauri"))
    );
    assert_eq!(
        saved.system.name,
        BodyName::Typed("O'Neill's Reach".to_owned())
    );
}
