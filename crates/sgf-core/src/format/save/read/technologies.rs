//! What an empire has researched, is researching and may pick, from its `tech_status`.

use crate::Span;
use crate::cst::Node;
use crate::format::save::read::government::{block, keys_of, lines, listed};
use crate::keys;
use crate::ops::{CurrentResearch, ResearchArea, TechnologyLevel};
use crate::projections::read;
use crate::views::technologies::{AreaResearch, EmpirePast, EmpireTechnologies};

/// The `tech_status` of the country `entity` where it is a block.
pub(crate) fn status<'n>(entity: &'n Node, src: &[u8]) -> Option<&'n Node> {
    block(entity, keys::TECH_STATUS, src)
}

/// A researched technology: its `technology="…"` line and the `level=…` line after it.
pub(crate) struct Researched {
    pub(crate) key: String,
    pub(crate) statement: Span,
    /// The whole `level` statement, and the number in it.
    pub(crate) level: Option<(Span, Span)>,
    pub(crate) times: u32,
}

/// The technologies `status` holds, in file order.
pub(crate) fn researched(status: &Node, src: &[u8]) -> Vec<Researched> {
    let mut found: Vec<Researched> = Vec::new();
    for line in status.children() {
        match line.key_str(src) {
            Some(keys::TECHNOLOGY) => found.extend(line.scalar_str(src).map(|key| Researched {
                key: key.to_owned(),
                statement: line.span(),
                level: None,
                times: 1,
            })),
            Some(keys::LEVEL) => {
                let number = line.scalar_span().zip(line.scalar_str(src));
                let last = found.last_mut().filter(|last| last.level.is_none());
                if let (Some(last), Some((span, text))) = (last, number) {
                    last.level = Some((line.span(), span));
                    last.times = text.parse().unwrap_or(1);
                }
            }
            _ => {}
        }
    }
    found
}

/// The key of the queue of `area`.
pub(crate) const fn queue_key(area: ResearchArea) -> &'static str {
    match area {
        ResearchArea::Physics => keys::PHYSICS_QUEUE,
        ResearchArea::Society => keys::SOCIETY_QUEUE,
        ResearchArea::Engineering => keys::ENGINEERING_QUEUE,
    }
}

/// The entry of `queue` that researches a technology; the others are special projects.
pub(crate) fn researching<'n>(queue: &'n Node, src: &[u8]) -> Option<&'n Node> {
    (queue.children().iter()).find(|entry| entry.find(keys::TECHNOLOGY, src).is_some())
}

/// The points `status` has stored for each area, as written.
pub(crate) fn stored<'n>(status: &'n Node, src: &[u8]) -> Option<&'n [Node]> {
    Some(block(status, keys::STORED_TECHPOINTS, src)?.children())
}

/// What the country `entity` has researched and is researching; `None` for one that researches
/// nothing.
pub(crate) fn read(entity: &Node, src: &[u8]) -> Option<EmpireTechnologies> {
    let status = status(entity, src)?;
    let points = stored(status, src).unwrap_or_default();
    let area = |(at, area): (usize, ResearchArea)| {
        let queue = block(status, queue_key(area), src);
        let current = queue.and_then(|queue| researching(queue, src));
        AreaResearch {
            area,
            current: current.and_then(|entry| {
                Some(CurrentResearch {
                    technology: read::scalar(entry, keys::TECHNOLOGY, src)?.to_owned(),
                    progress: number(entry.find(keys::PROGRESS, src), src),
                })
            }),
            special_project: queue.is_some_and(|queue| {
                let entries = queue.children().iter();
                entries
                    .into_iter()
                    .any(|entry| entry.find(keys::SPECIAL_PROJECT, src).is_some())
            }),
            stored: number(points.get(at), src),
            options: block(status, keys::ALTERNATIVES, src)
                .map_or_else(Vec::new, |options| listed(options, area.key(), src)),
        }
    };
    Some(EmpireTechnologies {
        technologies: researched(status, src)
            .into_iter()
            .map(|held| TechnologyLevel {
                technology: held.key,
                level: held.times,
            })
            .collect(),
        areas: ResearchArea::ALL
            .into_iter()
            .enumerate()
            .map(area)
            .collect(),
        kept_on_offer: keys_of(lines(status, keys::ALWAYS_AVAILABLE_TECH, src)),
    })
}

fn number(node: Option<&Node>, src: &[u8]) -> f64 {
    node.and_then(|node| node.scalar_str(src)?.parse().ok())
        .unwrap_or_default()
}

/// What of the past of the country `entity` its technologies ask for.
pub(crate) fn past(entity: &Node, src: &[u8]) -> EmpirePast {
    let flags = block(entity, keys::FLAGS, src).map_or(&[][..], Node::children);
    EmpirePast {
        flags: (flags.iter().filter_map(|flag| flag.key_str(src)))
            .map(str::to_owned)
            .collect(),
        traditions: listed(entity, keys::TRADITIONS, src),
        ascension_perks: listed(entity, keys::ASCENSION_PERKS, src),
    }
}
