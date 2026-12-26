//! What of a save each op relies on, and the refusal of an op while an entry of it can't be read.
//!
//! An op relies on a table when an entry of it that can't be read could change what the op writes
//! or leave something out. That is so of a table the writer looks through and of one it takes the
//! drawn galaxy's word for. A row it finds by an id, such as the system a planet stands in, or by
//! what the row's text names is the writer's own to refuse, and so are the entries the op names.

use crate::format::save::loaded::{self, loaded_rows};
use crate::keys;
use crate::message::Message;
use crate::ops::op::OpKind;
use crate::ops::{Op, OpError};
use crate::projections::galaxy::{ProjectionError, Skip};
use crate::session::Session;
use crate::validate::links::Table;
use crate::validate::unread;

/// The parts of a save an op relies on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Relies {
    /// The tables, one bit each.
    tables: u64,
    /// The `nebula` sections.
    pub nebulae: bool,
    /// Where every system stands and how long its lanes are.
    pub places: bool,
    /// The `player` section, which says whose empire the save's `meta` shows.
    pub player: bool,
}

impl Relies {
    pub(super) const NOTHING: Self = Self::on(&[]);
    pub(super) const ALL: Self = Self {
        tables: u64::MAX,
        nebulae: true,
        places: true,
        player: true,
    };

    pub(super) const fn on(tables: &[Table]) -> Self {
        let mut bits = 0;
        let mut at = 0;
        while at < tables.len() {
            bits |= 1 << tables[at] as u64;
            at += 1;
        }
        Self {
            tables: bits,
            nebulae: false,
            places: false,
            player: false,
        }
    }

    pub(super) const fn and(self, other: Self) -> Self {
        Self {
            tables: self.tables | other.tables,
            nebulae: self.nebulae || other.nebulae,
            places: self.places || other.places,
            player: self.player || other.player,
        }
    }

    pub(super) const fn with_nebulae(self) -> Self {
        Self {
            nebulae: true,
            ..self
        }
    }

    pub(super) const fn with_places(self) -> Self {
        Self {
            places: true,
            ..self
        }
    }

    pub(super) const fn with_player(self) -> Self {
        Self {
            player: true,
            ..self
        }
    }

    pub const fn includes(self, table: Table) -> bool {
        self.tables & (1 << table as u64) != 0
    }

    pub fn tables(self) -> impl Iterator<Item = Table> {
        Table::all().filter(move |&table| self.includes(table))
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
    for table in relies.tables() {
        if loaded_rows(&s.doc, table).is_err() {
            return Err(refused(Message::text(table.section())));
        }
        let named = op.names(table);
        let rows = s.doc.unread_rows(table);
        if let Some(&id) = rows.iter().find(|id| !named.contains(id)) {
            return Err(refused(unread::entry_of(table.section(), u64::from(id))));
        }
    }
    Ok(())
}

/// Refuse `op`, which its writer has planned, when an entry it names can't be read: the writer
/// went past it, as the removal of a lane goes past an end the save doesn't hold.
pub(super) fn check_named(s: &Session, op: &Op) -> Result<(), OpError> {
    let mut unread = None;
    op.each_named(&mut |table, id| {
        if unread.is_none() && !loaded::reads_row(&s.doc, table, id) {
            unread = Some(unread::entry_of(table.section(), u64::from(id)));
        }
    });
    match unread {
        Some(entry) => Err(refused(entry)),
        None => Ok(()),
    }
}

fn refused(entry: Message) -> OpError {
    OpError::refused(Message::new("errors.op.relies_on_unread").arg("entry", entry))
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

/// What an edit of a nebula, or a move that takes a system into or out of one, reads: who stands
/// in it, and the star and the clouds of a system that comes or goes.
const CLOUDS: Relies = Relies::on(&[Table::AmbientObject, Table::Planet, Table::System])
    .with_nebulae()
    .with_places();

/// Which empire holds each system, by the starbase in it.
const OWNERS: Relies = Relies::on(&[
    Table::Country,
    Table::Fleet,
    Table::Ship,
    Table::Starbase,
    Table::System,
]);

/// What a body leaves behind: the countries that found its anomaly, the fleets parked at it, the
/// megastructures tied to it and its dig site.
const BODY: Relies = Relies::on(&[
    Table::Country,
    Table::Fleet,
    Table::Megastructure,
    Table::Site,
    Table::System,
]);

/// What shares a slot with a megastructure's bypass, and the bodies that name a megastructure.
const MEGASTRUCTURE: Relies = Relies::on(&[Table::Bypass, Table::Megastructure, Table::Planet]);

/// The two ends of a wormhole and every slot of the tables that hold them.
const WORMHOLES: Relies = Relies::on(&[Table::Bypass, Table::Wormhole]);

/// The countries that have begun a precursor, and the systems and dig sites of its story.
const PRECURSOR: Relies = Relies::on(&[Table::Country, Table::Site, Table::System]);

impl OpKind {
    /// What of a save an op of this kind relies on, which is all of it until a row says less. A
    /// batch relies on what its members do, as [`Op::relies`] says.
    pub(super) const fn relies(self) -> Relies {
        match self {
            Self::AddLane
            | Self::AddLanes
            | Self::AddLanePairs
            | Self::RemoveLane
            | Self::RemoveLanes
            | Self::RemoveLanePairs
            | Self::NormaliseLaneLength
            | Self::MoveFleet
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
            | Self::RemoveDeposit
            | Self::RemoveOrbitalLine
            | Self::SetBodyRing
            | Self::SetBodyModel
            | Self::SetBodyLandscape
            | Self::SetBodyClass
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
            | Self::SetEmpireEthics
            | Self::AddCivic
            | Self::RemoveCivic
            | Self::SetLeaderLevel
            | Self::SetLeaderAge
            | Self::RenameLeader
            | Self::AddLeaderTrait
            | Self::RemoveLeaderTrait
            | Self::RecruitLeader
            | Self::AddLeader
            | Self::AddSpeciesTrait
            | Self::RemoveSpeciesTrait => Relies::NOTHING,
            Self::IsolateSystem | Self::IsolateSystems | Self::NormaliseLaneLengths => {
                Relies::on(&[Table::System])
            }
            Self::MoveSystem
            | Self::MoveSystems
            | Self::RotateSystems
            | Self::SwapSystems
            | Self::MoveNebula
            | Self::AddNebula
            | Self::RemoveNebula
            | Self::SetNebulaRadius
            | Self::SetNebulaTurbulent => CLOUDS,
            Self::AddSystemFromSpec => Relies::NOTHING.with_nebulae(),
            Self::RemoveSystem | Self::RemoveSystems | Self::ReplaceSystemFromSpec => {
                Relies::on(&[Table::AmbientObject])
                    .with_nebulae()
                    .and(BODY)
                    .and(WORMHOLES)
            }
            Self::DeleteSystem => BODY.and(WORMHOLES),
            Self::SetSystemOwner => {
                Relies::on(&[Table::Colony, Table::Design, Table::Queue]).and(OWNERS)
            }
            Self::SetLGateOutcome => Relies::on(&[Table::Bypass, Table::System]),
            Self::MoveWormhole | Self::AddWormholePair | Self::RemoveWormholePair => WORMHOLES,
            // Where a fleet or a leader aboard one goes, and the system each fleet leaves.
            Self::DeleteFleet | Self::RemoveColony | Self::RemoveLeader | Self::SetLeaderEmpire => {
                Relies::on(&[Table::System])
            }
            Self::AddAnomaly
            | Self::RemoveAnomaly
            | Self::SetSurveyed
            | Self::SetSurveyedBodies => Relies::on(&[Table::Country]),
            Self::AddOrbitalLine => Relies::on(&[Table::OrbitalLine]),
            Self::MoveBody | Self::SetBodyParent | Self::MoveBodyToSystem => {
                Relies::on(&[Table::Fleet, Table::Megastructure])
            }
            Self::DeleteBody | Self::DeleteRingWorld => BODY,
            Self::AddDigSite | Self::RemoveDigSite => Relies::on(&[Table::Site]),
            Self::AddHabitat | Self::AddRingWorld | Self::MoveMegastructure => {
                Relies::on(&[Table::Megastructure])
            }
            Self::AddMegastructure | Self::RemoveMegastructure => MEGASTRUCTURE,
            Self::DeleteMegastructure | Self::SetMegastructureType => MEGASTRUCTURE.and(OWNERS),
            // The player's empire is shown in `meta` too.
            Self::SetEmpireMapColors | Self::SetEmpireFlag | Self::RenameEmpire => {
                Relies::NOTHING.with_player()
            }
            Self::SetPreFtlAge => Relies::on(&[Table::Situation]),
            Self::DeletePreFtl => Relies::on(&[Table::CouncilPosition, Table::System]),
            Self::AddPrecursor | Self::RemovePrecursor => PRECURSOR,
            // Whether the save has the leader already, and in whose service.
            Self::AddGray => Relies::on(&[Table::Country]),
            Self::AddParagon => Relies::on(&[Table::Country, Table::Leader]),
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
