//! `common/strategic_resources`: what an empire can store, in the order the files define it,
//! which is the order a save lists an empire's stored amounts in.

use std::path::PathBuf;

use crate::install::script::Def;
use crate::registries::registry::{FromDef, InOrder};

pub type StrategicResources = InOrder<StrategicResourceDef>;

#[derive(Debug, Clone, PartialEq)]
pub struct StrategicResourceDef {
    pub key: String,
    /// `max`: how much an empire can store before what raises it; `None` for no limit.
    pub max: Option<f64>,
    /// The definition file it was read from.
    pub source: PathBuf,
}

impl FromDef for StrategicResourceDef {
    const DIR: &'static str = "common/strategic_resources";

    fn read(key: String, def: &Def) -> Self {
        Self {
            key,
            max: def.number("max"),
            source: def.file.clone(),
        }
    }
}
