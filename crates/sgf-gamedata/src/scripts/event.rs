//! One event of the playset, looked up by its id, and the blocks of it that run.

use std::sync::Arc;

use sgf_core::cst::Node;

use crate::install::script::{Names, Variables};
use crate::install::walk::Script;
use crate::scripts::index::{ParsedScript, ScriptIndex};

/// The blocks an event runs whatever its window is answered with, in order.
pub(crate) const FIRED_BLOCKS: [&str; 2] = ["immediate", "after"];

/// The blocks of an event that run its effects, in order: an option's run once it is picked.
pub(crate) const EFFECT_BLOCKS: [&str; 3] = ["immediate", "option", "after"];

/// The keys of an option that are not effects, beside its trigger, its tooltips and its
/// `modifier`, which are not effects anywhere.
pub(crate) const OPTION_FIELDS: [&str; 10] = [
    "ai_chance",
    "allow",
    "default_hide_option",
    "exclusive_trigger",
    "hide_option_if_not_allowed",
    "is_dialog_only",
    "name",
    "response_text",
    "sound",
    "tag",
];

/// An event's block, and the file it is written in.
pub(crate) struct EventScript {
    parsed: Arc<ParsedScript>,
    /// Which of the file's statements the event is.
    at: usize,
}

impl ScriptIndex {
    /// The event with this id as the game reads it; `None` when no file defines it, or the one
    /// that does cannot be parsed.
    pub(crate) fn event_script(&self, id: &str) -> Option<EventScript> {
        let found = self.event(id)?;
        let parsed = self.parsed(&found.file)?;
        let at = parsed.place_of(found.offset)?;
        Some(EventScript { parsed, at })
    }
}

impl EventScript {
    pub(crate) fn node(&self) -> &Node {
        &self.parsed.root.children()[self.at]
    }

    pub(crate) fn src(&self) -> &[u8] {
        &self.parsed.src
    }

    pub(crate) fn script(&self, globals: &Arc<Variables>) -> Script<'_> {
        self.parsed.script(globals)
    }

    /// Each block of the event under one of `keys`, those of the first key first.
    pub(crate) fn blocks(&self, keys: &'static [&str]) -> impl Iterator<Item = &Node> {
        keys.iter()
            .flat_map(|key| self.node().find_all(key, self.src()))
    }
}

impl ParsedScript {
    /// The file's text for a walk, over the install's variables `globals`.
    pub(crate) fn script(&self, globals: &Arc<Variables>) -> Script<'_> {
        let names = Names::of_file(self.root.children(), &self.src, Arc::clone(globals));
        Script::of_file(&self.src, names)
    }
}
