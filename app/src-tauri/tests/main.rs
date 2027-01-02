//! One binary for every integration test, so `common` builds once and all tests run in parallel.

mod common;

mod add_body;
mod add_habitat;
mod add_megastructure;
mod add_ring_world;
mod add_system;
mod ambient_object;
mod backups;
mod bug_report;
mod built_system;
mod capabilities;
mod constants;
mod copy_planet;
mod delete_megastructure;
mod delete_ring_world;
mod document_watch;
mod edit;
mod editors;
mod entity;
mod flags;
mod gamedata;
mod handlers;
mod known_problems;
mod link;
mod listing;
mod megastructure_fits;
mod mod_limits;
mod move_planet;
mod nebula;
mod paint;
mod patch_day;
mod pre_ftl;
mod precursor;
mod prepare;
mod remove_planet;
mod save_links;
mod saved_systems;
mod scenario;
mod send_bug_report;
mod session;
mod set_system_owner;
mod shown_body;
mod shown_system;
mod system_modifier;
mod update;

#[test]
fn every_test_file_is_declared_in_main() {
    use std::path::Path;

    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let main_rs = include_str!("main.rs");
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("tests directory reads") {
        let entry = entry.expect("directory entry reads");
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap();
        if stem == "main" {
            continue;
        }
        let declared = main_rs
            .lines()
            .any(|line| line.trim() == format!("mod {stem};"));
        if !declared {
            missing.push(stem.to_string());
        }
    }
    assert!(
        missing.is_empty(),
        "tests/{{{}}}.rs missing a `mod` declaration in tests/main.rs",
        missing.join(", ")
    );
}
