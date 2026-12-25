//! Which systems a query matches, by their name or by what they hold.

use std::collections::HashMap;

use super::{NameResolver, Rank, SpecialLabels, normalise, rank, rank_template};
use crate::format::save::details::DetailsProjection;
use crate::message::Message;
use crate::projections::galaxy::{BypassLink, GalaxyGraph, SystemNode};

/// Words a content key carries that say nothing about what the system holds.
const FILLER: [&str; 4] = ["system", "init", "planet", "star"];

/// What a system with a guardian fleet in it is found by.
const GUARDIAN: &str = "details.fleets.guardian";

/// How a system matched: every name match ranks before every match on what it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum SystemRank {
    Name(Rank),
    Content(Rank),
}

/// Shorter content queries ("g", "bl") would ring every G star or black hole.
const MIN_CONTENT_NEEDLE: usize = 3;

/// A system the query matched, and what it matched on when that was not its name.
pub(super) struct SystemMatch {
    rank: SystemRank,
    pub(super) id: u32,
    pub(super) matched: Option<Matched>,
}

/// What a system matched on besides its name: the text shown, the bypass key when it was a
/// bypass, and the label when it was a special kind.
pub(super) struct Matched {
    pub(super) text: String,
    pub(super) bypass: Option<String>,
    pub(super) special: Option<Message>,
}

/// Every matching system, best first: the one the query names by id, then by rank and id.
pub(super) fn systems(
    g: &GalaxyGraph,
    query: &str,
    needle: &str,
    content: &Content<'_>,
    resolve: NameResolver<'_>,
) -> Vec<SystemMatch> {
    let by_id = query
        .parse::<u32>()
        .ok()
        .filter(|id| g.systems.contains_key(id));
    let mut ranked: Vec<SystemMatch> = g
        .systems
        .values()
        .filter(|s| Some(s.id) != by_id)
        .filter_map(|s| match rank_template(&s.name, needle, resolve) {
            Some(rank) => Some(SystemMatch {
                rank: SystemRank::Name(rank),
                id: s.id,
                matched: None,
            }),
            None => content.best(s).map(|(rank, matched)| SystemMatch {
                rank: SystemRank::Content(rank),
                id: s.id,
                matched: Some(matched),
            }),
        })
        .collect();
    ranked.sort_unstable_by_key(|m| (m.rank, m.id));
    if let Some(id) = by_id {
        let named = SystemMatch {
            rank: SystemRank::Name(Rank::Exact),
            id,
            matched: None,
        };
        ranked.insert(0, named);
    }
    ranked
}

/// What a system holds, matched against the query with its filler words dropped.
pub(super) struct Content<'a> {
    pub(super) details: Option<&'a DetailsProjection>,
    pub(super) needle: String,
    pub(super) bypasses: HashMap<u32, Vec<(&'a str, &'a str)>>,
    pub(super) resolve: NameResolver<'a>,
    pub(super) special: SpecialLabels<'a>,
}

impl Content<'_> {
    /// The best content rank of `s` and what it matched on, the first found on a tie. A
    /// substring inside a word is too loose to count.
    fn best(&self, s: &SystemNode) -> Option<(Rank, Matched)> {
        if self.needle.chars().count() < MIN_CONTENT_NEEDLE {
            return None;
        }
        let mut best: Option<(Rank, Matched)> = None;
        let mut offer = |rank: Option<Rank>, matched: &dyn Fn() -> Matched| {
            if let Some(rank) = rank.filter(|&r| r <= Rank::WordStart)
                && best.as_ref().is_none_or(|(b, _)| rank < *b)
            {
                best = Some((rank, matched()));
            }
        };
        let text = |text: String| Matched {
            text,
            bypass: None,
            special: None,
        };
        if !s.initializer.is_empty() {
            offer(self.rank_key(&s.initializer), &|| {
                text(s.initializer.clone())
            });
        }
        for flag in s.flags.iter().map(|flag| &flag.name) {
            let resolved = (self.resolve)(flag);
            let by_name = resolved.as_deref().and_then(|name| self.rank_text(name));
            let rank = self.rank_key(flag).into_iter().chain(by_name).min();
            offer(rank, &|| {
                text(resolved.clone().unwrap_or_else(|| flag.clone()))
            });
        }
        for key in (self.special)(s.id) {
            let label = Message::new(key);
            let english = label.to_string();
            offer(self.rank_text(&english), &|| Matched {
                special: Some(label.clone()),
                ..text(english.clone())
            });
        }
        let raw = self.details.and_then(|d| d.raw(s.id));
        if raw.is_some_and(|raw| raw.fleets.iter().any(|f| f.boss)) {
            let label = Message::new(GUARDIAN);
            let english = label.to_string();
            offer(self.rank_text(&english), &|| Matched {
                special: Some(label.clone()),
                ..text(english.clone())
            });
        }
        for &(key, label) in self.bypasses.get(&s.id).into_iter().flatten() {
            let rank = self
                .rank_key(key)
                .into_iter()
                .chain(self.rank_text(label))
                .min();
            offer(rank, &|| Matched {
                bypass: Some(key.to_owned()),
                ..text(label.to_owned())
            });
        }
        for planet in raw.into_iter().flat_map(|raw| &raw.planets) {
            let class = &planet.class;
            let resolved = (self.resolve)(class);
            let by_name = resolved.as_deref().and_then(|name| self.rank_text(name));
            let by_key = self.rank_key(class.strip_prefix("pc_").unwrap_or(class));
            let rank = by_key.into_iter().chain(by_name).min();
            offer(rank, &|| {
                text(resolved.clone().unwrap_or_else(|| class.clone()))
            });
        }
        best
    }

    fn rank_key(&self, key: &str) -> Option<Rank> {
        rank(&strip_filler(&normalise(key)), &self.needle)
    }

    fn rank_text(&self, text: &str) -> Option<Rank> {
        rank(&strip_filler(&text.trim().to_lowercase()), &self.needle)
    }
}

/// Each system's bypasses as (key, label); a wormhole counts on both of its ends.
pub(super) fn bypass_labels(g: &GalaxyGraph) -> HashMap<u32, Vec<(&str, &str)>> {
    let mut by_system: HashMap<u32, Vec<(&str, &str)>> = HashMap::new();
    for link in &g.bypasses {
        let (ends, key, label): ([Option<u32>; 2], &str, &str) = match link {
            BypassLink::Wormhole { a, b } => ([Some(*a), Some(*b)], "wormhole", "Wormhole"),
            BypassLink::Gateway { system, .. } => ([Some(*system), None], "gateway", "Gateway"),
            BypassLink::LGate { system } => ([Some(*system), None], "l_gate", "L-Gate"),
            BypassLink::Other { system, kind } => ([Some(*system), None], kind, kind),
        };
        for system in ends.into_iter().flatten() {
            by_system.entry(system).or_default().push((key, label));
        }
    }
    by_system
}

/// `text` without its filler and purely numeric words.
pub(super) fn strip_filler(text: &str) -> String {
    text.split_whitespace()
        .filter(|w| !FILLER.contains(w) && !w.chars().all(|c| c.is_ascii_digit()))
        .collect::<Vec<&str>>()
        .join(" ")
}
