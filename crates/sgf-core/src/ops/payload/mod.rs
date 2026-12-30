//! The payloads ops take: the specs of what an add writes, the entries of the plural ops
//! and the save tables a refusal names.

mod bodies;
mod empires;
mod kept_structures;
mod leaders;
mod map;
mod megastructures;
mod ring_world;

pub use bodies::*;
pub use empires::*;
pub use kept_structures::*;
pub use leaders::*;
pub use map::*;
pub use megastructures::*;
pub use ring_world::*;
