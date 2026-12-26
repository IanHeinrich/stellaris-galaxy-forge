//! The readers every projection shares: one per shape the save writes.
//!
//! A reader takes a parsed [`Node`] and the source bytes it spans, never text of its own;
//! the entity readers ([`countries`], [`stations`]) walk a whole table so that the field
//! extraction for an entity kind exists once.

use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use crate::cst::{self, Node};
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::{Row, each_row, row};
use crate::format::save::entity_at;
use crate::keys;
use crate::overlay::Anchor;
use crate::projections::galaxy::{FlagRef, ProjectionError, Skipped};
use crate::projections::name::NameTemplate;
use crate::scan::{Entity, Section, Value};
use crate::validate::links::Table;
use crate::views::{Flag, FlagValue};

/// Whether the `timed_modifier` item `item` never runs out: the game keeps any negative
/// `days` for ever, not only the `-1` it writes.
pub(crate) fn permanent(item: &Node, src: &[u8]) -> bool {
    scalar(item, keys::DAYS, src)
        .and_then(|days| days.parse::<i64>().ok())
        .is_some_and(|days| days < 0)
}

/// The scalar value of `node.<key>`.
pub(crate) fn scalar<'a>(node: &Node, key: &str, src: &'a [u8]) -> Option<&'a str> {
    node.find(key, src)?.scalar_str(src)
}

pub(crate) fn scalar_u32(node: &Node, key: &str, src: &[u8]) -> Option<u32> {
    scalar(node, key, src)?.parse().ok()
}

pub(crate) fn scalar_f64(node: &Node, key: &str, src: &[u8]) -> Option<f64> {
    scalar(node, key, src)?.parse().ok()
}

/// The scalar value of `node.<key>` as an owned string, empty when it is missing.
pub(crate) fn text(node: &Node, key: &str, src: &[u8]) -> String {
    scalar(node, key, src).unwrap_or_default().to_owned()
}

/// A number the caller cannot do without, with the reason it could not be read.
pub(crate) fn required<T: FromStr>(node: &Node, key: &str, src: &[u8]) -> Result<T, String> {
    let text = scalar(node, key, src).ok_or_else(|| format!("missing {key}"))?;
    text.parse().map_err(|_| format!("{key} is not a number"))
}

/// [`required`] for a number that stands for a place or a distance: `nan` and `inf` are none.
pub(crate) fn number(node: &Node, key: &str, src: &[u8]) -> Result<f64, String> {
    let number: f64 = required(node, key, src)?;
    match number.is_finite() {
        true => Ok(number),
        false => Err(format!("{key} is not a number")),
    }
}

/// The scalar items of the list block `node.<key>`, skipping anything that is not a `u32`.
pub(crate) fn ids(node: &Node, key: &str, src: &[u8]) -> Vec<u32> {
    let Some(list) = node.find(key, src) else {
        return Vec::new();
    };
    list.children()
        .iter()
        .filter(|c| c.key.is_none())
        .filter_map(|c| c.scalar_str(src)?.parse().ok())
        .collect()
}

/// The fleets the country `node` lists in its `fleets_manager.owned_fleets`.
pub(crate) fn owned_fleets(node: &Node, src: &[u8]) -> Vec<u32> {
    node.find(keys::FLEETS_MANAGER, src)
        .and_then(|manager| manager.find(keys::OWNED_FLEETS, src))
        .map(Node::children)
        .into_iter()
        .flatten()
        .filter_map(|entry| scalar_u32(entry, keys::FLEET, src))
        .collect()
}

/// Whether the entity `node` has the flag `flag` in its `flags` block.
pub(crate) fn has_flag(node: &Node, src: &[u8], flag: &str) -> bool {
    node.find(keys::FLAGS, src)
        .is_some_and(|flags| flags.find(flag, src).is_some())
}

/// The flags the entity `node`'s `flags` block sets, in file order.
pub(crate) fn flags<'a>(node: &'a Node, src: &'a [u8]) -> impl Iterator<Item = &'a str> {
    node.find(keys::FLAGS, src)
        .into_iter()
        .flat_map(|flags| flags.children())
        .filter_map(|flag| flag.key_str(src))
}

/// The flags of the entity `node`'s `flags` block with their values: see [`flag_list`].
pub(crate) fn entity_flags(node: &Node, src: &[u8]) -> Vec<Flag> {
    node.find(keys::FLAGS, src)
        .map(|block| flag_list(block, src))
        .unwrap_or_default()
}

/// The flags `block`, a `flags` block, holds, in file order: each name once, with the value
/// of its first line.
pub(crate) fn flag_list(block: &Node, src: &[u8]) -> Vec<Flag> {
    let mut flags = Vec::new();
    let mut seen = HashSet::new();
    for line in block.children() {
        let Some(name) = line.key_str(src) else {
            continue;
        };
        if !seen.insert(name) {
            continue;
        }
        flags.push(Flag {
            name: name.to_owned(),
            value: flag_value(line, src),
        });
    }
    flags
}

/// The value of one line of a `flags` block: `name=<date>`, a timer,
/// `name={ flag_date=<date> flag_days=<days> }`, or else the value's text as written.
pub(crate) fn flag_value(line: &Node, src: &[u8]) -> FlagValue {
    let read = || match line.scalar_str(src) {
        Some(date) => Some(FlagValue::Plain {
            date: date.parse().ok()?,
        }),
        None if line.children().len() == 2 => Some(FlagValue::Timed {
            date: scalar(line, keys::FLAG_DATE, src)?.parse().ok()?,
            days: scalar(line, keys::FLAG_DAYS, src)?.parse().ok()?,
        }),
        None => None,
    };
    read().unwrap_or_else(|| FlagValue::Other {
        text: String::from_utf8_lossy(line.value_span().slice(src)).into_owned(),
    })
}

/// The items of the entity `node`'s `timed_modifier.items`, in file order.
pub(crate) fn timed_items<'a>(node: &'a Node, src: &'a [u8]) -> impl Iterator<Item = &'a Node> {
    node.find(keys::TIMED_MODIFIER, src)
        .and_then(|block| block.find(keys::ITEMS, src))
        .into_iter()
        .flat_map(|items| items.children())
}

/// The `name=` block as a template, empty when the entity has none.
pub(crate) fn name(node: &Node, src: &[u8]) -> NameTemplate {
    node.find(keys::NAME, src)
        .map(|n| NameTemplate::parse(n, src))
        .unwrap_or_default()
}

/// `name.key`, or a scalar `name`, or empty.
pub(crate) fn name_key(node: &Node, src: &[u8]) -> String {
    node.find(keys::NAME, src)
        .and_then(|name| match name.find(keys::KEY, src) {
            Some(key) => key.text(src),
            None => name.text(src),
        })
        .unwrap_or_default()
        .into_owned()
}

/// `coordinate.x` and `coordinate.y`.
pub(crate) fn coordinate(node: &Node, src: &[u8]) -> Result<(f64, f64), String> {
    let coord = node
        .find(keys::COORDINATE, src)
        .ok_or_else(|| format!("missing {}", keys::COORDINATE))?;
    let axis = |key: &str| -> Result<f64, String> {
        scalar(coord, key, src)
            .ok_or_else(|| format!("missing {}.{key}", keys::COORDINATE))?
            .parse()
            .ok()
            .filter(|axis: &f64| axis.is_finite())
            .ok_or_else(|| format!("{}.{key} is not a number", keys::COORDINATE))
    };
    Ok((axis(keys::X)?, axis(keys::Y)?))
}

/// `coordinate.origin`: the system an entity sits in.
pub(crate) fn origin(node: &Node, src: &[u8]) -> Option<u32> {
    scalar_u32(node.find(keys::COORDINATE, src)?, keys::ORIGIN, src)
}

/// The values of a slot-keyed block (`modules={ 0=shipyard 1=anchorage }`), in save order.
pub(crate) fn slot_values(node: &Node, key: &str, src: &[u8]) -> Vec<String> {
    node.find(key, src)
        .map(|block| {
            block
                .children()
                .iter()
                .filter_map(|slot| Some(slot.scalar_str(src)?.to_owned()))
                .collect()
        })
        .unwrap_or_default()
}

/// The parsed `<id>=` node of an entity; `None` for tombstones (`<id>=none`).
pub(crate) fn entity_node(
    entity: &Entity,
    src: &[u8],
    section: &'static str,
) -> Result<Option<Node>, ProjectionError> {
    if !matches!(entity.value, Value::Block { .. }) {
        return Ok(None);
    }
    let root = cst::parse(entity.stmt.slice(src), entity.stmt.start).map_err(|source| {
        ProjectionError::Entity {
            section,
            id: entity.id,
            source,
        }
    })?;
    root.into_first_child()
        .map(Some)
        .ok_or_else(|| ProjectionError::EntityField {
            section,
            id: entity.id,
            reason: "empty entity".to_owned(),
        })
}

/// An entity's `<id>=` node parsed from the bytes now standing for it, which an op may
/// have rewritten or written, with those bytes; `None` for a tombstone.
pub(crate) fn current_entity<'d>(
    doc: &'d Document,
    section: &'static str,
    id: u64,
    anchor: Anchor,
) -> Result<Option<(Node, &'d [u8])>, ProjectionError> {
    entity_at(doc, anchor).map_err(|source| ProjectionError::Entity {
        section,
        id,
        source,
    })
}

/// A top-level block section parsed so the root's children are its statements.
pub(crate) fn section_node(
    name: &'static str,
    section: &Section,
    src: &[u8],
) -> Result<Node, ProjectionError> {
    let Value::Block { open, close } = section.value else {
        return Err(ProjectionError::SectionField {
            section: name,
            reason: "expected a block".to_owned(),
        });
    };
    cst::parse(&src[open + 1..close], open + 1).map_err(|source| ProjectionError::Section {
        section: name,
        source,
    })
}

/// What the projections read off one `country` entity.
pub(crate) struct RawCountry {
    pub id: u32,
    /// `None` when the entity has no `name`.
    pub name: Option<NameTemplate>,
    pub country_type: String,
    /// The `capital` colony.
    pub capital: Option<u32>,
    /// How many colonies `owned_planets` lists.
    pub colony_count: u32,
    /// `flag.colors`, with the `"null"` placeholders removed.
    pub colors: Vec<String>,
    /// `flag.colors[4]`, the map border colour, read only under `flag.use_map_color=yes`.
    pub border_color: Option<String>,
    /// `flag.colors[5]`, the map fill colour, read only under `flag.use_map_color=yes`.
    pub fill_color: Option<String>,
    /// Whether `flag.use_map_color=yes`.
    pub use_map_color: bool,
    /// The border and fill the game paints the territory in; see [`painted`].
    pub painted: (Option<String>, Option<String>),
    /// Whether `flag.colors` holds the map border and fill slots (4.5).
    pub has_map_colors: bool,
    pub flag_icon: Option<FlagRef>,
    pub flag_background: Option<FlagRef>,
    /// `preftl_age`, set on a primitive.
    pub preftl_age: Option<String>,
    /// Whether `is_nomadic=yes`.
    pub nomadic: bool,
    /// The `flags` map.
    pub flags: Vec<Flag>,
    /// The fleets of `fleets_manager.owned_fleets`.
    pub owned_fleets: Vec<u32>,
    pub graphical_culture: Option<String>,
}

/// Every `country` entity as it now stands, in file order.
pub(crate) fn countries(doc: &Document, skipped: &mut Skipped) -> Vec<RawCountry> {
    let mut countries = Vec::new();
    each_row(doc, EntityKind::Country.into(), skipped, |row, _| {
        countries.push(country(row.id, &row.node, row.src));
    });
    countries
}

/// Where `flag.colors` keeps the map border and fill (4.5): after the four flag colours.
const MAP_BORDER_SLOT: usize = 4;
const MAP_FILL_SLOT: usize = 5;

/// The border and fill the map paints a territory in, from every `flag.colors` entry: the
/// map slots under `flag.use_map_color=yes`, and where one is `"null"` or not chosen, the
/// first two named flag colours, either standing in for the other when it is the only one.
fn painted(entries: &[&str], use_map_color: bool) -> (Option<String>, Option<String>) {
    let named: Vec<&str> = entries.iter().copied().filter(|&s| s != "null").collect();
    let map_slot = |slot: usize| {
        entries
            .get(slot)
            .copied()
            .filter(|&s| use_map_color && s != "null")
    };
    let (first, second) = (named.first().copied(), named.get(1).copied());
    let border = map_slot(MAP_BORDER_SLOT).or(first).or(second);
    let fill = map_slot(MAP_FILL_SLOT).or(second).or(first);
    (border.map(str::to_owned), fill.map(str::to_owned))
}

/// What the projections read off one `country` entity, `node` being its `<id>=` node.
pub(crate) fn country(id: u32, node: &Node, src: &[u8]) -> RawCountry {
    let flag = node.find(keys::FLAG, src);
    let entries: Vec<&str> = flag
        .and_then(|f| f.find(keys::COLORS, src))
        .map(|list| {
            list.children()
                .iter()
                .filter(|c| c.key.is_none())
                .filter_map(|c| c.scalar_str(src))
                .collect()
        })
        .unwrap_or_default();
    let named = |s: &str| s != "null";
    let colors = entries
        .iter()
        .copied()
        .filter(|&s| named(s))
        .map(str::to_owned)
        .collect();
    let use_map_color = flag.and_then(|f| scalar(f, keys::USE_MAP_COLOR, src)) == Some("yes");
    let map_color = |slot: usize| {
        if !use_map_color {
            return None;
        }
        entries
            .get(slot)
            .copied()
            .filter(|&s| named(s))
            .map(str::to_owned)
    };
    let layer = |key: &str| {
        let layer = flag?.find(key, src)?;
        Some(FlagRef {
            category: scalar(layer, keys::CATEGORY, src)?.to_owned(),
            file: scalar(layer, keys::FILE, src)?.to_owned(),
        })
    };
    let owned_fleets = owned_fleets(node, src);
    let flags = entity_flags(node, src);
    RawCountry {
        id,
        name: node
            .find(keys::NAME, src)
            .map(|n| NameTemplate::parse(n, src)),
        country_type: text(node, keys::TYPE, src),
        capital: scalar_u32(node, keys::CAPITAL, src),
        colony_count: u32::try_from(ids(node, keys::OWNED_PLANETS, src).len()).unwrap_or(u32::MAX),
        colors,
        border_color: map_color(MAP_BORDER_SLOT),
        fill_color: map_color(MAP_FILL_SLOT),
        painted: painted(&entries, use_map_color),
        has_map_colors: entries.len() > MAP_FILL_SLOT,
        use_map_color,
        flag_icon: layer(keys::ICON),
        flag_background: layer(keys::BACKGROUND),
        preftl_age: scalar(node, keys::PREFTL_AGE, src).map(str::to_owned),
        nomadic: scalar(node, keys::IS_NOMADIC, src) == Some("yes"),
        flags,
        owned_fleets,
        graphical_culture: scalar(node, keys::GRAPHICAL_CULTURE, src).map(str::to_owned),
    }
}

/// What the projections read off one `starbase_mgr.starbases` entry.
pub(crate) struct RawStation {
    pub level: String,
    /// The `type` key: `starbase_outpost`, `swaystation_research` …; empty when absent.
    pub kind: String,
    /// The `station` ship.
    pub ship: Option<u32>,
    /// Module and building keys in save order.
    pub modules: Vec<String>,
    pub buildings: Vec<String>,
}

/// Starbase id → its entry as it now stands, from `starbase_mgr.starbases`.
pub(crate) fn stations(doc: &Document, skipped: &mut Skipped) -> HashMap<u32, RawStation> {
    let mut stations = HashMap::new();
    each_row(doc, EntityKind::Starbase.into(), skipped, |row, _| {
        stations.insert(row.id, raw_station(&row));
    });
    stations
}

/// Starbase `id`'s entry as it now stands; `None` when the save holds no such starbase.
pub(crate) fn station(doc: &Document, id: u32) -> Result<Option<RawStation>, ProjectionError> {
    let row = row(doc, Table::Starbase, id)?;
    Ok(row.as_ref().map(raw_station))
}

fn raw_station(Row { node, src, .. }: &Row<'_>) -> RawStation {
    RawStation {
        level: text(node, keys::LEVEL, src),
        kind: text(node, keys::TYPE, src),
        ship: scalar_u32(node, keys::STATION, src),
        modules: slot_values(node, keys::MODULES, src),
        buildings: slot_values(node, keys::BUILDINGS, src),
    }
}
