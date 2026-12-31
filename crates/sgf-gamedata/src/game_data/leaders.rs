use std::sync::{Arc, OnceLock};

use crate::empires::leader_roll::Recruits;
use crate::empires::paragons::Paragon;
use crate::registries::species_classes::LeaderAges;
use crate::{CouncilPositions, LeaderClasses, LeaderPicks, LeaderTiers, LeaderTraits};

/// What an empire's leaders are made of, and the council they sit on.
#[derive(Debug, Clone)]
pub struct Leaders {
    /// `common/leader_classes`, in definition order.
    pub leader_classes: Arc<LeaderClasses>,
    /// `common/leader_tiers`, in definition order.
    pub leader_tiers: Arc<LeaderTiers>,
    /// The traits of `common/traits` a leader can have, in definition order.
    pub leader_traits: Arc<LeaderTraits>,
    /// `NGameplay`'s rules for the traits a leader is offered with a level.
    pub leader_picks: LeaderPicks,
    /// `NGameplay`'s ages of a new leader whose species sets none.
    pub leader_ages: LeaderAges,
    /// `common/governments/councilors`: the seats of a council, in definition order.
    pub council_positions: Arc<CouncilPositions>,
    /// What only the roll of a new leader reads, read the first time one is rolled.
    pub(crate) recruits: Arc<OnceLock<Recruits>>,
    /// The named leaders the scripts offer, followed the first time they are asked for.
    pub(crate) paragons: Arc<OnceLock<Vec<Paragon>>>,
}
