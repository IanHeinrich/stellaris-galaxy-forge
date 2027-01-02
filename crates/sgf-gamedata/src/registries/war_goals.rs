//! `common/war_goals`: what a side of a war can fight for, in definition order, with the kinds of
//! peace each rules out.

use sgf_core::ops::WarFlags;

use crate::install::script::{Def, find_deep};
use crate::registries::registry::{FromDef, InOrder};

pub type WarGoals = InOrder<WarGoalDef>;

/// The goals with no peace whose wars ending has not been seen to hold in the game.
const UNTRIED: [&str; 2] = ["wg_end_threat_synth_queen", "wg_psionic_war"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WarGoalDef {
    /// Whether systems change hands as they are taken.
    pub total_war: bool,
    /// Whether the war can end with each side keeping what it holds.
    pub status_quo: bool,
    /// Whether the side with this goal can give in.
    pub surrender: bool,
    /// Whether the side with this goal can make the other give in.
    pub demand_surrender: bool,
    /// Whether it has a script the game runs as the war ends.
    pub runs_at_end: bool,
    /// The galaxy's flags its script changes whoever wins: only a goal both sides have says so.
    pub flags: WarFlags,
    /// Whether an edit may end its war.
    pub can_end: bool,
}

impl FromDef for WarGoalDef {
    const DIR: &'static str = "common/war_goals";

    fn read(key: String, def: &Def) -> Self {
        let allows = |offer: &str| {
            !(def.node.find_all("forbidden_peace_offers", &def.src))
                .any(|offers| offers.find(offer, &def.src).is_some())
        };
        let runs = |script: &str| {
            (def.node.find_all(script, &def.src)).any(|script| !script.children().is_empty())
        };
        let shared = (def.node.find("set_defender_wargoal", &def.src))
            .and_then(|goal| goal.scalar_str(&def.src))
            .is_some_and(|goal| goal == key);
        let named = |effect: &str| {
            let mut found = Vec::new();
            if shared {
                find_deep(&def.node, effect, &def.src, &mut found);
            }
            (found.into_iter())
                .filter_map(|flag| Some(flag.scalar_str(&def.src)?.to_owned()))
                .collect()
        };
        Self {
            total_war: def.flag("total_war"),
            status_quo: allows("status_quo"),
            surrender: allows("surrender"),
            demand_surrender: allows("demand_surrender"),
            runs_at_end: runs("on_status_quo") || runs("on_accept"),
            flags: WarFlags {
                cleared: named("remove_global_flag"),
                set: named("set_global_flag"),
            },
            can_end: !UNTRIED.contains(&key.as_str()),
        }
    }
}

impl WarGoalDef {
    /// Whether the game lets the war end in no way but by one side being gone.
    pub fn without_peace(&self) -> bool {
        !self.status_quo && !self.surrender && !self.demand_surrender
    }
}
