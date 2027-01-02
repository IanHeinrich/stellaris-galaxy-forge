//! Read-only view of the user's Stellaris install and active mod playset.
//!
//! Nothing from the game is bundled: definitions and localisation are read
//! from the install at runtime (`docs/adr/0002-definitions-from-install.md`),
//! layered vanilla-then-mods as the game does (`docs/game-data-notes.md`).
//! Without an install [`load`] fails with [`LoadError::NoInstall`] and the
//! caller degrades to raw keys.

pub mod ambient_object_views;
pub mod choices;
pub mod complete;
pub mod condition;
pub mod construction;
pub mod empires;
pub mod flag_catalogue;
pub mod fonts;
pub mod game_data;
pub mod generate;
pub mod initializers;
pub mod install;
pub mod loc;
pub mod meter;
pub mod mod_compatibility;
pub mod prepare;
pub mod registries;
pub(crate) mod reload;
pub mod report;
pub(crate) mod resolver;
pub mod rng;
pub mod saved_systems;
pub mod scripts;
pub mod special;
pub mod textures;
pub mod views;
pub(crate) mod weight;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use game_data::{Bodies, Drawing, Empires, Galaxy, Leaders, Structures};
use generate::layouts::Eligibility;
use install::script::{ParsedDir, Variables};
use install::{discovery, mods, script};
use registries::defines::Defines;
use registries::galaxy_sizes::GalaxySizes;
use registries::megastructure_offers;
use registries::megastructures::{self, MegastructureDef, Placement, Unsupported};
use registries::planet_classes::PlanetClassDef;
use registries::registry::FromDef;
use registries::star_classes::StarClass;
use registries::{
    ambient_objects, civics, colors, council_positions, flags, gfx, leader_classes, planet_lists,
    portrait_sets, portraits, pre_ftl_ages, registry, relics, section_templates, star_names,
    starbase_levels, strategic_resources, technologies, traits,
};
use sgf_core::library::IgnoredGameDataPath;
use sgf_core::message::Message;

pub use flag_catalogue::FlagCatalogue;
pub use initializers::Initializers;
pub use install::layers::Layout;
pub use loc::localisation::Localisation;
pub use meter::{Meter, Reading};
pub use registries::ambient_objects::AmbientObjects;
pub use registries::anomalies::AnomalyCategories;
pub use registries::asteroid_belts::AsteroidBelts;
pub use registries::authorities::Authorities;
pub use registries::bypasses::Bypasses;
pub use registries::civics::Civics;
pub use registries::colony_needs::ColonyNeeds;
pub use registries::colony_types::ColonyTypes;
pub use registries::colors::Colors;
pub use registries::council_positions::CouncilPositions;
pub use registries::country_types::CountryTypes;
pub use registries::defines::{
    DepositDefines, DiplomacyDefines, GraphicsDefines, LeaderPicks, SettingRange,
};
pub use registries::deposit_categories::DepositCategories;
pub use registries::deposits::Deposits;
pub use registries::dig_site_types::DigSiteTypes;
pub use registries::districts::Districts;
pub use registries::ethics::Ethics;
pub use registries::flags::Flags;
pub use registries::galaxy_shapes::GalaxyShapes;
pub use registries::gfx::{Sprites, TextColors};
pub use registries::governments::Governments;
pub use registries::graphical_cultures::GraphicalCultures;
pub use registries::leader_classes::LeaderClasses;
pub use registries::leader_tiers::LeaderTiers;
pub use registries::leader_traits::LeaderTraits;
pub use registries::megastructures::MegastructureTypes;
pub use registries::planet_classes::PlanetClasses;
pub use registries::planet_lists::PlanetLists;
pub use registries::planet_modifiers::PlanetModifiers;
pub use registries::portrait_sets::PortraitSets;
pub use registries::portraits::Portraits;
pub use registries::pre_ftl_ages::PreFtlAges;
pub use registries::precursors::PrecursorCivilizations;
pub use registries::registry::Registry;
pub use registries::relics::{RelicBonus, RelicDef, Relics};
pub use registries::scripted_triggers::ScriptedTriggers;
pub use registries::section_templates::SectionTemplates;
pub use registries::ship_sizes::ShipSizes;
pub use registries::species_archetypes::SpeciesArchetypes;
pub use registries::species_classes::SpeciesClasses;
pub use registries::species_traits::SpeciesTraits;
pub use registries::star_classes::{StarClasses, StarLists};
pub use registries::starbase_levels::StarbaseLevels;
pub use registries::static_modifiers::StaticModifiers;
pub use registries::strategic_resources::StrategicResources;
pub use registries::technologies::{Technologies, TechnologyCategories, TechnologyTiers};
pub use registries::terraform_links::TerraformLinks;
pub use registries::trait_effects::ScriptValues;
pub use registries::war_goals::{WarGoalDef, WarGoals};
pub use reload::RegistryKind;
pub use resolver::{export_resolvers, resolver};
pub use scripts::ScriptIndex;

pub(crate) const DEFINES_DIR: &str = "common/defines";

/// Every registry is an [`Arc`] so a partial rebuild
/// ([`GameData::rebuild`]) can replace one and share the rest.
#[derive(Debug, Clone)]
pub struct GameData {
    pub layout: Layout,
    pub version: Option<String>,
    /// Every enabled mod in load order, `Missing` ones included.
    pub mods: Vec<mods::ModInfo>,
    /// `common/scripted_variables`, which every definition's `@name` can refer to.
    pub variables: Arc<Variables>,
    pub initializers: Arc<Initializers>,
    pub scripts: Arc<ScriptIndex>,
    /// Every flag the scripts set, test or remove, by level and name.
    pub flag_catalogue: Arc<FlagCatalogue>,
    /// `common/scripted_triggers`, which a deposit's `potential` and `drop_weight` call.
    pub scripted_triggers: Arc<ScriptedTriggers>,
    /// `common/script_values`, which a leader trait scales what it does by.
    pub script_values: Arc<ScriptValues>,
    pub loc: Arc<Localisation>,
    pub diagnostics: Vec<Diagnostic>,
    pub galaxy: Galaxy,
    pub bodies: Bodies,
    pub structures: Structures,
    pub empires: Empires,
    pub leaders: Leaders,
    pub drawing: Drawing,
    /// What finding the mods raised, which a reread through the same layout keeps.
    discovery: Vec<Diagnostic>,
    /// What the generator makes of each layout, worked out once for these registries.
    eligibility: Arc<OnceLock<HashMap<String, Eligibility>>>,
}

#[derive(Debug, Clone)]
pub struct LoadOptions {
    /// The game root; discovered through Steam when `None`.
    pub install: Option<PathBuf>,
    /// The user folder the player chose; when `None`, the one the install's launcher
    /// settings name, else the platform default.
    pub user_dir: Option<PathBuf>,
    /// Localisation language folder name, `"english"`.
    pub language: String,
    /// Layer the enabled mods from `dlc_load.json` over vanilla.
    pub mods: bool,
}

impl Default for LoadOptions {
    fn default() -> Self {
        Self {
            install: None,
            user_dir: None,
            language: "english".to_owned(),
            mods: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Discover,
    Definitions,
    Localisation,
}

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    NoInstall { searched: Vec<PathBuf> },
}

impl LoadError {
    /// Why no game data loaded, as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::NoInstall { searched } if searched.is_empty() => {
                Message::new("errors.no_install_no_steam")
            }
            Self::NoInstall { searched } => {
                Message::new("errors.no_install").arg("searched", join_paths(searched))
            }
        }
    }
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

/// Something worth telling the user that did not stop the load.
#[derive(Debug, Clone, PartialEq)]
pub enum Diagnostic {
    /// `key` defined in `from` was replaced by a later definition in `to`.
    Override {
        key: String,
        from: PathBuf,
        to: PathBuf,
    },
    /// A definition file the script parser rejected; its keys are absent.
    ParseError {
        file: PathBuf,
        offset: usize,
        reason: String,
    },
    /// A file that could not be read or decoded; it contributes nothing.
    Unreadable { file: PathBuf, reason: String },
    /// An enabled mod whose directory exists nowhere; the layer is skipped.
    ModMissing { id: String, name: String },
    /// A registry a rebuild could not read; the previous one is still in use.
    RebuildFailed { kind: String, reason: Message },
    /// Mods are on, and the user folder is missing or holds neither `dlc_load.json` nor
    /// `mod/`.
    NoPlayset { dir: PathBuf },
    /// Defines no file gives or that hold no value, for which vanilla's are used.
    DefinesMissing { keys: Vec<String> },
    /// The install's `gameDataPath` in `file` could not be followed; the default user
    /// folder is read instead.
    GameDataPathIgnored {
        file: PathBuf,
        ignored: IgnoredGameDataPath,
    },
}

impl Diagnostic {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Override { .. } => "override",
            Self::ParseError { .. } => "parse_error",
            Self::Unreadable { .. } => "unreadable",
            Self::ModMissing { .. } => "mod_missing",
            Self::RebuildFailed { .. } => "rebuild_failed",
            Self::NoPlayset { .. } => "no_playset",
            Self::DefinesMissing { .. } => "defines_missing",
            Self::GameDataPathIgnored { .. } => "game_data_path_ignored",
        }
    }
}

impl Diagnostic {
    /// The diagnostic as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::Override { key, from, to } => Message::new("core.diagnostic.override")
                .arg("key", key)
                .arg("to", to.display().to_string())
                .arg("from", from.display().to_string()),
            Self::ParseError {
                file,
                offset,
                reason,
            } => Message::new("core.diagnostic.parse_error")
                .arg("file", file.display().to_string())
                .arg("reason", reason)
                .arg("offset", offset.to_string()),
            Self::Unreadable { file, reason } => Message::new("core.diagnostic.unreadable")
                .arg("file", file.display().to_string())
                .arg("reason", reason),
            Self::ModMissing { id, name } => Message::new("core.diagnostic.mod_missing")
                .arg("name", name)
                .arg("id", id),
            Self::RebuildFailed { kind, reason } => Message::new("core.diagnostic.rebuild_failed")
                .arg("kind", kind)
                .arg("reason", reason),
            Self::NoPlayset { dir } => {
                Message::new("core.diagnostic.no_playset").arg("dir", dir.display().to_string())
            }
            Self::DefinesMissing { keys } => {
                Message::new("core.diagnostic.defines_missing").arg("keys", keys.join(", "))
            }
            Self::GameDataPathIgnored { file, ignored } => {
                Message::new("core.diagnostic.game_data_path_ignored")
                    .arg("file", file.display().to_string())
                    .arg("ignored", ignored.message())
            }
        }
    }
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

/// Discover the install and mods, then read definitions and localisation.
pub fn load(opts: &LoadOptions, mut meter: Meter<'_>) -> Result<GameData, LoadError> {
    meter.step("discover");
    let install = discovery::find_install(opts.install.as_deref())?;
    let version = discovery::install_version(&install);
    let lookup = discovery::resolve_user_dir(opts.user_dir.as_deref(), Some(&install));
    let mut diagnostics: Vec<Diagnostic> = lookup
        .ignored
        .into_iter()
        .map(|ignored| Diagnostic::GameDataPathIgnored {
            file: install.join(discovery::LAUNCHER_SETTINGS),
            ignored,
        })
        .collect();
    let user_dir = lookup.dir;
    let mods = match (&user_dir, opts.mods) {
        (Some(dir), true) => {
            if !sgf_core::library::holds_playset(&dir.path) {
                diagnostics.push(Diagnostic::NoPlayset {
                    dir: dir.path.clone(),
                });
            }
            mods::enabled_mods(&dir.path, &discovery::steam_libraries(), &mut diagnostics)
        }
        _ => Vec::new(),
    };
    let layout = Layout::new(install, user_dir, &mods);
    Ok(GameData::read(
        layout,
        version,
        mods,
        &opts.language,
        diagnostics,
        &mut meter,
    ))
}

impl GameData {
    /// What the generator makes of each layout of the install, by key.
    pub(crate) fn eligibility(&self) -> &HashMap<String, Eligibility> {
        self.eligibility.get_or_init(|| {
            self.initializers
                .iter()
                .map(|init| (init.name.clone(), generate::layouts::judge(self, init)))
                .collect()
        })
    }

    /// Every definition and the localisation, read through `layout`.
    pub(crate) fn read(
        layout: Layout,
        version: Option<String>,
        mods: Vec<mods::ModInfo>,
        language: &str,
        discovery: Vec<Diagnostic>,
        meter: &mut Meter<'_>,
    ) -> Self {
        let mut diagnostics = discovery.clone();
        meter.step("variables");
        let vars = Arc::new(Variables::load(&layout, &mut diagnostics));
        meter.step("initializers");
        let initializers = Initializers::load(&layout, &vars, &mut diagnostics);
        meter.step("scripts");
        let scripts = ScriptIndex::load(&layout, &initializers, &vars, &mut diagnostics, meter);
        meter.step("country_types");
        let country_types = registry::load(&layout, &vars, &mut diagnostics);
        meter.step("star_classes");
        let star_dir = ParsedDir::load(&layout, StarClass::DIR, &mut diagnostics);
        let named_star_lists = star_dir.random_lists("stars");
        let base_game_stars = registries::star_classes::base_game_bodies(&star_dir, &layout);
        let base_game_star_keys = star_dir.vanilla_keys(&layout);
        let mut overrides = Vec::new();
        let star_defs = star_dir.into_defs(&vars, &mut overrides);
        diagnostics.extend(overrides.into_iter().filter(
            |d| !matches!(d, Diagnostic::Override { key, .. } if key == script::RANDOM_LIST),
        ));
        let star_classes = StarClasses::marked(
            &registry::from_defs(&star_defs),
            base_game_stars,
            &base_game_star_keys,
            &layout.files_in(StarClass::DIR),
        );
        let star_lists = StarLists::read(&star_defs, named_star_lists);
        meter.step("random_names");
        let random_names = ParsedDir::load(&layout, star_names::DIR, &mut diagnostics);
        let star_names = star_names::names(&random_names, star_names::STARS);
        let nebula_names = star_names::names(&random_names, star_names::NEBULAE);
        let black_hole_names = star_names::names(&random_names, star_names::BLACK_HOLES);
        meter.step("deposits");
        let deposits = registry::load(&layout, &vars, &mut diagnostics);
        meter.step("deposit_categories");
        let deposit_categories = registry::load(&layout, &vars, &mut diagnostics);
        meter.step("static_modifiers");
        // Vanilla defines a few static modifiers in two files, which is no one's mistake to report.
        let mut parsing = Vec::new();
        let static_modifiers = registry::load(&layout, &vars, &mut parsing);
        diagnostics.extend(
            parsing
                .into_iter()
                .filter(|d| !matches!(d, Diagnostic::Override { .. })),
        );
        meter.step("planet_modifiers");
        let planet_modifiers = registry::load(&layout, &vars, &mut diagnostics);
        meter.step("anomaly_categories");
        let anomaly_categories = registry::load(&layout, &vars, &mut diagnostics);
        meter.step("ambient_objects");
        let ambient_objects = ambient_objects::load(&layout, &mut diagnostics);
        meter.step("colony_types");
        let colony_types = registry::load(&layout, &vars, &mut diagnostics);
        meter.step("dig_site_types");
        let dig_site_types = registry::load(&layout, &vars, &mut diagnostics);
        meter.step("asteroid_belts");
        let asteroid_belts = registry::load(&layout, &vars, &mut diagnostics);
        meter.step("bypasses");
        let bypasses = registry::load(&layout, &vars, &mut diagnostics);
        meter.step("planet_classes");
        let planet_dir = ParsedDir::load(&layout, PlanetClassDef::DIR, &mut diagnostics);
        let planet_lists = planet_lists::read(&planet_dir);
        let mut overrides = Vec::new();
        let planet_classes: PlanetClasses =
            registry::from_defs(&planet_dir.into_defs(&vars, &mut overrides));
        diagnostics.extend(overrides.into_iter().filter(
            |d| !matches!(d, Diagnostic::Override { key, .. } if key == script::RANDOM_LIST),
        ));
        let districts = registry::load(&layout, &vars, &mut diagnostics);
        meter.step("terraform_links");
        let terraform_links = TerraformLinks::load(&layout, &mut diagnostics);
        meter.step("ship_sizes");
        let ship_sizes = registry::load(&layout, &vars, &mut diagnostics);
        meter.step("section_templates");
        let section_templates = section_templates::load(&layout, &mut diagnostics, meter);
        meter.step("defines");
        let define_files = ParsedDir::load(&layout, DEFINES_DIR, &mut diagnostics);
        let defines = Defines::new(&define_files);
        let border = GraphicsDefines::load(&defines);
        let deposit_defines = DepositDefines::load(&defines);
        let system_radii = registries::defines::system_radii(&defines);
        let setting_ranges = registries::defines::setting_ranges(&defines);
        let ethic_points = registries::defines::ethic_points(&defines);
        let technology_deal = registries::defines::technology_deal(&defines);
        let diplomacy = DiplomacyDefines::load(&defines);
        let leader_picks = LeaderPicks::load(&defines);
        let leader_ages = registries::defines::leader_ages(&defines);
        let dig_site_days = registries::defines::dig_site_days(&defines);
        let starbase_base_level = registries::defines::starbase_base_level(&defines);
        diagnostics.extend(defines.report());
        meter.step("starbase_levels");
        let starbase_levels = starbase_levels::load(
            &layout,
            &ship_sizes,
            &section_templates,
            &starbase_base_level,
            &vars,
            &mut diagnostics,
        );
        meter.step("scripted_triggers");
        let scripted_triggers = registry::load(&layout, &vars, &mut diagnostics);
        meter.step("colony_needs");
        let colony_needs = ColonyNeeds::load(
            &layout,
            &vars,
            &planet_classes,
            &scripted_triggers,
            &mut diagnostics,
        );
        meter.step("megastructures");
        let megastructure_dir = ParsedDir::load(&layout, MegastructureDef::DIR, &mut diagnostics);
        let vanilla_megastructures = megastructure_dir.vanilla_keys(&layout);
        let megastructure_defs = megastructure_dir.into_defs(&vars, &mut diagnostics);
        meter.step("graphical_cultures");
        let graphical_cultures = registry::load(&layout, &vars, &mut diagnostics);
        meter.step("galaxy_shapes");
        let galaxy_shapes = GalaxyShapes::load(&layout, &mut diagnostics);
        meter.step("galaxy_sizes");
        let galaxy_sizes = GalaxySizes::load(&layout, &mut diagnostics);
        meter.step("precursors");
        let precursors = PrecursorCivilizations::load(&layout, &mut diagnostics);
        let pre_ftl_ages = pre_ftl_ages::load(&layout, &vars, &mut diagnostics);
        meter.step("strategic_resources");
        let strategic_resources = strategic_resources::load(&layout, &vars, &mut diagnostics);
        meter.step("relics");
        let relics = relics::load(&layout, &vars, &scripts, &mut diagnostics);
        meter.step("war_goals");
        let war_goals = registry::load_in_order(&layout, &vars, &mut diagnostics);
        meter.step("leaders");
        let selectors = portraits::selectors(&layout, &vars, &mut diagnostics);
        let leader_classes = leader_classes::load(&layout, &vars, &selectors, &mut diagnostics);
        let portraits = Portraits::load(&layout, &selectors, &mut diagnostics);
        let leader_tiers = registry::load_in_order(&layout, &vars, &mut diagnostics);
        let named_colors = registry::load(&layout, &vars, &mut diagnostics);
        let (leader_traits, species_traits) = traits::load(
            &layout,
            &vars,
            &scripted_triggers,
            &named_colors,
            &mut diagnostics,
        );
        let script_values = registry::load(&layout, &vars, &mut diagnostics);
        let council_positions = council_positions::load(&layout, &vars, &mut diagnostics);
        meter.step("governments");
        let ethics = registry::load_in_order(&layout, &vars, &mut diagnostics);
        let authorities = registry::load_in_order(&layout, &vars, &mut diagnostics);
        let governments = registry::load_in_order(&layout, &vars, &mut diagnostics);
        let civics = civics::load(&layout, &vars);
        let portrait_sets = portrait_sets::load(&layout, &vars, &mut diagnostics);
        let species_archetypes = registry::load(&layout, &vars, &mut diagnostics);
        let species_classes = registry::load(&layout, &vars, &mut diagnostics);
        let (technologies, technology_tiers, technology_categories) =
            technologies::load(&layout, &vars, &mut diagnostics);
        meter.step("flag_catalogue");
        let flag_catalogue = FlagCatalogue::load(&layout, &vars, &precursors, meter);
        meter.step("sprites");
        let (sprites, text_colors) = gfx::load(&layout, &mut diagnostics, meter);
        meter.step("colors");
        let colors = colors::load(&layout, &mut diagnostics);
        meter.step("flags");
        let flags = flags::Flags::load(&layout);
        meter.step("models");
        let models = textures::Assets::read(&layout, &mut diagnostics, meter);
        let planet_classes = Arc::new(planet_classes);

        let mut gd = GameData {
            layout,
            version,
            mods,
            variables: vars,
            initializers: Arc::new(initializers),
            scripts: Arc::new(scripts),
            flag_catalogue: Arc::new(flag_catalogue),
            scripted_triggers: Arc::new(scripted_triggers),
            script_values: Arc::new(script_values),
            loc: Arc::default(),
            diagnostics,
            galaxy: Galaxy {
                star_names: Arc::new(star_names),
                nebula_names: Arc::new(nebula_names),
                black_hole_names: Arc::new(black_hole_names),
                galaxy_shapes: Arc::new(galaxy_shapes),
                galaxy_sizes: Arc::new(galaxy_sizes),
                setting_ranges: Arc::new(setting_ranges),
                system_radii,
                precursors: Arc::new(precursors),
            },
            bodies: Bodies {
                star_classes: Arc::new(star_classes),
                star_lists: Arc::new(star_lists),
                planet_classes: Arc::clone(&planet_classes),
                read_classes: planet_classes,
                planet_lists: Arc::new(planet_lists),
                terraform_links: Arc::new(terraform_links),
                districts: Arc::new(districts),
                colony_types: Arc::new(colony_types),
                colony_needs: Arc::new(colony_needs),
                deposits: Arc::new(deposits),
                deposit_categories: Arc::new(deposit_categories),
                deposit_defines: Arc::new(deposit_defines),
                static_modifiers: Arc::new(static_modifiers),
                planet_modifiers: Arc::new(planet_modifiers),
                system_modifiers: Arc::default(),
                anomaly_categories: Arc::new(anomaly_categories),
                dig_site_types: Arc::new(dig_site_types),
                dig_site_days,
                asteroid_belts: Arc::new(asteroid_belts),
                ambient_objects: Arc::new(ambient_objects),
                ambient_placed: Arc::default(),
            },
            structures: Structures {
                megastructures: Arc::default(),
                megastructure_defs: Arc::new(megastructure_defs),
                vanilla_megastructures: Arc::new(vanilla_megastructures),
                ring_flags: Arc::default(),
                ring_marks: Arc::default(),
                ruins: Arc::default(),
                bypasses: Arc::new(bypasses),
                starbase_levels: Arc::new(starbase_levels),
                ship_sizes: Arc::new(ship_sizes),
                section_templates: Arc::new(section_templates),
                graphical_cultures: Arc::new(graphical_cultures),
            },
            empires: Empires {
                country_types: Arc::new(country_types),
                ethics: Arc::new(ethics),
                ethic_points,
                diplomacy,
                authorities: Arc::new(authorities),
                governments: Arc::new(governments),
                civics: Arc::new(civics),
                species_classes: Arc::new(species_classes),
                species_archetypes: Arc::new(species_archetypes),
                species_traits: Arc::new(species_traits),
                portraits: Arc::new(portraits),
                portrait_sets: Arc::new(portrait_sets),
                colors: Arc::new(colors),
                flags: Arc::new(flags),
                strategic_resources: Arc::new(strategic_resources),
                relics: Arc::new(relics),
                war_goals: Arc::new(war_goals),
                pre_ftl_ages: Arc::new(pre_ftl_ages),
                technologies: Arc::new(technologies),
                technology_tiers: Arc::new(technology_tiers),
                technology_deal,
                technology_categories: Arc::new(technology_categories),
                technology_unlocks: Arc::default(),
                technology_givers: Arc::default(),
            },
            leaders: Leaders {
                leader_classes: Arc::new(leader_classes),
                leader_tiers: Arc::new(leader_tiers),
                leader_traits: Arc::new(leader_traits),
                leader_picks,
                leader_ages,
                council_positions: Arc::new(council_positions),
                recruits: Arc::default(),
                paragons: Arc::default(),
            },
            drawing: Drawing {
                sprites: Arc::new(sprites),
                text_colors: Arc::new(text_colors),
                border: Arc::new(border),
                models: Arc::new(models),
                worlds: Arc::default(),
                flat_art: Arc::default(),
                shattered: Arc::default(),
                ambient_portraits: Arc::default(),
            },
            discovery,
            eligibility: Arc::default(),
        };
        meter.step("derive");
        gd.derive(meter);
        meter.step("localisation");
        let loc = Localisation::load(&gd.layout, language, &mut gd.diagnostics, meter);
        gd.loc = Arc::new(loc);
        meter.finish();
        gd
    }

    /// Works out the registries read from other registries rather than from a folder of their
    /// own: the planet classes marked by what the scripts and models say of them, and the
    /// megastructures, whose construction, placement and offers follow the scripts.
    pub(crate) fn derive(&mut self, meter: &mut Meter<'_>) {
        // A part for each type read and each type placed, and one for each of the last three.
        meter.expect(2 * self.structures.megastructure_defs.len() + 3);
        let types = megastructures::load(
            &self.structures.megastructure_defs,
            &self.structures.vanilla_megastructures,
            &self.scripts,
            &self.scripted_triggers,
            &self.layout,
            meter,
        );
        let placed = megastructures::placed(
            types,
            &self.scripts,
            &self.bodies.read_classes,
            &self.structures.bypasses,
            meter,
        );
        let megastructures = megastructure_offers::offered(
            placed,
            &self.scripted_triggers,
            &self.structures.bypasses,
        );
        meter.tick();
        let models = &self.drawing.models;
        let planet_classes = self.bodies.read_classes.marked(
            self.scripts.class_uses(),
            &self.bodies.planet_lists,
            |entity| textures::planet_disc::draws_nothing(models, entity),
        );
        meter.tick();
        self.structures.megastructures = Arc::new(megastructures);
        self.structures.ring_flags = Arc::default();
        self.structures.ring_marks = Arc::default();
        self.bodies.planet_classes = Arc::new(planet_classes);
        // Whether a planet beside a row can be written is read from the layout, which needs
        // the registry built first.
        for key in construction::spawned::unwritten_beside(self) {
            let types = Arc::make_mut(&mut self.structures.megastructures);
            if let Some(def) = types.get_mut(&key)
                && let Placement::Body { star_only } = def.placement
            {
                def.placement = Placement::Unsupported {
                    why: Unsupported::WholeStructure { star_only },
                };
                def.planet_change = None;
            }
        }
        meter.tick();
    }
}

fn join_paths(paths: &[PathBuf]) -> String {
    paths
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join(", ")
}
