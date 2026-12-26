//! Reading a save's `country` entities, and the system each one's capital colony sits in.

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::{Row, row, row_at, statements};
use crate::format::save::galaxy::bodies::head_values;
use crate::format::save::read::colony::stands;
use crate::keys;
use crate::projections::galaxy::{CountryNode, Skipped};
use crate::projections::read::{self, RawCountry};
use crate::validate::links::Table;
use crate::validate::unread;

/// The countries with a `name`, and the `capital` colony of each, for [`colony_systems`].
pub(super) fn extract(raw: Vec<RawCountry>) -> (Vec<CountryNode>, HashMap<u32, u32>) {
    let mut countries = Vec::new();
    let mut capitals = HashMap::new();
    for country in raw {
        if let (Some(_), Some(capital)) = (&country.name, country.capital) {
            capitals.insert(country.id, capital);
        }
        countries.extend(node(country));
    }
    (countries, capitals)
}

/// Replace the country `raw` was read from with what it now reads and `capital_system`,
/// keeping the system count, which other sections give it.
pub(super) fn refresh(countries: &mut [CountryNode], raw: RawCountry, capital_system: Option<u32>) {
    let Some(country) = countries.iter_mut().find(|c| c.id == raw.id) else {
        return;
    };
    let Some(refreshed) = node(raw) else {
        return;
    };
    *country = CountryNode {
        capital_system,
        system_count: country.system_count,
        ..refreshed
    };
}

/// The country `raw` projects to; `None` when it has no `name`.
fn node(raw: RawCountry) -> Option<CountryNode> {
    let name = raw.name?;
    Some(CountryNode {
        id: raw.id,
        name_key: name.stand_in(),
        name,
        country_type: raw.country_type,
        capital_system: None,
        colony_count: raw.colony_count,
        system_count: 0,
        colors: raw.colors,
        border_color: raw.border_color,
        fill_color: raw.fill_color,
        use_map_color: raw.use_map_color,
        painted_border: raw.painted.0,
        painted_fill: raw.painted.1,
        has_map_colors: Some(raw.has_map_colors),
        flag_icon: raw.flag_icon,
        flag_background: raw.flag_background,
        preftl_age: raw.preftl_age,
        nomadic: raw.nomadic.then_some(true),
        graphical_culture: raw.graphical_culture,
        flags: raw.flags,
    })
}

/// The system of the capital `capital`, which stood in `was` when the country was last read:
/// the one whose `colonies` list it, or else the one of the planet its `carrier` names; `None`
/// for a colony the save no longer holds or one on an arkship. Only a colony without a
/// `carrier` is looked for among all planets.
pub(super) fn capital_system(
    doc: &Document,
    capital: Option<u32>,
    was: Option<u32>,
    skipped: &mut Skipped,
) -> Option<u32> {
    let capital = capital?;
    let mut entry = |kind: EntityKind, id| skipped.keep(row(doc, kind.into(), id)).flatten();
    let holds =
        |system: &Row| read::ids(&system.node, keys::COLONIES, system.src).contains(&capital);
    if let Some(was) = was
        && entry(EntityKind::System, was).is_some_and(|system| holds(&system))
    {
        return Some(was);
    }
    if doc.index().section(keys::COLONY).is_some() {
        let colony = entry(EntityKind::Colony, capital)?;
        if let Some(carrier) = colony.node.find(keys::CARRIER, colony.src) {
            let planet = read::scalar_u32(carrier, keys::REFERENCE, colony.src)
                .filter(|_| read::scalar(carrier, keys::TYPE, colony.src) == Some(keys::PLANET))?;
            let planet = entry(EntityKind::Planet, planet)?;
            return read::origin(&planet.node, planet.src);
        }
    }
    let wanted = std::iter::once(capital).collect();
    colony_systems(doc, &wanted, skipped).get(&capital).copied()
}

/// The system each wanted capital sits in, from `planets.planet` as it now stands and its
/// `coordinate.origin`. A country's `capital` names a planet's `colony` id in a save that
/// writes `colony` on its planets, and the planet's own id in one that writes none, so
/// the planets are read both ways and the `colony` reading is used whenever any planet
/// carries the key.
pub(super) fn colony_systems(
    doc: &Document,
    wanted: &HashSet<u32>,
    skipped: &mut Skipped,
) -> HashMap<u32, u32> {
    let mut by_colony = HashMap::new();
    let mut by_planet = HashMap::new();
    if wanted.is_empty() {
        return by_colony;
    }
    let table = Table::Planet;
    let mut colonies_written = false;
    for (id, anchor) in skipped.keep(statements(doc, table)).unwrap_or_default() {
        let Ok(bytes) = doc.current(anchor) else {
            continue;
        };
        let colony = colony_id(bytes);
        colonies_written |= colony.is_some();
        let colony = colony.filter(|&colony| wanted.contains(&colony) && stands(doc, colony));
        let planet = Some(id).filter(|id| wanted.contains(id));
        if colony.is_none() && planet.is_none() {
            continue;
        }
        let read = row_at(doc, table, id, anchor);
        let stands_in = match read {
            Ok(_) => BTreeSet::new(),
            Err(_) => unread::ids_after(
                unread::block(bytes, keys::COORDINATE).unwrap_or_default(),
                keys::ORIGIN,
            ),
        };
        let row = skipped.keep_in(&Vec::from_iter(stands_in), read).flatten();
        let Some(origin) = row.and_then(|row| read::origin(&row.node, row.src)) else {
            continue;
        };
        if let Some(colony) = colony {
            by_colony.insert(colony, origin);
        }
        if let Some(planet) = planet {
            by_planet.insert(planet, origin);
        }
    }
    if colonies_written {
        by_colony
    } else {
        by_planet
    }
}

/// A planet's own `colony` id read from its bytes, so that the planets table (a quarter
/// of the file) is only parsed for the few planets that are a capital. Only a planet
/// whose bytes hold `colony=` as a key of its own is lexed, which the game writes with no
/// spaces; a colonised one writes it first, so lexing stops there.
fn colony_id(bytes: &[u8]) -> Option<u32> {
    let key = format!("{}=", keys::COLONY);
    let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    memchr::memmem::find_iter(bytes, key.as_bytes())
        .find(|&at| at == 0 || !ident(bytes[at - 1]))?;
    let [colony] = head_values(bytes, [keys::COLONY]);
    std::str::from_utf8(colony?).ok()?.parse().ok()
}
