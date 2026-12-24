//! What a plain export could and could not carry over: the seats it wrote, the homes
//! worth a look, the bypasses a scenario cannot state, and where the initializers come
//! from. The file carries it as comment lines, the caller as issues.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::as_u32;
use crate::export::policy::{
    Category, builds_gateway, builds_lgate, classify, is_generic_home, is_random_empire_start,
};
use crate::export::{Draft, ScenarioProfile, SourceResolver};
use crate::format::scenario::fe_zone::FeKind;
use crate::message::{Message, MessageList};
use crate::projections::galaxy::{BypassLink, GalaxyGraph, PaintSpawnKind};
use crate::validate::{Issue, IssueCode, Severity};

const DEFAULT_COUNTRY: &str = "default";

/// What a plain export wrote and what it left behind, for the file's comment lines,
/// the CLI's summary and the app's warnings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ExportReport {
    /// Systems written with a spawn weight: every [`Category::Home`].
    pub seats: u32,
    /// Homes whose initializer is not one the generator seats any empire on.
    pub home_initializers: Vec<HomeInitializer>,
    pub dropped: DroppedBypasses,
    /// [`DroppedBypasses::summary`] of `dropped`: `3 wormhole pairs, 1 L-Gate`, or `None`
    /// when nothing was dropped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub dropped_summary: Option<Message>,
    /// Ascending by category; a category with no systems is left out.
    pub by_category: Vec<CategoryCount>,
    /// Sorted by source.
    pub sources: Vec<SourceCount>,
    /// Fallen empire zones the Paint a Galaxy profile placed by the mod's own rule;
    /// 0 for the plain profile, which writes none.
    pub fallen_empire_zones: u32,
    /// The save's fallen empires, each left out for the mod to rebuild in a typed zone
    /// at its old capital; empty for the plain profile.
    pub fallen_empires: Vec<FallenEmpireReport>,
    /// The player's capital, written as the player's seat with the marker its kind
    /// takes. `None` for the plain profile or a save with no player.
    pub player_seat: Option<u32>,
    /// The seat's kind: Sol for the United Nations of Earth, the only empire that
    /// weighs it above zero, so the start is certain; 1st Player for any other empire,
    /// weighted for the host, so the start is all but certain.
    pub player_seat_kind: Option<PaintSpawnKind>,
    /// Systems left out because the game adds its own, ascending by category.
    pub omitted: Vec<OmittedCount>,
    /// Whether the header's counts come from the save's own setup screen.
    pub setup_from_save: bool,
    /// The `system` statements the file holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub systems: Option<u32>,
    /// The `add_hyperlane` statements the file holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub hyperlanes: Option<u32>,
    /// The `nebula` statements the file holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub nebulae: Option<u32>,
}

/// An empire seat on a home rather than a generic start: one written for one empire,
/// which may only fit it, or on a plain map one of the game's random empire starts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HomeInitializer {
    pub system: u32,
    pub initializer: String,
    /// Whether the export wrote the start its profile gives a seat in its place.
    pub replaced: bool,
}

/// A fallen empire the Paint a Galaxy profile left out and gave a typed zone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FallenEmpireReport {
    pub name: String,
    pub kind: FeKind,
    /// The capital and the cluster around it.
    pub systems_left_out: u32,
    /// The system anchoring the zone: one added for it, or an existing one when the old
    /// spot was not clear. `None` when no clear spot was found within reach.
    pub anchor: Option<u32>,
    /// Whether the zone's centre is the old capital's exact position.
    pub exact: bool,
    /// How many kept systems that had a lane into the cluster were linked to the zone
    /// by a custom connection; 0 when none had, or the zone found no anchor.
    pub links: u32,
}

/// How many systems of one [`Category`] the export left out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OmittedCount {
    pub category: Category,
    pub systems: u32,
}

/// Bypasses the save had that the scenario does not state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DroppedBypasses {
    pub wormhole_pairs: u32,
    pub gateways: u32,
    pub lgates: u32,
}

/// How many systems the export classed as one [`Category`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CategoryCount {
    pub category: Category,
    pub systems: u32,
}

/// How many systems need one DLC or mod for their initializer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SourceCount {
    pub source: String,
    pub systems: u32,
}

impl ExportReport {
    /// One warning per dropped kind, and per home initializer a note or a warning
    /// according to whether the export under `profile` replaced it.
    pub fn issues(&self, profile: ScenarioProfile) -> Vec<Issue> {
        let mut issues: Vec<Issue> = self
            .dropped
            .parts()
            .into_iter()
            .map(|(count, noun)| {
                Issue::new(
                    IssueCode::ExportDropped,
                    Message::new("validation.export_dropped")
                        .count(count)
                        .arg("what", noun.count(count)),
                    Vec::new(),
                )
            })
            .collect();
        issues.extend(self.home_initializers.iter().map(|home| {
            if home.replaced {
                Issue::at(
                    Severity::Info,
                    IssueCode::HomeInitializer,
                    Message::new(match profile {
                        ScenarioProfile::Plain => "validation.home_replaced_plain",
                        ScenarioProfile::PaintAGalaxy => "validation.home_replaced_generic",
                    })
                    .arg("system", home.system.to_string())
                    .arg("initializer", &home.initializer),
                    vec![home.system],
                )
            } else {
                Issue::new(
                    IssueCode::HomeInitializer,
                    Message::new("validation.home_initializer")
                        .arg("system", home.system.to_string())
                        .arg("initializer", &home.initializer),
                    vec![home.system],
                )
            }
        }));
        issues
    }

    /// Count the statements of `draft`, which the file is rendered from, and the gateways and
    /// L-Gates of `graph` its initializers don't build, and word the bypasses it could not
    /// state.
    pub(super) fn finish(&mut self, graph: &GalaxyGraph, draft: &Draft) {
        self.count_gates(graph, draft);
        self.dropped_summary = self.dropped.summary();
        self.systems = Some(as_u32(draft.systems.len()));
        self.hyperlanes = Some(as_u32(draft.lanes.len()));
        self.nebulae = Some(as_u32(draft.nebulae.len()));
    }

    /// A gateway or L-Gate is dropped when the initializer `draft` writes for its system does
    /// not build it. A system of the L-Cluster, which the game adds by itself, is judged by the
    /// save's own.
    fn count_gates(&mut self, graph: &GalaxyGraph, draft: &Draft) {
        let categories = categories(graph);
        let written: HashMap<u32, &str> = draft
            .systems
            .iter()
            .filter_map(|system| Some((system.id, system.initializer.as_deref()?)))
            .collect();
        let dropped = |system: &u32, builds: fn(&str) -> bool| {
            let initializer = match categories.get(system) {
                Some(Category::LCluster) => Some(graph.systems[system].initializer.as_str()),
                _ => written.get(system).copied(),
            };
            u32::from(!initializer.is_some_and(builds))
        };
        self.dropped.gateways = 0;
        self.dropped.lgates = 0;
        for link in &graph.bypasses {
            match link {
                BypassLink::Gateway { system, .. } => {
                    self.dropped.gateways += dropped(system, builds_gateway);
                }
                BypassLink::LGate { system } => {
                    self.dropped.lgates += dropped(system, builds_lgate);
                }
                BypassLink::Wormhole { .. } | BypassLink::Other { .. } => {}
            }
        }
    }

    /// `9 L-Cluster systems`, or `None` when nothing was left out.
    pub fn omitted_summary(&self) -> Option<String> {
        let parts: Vec<String> = self
            .omitted
            .iter()
            .map(|count| {
                let systems = match count.systems {
                    1 => "system",
                    _ => "systems",
                };
                format!("{} {} {systems}", count.systems, count.category.label())
            })
            .collect();
        (!parts.is_empty()).then(|| parts.join(", "))
    }

    /// `dlc021_distant_stars, my_mod`, or `None` when every initializer is vanilla.
    pub fn needs(&self) -> Option<String> {
        (!self.sources.is_empty()).then(|| {
            self.sources
                .iter()
                .map(|s| s.source.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        })
    }
}

impl DroppedBypasses {
    /// `3 wormhole pairs, 8 gateways, 1 L-Gate`, or `None` when nothing was dropped.
    pub fn summary(&self) -> Option<Message> {
        let parts = self.parts().into_iter();
        Message::listed(MessageList::comma(
            parts.map(|(count, noun)| noun.count(count)),
        ))
    }

    /// The non-zero kinds, each with the message that counts it.
    fn parts(&self) -> Vec<(usize, Message)> {
        [
            (self.wormhole_pairs, "counts.wormhole_pair"),
            (self.gateways, "counts.gateway"),
            (self.lgates, "counts.l_gate"),
        ]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, noun)| (count as usize, Message::new(noun)))
        .collect()
    }
}

/// The capitals of the playable countries that the galaxy holds.
pub(super) fn capitals(graph: &GalaxyGraph) -> BTreeSet<u32> {
    graph
        .countries
        .iter()
        .filter(|country| country.country_type == DEFAULT_COUNTRY)
        .filter_map(|country| country.capital_system)
        .filter(|id| graph.systems.contains_key(id))
        .collect()
}

/// Every system's category, keyed by id.
pub(super) fn categories(graph: &GalaxyGraph) -> BTreeMap<u32, Category> {
    let capitals = capitals(graph);
    graph
        .systems
        .values()
        .map(|system| {
            let category = classify(
                &system.initializer,
                &system.flag_names(),
                capitals.contains(&system.id),
            );
            (system.id, category)
        })
        .collect()
}

/// The report for `graph` as the plain draft for `profile` writes it: on a plain map, a
/// seat on a random empire start is replaced.
pub(super) fn build(
    graph: &GalaxyGraph,
    categories: &BTreeMap<u32, Category>,
    sources: SourceResolver<'_>,
    profile: ScenarioProfile,
) -> ExportReport {
    let mut home_initializers = Vec::new();
    let mut by_category: BTreeMap<Category, u32> = BTreeMap::new();
    let mut by_source: BTreeMap<String, u32> = BTreeMap::new();
    for (&id, &category) in categories {
        *by_category.entry(category).or_default() += 1;
        let initializer = &graph.systems[&id].initializer;
        if category == Category::Home && !is_generic_home(profile, initializer) {
            home_initializers.push(HomeInitializer {
                system: id,
                initializer: initializer.clone(),
                replaced: !profile.fixes_homeworlds() && is_random_empire_start(initializer),
            });
        }
        if let Some(source) = sources(initializer) {
            *by_source.entry(source).or_default() += 1;
        }
    }
    ExportReport {
        seats: by_category.get(&Category::Home).copied().unwrap_or(0),
        home_initializers,
        dropped: DroppedBypasses {
            wormhole_pairs: wormhole_pairs(graph),
            ..DroppedBypasses::default()
        },
        dropped_summary: None,
        by_category: by_category
            .into_iter()
            .map(|(category, systems)| CategoryCount { category, systems })
            .collect(),
        sources: by_source
            .into_iter()
            .map(|(source, systems)| SourceCount { source, systems })
            .collect(),
        fallen_empire_zones: 0,
        fallen_empires: Vec::new(),
        player_seat: None,
        player_seat_kind: None,
        omitted: Vec::new(),
        setup_from_save: false,
        systems: None,
        hyperlanes: None,
        nebulae: None,
    }
}

/// How many pairs of systems a wormhole joins.
fn wormhole_pairs(graph: &GalaxyGraph) -> u32 {
    let pairs: BTreeSet<(u32, u32)> = graph
        .bypasses
        .iter()
        .filter_map(|link| match *link {
            BypassLink::Wormhole { a, b } => Some((a.min(b), a.max(b))),
            _ => None,
        })
        .collect();
    as_u32(pairs.len())
}
