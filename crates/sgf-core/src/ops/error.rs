//! The errors an op is refused with.

use std::fmt;

use crate::cst;
use crate::document;
use crate::message::Message;
use crate::ops::switches::KnownProblem;
use crate::overlay::OverlayError;
use crate::projections::galaxy::ProjectionError;
use crate::validate::links::Table;
use crate::validate::unread;
use crate::views::{DocumentKind, ErrorKind};

mod megastructure;
mod text;

pub(crate) use megastructure::MegastructureEdit;
pub use megastructure::{MegastructureRefusal, RefusedStructure, RingPart};
pub use text::TextFault;

#[derive(Debug, thiserror::Error)]
pub enum OpError {
    /// An edit turned away for a reason nothing else needs to tell from another, `message`
    /// saying it whole.
    Refused {
        kind: ErrorKind,
        message: Message,
    },
    UnknownSystem(u32),
    /// `what` is the key of the message that names what the text is.
    EmptyText {
        what: &'static str,
    },
    /// As [`Self::EmptyText`].
    InvalidText {
        what: &'static str,
        text: String,
        fault: TextFault,
    },
    UnknownNebula(usize),
    /// Each system of these four is named as [`crate::ops::rules::named`] names it.
    SelfLane(Message),
    LaneExists(Message, Message),
    NoSuchLane(Message, Message),
    WormholeSelf(Message),
    NotFinite,
    NoEntries,
    AlreadyNormal,
    EmptyBatch,
    NestedBatch,
    DuplicateSystem(u32),
    DuplicateLane(u32, u32),
    Parse {
        at: ParseAt,
        offset: usize,
        reason: String,
    },
    /// An edit that would leave something as it is, the message saying how it already stands.
    Unchanged(Message),
    /// Star `body`, named `name` as [`crate::ops::rules::named_body`] names it, turns `edit` away.
    StarRefused {
        body: u32,
        name: Message,
        edit: StarEdit,
    },
    NoFlags,
    NoSettings,
    UnknownPlanet(u32),
    NotABody {
        body: u32,
        system: u32,
    },
    ZeroPlanetSize,
    ZeroLeaderLevel,
    UnknownSpecies(u32),
    UnknownCountry(u32),
    VersionTooOld(String),
    VersionBefore {
        needed: (u32, u32),
        version: String,
    },
    UnknownVersion(String),
    MissingKey(&'static str),
    SystemIdsNotDense {
        last: u32,
        count: usize,
    },
    /// `name` is what system `id` is called, or none for one the same edit adds.
    TooClose {
        id: u32,
        name: Option<Message>,
        distance: f64,
    },
    TooManySystems {
        count: usize,
        cap: usize,
    },
    OutsideGalaxy {
        x: f64,
        y: f64,
        radius: f64,
        limit: f64,
    },
    /// Each of these names its subject by a message key, as [`Self::EmptyText`] does.
    MoonsNotAllowed(&'static str),
    AsteroidNotAllowed(&'static str),
    RingNotAllowed(&'static str),
    /// `name` is what entity `id` is called.
    NotAdded {
        kind: AddedKind,
        id: u32,
        name: Message,
    },
    UnknownDeposit(u32),
    DepositNotOnPlanet(u32),
    UnknownAmbientObject(u32),
    MegastructureRefused {
        kind: RefusedStructure,
        reason: Box<MegastructureRefusal>,
    },
    /// This and the next two name the system or the body as a description does.
    UnknownBelt {
        system: Message,
        index: usize,
    },
    NoBodies(Message),
    MegastructurePlanet(Message),
    NoOutpostDesign {
        empire: Message,
        system: Message,
    },
    /// `name` is what body `body` is called.
    PlanetKept {
        body: u32,
        name: Message,
        reason: Message,
    },
    /// As [`Self::PlanetKept`].
    ColonyKept {
        body: u32,
        name: Message,
        reason: Message,
    },
    UnknownEntity {
        table: Table,
        id: u32,
    },
    PrecursorProgressed {
        country: u32,
        name: Message,
        progress: Message,
    },
    PrecursorNeedsPlanet(Message),
    TurnedOff(Box<KnownProblem>),
    /// `op` is not for a document of kind `kind`: an op's name, or what was asked of it.
    Unsupported {
        op: Message,
        kind: DocumentKind,
    },
    Overlay(#[from] OverlayError),
    Projection(#[from] ProjectionError),
    Document(#[from] document::Error),
}

impl OpError {
    /// How the refusal crosses to the app: an entity the document does not hold, text it
    /// could not read, or an edit refused.
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::Refused { kind, .. } => *kind,
            Self::UnknownSystem { .. }
            | Self::UnknownNebula { .. }
            | Self::UnknownPlanet { .. }
            | Self::UnknownCountry { .. }
            | Self::UnknownDeposit { .. }
            | Self::UnknownAmbientObject { .. }
            | Self::UnknownBelt { .. }
            | Self::UnknownSpecies { .. }
            | Self::UnknownEntity { .. } => ErrorKind::NotFound,
            Self::Parse { .. }
            | Self::Overlay { .. }
            | Self::Projection { .. }
            | Self::Document { .. } => ErrorKind::Format,
            Self::EmptyText { .. }
            | Self::InvalidText { .. }
            | Self::SelfLane { .. }
            | Self::LaneExists { .. }
            | Self::NoSuchLane { .. }
            | Self::NotFinite { .. }
            | Self::WormholeSelf { .. }
            | Self::NoEntries { .. }
            | Self::AlreadyNormal { .. }
            | Self::EmptyBatch { .. }
            | Self::NestedBatch { .. }
            | Self::DuplicateSystem { .. }
            | Self::DuplicateLane { .. }
            | Self::Unchanged { .. }
            | Self::StarRefused { .. }
            | Self::NoFlags { .. }
            | Self::NoSettings { .. }
            | Self::NotABody { .. }
            | Self::ZeroPlanetSize { .. }
            | Self::ZeroLeaderLevel { .. }
            | Self::VersionTooOld { .. }
            | Self::VersionBefore { .. }
            | Self::UnknownVersion { .. }
            | Self::MissingKey { .. }
            | Self::SystemIdsNotDense { .. }
            | Self::TooClose { .. }
            | Self::TooManySystems { .. }
            | Self::OutsideGalaxy { .. }
            | Self::MoonsNotAllowed { .. }
            | Self::AsteroidNotAllowed { .. }
            | Self::RingNotAllowed { .. }
            | Self::NotAdded { .. }
            | Self::DepositNotOnPlanet { .. }
            | Self::MegastructureRefused { .. }
            | Self::NoBodies { .. }
            | Self::MegastructurePlanet { .. }
            | Self::NoOutpostDesign { .. }
            | Self::PlanetKept { .. }
            | Self::ColonyKept { .. }
            | Self::PrecursorProgressed { .. }
            | Self::PrecursorNeedsPlanet { .. }
            | Self::TurnedOff(_)
            | Self::Unsupported { .. } => ErrorKind::Op,
        }
    }

    /// Text at `at` that could not be read, `offset` bytes in.
    pub(crate) fn parse(at: ParseAt, offset: usize, reason: impl Into<String>) -> Self {
        Self::Parse {
            at,
            offset,
            reason: reason.into(),
        }
    }

    /// An edit turned away, `message` saying why.
    pub(crate) fn refused(message: Message) -> Self {
        Self::Refused {
            kind: ErrorKind::Op,
            message,
        }
    }

    /// An edit of something the document does not hold, `message` naming it.
    pub(crate) fn not_found(message: Message) -> Self {
        Self::Refused {
            kind: ErrorKind::NotFound,
            message,
        }
    }

    /// An edit that would leave something as it is, `message` saying how it already stands.
    pub(crate) fn unchanged(message: Message) -> Self {
        Self::Unchanged(message)
    }

    /// The refusal as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        let id = |id: &u32| id.to_string();
        match self {
            Self::Refused { message, .. } | Self::Unchanged(message) => message.clone(),
            Self::UnknownSystem(system) => {
                Message::new("errors.op.unknown_system").arg("system", id(system))
            }
            Self::EmptyText { what } => {
                Message::new("errors.op.empty_text").arg("what", Message::new(what))
            }
            Self::InvalidText { what, text, fault } => fault.message(what, text),
            Self::UnknownNebula(nebula) => {
                Message::new("errors.op.unknown_nebula").arg("nebula", nebula.to_string())
            }
            Self::SelfLane(system) => Message::new("errors.op.self_lane").arg("system", system),
            Self::LaneExists(a, b) => Message::new("errors.op.lane_exists")
                .arg("a", a)
                .arg("b", b),
            Self::NoSuchLane(a, b) => Message::new("errors.op.no_such_lane")
                .arg("a", a)
                .arg("b", b),
            Self::NotFinite => Message::new("errors.op.not_finite"),
            Self::WormholeSelf(system) => {
                Message::new("errors.op.wormhole_self").arg("system", system)
            }
            Self::NoEntries => Message::new("errors.op.no_entries"),
            Self::AlreadyNormal => Message::new("errors.op.already_normal"),
            Self::EmptyBatch => Message::new("errors.op.empty_batch"),
            Self::NestedBatch => Message::new("errors.op.nested_batch"),
            Self::DuplicateSystem(system) => {
                Message::new("errors.op.duplicate_system").arg("system", id(system))
            }
            Self::DuplicateLane(a, b) => Message::new("errors.op.duplicate_lane")
                .arg("a", id(a))
                .arg("b", id(b)),
            Self::Parse { at, offset, reason } => match cst::past_limit(reason) {
                Some(why) => Message::new("errors.entity.parse")
                    .arg("addr", at.message())
                    .arg("error", why),
                None => Message::new("errors.op.parse")
                    .arg("at", at.message())
                    .arg("reason", reason)
                    .arg("offset", offset.to_string()),
            },
            Self::StarRefused { name, edit, .. } => {
                let key = match edit {
                    StarEdit::Modifier => "errors.op.star_refused.modifier",
                    StarEdit::DigSite => "errors.op.star_refused.dig_site",
                    StarEdit::Rename => "errors.op.star_refused.rename",
                    StarEdit::Model => "errors.op.star_refused.model",
                    StarEdit::Class => "errors.op.star_refused.class",
                    StarEdit::Move => "errors.op.star_refused.move",
                    StarEdit::Delete => "errors.op.star_refused.delete",
                    StarEdit::Copy => "errors.op.star_refused.copy",
                };
                Message::new(key).arg("name", name.clone())
            }
            Self::NoFlags => Message::new("errors.op.no_flags"),
            Self::NoSettings => Message::new("errors.op.no_settings"),
            Self::UnknownPlanet(body) => {
                Message::new("errors.op.unknown_planet").arg("body", id(body))
            }
            Self::NotABody { body, system } => Message::new("errors.op.not_a_body")
                .arg("body", id(body))
                .arg("system", id(system)),
            Self::ZeroPlanetSize => Message::new("errors.op.zero_planet_size"),
            Self::ZeroLeaderLevel => Message::new("errors.op.zero_leader_level"),
            Self::UnknownSpecies(species) => {
                Message::new("errors.op.unknown_species").arg("species", id(species))
            }
            Self::UnknownCountry(country) => {
                Message::new("errors.op.unknown_country").arg("country", id(country))
            }
            Self::VersionTooOld(version) => {
                Message::new("errors.op.version_too_old").arg("version", version)
            }
            Self::VersionBefore { needed, version } => Message::new("errors.op.version_before")
                .arg("needed", format!("{}.{}", needed.0, needed.1))
                .arg("version", version),
            Self::UnknownVersion(version) => {
                Message::new("errors.op.unknown_version").arg("version", format!("{version:?}"))
            }
            Self::MissingKey(key) => Message::new("errors.op.missing_key").arg("key", *key),
            Self::SystemIdsNotDense { last, count } => {
                Message::new("errors.op.system_ids_not_dense")
                    .count(*count)
                    .arg("last", id(last))
            }
            Self::TooClose { name, distance, .. } => match name {
                Some(name) => Message::new("errors.op.too_close").arg("system", name),
                None => Message::new("errors.op.too_close_together"),
            }
            .arg("distance", format!("{distance:.2}")),
            Self::TooManySystems { count, cap } => Message::new("errors.op.too_many_systems")
                .count(*count)
                .arg("cap", *cap),
            Self::OutsideGalaxy {
                x,
                y,
                radius,
                limit,
            } => Message::new("errors.op.outside_galaxy")
                .arg("x", x.to_string())
                .arg("y", y.to_string())
                .arg("limit", ((limit * 100.0).floor() / 100.0).to_string())
                .arg("radius", format!("{radius:.2}")),
            Self::MoonsNotAllowed(what) => {
                Message::new("errors.op.moons_not_allowed").arg("what", Message::new(what))
            }
            Self::AsteroidNotAllowed(what) => {
                Message::new("errors.op.asteroid_not_allowed").arg("what", Message::new(what))
            }
            Self::RingNotAllowed(what) => {
                Message::new("errors.op.ring_not_allowed").arg("what", Message::new(what))
            }
            Self::NotAdded { kind, name, .. } => {
                let key = match kind {
                    AddedKind::System => "errors.op.not_added.system",
                    AddedKind::Megastructure => "errors.op.not_added.megastructure",
                };
                Message::new(key).arg("name", name)
            }
            Self::UnknownDeposit(deposit) => {
                Message::new("errors.op.unknown_deposit").arg("deposit", id(deposit))
            }
            Self::DepositNotOnPlanet(deposit) => {
                Message::new("errors.op.deposit_not_on_planet").arg("deposit", id(deposit))
            }
            Self::UnknownAmbientObject(object) => {
                Message::new("errors.op.unknown_ambient_object").arg("object", id(object))
            }
            Self::MegastructureRefused { kind, reason } => {
                kind.refusal().arg("reason", reason.message())
            }
            Self::UnknownBelt { system, index } => Message::new("errors.op.unknown_belt")
                .arg("system", system)
                .arg("index", index.to_string()),
            Self::NoBodies(system) => Message::new("errors.op.no_bodies").arg("system", system),
            Self::MegastructurePlanet(body) => {
                Message::new("errors.op.megastructure_planet").arg("body", body)
            }
            Self::NoOutpostDesign { empire, system } => Message::new("errors.op.no_outpost_design")
                .arg("empire", empire.clone())
                .arg("system", system.clone()),
            Self::PlanetKept { name, reason, .. } => Message::new("errors.op.planet_kept")
                .arg("body", name)
                .arg("reason", reason),
            Self::ColonyKept { name, reason, .. } => Message::new("errors.op.colony_kept")
                .arg("body", name)
                .arg("reason", reason),
            Self::UnknownEntity { table, id: entity } => {
                let entry = unread::entry_of(table.section(), u64::from(*entity));
                Message::new("errors.op.unknown_entity").arg("entity", entry)
            }
            Self::PrecursorProgressed { name, progress, .. } => {
                Message::new("errors.op.precursor_progressed")
                    .arg("name", name.clone())
                    .arg("progress", progress.clone())
            }
            Self::PrecursorNeedsPlanet(precursor) => {
                Message::new("errors.op.precursor_needs_planet").arg("precursor", precursor)
            }
            Self::TurnedOff(problem) => problem.message.clone(),
            Self::Unsupported { op, kind } => kind.unsupported().arg("op", op),
            Self::Overlay(e) => e.message(),
            Self::Projection(e) => e.message(),
            Self::Document(e) => e.message(),
        }
    }
}

impl fmt::Display for OpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message().fmt(f)
    }
}

/// What [`OpError::NotAdded`] says was in the save when it was opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddedKind {
    System,
    Megastructure,
}

/// Where text an op could not read stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseAt {
    System(u32),
    Body(u32),
    Nebula(usize),
    Header,
    Flags,
    Settings,
    Country(u32),
    Meta,
    /// A save statement no projection reads.
    Record,
}

impl ParseAt {
    /// Where the text stands, as an error names it.
    pub fn message(&self) -> Message {
        match self {
            Self::System(id) => Message::new("core.entity.system").arg("id", id.to_string()),
            Self::Body(id) => Message::new("core.entity.planet").arg("id", id.to_string()),
            Self::Nebula(index) => Message::new("errors.at.nebula").arg("id", index.to_string()),
            Self::Header => Message::new("errors.at.header"),
            Self::Flags => Message::new("errors.at.flags"),
            Self::Settings => Message::new("errors.at.settings"),
            Self::Country(id) => Message::new("core.entity.country").arg("id", id.to_string()),
            Self::Meta => Message::new("errors.at.meta"),
            Self::Record => Message::new("errors.at.record"),
        }
    }
}

impl fmt::Display for ParseAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message().fmt(f)
    }
}

/// The edit [`OpError::StarRefused`] turns away from a star.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StarEdit {
    Modifier,
    DigSite,
    Rename,
    Model,
    Class,
    Move,
    Delete,
    Copy,
}
