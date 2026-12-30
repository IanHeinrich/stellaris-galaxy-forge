//! Validation rules over the galaxy projection. Cheap enough to run after every op.

pub(crate) mod bodies;
pub(crate) mod bypasses;
mod issue;
pub mod links;
pub(crate) mod megastructures;
mod paint;
pub mod references;
mod scenario;
pub(crate) mod unfamiliar;
pub(crate) mod unread;

use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::document::Document;
use crate::message::{Message, MessageList};
use crate::ops::rules::GALAXY_REACH;
use crate::projections::galaxy::{BypassLink, GalaxyGraph, Nebula, covers};
pub use issue::{Issue, IssueCode, Severity};

/// The issues of a save's own tables, beside those [`validate`] finds in the graph.
pub(crate) fn save_issues(doc: &Document, g: &GalaxyGraph) -> Vec<Issue> {
    let mut issues = bypasses::shared_bypass_slots(doc, g);
    issues.extend(megastructures::away_from_planet(doc, g));
    issues.extend(unread::unread_entries(doc, g));
    issues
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
                // One that is there and can't be read is an issue of its own.
                if !g.skipped().holds_system(b) {
                    issues.push(lane_endpoint_missing(a, b));
                }
                continue;
            }
            if g.lane(b, a).is_none() && g.systems[&b].unread.lanes == 0 {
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

    for system in g.systems.values().filter(|system| system.knows_place()) {
        let distance = |n: &Nebula| (system.x - n.x).hypot(system.y - n.y);
        match system.nebula.and_then(|i| g.nebulae.get(i)) {
            Some(nebula) => {
                let d = distance(nebula);
                if nebula.knows_extent() && d > nebula.radius {
                    issues.push(Issue::new(
                        IssueCode::NebulaMembership,
                        Message::new("validation.nebula_outside")
                            .arg("system", system.id.to_string())
                            .arg("name", g.shown_name(&system.name))
                            .arg("nebula", g.shown_name(&nebula.name))
                            .arg("distance", format!("{d:.2}"))
                            .arg("radius", nebula.radius.to_string()),
                        vec![system.id],
                    ));
                }
            }
            None => {
                if let Some(nebula) = g.nebulae.iter().find(|n| covers(n, system.x, system.y)) {
                    issues.push(Issue::new(
                        IssueCode::NebulaMembership,
                        Message::new("validation.nebula_unlisted")
                            .arg("system", system.id.to_string())
                            .arg("name", g.shown_name(&system.name))
                            .arg("distance", format!("{:.2}", distance(nebula)))
                            .arg("nebula", g.shown_name(&nebula.name))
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

fn lane_endpoint_missing(system: u32, to: u32) -> Issue {
    Issue::new(
        IssueCode::LaneEndpointMissing,
        Message::new("validation.lane_endpoint_missing")
            .arg("system", system.to_string())
            .arg("to", to.to_string()),
        vec![system, to],
    )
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
/// the app's `issueKey` has it. Several broken references can stand in one system, and an issue
/// may name no system, so those go by the entries their message names. How high the system ids run
/// is left out, because an edit moves it without breaking anything more. An entry that can't be
/// read goes by its place in the save, because an edit can rename it.
fn identity(issue: &Issue) -> (IssueCode, &[u32], String) {
    if issue.code == IssueCode::EntrySkipped {
        return (
            issue.code,
            &[],
            format!("{:?}", issue.message.args.get("at")),
        );
    }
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
