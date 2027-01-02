//! What the bytes of a save cannot say of what the session added to it: what an add left on
//! things other than its own entries, so that a removal takes back that and no more, wherever
//! those things have been moved since.
//!
//! None of it has a slot of its own, so an op's record holds the marks before and after it, as
//! it does `meta`, and undo and redo put them back. An id an op gives back is taken again by a
//! later add, so whatever takes out a planet or a system takes its id out of the marks.

use crate::emit::system::ANY_FLAG;
use crate::ops::{FlagHolder, PrecursorPlanet};
use crate::overlay::Anchor;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Marks {
    /// One for each precursor on a planet an op added and none removed, in the order added.
    pub precursors: Vec<PrecursorMarks>,
    /// One for each added habitat that stands.
    pub habitats: Vec<HabitatMarks>,
    /// The flags of the added precursors that are named for their planet or its system.
    pub flags: Vec<NamedFlag>,
    /// Each added megastructure whose construction marked an added body that has gone since, by
    /// its slot, with the body.
    pub lost: Vec<(Anchor, u32)>,
}

impl Marks {
    pub const fn new() -> Self {
        Self {
            precursors: Vec::new(),
            habitats: Vec::new(),
            flags: Vec::new(),
            lost: Vec::new(),
        }
    }
}

/// Where the add of planet `habitat` wrote its flags, `None` once what it wrote them on is gone.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HabitatMarks {
    pub habitat: u32,
    /// The body with its `habitat<id>` flag.
    pub host: Option<u32>,
    /// The system with `has_habitat`.
    pub system: Option<u32>,
}

/// A flag whose name ends in the id of what it is named for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NamedFlag {
    pub holder: FlagHolder,
    pub name: String,
    pub named: Namesake,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Namesake {
    Body(u32),
    System(u32),
}

/// What the add of a precursor to an empire set on planet `body` that was not there before.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PrecursorMarks {
    pub country: u32,
    pub precursor: String,
    pub body: u32,
    /// The system with the start's system flags; `None` once it is gone.
    pub system: Option<u32>,
    /// What the start places, which needs the marks for as long as it stands.
    pub places: PrecursorPlanet,
    /// `surveyed_by`, naming the empire.
    pub surveyed: bool,
    /// The planet in the empire's `surveyed_deposit_holders`.
    pub survey_listed: bool,
    /// The countries whose `events.anomalies` held the planet already.
    pub found_before: Vec<u32>,
    /// The planet's `binary_flags` before the add set its `prevent_anomaly` bit; `None` when
    /// the add did not set it.
    pub prevent_anomaly: Option<BinaryFlagsBefore>,
}

/// A planet's `binary_flags` as it stood before an edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BinaryFlagsBefore {
    /// The planet wrote none.
    Absent,
    Held {
        value: u32,
    },
}

impl BinaryFlagsBefore {
    /// What a planet holding `flags`, `None` when it writes none, held.
    pub fn of(flags: Option<u32>) -> Self {
        flags.map_or(Self::Absent, |value| Self::Held { value })
    }

    /// The flags with `flag` set.
    pub fn with(self, flag: u32) -> u32 {
        match self {
            Self::Absent => flag | ANY_FLAG,
            Self::Held { value } => value | flag | ANY_FLAG,
        }
    }
}
