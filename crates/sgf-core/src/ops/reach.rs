//! What each op reaches beyond the bytes it writes: the document kinds that take it, the details it
//! stales, and what else a caller has to do for it.

use crate::ops::op::{Op, OpKind};
use crate::ops::payload::FlagHolder;
use crate::views::DocumentKind;

impl Op {
    /// What the op reaches beyond the bytes it writes: the document kinds that take it, the
    /// details it stales, whether it reclassifies, whether it needs a 4.x save and whether it
    /// takes a second step.
    pub fn reach(&self) -> OpReach {
        let row = OpKind::from(self).reach();
        let placed = row.details(DetailsReach::Bodies).whole_entries();
        match self {
            // A body's flags stand on its page, which the details hold.
            Self::AddFlag { holder, .. } | Self::RemoveFlag { holder, .. } => match holder {
                FlagHolder::Body { .. } => row.details(DetailsReach::InPlace),
                FlagHolder::Galaxy | FlagHolder::System { .. } | FlagHolder::Country { .. } => row,
            },
            // What a start places on a planet is whole entries and stands on that planet's page.
            Self::AddPrecursor { start, .. } | Self::RemovePrecursor { start, .. }
                if !start.planet.is_empty() =>
            {
                placed
            }
            Self::SetPreFtlAge { start, .. } if !start.deposits.is_empty() => placed,
            Self::Batch { ops, .. } => ops.iter().map(Self::reach).fold(row, OpReach::with),
            _ => row,
        }
    }
}

impl OpKind {
    /// The row of an op of this kind. [`Op::reach`] adds what only its payload says.
    const fn reach(self) -> OpReach {
        use DetailsReach::{Bodies, InPlace, Owners, Placements, Rebuild, SaveBodies};
        match self {
            Self::MoveSystem
            | Self::AddLane
            | Self::AddLanes
            | Self::RemoveLane
            | Self::RemoveLanes
            | Self::IsolateSystem
            | Self::MoveSystems
            | Self::SwapSystems
            | Self::AddLanePairs
            | Self::RemoveLanePairs
            | Self::IsolateSystems
            | Self::MoveNebula
            | Self::AddNebula
            | Self::RemoveNebula
            | Self::SetNebulaRadius
            | Self::RenameNebula
            | Self::RotateSystems => OpReach::of(BOTH),
            // A scenario's lanes carry no length: the game measures them from the two ends.
            // It holds no global flags, countries or planets either: the game rolls the
            // outcome and creates the empires when it starts, and its stars and bodies come
            // from the initializers. The game ignores the `z` of a scenario position.
            Self::NormaliseLaneLength
            | Self::NormaliseLaneLengths
            | Self::SetLGateOutcome
            | Self::SetGalaxySetting
            | Self::SetSystemHeights
            | Self::SetEmpireMapColors
            | Self::SetEmpireFlag
            | Self::SetPreFtlAge
            | Self::RenameEmpire
            | Self::SetStoredResource
            | Self::SetTechnologies
            | Self::SetCurrentResearch
            | Self::SetStoredResearch
            | Self::SetTechnologyOnOffer
            | Self::AddRelic
            | Self::RemoveRelic
            | Self::MoveRelic
            | Self::RemoveTruce
            | Self::SetOverlord
            | Self::DeleteWar
            | Self::RemoveFromWar
            | Self::AddToFederation
            | Self::RemoveFromFederation
            | Self::SetFederationPresident
            | Self::AddWarInHeaven
            | Self::SetEmpireEthics
            | Self::AddCivic
            | Self::RemoveCivic
            | Self::AddPrecursor
            | Self::RemovePrecursor
            | Self::SetLeaderLevel
            | Self::SetLeaderAge
            | Self::RenameLeader => OpReach::of(SAVE),
            Self::RemoveSystem | Self::RemoveSystems => {
                OpReach::of(BOTH).details(Bodies).reclassifies()
            }
            // It writes tombstones, not entries, and names the version it needs itself.
            Self::DeleteSystem => OpReach::of(SAVE).details(Bodies).reclassifies(),
            Self::SetSystemOwner => OpReach::of(SAVE).details(Owners).whole_entries(),
            Self::RenameSystem => OpReach::of(BOTH).details(SaveBodies).reclassifies(),
            Self::SetDate => OpReach::of(SAVE).details(Bodies),
            Self::AddSystemFromSpec => OpReach::of(SAVE)
                .details(Bodies)
                .reclassifies()
                .whole_entries()
                .follow_up(),
            Self::ReplaceSystemFromSpec => {
                OpReach::of(SAVE).details(Bodies).reclassifies().follow_up()
            }
            // The game dresses a scenario's nebula members itself when it starts.
            Self::SetNebulaTurbulent => OpReach::of(SAVE).whole_entries(),
            Self::MoveWormhole
            | Self::AddBodyModifier
            | Self::RemoveBodyModifier
            | Self::AddAnomaly
            | Self::RemoveAnomaly
            | Self::MoveBody
            | Self::SetBodyParent
            | Self::SetBodyRing
            | Self::SetBodyModel
            | Self::SetBodyClass
            | Self::AddBelt
            | Self::RemoveBelt
            | Self::SetBeltRadius
            | Self::SetBeltKind
            | Self::SetInnerRadius => OpReach::of(SAVE).details(InPlace).whole_entries(),
            Self::AddWormholePair
            | Self::RemoveWormholePair
            | Self::MoveFleet
            | Self::DeleteFleet
            | Self::MoveBodyToSystem
            | Self::DeleteMegastructure
            | Self::DeleteRingWorld
            | Self::AddRingWorld
            | Self::SetMegastructureType
            | Self::DeletePreFtl => OpReach::of(SAVE).details(Rebuild).whole_entries(),
            Self::AddEventTarget
            | Self::SetLeaderTier
            | Self::SetLeaderImmortal
            | Self::AddLeaderTrait
            | Self::RemoveLeaderTrait
            | Self::RecruitLeader
            | Self::AddLeader
            | Self::AddParagon
            | Self::AddGray
            | Self::RemoveLeader
            | Self::SetLeaderEmpire => OpReach::of(SAVE).whole_entries(),
            Self::AddFlag
            | Self::RemoveFlag
            | Self::SetBodyLandscape
            | Self::SetSurveyed
            | Self::SetSurveyedBodies
            | Self::AddVisitedSystem
            | Self::AddVisitedSystems
            | Self::AddSpeciesTrait
            | Self::RemoveSpeciesTrait => OpReach::of(SAVE),
            Self::SetStarClass | Self::SetBodySize | Self::RenameBody => {
                OpReach::of(SAVE).details(InPlace)
            }
            Self::AddDeposit
            | Self::RemoveDeposit
            | Self::RemoveColony
            | Self::DeleteBody
            | Self::AddBody
            | Self::AddDigSite
            | Self::RemoveDigSite
            | Self::AddHabitat => OpReach::of(SAVE).details(Bodies).whole_entries(),
            // A 3.x save writes its lines as a 4.x save does.
            Self::AddOrbitalLine | Self::RemoveOrbitalLine => OpReach::of(SAVE).details(InPlace),
            // A scenario's details list what its effect block places.
            Self::AddMegastructure | Self::RemoveMegastructure | Self::MoveMegastructure => {
                OpReach::of(BOTH).details(Placements).whole_entries()
            }
            // A scripted seat may bring an initializer with it.
            Self::AddSystem | Self::AddSystems | Self::SetInitializer | Self::SetSpawnScript => {
                OpReach::of(SCENARIO).details(Rebuild).reclassifies()
            }
            // A save's initializers, spawns, fallen empire zones and wormholes are the game's
            // to set, and it has neither a scenario header nor a generator to prevent a lane
            // from. It adds and names a system through the save ops, which write the bodies a
            // scenario statement leaves out.
            Self::SetHeaderField
            | Self::SetHeaderKeys
            | Self::SetHeaderList
            | Self::SetSpawnWeight
            | Self::SetFeZone
            | Self::SetFeLinks
            | Self::SetFeLinkFlags
            | Self::SetHomeSystem
            | Self::PreventLane
            | Self::AllowLane => OpReach::of(SCENARIO),
            Self::SetWormholePair | Self::SetWormholeEnds => OpReach::of(SCENARIO).reclassifies(),
            Self::AddAmbientObject
            | Self::MoveAmbientObject
            | Self::RemoveAmbientObject
            | Self::AddSystemModifier
            | Self::RemoveSystemModifier => OpReach::of(SCENARIO).details(Placements),
            // Its members narrow it.
            Self::Batch => OpReach::of(Kinds::ALL),
        }
    }
}

const SAVE: Kinds = Kinds::of(DocumentKind::Save);
const SCENARIO: Kinds = Kinds::of(DocumentKind::Scenario);
const BOTH: Kinds = SAVE.or(SCENARIO);

/// A set of document kinds, one bit each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kinds(u8);

impl Kinds {
    /// Every kind: what a batch takes before its members narrow it.
    pub const ALL: Self = Self(u8::MAX);

    pub const fn of(kind: DocumentKind) -> Self {
        Self(1 << kind as u8)
    }

    pub const fn or(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn contains(self, kind: DocumentKind) -> bool {
        self.0 & Self::of(kind).0 != 0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The kinds that take the op named `name`, none when there is no such op.
    pub fn of_op(name: &str) -> Self {
        name.parse().map_or(Self(0), |op: OpKind| op.reach().kinds)
    }
}

impl std::ops::BitAnd for Kinds {
    type Output = Self;

    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}

/// One op's row: see [`Op::reach`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpReach {
    /// The document kinds that take the op.
    pub kinds: Kinds,
    pub details: DetailsReach,
    /// Whether the op can move how the systems it touched are classified: the initializer a
    /// classification is read from, the name it is labelled by, or the star flags the
    /// scripts place a wormhole by.
    pub reclassifies: bool,
    /// Whether the op writes whole entries, which only a 4.x save lays out as it does.
    pub whole_entries: bool,
    /// Whether the op has a second step, planned once its first is committed.
    pub follow_up: bool,
}

impl OpReach {
    const fn of(kinds: Kinds) -> Self {
        Self {
            kinds,
            details: DetailsReach::Untouched,
            reclassifies: false,
            whole_entries: false,
            follow_up: false,
        }
    }

    const fn details(self, details: DetailsReach) -> Self {
        Self { details, ..self }
    }

    const fn reclassifies(self) -> Self {
        Self {
            reclassifies: true,
            ..self
        }
    }

    const fn whole_entries(self) -> Self {
        Self {
            whole_entries: true,
            ..self
        }
    }

    const fn follow_up(self) -> Self {
        Self {
            follow_up: true,
            ..self
        }
    }

    /// A batch's row with `member` added to it.
    fn with(self, member: Self) -> Self {
        Self {
            kinds: self.kinds & member.kinds,
            details: self.details.with(member.details),
            reclassifies: self.reclassifies || member.reclassifies,
            whole_entries: self.whole_entries || member.whole_entries,
            follow_up: self.follow_up || member.follow_up,
        }
    }
}

/// Which systems' details an op leaves stale, and how they come up to date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailsReach {
    Untouched,
    /// The systems it rewrote, read again in place: the planets it rewrote and the belts,
    /// inner radius and wormhole points of the systems it rewrote.
    InPlace,
    /// In a save, only the systems whose bodies it wrote, since a save system's lanes
    /// rewrite its neighbours; in a scenario, whose systems have no bodies, every system it
    /// rewrote. The projection is built again.
    Bodies,
    /// [`Self::Bodies`] in a save and nothing in a scenario, where the op writes only a
    /// statement's own text.
    SaveBodies,
    /// Every system it rewrote, read again in place with any other the edit moved a fleet, a
    /// starbase or a capital of from one empire to another.
    Owners,
    /// Every system it rewrote, with the projection built again.
    Rebuild,
    /// [`Self::Rebuild`] in a save. In a scenario, every system it rewrote, whose bodies stand
    /// as they were: the op writes only what the system's `effect` block places, so what the
    /// app holds of the bodies the initializer rolls stays.
    Placements,
}

impl DetailsReach {
    pub fn stales(self) -> bool {
        self != Self::Untouched
    }

    fn with(self, other: Self) -> Self {
        match (self, other) {
            (Self::Untouched, reach) | (reach, Self::Untouched) => reach,
            (a, b) if a == b => a,
            (Self::Bodies, Self::SaveBodies) | (Self::SaveBodies, Self::Bodies) => Self::Bodies,
            _ => Self::Rebuild,
        }
    }
}
