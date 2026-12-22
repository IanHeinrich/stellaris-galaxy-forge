//! `common/pop_jobs` and `common/pop_categories`: how likely a new leader is to come from each
//! job and each stratum, which `common/leader_classes/00_README.txt` explains.

use std::sync::Arc;

use sgf_core::cst::Node;

use crate::Diagnostic;
use crate::condition::Subject;
use crate::install::layers::Layout;
use crate::install::script::{self, Def, Variables};
use crate::registries::registry::Registry;
use crate::weight::Weight;

pub(crate) const JOBS_DIR: &str = "common/pop_jobs";
pub(crate) const STRATA_DIR: &str = "common/pop_categories";

/// What a block that writes no `base` starts at.
const BLOCK_BASE: f64 = 1.0;

pub(crate) type BackgroundWeightsByKey = Registry<BackgroundWeights>;

/// What a job or a stratum weighs as the background of a leader.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BackgroundWeights {
    any: Option<Weight>,
    /// By leader class.
    classes: Vec<(String, Weight)>,
    /// By the regular tier of an ethic of the empire.
    ethics: Vec<(String, Weight)>,
}

impl BackgroundWeights {
    fn read(def: &Def) -> Self {
        let any = Weight::read(&def.node, "leader_background_weight", def, BLOCK_BASE);
        Self {
            any,
            classes: entries(def, "leader_background_class_weight"),
            ethics: entries(def, "leader_background_ethic_weight"),
        }
    }

    /// The weight for a leader of `class` in an empire of `ethics`, regular tiers all. One that
    /// sets no weight for every leader has `base` for it.
    pub(crate) fn evaluate(
        &self,
        subject: &dyn Subject,
        class: &str,
        ethics: &[&str],
        base: f64,
    ) -> f64 {
        let any = self.any.as_ref().map_or(base, |any| any.evaluate(subject));
        let classes = self.classes.iter().filter(|(key, _)| key == class);
        let ethics = self
            .ethics
            .iter()
            .filter(|(key, _)| ethics.contains(&key.as_str()));
        any + classes
            .chain(ethics)
            .map(|(_, weight)| weight.evaluate(subject))
            .sum::<f64>()
    }
}

/// The weights of the block `key` of `def`, by their keys.
fn entries(def: &Def, key: &str) -> Vec<(String, Weight)> {
    let Some(block) = def.node.find(key, &def.src) else {
        return Vec::new();
    };
    let read = |entry: &Node| {
        let key = entry.key_str(&def.src)?;
        Some((key.to_owned(), Weight::read(block, key, def, BLOCK_BASE)?))
    };
    block.children().iter().filter_map(read).collect()
}

/// Every definition of `dir`, [`JOBS_DIR`] or [`STRATA_DIR`].
pub(crate) fn load(
    layout: &Layout,
    dir: &str,
    globals: &Arc<Variables>,
    diagnostics: &mut Vec<Diagnostic>,
) -> BackgroundWeightsByKey {
    script::parse_dir(layout, dir, globals, diagnostics)
        .into_iter()
        .map(|(key, def)| (key, BackgroundWeights::read(&def)))
        .collect()
}
