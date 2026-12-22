//! `common/named_colors`: the colours scripts tint an icon's layers with.

use crate::install::script::{Def, list_items};
use crate::registries::registry::{FromDef, Registry};

pub type NamedColors = Registry<NamedColor>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedColor {
    pub rgba: [u8; 4],
}

impl FromDef for NamedColor {
    const DIR: &'static str = "common/named_colors";

    fn skip(def: &Def) -> bool {
        rgba(def).is_none()
    }

    fn read(_key: String, def: &Def) -> Self {
        Self {
            rgba: rgba(def).unwrap_or([255; 4]),
        }
    }
}

/// `color = { r g b a }`, each from 0 to 255, the alpha 255 when it is left out.
fn rgba(def: &Def) -> Option<[u8; 4]> {
    let items = list_items(&def.node, "color", &def.src);
    let channel = |at: usize| Some(items.get(at)?.parse::<f64>().ok()?.clamp(0.0, 255.0) as u8);
    Some([
        channel(0)?,
        channel(1)?,
        channel(2)?,
        channel(3).unwrap_or(255),
    ])
}
