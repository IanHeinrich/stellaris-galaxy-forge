//! Turning an op's decision into `.sav` bytes.
//!
//! The graph says what should change; this says how a save says it. A system's position
//! and every lane touching it live inside the two `galactic_object` entities, so a move
//! rewrites lengths on both ends, and a nebula's `galactic_object` member lines have to
//! be kept in step by hand.
//!
//! One module per op or per thing an op writes, each named for it.

pub(crate) mod add_body;
pub(crate) mod add_habitat;
pub(crate) mod add_megastructure;
pub(crate) mod add_ring_world;
pub(crate) mod add_system;
pub(crate) mod add_systems;
pub(crate) mod anomaly;
pub(crate) mod asteroid_names;
pub(crate) mod belts;
pub(crate) mod bodies;
pub(crate) mod bulk;
pub(crate) mod construction;
pub(crate) mod copy_bodies;
pub(crate) mod delete_fleet;
pub(crate) mod delete_megastructure;
pub(crate) mod delete_pre_ftl;
pub(crate) mod delete_ring_world;
pub(crate) mod delete_system;
pub(crate) mod deposits;
pub(crate) mod dig_site;
pub(crate) mod dismantle;
pub(crate) mod empire_name;
pub(crate) mod event_target;
pub(crate) mod flag;
pub(crate) mod flag_colors;
pub(crate) mod flags;
pub(crate) mod fleet_teardown;
pub(crate) mod fleets;
pub(crate) mod footprint;
pub(crate) mod galaxy_setting;
pub(crate) mod game_tables;
pub(crate) mod government;
pub(crate) mod gray;
pub(crate) mod id_list;
pub(crate) mod initializer_counter;
pub(crate) mod lanes;
pub(crate) mod leader_edits;
pub(crate) mod leader_release;
pub(crate) mod leader_roster;
pub(crate) mod leaders;
pub(crate) mod lgate;
pub(crate) mod map_colors;
pub(crate) mod megastructure_links;
pub(crate) mod move_fleet;
pub(crate) mod move_megastructure;
pub(crate) mod move_planet;
pub(crate) mod move_system;
pub(crate) mod name_pool;
pub(crate) mod nebula;
pub(crate) mod orbital_lines;
pub(crate) mod outpost;
pub(crate) mod paragon;
pub(crate) mod pending_event;
pub(crate) mod place;
pub(crate) mod planet_class;
pub(crate) mod planet_entity;
pub(crate) mod planet_entry;
pub(crate) mod planet_landscape;
pub(crate) mod planet_modifier;
pub(crate) mod planet_ring;
pub(crate) mod planet_size;
pub(crate) mod pre_ftl;
pub(crate) mod pre_ftl_age;
pub(crate) mod precursor;
pub(crate) mod precursor_planet;
pub(crate) mod remove_planet;
pub(crate) mod remove_system;
pub(crate) mod rename_planet;
pub(crate) mod rename_system;
pub(crate) mod replace_system;
pub(crate) mod restore;
pub(crate) mod set_date;
pub(crate) mod set_megastructure_type;
pub(crate) mod shared;
pub(crate) mod spawned_planet;
pub(crate) mod star_class;
pub(crate) mod stored_resources;
pub(crate) mod surveys;
pub(crate) mod swap_system;
pub(crate) mod system_height;
pub(crate) mod system_kept;
pub(crate) mod system_owner;
pub(crate) mod teardown;
pub(crate) mod timed_modifiers;
pub(crate) mod variables;
pub(crate) mod visited;
pub(crate) mod wormhole;
pub(crate) mod wormhole_pair;
