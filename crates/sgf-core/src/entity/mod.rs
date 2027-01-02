//! Reading one entity of any kind: the Contents, Data and Source tabs of the inspector.
//!
//! One call parses one entity's current bytes and returns one level of it, so the payload
//! is bounded by that level's width rather than by the entity's size; nothing is cached,
//! because a cache would have to be invalidated by every op.

mod address;
pub(crate) mod facts;
mod node;
mod schema;
mod source;
pub mod views;

use crate::as_u32;
use crate::cst::{CstError, Node};
use crate::document::Document;
use crate::entity::node::Baseline;
use crate::format;
use crate::format::save::added::rows_where;
use crate::format::save::read::government::listed;
use crate::format::save::read::{diplomacy, stored_resources, technologies};
use crate::keys;
use crate::message::Message;
use crate::overlay::OverlayError;
use crate::projections::galaxy::{GalaxyGraph, ProjectionError};
use crate::projections::name::NameTemplate;
use crate::span::Span;
use crate::validate::links::Table;
use crate::views::details::ResourceAmount;
use crate::views::diplomacy::{Diplomacy, HeldColony};
use crate::views::government::EmpireGovernment;
use crate::views::heaven::WarInHeaven;
use crate::views::leader_roster::{
    LeaderCandidates, NewLeaderDefaults, NewLeaderOrigin, ParagonHints, ParagonPresence,
};
use crate::views::leaders::{LeaderEmpire, LeaderView};
use crate::views::relics::EmpireRelics;
use crate::views::species::{EmpireSpecies, SpeciesLook, SpeciesView};
use crate::views::technologies::{EmpirePast, EmpireTechnologies};
use crate::views::{ErrorKind, SgfError};

pub use facts::gray::{GRAY, GrayPresence, GrayScript};
pub use facts::heaven::{HEAVEN, HeavenScript};
pub use facts::paragon::{
    EventStory, TraitProgress, TraitStory, event_story, move_leaves_story, story_can_start,
    trait_progress, trait_story,
};
pub use schema::{EntitySchema, FieldSchema, FieldType};
pub use views::{
    ClassLoss, ColonyLoss, ContentsRow, EntityAddr, EntityKind, EntityNode, EntitySource,
    EntityView, Fact, NodeValue, PlanetPage, PlanetPageAnomaly, PlanetPageClearing,
    PlanetPageColony, PlanetPageDeposit, PlanetPageDigSite, PlanetPageDistrict, PlanetPageMoon,
    PlanetPageSpecies, PlanetPageTimedModifier, ScalarForm,
};

#[derive(Debug, thiserror::Error)]
pub enum EntityError {
    NotFound(EntityAddr),
    /// No node at the path a drill named.
    NoPath {
        addr: EntityAddr,
        path: Vec<String>,
    },
    Parse {
        addr: EntityAddr,
        #[source]
        source: CstError,
    },
    Overlay(#[from] OverlayError),
    Projection(#[from] ProjectionError),
}

impl EntityError {
    /// The failure as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::NotFound(addr) => Message::new("errors.not_found").arg("what", addr.message()),
            Self::NoPath { addr, path } => Message::new("errors.entity.no_path")
                .arg("addr", addr.message())
                .arg("path", path.join(".")),
            Self::Parse { addr, source } => Message::new("errors.entity.parse")
                .arg("addr", addr.message())
                .arg("error", source.message()),
            Self::Overlay(e) => e.message(),
            Self::Projection(e) => e.message(),
        }
    }
}

impl std::fmt::Display for EntityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

impl From<EntityError> for SgfError {
    fn from(e: EntityError) -> Self {
        let kind = match e {
            EntityError::NotFound(_) | EntityError::NoPath { .. } => ErrorKind::NotFound,
            _ => ErrorKind::Format,
        };
        Self::new(kind, e.message())
    }
}

/// The children of `addr` at `path`, with the entity's own state around them.
///
/// `path` is empty for the entity's root. A tombstone (`<id>=none`) is an entity that is gone,
/// so it is [`EntityError::NotFound`].
pub fn get_entity(
    doc: &Document,
    addr: EntityAddr,
    path: &[String],
) -> Result<EntityView, EntityError> {
    let located = address::locate(doc, addr)?;
    let current = doc.current(located.anchor)?;
    let root = parse(doc, addr, current)?;
    let statement = first_statement(addr, &root)?;
    // An inserted statement stands against no original at all, so it is dirty throughout.
    let dirty = located.original.is_none_or(|stmt| is_dirty(doc, stmt));
    let was = located
        .original
        .filter(|_| dirty)
        .map(|stmt| {
            let bytes = stmt.slice(doc.original());
            parse(doc, addr, bytes).map(|root| (root, bytes))
        })
        .transpose()?;
    let name = match addr.kind {
        // A leader's name stands a level deeper than the others'.
        EntityKind::Leader => {
            Some(facts::leader::leader_name(statement, current)).filter(|name| !name.key.is_empty())
        }
        _ => statement
            .find(keys::NAME, current)
            .map(|n| NameTemplate::parse(n, current)),
    };

    let target = node::resolve(statement, current, path).ok_or_else(|| no_path(addr, path))?;
    let baseline = match &was {
        None if dirty => Baseline::New,
        None => Baseline::Clean,
        Some((root, bytes)) => root
            .children()
            .first()
            .and_then(|statement| node::resolve(statement, bytes, path))
            .map_or(Baseline::New, |node| Baseline::Was(node, bytes)),
    };
    let nodes = node::level(target, current, path, baseline);

    // The curated rows describe the entity, not the level a drill is standing on, so they
    // are read once at the root and the nodelist a drill opens carries none of its own.
    let curated = path.is_empty() && format::of(doc.kind()).curates_entities();
    let sheet = match curated {
        true => facts::sheet(doc, addr, statement, current),
        false => facts::Sheet::default(),
    };

    Ok(EntityView {
        addr,
        path: path.to_vec(),
        label: label(addr, name.as_ref()),
        name,
        span: [located.anchor.start(), located.anchor.end()],
        dirty,
        bytes: as_u32(current.len()),
        nodes,
        overview: sheet.overview,
        contents: sheet.contents,
    })
}

/// A save body's own Overview, read from its current bytes. A scenario addresses no
/// planets, so there every id is [`EntityError::NotFound`].
pub fn get_planet_page(doc: &Document, id: u32) -> Result<PlanetPage, EntityError> {
    let addr = EntityAddr::new(EntityKind::Planet, id);
    read_entity(doc, addr, |node, src| {
        facts::planet::page(doc, id, node, src)
    })
}

/// What save country `id` has of each resource, in file order, read from its current bytes;
/// `None` for a country that keeps no resources, such as a pre-FTL civilisation. A scenario
/// holds no countries, so there every id is [`EntityError::NotFound`].
pub fn get_stored_resources(
    doc: &Document,
    id: u32,
) -> Result<Option<Vec<ResourceAmount>>, EntityError> {
    read_country(doc, id, stored_resources::read)
}

/// What save country `id` has researched, is researching and may pick, read from its current bytes;
/// `None` for a country that researches nothing. A scenario holds no countries, so there every id
/// is [`EntityError::NotFound`].
pub fn get_technologies(
    doc: &Document,
    id: u32,
) -> Result<Option<EmpireTechnologies>, EntityError> {
    read_country(doc, id, technologies::read)
}

/// The relics of every country that has one, by country id. A scenario holds no countries, so there
/// it is empty.
pub fn get_relics(doc: &Document) -> Result<Vec<EmpireRelics>, EntityError> {
    let held = |bytes: &[u8]| memchr::memmem::find(bytes, b"relics=").is_some();
    let mut found: Vec<EmpireRelics> = rows_where(doc, Table::Country, held)?
        .into_iter()
        .map(|row| EmpireRelics {
            country: row.id,
            relics: listed(&row.node, keys::RELICS, row.src),
        })
        .filter(|empire| !empire.relics.is_empty())
        .collect();
    found.sort_by_key(|empire| empire.country);
    Ok(found)
}

/// How the empires of a save stand with each other. What can't be read is counted in
/// [`Diplomacy::unread`]. A scenario holds no countries, so there it is empty.
pub fn get_diplomacy(doc: &Document) -> Diplomacy {
    diplomacy::of_save(doc)
}

/// The fallen empires of a save and how far its War in Heaven is. A scenario holds no countries, so
/// there it has none.
pub fn get_war_in_heaven(doc: &Document, graph: &GalaxyGraph) -> WarInHeaven {
    facts::heaven::of_save(doc, graph)
}

/// The colonies `countries` own, in file order, with who holds each. A scenario holds none.
pub fn get_colonies_of(doc: &Document, countries: &[u32]) -> Vec<HeldColony> {
    diplomacy::colonies_of(doc, countries)
}

/// What of the past of save country `id` its technologies ask for. A scenario holds no countries,
/// so there every id is [`EntityError::NotFound`].
pub fn get_empire_past(doc: &Document, id: u32) -> Result<EmpirePast, EntityError> {
    read_country(doc, id, technologies::past)
}

/// The living leaders save country `id` owns, read from their current bytes: the ruler, the
/// council, the others and the envoys, each by level and then name, as the install loaded in
/// `graph` gives it. A scenario holds no countries, so there every id is
/// [`EntityError::NotFound`].
pub fn get_leaders(
    doc: &Document,
    graph: &GalaxyGraph,
    id: u32,
) -> Result<Vec<LeaderView>, EntityError> {
    read_country(doc, id, |node, src| {
        facts::leader::of_country(doc, &graph.names, node, src)
    })
}

/// The living leaders save country `id` may hire, in the order its pool lists them; none for a
/// country without a pool. A scenario holds no countries, so there every id is
/// [`EntityError::NotFound`].
pub fn get_leader_candidates(doc: &Document, id: u32) -> Result<LeaderCandidates, EntityError> {
    read_country(doc, id, |node, src| {
        facts::leader_roster::candidates(doc, node, src)
    })
}

/// What the save says of a new leader of country `id`; `None` for a country that takes none
/// because it has no `owned_leaders`. A scenario holds no countries, so there every id is
/// [`EntityError::NotFound`].
pub fn get_new_leader_defaults(
    doc: &Document,
    id: u32,
) -> Result<Option<NewLeaderDefaults>, EntityError> {
    read_country(doc, id, |node, src| {
        facts::leader_roster::defaults(doc, node, src)
    })
}

/// Where a new leader of country `id` comes from; `None` where [`get_new_leader_defaults`] is. A
/// scenario holds no countries, so there every id is [`EntityError::NotFound`].
pub fn get_new_leader_origin(
    doc: &Document,
    id: u32,
) -> Result<Option<NewLeaderOrigin>, EntityError> {
    read_country(doc, id, |node, src| {
        facts::leader_roster::origin(doc, node, src)
    })
}

/// Where the save has the paragon each of `hints` tells, in their order: found by the event
/// target, else by the flags, or by the description for one without flags. The tier says nothing,
/// as other leaders share it and a save before 4.5 lacks it. A scenario holds no leaders, so there each is absent.
pub fn get_paragon_presence(
    doc: &Document,
    hints: &[ParagonHints],
) -> Result<Vec<ParagonPresence>, EntityError> {
    Ok(facts::paragon::presence(doc, hints)?)
}

/// Whether the save has Gray, or has them on the way. A scenario holds no countries, so there they
/// are absent.
pub fn get_gray_presence(doc: &Document, graph: &GalaxyGraph) -> Result<GrayPresence, EntityError> {
    Ok(facts::gray::presence(doc, graph)?)
}

/// The page of species `id`, a row of `species_db`: its traits, the empires its pops live in and
/// the other species of its family. A scenario holds no species, so there every id is
/// [`EntityError::NotFound`].
pub fn get_species(doc: &Document, id: u32) -> Result<SpeciesView, EntityError> {
    let addr = EntityAddr::new(EntityKind::Species, id);
    let species = read_entity(doc, addr, |node, src| {
        facts::species::view(doc, id, node, src)
    })?;
    Ok(species?)
}

/// The species the save's global event target `name` names. A scenario has no such targets, so
/// there it is always `None`.
pub fn get_target_species(doc: &Document, name: &str) -> Option<SpeciesLook> {
    facts::species::named_by_target(doc, name)
}

/// The species among the pops of save country `id`: its founder species, then the others by their
/// pops, most first. A scenario holds no countries, so there every id is
/// [`EntityError::NotFound`].
pub fn get_empire_species(doc: &Document, id: u32) -> Result<Vec<EmpireSpecies>, EntityError> {
    let species = read_country(doc, id, |node, src| {
        facts::species::of_country(doc, node, src)
    })?;
    Ok(species?)
}

/// What `read` makes of save country `id`'s living entity.
fn read_country<T>(
    doc: &Document,
    id: u32,
    read: impl FnOnce(&Node, &[u8]) -> T,
) -> Result<T, EntityError> {
    read_entity(doc, EntityAddr::new(EntityKind::Country, id), read)
}

/// What `read` makes of the living entity `addr`.
fn read_entity<T>(
    doc: &Document,
    addr: EntityAddr,
    read: impl FnOnce(&Node, &[u8]) -> T,
) -> Result<T, EntityError> {
    let located = address::locate(doc, addr)?;
    let current = doc.current(located.anchor)?;
    let root = parse(doc, addr, current)?;
    Ok(read(first_statement(addr, &root)?, current))
}

/// The government and ethics of save country `id`, read from its current bytes; `None` for a
/// country without them, such as a space creature. A scenario holds no countries, so there
/// every id is [`EntityError::NotFound`].
pub fn get_government(doc: &Document, id: u32) -> Result<Option<EmpireGovernment>, EntityError> {
    read_country(doc, id, |node, src| {
        facts::government::of_country(doc, node, src)
    })
}

/// What `leaders`, those [`get_leaders`] lists for country `id`, dress by beside what each says.
/// Empty when the document holds no such country.
pub fn get_leader_empire(doc: &Document, id: u32, leaders: &[LeaderView]) -> LeaderEmpire {
    facts::other(doc, EntityAddr::new(EntityKind::Country, id))
        .map(|(country, src)| facts::leader::empire(doc, &country, src, leaders))
        .unwrap_or_default()
}

/// The entity's current bytes as text, with the ranges an op changed. A tombstone reads as the
/// `<id>=none` it is.
pub fn get_entity_source(doc: &Document, addr: EntityAddr) -> Result<EntitySource, EntityError> {
    let located = address::locate(doc, addr)?;
    let current = doc.current(located.anchor)?;
    // An inserted statement has no original, so every line of it reads as changed.
    let (original, dirty) = match located.original {
        Some(stmt) => (stmt.slice(doc.original()), is_dirty(doc, stmt)),
        None => (&[][..], true),
    };
    let line = doc.scenario_line(located.anchor);
    Ok(source::source(addr, original, current, dirty, line))
}

/// The labels, controls and references the Data tab draws a kind's keys with.
pub fn get_entity_schema(kind: EntityKind) -> EntitySchema {
    schema::of(kind)
}

fn parse(doc: &Document, addr: EntityAddr, bytes: &[u8]) -> Result<Node, EntityError> {
    format::of(doc.kind())
        .parse(bytes, 0)
        .map_err(|source| EntityError::Parse { addr, source })
}

/// The `<id>=` statement: the one child of a parsed entity's synthetic root. A tombstone's,
/// `<id>=none`, is [`EntityError::NotFound`].
fn first_statement(addr: EntityAddr, root: &Node) -> Result<&Node, EntityError> {
    let statement = root.children().first().ok_or(EntityError::Parse {
        addr,
        source: CstError {
            offset: 0,
            reason: "empty entity",
        },
    })?;
    match statement.scalar_span() {
        Some(_) => Err(EntityError::NotFound(addr)),
        None => Ok(statement),
    }
}

fn label(addr: EntityAddr, name: Option<&NameTemplate>) -> Message {
    name.map(NameTemplate::stand_in)
        .filter(|s| !s.is_empty())
        .map_or_else(|| addr.heading(), Message::text)
}

fn no_path(addr: EntityAddr, path: &[String]) -> EntityError {
    EntityError::NoPath {
        addr,
        path: path.to_vec(),
    }
}

/// Whether an op has rewritten this statement: an overlay slot overlaps it.
fn is_dirty(doc: &Document, stmt: Span) -> bool {
    doc.overlay()
        .slots()
        .any(|(slot, _)| slot.start() < stmt.end && slot.end() > stmt.start)
}
