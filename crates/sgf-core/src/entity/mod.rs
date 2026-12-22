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
use crate::format::save::write::stored_resources;
use crate::keys;
use crate::message::Message;
use crate::overlay::OverlayError;
use crate::projections::galaxy::{GalaxyGraph, ProjectionError};
use crate::projections::name::NameTemplate;
use crate::span::Span;
use crate::views::details::ResourceAmount;
use crate::views::government::EmpireGovernment;
use crate::views::leaders::{LeaderEmpire, LeaderView};
use crate::views::{ErrorKind, SgfError};

pub(crate) use address::{address, inner_sections};
pub use schema::{EntitySchema, FieldSchema, FieldType};
pub use views::{
    ContentsRow, EntityAddr, EntityKind, EntityNode, EntitySource, EntityView, Fact, NodeValue,
    PlanetPage, PlanetPageAnomaly, PlanetPageClearing, PlanetPageColony, PlanetPageDeposit,
    PlanetPageDigSite, PlanetPageDistrict, PlanetPageMoon, PlanetPageSpecies,
    PlanetPageTimedModifier, ScalarForm,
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
/// `path` is empty for the entity's root. A tombstone (`<id>=none`) yields the scalar
/// `none` as its one node, not an error.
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

    let nodes = if statement.scalar_span().is_some() {
        match path.is_empty() {
            true => vec![root_value(statement, current)],
            false => return Err(no_path(addr, path)),
        }
    } else {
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
        node::level(target, current, path, baseline)
    };

    // The curated rows describe the entity, not the level a drill is standing on, so they
    // are read once at the root and the nodelist a drill opens carries none of its own.
    let curated = path.is_empty()
        && statement.scalar_span().is_none()
        && format::of(doc.kind()).curates_entities();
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
    let located = address::locate(doc, addr)?;
    let current = doc.current(located.anchor)?;
    let root = parse(doc, addr, current)?;
    let statement = first_statement(addr, &root)?;
    if statement.scalar_span().is_some() {
        return Err(EntityError::NotFound(addr));
    }
    Ok(facts::planet::page(doc, id, statement, current))
}

/// What save country `id` has of each resource, in file order, read from its current bytes;
/// `None` for a country that keeps no resources, such as a pre-FTL civilisation. A scenario
/// holds no countries, so there every id is [`EntityError::NotFound`].
pub fn get_stored_resources(
    doc: &Document,
    id: u32,
) -> Result<Option<Vec<ResourceAmount>>, EntityError> {
    let addr = EntityAddr::new(EntityKind::Country, id);
    let located = address::locate(doc, addr)?;
    let current = doc.current(located.anchor)?;
    let root = parse(doc, addr, current)?;
    Ok(stored_resources::read(
        first_statement(addr, &root)?,
        current,
    ))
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
    let addr = EntityAddr::new(EntityKind::Country, id);
    let located = address::locate(doc, addr)?;
    let current = doc.current(located.anchor)?;
    let root = parse(doc, addr, current)?;
    let statement = first_statement(addr, &root)?;
    if statement.scalar_span().is_some() {
        return Err(EntityError::NotFound(addr));
    }
    Ok(facts::leader::of_country(
        doc,
        &graph.names,
        statement,
        current,
    ))
}

/// The government and ethics of save country `id`, read from its current bytes; `None` for a
/// country without them, such as a space creature. A scenario holds no countries, so there
/// every id is [`EntityError::NotFound`].
pub fn get_government(doc: &Document, id: u32) -> Result<Option<EmpireGovernment>, EntityError> {
    let addr = EntityAddr::new(EntityKind::Country, id);
    let located = address::locate(doc, addr)?;
    let current = doc.current(located.anchor)?;
    let root = parse(doc, addr, current)?;
    Ok(facts::government::of_country(
        doc,
        first_statement(addr, &root)?,
        current,
    ))
}

/// What `leaders`, those [`get_leaders`] lists for country `id`, dress by beside what each says.
/// Empty when the document holds no such country.
pub fn get_leader_empire(doc: &Document, id: u32, leaders: &[LeaderView]) -> LeaderEmpire {
    facts::other(doc, EntityAddr::new(EntityKind::Country, id))
        .map(|(country, src)| facts::leader::empire(doc, &country, src, leaders))
        .unwrap_or_default()
}

/// The entity's current bytes as text, with the ranges an op changed.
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

/// The `<id>=` statement: the one child of a parsed entity's synthetic root.
fn first_statement(addr: EntityAddr, root: &Node) -> Result<&Node, EntityError> {
    root.children().first().ok_or(EntityError::Parse {
        addr,
        source: CstError {
            offset: 0,
            reason: "empty entity",
        },
    })
}

/// A tombstone's own value, so `<id>=none` reads as a node rather than an error.
fn root_value(statement: &Node, src: &[u8]) -> EntityNode {
    let span = statement.value_span();
    EntityNode {
        key: None,
        path: Vec::new(),
        value: node::value(statement, src),
        span: [span.start, span.end],
        changed: false,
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
