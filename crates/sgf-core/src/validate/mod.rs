//! Validation rules over the galaxy projection. Cheap enough to run after every op.

pub(crate) mod bodies;
pub(crate) mod bypasses;
mod paint;
pub mod references;
mod scenario;
pub(crate) mod unfamiliar;

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::message::{Message, MessageList};
use crate::ops::rules::GALAXY_REACH;
use crate::projections::galaxy::{BypassLink, GalaxyGraph, Nebula};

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
    /// A cross-reference no longer holds in a way seen to crash the game or to break a
    /// wormhole: see [`references`].
    ReferenceBroken,
    /// A cross-reference no longer holds in a way not known to break the game. The game copes
    /// with most, and some cost an empire a colony, a starbase or a fleet: see [`references`].
    ReferenceMismatch,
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
            | Self::ReferenceMismatch => Severity::Warning,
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
            Self::ReferenceBroken => "reference_broken",
            Self::ReferenceMismatch => "reference_mismatch",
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

/// Check the graph by the rules every kind of document shares; issues come back sorted by
/// code then by the systems involved. A document's format adds its own (see
/// [`crate::session::Session::validate`]).
pub fn validate(g: &GalaxyGraph) -> Vec<Issue> {
    let mut issues = Vec::new();
    let reach = Reach::of(g);
    // The unordered pairs listed twice, each mapped to whether the lower id is an end that
    // lists it twice, so the message names an end that really does.
    let mut duplicate_pairs: BTreeMap<(u32, u32), bool> = BTreeMap::new();
    for system in g.systems.values() {
        let a = system.id;
        let mut seen: HashSet<u32> = HashSet::with_capacity(system.lanes.len());
        for lane in &system.lanes {
            let b = lane.to;
            if !seen.insert(b) {
                let pair = (a.min(b), a.max(b));
                *duplicate_pairs.entry(pair).or_insert(false) |= a == pair.0;
                continue;
            }
            if b == a {
                issues.push(Issue::new(
                    IssueCode::LaneSelf,
                    Message::new("validation.lane_self").arg("system", a.to_string()),
                    vec![a],
                ));
                continue;
            }
            if !g.systems.contains_key(&b) {
                issues.push(Issue::new(
                    IssueCode::LaneEndpointMissing,
                    Message::new("validation.lane_endpoint_missing")
                        .arg("system", a.to_string())
                        .arg("to", b.to_string()),
                    vec![a, b],
                ));
                continue;
            }
            if g.lane(b, a).is_none() {
                issues.push(Issue::new(
                    IssueCode::LaneAsymmetric,
                    Message::new("validation.lane_asymmetric")
                        .arg("system", a.to_string())
                        .arg("to", b.to_string()),
                    vec![a, b],
                ));
            }
        }
        if system.lanes.is_empty()
            && let Some(issue) = reach.isolated(a)
        {
            issues.push(issue);
        }
        if system.position_range {
            issues.push(Issue::new(
                IssueCode::PositionRange,
                Message::new("validation.position_range").arg("system", a.to_string()),
                vec![a],
            ));
        }
        let distance = system.x.hypot(system.y);
        let limit = g.galaxy_radius * GALAXY_REACH;
        if distance > limit {
            issues.push(Issue::new(
                IssueCode::OutOfBounds,
                Message::new("validation.out_of_bounds")
                    .arg("system", a.to_string())
                    .arg("distance", format!("{distance:.2}"))
                    .arg("limit", format!("{limit:.2}"))
                    .arg("radius", format!("{:.2}", g.galaxy_radius)),
                vec![a],
            ));
        }
    }

    for (&(lo, hi), &low_lists_it) in &duplicate_pairs {
        let (a, b) = if low_lists_it { (lo, hi) } else { (hi, lo) };
        issues.push(Issue::new(
            IssueCode::LaneDuplicate,
            Message::new("validation.lane_duplicate")
                .arg("system", a.to_string())
                .arg("to", b.to_string()),
            vec![a, b],
        ));
    }

    for system in g.systems.values() {
        let distance = |n: &Nebula| (system.x - n.x).hypot(system.y - n.y);
        match system.nebula.and_then(|i| g.nebulae.get(i)) {
            Some(nebula) => {
                let d = distance(nebula);
                if d > nebula.radius {
                    issues.push(Issue::new(
                        IssueCode::NebulaMembership,
                        Message::new("validation.nebula_outside")
                            .arg("system", system.id.to_string())
                            .arg("name", g.shown_name(&system.name))
                            .arg("nebula", nebula.display_name())
                            .arg("distance", format!("{d:.2}"))
                            .arg("radius", nebula.radius.to_string()),
                        vec![system.id],
                    ));
                }
            }
            None => {
                if let Some(nebula) = g.nebulae.iter().find(|n| distance(n) <= n.radius) {
                    issues.push(Issue::new(
                        IssueCode::NebulaMembership,
                        Message::new("validation.nebula_unlisted")
                            .arg("system", system.id.to_string())
                            .arg("name", g.shown_name(&system.name))
                            .arg("distance", format!("{:.2}", distance(nebula)))
                            .arg("nebula", nebula.display_name())
                            .arg("radius", nebula.radius.to_string()),
                        vec![system.id],
                    ));
                }
            }
        }
    }

    paint::fe_zones(g, &mut issues);

    let components = g.components();
    if components.len() > g.baseline_components {
        let systems = g.separated_systems(&components);
        issues.push(Issue::new(
            IssueCode::Disconnected,
            Message::new("validation.disconnected")
                .count(components.len())
                .arg("baseline", g.baseline_components.to_string())
                .arg("systems", ids(&systems)),
            systems,
        ));
    }

    sort(&mut issues);
    issues
}

/// Which systems a bypass reaches from, so a lane-less system is not called isolated when
/// something else connects it.
struct Reach {
    /// Systems named as an end of a wormhole pair.
    wormhole_ends: HashSet<u32>,
    /// Systems whose gateway is built and open.
    active_gateways: HashSet<u32>,
    lgates: HashSet<u32>,
}

impl Reach {
    fn of(g: &GalaxyGraph) -> Self {
        let mut reach = Self {
            wormhole_ends: HashSet::new(),
            active_gateways: HashSet::new(),
            lgates: HashSet::new(),
        };
        for link in &g.bypasses {
            match *link {
                BypassLink::Wormhole { a, b } => {
                    reach.wormhole_ends.insert(a);
                    reach.wormhole_ends.insert(b);
                }
                BypassLink::Gateway { system, active } => {
                    if active {
                        reach.active_gateways.insert(system);
                    }
                }
                BypassLink::LGate { system } => {
                    reach.lgates.insert(system);
                }
                BypassLink::Other { .. } => {}
            }
        }
        reach
    }

    /// The issue a lane-less system earns, or `None` when a bypass already connects it.
    fn isolated(&self, a: u32) -> Option<Issue> {
        if self.wormhole_ends.contains(&a) {
            return None;
        }
        // A gateway reaches the other open gateways, so one on its own reaches nothing.
        if self.active_gateways.contains(&a) && self.active_gateways.len() > 1 {
            return None;
        }
        // An L-Gate reaches the L-Cluster only once the L-Gates are open, which a save may
        // never have reached.
        if self.lgates.contains(&a) {
            return Some(Issue::at(
                Severity::Info,
                IssueCode::SystemIsolated,
                Message::new("validation.isolated_l_gate").arg("system", a.to_string()),
                vec![a],
            ));
        }
        Some(Issue::new(
            IssueCode::SystemIsolated,
            Message::new("validation.isolated").arg("system", a.to_string()),
            vec![a],
        ))
    }
}

/// What a scenario's own rules find in its galaxy: its seats, fallen empire zones and
/// links, the L-Cluster, marauders, rolled systems near a seat and systems with more than
/// one `effect` block. Unsorted.
pub(crate) fn scenario_rules(g: &GalaxyGraph) -> Vec<Issue> {
    let mut issues = Vec::new();
    paint::seats(g, &mut issues);
    paint::automatic_zones(g, &mut issues);
    paint::fe_links(g, &mut issues);
    scenario::l_cluster(g, &mut issues);
    scenario::marauders(g, &mut issues);
    scenario::rolled_near_seats(g, &mut issues);
    scenario::duplicate_effects(g, &mut issues);
    scenario::unread_positions(g, &mut issues);
    issues
}

/// The issues of `after` that `before` does not have: what an edit between them added.
pub fn added(before: &[Issue], after: Vec<Issue>) -> Vec<Issue> {
    let had: BTreeSet<_> = before.iter().map(identity).collect();
    after
        .into_iter()
        .filter(|issue| !had.contains(&identity(issue)))
        .collect()
}

/// What makes two reports the same issue across edits: the code and the systems it names, as
/// the app's `issueKey` has it. Several broken references can stand in one system, and an
/// issue may name no system, so those go by the entries their message names. How high the
/// system ids run is left out, because an edit moves it without breaking anything more.
fn identity(issue: &Issue) -> (IssueCode, &[u32], String) {
    let reference = matches!(
        issue.code,
        IssueCode::ReferenceBroken | IssueCode::ReferenceMismatch
    );
    if !reference && !issue.systems.is_empty() {
        return (issue.code, &issue.systems, String::new());
    }
    let named: Vec<_> = issue
        .message
        .args
        .iter()
        .filter(|(name, _)| !matches!(name.as_str(), "last" | "highest" | "counter"))
        .collect();
    (issue.code, &[], format!("{} {named:?}", issue.message.key))
}

/// By code, then by the systems involved: the order every issue list is reported in.
pub fn sort(issues: &mut [Issue]) {
    issues.sort_by(|x, y| x.code.cmp(&y.code).then_with(|| x.systems.cmp(&y.systems)));
}

fn ids(systems: &[u32]) -> MessageList {
    MessageList::comma(systems.iter().map(u32::to_string))
}
