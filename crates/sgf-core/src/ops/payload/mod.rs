//! The payloads ops take: the specs of what an add writes, the entries of the plural ops
//! and the save tables a refusal names.

mod bodies;
mod empires;
mod leaders;
mod map;
mod megastructures;
mod restore;

pub use bodies::*;
pub use empires::*;
pub use leaders::*;
pub use map::*;
pub use megastructures::*;
pub use restore::*;
