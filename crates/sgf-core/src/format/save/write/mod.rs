//! Turning an op's decision into `.sav` bytes.
//!
//! The graph says what should change; this says how a save says it. A system's position
//! and every lane touching it live inside the two `galactic_object` entities, so a move
//! rewrites lengths on both ends, and a nebula's `galactic_object` member lines have to
//! be kept in step by hand.
//!
//! One module per op or per thing an op writes, each named for it, in a folder for its
//! subject. What several subjects share is here.

pub(crate) mod bodies;
pub(crate) mod empires;
pub(crate) mod event_target;
pub(crate) mod flags;
pub(crate) mod fleets;
pub(crate) mod forget;
pub(crate) mod galaxy_setting;
pub(crate) mod game_tables;
pub(crate) mod id_list;
pub(crate) mod leaders;
pub(crate) mod lgate;
pub(crate) mod lists;
pub(crate) mod map;
pub(crate) mod megastructures;
pub(crate) mod name_pool;
pub(crate) mod place;
pub(crate) mod set_date;
pub(crate) mod shared;
pub(crate) mod table_rows;
pub(crate) mod teardown;
pub(crate) mod text_list;
pub(crate) mod timed_modifiers;
pub(crate) mod variables;
