//! What a leader trait's definition says it does: its modifiers by where they apply, the texts it
//! has instead of or beside them, and the abilities it gives. The format is in the install's
//! `common/traits/000_documentation_leader_traits.txt` and `common/README_TRIGGERED_MODIFIERS.txt`.

use sgf_core::cst::Node;

use crate::condition::Condition;
use crate::install::script::{Def, written_key};
use crate::registries::registry::{FromDef, Registry};
use crate::weight::Weight;

pub type ScriptValues = Registry<ScriptValueDef>;

/// The keys of a triggered modifier that say how its lines are shown or scaled, and are no lines.
const NOT_MODIFIERS: [&str; 13] = [
    "mult",
    "multiplier",
    "key",
    "custom_tooltip",
    "show_only_custom_tooltip",
    "fix_key",
    "should_mult_desc",
    "show_trigger_if_true",
    "show_trigger_if_false",
    "show_if_trigger_false",
    "trigger_true_key_override",
    "trigger_false_key_override",
    "optimize_memory",
];
/// Those of them that multiply its lines.
const MULTIPLIERS: [&str; 2] = ["mult", "multiplier"];

/// `common/script_values`: a number the game works out from a base and conditions.
#[derive(Debug, Clone, PartialEq)]
pub struct ScriptValueDef {
    pub key: String,
    /// `None` for one that reads more than a base and what its `modifier`s add to it.
    pub value: Option<Weight>,
}

impl FromDef for ScriptValueDef {
    const DIR: &'static str = "common/script_values";

    fn read(key: String, def: &Def) -> Self {
        let plain = (def.node.children().iter())
            .all(|child| matches!(child.key_str(&def.src), Some("base" | "modifier")));
        Self {
            value: plain.then(|| Weight::of_def(def, 0.0)),
            key,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TraitEffects {
    /// `custom_tooltip`: the text the game shows in place of every modifier.
    pub tooltip: Option<String>,
    /// `custom_tooltip_with_modifiers`: the texts it adds after them.
    pub added_tooltips: Vec<String>,
    pub descriptions: Vec<TriggeredText>,
    pub modifiers: Vec<TraitModifier>,
    /// `immortal_leaders = yes`.
    pub immortal: bool,
    /// `can_retreat = no`.
    pub no_retreat: bool,
    /// `ftl_inhibitor = yes`.
    pub ftl_inhibitor: bool,
}

/// A `triggered_desc`.
#[derive(Debug, Clone, PartialEq)]
pub struct TriggeredText {
    pub text: String,
    pub when: Option<Condition>,
    /// Whether it replaces every other text: `exclusive_trigger`.
    pub exclusive: bool,
}

/// What a trait's modifiers apply to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectScope {
    /// The leader.
    Leader,
    /// The empire whose council the leader sits on.
    Council,
    /// What the leader is assigned to, such as a ship.
    Assignment,
    Planet,
    System,
    Sector,
    Fleet,
    Army,
    Galcom,
    Federation,
    HomePlanet,
    /// The empire whose ideology the leader advocates.
    Advocate,
    Empire,
    /// The species that has the trait.
    Species,
}

impl EffectScope {
    /// The scope of the modifier block `key`, and whether it is a triggered one.
    fn of_key(key: &str) -> Option<(Self, bool)> {
        let (key, triggered) = match key.strip_prefix("triggered_") {
            Some(key) => (key, true),
            None => (key, false),
        };
        let scope = match key {
            "modifier" => Self::Assignment,
            "self_modifier" => Self::Leader,
            "councilor_modifier" => Self::Council,
            "planet_modifier" => Self::Planet,
            "system_modifier" => Self::System,
            "sector_modifier" => Self::Sector,
            "fleet_modifier" => Self::Fleet,
            "army_modifier" => Self::Army,
            "galcom_modifier" => Self::Galcom,
            "federation_modifier" => Self::Federation,
            "background_planet_modifier" => Self::HomePlanet,
            "advocate_modifier" => Self::Advocate,
            "country_modifier" => Self::Empire,
            _ => return None,
        };
        Some((scope, triggered))
    }
}

/// One block of modifiers.
#[derive(Debug, Clone, PartialEq)]
pub struct TraitModifier {
    pub scope: EffectScope,
    /// `potential`; `None` for a block that always applies.
    pub when: Option<Condition>,
    /// Its `modifier = value` lines; empty where only its own texts are shown.
    pub lines: Vec<(String, f64)>,
    /// Whether it has a modifier whose value is no number the install gives.
    pub unread: bool,
    pub scale: Scale,
    /// `custom_tooltip`s of the block.
    pub tooltips: Vec<String>,
    /// `fix_key`: the text each line is shown in, its name and value put in.
    pub line_text: Option<String>,
    /// `show_if_trigger_false`: the game lists the lines whether or not the condition holds.
    pub always_shown: bool,
    /// `trigger_true_key_override`: what the game says above the lines of its condition.
    pub condition_text: Option<String>,
    /// `trigger_false_key_override`: what it says when the condition does not hold.
    pub unmet_text: Option<String>,
}

/// What the lines of a [`TraitModifier`] are multiplied by.
#[derive(Debug, Clone, PartialEq)]
pub enum Scale {
    By(f64),
    /// The leader's level.
    Skill,
    /// A [`ScriptValueDef`] by name.
    Value(String),
    /// Something only a running game knows.
    Unknown,
}

impl Scale {
    fn read(block: &Node, def: &Def) -> Self {
        let Some(text) = (MULTIPLIERS.iter()).find_map(|key| written_key(block, key, &def.src))
        else {
            return Self::By(1.0);
        };
        if let Some(number) = def.number_of(&text) {
            return Self::By(number);
        }
        match text.split_once(':') {
            Some(("trigger", "has_total_skill")) => Self::Skill,
            Some(("value", name)) if !name.contains('|') => Self::Value(name.to_owned()),
            _ => Self::Unknown,
        }
    }
}

impl TraitEffects {
    pub(crate) fn read(def: &Def) -> Self {
        let (node, src) = (&def.node, &def.src);
        let text = |key: &str| def.scalar(key).map(str::to_owned);
        Self {
            tooltip: text("custom_tooltip"),
            added_tooltips: scalars(node, "custom_tooltip_with_modifiers", src),
            descriptions: (node.find_all("triggered_desc", src))
                .filter_map(|block| {
                    let exclusive = block.find("exclusive_trigger", src);
                    let when = exclusive.or_else(|| block.find("trigger", src));
                    Some(TriggeredText {
                        text: block.find("text", src)?.scalar_str(src)?.to_owned(),
                        when: when.map(|when| Condition::of_def(when, def)),
                        exclusive: exclusive.is_some(),
                    })
                })
                .collect(),
            modifiers: (node.children().iter())
                .filter_map(|block| {
                    let (scope, triggered) = EffectScope::of_key(block.key_str(src)?)?;
                    Some(TraitModifier::read(scope, triggered, block, def))
                })
                .collect(),
            immortal: def.flag("immortal_leaders"),
            no_retreat: def.scalar("can_retreat") == Some("no"),
            ftl_inhibitor: def.flag("ftl_inhibitor"),
        }
    }
}

impl TraitModifier {
    pub(super) fn read(scope: EffectScope, triggered: bool, block: &Node, def: &Def) -> Self {
        let src = &def.src;
        let text = |key: &str| Some(block.find(key, src)?.scalar_str(src)?.to_owned());
        let tooltips = scalars(block, "custom_tooltip", src);
        let only_tooltips =
            !tooltips.is_empty() && text("show_only_custom_tooltip").as_deref() != Some("no");
        let mut lines = Vec::new();
        let mut unread = false;
        if !only_tooltips {
            for part in std::iter::once(block).chain(block.find_all("modifier", src)) {
                let read = def.numbers(part);
                unread |= (part.children().iter())
                    .filter(|child| child.scalar_span().is_some())
                    .filter_map(|child| child.key_str(src))
                    .any(|key| {
                        !NOT_MODIFIERS.contains(&key) && !read.iter().any(|(each, _)| each == key)
                    });
                lines.extend(read);
            }
            lines.retain(|(key, _)| !NOT_MODIFIERS.contains(&key.as_str()));
        }
        Self {
            scope,
            when: (block.find("potential", src))
                .filter(|_| triggered)
                .map(|when| Condition::of_def(when, def)),
            lines,
            unread,
            scale: Scale::read(block, def),
            tooltips,
            line_text: text("fix_key"),
            always_shown: text("show_if_trigger_false").as_deref() == Some("yes"),
            condition_text: text("trigger_true_key_override"),
            unmet_text: text("trigger_false_key_override"),
        }
    }
}

fn scalars(node: &Node, key: &str, src: &[u8]) -> Vec<String> {
    node.find_all(key, src)
        .filter_map(|found| found.scalar_str(src))
        .map(str::to_owned)
        .collect()
}
