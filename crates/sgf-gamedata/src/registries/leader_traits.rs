//! `common/traits`: the traits a leader can have, which are the ones with a `leader_class`,
//! and the layers each one's icon is stacked from.

use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::Diagnostic;
use crate::condition::{Condition, Subject};
use crate::install::inline_script::ScriptFiles;
use crate::install::layers::Layout;
use crate::install::script::{Def, ParsedDir, Variables, list_items};
use crate::registries::named_colors::NamedColors;
use crate::registries::registry::InOrder;
use crate::registries::scripted_triggers::ScriptedTriggers;
use crate::registries::trait_effects::TraitEffects;
use crate::weight::Weight;

pub(crate) const DIR: &str = "common/traits";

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

/// One texture of a stacked icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconLayer {
    /// A `GFX_` sprite, or a texture's path relative to a layer root.
    pub texture: String,
    /// What each channel is multiplied by, 255 leaving it as it is.
    pub tint: Option<[u8; 4]>,
}

pub(crate) fn load(
    layout: &Layout,
    globals: &Arc<Variables>,
    triggers: &ScriptedTriggers,
    colours: &NamedColors,
    diagnostics: &mut Vec<Diagnostic>,
) -> LeaderTraits {
    let mut dir = ParsedDir::load(layout, DIR, diagnostics);
    dir.expand(&ScriptFiles::new(layout));
    dir.into_defs_in_order(globals, diagnostics)
        .into_iter()
        .filter_map(|(key, def)| {
            let read = read(key.clone(), def, triggers, colours)?;
            Some((key, read))
        })
        .collect()
}

/// The trait `def` defines; `None` for one no leader class can have, such as a species trait.
fn read(
    key: String,
    def: Def,
    triggers: &ScriptedTriggers,
    colours: &NamedColors,
) -> Option<LeaderTraitDef> {
    let classes = match def
        .node
        .find("leader_class", &def.src)?
        .scalar_str(&def.src)
    {
        Some("all") => TraitClasses::All,
        Some(class) => TraitClasses::Only(vec![class.to_owned()]),
        None => TraitClasses::Only(list_items(&def.node, "leader_class", &def.src)),
    };
    let icon = layers(&def, triggers, colours);
    let pick = TraitPick::read(&def);
    Some(LeaderTraitDef {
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
    })
}

fn needed_dlcs(potential: &Condition, triggers: &ScriptedTriggers) -> Vec<String> {
    let mut dlcs = Vec::new();
    potential.dlcs(triggers, &mut dlcs);
    dlcs.retain(|dlc| potential.evaluate(&Without { dlc, triggers }) == Some(false));
    dlcs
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

/// The layers of `icon = { layer = { … } … }` that show on a leader [`AtRest`]. When none
/// surely does, the middle one of those that might: a subclass has one for each size, small to
/// large, and the medium one is as large as a trait's ground. `icon = texture` is one layer, and
/// so is an `icon` straight inside the block, as vanilla marks tiers 2 and 3.
fn layers(def: &Def, triggers: &ScriptedTriggers, colours: &NamedColors) -> Vec<IconLayer> {
    let texture = |text: &str| text.replace('\\', "/");
    let Some(icon) = def.node.find("icon", &def.src) else {
        return Vec::new();
    };
    if let Some(whole) = icon.scalar_str(&def.src) {
        return vec![IconLayer {
            texture: texture(whole),
            tint: None,
        }];
    }
    let mut unsettled = Vec::new();
    let mut shown = Vec::new();
    for layer in icon.children() {
        let scalar = |key: &str| layer.find(key, &def.src)?.scalar_str(&def.src);
        let name = match layer.key_str(&def.src) {
            Some("layer") => scalar("icon"),
            Some("icon") => layer.scalar_str(&def.src),
            _ => None,
        };
        let Some(name) = name else {
            continue;
        };
        let read = IconLayer {
            texture: texture(name),
            tint: scalar("color")
                .and_then(|colour| colours.get(colour))
                .map(|colour| colour.rgba),
        };
        let visible = layer.find("visible", &def.src).map_or(Some(true), |when| {
            Condition::of_def(when, def).evaluate(&AtRest(triggers))
        });
        match visible {
            Some(true) => shown.push(read),
            Some(false) => {}
            None => unsettled.push(read),
        }
    }
    if shown.is_empty() && !unsettled.is_empty() {
        shown.push(unsettled.swap_remove(unsettled.len() / 2));
    }
    shown
}

/// A leader waiting to be hired, who has every DLC and no post, so nothing of an icon is
/// greyed out.
struct AtRest<'a>(&'a ScriptedTriggers);

impl Subject for AtRest<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        match leaf {
            Condition::HostDlc(_) => Some(true),
            Condition::Call(name, want) => match name.as_str() {
                "is_pool_leader" => Some(*want),
                "is_ruler" | "is_councilor" => Some(!want),
                _ => None,
            },
            _ => None,
        }
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        Some(self.0)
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

    /// The tier `def`'s icon is marked with, else its place in its [`Self::chain`]; `None` for
    /// a trait that takes no other's place.
    pub fn tier(&self, def: &LeaderTraitDef) -> Option<u32> {
        def.tier_mark.or_else(|| {
            let place = self.chain(&def.key).len();
            u32::try_from(place).ok().filter(|place| *place > 1)
        })
    }
}
