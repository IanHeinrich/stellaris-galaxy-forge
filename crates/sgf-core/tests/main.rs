//! The integration tests as one binary, so `common` builds once and every test runs in parallel.

mod common;

mod archive;
mod backup_copies;
mod backup_keep;
mod backup_records;
mod backups;
mod cepheus;
mod constants;
mod cst;
mod cst_lookup;
mod cygnus;
mod details;
mod details_fleets;
mod details_geometry;
mod details_layout;
mod details_structures;
mod details_systems;
mod emit;
mod entity;
mod entity_edits;
mod escaped_quotes;
mod export;
mod export_paint;
mod export_paint_seats;
mod export_write;
mod fe_links;
mod fe_links_rules;
mod fe_zone_fit;
mod fe_zones;
mod galaxy;
mod game_setup;
mod guards;
mod header_counts;
mod header_list;
mod index;
mod issues;
mod known_problems;
mod leader_roster;
mod leaders;
mod line_endings;
mod map_knowledge;
mod marauders;
mod op_descriptions;
mod op_kinds;
mod op_sequences;
mod op_sequences_empires;
mod op_switches;
mod ops_add_body;
mod ops_add_habitat;
mod ops_add_megastructure;
mod ops_add_megastructure_construction;
mod ops_add_megastructure_planet;
mod ops_add_megastructure_planet_change;
mod ops_add_multi_star_system;
mod ops_add_ring_world;
mod ops_add_special_system;
mod ops_add_special_system_counts;
mod ops_add_special_system_flags;
mod ops_add_special_system_names;
mod ops_add_special_system_refusals;
mod ops_add_system;
mod ops_add_system_ids;
mod ops_add_system_refusals;
mod ops_add_systems;
mod ops_add_systems_extras;
mod ops_add_systems_megastructures;
mod ops_anomaly;
mod ops_belts;
mod ops_black_hole_names;
mod ops_bodies;
mod ops_bodies_orbitals;
mod ops_body_parents;
mod ops_copy_planet;
mod ops_delete_fleet;
mod ops_delete_megastructure;
mod ops_delete_ring_world;
mod ops_delete_system;
mod ops_delete_system_contents;
mod ops_delete_system_refusals;
mod ops_deposit_slots;
mod ops_deposits;
mod ops_dig_site;
mod ops_empire_name;
mod ops_event_target;
mod ops_flag;
mod ops_flag_holders;
mod ops_galaxy_setting;
mod ops_government;
mod ops_gray;
mod ops_header;
mod ops_history;
mod ops_lane_lengths;
mod ops_lanes;
mod ops_leader;
mod ops_leader_release;
mod ops_leader_roster;
mod ops_leader_traits;
mod ops_lgate;
mod ops_map_colors;
mod ops_move_fleet;
mod ops_move_megastructure;
mod ops_move_planet;
mod ops_move_planet_stations;
mod ops_move_planet_targets;
mod ops_move_wormhole;
mod ops_nebula;
mod ops_nebula_add_remove;
mod ops_nebula_footprint;
mod ops_nebula_names;
mod ops_orbital_lines;
mod ops_paragon;
mod ops_paragon_stories;
mod ops_planet_class;
mod ops_planet_entity;
mod ops_planet_landscape;
mod ops_planet_megastructures;
mod ops_planet_modifier;
mod ops_planet_ring;
mod ops_planet_size;
mod ops_pre_ftl;
mod ops_precursor;
mod ops_precursor_planet;
mod ops_prevent;
mod ops_remove_added_system;
mod ops_remove_added_system_inverse;
mod ops_remove_planet;
mod ops_remove_planet_restore;
mod ops_rename_added_system;
mod ops_rename_planet;
mod ops_replace_added_system;
mod ops_rotate_systems;
mod ops_scenario_bulk;
mod ops_scenario_history;
mod ops_scenario_incremental;
mod ops_scenario_initializers;
mod ops_scenario_lanes;
mod ops_scenario_placements;
mod ops_scenario_positions;
mod ops_scenario_scale;
mod ops_scenario_systems;
mod ops_scenario_systems_bulk;
mod ops_set_date;
mod ops_set_megastructure_type;
mod ops_set_system_owner;
mod ops_set_system_owner_batch;
mod ops_set_system_owner_colonies;
mod ops_set_system_owner_unowned;
mod ops_shared_bodies;
mod ops_slot_registry;
mod ops_spawn_read;
mod ops_spawn_refusals;
mod ops_spawn_weight;
mod ops_star_class;
mod ops_stored_resource;
mod ops_surveyed;
mod ops_swap;
mod ops_system_height;
mod ops_visited;
mod ops_wormhole_pair;
mod ops_wormhole_pair_renumber;
mod orbit_rules;
mod overlay;
mod overlay_model;
mod placements;
mod planet_page;
mod prepare_zones;
mod references;
mod references_links;
mod save_queries;
mod save_write;
mod scenario;
mod scenario_files;
mod scenario_paint;
mod scenario_paint_refusals;
mod scenario_paint_weights;
mod scenario_provenance;
mod scenario_variables;
mod search;
mod system_owner;
mod user_dir;
mod validator;
mod waylines;
mod wormhole_pairs;

#[test]
fn every_test_file_is_declared_here() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let declared = include_str!("main.rs");
    let own_targets: Vec<&str> = include_str!("../Cargo.toml")
        .lines()
        .filter_map(|line| line.strip_prefix("path = \"tests/")?.strip_suffix(".rs\""))
        .collect();
    let mut missing: Vec<String> = std::fs::read_dir(&dir)
        .expect("read the tests directory")
        .map(|entry| entry.expect("a directory entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .filter_map(|path| Some(path.file_stem()?.to_str()?.to_owned()))
        .filter(|stem| !own_targets.contains(&stem.as_str()))
        .filter(|stem| !declared.lines().any(|line| line == format!("mod {stem};")))
        .collect();
    missing.sort();
    assert!(
        missing.is_empty(),
        "tests/main.rs does not declare these test files, so they never run: {missing:?}"
    );
}
