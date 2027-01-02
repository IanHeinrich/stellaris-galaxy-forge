//! What of a save each op relies on, and the refusal of an op while an entry of it can't be read.
//!
//! An op relies on a table when an entry of it that can't be read could change what the op writes
//! or leave something out. An op that takes a row out, moves it away or gives it to another owner
//! has to take its name off every row that holds it, and a row that can't be read may be one. So
//! an op states the kinds of row it takes away, and the tables that name them follow from
//! [`links`]. A table is listed beside them when the writer looks through it for something other
//! than the name of a row that goes, or takes the drawn galaxy's word for it.
//!
//! A row the writer finds by an id, such as the system a planet stands in, is its own to refuse,
//! and so are the entries the op names.

mod check;

use crate::ops::Op;
use crate::ops::op::OpKind;
use crate::validate::links::{self, Table, Tables};

pub(super) use check::{by_name, check_planned};
pub(crate) use check::{check_read, unread_nebula, unread_row};

/// The parts of a save an op relies on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Relies {
    /// The kinds of row it takes away.
    takes: Tables,
    /// The tables it relies on for more than the names of what it takes away.
    tables: Tables,
    /// The `nebula` sections, which name the systems it takes away.
    pub nebulae: bool,
    /// Where every system stands.
    pub places: bool,
    /// The systems with a lane to one it names, whose entries it writes too.
    pub neighbours: bool,
    /// Where those stand, for how long the lanes are.
    pub distances: bool,
    /// Every lane of the systems it names and of their neighbours.
    pub lanes: bool,
    /// The `player` section, which says whose empire the save's `meta` shows.
    pub player: bool,
}

impl Relies {
    pub(super) const NOTHING: Self = Self {
        takes: Tables::of(&[]),
        tables: Tables::of(&[]),
        nebulae: false,
        places: false,
        neighbours: false,
        distances: false,
        lanes: false,
        player: false,
    };
    pub(super) const ALL: Self = Self {
        takes: Tables::ALL,
        tables: Tables::ALL,
        nebulae: true,
        places: true,
        neighbours: true,
        distances: true,
        lanes: true,
        player: true,
    };

    const fn on(tables: &[Table]) -> Self {
        Self {
            tables: Tables::of(tables),
            ..Self::NOTHING
        }
    }

    const fn taking(kinds: &[Table]) -> Self {
        Self {
            takes: Tables::of(kinds),
            ..Self::NOTHING
        }
    }

    const fn and(self, other: Self) -> Self {
        Self {
            takes: self.takes.and(other.takes),
            tables: self.tables.and(other.tables),
            nebulae: self.nebulae || other.nebulae,
            places: self.places || other.places,
            neighbours: self.neighbours || other.neighbours,
            distances: self.distances || other.distances,
            lanes: self.lanes || other.lanes,
            player: self.player || other.player,
        }
    }

    const fn with_nebulae(self) -> Self {
        Self {
            nebulae: true,
            ..self
        }
    }

    const fn with_places(self) -> Self {
        Self {
            places: true,
            ..self
        }
    }

    const fn with_lanes(self) -> Self {
        Self {
            lanes: true,
            ..self
        }
    }

    const fn with_neighbours(self) -> Self {
        Self {
            neighbours: true,
            ..self
        }
    }

    const fn with_distances(self) -> Self {
        Self {
            distances: true,
            ..self
        }
    }

    const fn with_player(self) -> Self {
        Self {
            player: true,
            ..self
        }
    }

    /// Whether the op takes rows of `kind` away.
    pub const fn takes(self, kind: Table) -> bool {
        self.takes.has(kind)
    }

    /// Every table it relies on: those listed, and those that name what it takes away.
    pub fn tables(self) -> Tables {
        self.tables.and(links::tables_naming(self.takes))
    }

    pub fn includes(self, table: Table) -> bool {
        self.tables().has(table)
    }
}

/// Where its members go, for a nebula that is removed. The star and the clouds of a system that
/// comes or goes are read by its writer, which refuses them itself.
const MEMBERS: Relies = Relies::on(&[Table::System]).with_places();

/// The lanes of the systems it names, each written at both ends. Which nebula a system stands in is
/// not among what an edit relies on: the game writes saves that list one outside the nebula or
/// leave one out, and the editor lists it as an issue.
const LANES: Relies = Relies::NOTHING.with_lanes().with_neighbours();

/// Which empire holds each system, by the starbase in it.
const OWNERS: Relies = Relies::on(&[
    Table::Country,
    Table::Fleet,
    Table::Ship,
    Table::Starbase,
    Table::System,
]);

/// The two ends of a wormhole and every slot of the tables that hold them.
const WORMHOLES: Relies = Relies::on(&[Table::Bypass, Table::Wormhole]);

/// The countries that have begun a precursor, and the systems and dig sites of its story.
const PRECURSOR: Relies = Relies::on(&[Table::Country, Table::Site, Table::System]);

/// What goes with a colony, a sector it was the last of among it.
const COLONY: Relies = Relies::taking(&[
    Table::Army,
    Table::Building,
    Table::Colony,
    Table::District,
    Table::Leader,
    Table::PopGroup,
    Table::PopJob,
    Table::Queue,
    Table::QueueItem,
    Table::Sector,
    Table::Zone,
    Table::ZoneSlot,
]);

/// What goes with a fleet: its ships, the starbase one of them is and a colony aboard.
const FLEET: Relies = Relies::taking(&[
    Table::Fleet,
    Table::FleetTemplate,
    Table::Ship,
    Table::Starbase,
])
.and(COLONY);

/// What goes with a body: its stations, the colony on it and the structures tied to it.
const BODY: Relies = Relies::taking(&[
    Table::Bypass,
    Table::Deposit,
    Table::Megastructure,
    Table::Planet,
    Table::Site,
])
.and(FLEET);

/// What goes with a country.
const COUNTRY: Relies = Relies::taking(&[
    Table::CouncilPosition,
    Table::Country,
    Table::Situation,
    Table::SpyNetwork,
])
.and(FLEET);

/// What goes with a system.
const SYSTEM: Relies = Relies::taking(&[
    Table::AmbientObject,
    Table::OrbitalLine,
    Table::PsionicAura,
    Table::Rift,
    Table::System,
    Table::Wormhole,
])
.and(BODY)
.and(COUNTRY)
.with_nebulae()
.with_lanes();

impl OpKind {
    /// What of a save an op of this kind relies on, which is all of it until a row says less. A
    /// batch relies on what its members do, as [`Op::relies`] says.
    pub(super) const fn relies(self) -> Relies {
        match self {
            Self::AddLane
            | Self::AddLanes
            | Self::AddLanePairs
            | Self::SetSystemHeights
            | Self::RenameSystem
            | Self::RenameNebula
            | Self::SetGalaxySetting
            | Self::AddEventTarget
            | Self::AddFlag
            | Self::RemoveFlag
            | Self::SetStarClass
            | Self::SetBodySize
            | Self::AddBodyModifier
            | Self::RemoveBodyModifier
            | Self::AddDeposit
            | Self::SetBodyRing
            | Self::SetBodyModel
            | Self::SetBodyLandscape
            | Self::RenameBody
            | Self::AddBody
            | Self::AddBelt
            | Self::RemoveBelt
            | Self::SetBeltRadius
            | Self::SetBeltKind
            | Self::SetInnerRadius
            | Self::AddVisitedSystem
            | Self::AddVisitedSystems
            | Self::SetStoredResource
            | Self::SetTechnologies
            | Self::SetCurrentResearch
            | Self::SetStoredResearch
            | Self::SetTechnologyOnOffer
            | Self::AddRelic
            | Self::RemoveRelic
            | Self::MoveRelic
            | Self::SetLeaderLevel
            | Self::SetLeaderAge
            | Self::SetLeaderTier
            | Self::SetLeaderImmortal
            | Self::RenameLeader
            | Self::AddLeaderTrait
            | Self::RemoveLeaderTrait
            | Self::RecruitLeader
            | Self::AddLeader
            | Self::AddSpeciesTrait
            | Self::RemoveSpeciesTrait
            | Self::MoveNebula
            | Self::AddNebula
            | Self::SetNebulaRadius
            | Self::SetNebulaTurbulent
            | Self::AddSystemFromSpec => Relies::NOTHING,
            Self::RemoveTruce => Relies::on(&[Table::Truce]),
            Self::DeleteWar => {
                Relies::taking(&[Table::War]).and(Relies::on(&[Table::Truce, Table::War]))
            }
            // Its events count the fallen empires, and who is at war.
            Self::AddWarInHeaven => Relies::on(&[Table::Country]),
            Self::AddToFederation | Self::RemoveFromFederation | Self::SetFederationPresident => {
                Relies::on(&[Table::Federation])
            }
            Self::RemoveFromWar => Relies::on(&[Table::Truce, Table::War]),
            Self::SetOverlord => Relies::on(&[Table::Agreement]),
            Self::RemoveLane
            | Self::RemoveLanes
            | Self::RemoveLanePairs
            | Self::NormaliseLaneLength => Relies::NOTHING.with_lanes(),
            Self::IsolateSystem
            | Self::IsolateSystems
            | Self::NormaliseLaneLengths
            | Self::SwapSystems => LANES,
            Self::MoveSystem | Self::MoveSystems | Self::RotateSystems => LANES.with_distances(),
            Self::RemoveNebula => MEMBERS,
            // The systems after one that goes take its id, on their clouds too.
            Self::RemoveSystem | Self::RemoveSystems | Self::ReplaceSystemFromSpec => {
                SYSTEM.and(Relies::on(&[Table::AmbientObject]))
            }
            Self::DeleteSystem => SYSTEM,
            Self::SetSystemOwner => Relies::taking(&[
                Table::Army,
                Table::Fleet,
                Table::Leader,
                Table::Queue,
                Table::Ship,
                Table::Starbase,
            ])
            .and(Relies::on(&[Table::Design])),
            Self::SetLGateOutcome => Relies::on(&[Table::Bypass, Table::System]),
            Self::MoveWormhole | Self::AddWormholePair => WORMHOLES,
            Self::RemoveWormholePair => Relies::taking(&[Table::Bypass, Table::Wormhole]),
            Self::MoveFleet => Relies::taking(&[Table::Fleet, Table::Ship]),
            Self::DeleteFleet => FLEET,
            // Its orbital ring goes too.
            Self::RemoveColony => {
                Relies::taking(&[Table::Fleet, Table::Ship, Table::Starbase]).and(COLONY)
            }
            // Where a leader aboard a fleet goes, and the system the fleet leaves.
            Self::RemoveLeader | Self::SetLeaderEmpire => {
                Relies::taking(&[Table::Leader]).and(Relies::on(&[Table::System]))
            }
            // The player's list, when they have surveyed the body.
            Self::AddAnomaly => Relies::on(&[Table::Country]).with_player(),
            Self::RemoveAnomaly | Self::SetSurveyed | Self::SetSurveyedBodies => {
                Relies::on(&[Table::Country])
            }
            Self::AddOrbitalLine => Relies::on(&[Table::OrbitalLine]),
            Self::RemoveOrbitalLine => Relies::taking(&[Table::OrbitalLine]),
            Self::RemoveDeposit => Relies::taking(&[Table::Deposit]),
            // The fleets parked at a body and the structures standing at its point.
            Self::MoveBody | Self::SetBodyParent => {
                Relies::on(&[Table::Fleet, Table::Megastructure])
            }
            Self::MoveBodyToSystem => Relies::taking(&[Table::Planet]),
            Self::DeleteBody | Self::DeleteRingWorld => BODY,
            Self::AddDigSite => Relies::on(&[Table::Site]),
            Self::RemoveDigSite => Relies::taking(&[Table::Site]),
            Self::AddHabitat | Self::AddRingWorld | Self::MoveMegastructure => {
                Relies::on(&[Table::Megastructure])
            }
            // The slots its row and bypass take, and the bodies that name one already.
            Self::AddMegastructure => {
                Relies::on(&[Table::Bypass, Table::Megastructure, Table::Planet])
            }
            Self::RemoveMegastructure => Relies::taking(&[Table::Bypass, Table::Megastructure]),
            Self::DeleteMegastructure | Self::SetMegastructureType => {
                Relies::taking(&[Table::Bypass, Table::Megastructure]).and(OWNERS)
            }
            Self::SetBodyClass => Relies::taking(&[
                Table::Building,
                Table::District,
                Table::QueueItem,
                Table::Zone,
                Table::ZoneSlot,
            ])
            // The structures holding the body to its class.
            .and(Relies::on(&[Table::Megastructure])),
            Self::SetEmpireEthics | Self::AddCivic | Self::RemoveCivic => {
                Relies::taking(&[Table::CouncilPosition])
            }
            // The player's empire is shown in `meta` too.
            Self::SetEmpireMapColors | Self::SetEmpireFlag | Self::RenameEmpire => {
                Relies::NOTHING.with_player()
            }
            // The planet the capital stands on gets what the age brings.
            Self::SetPreFtlAge => Relies::on(&[Table::Planet, Table::Situation]),
            Self::DeletePreFtl => COUNTRY,
            Self::AddPrecursor | Self::RemovePrecursor => PRECURSOR,
            // Whether the save has the leader already, in whose service, and the planet the capital
            // stands on for what they bring.
            Self::AddGray => Relies::on(&[Table::Country]),
            Self::AddParagon => Relies::on(&[Table::Country, Table::Leader, Table::Planet]),
            _ => Relies::ALL,
        }
    }
}

impl Op {
    /// What of a save the op relies on; a batch on what any of its members does.
    pub fn relies(&self) -> Relies {
        match self {
            Self::Batch { ops, .. } => {
                (ops.iter().map(Self::relies)).fold(Relies::NOTHING, |all, member| all.and(member))
            }
            _ => OpKind::from(self).relies(),
        }
    }
}
