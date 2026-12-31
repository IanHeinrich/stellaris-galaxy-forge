use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, OnceLock};

use crate::textures::{Assets, Worlds};
use crate::{GraphicsDefines, Sprites, TextColors};

/// What the pictures and the coloured texts are drawn from.
#[derive(Debug, Clone)]
pub struct Drawing {
    pub sprites: Arc<Sprites>,
    /// `interface/*.gfx`: the colours of `§X` in the game's texts.
    pub text_colors: Arc<TextColors>,
    pub border: Arc<GraphicsDefines>,
    /// What the `.asset` and `.gfx` files of `gfx/models` say about each entity and model, read
    /// once for this layout and lent to the texture cache.
    pub(crate) models: Arc<Assets>,
    /// What the `gfx/worldgfx` files say each star lighting class draws with, read the first
    /// time a star disc asks.
    pub(crate) worlds: Arc<OnceLock<Worlds>>,
    /// The planet classes drawn from their icons alone, worked out once for this layout.
    pub(crate) flat_art: Arc<OnceLock<BTreeSet<String>>>,
    /// The planet classes drawn broken apart, worked out once for this layout.
    pub(crate) shattered: Arc<OnceLock<BTreeSet<String>>>,
    /// The portrait of each ambient object's model by its entity, for the entities that have
    /// one, worked out the first time the ambient objects are asked for.
    pub(crate) ambient_portraits: Arc<OnceLock<HashMap<String, String>>>,
}
