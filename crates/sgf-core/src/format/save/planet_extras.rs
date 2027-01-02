//! What other tables of a save say of a planet, read on first use and kept: the countries
//! that have found its anomaly, and what clearing each of its blockers costs.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::Span;
use crate::cst;
use crate::document::Document;
use crate::format::save::read::surveys::surveyed_planets;
use crate::format::save::searched;
use crate::keys;
use crate::overlay::Anchor;
use crate::projections::read;
use crate::scan::{self, Index, Value};
use crate::validate::links::Table;

#[derive(Clone, Debug, Default)]
pub(crate) struct PlanetExtras {
    finders: OnceLock<CountryLists>,
    surveys: OnceLock<CountryLists>,
    clearings: OnceLock<HashMap<u32, Vec<(String, f64)>>>,
}

impl PlanetExtras {
    /// The countries whose `events.anomalies` lists `planet`, in file order. Every country's
    /// list is read on the first call and kept.
    pub(crate) fn anomaly_finders(&self, doc: &Document, planet: u32) -> Vec<u32> {
        searched::note(Table::Country);
        self.finders
            .get_or_init(|| CountryLists::new(doc, country_anomalies))
            .listing(doc, planet, None)
            .collect()
    }

    /// The countries that list `planet` as surveyed, in file order. The lists are read and
    /// kept as those of [`Self::anomaly_finders`] are.
    pub(crate) fn surveyors(&self, doc: &Document, planet: u32) -> Vec<u32> {
        searched::note(Table::Country);
        self.surveys
            .get_or_init(|| CountryLists::new(doc, country_surveys))
            .listing(doc, planet, None)
            .collect()
    }

    /// Whether a country other than `country` lists `planet` as surveyed. The lists are read
    /// and kept as those of [`Self::anomaly_finders`] are.
    pub(crate) fn surveyed_by_another(&self, doc: &Document, country: u32, planet: u32) -> bool {
        searched::note(Table::Country);
        self.surveys
            .get_or_init(|| CountryLists::new(doc, country_surveys))
            .listing(doc, planet, Some(country))
            .next()
            .is_some()
    }

    /// Drop the lists read from the slot at `anchor`, whose bytes are about to change.
    pub(crate) fn forget(&mut self, anchor: Anchor) {
        for lists in [&mut self.finders, &mut self.surveys] {
            if let Some(lists) = lists.get_mut() {
                lists.forget(anchor);
            }
        }
    }

    /// What clearing blocker `deposit` costs, while a construction item clears it. Every item
    /// is read on the first call and kept, because no op writes one.
    pub(crate) fn clearing_cost<'a>(
        &'a self,
        doc: &Document,
        deposit: u32,
    ) -> Option<&'a [(String, f64)]> {
        self.clearings
            .get_or_init(|| clearing_costs(doc.index(), doc.original()))
            .get(&deposit)
            .map(Vec::as_slice)
    }
}

/// The planets every country lists in one place, read from its block by `read`.
#[derive(Clone, Debug)]
struct CountryLists {
    read: fn(&[u8], Value) -> Vec<u32>,
    lists: Vec<CountryList>,
}

/// One country's planets as the file was opened, in ascending order.
#[derive(Clone, Debug)]
struct CountryList {
    country: u32,
    stmt: Span,
    planets: Vec<u32>,
    /// The planets the slot an op gave the country lists, read on first use.
    rewritten: OnceLock<Vec<u32>>,
}

impl CountryLists {
    /// Every country's list, in file order, an empty one for a country without.
    fn new(doc: &Document, read: fn(&[u8], Value) -> Vec<u32>) -> Self {
        let mut lists = Vec::new();
        for country in doc.index().entities(keys::COUNTRY) {
            let (Value::Block { .. }, Ok(id)) = (country.value, u32::try_from(country.id)) else {
                continue;
            };
            lists.push(CountryList {
                country: id,
                stmt: country.stmt,
                planets: sorted(read(doc.original(), country.value)),
                rewritten: OnceLock::new(),
            });
        }
        Self { read, lists }
    }

    /// The countries but `except` that list `planet` now. A country an op rewrote is read
    /// again from its current bytes, once until they change.
    fn listing<'a>(
        &'a self,
        doc: &'a Document,
        planet: u32,
        except: Option<u32>,
    ) -> impl Iterator<Item = u32> + 'a {
        self.lists
            .iter()
            .filter(move |list| Some(list.country) != except)
            .filter(move |list| {
                let planets = match doc.overlay().has_original_at(list.stmt.start) {
                    true => list.rewritten.get_or_init(|| {
                        doc.current(Anchor::Original(list.stmt))
                            .map(|bytes| sorted(rewritten(bytes, list.country, self.read)))
                            .unwrap_or_default()
                    }),
                    false => &list.planets,
                };
                planets.binary_search(&planet).is_ok()
            })
            .map(|list| list.country)
    }

    /// Drop the list read from the slot at `anchor`.
    fn forget(&mut self, anchor: Anchor) {
        let at = self
            .lists
            .binary_search_by_key(&anchor.start(), |list| list.stmt.start);
        if let Ok(at) = at {
            self.lists[at].rewritten.take();
        }
    }
}

fn sorted(mut planets: Vec<u32>) -> Vec<u32> {
    planets.sort_unstable();
    planets
}

/// What `read` finds in the whole statement of `country`, as an op rewrote it.
fn rewritten(bytes: &[u8], country: u32, read: fn(&[u8], Value) -> Vec<u32>) -> Vec<u32> {
    scan::scan(bytes)
        .ok()
        .and_then(|index| Some(index.section(&country.to_string())?.value))
        .map(|value| read(bytes, value))
        .unwrap_or_default()
}

/// The planets an `events` block's `anomalies` lists.
fn listed_anomalies(events: &cst::Node, src: &[u8]) -> Vec<u32> {
    events
        .find(keys::ANOMALIES, src)
        .map(|list| {
            list.children()
                .iter()
                .filter(|item| item.key.is_none())
                .filter_map(|item| item.scalar_str(src)?.parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// The planets the `events.anomalies` of a country whose block is `value` lists.
fn country_anomalies(src: &[u8], value: Value) -> Vec<u32> {
    country_statement(src, value, keys::EVENTS, listed_anomalies)
}

/// The planets the `surveyed_deposit_holders` of a country whose block is `value` lists.
fn country_surveys(src: &[u8], value: Value) -> Vec<u32> {
    country_statement(src, value, keys::SURVEYED_DEPOSIT_HOLDERS, surveyed_planets)
}

/// What `read` finds in the statement `key` of a country whose block is `value`. The
/// country's own statements are scanned to find it, and only that one is parsed.
fn country_statement(
    src: &[u8],
    value: Value,
    key: &str,
    read: fn(&cst::Node, &[u8]) -> Vec<u32>,
) -> Vec<u32> {
    let Value::Block { open, close } = value else {
        return Vec::new();
    };
    scan::scan_range(src, open + 1..close)
        .ok()
        .and_then(|inner| inner.section(key).map(|section| section.stmt))
        .and_then(|stmt| {
            let bytes = stmt.slice(src);
            let root = cst::parse(bytes, 0).ok()?;
            Some(read(root.children().first()?, bytes))
        })
        .unwrap_or_default()
}

/// What each blocker being cleared costs, by deposit id: the `resources` of the
/// `construction.item_mgr.items` entry whose `buildable_clear_deposit_blocker` names it.
fn clearing_costs(index: &Index, src: &[u8]) -> HashMap<u32, Vec<(String, f64)>> {
    let mut costs = HashMap::new();
    let Some(items) = index
        .section(keys::CONSTRUCTION)
        .and_then(|section| inner_block(src, section.value, keys::ITEM_MGR))
        .and_then(|item_mgr| inner_block(src, item_mgr, keys::ITEMS))
    else {
        return costs;
    };
    let Value::Block { open, close } = items else {
        return costs;
    };
    let Ok(root) = cst::parse(&src[open + 1..close], open + 1) else {
        return costs;
    };
    for item in root.children() {
        let Some(deposit) = item
            .find(keys::BUILDABLE_CLEAR_DEPOSIT_BLOCKER, src)
            .and_then(|clearing| read::scalar_u32(clearing, keys::DEPOSIT, src))
        else {
            continue;
        };
        let resources = item
            .find(keys::RESOURCES, src)
            .map(|resources| {
                resources
                    .children()
                    .iter()
                    .filter_map(|r| {
                        Some((r.key_str(src)?.to_owned(), r.scalar_str(src)?.parse().ok()?))
                    })
                    .collect()
            })
            .unwrap_or_default();
        costs.insert(deposit, resources);
    }
    costs
}

/// The value of the statement `key` inside the block `value`, scanned rather than parsed.
fn inner_block(src: &[u8], value: Value, key: &str) -> Option<Value> {
    let Value::Block { open, close } = value else {
        return None;
    };
    let inner = scan::scan_range(src, open + 1..close).ok()?;
    Some(inner.section(key)?.value)
}
