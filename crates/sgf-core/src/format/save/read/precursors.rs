//! Which empires hold a precursor, how far its chain has gone, and the planets of its region that
//! a start can be placed on.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::cst::Node;
use crate::entity::facts::planet::BodyRole;
use crate::format::save::event_chains::chain_of;
use crate::format::save::read::planet_entry::anomaly_on;
use crate::format::save::{dig_sites, planet_entity};
use crate::message::Message;
use crate::ops::{Edit, OpError, Plan, PrecursorPlanet, PrecursorStart};
use crate::projections::name::NameTemplate;
use crate::session::Session;
use crate::views::Capabilities;
use crate::{as_u32, keys};

/// Who has a precursor whose global flag, which keeps it to one empire of a galaxy, the
/// galaxy holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrecursorTaker {
    /// The empire holding its intro flag.
    Given(u32),
    /// The empire whose origin chose it before the survey, which the intro still goes to.
    Reserved(u32),
    /// No empire shows it.
    Unknown,
}

/// Whether the galaxy of `session` holds one of `start`'s global flags, which keep its
/// precursor to one empire of a galaxy, and then who has it: the empire holding one of its
/// intro flags, else the one whose origin chose it.
pub fn precursor_taken(session: &Session, start: &PrecursorStart) -> Option<PrecursorTaker> {
    let graph = &session.graph;
    let held = start
        .global_flags
        .iter()
        .any(|flag| graph.global_flags.iter().any(|held| &held.name == flag));
    if !held {
        return None;
    }
    if let Some(country) = holding(session, &start.country_flags) {
        return Some(PrecursorTaker::Given(country));
    }
    let reserved = holding(session, &start.chosen_flags);
    Some(reserved.map_or(PrecursorTaker::Unknown, PrecursorTaker::Reserved))
}

/// Whether save country `country` of `session` holds any mark of `start`: one of its country,
/// chosen or progress flags, or one of its chains or progress chains begun or completed.
pub fn holds_precursor(
    session: &Session,
    country: u32,
    start: &PrecursorStart,
) -> Result<bool, OpError> {
    let caps = Capabilities::of(&session.doc);
    if !caps.precursors || !caps.flags.country {
        return Err(OpError::Unsupported {
            op: Message::new("errors.doing.precursor_marks"),
            kind: session.doc.kind(),
        });
    }
    let mut plan = Plan::new();
    let held = Held::of(plan.edit_country(&session.doc, country)?)?;
    let flags: Vec<String> = [
        &start.country_flags,
        &start.chosen_flags,
        &start.progress_flags,
    ]
    .into_iter()
    .flatten()
    .cloned()
    .collect();
    let chains: Vec<String> = [&start.event_chains, &start.progress_chains]
        .into_iter()
        .flatten()
        .cloned()
        .collect();
    Ok(held.first_of(&flags, &chains).is_some())
}

/// The first empire holding one of `flags`.
pub(crate) fn holding(session: &Session, flags: &[String]) -> Option<u32> {
    let countries = session.graph.countries.iter();
    countries
        .filter(|country| country.flags.iter().any(|flag| flags.contains(&flag.name)))
        .map(|country| country.id)
        .next()
}

/// The country's flags, and its event chains begun and completed.
pub(crate) struct Held {
    pub(crate) flags: Vec<String>,
    /// Each `event_chain` record, by the chain it names.
    chains: Vec<(String, Node)>,
    completed: Vec<String>,
    src: Vec<u8>,
}

impl Held {
    pub(crate) fn of(edit: &Edit) -> Result<Self, OpError> {
        let entity = edit.entity()?;
        let src = &edit.buf;
        let flags = entity
            .find(keys::FLAGS, src)
            .into_iter()
            .flat_map(Node::children)
            .filter_map(|flag| flag.key_str(src).map(str::to_owned))
            .collect();
        let events = entity.find(keys::EVENTS, src);
        let chains = events
            .into_iter()
            .flat_map(Node::children)
            .filter_map(|record| Some((chain_of(record, src)?, record.clone())))
            .collect();
        let completed = events
            .into_iter()
            .flat_map(|events| events.find_all(keys::COMPLETED_EVENT_CHAIN, src))
            .filter_map(|line| line.scalar_str(src).map(unquoted))
            .collect();
        Ok(Self {
            flags,
            chains,
            completed,
            src: src.to_vec(),
        })
    }

    /// The first of `flags` the country holds, else the first of `chains` it has begun or
    /// completed.
    pub(crate) fn first_of(&self, flags: &[String], chains: &[String]) -> Option<Mark> {
        if let Some(flag) = flags.iter().find(|flag| self.flags.contains(flag)) {
            return Some(Mark::Flag(flag.clone()));
        }
        chains.iter().find_map(|chain| {
            if self.chains.iter().any(|(held, _)| held == chain) {
                Some(Mark::Chain(chain.clone()))
            } else if self.completed.contains(chain) {
                Some(Mark::CompletedChain(chain.clone()))
            } else {
                None
            }
        })
    }

    /// How the start's chain has gone on, when it has: a counter of one of its records
    /// above 0, one of its chains completed, or one of its progress flags held.
    pub(crate) fn progress(&self, start: &PrecursorStart) -> Option<Message> {
        for (chain, record) in &self.chains {
            if !start.event_chains.contains(chain) {
                continue;
            }
            let counters = record.find(keys::COUNTER, &self.src).into_iter();
            for counter in counters.flat_map(Node::children) {
                let value = counter
                    .scalar_str(&self.src)
                    .and_then(|v| v.parse::<f64>().ok());
                if value.is_some_and(|value| value > 0.0) {
                    let name = counter.key_str(&self.src).unwrap_or_default();
                    return Some(
                        Message::new("errors.reason.chain_counter")
                            .arg("chain", chain)
                            .arg("counter", name),
                    );
                }
            }
        }
        if let Some(chain) = start
            .event_chains
            .iter()
            .find(|chain| self.completed.contains(chain))
        {
            return Some(Message::new("errors.reason.chain_completed").arg("chain", chain));
        }
        if let Some(chain) = start.progress_chains.iter().find(|chain| {
            self.completed.contains(chain) || self.chains.iter().any(|(held, _)| held == *chain)
        }) {
            return Some(Message::new("errors.reason.chain_begun").arg("chain", chain.as_str()));
        }
        start
            .progress_flags
            .iter()
            .find(|flag| self.flags.contains(flag))
            .map(|flag| Message::new("errors.reason.holds_progress_flag").arg("flag", flag))
    }
}

/// What shows a country holds a precursor's start.
pub(crate) enum Mark {
    Flag(String),
    /// Begun.
    Chain(String),
    CompletedChain(String),
}

impl Mark {
    /// The refusal of a precursor the country holds, for its arguments `precursor` and `empire`.
    pub(crate) fn held(&self) -> Message {
        match self {
            Self::Flag(flag) => {
                Message::new("errors.unchanged.precursor_held.flag").arg("flag", flag)
            }
            Self::Chain(chain) => {
                Message::new("errors.unchanged.precursor_held.chain").arg("chain", chain)
            }
            Self::CompletedChain(chain) => {
                Message::new("errors.unchanged.precursor_held.completed_chain").arg("chain", chain)
            }
        }
    }
}

fn unquoted(text: &str) -> String {
    text.trim_matches('"').to_owned()
}

/// The systems carrying precursor `precursor`'s region flag, in file order.
pub(crate) fn region_systems<'a>(
    s: &'a Session,
    precursor: &'a str,
) -> impl Iterator<Item = u32> + 'a {
    s.graph.order.iter().copied().filter(move |id| {
        s.graph
            .systems
            .get(id)
            .is_some_and(|system| system.flags.iter().any(|flag| flag.name == precursor))
    })
}

/// A planet of a precursor's region, which [`crate::ops::Op::AddPrecursor`] places the
/// start on unless `refused` says why not.
#[derive(Debug, Clone, PartialEq)]
pub struct RegionPlanet {
    pub body: u32,
    pub system: u32,
    pub name: NameTemplate,
    /// Its planet class, `pc_barren`.
    pub class: String,
    /// Hyperlane jumps from the empire's capital system; `None` when no lane reaches it or
    /// the empire has no capital.
    pub jumps: Option<u32>,
    pub refused: Option<PrecursorPlanetRefusal>,
}

/// Why `AddPrecursor` refuses to place a start on a planet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PrecursorPlanetRefusal {
    /// The start places a dig site and the planet holds one, of type `site_type`.
    DigSite { site_type: String },
    /// The start places an anomaly and the planet holds one, of category `category`.
    Anomaly { category: String },
}

/// The planets, not stars, of the systems carrying precursor `precursor`'s region flag, in
/// file order, each with its jumps from country `country`'s capital system and why the add
/// placing `start` on it would refuse it, as [`crate::ops::Op::AddDigSite`] and
/// [`crate::ops::Op::AddAnomaly`] refuse their planet. Empty when `start` places nothing or
/// the document holds no planets.
pub fn region_planets(
    s: &Session,
    country: u32,
    precursor: &str,
    start: &PrecursorPlanet,
) -> Result<Vec<RegionPlanet>, OpError> {
    if start.is_empty() || !s.format().has_details(&s.doc) {
        return Ok(Vec::new());
    }
    let capital = s
        .graph
        .countries
        .iter()
        .find(|node| node.id == country)
        .and_then(|node| node.capital_system);
    let jumps = capital
        .map(|capital| s.graph.jumps_from(&BTreeSet::from([capital])))
        .unwrap_or_default();
    let sites = match start.dig_site {
        Some(_) => dig_sites::sites(&s.doc)?,
        None => Vec::new(),
    };
    let details = s.details()?;
    let mut out = Vec::new();
    for system in region_systems(s, precursor) {
        let Some(raw) = details.raw(system) else {
            continue;
        };
        let planets = raw
            .planets
            .iter()
            .filter(|planet| matches!(planet.role, BodyRole::Planet | BodyRole::Moon));
        for planet in planets {
            let site =
                dig_sites::site_on(&sites, planet.id).map(|site| PrecursorPlanetRefusal::DigSite {
                    site_type: site.kind.clone(),
                });
            let anomaly = match start.anomaly {
                Some(_) => {
                    let (node, src) = planet_entity(&s.doc, planet.id)?;
                    anomaly_on(&node, src).map(|category| PrecursorPlanetRefusal::Anomaly {
                        category: category.to_owned(),
                    })
                }
                None => None,
            };
            out.push(RegionPlanet {
                body: planet.id,
                system,
                name: planet.name.clone(),
                class: planet.class.clone(),
                jumps: jumps.get(&system).map(|&n| as_u32(n)),
                refused: site.or(anomaly),
            });
        }
    }
    Ok(out)
}
