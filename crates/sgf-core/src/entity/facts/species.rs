//! What a save says of a species: its `species_db` row, where its pops live and which other
//! species it shares a base with.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};

use crate::cst::Node;
use crate::document::Document;
use crate::entity::facts::leader::{owned_text, row};
use crate::entity::facts::reference;
use crate::entity::views::EntityKind;
use crate::format::save::added::{Row, rows_containing};
use crate::format::save::event_targets;
use crate::keys;
use crate::overlay::Anchor;
use crate::projections::galaxy::ProjectionError;
use crate::projections::name::NameTemplate;
use crate::projections::read;
use crate::validate::links::Table;
use crate::views::species::{
    EmpireSpecies, SpeciesBase, SpeciesEmpire, SpeciesLook, SpeciesRelative, SpeciesView,
};

/// The nameless row every save opens `species_db` with, which is no species.
const NOBODY: u32 = 0;

/// Row `id` of `species_db`.
pub(crate) fn species_row(doc: &Document, id: u32) -> Option<(Node, &[u8])> {
    let found = row(doc, Table::Species, id)?;
    Some((found.node, found.src))
}

/// The species the global event target `name` names; `None` when the save has no such target, or
/// not the species.
pub(crate) fn named_by_target(doc: &Document, name: &str) -> Option<SpeciesLook> {
    let id = event_targets::find(doc, name)?.1.species?;
    let (row, src) = species_row(doc, id)?;
    Some(look(id, &row, src))
}

fn look(id: u32, row: &Node, src: &[u8]) -> SpeciesLook {
    SpeciesLook {
        id,
        class: owned_text(row, keys::CLASS, src),
        portrait: read::text(row, keys::PORTRAIT, src),
        gender: owned_text(row, keys::GENDER, src),
    }
}

/// The name of species `id`, empty when the save has no such row.
pub(crate) fn species_name(doc: &Document, id: u32) -> NameTemplate {
    species_row(doc, id)
        .map(|(node, src)| read::name(&node, src))
        .unwrap_or_default()
}

/// The traits of the `species_db` row `node`, in file order.
pub(crate) fn species_traits(node: &Node, src: &[u8]) -> Vec<String> {
    node.find(keys::TRAITS, src)
        .into_iter()
        .flat_map(|traits| traits.find_all(keys::TRAIT, src))
        .filter_map(|line| Some(line.scalar_str(src)?.to_owned()))
        .collect()
}

/// The page of species `id`, `node` being its row.
pub(crate) fn view(
    doc: &Document,
    id: u32,
    node: &Node,
    src: &[u8],
) -> Result<SpeciesView, ProjectionError> {
    let homes = homes(doc)?;
    let owners = owners(doc)?;
    let mut totals: HashMap<u32, u32> = HashMap::new();
    let mut empires: BTreeMap<u32, u32> = BTreeMap::new();
    for ((species, home), pops) in homes {
        *totals.entry(species).or_default() += pops;
        if let Some(&country) = owners.get(&home).filter(|_| species == id) {
            *empires.entry(country).or_default() += pops;
        }
    }
    let pops = |species: u32| totals.get(&species).copied().unwrap_or_default();
    let mut empires: Vec<SpeciesEmpire> = empires
        .into_iter()
        .map(|(country, pops)| SpeciesEmpire { country, pops })
        .collect();
    empires.sort_by_key(|empire| Reverse(empire.pops));
    let (base, mut relatives) = family(doc, id)?;
    for relative in &mut relatives {
        relative.pops = pops(relative.id);
    }
    relatives.sort_by_key(|relative| (Reverse(relative.pops), relative.id));
    Ok(SpeciesView {
        id,
        name: read::name(node, src),
        class: owned_text(node, keys::CLASS, src),
        portrait: read::text(node, keys::PORTRAIT, src),
        gender: owned_text(node, keys::GENDER, src),
        traits: species_traits(node, src),
        pops: pops(id),
        empires,
        base: (base != id).then_some(base),
        relatives,
    })
}

/// The species with pops in the country `node`, and its founder species with or without them.
pub(crate) fn of_country(
    doc: &Document,
    node: &Node,
    src: &[u8],
) -> Result<Vec<EmpireSpecies>, ProjectionError> {
    let owned: HashSet<u32> = read::ids(node, keys::OWNED_PLANETS, src)
        .into_iter()
        .collect();
    let founder = reference(node, keys::FOUNDER_SPECIES_REF, src)
        .filter(|&id| species_row(doc, id).is_some());
    let mut held: BTreeMap<u32, u32> = founder.into_iter().map(|id| (id, 0)).collect();
    for ((species, home), pops) in homes(doc)? {
        if owned.contains(&home) {
            *held.entry(species).or_default() += pops;
        }
    }
    let bases = bases(&base_rows(doc)?);
    let mut species: Vec<EmpireSpecies> = held
        .into_iter()
        .map(|(id, pops)| {
            let row = species_row(doc, id);
            let row = row.as_ref();
            let traits = row.map_or_else(Vec::new, |(node, src)| species_traits(node, src));
            let base = Some(first_base(&bases, id)).filter(|&base| base != id);
            let before = base.and_then(|base| species_row(doc, base));
            let (gained, lost) = before.map_or_else(Default::default, |(node, src)| {
                difference(&traits, &species_traits(&node, src))
            });
            EmpireSpecies {
                id,
                name: row.map_or_else(NameTemplate::default, |(node, src)| read::name(node, src)),
                pops,
                founder: founder == Some(id),
                base: base.map(|id| SpeciesBase {
                    id,
                    name: species_name(doc, id),
                }),
                traits,
                gained,
                lost,
                face: None,
                look: row.map_or_else(SpeciesLook::default, |(node, src)| look(id, node, src)),
            }
        })
        .collect();
    species.sort_by_key(|each| (!each.founder, Reverse(each.pops)));
    Ok(species)
}

/// The traits a species with `own` has and the one it was made from, with `before`, doesn't, then
/// those that one has and it doesn't.
fn difference(own: &[String], before: &[String]) -> (Vec<String>, Vec<String>) {
    let without = |some: &[String], others: &[String]| -> Vec<String> {
        let kept = some.iter().filter(|each| !others.contains(each));
        kept.cloned().collect()
    };
    (without(own, before), without(before, own))
}

/// The pops of each species in each home, `(species, home)`: a colony in a 4.x save, whose
/// groups have a `size`, and a planet in an older one, where each pop is a row. A colony's
/// `species_information` is no guide, because one that lost its pops keeps it.
fn homes(doc: &Document) -> Result<HashMap<(u32, u32), u32>, ProjectionError> {
    let mut homes = HashMap::new();
    for section in [keys::POP_GROUPS, keys::POP] {
        each_row(doc, section, |_, node, src| {
            let (key, pops) = match node.find(keys::KEY, src) {
                Some(key) => (key, read::scalar_u32(node, keys::SIZE, src).unwrap_or(0)),
                None => (node, 1),
            };
            let species = reference(key, keys::SPECIES, src);
            let home = reference(node, keys::PLANET, src);
            if let (Some(species), Some(home), 1..) = (species, home, pops) {
                *homes.entry((species, home)).or_default() += pops;
            }
        })?;
    }
    Ok(homes)
}

/// The country that lists each home in its `owned_planets`. A planet's own `owner` would miss
/// the colonies aboard arkships.
fn owners(doc: &Document) -> Result<HashMap<u32, u32>, ProjectionError> {
    let mut owners = HashMap::new();
    each_row(doc, keys::COUNTRY, |country, node, src| {
        for home in read::ids(node, keys::OWNED_PLANETS, src) {
            owners.insert(home, country);
        }
    })?;
    Ok(owners)
}

/// Call `read` with the id, node and bytes of each living row of `section` as it now stands, one
/// parsed row at a time, because the countries of a late save are large.
fn each_row(
    doc: &Document,
    section: &'static str,
    mut read: impl FnMut(u32, &Node, &[u8]),
) -> Result<(), ProjectionError> {
    for entity in doc.index().entities(section) {
        let anchor = Anchor::Original(entity.stmt);
        let current = read::current_entity(doc, section, entity.id, anchor)?;
        if let (Some((node, src)), Ok(id)) = (current, u32::try_from(entity.id)) {
            read(id, &node, src);
        }
    }
    Ok(())
}

/// The rows of the species that may name one they were made from.
fn base_rows(doc: &Document) -> Result<Vec<Row<'_>>, ProjectionError> {
    rows_containing(doc, EntityKind::Species.into(), keys::BASE_REF.as_bytes())
}

/// The species each of `rows` was made from, those made from none left out.
fn bases(rows: &[Row<'_>]) -> HashMap<u32, u32> {
    rows.iter()
        .filter_map(|row| Some((row.id, reference(&row.node, keys::BASE_REF, row.src)?)))
        .filter(|&(_, base)| base != NOBODY)
        .collect()
}

/// The species the family of species `id` comes from, itself when it is that one, and every other
/// species of the family the save holds, by id and without its pops.
fn family(doc: &Document, id: u32) -> Result<(u32, Vec<SpeciesRelative>), ProjectionError> {
    let rows = base_rows(doc)?;
    let bases = bases(&rows);
    let base = first_base(&bases, id);
    let base_row = species_row(doc, base);
    let before = base_row.as_ref().map(|(row, src)| species_traits(row, src));
    let relative = |id: u32, node: &Node, src: &[u8]| {
        let made_from = before.as_deref().filter(|_| id != base);
        let (gained, lost) = made_from.map_or_else(Default::default, |before| {
            difference(&species_traits(node, src), before)
        });
        SpeciesRelative {
            id,
            name: read::name(node, src),
            pops: 0,
            gained,
            lost,
        }
    };
    let mut family: BTreeMap<u32, SpeciesRelative> = rows
        .iter()
        .filter(|row| row.id != id && first_base(&bases, row.id) == base)
        .map(|row| (row.id, relative(row.id, &row.node, row.src)))
        .collect();
    if let Some((node, src)) = base_row.as_ref().filter(|_| base != id) {
        family
            .entry(base)
            .or_insert_with(|| relative(base, node, src));
    }
    Ok((base, family.into_values().collect()))
}

/// The species reached from `id` through each `base_ref` in turn. A 4.4 save has a species that
/// is its own base, so a ring of them ends at its lowest id.
fn first_base(bases: &HashMap<u32, u32>, id: u32) -> u32 {
    let mut passed = vec![id];
    let mut at = id;
    while let Some(&base) = bases.get(&at) {
        if let Some(from) = passed.iter().position(|&species| species == base) {
            return passed[from..].iter().copied().min().unwrap_or(base);
        }
        passed.push(base);
        at = base;
    }
    at
}
