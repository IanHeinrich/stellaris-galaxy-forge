//! What the installed files set for an edit's limits reaches the save through `sgf apply`.

use std::path::Path;

use serde_json::{Value, json};
use sgf_core::document::Document;

use crate::common::{SAMPLE_4_5 as SAMPLE_45, apply, edit, edited, edited_by};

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
fn apply_takes_the_limits_a_mod_sets_and_the_games_without_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for (rel, text) in [
        ("common/defines/01_mod.txt", DEFINES),
        ("localisation/english/fx_l_english.yml", "l_english:\n"),
    ] {
        let file = dir.path().join(rel);
        std::fs::create_dir_all(file.parent().expect("a folder")).expect("the install tree");
        std::fs::write(file, text).expect("an install file");
    }
    let files = edits().map(|op| edit(&op));
    let [raise, dig] = [&files[0], &files[1]].map(|file| file.to_str().expect("a UTF-8 path"));
    let install = dir.path().to_str().expect("a UTF-8 path");
    let args = [
        "apply",
        SAMPLE_45,
        raise,
        dig,
        "--install",
        install,
        "--no-mods",
    ];
    let (_, modded) = edited(&args);
    assert!(written(&modded) == raised_and_dug(6, 45));
    let (_, plain) = edited_by(apply, &[SAMPLE_45, raise, dig]);
    assert!(written(&plain) == raised_and_dug(8, 90));
}
