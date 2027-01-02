//! Tauri shell: the commands in [`commands`] are the whole IPC surface.

pub mod bug_report;
pub mod commands;
pub mod editors;
pub mod events;
pub mod game;
pub mod known_problems;
pub mod link;
pub mod links;
pub mod log;
pub mod shared_folder;
pub mod state;
pub mod views;
pub mod watch;
pub mod web;

use sgf_gamedata::textures::Textures;
use tauri::{AppHandle, Builder, Env, Manager, RunEvent, Runtime};

/// Register state and commands. `run()` and the tests build the same app from this.
pub fn configure<R: Runtime>(builder: Builder<R>) -> Builder<R> {
    builder
        .manage(log::Log::default())
        .manage(state::document::AppState::default())
        .manage(state::game_data::GameDataState::default())
        .manage(state::backups::BackupRecords::default())
        .manage(state::saved_systems::SavedSystems::default())
        .manage(state::game_data::TextureState(Textures::new(None)))
        .manage(watch::WatchState::default())
        .manage(watch::document::DocumentWatchState::default())
        .manage(commands::UpdateState::default())
        .manage(known_problems::KnownProblemsState::default())
        .manage(bug_report::BugReportState::default())
        .manage(link::LinkState::default())
        .manage(editors::PickedProgramFile::default())
        .manage(editors::PendingProgram::default())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            commands::save_dirs,
            commands::list_campaigns,
            commands::list_campaign_saves,
            commands::list_scenarios,
            commands::scenario_painted,
            commands::save_details,
            commands::missing_paths,
            commands::document_kind,
            commands::open_document,
            commands::reload_document,
            commands::check_document_on_disk,
            commands::open_as_scenario,
            commands::new_scenario,
            commands::export_scenario,
            commands::preview_export,
            commands::get_system,
            commands::get_galaxy,
            commands::get_issues,
            commands::search,
            commands::warm_details,
            commands::save_is_unfamiliar,
            commands::get_model_uses,
            commands::apply_op,
            commands::delete_megastructure,
            commands::delete_ring_world,
            commands::get_megastructure_type_choices,
            commands::add_random_system,
            commands::add_random_systems,
            commands::show_new_systems,
            commands::add_special_system,
            commands::roll_special_cluster,
            commands::add_special_cluster,
            commands::get_special_clusters,
            commands::get_special_layouts,
            commands::reroll_system,
            commands::get_star_arrangements,
            commands::get_star_types,
            commands::file_star_class,
            commands::add_built_system,
            commands::remove_added_systems,
            commands::get_saved_systems,
            commands::preview_saved_system,
            commands::save_system,
            commands::rename_saved_system,
            commands::delete_saved_system,
            commands::export_saved_system,
            commands::import_saved_systems,
            commands::show_saved_system,
            commands::add_saved_system,
            commands::add_body,
            commands::show_new_body,
            commands::get_body_classes,
            commands::add_megastructure,
            commands::add_habitat,
            commands::add_ring_world,
            commands::get_ring_world_clearing,
            commands::get_megastructure_fits,
            commands::add_ambient_object,
            commands::add_nebula,
            commands::get_add_system_picks,
            commands::set_fe_links,
            commands::fe_zone_fit,
            commands::fe_zone_candidate_count,
            commands::header_empire_counts,
            commands::prepare_preview,
            commands::prepare_apply,
            commands::sibling_scenario_names,
            commands::check_op,
            commands::describe_op,
            commands::known_problems,
            commands::turned_off_edits,
            commands::undo,
            commands::redo,
            commands::save,
            commands::save_as,
            commands::save_copy,
            commands::list_backups,
            commands::restore_backup,
            commands::keep_backup,
            commands::open_backup_copy,
            commands::close_document,
            commands::is_cloud_save,
            commands::stellaris_pid,
            commands::is_user_dir,
            commands::load_game_data,
            commands::game_data_summary,
            commands::unload_game_data,
            commands::resume_auto_reload,
            commands::get_special_systems,
            commands::get_entity,
            commands::get_entity_source,
            commands::get_entity_schema,
            commands::get_planet_page,
            commands::get_stored_resources,
            commands::get_leaders,
            commands::get_species,
            commands::get_species_face,
            commands::get_empire_species,
            commands::get_government,
            commands::get_research,
            commands::leader_level_op,
            commands::get_map_knowledge,
            commands::survey_op,
            commands::get_leader_candidates,
            commands::get_paragons,
            commands::roll_new_leader,
            commands::get_unlisted_body,
            commands::planet_move_targets,
            commands::planet_move_check,
            commands::planet_move_op,
            commands::copy_bodies,
            commands::paste_bodies_op,
            commands::renumber_wormhole_op,
            commands::get_scenario_owners,
            commands::get_scenario_bypasses,
            commands::open_script,
            commands::editor_choices,
            commands::open_in_editor,
            commands::choose_editor_program,
            commands::answer_editor_chooser,
            commands::open_url,
            commands::paint_mod,
            commands::stellaris_language,
            commands::workshop_links,
            commands::get_system_scripts,
            commands::get_names,
            commands::get_game_texts,
            commands::get_raw_names,
            commands::resolve_names,
            commands::get_star_classes,
            commands::get_generator_star_classes,
            commands::get_deposits,
            commands::get_deposit_choices,
            commands::get_deposit_types,
            commands::get_modifiers,
            commands::get_colony_types,
            commands::get_bypasses,
            commands::get_initializers,
            commands::get_initializer_definition,
            commands::get_galaxy_shapes,
            commands::get_precursors,
            commands::get_pre_ftl_ages,
            commands::pre_ftl_age_op,
            commands::nuke_pre_ftl_op,
            commands::get_empire_precursors,
            commands::get_precursor_planets,
            commands::add_precursor_op,
            commands::remove_precursor_op,
            commands::get_flag_groups,
            commands::get_flags_in,
            commands::search_flags,
            commands::get_flag,
            commands::get_map_colors,
            commands::get_map_color_source,
            commands::get_flag_parts,
            commands::get_planet_classes,
            commands::get_terraform_candidates,
            commands::get_modifier_choices,
            commands::get_system_modifier_choices,
            commands::get_anomaly_choices,
            commands::get_dig_site_choices,
            commands::get_planet_models,
            commands::get_planet_landscapes,
            commands::get_starbase_levels,
            commands::get_megastructure_types,
            commands::get_ambient_object_types,
            commands::get_ship_sizes,
            commands::get_country_types,
            commands::get_strategic_resources,
            commands::get_relic_defs,
            commands::get_relics,
            commands::get_diplomacy,
            commands::get_powers,
            commands::get_standings,
            commands::get_war_in_heaven,
            commands::get_war,
            commands::get_federation,
            commands::get_leader_classes,
            commands::get_leader_traits,
            commands::get_species_traits,
            commands::get_leader_tiers,
            commands::get_council_positions,
            commands::get_ethics,
            commands::get_authorities,
            commands::get_civics,
            commands::get_technologies,
            commands::get_resource_icons,
            commands::get_lgate_outcome_mods,
            commands::get_textures,
            commands::get_map_font,
            commands::get_system_details,
            commands::get_system_roll,
            commands::get_class_rolls,
            commands::check_for_update,
            commands::download_update,
            commands::install_update,
            commands::allow_known_problems,
            commands::log_failure,
            commands::log_app_error,
            commands::bug_report,
            commands::bug_report_files,
            commands::send_bug_report,
            commands::cancel_bug_report,
            commands::take_link,
            commands::crashed_last_time,
            commands::edit_crashed,
            commands::open_log_folder,
            commands::open_new_issue,
        ])
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut env = Env::default();
    let link = link::Link::take_from(&mut env.args_os);
    let app = configure(tauri::Builder::default())
        // In place of Tauri's own, whose arguments the app gets again when it restarts for an
        // update.
        .manage(env)
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .build(tauri::generate_context!())
        .expect("error while building tauri application");
    let links = app.path().app_cache_dir().map(|dir| dir.join("links"));
    // Before the log, which would take this launch for a run of the app.
    if let (Some(link), Ok(folder)) = (link, &links)
        && link::hand_over(folder, link, link::WAIT)
    {
        return;
    }
    log::start(app.handle());
    log::catch_panics(app.handle());
    // Not in a setup hook, which runs once the window is up and may already have sent a command.
    if let Some(origin) = known_problems::Origin::of_build(app.handle()) {
        app.state::<known_problems::KnownProblemsState>()
            .read_from(origin);
    }
    let bug_reports = app.state::<bug_report::BugReportState>();
    bug_reports.send_to(bug_report::Origin::of_build());
    if let Ok(dir) = app.path().app_cache_dir() {
        bug_reports.copy_to(dir.join("bug-report"));
    }
    if let Ok(dir) = app.path().app_local_data_dir() {
        app.state::<state::backups::BackupRecords>()
            .keep_in(dir.join("backup-records.json"));
    }
    if let Ok(dir) = app.path().app_data_dir() {
        app.state::<state::saved_systems::SavedSystems>()
            .keep_in(dir.join("my-systems"));
    }
    if let Some(link) = link {
        link::open(app.handle(), link);
    }
    if let Ok(folder) = links {
        link::take_over_from(app.handle(), folder);
    }
    app.run(|app, event| match event {
        RunEvent::Exit => {
            closing(app);
        }
        #[cfg(target_os = "macos")]
        RunEvent::Opened { urls } => {
            for link in urls
                .iter()
                .filter_map(|url| link::Link::parse(url.as_str()))
            {
                link::open(app, link);
            }
        }
        _ => {}
    });
}

/// What the app does last, whether it exits or an installer ends it. Returns whether this run had
/// crashed, for [`log::Log::reopen`] when it goes on after all.
pub fn closing<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.state::<state::backups::BackupRecords>().flushed();
    app.state::<log::Log>().close()
}
