//! `common/war_goals`: what a side of a war can fight for, in definition order, with the kinds of
//! peace each rules out.

use crate::install::script::Def;
use crate::registries::registry::{FromDef, InOrder};

pub type WarGoals = InOrder<WarGoalDef>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
}

impl FromDef for WarGoalDef {
    const DIR: &'static str = "common/war_goals";

    fn read(_: String, def: &Def) -> Self {
        let allows = |offer: &str| {
            !(def.node.find_all("forbidden_peace_offers", &def.src))
                .any(|offers| offers.find(offer, &def.src).is_some())
        };
        let runs = |script: &str| {
            (def.node.find_all(script, &def.src)).any(|script| !script.children().is_empty())
        };
        Self {
            total_war: def.flag("total_war"),
            status_quo: allows("status_quo"),
            surrender: allows("surrender"),
            demand_surrender: allows("demand_surrender"),
            runs_at_end: runs("on_status_quo") || runs("on_accept"),
        }
    }
}

impl WarGoalDef {
    /// Whether the game lets the war end in no way but by one side being gone.
    pub fn without_peace(&self) -> bool {
        !self.status_quo && !self.surrender && !self.demand_surrender
    }
}
