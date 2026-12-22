use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::GameData;
use crate::install::layers::VANILLA;
use crate::registries::strategic_resources::StrategicResourceDef;

/// A resource an empire can store.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StrategicResourceView {
    pub key: String,
    /// Its localised name, or the key made readable.
    pub name: String,
    /// A `sprite:` texture key; `None` when the install has no icon for it.
    pub icon: Option<String>,
    /// How much an empire can store before what raises it; `None` for no limit.
    pub max: Option<f64>,
    /// The mod whose file defines it; `None` for the base game.
    pub source: Option<String>,
}

impl StrategicResourceView {
    fn new(def: &StrategicResourceDef, gd: &GameData) -> Self {
        Self {
            key: def.key.clone(),
            name: gd.loc.name_or_readable(&def.key),
            icon: gd.resource_icon_key(&def.key),
            max: def.max,
            source: gd
                .layout
                .layer_of(&def.source)
                .map(|(layer, _)| layer.name.clone())
                .filter(|name| name != VANILLA),
        }
    }
}

impl GameData {
    /// Every resource an empire can store, in definition order.
    pub fn strategic_resource_views(&self) -> Vec<StrategicResourceView> {
        self.strategic_resources
            .iter()
            .map(|def| StrategicResourceView::new(def, self))
            .collect()
    }
}
