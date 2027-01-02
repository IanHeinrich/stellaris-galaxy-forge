//! The kinds of empire the game's scripts tell apart, and which one an empire of a save is.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::empires::requirements::{Empire, Holding};

const HIVE_MIND: &str = "auth_hive_mind";
const MACHINE_INTELLIGENCE: &str = "auth_machine_intelligence";
const GESTALT: &str = "ethic_gestalt_consciousness";
const WILDERNESS: &str = "origin_wilderness";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum EmpireKind {
    Regular,
    Nomadic,
    /// A machine empire that is no gestalt.
    IndividualMachine,
    HiveMind,
    /// A hive mind of the Wilderness origin.
    Wilderness,
    MachineIntelligence,
    NomadicIndividualMachine,
    NomadicHiveMind,
    NomadicMachineIntelligence,
}

impl EmpireKind {
    pub(super) const ALL: [Self; 9] = [
        Self::Regular,
        Self::Nomadic,
        Self::IndividualMachine,
        Self::HiveMind,
        Self::Wilderness,
        Self::MachineIntelligence,
        Self::NomadicIndividualMachine,
        Self::NomadicHiveMind,
        Self::NomadicMachineIntelligence,
    ];

    /// The kind of `empire`; `None` where the save or the install does not say, and for one that
    /// is of no kind here, such as a fallen empire or a gestalt with an authority of a mod's.
    pub(super) fn of(empire: &Empire<'_>) -> Option<Self> {
        if !empire.holds(Holding::CountryType, "default")? {
            return None;
        }
        let nomadic = empire.nomadic();
        let gestalt = empire.holds(Holding::Ethics, GESTALT)?;
        let hive = empire.holds(Holding::Authority, HIVE_MIND)?;
        let machine = empire.holds(Holding::Authority, MACHINE_INTELLIGENCE)?;
        let wilderness = empire.holds(Holding::Origin, WILDERNESS)?;
        Some(match (gestalt, hive, machine, wilderness, nomadic) {
            (true, true, false, false, false) => Self::HiveMind,
            (true, true, false, false, true) => Self::NomadicHiveMind,
            (true, true, false, true, false) => Self::Wilderness,
            (true, false, true, false, false) => Self::MachineIntelligence,
            (true, false, true, false, true) => Self::NomadicMachineIntelligence,
            (false, false, false, false, _) => {
                match (empire.holds(Holding::SpeciesArchetype, "MACHINE")?, nomadic) {
                    (false, false) => Self::Regular,
                    (false, true) => Self::Nomadic,
                    (true, false) => Self::IndividualMachine,
                    (true, true) => Self::NomadicIndividualMachine,
                }
            }
            _ => return None,
        })
    }

    pub(super) fn gestalt(self) -> bool {
        self.hive() || self.machine_intelligence()
    }

    pub(super) fn individual_machine(self) -> bool {
        matches!(
            self,
            Self::IndividualMachine | Self::NomadicIndividualMachine
        )
    }

    pub(super) fn machine_intelligence(self) -> bool {
        matches!(
            self,
            Self::MachineIntelligence | Self::NomadicMachineIntelligence
        )
    }

    fn hive(self) -> bool {
        matches!(
            self,
            Self::HiveMind | Self::Wilderness | Self::NomadicHiveMind
        )
    }

    fn nomadic(self) -> bool {
        matches!(
            self,
            Self::Nomadic
                | Self::NomadicIndividualMachine
                | Self::NomadicHiveMind
                | Self::NomadicMachineIntelligence
        )
    }

    /// Whether the condition `key = value` holds for every empire of the kind or for none;
    /// `None` for one that does not go by the kind.
    pub(super) fn holds(self, key: &str, value: &str) -> Option<bool> {
        match (key, value) {
            ("has_authority", HIVE_MIND) => Some(self.hive()),
            ("has_authority", MACHINE_INTELLIGENCE) => Some(self.machine_intelligence()),
            ("has_ethic", GESTALT) => Some(self.gestalt()),
            ("has_origin", WILDERNESS) => Some(self == Self::Wilderness),
            ("has_authority" | "has_ethic", _) if self.gestalt() => Some(false),
            ("has_origin", _) if self == Self::Wilderness => Some(false),
            _ => None,
        }
    }

    /// The same for the trigger `name`.
    pub(super) fn meets(self, name: &str) -> Option<bool> {
        match name {
            "is_gestalt" => Some(self.gestalt()),
            "is_nomadic" => Some(self.nomadic()),
            "is_individual_machine" => Some(self.individual_machine()),
            _ => None,
        }
    }
}
