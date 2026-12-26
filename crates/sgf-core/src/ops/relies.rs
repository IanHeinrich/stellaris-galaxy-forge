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

use crate::format::save::loaded::{self, loaded_rows};
use crate::keys;
use crate::message::Message;
use crate::ops::op::OpKind;
use crate::ops::{Op, OpError};
use crate::projections::galaxy::{ProjectionError, Skip, SystemNode};
use crate::session::Session;
use crate::validate::links::{self, Table, Tables};
use crate::validate::unread;

/// The parts of a save an op relies on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Relies {
    /// The kinds of row it takes away.
    takes: Tables,
    /// The tables it relies on for more than the names of what it takes away.
    tables: Tables,
    /// The `nebula` sections.
    pub nebulae: bool,
    /// Where every system stands and how long its lanes are.
    pub places: bool,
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
        lanes: false,
        player: false,
    };
    pub(super) const ALL: Self = Self {
        takes: Tables::ALL,
        tables: Tables::ALL,
        nebulae: true,
        places: true,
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

/// Refuse `op` while an entry it relies on, and doesn't name, can't be read.
pub(crate) fn check_read(s: &Session, op: &Op) -> Result<(), OpError> {
    let relies = op.relies();
    let repair = repairs(s, op);
    for skip in s.graph.skipped().all() {
        if relies_on_part(relies, op, skip, repair) {
            return Err(refused(unread::entry(skip)));
        }
    }
    if relies.lanes
        && !repair
        && let Some(system) = unread_lanes(s, op)
    {
        return Err(unread_row(Table::System, system));
    }
    if let Some(section) = s.doc.loaded().unread_section(&s.doc, relies.takes) {
        return Err(refused(Message::text(section)));
    }
    check_tables(s, op, relies.tables())
}

/// Refuse `op` while a row of `tables` it doesn't name can't be read.
fn check_tables(s: &Session, op: &Op, tables: Tables) -> Result<(), OpError> {
    for table in tables.iter() {
        if loaded_rows(&s.doc, table).is_err() {
            return Err(refused(Message::text(table.section())));
        }
        let named = op.names(table);
        let rows = s.doc.unread_rows(table);
        if let Some(&id) = rows.iter().find(|id| !named.contains(id)) {
            return Err(unread_row(table, id));
        }
    }
    Ok(())
}

/// Refuse `ops`, which their writer has planned in one, when a row they name can't be read, or one
/// of a table in `searched` that none of them relies on. The writer went past it, as the removal
/// of a lane goes past an end the save doesn't hold.
pub(super) fn check_planned(s: &Session, ops: &[Op], searched: Tables) -> Result<(), OpError> {
    let relied = (ops.iter()).fold(Tables::default(), |all, op| all.and(op.relies().tables()));
    let beyond = searched.without(relied);
    for op in ops {
        debug_assert_eq!(beyond.iter().next(), None, "{} looks through it", op.name());
        check_tables(s, op, beyond)?;
        let mut unread = None;
        op.each_named(&mut |table, id| {
            if unread.is_none() && !loaded::reads_row(&s.doc, table, id) {
                unread = Some(unread_row(table, id));
            }
        });
        if let Some(refused) = unread {
            return Err(refused);
        }
    }
    Ok(())
}

/// The refusal of an edit that needs row `id` of `table`, which can't be read.
pub(crate) fn unread_row(table: Table, id: u32) -> OpError {
    refused(unread::entry_of(table.section(), u64::from(id)))
}

fn refused(entry: Message) -> OpError {
    OpError::refused(Message::new("errors.op.relies_on_unread").arg("entry", entry))
}

/// The first system `op` names, or one on a lane with it, with a lane that doesn't say where it
/// goes: it may be the other end of one the op changes.
fn unread_lanes(s: &Session, op: &Op) -> Option<u32> {
    let named = op.names(Table::System);
    let systems = &s.graph.systems;
    let unread = |system: &&SystemNode| system.unread.lanes > 0;
    let leads = |from: &SystemNode| from.lanes.iter().any(|lane| named.contains(&lane.to));
    let theirs = named.iter().filter_map(|id| systems.get(id));
    let led_to = theirs.clone().flat_map(|system| &system.lanes);
    let neighbours = led_to.filter_map(|lane| systems.get(&lane.to));
    let leading = systems.values().filter(unread).filter(|from| leads(from));
    (theirs.chain(neighbours).filter(unread).chain(leading))
        .map(|system| system.id)
        .min()
}

/// Whether `op`, which relies on `relies`, is held back by `skip`: a part of an entry, a section or
/// a nebula. The rows of the tables have [`crate::document::Document::unread_rows`].
fn relies_on_part(relies: Relies, op: &Op, skip: &Skip, repair: bool) -> bool {
    let part = matches!(skip.error, ProjectionError::EntityField { .. });
    if part && repair {
        return false;
    }
    match skip.error.place() {
        (keys::PLAYER, _) => relies.player,
        (keys::NEBULA, id) => {
            let named = op.named_nebula().map(|index| index as u64);
            relies.nebulae && (id.is_none() || id != named)
        }
        (keys::GALACTIC_OBJECT, Some(id)) if part => {
            let named = op.names(Table::System);
            relies.places && !named.iter().any(|&named| u64::from(named) == id)
        }
        _ => false,
    }
}

/// Whether `op` gives a place to a system or a nebula whose own can't be read. Other places that
/// can't be read don't hold it back, or two of them would hold each other.
fn repairs(s: &Session, op: &Op) -> bool {
    let system = match op {
        Op::MoveSystem { system, .. } => Some(*system),
        Op::MoveSystems { moves } => match &moves[..] {
            [only] => Some(only.system),
            _ => None,
        },
        _ => None,
    };
    let system = system.and_then(|id| s.graph.systems.get(&id));
    let nebula = match op {
        Op::MoveNebula { index, .. } | Op::SetNebulaRadius { index, .. } => {
            s.graph.nebulae.get(*index)
        }
        _ => None,
    };
    system.is_some_and(|system| !system.knows_place())
        || nebula.is_some_and(|nebula| !nebula.knows_extent())
}

/// Who stands in each nebula, for an edit of one or a move that takes a system into or out of one.
/// The star and the clouds of a system that comes or goes are read by its writer, which refuses
/// them itself.
const MEMBERS: Relies = Relies::on(&[Table::System]).with_nebulae().with_places();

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
            | Self::SetLeaderLevel
            | Self::SetLeaderAge
            | Self::RenameLeader
            | Self::AddLeaderTrait
            | Self::RemoveLeaderTrait
            | Self::RecruitLeader
            | Self::AddLeader
            | Self::AddSpeciesTrait
            | Self::RemoveSpeciesTrait => Relies::NOTHING,
            Self::RemoveLane
            | Self::RemoveLanes
            | Self::RemoveLanePairs
            | Self::NormaliseLaneLength => Relies::NOTHING.with_lanes(),
            Self::IsolateSystem | Self::IsolateSystems | Self::NormaliseLaneLengths => {
                Relies::on(&[Table::System]).with_lanes()
            }
            Self::MoveSystem | Self::MoveSystems | Self::RotateSystems | Self::SwapSystems => {
                MEMBERS.with_lanes()
            }
            Self::MoveNebula
            | Self::AddNebula
            | Self::RemoveNebula
            | Self::SetNebulaRadius
            | Self::SetNebulaTurbulent => MEMBERS,
            Self::AddSystemFromSpec => Relies::NOTHING.with_nebulae(),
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
