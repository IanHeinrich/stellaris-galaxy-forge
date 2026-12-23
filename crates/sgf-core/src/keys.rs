//! Every save key the crate reads or writes, named once.
//!
//! A reader is `find(key)` over the parsed bytes and a missing key is an empty result,
//! so a mistyped literal fails silently; a mistyped constant does not compile.

/// Declares each save key as a constant and lists them all in `ALL`, which the key-presence
/// test checks against the sample saves.
macro_rules! save_keys {
    ($($(#[$doc:meta])* $name:ident = $text:literal,)*) => {
        $($(#[$doc])* pub(crate) const $name: &str = $text;)*

        #[cfg(test)]
        pub(crate) const ALL: &[&str] = &[$($name),*];
    };
}

save_keys! {
    ACTIONS = "actions",
    ACTION_INITIALIZED = "action_initialized",
    ACTIVE = "active",
    ACTIVE_CONNECTIONS = "active_connections",
    ADJECTIVE = "adjective",
    AGE = "age",
    AGGRESSIVENESS = "aggressiveness",
    AMBIENT_OBJECT = "ambient_object",
    AMOUNT = "amount",
    ANGLE = "angle",
    ANOMALIES = "anomalies",
    ANOMALY = "anomaly",
    APPEAR_STATE = "appear_state",
    ARCHAEOLOGICAL_SITES = "archaeological_sites",
    /// 4.5 writes it on every system; the 4.4 sample has none.
    ARM = "arm",
    ARMOR_HITPOINTS = "armor_hitpoints",
    ARMY = "army",
    ARMY_BUILD_QUEUE = "army_build_queue",
    ASTEROID_BELTS = "asteroid_belts",
    ASTEROID_POSTFIX = "asteroid_postfix",
    ASTEROID_PREFIX = "asteroid_prefix",
    ATTACH = "attach",
    ATTACHMENT = "attachment",
    AURA_PRESENCE = "aura_presence",
    AUTHORITY = "authority",
    AUTO_MOVEMENT = "auto_movement",
    AVAILABLE_TRAIT = "available_trait",
    AVAILABLE_TRAIT_SELECTIONS = "available_trait_selections",
    BACKGROUND = "background",
    BACKGROUND_PLANET = "background_planet",
    BACKGROUND_STRATUM = "background_stratum",
    /// The species a species was made from.
    BASE_REF = "base_ref",
    BINARY_FLAGS = "binary_flags",
    BLACK_HOLE_NAMES = "black_hole_names",
    BOMBARDMENT_DAMAGE = "bombardment_damage",
    BONUS_SKILL_LEVEL = "bonus_skill_level",
    BRIDGE = "bridge",
    BUILDABLE_CLEAR_DEPOSIT_BLOCKER = "buildable_clear_deposit_blocker",
    BUILDINGS = "buildings",
    BUILD_QUEUE = "build_queue",
    BYPASS = "bypass",
    BYPASSES = "bypasses",
    BYPASS_FROM = "bypass_from",
    BYPASS_TO = "bypass_to",
    CACHED_COMBINED_REMOVED_SHIPS = "cached_combined_removed_ships",
    CACHED_DISABLED_SHIPS = "cached_disabled_ships",
    CACHED_DISENGAGED_SHIPS = "cached_disengaged_ships",
    CACHED_KILLED_SHIPS = "cached_killed_ships",
    CAPITAL = "capital",
    CARRIER = "carrier",
    CARRIER_BINARY_FLAGS = "carrier_binary_flags",
    CATEGORY = "category",
    CIVICS = "civics",
    CLASS = "class",
    CLOTHES = "clothes",
    CLUES = "clues",
    CLUSTERS = "clusters",
    COLONIZE_DATE = "colonize_date",
    COLONIES = "colonies",
    COLONY = "colony",
    COLORS = "colors",
    COMBAT = "combat",
    COMBAT_ACTION = "combat_action",
    COMBAT_STATS = "combat_stats",
    COMMANDING_ARMADA = "commanding_armada",
    COMMAND_LIMIT_GALAXY_MULT = "command_limit_galaxy_mult",
    COMPONENT = "component",
    COMPONENT_SLOT = "component_slot",
    CONNECTIONS = "connections",
    CONSTRUCTION = "construction",
    CONSTRUCTION_DATE = "construction_date",
    CONSTRUCTION_TYPE = "construction_type",
    CONTACTS = "contacts",
    CONTROLLED_COLONIES = "controlled_colonies",
    CONTROLLED_PLANETS = "controlled_planets",
    CONTROLLER = "controller",
    COORDINATE = "coordinate",
    CORE_RADIUS = "core_radius",
    COSMIC_STORM_DEVASTATION = "cosmic_storm_devastation",
    COSMIC_STORM_EARLY_GAME_SPAWN_CHANCE_SCALE = "cosmic_storm_early_game_spawn_chance_scale",
    COSMIC_STORM_EARLY_GAME_SPAWN_MAX_CAP = "cosmic_storm_early_game_spawn_max_cap",
    COSMIC_STORM_LATE_GAME_SPAWN_CHANCE_SCALE = "cosmic_storm_late_game_spawn_chance_scale",
    COSMIC_STORM_LATE_GAME_SPAWN_MAX_CAP = "cosmic_storm_late_game_spawn_max_cap",
    COSMIC_STORM_MID_GAME_SPAWN_CHANCE_SCALE = "cosmic_storm_mid_game_spawn_chance_scale",
    COSMIC_STORM_MID_GAME_SPAWN_MAX_CAP = "cosmic_storm_mid_game_spawn_max_cap",
    COSMIC_STORM_SPAWN_COOLDOWN_SCALE = "cosmic_storm_spawn_cooldown_scale",
    COUNCIL_LOCATION = "council_location",
    COUNCIL_POSITIONS = "council_positions",
    COUNT = "count",
    COUNTER = "counter",
    COUNTRY = "country",
    CREATED_THIS_UPDATE = "created_this_update",
    CREATOR = "creator",
    CRISES = "crises",
    CRISIS_TYPE = "crisis_type",
    CURRENT_ORDER = "current_order",
    CUSTOMIZATION = "customization",
    CUSTOM_DESCRIPTION = "custom_description",
    CUSTOM_NAME = "custom_name",
    CUTHOLOIDS_SCALING = "cutholoids_scaling",
    DATA = "data",
    DATE = "date",
    DATE_ADDED = "date_added",
    DAYS = "days",
    DAYS_LEFT = "days_left",
    DEAD_MEGA_STRUCTURE = "dead_mega_structure",
    DEFAULT_PLANET_AUTOMATION_SETTINGS = "default_planet_automation_settings",
    DELAYED_EVENT = "delayed_event",
    DEPOSIT = "deposit",
    DEPOSITS = "deposits",
    DEPOSIT_HOLDER = "deposit_holder",
    DESIGN = "design",
    DESIGNATION = "designation",
    DESIGN_REQUIRED_COMPONENTS = "design_required_components",
    DIFFICULTY = "difficulty",
    DIPLOMACY_WEIGHT = "diplomacy_weight",
    DISABLED = "disabled",
    DIFFICULTY_ADJUSTED_AI_MODIFIERS = "difficulty_adjusted_ai_modifiers",
    DISABLE_AT_HEALTH = "disable_at_health",
    DISCOVERY = "discovery",
    DISMANTLE_FINISH_DATE = "dismantle_finish_date",
    DISMANTLE_PROGRESS = "dismantle_progress",
    DISTRICTS = "districts",
    ENABLE_AT_HEALTH = "enable_at_health",
    END_GAME_START = "end_game_start",
    ENTITY = "entity",
    ENTITY_FACE_OBJECT = "entity_face_object",
    ENTITY_NAME = "entity_name",
    ENTITY_PLANET_CLASS = "entity_planet_class",
    ENVOY = "envoy",
    ETHIC = "ethic",
    ETHICS = "ethics",
    ETHOS = "ethos",
    EVENT = "event",
    EVENTS = "events",
    EVENT_CHAIN = "event_chain",
    EXCAVATOR_FLEET = "excavator_fleet",
    EXPERIENCE = "experience",
    FALLEN_EMPIRE_STRENGTH_SCALE = "fallen_empire_strength_scale",
    FAVORITE_JOBS = "favorite_jobs",
    FEDERATION = "federation",
    FEDERATION_PROGRESSION = "federation_progression",
    FILE = "file",
    FINAL_DESIGNATION = "final_designation",
    FIRST_CONTACTS = "first_contacts",
    FIRST_NAME = "first_name",
    FLAG = "flag",
    FLAGS = "flags",
    FLAG_DATE = "flag_date",
    FLAG_DAYS = "flag_days",
    FLEET = "fleet",
    FLEETS_MANAGER = "fleets_manager",
    FLEET_PRESENCE = "fleet_presence",
    FLEET_STANCE = "fleet_stance",
    FLEET_STATS = "fleet_stats",
    FLEET_TEMPLATE = "fleet_template",
    FLEET_TEMPLATE_MANAGER = "fleet_template_manager",
    FOREIGN_ENVOYS = "foreign_envoys",
    FORMATION = "formation",
    FORMATION_POS = "formation_pos",
    FORWARD_X = "forward_x",
    FORWARD_Y = "forward_y",
    FOUNDER_SPECIES_REF = "founder_species_ref",
    FROM = "from",
    FTL_INHIBITOR_PRESENCE = "ftl_inhibitor_presence",
    FULL_NAMES = "full_names",
    GALACTIC_COMMUNITY = "galactic_community",
    GALACTIC_OBJECT = "galactic_object",
    GALAXY = "galaxy",
    GALAXY_RADIUS = "galaxy_radius",
    /// The global flag dated with the save's day one.
    GAME_STARTED = "game_started",
    GENDER = "gender",
    GOVERNMENT = "government",
    GOVERNOR = "governor",
    GRAPHICAL_CULTURE = "graphical_culture",
    GROUND_SUPPORT_STANCE = "ground_support_stance",
    GROWTH = "growth",
    GROWTH_SCALE = "growth_scale",
    GROWTH_STAGE = "growth_stage",
    GROWTH_STAGES = "growth_stages",
    HABITABILITY = "habitability",
    HAIR = "hair",
    /// A planet flag: a megastructure stands on or around the planet. The 4.4 sample has none.
    HAS_MEGASTRUCTURE = "has_megastructure",
    HEIR = "heir",
    HITPOINTS = "hitpoints",
    HIT_POINTS = "hit_points",
    HOMEWORLD_NAME = "homeworld_name",
    HOME_PLANET = "home_planet",
    HYPERLANE = "hyperlane",
    ICON = "icon",
    ID = "id",
    /// 4.6 writes it; the older samples have none.
    IDEOLOGIES = "ideologies",
    IDEOLOGY_REACH_SCALING = "ideology_reach_scaling",
    INDEX = "index",
    INITIALIZER = "initializer",
    INIT_PARENT = "init_parent",
    INNER_RADIUS = "inner_radius",
    INTEL_LEVEL = "intel_level",
    IS_BOSS = "is_boss",
    IS_NOMADIC = "is_nomadic",
    IRONMAN = "ironman",
    ITEMS = "items",
    ITEM_MGR = "item_mgr",
    JOB = "job",
    JUMP_METHOD = "jump_method",
    KEY = "key",
    KILLED = "killed",
    LAST_BOMBARDMENT = "last_bombardment",
    LAST_CHANGED_COUNTRY_TYPE = "last_changed_country_type",
    LAST_CREATED_AMBIENT_OBJECT = "last_created_ambient_object",
    LAST_CREATED_LEADER = "last_created_leader",
    LAST_CREATED_SYSTEM = "last_created_system",
    LAST_EXCAVATOR_COUNTRY = "last_excavator_country",
    LAST_FTL_JUMP = "last_ftl_jump",
    LAST_MONTH_PROGRESS = "last_month_progress",
    LAST_ROLL = "last_roll",
    LEADERS = "leaders",
    LEADER_CLASS = "leader_class",
    LEADER_FLAGS = "leader_flags",
    LENGTH = "length",
    LEADER = "leader",
    LEVEL = "level",
    LINKED_TO = "linked_to",
    LITERAL = "literal",
    LOCATION = "location",
    LOGISTICS_FLEET_UPKEEP_COSTS = "logistics_fleet_upkeep_costs",
    LOGISTICS_PLANET_DEFICIT_COSTS = "logistics_planet_deficit_costs",
    /// What a 3.x save writes in place of `logistic_ceiling_v2`.
    LOGISTIC_CEILING = "logistic_ceiling",
    LOGISTIC_CEILING_V2 = "logistic_ceiling_v2",
    /// `dead_mega_structure.map`; the 4.4 sample's table is empty.
    MAP = "map",
    MATURATION_DATE = "maturation_date",
    MAX_ARMOR_HITPOINTS = "max_armor_hitpoints",
    MAX_HITPOINTS = "max_hitpoints",
    MAX_SHIELD_HITPOINTS = "max_shield_hitpoints",
    MEGASTRUCTURE = "megastructure",
    MEGASTRUCTURES = "megastructures",
    MIA = "mia",
    MIA_FROM = "mia_from",
    MID_GAME_START = "mid_game_start",
    MILITARY_POWER = "military_power",
    MOBILE = "mobile",
    MODIFIER = "modifier",
    MODULES = "modules",
    MOONS = "moons",
    MOON_OF = "moon_of",
    MOVEMENT_MANAGER = "movement_manager",
    NAME = "name",
    NAME_LIST = "name_list",
    NATURAL_WORMHOLES = "natural_wormholes",
    NAVAL_CAPACITY_MULT = "naval_capacity_mult",
    NEBULA = "nebula",
    NEBULA_NAMES = "nebula_names",
    NEXT_SPECIAL_PROJECT_ID = "next_special_project_id",
    NEXT_TRANSPORT_FLEET_NUMBER = "next_transport_fleet_number",
    NEXT_WEAPON_INDEX = "next_weapon_index",
    NUM_ADVANCED_EMPIRES = "num_advanced_empires",
    NUM_EMPIRES = "num_empires",
    NUM_FALLEN_EMPIRES = "num_fallen_empires",
    NUM_GATEWAYS = "num_gateways",
    NUM_HYPERLANES = "num_hyperlanes",
    NUM_MARAUDER_EMPIRES = "num_marauder_empires",
    NUM_NOMAD_EMPIRES = "num_nomad_empires",
    NUM_POPS = "num_pops",
    NUM_SAPIENT_POPS = "num_sapient_pops",
    NUM_WORMHOLE_PAIRS = "num_wormhole_pairs",
    OBJECTS = "objects",
    OFFSET = "offset",
    OPENER_ID = "opener_id",
    ORBIT = "orbit",
    ORBITABLE = "orbitable",
    ORBITALS = "orbitals",
    ORBITAL_DEFENCE = "orbital_defence",
    ORBITAL_LINE = "orbital_line",
    ORBITAL_STATION = "orbital_station",
    ORDER = "order",
    ORIGIN = "origin",
    OUTER_RADIUS = "outer_radius",
    OWNED_ARMIES = "owned_armies",
    OWNED_FLEETS = "owned_fleets",
    OWNED_LEADERS = "owned_leaders",
    OWNED_MEGASTRUCTURES = "owned_megastructures",
    OWNED_PLANETS = "owned_planets",
    OWNER = "owner",
    PATH = "path",
    PATRON_RELATIONS = "patron_relations",
    PAYING_COUNTRY = "paying_country",
    PICKED_COUNCIL_TYPES = "picked_council_types",
    PICTURE = "picture",
    PLANET = "planet",
    PLANETS = "planets",
    PLANET_CLASS = "planet_class",
    PLANET_MODIFIER = "planet_modifier",
    PLANET_ORBITALS = "planet_orbitals",
    PLANET_SIZE = "planet_size",
    PLAYER = "player",
    /// The pops of a save before Stellaris 4.0, a row each.
    POP = "pop",
    POPS = "pops",
    POP_GROUP = "pop_group",
    POP_GROUPS = "pop_groups",
    POP_JOBS = "pop_jobs",
    PORTRAIT = "portrait",
    POST_MOVE_ANGLE = "post_move_angle",
    PREFTL_AGE = "preftl_age",
    PREVENT_ANOMALY = "prevent_anomaly",
    PREVIOUS_OWNER = "previous_owner",
    PRIMITIVE = "primitive",
    PROGRESS = "progress",
    PROPERTIES = "properties",
    PSIONIC_AURAS = "psionic_auras",
    QUEUES = "queues",
    QUEUE_MGR = "queue_mgr",
    RADIUS = "radius",
    RANDOM = "random",
    RANDOMIZED = "randomized",
    RANDOM_ALLOWED = "random_allowed",
    RANDOM_NAME_DATABASE = "random_name_database",
    RECRUITMENT_DATE = "recruitment_date",
    RELATION = "relation",
    REFERENCE = "reference",
    RELATIONS_MANAGER = "relations_manager",
    REQUIRED_COMPONENT = "required_component",
    REQUIRED_DLCS = "required_dlcs",
    RESERVE = "reserve",
    RESOURCE_ABUNDANCE = "resource_abundance",
    RESOURCES = "resources",
    RESTRICTED_SYSTEMS = "restricted_systems",
    RETURN_DATE = "return_date",
    RIFTS = "rifts",
    ROLES = "roles",
    ROOT = "root",
    ROTATION = "rotation",
    RUINED_ORBITAL_RING_PLANET = "ruined_orbital_ring_planet",
    RULER = "ruler",
    SAVED_EVENT_TARGET = "saved_event_target",
    SAVED_LEADERS = "saved_leaders",
    SAVE_ON_DEATH = "save_on_death",
    SCALE = "scale",
    SCALING = "scaling",
    SCOPE = "scope",
    SECOND_NAME = "second_name",
    SECTION = "section",
    SECTOR = "sector",
    SECTORS = "sectors",
    SENSOR_RANGE_FLEETS = "sensor_range_fleets",
    SETTINGS = "settings",
    SHAPE = "shape",
    SHIELD_HITPOINTS = "shield_hitpoints",
    SHIP = "ship",
    SHIPCLASS_ORBITAL_STATION = "shipclass_orbital_station",
    SHIPS = "ships",
    SHIP_COLONIES = "ship_colonies",
    SHIPYARD_BUILD_QUEUE = "shipyard_build_queue",
    SHIP_CLASS = "ship_class",
    SHIP_DESIGN = "ship_design",
    SHIP_DESIGN_COLLECTION = "ship_design_collection",
    SHIP_DESIGN_IMPLEMENTATION = "ship_design_implementation",
    SHIP_NAMES = "ship_names",
    SHIP_SIZE = "ship_size",
    SIMULTANEOUS = "simultaneous",
    SITES = "sites",
    SITUATIONS = "situations",
    SIZE = "size",
    SLOT = "slot",
    /// `dead_mega_structure.objects.<n>.solar_system`; the 4.4 sample's table is empty.
    SOLAR_SYSTEM = "solar_system",
    SPACE_FAUNA_GROWTH_STANCE = "space_fauna_growth_stance",
    SPECIES = "species",
    SPECIES_DB = "species_db",
    SPECIES_INFORMATION = "species_information",
    SPEED = "speed",
    SPY_NETWORKS = "spy_networks",
    STANDARD_ECONOMY_MODULE = "standard_economy_module",
    STANDARD_EVENT_MODULE = "standard_event_module",
    STANDARD_LEADER_MODULE = "standard_leader_module",
    STARBASES = "starbases",
    STARBASE_MGR = "starbase_mgr",
    START_COORDINATE = "start_coordinate",
    START_DATE = "start_date",
    STAR_CLASS = "star_class",
    STAR_NAMES = "star_names",
    STARTING_SYSTEM = "starting_system",
    STATE = "state",
    STATION = "station",
    STORM = "storm",
    STORMS = "storms",
    SURVEYED = "surveyed",
    SURVEYED_BY = "surveyed_by",
    SURVEYED_DEPOSIT_HOLDERS = "surveyed_deposit_holders",
    SWAP_TYPE = "swap_type",
    SYSTEMS = "systems",
    SYSTEM_INITIALIZER_COUNTER = "system_initializer_counter",
    TARGET = "target",
    TARGETING_MODULE = "targeting_module",
    TARGET_COORDINATE = "target_coordinate",
    TECHNOLOGY = "technology",
    TECHNOLOGY_DIFFICULTY_SCALE = "technology_difficulty_scale",
    TEMPLATE = "template",
    TEXTURE = "texture",
    TIER = "tier",
    TIMED_MODIFIER = "timed_modifier",
    TO = "to",
    TRADE_CONVERSIONS = "trade_conversions",
    TRADITIONS = "traditions",
    TRADITION_CATEGORIES = "tradition_categories",
    TRAIT = "trait",
    TRAITS = "traits",
    TYPE = "type",
    /// Also written on a megastructure row while it is being upgraded.
    UPGRADE = "upgrade",
    UPGRADE_PROGRESS = "upgrade_progress",
    USABLE_BYPASSES = "usable_bypasses",
    USE_FULL_REGNAL_NAME = "use_full_regnal_name",
    USE_MAP_COLOR = "use_map_color",
    VALID_FOR_COMBAT = "valid_for_combat",
    VALUE = "value",
    VARIABLES = "variables",
    VERSION_CONTROL_REVISION = "version_control_revision",
    VICTORY_YEAR = "victory_year",
    VISITED_OBJECTS = "visited_objects",
    VISUAL_HEIGHT = "visual_height",
    VOIDWORMS_SCALING = "voidworms_scaling",
    WAYSTATIONS = "waystations",
    WAYSTATION_NETWORKS = "waystation_networks",
    WEAPON = "weapon",
    X = "x",
    Y = "y",
    ZONE = "zone",
    ZONES = "zones",
    ZONE_SLOTS = "zone_slots",
}

/// Save keys a save may lack. The test asks only that some sample save writes each.
#[cfg(test)]
pub(crate) const OPTIONAL: &[&str] = &[
    // Written from 4.6; the 4.4 and 4.5 samples have none.
    IDEOLOGIES,
    IDEOLOGY_REACH_SCALING,
    DESIGN_REQUIRED_COMPONENTS,
    // Written before 4.0, which renamed it `logistic_ceiling_v2`.
    LOGISTIC_CEILING,
    // Written from 4.5, and only for an empire created with Independent Map Color on.
    USE_MAP_COLOR,
    // Written once a waystation network has a station; the 4.4 sample's table is empty.
    WAYSTATIONS,
    // Written on a few 4.5 bodies only; the 4.4 sample has none.
    ENTITY_PLANET_CLASS,
    // Written on every 4.5 system; the 4.4 sample has none.
    ARM,
    // The list of ethics 4.5 writes in place of the `ethic` lines before it.
    ETHICS,
    // Beside that list, how many pops of a group hold each.
    POPS,
    // Written while a blocker is being cleared; the 4.5 sample clears none.
    BUILDABLE_CLEAR_DEPOSIT_BLOCKER,
    // Written on a planet a megastructure was built on, which the 4.4 sample has none of.
    HAS_MEGASTRUCTURE,
    // Written once a megastructure with `save_on_death` is destroyed; the 4.4 sample's
    // dead table is empty.
    MAP,
    SOLAR_SYSTEM,
    // Written once something has happened to write them for, which nothing has in the 4.6
    // sample, saved on day one.
    ANOMALIES,
    COUNTER,
    CREATED_THIS_UPDATE,
    DESIGNATION,
    EVENT_CHAIN,
    NEXT_SPECIAL_PROJECT_ID,
    DISCOVERY,
    NEXT_TRANSPORT_FLEET_NUMBER,
    TRADITION_CATEGORIES,
    // Written from 4.6, on a deposit kept without a holder.
    KILLED,
    EXPERIENCE,
    // Written on what the 4.6 sample's galaxy has none of.
    DISABLED,
    PAYING_COUNTRY,
    HEIR,
    PICTURE,
    RESTRICTED_SYSTEMS,
    RUINED_ORBITAL_RING_PLANET,
    SAVE_ON_DEATH,
    // Written on a fleet whose script's actions have begun and on one with an order, which
    // the 4.6 sample has none of.
    ACTION_INITIALIZED,
    ORDER,
    // The pops of a save before 4.0; a 4.4 save writes the table empty and 4.5 leaves it out.
    POP,
    // Written on a fleet missing in action, which only the 4.4 sample has.
    MIA,
    RETURN_DATE,
    // Written on a system an empire has lost, which no 4.x sample has.
    PREVIOUS_OWNER,
    // Written on a system with an arkship in it, which 4.4 has none of.
    SHIP_COLONIES,
    // A 3.4 save's names, traits by role and hair.
    FIRST_NAME,
    HAIR,
    ROLES,
    SECOND_NAME,
    // Written by 3.x only.
    FAVORITE_JOBS,
    PREVENT_ANOMALY,
    SURVEYED,
    // Written from 4.6; the 4.4 and 4.5 samples have none.
    BACKGROUND_STRATUM,
    // Written on a gestalt's councillors, among others, which the 4.6 sample has none of.
    CUSTOM_DESCRIPTION,
    // Written once a federation and envoys at work exist, which only the 4.4 sample has.
    ENVOY,
    FEDERATION_PROGRESSION,
    FOREIGN_ENVOYS,
    SAVED_LEADERS,
    // Written from 4.6, where a district names its zones through its slots.
    ZONE,
    ZONE_SLOTS,
];

/// Written in a country's `events` once one of its event chains completes, which no sample
/// save's has.
pub(crate) const COMPLETED_EVENT_CHAIN: &str = "completed_event_chain";
/// Written on a system while an empire claims it, which no sample save's system is.
pub(crate) const CLAIMS: &str = "claims";
/// Written on a system holding an astral rift, which no sample save's system holds.
pub(crate) const ASTRAL_RIFTS: &str = "astral_rifts";
/// The fleet exploring an astral rift, which no sample save has.
pub(crate) const EXPLORER_FLEET: &str = "explorer_fleet";
/// The country of that fleet.
pub(crate) const EXPLORER: &str = "explorer";
/// How far an astral rift's exploration is, `in_progress` with a fleet at it.
pub(crate) const STATUS: &str = "status";
/// Written on a system in a psionic aura, which no sample save's system is.
pub(crate) const PSIONIC_AURA: &str = "psionic_aura";
/// The system a psionic aura is in; no sample save has an aura.
pub(crate) const SYSTEM: &str = "system";
/// Written on a cosmic storm, which no sample save has.
pub(crate) const CLUSTER: &str = "cluster";
/// The step of a cosmic storm's `path` it is on; no sample save has a storm.
pub(crate) const STORM_CURRENT_PATH_INDEX: &str = "storm_current_path_index";

/// Written on a leader who died and whom the game keeps, which no sample save has.
pub(crate) const DEATH_DATE: &str = "death_date";
/// What a paragon says, which no sample save's leader has.
pub(crate) const CUSTOM_CATCH_PHRASE: &str = "custom_catch_phrase";
/// The envoys at the galactic community, which no sample save's has yet.
pub(crate) const EMISSARIES: &str = "emissaries";
/// An ideology's advocates.
pub(crate) const ADVOCATES: &str = "advocates";
/// Written on a leader who stopped ageing for a while, which no sample save has.
pub(crate) const DAYS_FROZEN: &str = "days_frozen";

/// Written on a planet while it terraforms, which no sample save's planet does, so the
/// save-key test cannot look for it.
pub(crate) const TERRAFORM_PROCESS: &str = "terraform_process";

/// Written on a planet once it has been bombarded, which no sample save's has.
pub(crate) const ORBITAL_DEVASTATION: &str = "orbital_devastation";

/// Written on a planet that shows a megastructure's icon, by 3.10 to 3.14 only; no sample save
/// is of those versions.
pub(crate) const TRIGGER_MEGASTRUCTURE_ICON: &str = "trigger_megastructure_icon";

/// A notification still on screen, which the 4.6 sample alone has one of.
pub(crate) const MESSAGE: &str = "message";
/// The day a pop faction last lost its right to form, counted as [`crate::date::GameDate::days`]
/// counts; seen from 4.5.2 on, and no sample save has a faction.
pub(crate) const UNFORMABLE_SINCE: &str = "unformable_since";

/// A construction ship's order to start a megastructure, which no sample save's fleet holds.
pub(crate) const BUILD_MEGASTRUCTURE_FLEET_ORDER: &str = "build_megastructure_fleet_order";

/// What a dug dig site adds to its entry, which no sample save's site has.
pub(crate) const COMPLETED: &str = "completed";

/// A planet flag an Arc Furnace sets on the planet it is built around, which no sample save
/// has.
pub(crate) const HAS_ARC_FURNACE: &str = "has_arc_furnace";

/// A planet flag a Galactic Hall sets, from 4.6, on the planet it stands on, which no sample
/// save has.
pub(crate) const HAS_GALACTIC_HALL: &str = "has_galactic_hall_megastructure";

/// The keys only the `meta` member writes, which the save-key test does not look for.
pub(crate) mod meta {
    pub(crate) const DATE: &str = "date";
    pub(crate) const IRONMAN: &str = "ironman";
    pub(crate) const META_FLEETS: &str = "meta_fleets";
    pub(crate) const META_PLANETS: &str = "meta_planets";
    pub(crate) const NAME: &str = "name";
    pub(crate) const PLAYER_PORTRAIT: &str = "player_portrait";
    pub(crate) const VERSION: &str = "version";
}

/// The keys of a static galaxy scenario script, which shares only a few names with a save.
pub(crate) mod scenario {
    pub(crate) const ADD: &str = "add";
    pub(crate) const ADD_HYPERLANE: &str = "add_hyperlane";
    pub(crate) const ADVANCED_EMPIRE_DEFAULT: &str = "advanced_empire_default";
    pub(crate) const BASE: &str = "base";
    pub(crate) const COLONIZABLE_PLANET_ODDS: &str = "colonizable_planet_odds";
    pub(crate) const COORDINATE_TRANSFORM: &str = "coordinate_transform";
    pub(crate) const CORE_RADIUS: &str = "core_radius";
    pub(crate) const CRISIS_STRENGTH: &str = "crisis_strength";
    pub(crate) const EFFECT: &str = "effect";
    pub(crate) const EXTRA_CRISIS_STRENGTH: &str = "extra_crisis_strength";
    pub(crate) const FACTOR: &str = "factor";
    pub(crate) const FALLEN_EMPIRE_DEFAULT: &str = "fallen_empire_default";
    pub(crate) const FALLEN_EMPIRE_MAX: &str = "fallen_empire_max";
    pub(crate) const FROM: &str = "from";
    pub(crate) const HAS_COUNTRY_FLAG: &str = "has_country_flag";
    pub(crate) const HAS_TRAIT: &str = "has_trait";
    pub(crate) const ID: &str = "id";
    pub(crate) const INITIALIZER: &str = "initializer";
    pub(crate) const MARAUDER_EMPIRE_DEFAULT: &str = "marauder_empire_default";
    pub(crate) const MARAUDER_EMPIRE_MAX: &str = "marauder_empire_max";
    pub(crate) const MAX: &str = "max";
    pub(crate) const MIN: &str = "min";
    pub(crate) const MODIFIER: &str = "modifier";
    pub(crate) const NAME: &str = "name";
    pub(crate) const NEBULA: &str = "nebula";
    pub(crate) const NOMAD_EMPIRE_DEFAULT: &str = "nomad_empire_default";
    pub(crate) const NOMAD_EMPIRE_MAX: &str = "nomad_empire_max";
    pub(crate) const NUM_EMPIRES: &str = "num_empires";
    pub(crate) const NUM_EMPIRE_DEFAULT: &str = "num_empire_default";
    pub(crate) const NUM_GATEWAYS: &str = "num_gateways";
    pub(crate) const NUM_GATEWAYS_DEFAULT: &str = "num_gateways_default";
    pub(crate) const NUM_HYPERLANES: &str = "num_hyperlanes";
    pub(crate) const NUM_HYPERLANES_DEFAULT: &str = "num_hyperlanes_default";
    pub(crate) const NUM_NEBULAS: &str = "num_nebulas";
    pub(crate) const NUM_WORMHOLE_PAIRS: &str = "num_wormhole_pairs";
    pub(crate) const NUM_WORMHOLE_PAIRS_DEFAULT: &str = "num_wormhole_pairs_default";
    pub(crate) const POSITION: &str = "position";
    pub(crate) const PREVENT_HYPERLANE: &str = "prevent_hyperlane";
    pub(crate) const PRIMITIVE_ODDS: &str = "primitive_odds";
    pub(crate) const PRIORITY: &str = "priority";
    pub(crate) const RADIUS: &str = "radius";
    pub(crate) const SETUP_SCENARIO: &str = "setup_scenario";
    pub(crate) const SPAWN_DESIGN: &str = "spawn_design";
    pub(crate) const SPAWN_WEIGHT: &str = "spawn_weight";
    pub(crate) const STATIC_GALAXY_SCENARIO: &str = "static_galaxy_scenario";
    pub(crate) const SUPPORTS_SHAPE: &str = "supports_shape";
    pub(crate) const SYSTEM: &str = "system";
    pub(crate) const TO: &str = "to";
    pub(crate) const VALUE_PREFIX: &str = "value:";
    pub(crate) const X: &str = "x";
    pub(crate) const Y: &str = "y";
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::path::{Path, PathBuf};
    use std::sync::OnceLock;

    use super::*;
    use crate::archive;

    const TESTDATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata");

    /// A sample save's file name, the version its meta holds and the keys it writes.
    struct Sample {
        name: String,
        version: String,
        written: HashSet<Vec<u8>>,
    }

    /// Every sample save, read once for both tests.
    fn samples() -> &'static [Sample] {
        static SAMPLES: OnceLock<Vec<Sample>> = OnceLock::new();
        SAMPLES.get_or_init(|| {
            let samples: Vec<Sample> = sample_saves().iter().map(|path| read(path)).collect();
            assert!(!samples.is_empty(), "no .sav in {TESTDATA}");
            samples
        })
    }

    fn sample_saves() -> Vec<PathBuf> {
        let mut saves: Vec<PathBuf> = std::fs::read_dir(TESTDATA)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|ext| ext == "sav"))
            .collect();
        saves.sort();
        saves
    }

    fn read(path: &Path) -> Sample {
        let save = archive::read_sav(path).unwrap();
        Sample {
            name: path.file_name().unwrap().to_string_lossy().into_owned(),
            version: archive::parse_meta(&save.meta).unwrap().version,
            written: keys_written(&save.gamestate),
        }
    }

    /// The keys the save writes: `<key>=` at a line start after any tabs.
    fn keys_written(gamestate: &[u8]) -> HashSet<Vec<u8>> {
        gamestate
            .split(|&b| b == b'\n')
            .filter_map(|line| {
                let line = &line[line.iter().take_while(|&&b| b == b'\t').count()..];
                let eq = memchr::memchr(b'=', line)?;
                Some(line[..eq].to_vec())
            })
            .collect()
    }

    #[test]
    fn every_save_key_is_written_by_each_sample_save() {
        let mut missing = Vec::new();
        // The 3.x sample is there for lane edits; it predates keys the core reads.
        for sample in samples().iter().filter(|s| s.version.contains(" v4.")) {
            for key in ALL {
                if !OPTIONAL.contains(key) && !sample.written.contains(key.as_bytes()) {
                    missing.push(format!("{key} is not written by {}", sample.name));
                }
            }
        }
        assert!(
            missing.is_empty(),
            "the game no longer writes these keys, or a sample save lacks them and they belong in OPTIONAL:\n{}",
            missing.join("\n")
        );
    }

    #[test]
    fn every_optional_key_is_written_by_some_sample_save() {
        for key in OPTIONAL {
            assert!(ALL.contains(key), "{key} is in OPTIONAL but not in ALL");
            assert!(
                samples().iter().any(|s| s.written.contains(key.as_bytes())),
                "{key} is in OPTIONAL but no sample save writes it"
            );
        }
    }
}
