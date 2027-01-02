//! One binary for every integration test, so `common` builds once and all tests run in parallel.

mod common;

mod ambient_objects;
mod anomaly_choices;
mod batches;
mod belt_kinds;
mod condition_branches;
mod converted_layouts;
mod copied_from_game;
mod copied_from_game_deposits;
mod copied_from_game_start;
mod defines;
mod deposit_choices;
mod deposit_roll;
mod deposit_roll_install;
mod details;
mod details_at;
mod details_colonies;
mod details_layout;
mod details_spawn;
mod details_spawn_install;
mod details_stars;
mod details_structures;
mod dig_site_choices;
mod diplomacy;
mod disc_scales;
mod first_wins;
mod flag_catalogue;
mod flags;
mod fonts;
mod galaxy_shapes;
mod galaxy_sizes;
mod generate;
mod generate_effects;
mod generate_many;
mod generate_pinned;
mod generate_star_class;
mod governments;
mod initializer_corpus;
mod initializer_definition;
mod initializer_placements;
mod initializers;
mod inline_maths;
mod inline_script_reload;
mod install;
mod layering;
mod leader_faces;
mod leader_immortality;
mod leader_offer;
mod leader_roll;
mod leader_trait_families;
mod leaders;
mod load_progress;
mod localisation;
mod look_only_classes;
mod megastructure_body_marks;
mod megastructure_construction;
mod megastructure_cultures;
mod megastructure_host_planet;
mod megastructure_inline_scripts;
mod megastructure_layouts;
mod megastructure_layouts_added;
mod megastructure_layouts_giga;
mod megastructure_layouts_join;
mod megastructure_offers;
mod megastructure_reach;
mod megastructure_rows;
mod megastructure_swaps;
mod megastructure_type_change;
mod megastructure_views;
mod megastructures;
mod mod_names;
mod model_sprites;
mod model_sprites_install;
mod model_sprites_surfaces;
mod model_thumbnails;
mod multi_star;
mod multi_star_apart;
mod multi_star_builder;
mod naming;
mod orbitals;
mod paragon_events;
mod paragon_gray;
mod paragon_looks;
mod paragon_refusals;
mod paragon_state;
mod paragon_stories;
mod paragons;
mod pick_facts;
mod picks;
mod placing;
mod planet_disc_shapes;
mod planet_discs;
mod planet_pictures;
mod planet_view_choices;
mod planet_views;
mod playset_report;
mod powers;
mod pre_ftl;
mod precursor_intros;
mod precursor_places;
mod precursors;
mod prepare_rows;
mod prepare_seats;
mod prepare_shells;
mod prepare_sol;
mod registries;
mod relics;
mod reload;
mod roll_body;
mod sample_install_facts;
mod save_bodies;
mod saved_system_finds;
mod saved_system_rings;
mod saved_systems;
mod scenario_ruins;
mod script_words;
mod script_words_layouts;
mod script_words_structures;
mod scripts_bypasses;
mod scripts_claim_rows;
mod scripts_claims;
mod scripts_fallen;
mod scripts_lgate;
mod scripts_owners;
mod scripts_rows;
mod setting_ranges;
mod shown_body;
mod space_scale;
mod special;
mod special_clusters;
mod special_extras;
mod special_generation;
mod special_layout_bodies;
mod special_layouts;
mod special_megastructures;
mod special_menu;
mod species_faces;
mod species_traits;
mod star_discs;
mod star_placeholders;
mod station_names;
mod strategic_resources;
mod structure_worlds;
mod system_modifier_choices;
mod system_names;
mod system_radii;
mod technologies;
mod technology_chances;
mod technology_givers;
mod terraform_links;
mod textures;
mod trait_effects;
mod user_dir;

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
