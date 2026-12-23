//! Loading the install's game data, and serving what the loaded data holds.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use sgf_core::message::Message;
use sgf_core::projections::name::NameTemplate;
use sgf_core::views::{ErrorKind, ProgressPhase, SgfError};
use sgf_gamedata::ambient_object_views::AmbientObjectView;
use sgf_gamedata::anomaly_choices::AnomalyChoice;
use sgf_gamedata::choices::AskedBody;
use sgf_gamedata::deposit_choices::DepositChoice;
use sgf_gamedata::dig_site_choices::DigSiteChoice;
use sgf_gamedata::flag_catalogue::view::{FlagGroupCount, FlagRow, FlagView};
use sgf_gamedata::flag_catalogue::{FlagGroup, FlagLevel};
use sgf_gamedata::install::discovery;
use sgf_gamedata::megastructure_views::MegastructureView;
use sgf_gamedata::modifier_choices::ModifierChoice;
use sgf_gamedata::planet_landscapes::PlanetLandscapeChoice;
use sgf_gamedata::planet_models::PlanetModelChoice;
use sgf_gamedata::planet_views::{ColonyTypeView, DepositTypeView, ModifierView};
use sgf_gamedata::registries::bypasses::BypassDef;
use sgf_gamedata::scripts::LGateModTouch;
use sgf_gamedata::textures::TextureView;
use sgf_gamedata::views::{
    AuthorityView, CivicView, CouncilPositionView, CountryTypeView, DepositView, EthicView,
    FlagParts, GalaxyShapeView, GameDataSummary, InitializerDefinition, InitializerView,
    LeaderClassView, LeaderTierView, LeaderTraitView, MapColor, PaintModView, PlanetClassView,
    PrecursorView, ResourceIcon, ShipSizeView, SpeciesTraitView, StarClassView, StarbaseLevelView,
    StrategicResourceView, TerraformCandidateView,
};
use sgf_gamedata::{GameData, LoadOptions, Meter, Phase, Reading};
use tauri::{AppHandle, Manager, Runtime, State};

use super::{DONE, blocking, load_error, progress, refit_open_session};
use crate::state::{GameDataState, TextureState};
use crate::{known_problems, log, watch};

/// Read the install (discovered through Steam unless `install_path` is given) and the
/// mods the playset in the user folder enables (`user_dir`, else the one the install's
/// launcher settings name, else the default), replacing any loaded game data. Emits
/// `sgf://progress`.
#[tauri::command]
pub async fn load_game_data<R: Runtime>(
    app: AppHandle<R>,
    install_path: Option<String>,
    user_dir: Option<String>,
    language: Option<String>,
    mods: Option<bool>,
) -> Result<GameDataSummary, SgfError> {
    let opts = LoadOptions {
        install: install_path.map(PathBuf::from),
        user_dir: user_dir.map(PathBuf::from),
        language: language.unwrap_or_else(|| LoadOptions::default().language),
        mods: mods.unwrap_or(LoadOptions::default().mods),
    };
    let started = Instant::now();
    let task_app = app.clone();
    let gd = blocking(move || {
        let mut report = |reading: Reading| {
            let phase = match reading.phase {
                Phase::Discover => ProgressPhase::Discover,
                Phase::Definitions => ProgressPhase::Definitions,
                Phase::Localisation => ProgressPhase::Localisation,
            };
            progress(&task_app, phase, reading.fraction);
        };
        sgf_gamedata::load(&opts, Meter::new(&mut report)).map_err(load_error)
    })
    .await??;
    let gd = Arc::new(gd);
    app.state::<GameDataState>().store(Some(Arc::clone(&gd)));
    refit_open_session(&app);
    known_problems::follow_install(&app);
    watch::start(&app, &gd);
    log::note(&app, &loaded_line(&gd, started.elapsed()));
    let summary = summary(&app, &gd);
    progress(&app, ProgressPhase::Done, DONE);
    Ok(summary)
}

fn loaded_line(gd: &GameData, took: Duration) -> String {
    let mods = log::mods(gd);
    format!(
        "Game data loaded, {:.1} s: {}, in {}, mods ({}){}{}",
        took.as_secs_f64(),
        log::game_version(gd),
        gd.loc.language,
        mods.len(),
        if mods.is_empty() { "" } else { ": " },
        mods.join(", ")
    )
}

#[tauri::command]
pub fn game_data_summary<R: Runtime>(app: AppHandle<R>) -> Option<GameDataSummary> {
    let gd = app.state::<GameDataState>().loaded()?;
    Some(summary(&app, &gd))
}

#[tauri::command(async)]
pub fn unload_game_data<R: Runtime>(app: AppHandle<R>) {
    watch::stop(&app);
    app.state::<GameDataState>().store(None);
    refit_open_session(&app);
    known_problems::follow_install(&app);
}

/// Rebuild again after the auto-reload breaker paused the watcher; nothing
/// when no game data is loaded.
#[tauri::command]
pub fn resume_auto_reload<R: Runtime>(app: AppHandle<R>) {
    watch::resume(&app);
}

/// The counts, plus what only the shell knows: the generation and the watcher.
fn summary<R: Runtime>(app: &AppHandle<R>, gd: &GameData) -> GameDataSummary {
    GameDataSummary {
        generation: app.state::<GameDataState>().generation(),
        watch: watch::view(app),
        ..GameDataSummary::from(gd)
    }
}

/// Where Paint a Galaxy is on this machine, from the launcher's files alone, so it is known
/// before game data loads. The files are read in `user_dir` when given, else in the loaded
/// game data's user folder, else in the one the launcher settings of the install
/// (`install_path`, else discovered) name. `None` when the launcher lists no copy, or there
/// is no user folder.
#[tauri::command]
pub async fn paint_mod<R: Runtime>(
    app: AppHandle<R>,
    install_path: Option<String>,
    user_dir: Option<String>,
) -> Result<Option<PaintModView>, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    blocking(move || {
        PaintModView::find(
            gd.as_deref(),
            user_dir.as_deref().map(Path::new),
            install_path.as_deref().map(Path::new),
        )
    })
    .await
}

/// The language Stellaris is set to: the folder name behind `l_russian` in
/// `pdx_settings.txt`, else `settings.txt`, of the user folder, as `russian`. The folder is
/// the one `load_game_data` would read for the same `install_path` and `user_dir`, never the
/// loaded game data's. `None` when there is no user folder or neither file names a language.
#[tauri::command]
pub async fn stellaris_language(
    install_path: Option<String>,
    user_dir: Option<String>,
) -> Result<Option<String>, SgfError> {
    blocking(move || {
        discovery::stellaris_language(
            user_dir.as_deref().map(Path::new),
            install_path.as_deref().map(Path::new),
        )
    })
    .await
}

/// The localised text of each key the loaded localisation knows; empty without game data.
#[tauri::command(async)]
pub fn get_names(
    game_data: State<'_, GameDataState>,
    keys: Vec<String>,
) -> HashMap<String, String> {
    let Some(gd) = game_data.loaded() else {
        return HashMap::new();
    };
    keys.into_iter()
        .filter_map(|key| gd.loc.get(&key).map(|name| (key, name)))
        .collect()
}

/// The localised text of each key with the game's `£icon£` and `§X`…`§!` markup kept; empty
/// without game data.
#[tauri::command(async)]
pub fn get_game_texts(
    game_data: State<'_, GameDataState>,
    keys: Vec<String>,
) -> HashMap<String, String> {
    let Some(gd) = game_data.loaded() else {
        return HashMap::new();
    };
    keys.into_iter()
        .filter_map(|key| gd.loc.rich(&key).map(|text| (key, text)))
        .collect()
}

/// Each key's localisation entry as written, its `$KEY$` references kept, for a name format
/// the app fills in itself; only the keys the loaded localisation has; empty without game data.
#[tauri::command(async)]
pub fn get_raw_names(
    game_data: State<'_, GameDataState>,
    keys: Vec<String>,
) -> HashMap<String, String> {
    let Some(gd) = game_data.loaded() else {
        return HashMap::new();
    };
    keys.into_iter()
        .filter_map(|key| gd.loc.raw(&key).map(|text| (key, text.to_owned())))
        .collect()
}

/// Each templated name as the game shows it; without game data, its save stand-in.
#[tauri::command]
pub async fn resolve_names(
    game_data: State<'_, GameDataState>,
    names: Vec<NameTemplate>,
) -> Result<Vec<String>, SgfError> {
    let gd = game_data.loaded();
    blocking(move || match gd {
        Some(gd) => names.iter().map(|n| gd.loc.resolve_template(n)).collect(),
        None => names.iter().map(NameTemplate::stand_in).collect(),
    })
    .await
}

#[tauri::command(async)]
pub fn get_star_classes(game_data: State<'_, GameDataState>) -> Vec<StarClassView> {
    game_data.loaded().map_or_else(Vec::new, |gd| {
        gd.star_classes
            .iter()
            .map(|sc| StarClassView::new(sc, &gd.loc))
            .collect()
    })
}

#[tauri::command(async)]
pub fn get_deposits(game_data: State<'_, GameDataState>) -> Vec<DepositView> {
    game_data.loaded().map_or_else(Vec::new, |gd| {
        gd.deposits.iter().map(DepositView::from).collect()
    })
}

/// Every deposit type but the null one, by key, with its family, its
/// category and whether the game's roll could place it on a body of planet class `class`
/// and `size`, a moon when `moon`, that holds the deposit types `deposits`; empty without
/// game data. Without a `class` none is usual, and without a `size` a type is usual when it
/// fits at any size the class draws.
#[tauri::command(async)]
pub fn get_deposit_choices(
    game_data: State<'_, GameDataState>,
    class: Option<String>,
    size: Option<u32>,
    moon: bool,
    deposits: Vec<String>,
) -> Vec<DepositChoice> {
    game_data.loaded().map_or_else(Vec::new, |gd| {
        let asked = AskedBody {
            class: class.as_deref(),
            size,
            moon,
        };
        gd.deposit_choices(&asked, &deposits)
    })
}

/// The planet page's row for each deposit type the install defines; empty without game data.
#[tauri::command(async)]
pub fn get_deposit_types(
    game_data: State<'_, GameDataState>,
    keys: Vec<String>,
) -> Vec<DepositTypeView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.deposit_type_views(&keys))
}

/// Every modifier a planet's page offers to add; empty without game data.
#[tauri::command(async)]
pub fn get_modifier_choices(game_data: State<'_, GameDataState>) -> Vec<ModifierChoice> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.modifier_choices())
}

/// Every modifier a scenario system's page offers to add, with each of `present`, the
/// modifiers its file already holds, that the install defines; empty without game data.
#[tauri::command(async)]
pub fn get_system_modifier_choices(
    game_data: State<'_, GameDataState>,
    present: Vec<String>,
) -> Vec<ModifierChoice> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.system_modifier_choices(&present))
}

/// Every anomaly category a planet's page offers to add, each usual when its spawn chance is
/// above zero for a body of `class`, `size` and `moon`; empty without game data.
#[tauri::command(async)]
pub fn get_anomaly_choices(
    game_data: State<'_, GameDataState>,
    class: Option<String>,
    size: Option<u32>,
    moon: bool,
) -> Vec<AnomalyChoice> {
    game_data.loaded().map_or_else(Vec::new, |gd| {
        gd.anomaly_choices(&AskedBody {
            class: class.as_deref(),
            size,
            moon,
        })
    })
}

/// Every archaeological dig site type a planet's page offers to add; empty without game data.
#[tauri::command(async)]
pub fn get_dig_site_choices(game_data: State<'_, GameDataState>) -> Vec<DigSiteChoice> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.dig_site_choices())
}

/// Every model a planet's page offers, with the classes each is used on; empty without game
/// data.
#[tauri::command(async)]
pub fn get_planet_models(game_data: State<'_, GameDataState>) -> Vec<PlanetModelChoice> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.planet_model_choices())
}

/// Every landscape a body's page offers, with the classes that show each on their own; empty
/// without game data.
#[tauri::command(async)]
pub fn get_planet_landscapes(game_data: State<'_, GameDataState>) -> Vec<PlanetLandscapeChoice> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.planet_landscape_choices())
}

/// Each planet (`pm_*`) or timed modifier the install defines; empty without game data.
#[tauri::command(async)]
pub fn get_modifiers(game_data: State<'_, GameDataState>, keys: Vec<String>) -> Vec<ModifierView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.modifier_views(&keys))
}

/// Each colony designation the install defines; empty without game data.
#[tauri::command(async)]
pub fn get_colony_types(
    game_data: State<'_, GameDataState>,
    keys: Vec<String>,
) -> Vec<ColonyTypeView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.colony_type_views(&keys))
}

#[tauri::command(async)]
pub fn get_bypasses(game_data: State<'_, GameDataState>) -> Vec<BypassDef> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.bypasses.iter().cloned().collect())
}

#[tauri::command(async)]
pub fn get_initializers(game_data: State<'_, GameDataState>) -> Vec<InitializerView> {
    game_data.loaded().map_or_else(Vec::new, |gd| {
        gd.initializers
            .iter()
            .map(|i| InitializerView::new(i, &gd))
            .collect()
    })
}

/// Initializer `name`'s definition as the file that won it writes it, with its file and line.
#[tauri::command(async)]
pub fn get_initializer_definition(
    game_data: State<'_, GameDataState>,
    name: String,
) -> Result<InitializerDefinition, SgfError> {
    let gd = game_data
        .loaded()
        .ok_or_else(|| SgfError::no_game_data(Message::new("errors.action.show_initializer")))?;
    InitializerDefinition::read(&gd, &name).ok_or_else(|| {
        SgfError::new(
            ErrorKind::NotFound,
            Message::new("errors.app.no_initializer").arg("name", &name),
        )
    })
}

#[tauri::command(async)]
pub fn get_galaxy_shapes(game_data: State<'_, GameDataState>) -> Vec<GalaxyShapeView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.galaxy_shape_views())
}

#[tauri::command(async)]
pub fn get_precursors(game_data: State<'_, GameDataState>) -> Vec<PrecursorView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.precursor_views())
}

/// The flag picker's groups for `level` that hold a flag, with how many each holds; empty
/// without game data.
#[tauri::command(async)]
pub fn get_flag_groups(
    game_data: State<'_, GameDataState>,
    level: FlagLevel,
) -> Vec<FlagGroupCount> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.flag_groups(level))
}

/// The flags of `level` in `group`, in name order; empty without game data.
#[tauri::command(async)]
pub fn get_flags_in(
    game_data: State<'_, GameDataState>,
    level: FlagLevel,
    group: FlagGroup,
) -> Vec<FlagRow> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.flags_in(level, &group))
}

/// The flags of `level` whose name or label holds `text`, those that start with it first;
/// empty without game data.
#[tauri::command(async)]
pub fn search_flags(
    game_data: State<'_, GameDataState>,
    level: FlagLevel,
    text: String,
) -> Vec<FlagRow> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.search_flags(level, &text))
}

/// The flag `name` of `level` with every script that sets, tests or removes it; `None`
/// without game data, and for a name nothing in the playset uses.
#[tauri::command(async)]
pub fn get_flag(
    game_data: State<'_, GameDataState>,
    level: FlagLevel,
    name: String,
) -> Option<FlagView> {
    game_data.loaded().and_then(|gd| gd.flag(level, &name))
}

#[tauri::command(async)]
pub fn get_map_colors(game_data: State<'_, GameDataState>) -> Vec<MapColor> {
    game_data.loaded().map_or_else(Vec::new, |gd| {
        gd.colors.entries.iter().map(MapColor::from).collect()
    })
}

/// The mod whose `flags/colors.txt` the palette comes from; `None` for vanilla's, or without
/// game data.
#[tauri::command(async)]
pub fn get_map_color_source(game_data: State<'_, GameDataState>) -> Option<String> {
    game_data.loaded().and_then(|gd| gd.colors.source.clone())
}

/// Every emblem category and background of the loaded game data's `flags/`; empty without it.
#[tauri::command(async)]
pub fn get_flag_parts(game_data: State<'_, GameDataState>) -> FlagParts {
    game_data
        .loaded()
        .map_or_else(FlagParts::default, |gd| FlagParts::from(&*gd.flags))
}

#[tauri::command(async)]
pub fn get_planet_classes(game_data: State<'_, GameDataState>) -> Vec<PlanetClassView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.planet_class_views())
}

/// Every terraforming candidate modifier, with what terraforming a planet that has it needs.
#[tauri::command(async)]
pub fn get_terraform_candidates(
    game_data: State<'_, GameDataState>,
) -> Vec<TerraformCandidateView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.terraform_candidate_views())
}

#[tauri::command(async)]
pub fn get_starbase_levels(game_data: State<'_, GameDataState>) -> Vec<StarbaseLevelView> {
    game_data.loaded().map_or_else(Vec::new, |gd| {
        gd.starbase_levels
            .iter()
            .map(StarbaseLevelView::from)
            .collect()
    })
}

/// Every megastructure type, with its models, placement, offer, effects and construction
/// named.
#[tauri::command(async)]
pub fn get_megastructure_types(game_data: State<'_, GameDataState>) -> Vec<MegastructureView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.megastructure_views())
}

/// Every ambient object, with its name, its model's portrait and the initializers that place
/// it. The first call reads each model to find its portrait.
#[tauri::command(async)]
pub fn get_ambient_object_types(game_data: State<'_, GameDataState>) -> Vec<AmbientObjectView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.ambient_object_views())
}

#[tauri::command(async)]
pub fn get_ship_sizes(game_data: State<'_, GameDataState>) -> Vec<ShipSizeView> {
    game_data.loaded().map_or_else(Vec::new, |gd| {
        gd.ship_sizes.iter().map(ShipSizeView::from).collect()
    })
}

#[tauri::command(async)]
pub fn get_country_types(game_data: State<'_, GameDataState>) -> Vec<CountryTypeView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.country_type_views())
}

/// The keys of the ages a pre-FTL civilisation goes through, first to last.
#[tauri::command(async)]
pub fn get_pre_ftl_ages(game_data: State<'_, GameDataState>) -> Vec<String> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.pre_ftl_age_keys())
}

/// Every resource an empire can store, in definition order.
#[tauri::command(async)]
pub fn get_strategic_resources(game_data: State<'_, GameDataState>) -> Vec<StrategicResourceView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.strategic_resource_views())
}

/// Every leader class, in definition order.
#[tauri::command(async)]
pub fn get_leader_classes(game_data: State<'_, GameDataState>) -> Vec<LeaderClassView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.leader_class_views())
}

/// Every trait a leader can have, in definition order.
#[tauri::command(async)]
pub fn get_leader_traits(game_data: State<'_, GameDataState>) -> Vec<LeaderTraitView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.leader_trait_views())
}

/// Every trait a species can have, in definition order.
#[tauri::command(async)]
pub fn get_species_traits(game_data: State<'_, GameDataState>) -> Vec<SpeciesTraitView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.species_trait_views())
}

/// Every leader tier, in definition order, whose first is a new leader's.
#[tauri::command(async)]
pub fn get_leader_tiers(game_data: State<'_, GameDataState>) -> Vec<LeaderTierView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.leader_tier_views())
}

/// Every council seat, in definition order.
#[tauri::command(async)]
pub fn get_council_positions(game_data: State<'_, GameDataState>) -> Vec<CouncilPositionView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.council_position_views())
}

/// Every ethic, in definition order.
#[tauri::command(async)]
pub fn get_ethics(game_data: State<'_, GameDataState>) -> Vec<EthicView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.ethic_views())
}

/// Every authority, in definition order.
#[tauri::command(async)]
pub fn get_authorities(game_data: State<'_, GameDataState>) -> Vec<AuthorityView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.authority_views())
}

/// Every civic and origin, in definition order.
#[tauri::command(async)]
pub fn get_civics(game_data: State<'_, GameDataState>) -> Vec<CivicView> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.civic_views())
}

#[tauri::command(async)]
pub fn get_resource_icons(game_data: State<'_, GameDataState>) -> Vec<ResourceIcon> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.resource_icons())
}

#[tauri::command(async)]
pub fn get_lgate_outcome_mods(game_data: State<'_, GameDataState>) -> Vec<LGateModTouch> {
    game_data
        .loaded()
        .map_or_else(Vec::new, |gd| gd.lgate_outcome_mods())
}

/// The font file the map writes empire names in, as base64. `None` without game data, or when
/// the install names no TrueType file for it.
#[tauri::command]
pub async fn get_map_font<R: Runtime>(app: AppHandle<R>) -> Result<Option<String>, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    blocking(move || gd.and_then(|gd| sgf_gamedata::fonts::map_name_font_base64(&gd.layout))).await
}

/// One view per key, in order, the keys baked side by side; a key that fails carries its error
/// instead of failing the call.
#[tauri::command]
pub async fn get_textures<R: Runtime>(
    app: AppHandle<R>,
    keys: Vec<String>,
) -> Result<Vec<TextureView>, SgfError> {
    blocking(move || {
        let gd = app.state::<GameDataState>().loaded();
        let textures = app.state::<TextureState>();
        match &gd {
            Some(gd) => gd.textures(&textures.0, &keys),
            None => {
                let message = SgfError::no_game_data(Message::new("errors.action.show_art"))
                    .message
                    .to_string();
                keys.iter()
                    .map(|key| TextureView::failed(key, message.clone()))
                    .collect()
            }
        }
    })
    .await
}
