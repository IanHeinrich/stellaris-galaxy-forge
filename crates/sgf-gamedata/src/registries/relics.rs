//! `common/relics`: the relics an empire can have, in definition order, with what having each does
//! and whether it leans on the events that give it.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use sgf_core::cst::Node;

use crate::Diagnostic;
use crate::condition::Condition;
use crate::install::layers::Layout;
use crate::install::script::{Def, ParsedDir, Variables};
use crate::registries::registry::{self, FromDef, InOrder};
use crate::scripts::ScriptIndex;

pub type Relics = InOrder<RelicDef>;

/// The on_action the game runs as an empire gets a relic.
const RECEIVED: &str = "on_relic_received";
/// The triggers by which an event of it asks which relic that was.
const NAMES_RELIC: [&str; 2] = ["last_received_relic", "has_relic"];

#[derive(Debug, Clone, PartialEq)]
pub struct RelicDef {
    pub key: String,
    /// Its `portrait`, a `GFX_` sprite or a texture path.
    pub icon: Option<String>,
    /// What having it does.
    pub bonuses: Vec<RelicBonus>,
    /// Whether part of what it does needs what the events that give it leave on the empire: a flag
    /// or variable it reads and never sets, or an event the game runs as an empire gets it.
    pub event_bound: bool,
    /// The definition file it was read from.
    pub source: PathBuf,
}

/// A `triggered_country_modifier` of a relic.
#[derive(Debug, Clone, PartialEq)]
pub struct RelicBonus {
    /// What its empire has to be for it to count.
    pub when: Condition,
    pub modifiers: Vec<(String, f64)>,
    /// The localisation key of what it says it does.
    pub text: Option<String>,
}

impl FromDef for RelicDef {
    const DIR: &'static str = "common/relics";

    fn read(key: String, def: &Def) -> Self {
        let bonus = |block: &Node| {
            let conditions = block.find_all("potential", &def.src);
            let mut modifiers = def.numbers(block);
            for inner in block.find_all("modifier", &def.src) {
                modifiers.extend(def.numbers(inner));
            }
            // The factor the modifiers beside it are multiplied by.
            modifiers.retain(|(key, _)| key != "mult");
            RelicBonus {
                when: Condition::All(
                    conditions
                        .map(|block| Condition::of_def(block, def))
                        .collect(),
                ),
                modifiers,
                text: (block.find("custom_tooltip", &def.src))
                    .and_then(|text| text.scalar_str(&def.src))
                    .map(str::to_owned),
            }
        };
        let mut marks = Marks::default();
        marks.take(&def.node, &def.src);
        Self {
            icon: def.scalar("portrait").map(str::to_owned),
            bonuses: (def.node.find_all("triggered_country_modifier", &def.src))
                .map(bonus)
                .collect(),
            event_bound: marks.read.iter().any(|name| !marks.set.contains(name)),
            source: def.file.clone(),
            key,
        }
    }
}

/// The flags, variables and saved event targets a definition reads, and those it sets itself.
#[derive(Default)]
struct Marks<'a> {
    read: HashSet<&'a str>,
    set: HashSet<&'a str>,
}

impl<'a> Marks<'a> {
    fn take(&mut self, node: &'a Node, src: &'a [u8]) {
        for child in node.children() {
            let Some(key) = child.key_str(src) else {
                continue;
            };
            let named = |key: &str| child.find(key, src)?.scalar_str(src);
            match (key, child.scalar_str(src)) {
                ("has_country_flag" | "is_variable_set", Some(name)) => {
                    self.read.insert(name);
                }
                ("set_country_flag", Some(name)) => {
                    self.set.insert(name);
                }
                // A factor written as a bare word is a variable of the empire's.
                ("mult" | "multiplier", Some(factor)) if is_variable(factor) => {
                    self.read.insert(factor);
                }
                (_, Some(value)) => {
                    self.read.extend(value.strip_prefix("event_target:"));
                }
                ("check_variable", None) => self.read.extend(named("which")),
                ("set_variable", None) => self.set.extend(named("which")),
                ("set_country_flag" | "set_timed_country_flag", None) => {
                    self.set.extend(named("flag"));
                }
                (_, None) => self.take(child, src),
            }
        }
    }
}

fn is_variable(factor: &str) -> bool {
    let mut letters = factor.bytes();
    letters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && letters.all(|each| each.is_ascii_alphanumeric() || each == b'_')
}

pub(crate) fn load(
    layout: &Layout,
    globals: &Arc<Variables>,
    scripts: &ScriptIndex,
    diagnostics: &mut Vec<Diagnostic>,
) -> Relics {
    let dir = ParsedDir::load(layout, RelicDef::DIR, diagnostics);
    let mut relics: Relics = registry::in_order(dir, globals, diagnostics);
    let received = received(scripts);
    for def in relics.iter_mut() {
        def.event_bound |= received.contains(&def.key);
    }
    relics
}

/// The relics an event the game runs as an empire gets one asks for by name.
fn received(scripts: &ScriptIndex) -> HashSet<String> {
    let mut named = HashSet::new();
    for id in scripts.events_fired_by(RECEIVED) {
        let Some(event) = scripts.event_script(id) else {
            continue;
        };
        for trigger in event.blocks(&["trigger"]) {
            let asked = NAMES_RELIC
                .iter()
                .flat_map(|key| trigger.find_all(key, event.src()));
            named.extend(asked.filter_map(|node| Some(node.scalar_str(event.src())?.to_owned())));
        }
    }
    named
}
