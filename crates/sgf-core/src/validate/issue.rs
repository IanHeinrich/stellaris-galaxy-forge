//! What a finding of the validator is: its code, how much it matters and what it names.

use std::fmt;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[cfg(doc)]
use super::references;
use crate::message::Message;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
    /// Worth a look, not a fault: the file works as it stands.
    Info,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum IssueCode {
    LaneAsymmetric,
    LaneEndpointMissing,
    LaneSelf,
    LaneDuplicate,
    SystemIsolated,
    OutOfBounds,
    Disconnected,
    /// A nebula lists a system outside its radius, or covers one that no nebula lists.
    NebulaMembership,
    /// The scenario transforms its coordinates, so the map is not what the file says.
    CoordinateTransform,
    /// A scenario system writes an axis as a range the generator picks in; the map plots
    /// the midpoint and a move fixes the axis to a point.
    PositionRange,
    /// A scenario system or nebula writes an axis the editor gets no number from, such as a
    /// variable the file does not define, so the map plots that axis at 0.
    PositionUnread,
    /// A scenario system holds two or more `effect` blocks, and the game runs only the
    /// last.
    DuplicateSystemEffect,
    /// Bypasses the save had (wormhole pairs, gateways, L-Gates) that a scenario cannot
    /// state, so the export left them out.
    ExportDropped,
    /// An empire seat whose initializer is not one the generator seats any empire on,
    /// so it may only fit the empire that started there.
    HomeInitializer,
    /// A system stands in the ring of a Paint a Galaxy fallen empire zone, where the
    /// mod builds the fallen empire's systems at game start.
    FeZoneBlocked,
    /// Two fallen empire zones share space, so the mod cannot fill both.
    FeZoneOverlap,
    /// A fallen empire zone's centre lies beyond the canvas the mod paints on.
    FeZoneOffMap,
    /// A Paint a Galaxy scenario carries no automatic fallen empire zones, so the game
    /// has only the placed rings to choose from.
    FeZoneNoAutomatic,
    /// A zone anchor takes custom connections but no system links to it, or it anchors
    /// no zone, so the mod lays no hyperlane to the fallen empire.
    FeLinkIsolated,
    /// A system links to a fallen empire connection id no zone anchor takes.
    FeLinkDangling,
    /// Two or more zone anchors take custom connections under one id.
    FeLinkShared,
    /// A system links to a fallen empire zone from farther than the mod's own rule
    /// reaches; the mod lays the hyperlane anyway.
    FeLinkFar,
    /// A Paint a Galaxy header allows more empires than the seats can take, or caps
    /// them at other than the seats less one.
    HeaderEmpireCount,
    /// Two or more seats reserve the same letter, or Sol, which one empire holds.
    SeatLetterDuplicate,
    /// Two or more seats carry the player's marker, which the first empire placed draws
    /// once.
    PlayerSeatDuplicate,
    /// A system stands where the game builds the L-Cluster at galaxy generation.
    LClusterSystem,
    /// Two or more systems carry the same marauder clan's home initializer, and the
    /// clan spawns from only one of them.
    MarauderHomeDuplicate,
    /// A marauder raid base with no hyperlane to its clan's home, so nothing spawns
    /// there.
    MarauderBaseOrphan,
    /// A marauder clan's home with fewer than two raid bases of its clan hyperlaned to
    /// it: a warning with none, a note with one, which an older save can hold and run.
    MarauderBasesMissing,
    /// A marauder clan's home stands within [`marauder::SEAT_CLEARANCE`] of a seat, so
    /// the raids hit that empire first.
    MarauderNearSeat,
    /// Systems with no initializer within [`crate::prepare::CLEAR_JUMPS`] hyperlane jumps
    /// of a seat. The game rolls them after the map is built, so nothing keeps its specials
    /// away from a capital.
    RolledNearSeat,
    /// Two bodies about one parent stand at the same radius and angle, so the game draws
    /// one over the other. Read from the system details, which a plain open does not build.
    BodiesOverlap,
    /// Two live `bypasses` rows share a slot, which an editor before 0.27.4 wrote when it
    /// added a wormhole pair or a megastructure's bypass, and the game crashes loading it.
    BypassSlotShared,
    /// A megastructure stands in another system than the planet it is built at, which the
    /// game leaves as it is.
    MegastructureAwayFromPlanet,
    /// A cross-reference no longer holds in a way seen to crash the game or to break a
    /// wormhole: see [`references`].
    ReferenceBroken,
    /// A cross-reference no longer holds in a way not known to break the game. The game copes
    /// with most, and some cost an empire a colony, a starbase or a fleet: see [`references`].
    ReferenceMismatch,
    /// An entry of a save, or a part of one, can't be read, so the editor goes without it. The
    /// file keeps it as it is.
    EntrySkipped,
}

impl IssueCode {
    pub const fn severity(self) -> Severity {
        match self {
            Self::LaneAsymmetric
            | Self::LaneEndpointMissing
            | Self::LaneSelf
            | Self::BypassSlotShared
            | Self::ReferenceBroken => Severity::Error,
            Self::SystemIsolated
            | Self::OutOfBounds
            | Self::Disconnected
            | Self::NebulaMembership
            | Self::CoordinateTransform
            | Self::PositionRange
            | Self::PositionUnread
            | Self::DuplicateSystemEffect
            | Self::ExportDropped
            | Self::HomeInitializer
            | Self::FeZoneBlocked
            | Self::FeZoneOverlap
            | Self::FeZoneOffMap
            | Self::FeZoneNoAutomatic
            | Self::FeLinkIsolated
            | Self::FeLinkDangling
            | Self::FeLinkShared
            | Self::HeaderEmpireCount
            | Self::SeatLetterDuplicate
            | Self::PlayerSeatDuplicate
            | Self::LClusterSystem
            | Self::MarauderHomeDuplicate
            | Self::MarauderBaseOrphan
            | Self::MarauderBasesMissing
            | Self::BodiesOverlap
            | Self::MegastructureAwayFromPlanet
            | Self::ReferenceMismatch
            | Self::EntrySkipped => Severity::Warning,
            // The game itself writes duplicate lane entries (708<->154, 401<->521 in the
            // sample), so a duplicate is worth a note, not a fault.
            Self::LaneDuplicate
            | Self::MarauderNearSeat
            | Self::RolledNearSeat
            | Self::FeLinkFar => Severity::Info,
        }
    }

    /// Whether an issue of this code is a note on how the document came to be rather than
    /// a finding the validator makes again: it stays out of the baseline, counts as new
    /// and outlives every edit.
    pub const fn is_note(self) -> bool {
        matches!(self, Self::ExportDropped | Self::HomeInitializer)
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LaneAsymmetric => "lane_asymmetric",
            Self::LaneEndpointMissing => "lane_endpoint_missing",
            Self::LaneSelf => "lane_self",
            Self::LaneDuplicate => "lane_duplicate",
            Self::SystemIsolated => "system_isolated",
            Self::OutOfBounds => "out_of_bounds",
            Self::Disconnected => "disconnected",
            Self::NebulaMembership => "nebula_membership",
            Self::CoordinateTransform => "coordinate_transform",
            Self::PositionRange => "position_range",
            Self::PositionUnread => "position_unread",
            Self::DuplicateSystemEffect => "duplicate_system_effect",
            Self::ExportDropped => "export_dropped",
            Self::HomeInitializer => "home_initializer",
            Self::FeZoneBlocked => "fe_zone_blocked",
            Self::FeZoneOverlap => "fe_zone_overlap",
            Self::FeZoneOffMap => "fe_zone_off_map",
            Self::FeZoneNoAutomatic => "fe_zone_no_automatic",
            Self::FeLinkIsolated => "fe_link_isolated",
            Self::FeLinkDangling => "fe_link_dangling",
            Self::FeLinkShared => "fe_link_shared",
            Self::FeLinkFar => "fe_link_far",
            Self::HeaderEmpireCount => "header_empire_count",
            Self::SeatLetterDuplicate => "seat_letter_duplicate",
            Self::PlayerSeatDuplicate => "player_seat_duplicate",
            Self::LClusterSystem => "l_cluster_system",
            Self::MarauderHomeDuplicate => "marauder_home_duplicate",
            Self::MarauderBaseOrphan => "marauder_base_orphan",
            Self::MarauderBasesMissing => "marauder_bases_missing",
            Self::MarauderNearSeat => "marauder_near_seat",
            Self::RolledNearSeat => "rolled_near_seat",
            Self::BodiesOverlap => "bodies_overlap",
            Self::BypassSlotShared => "bypass_slot_shared",
            Self::MegastructureAwayFromPlanet => "megastructure_away_from_planet",
            Self::ReferenceBroken => "reference_broken",
            Self::ReferenceMismatch => "reference_mismatch",
            Self::EntrySkipped => "entry_skipped",
        }
    }
}

impl fmt::Display for IssueCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Issue {
    pub severity: Severity,
    pub code: IssueCode,
    pub message: Message,
    /// The systems involved, in the order the message names them.
    pub systems: Vec<u32>,
    /// [`IssueCode::is_note`] of the code.
    #[serde(default)]
    pub note: bool,
}

impl Issue {
    pub(crate) fn new(code: IssueCode, message: Message, systems: Vec<u32>) -> Self {
        Self::at(code.severity(), code, message, systems)
    }

    pub(crate) fn at(
        severity: Severity,
        code: IssueCode,
        message: Message,
        systems: Vec<u32>,
    ) -> Self {
        Self {
            severity,
            code,
            message,
            systems,
            note: code.is_note(),
        }
    }
}
