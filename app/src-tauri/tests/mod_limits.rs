//! What the installed files set for an edit's limits reaches the save through `apply_op`.

use std::path::Path;

use serde_json::{Value, json};
use sgf_core::document::Document;

use crate::common::{SAMPLE_45, hand_written, invoke, opened};

/// The top leader level and a dig site's days as a mod sets them.
const DEFINES: &str =
    "NGameplay = {\n\tLEADER_MAX_SKILL_CAP = 7\n\tARCHAEOLOGICAL_SITE_DISCOVERY_DAYS = 45\n}\n";

/// A raise and a new dig site as the app and an edit file give them, without their limits.
fn edits() -> [Value; 2] {
    [
        json!({ "type": "SetLeaderLevel", "leader": 587_202_589, "level": 9 }),
        json!({ "type": "AddDigSite", "body": 585, "site_type": "site_ancient_battlefield",
            "difficulty": 1 }),
    ]
}

/// The gamestate after `ops`, applied one by one with the install of `files` loaded.
fn applied(files: &[(&str, &str)], ops: &[Value]) -> String {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let install = hand_written(dir.path(), files);
    std::fs::create_dir_all(install.join("common")).expect("the common folder");
    let w = opened(SAMPLE_45);
    let load = json!({ "installPath": install, "mods": false });
    invoke::<Value>(&w, "load_game_data", load).expect("the game data");
    for op in ops {
        invoke::<Value>(&w, "apply_op", json!({ "op": op })).expect("the edit");
    }
    let copy = dir.path().join("copy.sav");
    invoke::<Value>(&w, "save_copy", json!({ "path": copy })).expect("a copy");
    written(&copy)
}

/// The 4.5 sample's gamestate with leader #587202589, who has an offer waiting, raised to level 9
/// with `picks` more picks, and a dig site on planet #585 that waits `days`.
fn raised_and_dug(picks: u32, days: u32) -> String {
    let doc = Document::load(SAMPLE_45).expect("the sample opens");
    let text = String::from_utf8(doc.original().to_vec()).expect("a text save");
    let swap = |text: String, from: &str, old: &str, new: &str| {
        let at = text.find(from).expect("the entity");
        let at = at + text[at..].find(old).expect("the lines");
        format!("{}{new}{}", &text[..at], &text[at + old.len()..])
    };
    let offer = "\t\tavailable_trait=\"leader_trait_spycraft\"\n\t\tavailable_trait=\"leader_trait_politician\"\n";
    let text = swap(
        text,
        "\n\t587202589=\n",
        &format!("{offer}\t\tlevel=1\n"),
        &format!("\t\tavailable_trait_selections={picks}\n{offer}\t\tlevel=9\n"),
    );
    let site = [
        "\t\t4=",
        "\t\t{",
        "\t\t\tlocation=",
        "\t\t\t{",
        "\t\t\t\ttype=2",
        "\t\t\t\tid=585",
        "\t\t\t}",
        "\t\t\tlast_excavator_country=4294967295",
        "\t\t\texcavator_fleet=4294967295",
        "\t\t\ttype=\"site_ancient_battlefield\"",
        "\t\t\tindex=0",
        "\t\t\tclues=0",
        "\t\t\tlast_roll=0",
        &format!("\t\t\tdays_left={days}"),
        "\t\t\tdifficulty=1",
        "\t\t}",
        "\t}\n}\n",
    ];
    swap(
        text,
        "\narchaeological_sites=\n",
        "\t}\n}\n",
        &site.join("\n"),
    )
}

fn written(path: &Path) -> String {
    let doc = Document::load(path).expect("the written save opens");
    String::from_utf8(doc.original().to_vec()).expect("a text save")
}

#[test]
fn an_edit_takes_the_limits_a_mod_sets_and_the_games_without_one() {
    let modded = [("common/defines/01_mod.txt", DEFINES)];
    assert!(applied(&modded, &edits()) == raised_and_dug(6, 45));
    assert!(applied(&[], &edits()) == raised_and_dug(8, 90));
}

#[test]
fn a_precursors_dig_site_waits_the_days_a_mod_sets() {
    let start = json!({ "type": "AddPrecursor", "country": 0, "precursor": "precursor_1",
        "body": 585, "start": { "country_flags": [], "event_chains": [], "planet": { "dig_site":
            { "site_type": "site_ancient_battlefield", "difficulty": 1 } } } });
    let waits = |files: &[(&str, &str)]| {
        let text = applied(files, std::slice::from_ref(&start));
        let (_, sites) = (text.split_once("\narchaeological_sites=\n")).expect("the sites");
        let (_, site) = sites.split_once("\t\t\t\tid=585\n").expect("the site");
        let (_, days) = site.split_once("days_left=").expect("its days");
        days.lines().next().map(str::to_owned)
    };
    let modded = [("common/defines/01_mod.txt", DEFINES)];
    assert_eq!(waits(&modded).as_deref(), Some("45"));
    assert_eq!(waits(&[]).as_deref(), Some("90"));
}

#[test]
fn an_edit_that_names_its_limits_keeps_them() {
    let [mut raise, mut dig] = edits();
    raise["top_level"] = json!(5);
    dig["days"] = json!(12);
    let modded = [("common/defines/01_mod.txt", DEFINES)];
    assert!(applied(&modded, &[raise, dig]) == raised_and_dug(4, 12));
}
