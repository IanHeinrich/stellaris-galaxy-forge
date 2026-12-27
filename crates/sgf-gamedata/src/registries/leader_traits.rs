//! The traits of `common/traits` a leader can have, which are the ones with a `leader_class`.

use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::condition::{Condition, Subject};
use crate::install::script::{Def, list_items};
use crate::registries::named_colors::NamedColors;
use crate::registries::registry::InOrder;
use crate::registries::scripted_triggers::ScriptedTriggers;
use crate::registries::trait_effects::TraitEffects;
use crate::registries::traits::{IconLayer, layers};
use crate::weight::Weight;

/// The `selectable_weight` of a trait that writes none.
const DEFAULT_WEIGHT: f64 = 100.0;

/// The start of the sprites that mark a trait's tier on its icon, which end in the tier.
const TIER_MARK: &str = "GFX_trait_tier_";

pub type LeaderTraits = InOrder<LeaderTraitDef>;

#[derive(Debug, Clone, PartialEq)]
pub struct LeaderTraitDef {
    pub key: String,
    pub classes: TraitClasses,
    pub kind: LeaderTraitKind,
    /// The tier its icon is marked with.
    pub tier_mark: Option<u32>,
    /// `replace_traits`: the traits it takes the place of, such as its own lower tier.
    pub replaces: Vec<String>,
    /// `opposites`: the traits that keep a leader who has one from gaining this.
    pub opposites: Vec<String>,
    /// The DLC without which its `leader_potential_add` never holds.
    pub dlcs: Vec<String>,
    /// Whether it has an `on_gained_effect`.
    pub gain_effect: bool,
    pub pick: TraitPick,
    /// What it does.
    pub effects: TraitEffects,
    /// Its icon from the bottom up, as a leader looks who is neither ruler nor councillor.
    pub icon: Vec<IconLayer>,
    /// The definition file it was read from.
    pub source: PathBuf,
}

/// How the game chooses a trait for the offer a leader gets with a level.
#[derive(Debug, Clone, PartialEq)]
pub struct TraitPick {
    /// Whether it is ever offered: not one with `randomized = no`, nor one that needs a species
    /// trait, a government or a technology, which nothing here reads.
    pub random: bool,
    /// `leader_potential_add`.
    pub potential: Option<Condition>,
    /// `selectable_weight`.
    pub weight: Weight,
}

impl TraitPick {
    fn read(def: &Def) -> Self {
        let needs = ["requires_traits", "requires_governments", "prerequisites"];
        Self {
            random: def.scalar("randomized") != Some("no")
                && (needs.iter()).all(|key| list_items(&def.node, key, &def.src).is_empty()),
            potential: (def.node.find("leader_potential_add", &def.src))
                .map(|potential| Condition::of_def(potential, def)),
            weight: Weight::read(&def.node, "selectable_weight", def, DEFAULT_WEIGHT)
                .unwrap_or_else(|| Weight::fixed(DEFAULT_WEIGHT)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraitClasses {
    All,
    Only(Vec<String>),
}

impl TraitClasses {
    /// `None` for a trait no leader class can have, which is a species trait.
    pub(super) fn read(def: &Def) -> Option<Self> {
        let written = def.node.find("leader_class", &def.src)?;
        Some(match written.scalar_str(&def.src) {
            Some("all") => Self::All,
            Some(class) => Self::Only(vec![class.to_owned()]),
            None => Self::Only(list_items(&def.node, "leader_class", &def.src)),
        })
    }
}

/// When a leader can gain a trait: `leader_trait_type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LeaderTraitKind {
    Basic,
    Veteran,
    Subclass,
    Destiny,
    Negative,
}

impl LeaderTraitKind {
    fn read(def: &Def) -> Self {
        match def.scalar("leader_trait_type") {
            Some("veteran") => Self::Veteran,
            Some("subclass") => Self::Subclass,
            Some("destiny") => Self::Destiny,
            Some("negative") => Self::Negative,
            _ => Self::Basic,
        }
    }
}

pub(super) fn read(
    key: String,
    classes: TraitClasses,
    def: Def,
    triggers: &ScriptedTriggers,
    colours: &NamedColors,
) -> LeaderTraitDef {
    let icon = layers(&def, triggers, colours);
    let pick = TraitPick::read(&def);
    LeaderTraitDef {
        classes,
        kind: LeaderTraitKind::read(&def),
        tier_mark: icon
            .iter()
            .find_map(|layer| layer.texture.strip_prefix(TIER_MARK)?.parse().ok()),
        replaces: list_items(&def.node, "replace_traits", &def.src),
        opposites: list_items(&def.node, "opposites", &def.src),
        dlcs: (pick.potential.as_ref())
            .map_or_else(Vec::new, |potential| needed_dlcs(potential, triggers)),
        gain_effect: def
            .node
            .find("on_gained_effect", &def.src)
            .is_some_and(|effect| !effect.children().is_empty()),
        pick,
        effects: TraitEffects::read(&def),
        icon,
        key,
        source: def.file,
    }
}

fn needed_dlcs(potential: &Condition, triggers: &ScriptedTriggers) -> Vec<String> {
    let mut dlcs = Vec::new();
    potential.dlcs(triggers, &mut dlcs);
    dlcs.retain(|dlc| potential.evaluate(&Without { dlc, triggers }) == Some(false));
    dlcs
}

/// The next level of each leader trait that has one, both by key.
pub struct NextLevels<'a>(HashMap<&'a str, &'a str>);

impl NextLevels<'_> {
    /// The lowest trait the first of `chain` is a level of, given its [`LeaderTraits::chain`].
    pub fn lowest<'a>(&self, chain: &[&'a LeaderTraitDef]) -> &'a str {
        let goes_on = |pair: &&[&LeaderTraitDef]| {
            self.0.get(pair[1].key.as_str()) == Some(&pair[0].key.as_str())
        };
        let levels = chain.windows(2).take_while(goes_on).count();
        chain.get(levels).map_or("", |def| &def.key)
    }
}

/// A leader of a game without one DLC, of whom nothing else is known.
struct Without<'a> {
    dlc: &'a str,
    triggers: &'a ScriptedTriggers,
}

impl Subject for Without<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        match leaf {
            Condition::HostDlc(dlc) if dlc == self.dlc => Some(false),
            _ => None,
        }
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        Some(self.triggers)
    }
}

impl LeaderTraits {
    /// `key` and the traits it takes the place of, each the first its successor names, down to
    /// the lowest.
    pub fn chain(&self, key: &str) -> Vec<&LeaderTraitDef> {
        let mut chain: Vec<&LeaderTraitDef> = Vec::new();
        let mut next = self.get(key);
        while let Some(def) = next.filter(|def| chain.iter().all(|held| held.key != def.key)) {
            chain.push(def);
            next = def.replaces.first().and_then(|lower| self.get(lower));
        }
        chain
    }

    /// Every trait `key` takes the place of, through the ones those do in turn, nearest first: a
    /// third tier's second and first.
    pub fn lower<'a>(&'a self, key: &'a str) -> Vec<&'a str> {
        let mut found = vec![key];
        let mut at = 0;
        while let Some(&each) = found.get(at) {
            at += 1;
            for lower in self.get(each).into_iter().flat_map(|def| &def.replaces) {
                if !found.contains(&lower.as_str()) {
                    found.push(lower);
                }
            }
        }
        found.split_off(1)
    }

    /// Which trait is the next level of each that another replaces. Of several that replace one,
    /// it is the one with the most levels above it, and the first defined of those with as many.
    pub fn next_levels(&self) -> NextLevels<'_> {
        let mut above: HashMap<&str, usize> = HashMap::new();
        for def in self.iter() {
            for (levels, lower) in self.chain(&def.key).into_iter().enumerate() {
                let most = above.entry(&lower.key).or_default();
                *most = levels.max(*most);
            }
        }
        let mut next: HashMap<&str, &str> = HashMap::new();
        for def in self.iter() {
            let Some(lower) = def.replaces.first() else {
                continue;
            };
            let level = next.entry(lower).or_insert(&def.key);
            if above[def.key.as_str()] > above[*level] {
                *level = &def.key;
            }
        }
        NextLevels(next)
    }

    /// The tier `def`'s icon is marked with, else its place in its [`Self::chain`]; `None` for
    /// a trait that takes no other's place.
    pub fn tier(&self, def: &LeaderTraitDef) -> Option<u32> {
        def.tier_mark.or_else(|| {
            let place = self.chain(&def.key).len();
            u32::try_from(place).ok().filter(|place| *place > 1)
        })
    }
}
