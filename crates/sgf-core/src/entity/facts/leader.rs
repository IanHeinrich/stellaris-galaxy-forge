//! What a save keeps of a leader, and the list of an empire's leaders built from it.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use crate::cst::Node;
use crate::date::{GameDate, YEAR_DAYS};
use crate::document::Document;
use crate::entity::facts::species::{species_row, species_traits};
use crate::entity::facts::{other, reference};
use crate::entity::views::{EntityAddr, EntityKind};
use crate::format::save::read::dates::today;
use crate::format::save::read::table_rows::{Found, live};
use crate::keys;
use crate::ops::rules::shown_name;
use crate::projections::galaxy::LocalisedNames;
use crate::projections::name::NameTemplate;
use crate::projections::read;
use crate::validate::links::Table;
use crate::views::leaders::{LeaderDesign, LeaderEmpire, LeaderPosting, LeaderView};

pub(crate) const ENVOY: &str = "envoy";
pub(crate) const PLANET: &str = "planet";
pub(crate) const SHIP: &str = "ship";

/// Whether the leader `node` has died; the game keeps some with the date they did.
pub(crate) fn died(node: &Node, src: &[u8]) -> bool {
    node.find(keys::DEATH_DATE, src).is_some()
}

/// The leader `node`'s name, empty when it has none.
pub(crate) fn leader_name(node: &Node, src: &[u8]) -> NameTemplate {
    let Some(names) = node.find(keys::NAME, src) else {
        return NameTemplate::default();
    };
    let part = |key| names.find(key, src).map(|n| NameTemplate::parse(n, src));
    if let Some(full) = part(keys::FULL_NAMES) {
        return full;
    }
    match (part(keys::FIRST_NAME), part(keys::SECOND_NAME)) {
        (Some(first), Some(second)) => NameTemplate::two_part(first, second),
        (Some(only), None) | (None, Some(only)) => only,
        (None, None) => NameTemplate::parse(names, src),
    }
}

/// The `full_names` a rename of the leader `node` writes: its own, and that of the copy its
/// `design` has of the name. The error is the first name written in another shape, as a 3.4
/// save writes a `first_name`, or the leader itself when it has no name.
pub(crate) fn full_names<'n>(node: &'n Node, src: &[u8]) -> Result<Vec<&'n Node>, &'n Node> {
    let own = node.find(keys::NAME, src).ok_or(node)?;
    let copy = node
        .find(keys::DESIGN, src)
        .and_then(|design| design.find(keys::NAME, src));
    std::iter::once(own)
        .chain(copy)
        .map(|name| name.find(keys::FULL_NAMES, src).ok_or(name))
        .collect()
}

/// The years a leader dated `since` has aged by `today`, having not aged for `frozen` days.
/// Part of a year rounds down on either side of 0: in 4.6.2, 3600 frozen days and a `date` 717
/// days back take 9 years off the age.
pub(crate) fn years_aged(today: GameDate, since: GameDate, frozen: i64) -> i64 {
    today
        .days_since(since)
        .saturating_sub(frozen)
        .div_euclid(YEAR_DAYS)
}

/// The leader `node`'s age today: the `age` it had on its `date` and the years it aged since.
fn real_age(node: &Node, src: &[u8], today: Option<GameDate>) -> i64 {
    let number = |key| -> i64 {
        read::scalar(node, key, src)
            .and_then(|number| number.parse().ok())
            .unwrap_or_default()
    };
    let stored = number(keys::AGE);
    let since = date(node, keys::DATE, src);
    match (today, since) {
        (Some(today), Some(since)) => {
            stored.saturating_add(years_aged(today, since, number(keys::DAYS_FROZEN)))
        }
        _ => stored,
    }
}

pub(crate) fn date(node: &Node, key: &str, src: &[u8]) -> Option<GameDate> {
    read::scalar(node, key, src)?.parse().ok()
}

pub(crate) fn owned_text(node: &Node, key: &str, src: &[u8]) -> Option<String> {
    read::scalar(node, key, src).map(str::to_owned)
}

/// The leader's `traits` lines, or in a 3.x save without them the ones its `roles` hold for
/// the class it has.
fn traits(node: &Node, class: &str, src: &[u8]) -> Vec<String> {
    let role = || node.find(keys::ROLES, src)?.find(class, src);
    let (holder, key) = match role() {
        Some(role) => (role, keys::TRAIT),
        None => (node, keys::TRAITS),
    };
    holder
        .find_all(key, src)
        .filter_map(|line| Some(line.scalar_str(src)?.to_owned()))
        .collect()
}

/// The trait picks waiting for the player: the offer on the table and those behind it.
fn trait_picks(node: &Node, src: &[u8]) -> u32 {
    let offered = node.find(keys::AVAILABLE_TRAIT, src).is_some();
    let queued = read::scalar_u32(node, keys::AVAILABLE_TRAIT_SELECTIONS, src).unwrap_or_default();
    queued.saturating_add(offered.into())
}

fn design(node: &Node, src: &[u8]) -> Option<LeaderDesign> {
    let design = node.find(keys::DESIGN, src)?;
    let index = |key| read::scalar_u32(design, key, src);
    Some(LeaderDesign {
        portrait: owned_text(design, keys::PORTRAIT, src)?,
        texture: index(keys::TEXTURE),
        attachment: index(keys::ATTACHMENT).or_else(|| index(keys::HAIR)),
        clothes: index(keys::CLOTHES),
    })
}

/// The type of the council seat the leader's `council_location` names.
fn council_seat(doc: &Document, node: &Node, src: &[u8]) -> Option<String> {
    let id = reference(node.find(keys::COUNCIL_LOCATION, src)?, keys::ID, src)?;
    let seat = row(doc, Table::CouncilPosition, id)?;
    owned_text(&seat.node, keys::TYPE, seat.src)
}

fn posting(doc: &Document, node: &Node, src: &[u8]) -> Option<LeaderPosting> {
    let location = node.find(keys::LOCATION, src)?;
    let kind = owned_text(location, keys::TYPE, src)?;
    let id = reference(location, keys::ID, src);
    // In a 4.x save, the only one with colonies, a leader posted to a planet names its colony.
    if kind == PLANET && doc.index().section(keys::COLONY).is_some() {
        let (kind, id) = id.and_then(|id| carrier(doc, id)).unzip();
        return Some(posted(doc, kind.unwrap_or_else(|| PLANET.to_owned()), id));
    }
    Some(posted(doc, kind, id))
}

/// What colony `id` stands on: a `planet` or, for an arkship's, a `ship`, and its id. `None` when
/// the save does not hold the colony or what carries it.
pub(crate) fn carrier(doc: &Document, id: u32) -> Option<(String, u32)> {
    let (colony, src) = other(doc, EntityAddr::new(EntityKind::Colony, id))?;
    let carrier = colony.find(keys::CARRIER, src)?;
    let kind = owned_text(carrier, keys::TYPE, src)?;
    let id = reference(carrier, keys::REFERENCE, src)?;
    let of = match kind.as_str() {
        PLANET => EntityKind::Planet,
        SHIP => EntityKind::Ship,
        _ => return None,
    };
    other(doc, EntityAddr::new(of, id))?;
    Some((kind, id))
}

/// The posting to entity `id` of the table `kind` names, with its name where it has one.
fn posted(doc: &Document, kind: String, id: Option<u32>) -> LeaderPosting {
    let named = |of: EntityKind| {
        let (node, src) = other(doc, EntityAddr::new(of, id?))?;
        Some(read::name(&node, src))
    };
    let name = match kind.as_str() {
        SHIP => named(EntityKind::Ship),
        PLANET => named(EntityKind::Planet),
        "empire" => named(EntityKind::Country),
        "army" => id
            .and_then(|id| row(doc, Table::Army, id))
            .map(|army| read::name(&army.node, army.src)),
        _ => None,
    };
    LeaderPosting { kind, id, name }
}

/// The living row `id` of `table`; `None` for one that will not parse too.
pub(crate) fn row(doc: &Document, table: Table, id: u32) -> Option<Found<'_>> {
    live(doc, table, id).ok().flatten()
}

/// The living leaders the country `node` lists in its `owned_leaders`: its ruler, its
/// council, the rest and its envoys, each by level from the highest and then by the name
/// `names` gives. The `country` of a leader is no guide, since a candidate for hire has it.
pub(crate) fn of_country(
    doc: &Document,
    names: &LocalisedNames,
    node: &Node,
    src: &[u8],
) -> Vec<LeaderView> {
    let ruler = reference(node, keys::RULER, src);
    let heir = node
        .find(keys::GOVERNMENT, src)
        .and_then(|government| reference(government, keys::HEIR, src));
    let today = today(doc).ok();
    let mut leaders: Vec<LeaderView> = read::ids(node, keys::OWNED_LEADERS, src)
        .into_iter()
        .filter_map(|id| {
            let found = row(doc, Table::Leader, id).filter(|l| !died(&l.node, l.src))?;
            Some(LeaderView {
                ruler: ruler == Some(id),
                heir: heir == Some(id),
                ..view(doc, id, &found.node, found.src, today)
            })
        })
        .collect();
    leaders.sort_by_cached_key(|leader| {
        let group = match leader {
            LeaderView { ruler: true, .. } => 0,
            LeaderView {
                council_seat: Some(_),
                ..
            } => 1,
            LeaderView { class, .. } if class == ENVOY => 3,
            _ => 2,
        };
        let name = shown_name(names, &leader.name);
        (group, Reverse(leader.level), name, leader.id)
    });
    leaders
}

/// What `leaders`, those of the country `node`, dress by beside their own entities.
pub(crate) fn empire(
    doc: &Document,
    node: &Node,
    src: &[u8],
    leaders: &[LeaderView],
) -> LeaderEmpire {
    let government = node.find(keys::GOVERNMENT, src);
    let text = |key| owned_text(government?, key, src);
    let species: BTreeSet<u32> = leaders.iter().filter_map(|leader| leader.species).collect();
    let class = |&id: &u32| {
        let (species, src) = species_row(doc, id)?;
        Some((id, owned_text(&species, keys::CLASS, src)?))
    };
    let traits = |&id: &u32| {
        let (species, src) = species_row(doc, id)?;
        Some((id, species_traits(&species, src)))
    };
    LeaderEmpire {
        government: text(keys::TYPE),
        authority: text(keys::AUTHORITY),
        species_classes: species.iter().filter_map(class).collect(),
        species_traits: species.iter().filter_map(traits).collect(),
    }
}

/// The `leader_flags` of a leader without the line.
pub(crate) const DEFAULT_FLAGS: u32 = 448;
/// The bit of `leader_flags` for a leader who never dies of old age.
pub(crate) const IMMORTAL: u32 = 2;

/// Leader `id`, whose entity is `node`, whatever office its country gives it.
pub(crate) fn view(
    doc: &Document,
    id: u32,
    node: &Node,
    src: &[u8],
    today: Option<GameDate>,
) -> LeaderView {
    let class = read::text(node, keys::CLASS, src);
    LeaderView {
        id,
        name: leader_name(node, src),
        renamable: full_names(node, src).is_ok(),
        tier: owned_text(node, keys::TIER, src),
        level: read::scalar_u32(node, keys::LEVEL, src).unwrap_or_default(),
        experience: read::scalar_f64(node, keys::EXPERIENCE, src).unwrap_or_default(),
        age: u32::try_from(real_age(node, src, today)).unwrap_or_default(),
        immortal: read::scalar_u32(node, keys::LEADER_FLAGS, src)
            .is_some_and(|flags| flags & IMMORTAL != 0),
        immortal_trait: None,
        hired: date(node, keys::RECRUITMENT_DATE, src),
        traits: traits(node, &class, src),
        trait_picks: trait_picks(node, src),
        portrait: read::text(node, keys::PORTRAIT, src),
        gender: owned_text(node, keys::GENDER, src),
        species: reference(node, keys::SPECIES, src),
        design: design(node, src),
        ruler: false,
        heir: false,
        council_seat: council_seat(doc, node, src),
        posting: posting(doc, node, src),
        flags: read::flags(node, src).map(str::to_owned).collect(),
        face: None,
        class,
    }
}
