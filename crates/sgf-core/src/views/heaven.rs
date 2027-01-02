//! The War in Heaven, the war of two awakened fallen empires: whether a save can have one, and
//! between whom.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The fallen empires of a save and how far its War in Heaven is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WarInHeaven {
    pub stage: HeavenStage,
    /// Whether the save is played with the DLC the war comes with.
    pub dlc: bool,
    /// By id.
    pub fallen: Vec<FallenPower>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum HeavenStage {
    /// Nothing has begun it.
    None,
    /// A rival is picked and its event waits, or the rival has woken and the war is still to come.
    Coming,
    /// It has begun, and may be over.
    Begun,
}

/// A fallen empire as one side of a War in Heaven.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FallenPower {
    pub country: u32,
    pub kind: FallenKind,
    pub awake: bool,
    /// Why it can't be in the war; `None` for one that can.
    pub unfit: Option<FallenUnfit>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum FallenKind {
    Ordinary,
    /// It can only wake first: as the rival it would be left without the government it wakes to.
    Machine,
    Hive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum FallenUnfit {
    /// The strongest hive takes the others in as it wakes, and this is another.
    AbsorbedHive,
    AtWar,
    /// Its fleets are no stronger than the game asks for.
    TooWeak,
}

impl WarInHeaven {
    /// The one that is awake, which is then the one to wake first.
    pub fn awake(&self) -> Option<&FallenPower> {
        self.fallen.iter().find(|power| power.awake)
    }

    /// Those that can wake first.
    pub fn firsts(&self) -> impl Iterator<Item = &FallenPower> {
        let awake = self.awake().map(|power| power.country);
        (self.fallen.iter()).filter(move |power| {
            power.unfit.is_none() && awake.is_none_or(|awake| awake == power.country)
        })
    }

    /// Those that can be the rival of `first`.
    pub fn rivals(&self, first: u32) -> impl Iterator<Item = &FallenPower> {
        (self.fallen.iter()).filter(move |power| {
            power.unfit.is_none()
                && !power.awake
                && power.kind != FallenKind::Machine
                && power.country != first
        })
    }
}
