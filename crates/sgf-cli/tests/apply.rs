//! `sgf apply`: the ops that edit files hold, applied to a save or scenario in order.
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};
use sgf_core::document::Document;
use tempfile::TempPath;

use crate::common::{
    DORELLION, MURA, SAMPLE, SAMPLE_4_5, SCENARIO, add_system_op, apply, backups, edit, edited,
    edited_by, fixture, ok, sgf, stdout, without_install,
};

fn edits(ops: &[Value]) -> Vec<TempPath> {
    ops.iter().map(edit).collect()
}

/// `sgf apply doc <ops…>` to a new file; what it printed and the file.
fn applied(doc: &str, ops: &[Value]) -> (String, TempPath) {
    let files = edits(ops);
    let mut args = vec![doc];
    args.extend(files.iter().map(|f| f.to_str().unwrap()));
    edited_by(apply, &args)
}

/// `sgf apply doc <ops…>` expecting a refusal that writes nothing; what it printed to stderr.
fn refused(doc: &str, ops: &[Value]) -> String {
    let dir = tempfile::tempdir().unwrap();
    let never = dir.path().join("never.sav");
    let files = edits(ops);
    let mut args = vec![doc];
    args.extend(files.iter().map(|f| f.to_str().unwrap()));
    args.extend(["-o", never.to_str().unwrap()]);
    let out = apply(&args);
    assert_eq!(out.status.code(), Some(1), "{ops:?}");
    assert!(!never.exists(), "{ops:?}");
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn apply_writes_the_edited_save_to_the_output_path() {
    let op = json!({ "type": "MoveSystem", "system": 0, "x": -150, "y": 60 });
    let (text, path) = applied(SAMPLE, &[op]);
    assert!(
        text.contains("Moved Gamma Refuge #0 from (-144.22, 57.36) to (-150, 60)"),
        "{text}"
    );
    assert!(
        text.contains("validate: 1 warning(s), 0 error(s), 2 note(s)"),
        "{text}"
    );
    assert!(
        text.contains(&format!("wrote {}", path.display())),
        "{text}"
    );
    assert!(path.is_file());
}

#[test]
fn apply_in_place_backs_up_the_original() {
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path().join("copy.sav");
    std::fs::copy(SAMPLE, &copy).unwrap();
    let copy_str = copy.to_str().unwrap();
    let file = edit(&json!({ "type": "MoveSystem", "system": 0, "x": -150, "y": 60 }));

    let out = apply(&[copy_str, file.to_str().unwrap()]);
    ok(&out);
    let text = stdout(&out);
    let backups = backups(dir.path());
    assert_eq!(backups.len(), 1, "{backups:?}");
    assert!(backups[0].starts_with("copy.sav.bak-"), "{backups:?}");
    assert!(text.contains(&format!("wrote {copy_str}")), "{text}");
    assert!(text.contains(&backups[0]), "{text}");
    assert_eq!(
        std::fs::read(dir.path().join(&backups[0])).unwrap(),
        std::fs::read(SAMPLE).unwrap(),
        "backup is not the original sample"
    );
    assert_ne!(
        std::fs::read(&copy).unwrap(),
        std::fs::read(SAMPLE).unwrap()
    );
}

/// One op of each family, on the document that takes it. A case with several ops applies
/// its files in order, so a later one can name what an earlier one made.
#[test]
fn apply_writes_an_op_of_each_family_and_the_result_validates() {
    let cases: Vec<(&str, Vec<Value>, Vec<&str>)> = vec![
        (
            SAMPLE,
            vec![json!({ "type": "NormaliseLaneLength", "a": 788, "b": 760 })],
            vec!["Normalised lane Raprix #788 <-> Kachada #760 length from 20.70131 to 20"],
        ),
        (
            SAMPLE,
            vec![
                json!({ "type": "AddNebula", "x": -57.5, "y": -305, "radius": 40, "name": "SGF_Test_Nebula" }),
                json!({ "type": "SetNebulaRadius", "index": 9, "radius": 50 }),
                json!({ "type": "RenameNebula", "index": 9, "name": "Sea of Ghosts" }),
                json!({ "type": "RemoveNebula", "index": 9 }),
            ],
            vec![
                "Added SGF Test Nebula at (-57.5, -305) radius 40; 4 systems joined",
                "radius to 50 (was 40)",
                "Renamed SGF Test Nebula to Sea of Ghosts",
                "Removed Sea of Ghosts",
            ],
        ),
        (
            SAMPLE_4_5,
            vec![json!({ "type": "SetDate", "date": "2300.01.01" })],
            vec!["Moved the date from 2201.03.25 to 2300.01.01"],
        ),
        (
            SAMPLE_4_5,
            vec![
                json!({ "type": "AddDeposit", "body": 3, "kind": "d_minerals_3" }),
                json!({ "type": "AddDeposit", "body": 0, "kind": "d_energy_2" }),
                json!({ "type": "RemoveDeposit", "deposit": 16777216 }),
            ],
            vec![
                "Added d_minerals_3 (#16777216) to planet #3",
                "Added d_energy_2 (#16777217) to star Alari system #0",
                "Removed d_minerals_3 (#16777216) from planet #3",
            ],
        ),
        (
            SAMPLE_4_5,
            vec![
                json!({ "type": "AddBodyModifier", "body": 585, "modifier": "mineral_poor",
                        "days": [-1], "feature": "pm_mineral_poor" }),
                json!({ "type": "RemoveBodyModifier", "body": 585, "modifier": "mineral_poor",
                        "feature": "pm_mineral_poor" }),
                json!({ "type": "AddBodyModifier", "body": 585,
                        "modifier": "terraforming_candidate", "days": [360], "feature": null }),
            ],
            vec![
                "Added planet feature pm_mineral_poor (mineral_poor) to Xu Nur I #585",
                "Removed planet feature pm_mineral_poor (mineral_poor) from Xu Nur I #585",
                "Added modifier terraforming_candidate to Xu Nur I #585 for 360 days",
            ],
        ),
        (
            SAMPLE_4_5,
            vec![
                json!({ "type": "SetBodyModel", "body": 585,
                        "entity": "ocean_paradise_planet_01_entity" }),
                json!({ "type": "SetBodyModel", "body": 585, "entity": null }),
            ],
            vec![
                "Gave Xu Nur I #585 the model ocean_paradise_planet_01_entity",
                "Took the model ocean_paradise_planet_01_entity off Xu Nur I #585",
            ],
        ),
        (
            SAMPLE_4_5,
            vec![
                json!({ "type": "SetBodyLandscape", "body": 585, "landscape": "pc_junkheap" }),
                json!({ "type": "SetBodyLandscape", "body": 585, "landscape": null }),
            ],
            vec![
                "Gave Xu Nur I #585 the landscape pc_junkheap",
                "Took the landscape pc_junkheap off Xu Nur I #585",
            ],
        ),
        (
            SAMPLE_4_5,
            vec![
                json!({ "type": "AddAnomaly", "body": 3,
                        "category": "asteroid_uninhabitable_category" }),
                json!({ "type": "RemoveAnomaly", "body": 3 }),
            ],
            vec![
                "Added anomaly asteroid_uninhabitable_category to planet #3, found by empire 0",
                "Removed anomaly asteroid_uninhabitable_category from planet #3",
            ],
        ),
        (
            SAMPLE_4_5,
            vec![
                json!({ "type": "SetSurveyed", "country": 0, "body": 585, "surveyed": true }),
                json!({ "type": "SetSurveyed", "country": 0, "body": 3, "surveyed": false }),
                json!({ "type": "SetSurveyedBodies", "country": 1, "bodies": [585, 749],
                        "surveyed": true }),
                json!({ "type": "AddVisitedSystem", "country": 0, "system": 12 }),
                json!({ "type": "AddVisitedSystems", "country": 0, "systems": [10, 11, 12] }),
            ],
            vec![
                "Surveyed Xu Nur I #585 for Test Empire #0",
                "Unsurveyed planet #3 for Test Empire #0",
                "Surveyed 2 bodies for empire #1",
                "Revealed Hauer #12 to Test Empire #0",
                "Revealed 2 systems to Test Empire #0",
            ],
        ),
        (
            SAMPLE_4_5,
            vec![
                json!({ "type": "MoveFleet", "fleet": 521, "system": 169, "at": [30, 12.5] }),
                json!({ "type": "DeleteFleet", "fleet": 521 }),
            ],
            vec![
                "Moved fleet #521 from Kongath #281 to Alari system #169",
                "Deleted fleet #521, with 1 army and 1 leader",
            ],
        ),
        (
            SAMPLE_4_5,
            vec![
                json!({ "type": "AddDigSite", "body": 585, "site_type": "site_lost_moments",
                        "difficulty": 1 }),
                json!({ "type": "RemoveDigSite", "site": 4 }),
            ],
            vec![
                "Added dig site site_lost_moments (#4) to Xu Nur I #585",
                "Removed dig site site_lost_moments (#4) from Xu Nur I #585",
            ],
        ),
        (
            SAMPLE_4_5,
            vec![
                json!({ "type": "RenameBody", "body": 140, "name": "Nova Terra" }),
                json!({ "type": "RenameEmpire", "country": 0, "name": "Sgf Dominion" }),
            ],
            vec![
                "Renamed Shuckon I #140 to Nova Terra",
                "Renamed Test Empire #0 to Sgf Dominion",
            ],
        ),
        (
            SAMPLE_4_5,
            vec![
                json!({ "type": "AddBody", "system": 408,
                        "spec": { "class": "pc_desert", "size": 12, "deposits": ["d_minerals_2"] },
                        "at": { "radius": 45, "angle": -60 } }),
                json!({ "type": "DeleteBody", "body": 99 }),
                json!({ "type": "RemoveColony", "body": 517 }),
            ],
            vec![
                "Added planet Meissa V #16777273 to Meissa #408 (pc_desert, size 12) at orbit 45 at 300°, with 1 deposit",
                "Deleted planet #99 and its 2 moons",
                "Removed colony #18 from Vinh III #517",
            ],
        ),
        (
            SAMPLE_4_5,
            vec![
                json!({ "type": "SetPreFtlAge", "country": 36, "age": "bronze_age" }),
                json!({ "type": "DeletePreFtl", "country": 37, "leave": { "kind": "planet" } }),
                json!({ "type": "DeletePreFtl", "country": 45, "leave": {
                    "kind": "tomb_world",
                    "class": { "class": "pc_nuked", "change": "any", "models": 5 },
                    "deposits": ["d_metal_boneyard"] } }),
            ],
            vec![
                "Set empire #36 to the pre-FTL age bronze_age",
                "Removed empire #37",
                "Removed empire #45 and left a tomb world",
            ],
        ),
        (
            SAMPLE_4_5,
            vec![add_system_op(MURA)],
            vec!["Added Mura #601 at (-292.23404, -137.62265) with 9 bodies and 1 lane"],
        ),
        (
            SCENARIO,
            vec![
                json!({ "type": "SetHeaderField", "key": "priority", "value": "7" }),
                json!({ "type": "SetSpawnWeight", "system": 0, "base": 3.0 }),
                json!({ "type": "PreventLane", "a": 0, "b": 5 }),
            ],
            vec![
                "Set header priority to 7",
                "Set the spawn weight of Gamma Refuge #0 to 3",
                "Prevented lane Gamma Refuge #0 <-> Bir #5",
            ],
        ),
    ];
    for (doc, ops, expected) in cases {
        let (text, path) = applied(doc, &ops);
        for fragment in &expected {
            assert!(text.contains(fragment), "{fragment}\n{text}");
        }
        assert_eq!(
            text.matches("wrote ").count(),
            1,
            "one save after the last op: {text}"
        );
        assert_eq!(
            sgf(&["validate", path.to_str().unwrap()]).status.code(),
            Some(0),
            "{ops:?}"
        );
    }
}

#[test]
fn apply_takes_several_files_in_order_and_a_batch_as_one_edit() {
    let (tau_ceti, fellix) = (fixture("tau_ceti"), fixture("fellix"));
    let (text, path) = applied(
        SAMPLE_4_5,
        &[
            add_system_op(MURA),
            add_system_op(&tau_ceti),
            add_system_op(&fellix),
        ],
    );
    let added: Vec<&str> = text.lines().filter(|l| l.starts_with("Added ")).collect();
    assert_eq!(added.len(), 3, "{text}");
    assert!(added[2].starts_with("Added Fellix #603"), "{text}");
    assert_eq!(
        sgf(&["validate", path.to_str().unwrap()]).status.code(),
        Some(0)
    );

    let batch = json!({
        "type": "Batch",
        "description": { "key": "ops.added", "args": { "what": "two systems" } },
        "ops": [add_system_op(MURA), add_system_op(&tau_ceti)],
    });
    let (text, _) = applied(SAMPLE_4_5, std::slice::from_ref(&batch));
    assert!(text.starts_with("Added two systems\n"), "{text}");

    let mut worded = batch;
    worded["description"] = json!("My two systems");
    let (text, _) = applied(SAMPLE_4_5, &[worded]);
    assert!(text.starts_with("My two systems\n"), "{text}");
}

#[test]
fn apply_refuses_without_writing_and_names_the_file_and_the_op() {
    let ring_segment = json!({ "type": "DeleteBody", "body": 2445 });
    let file = edit(&ring_segment);
    let dir = tempfile::tempdir().unwrap();
    let never = dir.path().join("never.sav");
    let out = apply(&[
        SAMPLE_4_5,
        file.to_str().unwrap(),
        "-o",
        never.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.starts_with(&format!("error: {}: DeleteBody: ", file.display())),
        "{err}"
    );
    assert!(err.contains("it is a ring world section"), "{err}");
    assert!(!never.exists());

    let cases = [
        (
            SAMPLE,
            json!({ "type": "AddLane", "a": 0, "b": 0, "bridge": false }),
            "itself",
        ),
        (
            SAMPLE,
            json!({ "type": "RemoveLane", "a": 0, "b": 1 }),
            "There's no lane between Gamma Refuge #0 and Grugmora #1.",
        ),
        (
            SAMPLE,
            json!({ "type": "SetNebulaRadius", "index": 99, "radius": 30 }),
            "Nebula 99 doesn't exist.",
        ),
        (
            SAMPLE,
            json!({ "type": "RenameNebula", "index": 0, "name": "" }),
            "Nothing was entered for a name.",
        ),
        (
            SAMPLE_4_5,
            json!({ "type": "RemoveDeposit", "deposit": 999999 }),
            "Deposit #999999 doesn't exist.",
        ),
        (
            SAMPLE_4_5,
            json!({ "type": "RenameBody", "body": 140, "name": "" }),
            "Nothing was entered for a name.",
        ),
        (
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/3.4.sav"),
            add_system_op(DORELLION),
            "Stellaris 4.0 or later",
        ),
        (
            SCENARIO,
            json!({ "type": "SetPreFtlAge", "country": 1, "age": "stone_age" }),
            "A scenario doesn't support this: SetPreFtlAge.",
        ),
        (
            SAMPLE_4_5,
            json!({ "type": "DeletePreFtl", "country": 0, "leave": { "kind": "planet" } }),
            "Can't remove Test Empire #0, because it isn't a pre-FTL civilisation.",
        ),
        (
            SCENARIO,
            json!({ "type": "RemoveColony", "body": 1 }),
            "A scenario doesn't support this: RemoveColony.",
        ),
    ];
    for (doc, op, message) in cases {
        let name = op["type"].as_str().unwrap().to_owned();
        let err = refused(doc, std::slice::from_ref(&op));
        assert!(err.contains(&format!(": {name}: ")), "{err}");
        assert!(err.contains(message), "{err}");
    }
}

#[test]
fn apply_refuses_a_file_that_is_not_an_op() {
    let dir = tempfile::tempdir().unwrap();
    let never = dir.path().join("never.sav");
    let never_str = never.to_str().unwrap();

    let broken = dir.path().join("broken.json");
    std::fs::write(&broken, "{ \"type\": \"MoveSystem\", ").unwrap();
    let unknown = edit(&json!({ "type": "MoveStar", "system": 0 }));
    let gone = edit(&json!({ "type": "SetSurveyed", "country": 0, "body": 3,
                             "surveyed": true, "marks": null }));
    let missing = dir.path().join("missing.json");
    for file in [
        broken.as_path(),
        unknown.as_ref(),
        gone.as_ref(),
        missing.as_path(),
    ] {
        let out = apply(&[SAMPLE, file.to_str().unwrap(), "-o", never_str]);
        assert_eq!(out.status.code(), Some(1), "{}", file.display());
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.starts_with(&format!("error: {}: ", file.display())),
            "{err}"
        );
        assert!(!never.exists());
    }
    for (file, reason) in [
        (&unknown, "unknown variant `MoveStar`"),
        (&gone, "unknown field `marks`"),
    ] {
        let out = apply(&[SAMPLE, file.to_str().unwrap(), "-o", never_str]);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains(reason), "{err}");
    }

    let out = apply(&[SAMPLE, "-o", never_str]);
    assert_eq!(out.status.code(), Some(2), "a usage error");
}

/// A refusal after edits that applied leaves the save as it was and reports none of them,
/// whether the refused op is a later file or a member of a batch.
#[test]
fn apply_writes_and_reports_nothing_when_a_later_file_or_a_batch_member_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let good = |system: u32| json!({ "type": "MoveSystem", "system": system, "x": -150, "y": 60 });
    let bad = json!({ "type": "RemoveLane", "a": 0, "b": 1 });

    let copy = dir.path().join("copy.sav");
    std::fs::copy(SAMPLE, &copy).unwrap();
    let files = edits(&[good(0), good(1), bad.clone()]);
    let out = apply(&[
        copy.to_str().unwrap(),
        files[0].to_str().unwrap(),
        files[1].to_str().unwrap(),
        files[2].to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains(&format!("{}: RemoveLane: ", files[2].display())),
        "{err}"
    );
    assert_eq!(stdout(&out), "", "no edit is reported");
    assert_eq!(
        std::fs::read(&copy).unwrap(),
        std::fs::read(SAMPLE).unwrap(),
        "the save is untouched"
    );
    assert_eq!(backups(dir.path()), Vec::<String>::new());

    let never = dir.path().join("never.sav");
    let batch = edit(&json!({
        "type": "Batch",
        "description": { "key": "ops.moved", "args": { "what": "a system and cut a lane" } },
        "ops": [good(0), bad],
    }));
    let out = apply(&[
        SAMPLE,
        batch.to_str().unwrap(),
        "-o",
        never.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains(&format!("{}: Batch: ", batch.display())),
        "{err}"
    );
    assert_eq!(stdout(&out), "");
    assert!(!never.exists());
}

/// A file that gives only what the edit is of writes what the app writes: the Shroud Seal, row 2
/// of system 14, takes back the modifier it left there, and the ruined Dyson Sphere becomes the
/// type its chain repairs it to.
#[test]
fn apply_fills_in_what_an_edit_needs_from_the_install() {
    let delete = edit(&json!({ "type": "DeleteMegastructure", "megastructure": 2 }));
    let change = edit(
        &json!({ "type": "SetMegastructureType", "megastructure": 3, "kind": "dyson_sphere_restored" }),
    );
    let files = [delete.to_str().unwrap(), change.to_str().unwrap()];
    let installed = sgf(&["gamedata", "--no-mods"]);
    if without_install(&installed) {
        return;
    }
    let (text, _) = edited(&["apply", SAMPLE_4_5, files[0], files[1], "--no-mods"]);
    assert!(
        text.starts_with(
            "Deleted megastructure #2 (Shroud Seal) in Mareenius #14, and took back 1 modifier\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("(Ruined Dyson Sphere) in Gossok #25 to Dyson Sphere\n"),
        "{text}"
    );
}

/// With no install found the edits go as their files give them, one by one or in a batch: a class
/// change with the rules of both classes in it, and a type change with the types its row may take.
#[test]
fn apply_without_an_install_takes_what_the_files_give() {
    let class = json!({ "type": "SetBodyClass", "body": 585,
        "from": { "class": "pc_barren", "change": "any", "models": 0 },
        "to": { "class": "pc_ocean", "change": "any", "models": 0 } });
    let kinds = json!({ "type": "SetMegastructureType", "megastructure": 3,
        "kind": "dyson_sphere_restored",
        "kinds": ["dyson_sphere_ruined", "dyson_sphere_restored"] });
    let batch = json!({ "type": "Batch", "description": "Both", "ops": [class, kinds] });
    let nowhere = tempfile::tempdir().unwrap();
    for ops in [vec![class, kinds], vec![batch]] {
        let files = edits(&ops);
        let out = nowhere.path().join("out.sav");
        let ran = Command::new(env!("CARGO_BIN_EXE_sgf"))
            .args(["apply", SAMPLE_4_5])
            .args(files.iter().map(AsRef::<Path>::as_ref))
            .arg("-o")
            .arg(&out)
            .env_remove("STEAM_PATH")
            .env_remove("ProgramFiles")
            .env_remove("ProgramFiles(x86)")
            .env("HOME", nowhere.path())
            .output()
            .expect("run sgf");
        ok(&ran);
        let warned = String::from_utf8_lossy(&ran.stderr).into_owned();
        assert!(warned.contains("without game data"), "{warned}");
        let page = sgf(&["validate", out.to_str().unwrap()]);
        assert_eq!(page.status.code(), Some(0));
        let written = Document::load(&out).expect("open the written save");
        let text = String::from_utf8_lossy(written.original()).into_owned();
        assert!(text.contains("type=\"dyson_sphere_restored\""));
        assert!(!text.contains("type=\"dyson_sphere_ruined\""));
        let planet = text.find("\n\t\t585=\n").expect("planet 585");
        assert!(text[planet..planet + 100].contains("planet_class=\"pc_ocean\""));
    }
}

/// An install named and not there is an error, and nothing is written.
#[test]
fn apply_refuses_an_install_it_cannot_read() {
    let dir = tempfile::tempdir().unwrap();
    let (never, gone) = (dir.path().join("never.sav"), dir.path().join("gone"));
    let file = edit(&json!({ "type": "MoveSystem", "system": 0, "x": -150, "y": 60 }));
    let out = sgf(&[
        "apply",
        SAMPLE,
        file.to_str().unwrap(),
        "--install",
        gone.to_str().unwrap(),
        "-o",
        never.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(!never.exists());
}
