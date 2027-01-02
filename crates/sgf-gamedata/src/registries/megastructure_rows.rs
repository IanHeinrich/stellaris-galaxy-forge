//! Which megastructure each type belongs to as a player knows it, where the type stands in it,
//! and how far built a row of it is: what a list that shows each megastructure once reads.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::registries::megastructure_families::{Placed, Resolved, closure, joined, linked};
use crate::registries::megastructures::{MegastructureRead, ReadTypes};

/// The state a ruined, restored, destroyed or derelict variant is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "MegastructureVariant")]
pub enum Variant {
    Ruined,
    PermanentlyRuined,
    Restored,
    Destroyed,
    Derelict,
}

impl Variant {
    /// The suffixes a variant's key adds to its family's stem, with the state each says.
    pub(crate) const SUFFIXES: [(&'static str, Self); 5] = [
        ("_permanently_ruined", Self::PermanentlyRuined),
        ("_ruined", Self::Ruined),
        ("_restored", Self::Restored),
        ("_destroyed", Self::Destroyed),
        ("_derelict", Self::Derelict),
    ];

    /// The state the first suffix in `key` says, and where it starts. `None` for a working type.
    pub(crate) fn of_key(key: &str) -> Option<(usize, Self)> {
        Self::SUFFIXES
            .iter()
            .filter_map(|(suffix, variant)| Some((key.find(suffix)?, *variant)))
            .min_by_key(|(at, _)| *at)
    }
}

/// How far built a row of a type is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "progress", rename_all = "snake_case")]
#[ts(export, rename = "MegastructureProgress")]
pub enum Progress {
    /// The site the first stage is built on, which does nothing yet.
    Site,
    /// The `stage`th working stage, with more to build.
    Stage { stage: u32 },
    /// The last stage of its row.
    Finished,
}

/// Which row of its megastructure a type stands in, and where.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "MegastructureRow")]
pub struct Row {
    /// The first type, by key, of its megastructure: the types joined by the stage each is built
    /// over, the working type a variant belongs to and the types a build turns into.
    pub family: String,
    /// The row's place among the megastructure's, from 0: its main build chain, then its other
    /// working chains, then its ruined and restored versions.
    pub row: u32,
    pub kind: RowKind,
    /// The type's place in the row, from 0.
    pub stage: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "MegastructureRowKind")]
pub enum RowKind {
    /// The main build chain.
    Build,
    /// Another working chain, such as one star class's or one an event builds.
    Variant,
    /// A chain of ruined and restored versions.
    Ruins,
}

/// How far built a row of each type is, by key, from its place in `rows`, or in its build chain
/// for a type that has none.
pub(crate) fn progress(placed: &Placed, rows: &HashMap<String, Row>) -> HashMap<String, Progress> {
    let Placed { types, resolved } = placed;
    let mut by_row: HashMap<(&str, u32), BTreeMap<u32, &str>> = HashMap::new();
    for (key, row) in rows {
        let stages = by_row.entry((&row.family, row.row)).or_default();
        stages.insert(row.stage, key);
    }
    let built_over: BTreeSet<&str> = types
        .iter()
        .filter(|def| Variant::of_key(&def.key).is_none())
        .filter_map(|def| def.upgrade_from.first().map(String::as_str))
        .collect();
    let idle = |key: &str| {
        types.get(key).is_some_and(does_nothing)
            && (resolved.get(key)).is_some_and(|own| own.construction.summary().is_empty())
    };
    types
        .iter()
        .map(|def| {
            let key = def.key.as_str();
            let (first, stage, more) = match rows.get(key) {
                Some(row) => {
                    let stages = &by_row[&(row.family.as_str(), row.row)];
                    let more = stages.keys().any(|stage| *stage > row.stage);
                    (stages.values().next().copied(), row.stage, more)
                }
                None => {
                    let chain = types.chain(key);
                    let past = u32::try_from(chain.len().saturating_sub(1)).unwrap_or(u32::MAX);
                    let first = chain.first().map(|def| def.key.as_str());
                    (first, past, built_over.contains(key))
                }
            };
            let more = more || (built_over.contains(key) && idle(key));
            let from_site = first.is_some_and(idle);
            // Such a row goes when it is built, so it is never seen finished.
            let goes = def.completes.always_removes_row;
            let progress = match stage {
                0 if (more && from_site) || (!more && goes) => Progress::Site,
                _ if !more && !goes => Progress::Finished,
                _ => Progress::Stage {
                    stage: stage + u32::from(!from_site),
                },
            };
            (key.to_owned(), progress)
        })
        .collect()
}

/// Whether a finished row of `def` gives nothing by its own definition.
fn does_nothing(def: &MegastructureRead) -> bool {
    def.produces.is_empty()
        && def.country_modifier.is_empty()
        && def.bypass_type.is_none()
        && !def.spawns_starbase
}

/// The place of each type in its megastructure, by key. A type the game makes only by swapping a
/// finished row, such as a star class's Dyson Sphere, has none, and neither have the ruins of a
/// star class's chain: the stage it is swapped from stands for them.
pub(crate) fn rows(placed: &Placed) -> HashMap<String, Row> {
    let Placed { types, resolved } = placed;
    let swapped = swapped(types, false);
    let class_stems: BTreeSet<String> = self::swapped(types, true).into_iter().map(stem).collect();
    let pool: BTreeMap<&str, &MegastructureRead> = types
        .iter()
        .filter(|def| {
            let key = def.key.as_str();
            let class_ruin =
                variant_of(resolved, key).is_some() && class_stems.contains(&bare_stem(key));
            !swapped.contains(key) && !class_ruin
        })
        .map(|def| (def.key.as_str(), def))
        .collect();
    let links = joined(pool.values().flat_map(|def| {
        built_over(def, &pool)
            .into_iter()
            .chain(variant_of(resolved, &def.key))
            .chain(def.turns_into.iter().map(String::as_str))
            .filter_map(|other| pool.get_key_value(other))
            .map(|(other, _)| (def.key.as_str(), *other))
    }));
    let mut out = HashMap::new();
    for &family in pool.keys() {
        if out.contains_key(family) {
            continue;
        }
        let mut group = closure([family], |key| linked(&links, key));
        group.sort_unstable();
        for (row, (kind, keys)) in family_rows(&group, &pool, types, resolved)
            .into_iter()
            .enumerate()
        {
            for (stage, key) in keys.into_iter().enumerate() {
                let place = Row {
                    family: family.to_owned(),
                    row: u32::try_from(row).unwrap_or(u32::MAX),
                    kind,
                    stage: u32::try_from(stage).unwrap_or(u32::MAX),
                };
                out.insert(key.to_owned(), place);
            }
        }
    }
    out
}

type Pool<'t> = BTreeMap<&'t str, &'t MegastructureRead>;

/// The rows of the megastructure `group`, its keys in order. The main build chain starts from
/// the first stage: each next stage built over it with the same key words and built as a player
/// builds it.
fn family_rows<'t>(
    group: &[&'t str],
    pool: &Pool<'t>,
    types: &ReadTypes,
    resolved: &BTreeMap<String, Resolved>,
) -> Vec<(RowKind, Vec<&'t str>)> {
    let mut steps = HashMap::new();
    let mut by_stage = group.to_vec();
    by_stage.sort_by_key(|key| longest_way_back(key, types, &mut steps));
    let (ruins, working): (Vec<&str>, Vec<&str>) = by_stage
        .into_iter()
        .partition(|key| variant_of(resolved, key).is_some());
    let only =
        |keys: &[&'t str]| -> Pool<'t> { keys.iter().map(|&key| (key, pool[key])).collect() };
    let working_pool = only(&working);
    let turned_into: BTreeSet<&str> = group
        .iter()
        .flat_map(|key| pool[key].turns_into.iter().map(String::as_str))
        .collect();
    let main = working
        .iter()
        .copied()
        .filter(|key| built_over(pool[key], &working_pool).is_none())
        .min_by_key(|key| {
            (
                !pool[key].upgrade_from.is_empty(),
                pool[key].script_only,
                turned_into.contains(key),
                stem_words(key).count(),
                *key,
            )
        });
    let mut taken = BTreeSet::new();
    let mut rows = Vec::new();
    if let Some(main) = main {
        rows.push((
            RowKind::Build,
            chain_from(main, &working, &working_pool, true, &mut taken),
        ));
    }
    for &key in &working {
        if !taken.contains(key) {
            let row = chain_from(key, &working, &working_pool, false, &mut taken);
            rows.push((RowKind::Variant, row));
        }
    }
    let ruins_pool = only(&ruins);
    let mut ruined = Vec::new();
    for &key in &ruins {
        if !taken.contains(key) {
            let row = chain_from(key, &ruins, &ruins_pool, false, &mut taken);
            ruined.push((RowKind::Ruins, row));
        }
    }
    ruined.sort_by_key(|(_, row)| row[0].split('_').count());
    rows.extend(ruined);
    rows
}

/// The stages from `start` on, each built over the one before: the next one with the same key
/// words, else any, which a `main` chain takes only straight after its site.
fn chain_from<'t>(
    start: &'t str,
    among: &[&'t str],
    pool: &Pool<'t>,
    main: bool,
    taken: &mut BTreeSet<&'t str>,
) -> Vec<&'t str> {
    let mut row = vec![start];
    let mut at = start;
    taken.insert(start);
    loop {
        let next = || {
            among
                .iter()
                .copied()
                .filter(|key| !taken.contains(key) && built_over(pool[key], pool) == Some(at))
        };
        let same = next().find(|key| stem(key) == stem(at) && !pool[key].script_only);
        let any = || next().next().filter(|_| !(main && row.len() > 1));
        let Some(pick) = same
            .or_else(any)
            .filter(|key| !(main && pool[key].script_only))
        else {
            return row;
        };
        row.push(pick);
        taken.insert(pick);
        at = pick;
    }
}

/// The first of `def`'s `upgrade_from` that `pool` holds.
fn built_over<'t>(def: &'t MegastructureRead, pool: &Pool<'_>) -> Option<&'t str> {
    let mut from = def.upgrade_from.iter().map(String::as_str);
    from.find(|key| pool.contains_key(key))
}

fn variant_of<'t>(resolved: &'t BTreeMap<String, Resolved>, key: &str) -> Option<&'t str> {
    let family = resolved.get(key)?.family.as_ref()?;
    Some(&family.working)
}

/// How many stages come before `key`, by the longest way back through `upgrade_from`.
fn longest_way_back(key: &str, types: &ReadTypes, known: &mut HashMap<String, usize>) -> usize {
    if let Some(&found) = known.get(key) {
        return found;
    }
    known.insert(key.to_owned(), 0);
    let earlier = types.get(key).map_or(&[][..], |def| &def.upgrade_from);
    let steps = earlier
        .iter()
        .filter(|from| types.get(from).is_some())
        .map(|from| longest_way_back(from, types, known) + 1)
        .max()
        .unwrap_or(0);
    known.insert(key.to_owned(), steps);
    steps
}

/// Every type on a chain some swap leads to; with `by_class`, only the chains of swaps that test
/// the star's class.
fn swapped(types: &ReadTypes, by_class: bool) -> BTreeSet<&str> {
    let after = |key: &str, seen: &[&str]| {
        types
            .iter()
            .filter(|def| Variant::of_key(&def.key).is_none())
            .filter(|def| def.upgrade_from.first().is_some_and(|first| first == key))
            .map(|def| def.key.as_str())
            .find(|key| !seen.contains(key))
    };
    let mut out = BTreeSet::new();
    for def in types.iter() {
        for swap in &def.swaps {
            if by_class && !swap.by_class() {
                continue;
            }
            let mut chain: Vec<&str> = Vec::new();
            let mut at = types.get(&swap.into).map(|into| into.key.as_str());
            while let Some(key) = at.filter(|key| *key != def.key && !chain.contains(key)) {
                chain.push(key);
                at = after(key, &chain);
            }
            out.extend(chain);
        }
    }
    out
}

/// A key's words with stage numbers left out: `ehof_megastructure_phase0` is ehof megastructure
/// phase.
fn stem_words(key: &str) -> impl Iterator<Item = &str> {
    key.split('_')
        .map(|word| word.trim_end_matches(|c: char| c.is_ascii_digit()))
        .filter(|word| !word.is_empty())
}

fn stem(key: &str) -> String {
    stem_words(key).collect::<Vec<_>>().join("_")
}

/// A ruin's stem without its variant words: `dyson_sphere_ruined_b_star` is dyson_sphere_b_star.
fn bare_stem(key: &str) -> String {
    let state = |word: &&str| {
        Variant::SUFFIXES
            .iter()
            .any(|(suffix, _)| suffix.split('_').any(|part| part == *word))
    };
    stem_words(key)
        .filter(|word| !state(word))
        .collect::<Vec<_>>()
        .join("_")
}
