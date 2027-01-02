//! What the Add a system window places at a spot: the op that adds it, and the systems that op
//! adds, read from a copy of the document before anything is written.

use serde::{Deserialize, Serialize};
use sgf_core::format::save::details::DetailsProjection;
use sgf_core::ops::{Op, OpError};
use sgf_core::projections::galaxy::SystemNode;
use sgf_core::session::{Session, Trial};
use sgf_core::views::details::SystemDetails;
use ts_rs::TS;

use super::example::any_layout;
use super::save::{ForSaveError, SystemPick, joined_op, special_op};
use super::{GenerateError, cluster_op, layouts::runs_scripts};
use crate::GameData;
use crate::scripts::ScenarioSystem;
use crate::views::SystemRoll;

/// A choice of the Add a system window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Placing {
    System {
        pick: SystemPick,
    },
    /// A cluster of the Special menu, by its key.
    Cluster {
        cluster: String,
    },
}

/// A system as it would stand once added, for a picture of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlacedSystem {
    pub node: SystemNode,
    pub details: SystemDetails,
    /// Where a system the game rolls puts its bodies in this example; `None` in a save.
    pub roll: Option<SystemRoll>,
}

impl Placing {
    /// The op that adds it to `session`'s document at `at` from `seed`, with the anomalies, dig
    /// sites and megastructures of a special layout only with `extras`, and joined by a lane to
    /// each held system of `joins`, given with the index of the new system the lane leads from.
    /// Refused as [`special_op`], [`joined_op`] and [`cluster_op`] refuse.
    pub fn op(
        &self,
        gd: &GameData,
        session: &Session,
        seed: u64,
        at: (f64, f64),
        extras: bool,
        joins: &[(usize, u32)],
    ) -> Result<Op, ForSaveError> {
        let held: Vec<u32> = joins.iter().map(|&(_, system)| system).collect();
        match self {
            Self::Cluster { cluster } => cluster_op(gd, session, seed, at, cluster, extras, joins),
            Self::System {
                pick: SystemPick::Layout { layout },
            } => special_op(gd, session, seed, at, layout, extras, &held),
            Self::System { pick } => {
                let pick = pick.clone().for_add()?;
                joined_op(gd, session, seed, at, &pick, extras, &held)
            }
        }
    }

    /// The systems [`Self::op`] adds from the same arguments, a cluster's home first, as the
    /// document shows each once they are added. In a scenario, whose systems the game rolls, each
    /// is one roll its initializer can give, and a random pick is of a layout the game can draw.
    /// Nothing is written.
    pub fn shown(
        &self,
        gd: &GameData,
        session: &Session,
        seed: u64,
        at: (f64, f64),
        extras: bool,
    ) -> Result<Vec<PlacedSystem>, ForSaveError> {
        if runs_scripts(session) {
            let op = self.scripted_op(gd, session, seed, at, extras)?;
            return Ok(scripted(gd, &session.trial(op)?, seed));
        }
        let op = self.op(gd, session, seed, at, extras, &[])?;
        Ok(shown(gd, session, op)?)
    }

    /// [`Self::op`] for a document whose systems run their own script, where a random pick
    /// names the layout `seed` draws.
    fn scripted_op(
        &self,
        gd: &GameData,
        session: &Session,
        seed: u64,
        at: (f64, f64),
        extras: bool,
    ) -> Result<Op, ForSaveError> {
        match self {
            Self::System {
                pick: SystemPick::Random,
            } => {
                let layout = any_layout(gd, seed).ok_or(GenerateError::NoInitializer)?;
                special_op(gd, session, seed, at, &layout.name, extras, &[])
            }
            _ => self.op(gd, session, seed, at, extras, &[]),
        }
    }
}

impl PlacedSystem {
    /// System `id` of the save `session` holds, as `details` reads it.
    pub(super) fn of_save(
        gd: &GameData,
        session: &Session,
        details: &DetailsProjection,
        id: u32,
    ) -> Option<Self> {
        let node = session.system(id)?.clone();
        let details = gd.save_system_details(details, id, &node.star_class)?;
        Some(Self {
            node,
            details,
            roll: None,
        })
    }
}

/// The systems `op` adds to a save, in the order it adds them, as the save shows each once they
/// are added. Nothing is written.
pub fn shown(gd: &GameData, session: &Session, op: Op) -> Result<Vec<PlacedSystem>, OpError> {
    let trial = session.trial(op)?;
    let details = trial.details()?;
    let systems = trial.systems().iter();
    Ok(systems
        .filter_map(|&id| PlacedSystem::of_save(gd, trial.session(), &details, id))
        .collect())
}

/// The systems `trial` adds to a scenario, as the roll `seed` of their initializers gives them.
fn scripted(gd: &GameData, trial: &Trial, seed: u64) -> Vec<PlacedSystem> {
    let session = trial.session();
    let owners = ScenarioSystem::of_session(session, |systems, _| gd.scenario_owners(systems));
    let systems = trial.systems().iter().filter_map(|&id| {
        let mut node = session.system(id)?.clone();
        let example = gd.example_system(id, &node.initializer, Some(&owners), seed)?;
        node.star_class = example.star_class;
        Some(PlacedSystem {
            node,
            details: example.details,
            roll: Some(example.roll),
        })
    });
    systems.collect()
}
