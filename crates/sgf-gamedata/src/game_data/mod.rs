//! The registries of [`crate::GameData`], grouped by what they describe.

pub mod bodies;
pub mod drawing;
pub mod empires;
pub mod galaxy;
pub mod leaders;
pub mod structures;

pub use bodies::Bodies;
pub use drawing::Drawing;
pub use empires::Empires;
pub use galaxy::Galaxy;
pub use leaders::Leaders;
pub use structures::Structures;
