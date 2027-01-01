//! What a save says, read for the ops that write it and for everything that only reads: the entity
//! pages, the session's queries and the validator. Nothing here imports a writer.

pub(crate) mod asteroid_names;
pub(crate) mod bodies;
pub(crate) mod body_specs;
pub(crate) mod colony;
pub(crate) mod colony_loss;
pub(crate) mod dates;
pub(crate) mod diplomacy;
pub(crate) mod flags;
pub(crate) mod government;
pub(crate) mod holders;
pub(crate) mod initializer_counter;
pub(crate) mod keep_habitats;
pub(crate) mod keep_megastructures;
pub(crate) mod keep_sections;
pub(crate) mod keep_standing;
pub(crate) mod keep_system;
pub(crate) mod megastructures;
pub(crate) mod name_pool;
pub(crate) mod planet_entry;
pub(crate) mod pre_ftl;
pub(crate) mod precursors;
pub(crate) mod ring_world_clearing;
pub(crate) mod stored_resources;
pub(crate) mod surveys;
pub(crate) mod table_rows;
pub(crate) mod technologies;
