//! `common/strategic_resources`: what an empire can store, in the order the files define it,
//! which is the order a save lists an empire's stored amounts in.

use std::path::PathBuf;
use std::sync::Arc;

use crate::Diagnostic;
use crate::install::layers::Layout;
use crate::install::script::{ParsedDir, Variables};

pub(crate) const DIR: &str = "common/strategic_resources";

#[derive(Debug, Clone, PartialEq)]
pub struct StrategicResourceDef {
    pub key: String,
    /// `max`: how much an empire can store before what raises it; `None` for no limit.
    pub max: Option<f64>,
    /// The definition file it was read from.
    pub source: PathBuf,
}

#[derive(Debug, Default)]
pub struct StrategicResources(Vec<StrategicResourceDef>);

impl StrategicResources {
    /// Every resource across the layout's winning files, in filename then file order. A key a
    /// later file repeats keeps its place and is read as that file writes it.
    pub(crate) fn load(
        layout: &Layout,
        globals: &Arc<Variables>,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Self {
        let dir = ParsedDir::load(layout, DIR, diagnostics);
        let order: Vec<String> = dir
            .roots()
            .flat_map(|(root, src)| root.children().iter().filter_map(|node| node.key_str(src)))
            .map(str::to_owned)
            .collect();
        let mut defs = dir.into_defs(globals, diagnostics);
        let read = |key: String| {
            let def = defs.remove(&key)?;
            Some(StrategicResourceDef {
                key,
                max: def.number("max"),
                source: def.file,
            })
        };
        Self(order.into_iter().filter_map(read).collect())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &StrategicResourceDef> {
        self.0.iter()
    }
}
