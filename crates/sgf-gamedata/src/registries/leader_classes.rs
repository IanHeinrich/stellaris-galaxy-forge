//! `common/leader_classes`: what a leader can be, with the frame of its icon and the
//! backgrounds its portrait stands before, which its asset selector picks.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use sgf_core::cst::Node;

use crate::Diagnostic;
use crate::install::layers::Layout;
use crate::install::script::{Def, ParsedDir, Variables, whole};
use crate::registries::registry::InOrder;

pub(crate) const DIR: &str = "common/leader_classes";

pub type LeaderClasses = InOrder<LeaderClassDef>;

#[derive(Debug, Clone, PartialEq)]
pub struct LeaderClassDef {
    pub key: String,
    /// `icon`: the frame of the class icon sheets, counted from 1.
    pub icon_frame: u32,
    pub backgrounds: Backgrounds,
    /// `can_have_traits`, which an envoy class writes `no` for.
    pub traited: bool,
    /// `replaces_old_class`: the classes of older versions that are this one now.
    pub replaces: Vec<String>,
    /// `can_research_tech`, whose assignment the game's texts call a science ship.
    pub researches: bool,
    /// `can_crew_cultural_envoy`.
    pub crews_envoys: bool,
    /// The definition file it was read from.
    pub source: PathBuf,
}

/// The sprites behind the portrait of a class's leaders.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Backgrounds {
    pub leader: Option<String>,
    /// Behind a leader who rules the empire.
    pub ruler: Option<String>,
    /// `(leader flag, sprite)`: behind a leader who holds the flag, before the others.
    pub flagged: Vec<(String, String)>,
}

impl LeaderClasses {
    /// The class called `key`, or the one that replaces it.
    pub(crate) fn current(&self, key: &str) -> Option<&LeaderClassDef> {
        let replaces = |class: &&LeaderClassDef| class.replaces.iter().any(|old| old == key);
        self.get(key).or_else(|| self.iter().find(replaces))
    }
}

pub(crate) fn load(
    layout: &Layout,
    globals: &Arc<Variables>,
    selectors: &BTreeMap<String, Def>,
    diagnostics: &mut Vec<Diagnostic>,
) -> LeaderClasses {
    ParsedDir::load(layout, DIR, diagnostics)
        .into_defs_in_order(globals, diagnostics)
        .into_iter()
        .map(|(key, def)| {
            let class = LeaderClassDef {
                key: key.clone(),
                icon_frame: def.number("icon").map_or(1, whole),
                backgrounds: backgrounds(&key, &def, selectors),
                traited: def.scalar("can_have_traits") != Some("no"),
                replaces: (def.node.find_all("replaces_old_class", &def.src))
                    .filter_map(|old| Some(old.scalar_str(&def.src)?.to_owned()))
                    .collect(),
                researches: def.flag("can_research_tech"),
                crews_envoys: def.flag("can_crew_cultural_envoy"),
                source: def.file,
            };
            (key, class)
        })
        .collect()
}

fn backgrounds(class: &str, def: &Def, selectors: &BTreeMap<String, Def>) -> Backgrounds {
    let Some(selector) = def
        .scalar("paragon_background_selector")
        .and_then(|name| selectors.get(name))
    else {
        return Backgrounds::default();
    };
    let default = selector.scalar("default");
    let block = |scope: &str| selector.node.find(scope, &selector.src);
    let pick = |scope: &str| {
        let picked = block(scope).and_then(|block| {
            block
                .children()
                .iter()
                .find(|asset| fits(asset, class, &selector.src))
        });
        picked
            .and_then(|asset| asset.key_str(&selector.src))
            .or(default)
            .map(sprite)
    };
    let flagged = block("leader").map_or(&[][..], Node::children).iter();
    Backgrounds {
        leader: pick("leader"),
        ruler: pick("ruler"),
        flagged: flagged
            .take_while(|asset| !fits(asset, class, &selector.src))
            .filter_map(|asset| {
                let flag = asset.find("has_leader_flag", &selector.src)?;
                Some((
                    flag.scalar_str(&selector.src)?.to_owned(),
                    sprite(asset.key_str(&selector.src)?),
                ))
            })
            .collect(),
    }
}

/// Whether every leader of `class` meets the conditions of `asset`.
fn fits(asset: &Node, class: &str, src: &[u8]) -> bool {
    !asset.children().is_empty()
        && asset.children().iter().all(|condition| {
            match (condition.key_str(src), condition.scalar_str(src)) {
                (Some("always"), Some(value)) => value == "yes",
                (Some("leader_class"), Some(value)) => value == class,
                _ => false,
            }
        })
}

fn sprite(asset: &str) -> String {
    format!("GFX_leader_{asset}")
}
