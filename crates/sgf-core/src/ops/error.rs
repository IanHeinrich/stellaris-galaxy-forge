//! The errors an op is refused with.

use std::fmt;

use crate::date::GameDate;
use crate::document;
use crate::format::save::write::planet_modifier::MAX_MODIFIER_COPIES;
use crate::message::Message;
use crate::ops::SavedTable;
use crate::ops::switches::Harm;
use crate::overlay::OverlayError;
use crate::projections::galaxy::ProjectionError;
use crate::views::{DocumentKind, ErrorKind};

#[derive(Debug, thiserror::Error)]
pub enum OpError {
    UnknownSystem(u32),
    SystemExists(u32),
    NullSystemId(u32),
    /// `what` is the key of the message that names what the text is.
    EmptyText {
        what: &'static str,
    },
    /// As [`Self::EmptyText`].
    InvalidText {
        what: &'static str,
        text: String,
    },
    /// Its own variant only because `InvalidText`'s wording can't say "listed twice".
    ListedTwice {
        what: &'static str,
        text: String,
    },
    OnBody {
        body: u32,
        error: Box<OpError>,
    },
    UnknownNebula(usize),
    SelfLane(u32),
    LaneExists(u32, u32),
    NoSuchLane(u32, u32),
    LaneEndsDisagree(u32, u32),
    PreventExists(u32, u32),
    PreventLinked(u32, u32),
    NotPrevented(u32, u32),
    NoLanes(u32),
    NotFinite,
    InvalidLength {
        length: f64,
        reason: Message,
    },
    InvalidRadius {
        radius: f64,
        reason: Message,
    },
    InvalidWeight {
        weight: f64,
        reason: Message,
    },
    DateRefused {
        date: GameDate,
        reason: Message,
    },
    ScriptedSpawn(u32),
    WeightAndScript,
    InvalidSeatName(String),
    EnabledSeatPlayer,
    FeZoneBlocked {
        anchor: String,
        blocker: String,
    },
    FeZoneOffMap {
        anchor: String,
    },
    WormholeSelf(u32),
    WormholePairInUse(u32),
    FeLinkNoZone(u32),
    FeLinkSelf(u32),
    FeLinkIdsExhausted,
    FeLinkIdOutOfRange(u8, u8),
    RandomValueOutOfRange(u8, u8),
    NoEntries,
    AlreadyNormal,
    EmptyBatch,
    NoPlanets,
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
    NoLGate,
    LGateOpened,
    UnknownPlanet(u32),
    NoStarBodies,
    NotABody {
        body: u32,
        system: u32,
    },
    DuplicatePlanet(u32),
    ZeroPlanetSize,
    ZeroLeaderLevel,
    LeaderKept {
        leader: u32,
        reason: Message,
    },
    NoOwnedLeaders(u32),
    NoEventModule(u32),
    UnknownSpecies(u32),
    NoEthics,
    ModifierPresent(u32, String),
    ModifierAbsent(u32, String),
    ModifierDays,
    ModifierCopies(u32),
    AnomalyPresent(u32, String),
    AnomalyAbsent(u32),
    UnknownCountry(u32),
    NoMapColors(u32),
    NoStoredResources(u32),
    NoEthos(u32),
    NoGovernment(u32),
    NotPreFtl(u32),
    CivicPresent(u32, String),
    CivicAbsent(u32, String),
    StandardSeat(String),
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
    TooClose {
        id: u32,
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
    FixedNameNotAllowed(&'static str),
    /// The star's body takes the star's name, so it has none of its own to fix.
    FixedStarName,
    RingNotAllowed(&'static str),
    CappedMismatch {
        initializer: String,
        other: u32,
        capped: bool,
    },
    NotAdded {
        kind: AddedKind,
        id: u32,
    },
    UnknownDeposit(u32),
    DepositNotOnPlanet(u32),
    DigSitePresent {
        body: u32,
        site: u32,
    },
    UnknownDigSite(u32),
    UnknownAmbientObject(u32),
    DigSiteNotOnPlanet(u32),
    UnknownEventTarget(String),
    NoSpecBody {
        system: Message,
        body: Message,
    },
    InvalidCloudType(String),
    AmbientSlotTaken(u32),
    AtCentre(u32),
    ParentMissing {
        body: u32,
        parent: u32,
    },
    UnknownWormhole(u32),
    NotAWormhole {
        wormhole: u32,
        kind: String,
    },
    HasNaturalWormhole {
        system: u32,
        kind: String,
    },
    MegastructureRefused {
        kind: RefusedStructure,
        reason: Box<MegastructureRefusal>,
    },
    NotAWormholePair(u32, u32),
    WormholeEndMissing {
        system: u32,
        partner: u32,
    },
    HoldsWormhole(u32),
    InvalidParent {
        reason: Message,
    },
    HasMoons(u32),
    FixedPlanetClass(String),
    ColonyPlanetClass {
        body: u32,
        class: String,
    },
    PlanetClassMismatch {
        body: u32,
        class: String,
        from: String,
    },
    UnknownBelt {
        system: u32,
        index: usize,
    },
    InnerRadiusTooSmall {
        least: f64,
    },
    AlreadyInSystem {
        body: u32,
        system: u32,
    },
    NoBodies(u32),
    HoldsBody {
        system: u32,
        body: u32,
    },
    HoldsFleet {
        system: u32,
        fleet: u32,
    },
    FleetKept {
        fleet: u32,
        reason: Message,
    },
    MegastructurePlanet(u32),
    RingSegment(u32),
    MegastructureClass(u32),
    PlanetModelIndex {
        body: u32,
        entity: u32,
        class: String,
        models: u32,
    },
    BodyHasMoons(u32),
    PlanetOccupied {
        body: u32,
        owner: u32,
        controller: u32,
    },
    NoColony(u32),
    SystemKept {
        system: u32,
        reason: Message,
    },
    SystemOwnerKept {
        system: Message,
        reason: Message,
    },
    SystemHasColony(Message),
    NoOutpostDesign {
        empire: Message,
        system: Message,
    },
    HoldsOutpost(Message),
    PlanetKept {
        body: u32,
        reason: Message,
    },
    ColonyKept {
        body: u32,
        reason: Message,
    },
    MegastructureKept {
        megastructure: u32,
        edit: MegastructureEdit,
        reason: Message,
    },
    UnknownEntity {
        table: SavedTable,
        id: u32,
    },
    EntityMismatch {
        table: SavedTable,
        id: u32,
    },
    PrecursorProgressed {
        country: u32,
        name: Message,
        progress: Message,
    },
    NoPrecursorRegion(String),
    PrecursorPlacesNothing(String),
    PrecursorNeedsPlanet(String),
    /// `refusal` says who has it.
    PrecursorTaken {
        holder: PrecursorTaker,
        refusal: Message,
    },
    InverseOnly(&'static str),
    /// `version` is the Stellaris version it is turned off for, `None` when the problem is
    /// not about one.
    TurnedOff {
        harm: Harm,
        version: Option<String>,
        fixed_by_update: bool,
        issue: Option<u32>,
    },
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
            Self::UnknownSystem { .. }
            | Self::UnknownNebula { .. }
            | Self::UnknownPlanet { .. }
            | Self::UnknownCountry { .. }
            | Self::UnknownDeposit { .. }
            | Self::UnknownDigSite { .. }
            | Self::UnknownAmbientObject { .. }
            | Self::UnknownEventTarget { .. }
            | Self::UnknownWormhole { .. }
            | Self::UnknownBelt { .. }
            | Self::UnknownSpecies { .. }
            | Self::UnknownEntity { .. } => ErrorKind::NotFound,
            Self::Parse { .. }
            | Self::Overlay { .. }
            | Self::Projection { .. }
            | Self::Document { .. } => ErrorKind::Format,
            Self::SystemExists { .. }
            | Self::NullSystemId { .. }
            | Self::EmptyText { .. }
            | Self::InvalidText { .. }
            | Self::ListedTwice { .. }
            | Self::OnBody { .. }
            | Self::SelfLane { .. }
            | Self::LaneExists { .. }
            | Self::NoSuchLane { .. }
            | Self::LaneEndsDisagree { .. }
            | Self::PreventExists { .. }
            | Self::PreventLinked { .. }
            | Self::NotPrevented { .. }
            | Self::NoLanes { .. }
            | Self::NotFinite { .. }
            | Self::InvalidLength { .. }
            | Self::InvalidRadius { .. }
            | Self::InvalidWeight { .. }
            | Self::DateRefused { .. }
            | Self::ScriptedSpawn { .. }
            | Self::WeightAndScript { .. }
            | Self::InvalidSeatName { .. }
            | Self::EnabledSeatPlayer { .. }
            | Self::FeZoneBlocked { .. }
            | Self::FeZoneOffMap { .. }
            | Self::WormholeSelf { .. }
            | Self::WormholePairInUse { .. }
            | Self::FeLinkNoZone { .. }
            | Self::FeLinkSelf { .. }
            | Self::FeLinkIdsExhausted { .. }
            | Self::FeLinkIdOutOfRange { .. }
            | Self::RandomValueOutOfRange { .. }
            | Self::NoEntries { .. }
            | Self::AlreadyNormal { .. }
            | Self::EmptyBatch { .. }
            | Self::NoPlanets { .. }
            | Self::NestedBatch { .. }
            | Self::DuplicateSystem { .. }
            | Self::DuplicateLane { .. }
            | Self::Unchanged { .. }
            | Self::StarRefused { .. }
            | Self::NoFlags { .. }
            | Self::NoSettings { .. }
            | Self::NoLGate { .. }
            | Self::LGateOpened { .. }
            | Self::NoStarBodies { .. }
            | Self::NotABody { .. }
            | Self::DuplicatePlanet { .. }
            | Self::ZeroPlanetSize { .. }
            | Self::ZeroLeaderLevel { .. }
            | Self::LeaderKept { .. }
            | Self::NoOwnedLeaders { .. }
            | Self::NoEventModule { .. }
            | Self::NoEthics
            | Self::ModifierPresent { .. }
            | Self::ModifierAbsent { .. }
            | Self::ModifierDays { .. }
            | Self::ModifierCopies { .. }
            | Self::AnomalyPresent { .. }
            | Self::AnomalyAbsent { .. }
            | Self::NoMapColors { .. }
            | Self::NoStoredResources { .. }
            | Self::NoEthos { .. }
            | Self::NoGovernment { .. }
            | Self::NotPreFtl { .. }
            | Self::CivicPresent { .. }
            | Self::CivicAbsent { .. }
            | Self::StandardSeat { .. }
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
            | Self::FixedNameNotAllowed { .. }
            | Self::FixedStarName
            | Self::RingNotAllowed { .. }
            | Self::CappedMismatch { .. }
            | Self::NotAdded { .. }
            | Self::DepositNotOnPlanet { .. }
            | Self::DigSitePresent { .. }
            | Self::DigSiteNotOnPlanet { .. }
            | Self::NoSpecBody { .. }
            | Self::InvalidCloudType { .. }
            | Self::AmbientSlotTaken { .. }
            | Self::AtCentre { .. }
            | Self::ParentMissing { .. }
            | Self::NotAWormhole { .. }
            | Self::HasNaturalWormhole { .. }
            | Self::MegastructureRefused { .. }
            | Self::NotAWormholePair { .. }
            | Self::WormholeEndMissing { .. }
            | Self::HoldsWormhole { .. }
            | Self::InvalidParent { .. }
            | Self::HasMoons { .. }
            | Self::FixedPlanetClass { .. }
            | Self::ColonyPlanetClass { .. }
            | Self::PlanetClassMismatch { .. }
            | Self::InnerRadiusTooSmall { .. }
            | Self::AlreadyInSystem { .. }
            | Self::NoBodies { .. }
            | Self::HoldsBody { .. }
            | Self::HoldsFleet { .. }
            | Self::FleetKept { .. }
            | Self::MegastructurePlanet { .. }
            | Self::RingSegment { .. }
            | Self::MegastructureClass { .. }
            | Self::PlanetModelIndex { .. }
            | Self::BodyHasMoons { .. }
            | Self::PlanetOccupied { .. }
            | Self::NoColony { .. }
            | Self::SystemKept { .. }
            | Self::SystemOwnerKept { .. }
            | Self::SystemHasColony { .. }
            | Self::NoOutpostDesign { .. }
            | Self::HoldsOutpost { .. }
            | Self::PlanetKept { .. }
            | Self::ColonyKept { .. }
            | Self::MegastructureKept { .. }
            | Self::EntityMismatch { .. }
            | Self::PrecursorProgressed { .. }
            | Self::NoPrecursorRegion { .. }
            | Self::PrecursorPlacesNothing { .. }
            | Self::PrecursorNeedsPlanet { .. }
            | Self::PrecursorTaken { .. }
            | Self::InverseOnly { .. }
            | Self::TurnedOff { .. }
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

    /// An edit that would leave something as it is, `message` saying how it already stands.
    pub(crate) fn unchanged(message: Message) -> Self {
        Self::Unchanged(message)
    }

    /// The refusal as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        let id = |id: &u32| id.to_string();
        match self {
            Self::UnknownSystem(system) => {
                Message::new("errors.op.unknown_system").arg("system", id(system))
            }
            Self::SystemExists(system) => {
                Message::new("errors.op.system_exists").arg("system", id(system))
            }
            Self::NullSystemId(system) => {
                Message::new("errors.op.null_system_id").arg("id", id(system))
            }
            Self::EmptyText { what } => {
                Message::new("errors.op.empty_text").arg("what", Message::new(what))
            }
            Self::InvalidText { what, text } => Message::new("errors.op.invalid_text")
                .arg("text", format!("{text:?}"))
                .arg("what", Message::new(what)),
            Self::ListedTwice { what, text } => Message::new("errors.op.listed_twice")
                .arg("text", format!("{text:?}"))
                .arg("what", Message::new(what)),
            Self::OnBody { body, error } => Message::new("errors.op.on_body")
                .arg("body", id(body))
                .arg("error", error.message()),
            Self::UnknownNebula(nebula) => {
                Message::new("errors.op.unknown_nebula").arg("nebula", nebula.to_string())
            }
            Self::SelfLane(system) => Message::new("errors.op.self_lane").arg("system", id(system)),
            Self::LaneExists(a, b) => Message::new("errors.op.lane_exists")
                .arg("a", id(a))
                .arg("b", id(b)),
            Self::NoSuchLane(a, b) => Message::new("errors.op.no_such_lane")
                .arg("a", id(a))
                .arg("b", id(b)),
            Self::LaneEndsDisagree(a, b) => Message::new("errors.op.lane_ends_disagree")
                .arg("a", id(a))
                .arg("b", id(b)),
            Self::PreventExists(a, b) => Message::new("errors.op.prevent_exists")
                .arg("a", id(a))
                .arg("b", id(b)),
            Self::PreventLinked(a, b) => Message::new("errors.op.prevent_linked")
                .arg("a", id(a))
                .arg("b", id(b)),
            Self::NotPrevented(a, b) => Message::new("errors.op.not_prevented")
                .arg("a", id(a))
                .arg("b", id(b)),
            Self::NoLanes(system) => Message::new("validation.isolated").arg("system", id(system)),
            Self::NotFinite => Message::new("errors.op.not_finite"),
            Self::InvalidLength { length, reason } => Message::new("errors.op.invalid_length")
                .arg("length", length.to_string())
                .arg("reason", reason.clone()),
            Self::InvalidRadius { radius, reason } => Message::new("errors.op.invalid_radius")
                .arg("radius", radius.to_string())
                .arg("reason", reason.clone()),
            Self::InvalidWeight { weight, reason } => Message::new("errors.op.invalid_weight")
                .arg("weight", weight.to_string())
                .arg("reason", reason.clone()),
            Self::DateRefused { date, reason } => Message::new("errors.op.date_refused")
                .arg("date", date.to_string())
                .arg("reason", reason.clone()),
            Self::ScriptedSpawn(system) => {
                Message::new("errors.op.scripted_spawn").arg("system", id(system))
            }
            Self::WeightAndScript => Message::new("errors.op.weight_and_script"),
            Self::InvalidSeatName(name) => {
                Message::new("errors.op.invalid_seat_name").arg("name", format!("{name:?}"))
            }
            Self::EnabledSeatPlayer => Message::new("errors.op.enabled_seat_player"),
            Self::FeZoneBlocked { anchor, blocker } => Message::new("errors.op.fe_zone_blocked")
                .arg("anchor", anchor)
                .arg("blocker", blocker),
            Self::FeZoneOffMap { anchor } => {
                Message::new("errors.op.fe_zone_off_map").arg("anchor", anchor)
            }
            Self::WormholeSelf(system) => {
                Message::new("errors.op.wormhole_self").arg("system", id(system))
            }
            Self::WormholePairInUse(pair) => {
                Message::new("errors.op.wormhole_pair_in_use").arg("pair", id(pair))
            }
            Self::FeLinkNoZone(system) => {
                Message::new("errors.op.fe_link_no_zone").arg("system", id(system))
            }
            Self::FeLinkSelf(system) => {
                Message::new("errors.op.fe_link_self").arg("system", id(system))
            }
            Self::FeLinkIdsExhausted => Message::new("errors.op.fe_link_ids_exhausted"),
            Self::FeLinkIdOutOfRange(link, most) => {
                Message::new("errors.op.fe_link_id_out_of_range")
                    .arg("id", link.to_string())
                    .arg("most", most.to_string())
            }
            Self::RandomValueOutOfRange(value, most) => {
                Message::new("errors.op.random_value_out_of_range")
                    .arg("value", value.to_string())
                    .arg("most", most.to_string())
            }
            Self::NoEntries => Message::new("errors.op.no_entries"),
            Self::AlreadyNormal => Message::new("errors.op.already_normal"),
            Self::EmptyBatch => Message::new("errors.op.empty_batch"),
            Self::NoPlanets => Message::new("errors.op.no_planets"),
            Self::NestedBatch => Message::new("errors.op.nested_batch"),
            Self::DuplicateSystem(system) => {
                Message::new("errors.op.duplicate_system").arg("system", id(system))
            }
            Self::DuplicateLane(a, b) => Message::new("errors.op.duplicate_lane")
                .arg("a", id(a))
                .arg("b", id(b)),
            Self::Parse { at, offset, reason } => Message::new("errors.op.parse")
                .arg("at", at.message())
                .arg("reason", reason)
                .arg("offset", offset.to_string()),
            Self::Unchanged(message) => message.clone(),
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
            Self::NoLGate => Message::new("errors.op.no_l_gate"),
            Self::LGateOpened => Message::new("errors.op.l_gate_opened"),
            Self::UnknownPlanet(body) => {
                Message::new("errors.op.unknown_planet").arg("body", id(body))
            }
            Self::NoStarBodies => Message::new("errors.op.no_star_bodies"),
            Self::NotABody { body, system } => Message::new("errors.op.not_a_body")
                .arg("body", id(body))
                .arg("system", id(system)),
            Self::DuplicatePlanet(body) => {
                Message::new("errors.op.duplicate_planet").arg("body", id(body))
            }
            Self::ZeroPlanetSize => Message::new("errors.op.zero_planet_size"),
            Self::ZeroLeaderLevel => Message::new("errors.op.zero_leader_level"),
            Self::LeaderKept { leader, reason } => Message::new("errors.op.leader_kept")
                .arg("leader", id(leader))
                .arg("reason", reason.clone()),
            Self::NoOwnedLeaders(country) => {
                Message::new("errors.op.no_owned_leaders").arg("country", id(country))
            }
            Self::NoEventModule(country) => {
                Message::new("errors.op.no_event_module").arg("country", id(country))
            }
            Self::UnknownSpecies(species) => {
                Message::new("errors.op.unknown_species").arg("species", id(species))
            }
            Self::NoEthics => Message::new("errors.op.no_ethics"),
            Self::ModifierPresent(body, modifier) => Message::new("errors.op.modifier_present")
                .arg("body", id(body))
                .arg("modifier", modifier),
            Self::ModifierAbsent(body, modifier) => Message::new("errors.op.modifier_absent")
                .arg("body", id(body))
                .arg("modifier", modifier),
            Self::ModifierDays => Message::new("errors.op.modifier_days"),
            Self::ModifierCopies(copies) => Message::new("errors.op.modifier_copies")
                .arg("n", *copies)
                .arg("max", MAX_MODIFIER_COPIES),
            Self::AnomalyPresent(body, anomaly) => Message::new("errors.op.anomaly_present")
                .arg("body", id(body))
                .arg("anomaly", anomaly),
            Self::AnomalyAbsent(body) => {
                Message::new("errors.op.anomaly_absent").arg("body", id(body))
            }
            Self::UnknownCountry(country) => {
                Message::new("errors.op.unknown_country").arg("country", id(country))
            }
            Self::NoMapColors(country) => {
                Message::new("errors.op.no_map_colors").arg("country", id(country))
            }
            Self::NoStoredResources(country) => {
                Message::new("errors.op.no_stored_resources").arg("country", id(country))
            }
            Self::NoEthos(country) => {
                Message::new("errors.op.no_ethos").arg("country", id(country))
            }
            Self::NoGovernment(country) => {
                Message::new("errors.op.no_government").arg("country", id(country))
            }
            Self::NotPreFtl(country) => {
                Message::new("errors.op.not_pre_ftl").arg("country", id(country))
            }
            Self::CivicPresent(country, civic) => Message::new("errors.op.civic_present")
                .arg("country", id(country))
                .arg("civic", civic),
            Self::CivicAbsent(country, civic) => Message::new("errors.op.civic_absent")
                .arg("country", id(country))
                .arg("civic", civic),
            Self::StandardSeat(seat) => Message::new("errors.op.standard_seat").arg("seat", seat),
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
            Self::TooClose {
                id: system,
                distance,
            } => Message::new("errors.op.too_close")
                .arg("system", id(system))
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
            Self::FixedNameNotAllowed(what) => {
                Message::new("errors.op.fixed_name_not_allowed").arg("what", Message::new(what))
            }
            Self::FixedStarName => Message::new("errors.op.fixed_name_not_allowed.star"),
            Self::RingNotAllowed(what) => {
                Message::new("errors.op.ring_not_allowed").arg("what", Message::new(what))
            }
            Self::CappedMismatch {
                initializer,
                other,
                capped,
            } => Message::new(match capped {
                true => "errors.op.capped_mismatch.capped",
                false => "errors.op.capped_mismatch.uncapped",
            })
            .arg("system", id(other))
            .arg("initializer", initializer),
            Self::NotAdded { kind, id: entity } => {
                let key = match kind {
                    AddedKind::System => "errors.op.not_added.system",
                    AddedKind::Planet => "errors.op.not_added.planet",
                    AddedKind::Megastructure => "errors.op.not_added.megastructure",
                };
                Message::new(key).arg("id", id(entity))
            }
            Self::UnknownDeposit(deposit) => {
                Message::new("errors.op.unknown_deposit").arg("deposit", id(deposit))
            }
            Self::DepositNotOnPlanet(deposit) => {
                Message::new("errors.op.deposit_not_on_planet").arg("deposit", id(deposit))
            }
            Self::DigSitePresent { body, site } => Message::new("errors.op.dig_site_present")
                .arg("body", id(body))
                .arg("site", id(site)),
            Self::UnknownDigSite(site) => {
                Message::new("errors.op.unknown_dig_site").arg("site", id(site))
            }
            Self::UnknownAmbientObject(object) => {
                Message::new("errors.op.unknown_ambient_object").arg("object", id(object))
            }
            Self::DigSiteNotOnPlanet(site) => {
                Message::new("errors.op.dig_site_not_on_planet").arg("site", id(site))
            }
            Self::UnknownEventTarget(target) => {
                Message::new("errors.op.unknown_event_target").arg("target", format!("{target:?}"))
            }
            Self::NoSpecBody { system, body } => Message::new("errors.op.no_spec_body")
                .arg("system", system.clone())
                .arg("body", body.clone()),
            Self::InvalidCloudType(kind) => {
                Message::new("errors.op.invalid_cloud_type").arg("kind", format!("{kind:?}"))
            }
            Self::AmbientSlotTaken(object) => {
                Message::new("errors.op.ambient_slot_taken").arg("object", id(object))
            }
            Self::AtCentre(body) => Message::new("errors.op.at_centre").arg("body", id(body)),
            Self::ParentMissing { body, parent } => Message::new("errors.op.parent_missing")
                .arg("body", id(body))
                .arg("parent", id(parent)),
            Self::UnknownWormhole(wormhole) => {
                Message::new("errors.op.unknown_wormhole").arg("wormhole", id(wormhole))
            }
            Self::NotAWormhole { wormhole, kind } => Message::new("errors.op.not_a_wormhole")
                .arg("wormhole", id(wormhole))
                .arg("kind", kind),
            Self::HasNaturalWormhole { system, kind } => {
                Message::new("errors.op.has_natural_wormhole")
                    .arg("system", id(system))
                    .arg("kind", kind)
            }
            Self::MegastructureRefused { kind, reason } => {
                kind.refusal().arg("reason", reason.message())
            }
            Self::NotAWormholePair(a, b) => Message::new("errors.op.not_a_wormhole_pair")
                .arg("a", id(a))
                .arg("b", id(b)),
            Self::WormholeEndMissing { system, partner } => {
                Message::new("errors.op.wormhole_end_missing")
                    .arg("system", id(system))
                    .arg("partner", id(partner))
            }
            Self::HoldsWormhole(system) => {
                Message::new("errors.op.holds_wormhole").arg("system", id(system))
            }
            Self::InvalidParent { reason } => reason.clone(),
            Self::HasMoons(body) => Message::new("errors.op.has_moons").arg("body", id(body)),
            Self::FixedPlanetClass(class) => {
                Message::new("errors.op.fixed_planet_class").arg("class", class)
            }
            Self::ColonyPlanetClass { body, class } => {
                Message::new("errors.op.colony_planet_class")
                    .arg("body", id(body))
                    .arg("class", class)
            }
            Self::PlanetClassMismatch { body, class, from } => {
                Message::new("errors.op.planet_class_mismatch")
                    .arg("body", id(body))
                    .arg("class", class)
                    .arg("from", from)
            }
            Self::UnknownBelt { system, index } => Message::new("errors.op.unknown_belt")
                .arg("system", id(system))
                .arg("index", index.to_string()),
            Self::InnerRadiusTooSmall { least } => {
                Message::new("errors.op.inner_radius_too_small").arg("least", format!("{least:.2}"))
            }
            Self::AlreadyInSystem { body, system } => Message::new("errors.op.already_in_system")
                .arg("body", id(body))
                .arg("system", id(system)),
            Self::NoBodies(system) => Message::new("errors.op.no_bodies").arg("system", id(system)),
            Self::HoldsBody { system, body } => Message::new("errors.op.holds_body")
                .arg("system", id(system))
                .arg("body", id(body)),
            Self::HoldsFleet { system, fleet } => Message::new("errors.op.holds_fleet")
                .arg("system", id(system))
                .arg("fleet", id(fleet)),
            Self::FleetKept { fleet, reason } => Message::new("errors.op.fleet_kept")
                .arg("fleet", id(fleet))
                .arg("reason", reason.clone()),
            Self::MegastructurePlanet(body) => {
                Message::new("errors.op.megastructure_planet").arg("body", id(body))
            }
            Self::RingSegment(body) => Message::new("errors.op.ring_segment").arg("body", id(body)),
            Self::MegastructureClass(body) => {
                Message::new("errors.op.megastructure_class").arg("body", id(body))
            }
            Self::PlanetModelIndex {
                body,
                entity,
                class,
                models,
            } => Message::new("errors.op.planet_model_index")
                .arg("n", *models)
                .arg("class", class)
                .arg("body", id(body))
                .arg("entity", id(entity)),
            Self::BodyHasMoons(body) => {
                Message::new("errors.op.body_has_moons").arg("body", id(body))
            }
            Self::PlanetOccupied {
                body,
                owner,
                controller,
            } => Message::new("errors.op.planet_occupied")
                .arg("body", id(body))
                .arg("owner", id(owner))
                .arg("controller", id(controller)),
            Self::NoColony(body) => Message::new("errors.op.no_colony").arg("body", id(body)),
            Self::SystemKept { system, reason } => Message::new("errors.op.system_kept")
                .arg("system", id(system))
                .arg("reason", reason.clone()),
            Self::SystemOwnerKept { system, reason } => Message::new("errors.op.system_owner_kept")
                .arg("system", system.clone())
                .arg("reason", reason.clone()),
            Self::SystemHasColony(system) => {
                Message::new("errors.op.system_has_colony").arg("system", system.clone())
            }
            Self::NoOutpostDesign { empire, system } => Message::new("errors.op.no_outpost_design")
                .arg("empire", empire.clone())
                .arg("system", system.clone()),
            Self::HoldsOutpost(system) => {
                Message::new("errors.op.holds_outpost").arg("system", system.clone())
            }
            Self::PlanetKept { body, reason } => Message::new("errors.op.planet_kept")
                .arg("body", id(body))
                .arg("reason", reason.clone()),
            Self::ColonyKept { body, reason } => Message::new("errors.op.colony_kept")
                .arg("body", id(body))
                .arg("reason", reason.clone()),
            Self::MegastructureKept {
                megastructure,
                edit,
                reason,
            } => Message::new(match edit {
                MegastructureEdit::Delete => "errors.op.megastructure_kept.delete",
                MegastructureEdit::Move => "errors.op.megastructure_kept.move",
                MegastructureEdit::SetType => "errors.op.megastructure_kept.set_type",
            })
            .arg("megastructure", id(megastructure))
            .arg("reason", reason.clone()),
            Self::UnknownEntity { table, id: entity } => {
                Message::new("errors.op.unknown_entity").arg("entity", table.message(*entity))
            }
            Self::EntityMismatch { table, id: entity } => {
                Message::new("errors.op.entity_mismatch").arg("entity", table.message(*entity))
            }
            Self::PrecursorProgressed { name, progress, .. } => {
                Message::new("errors.op.precursor_progressed")
                    .arg("name", name.clone())
                    .arg("progress", progress.clone())
            }
            Self::NoPrecursorRegion(flag) => {
                Message::new("errors.op.no_precursor_region").arg("flag", flag)
            }
            Self::PrecursorPlacesNothing(precursor) => {
                Message::new("errors.op.precursor_places_nothing").arg("precursor", precursor)
            }
            Self::PrecursorNeedsPlanet(precursor) => {
                Message::new("errors.op.precursor_needs_planet").arg("precursor", precursor)
            }
            Self::PrecursorTaken { refusal, .. } => refusal.clone(),
            Self::InverseOnly(op) => Message::new("errors.op.inverse_only").arg("op", *op),
            Self::TurnedOff {
                harm,
                version,
                fixed_by_update,
                issue,
            } => {
                let key = match (harm, version, fixed_by_update) {
                    (Harm::Crash, Some(_), false) => "errors.op.turned_off.crash.game",
                    (Harm::Crash, Some(_), true) => "errors.op.turned_off.crash.game_update",
                    (Harm::Crash, None, false) => "errors.op.turned_off.crash.app",
                    (Harm::Crash, None, true) => "errors.op.turned_off.crash.app_update",
                    (Harm::Lost, Some(_), false) => "errors.op.turned_off.lost.game",
                    (Harm::Lost, Some(_), true) => "errors.op.turned_off.lost.game_update",
                    (Harm::Lost, None, false) => "errors.op.turned_off.lost.app",
                    (Harm::Lost, None, true) => "errors.op.turned_off.lost.app_update",
                    (Harm::Wrong, Some(_), false) => "errors.op.turned_off.wrong.game",
                    (Harm::Wrong, Some(_), true) => "errors.op.turned_off.wrong.game_update",
                    (Harm::Wrong, None, false) => "errors.op.turned_off.wrong.app",
                    (Harm::Wrong, None, true) => "errors.op.turned_off.wrong.app_update",
                    (Harm::Unchecked, _, _) => "errors.op.turned_off.unchecked",
                };
                let mut message = Message::new(key);
                if let Some(version) = version {
                    message = message.arg("version", version);
                }
                // The text leaves the issue out: the app links to it.
                if let Some(issue) = issue {
                    message = message.arg("issue", issue.to_string());
                }
                message
            }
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
    Planet,
    Megastructure,
}

/// What [`OpError::MegastructureRefused`] turns away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusedStructure {
    Habitat,
    RingWorld,
    /// The planet [`crate::ops::Op::AddSpawnedPlanet`] writes back.
    Planet,
    /// A megastructure of this type.
    Type(String),
}

impl RefusedStructure {
    /// The refusal of adding it, for its argument `reason`.
    fn refusal(&self) -> Message {
        match self {
            Self::Habitat => Message::new("errors.op.megastructure_refused.habitat"),
            Self::RingWorld => Message::new("errors.op.megastructure_refused.ring_world"),
            Self::Planet => Message::new("errors.op.megastructure_refused.planet"),
            Self::Type(kind) => {
                Message::new("errors.op.megastructure_refused.type").arg("kind", kind)
            }
        }
    }
}

/// Why an add of a megastructure, a habitat or a ring world is refused. Each reason names
/// what the caller needs to word it for the player; [`Self::message`] gives the core's own text.
#[derive(Debug, Clone, PartialEq)]
pub enum MegastructureRefusal {
    /// The system, named `place`, already has a bypass of type `kind`.
    BypassPresent { place: Message, kind: String },
    /// Planet `body`, named `planet`, has megastructure row `row`, or with none, the flag the
    /// game sets on a body a megastructure was built at.
    HoldsMegastructure {
        body: u32,
        planet: Message,
        row: Option<u32>,
    },
    /// Planet `body`, named `planet`, has the flag `has_orbital` the game sets on a body an
    /// orbital stands at, and the game keeps one orbital to a body.
    HoldsOrbital { body: u32, planet: Message },
    /// Planet `body`, named `planet`, orbits planet `parent`, named `orbits`, and no habitat
    /// or other spawned planet goes round a body that does.
    RoundSatellite {
        body: u32,
        planet: Message,
        parent: u32,
        orbits: Message,
    },
    /// The system, named `place`, has no star for a ring world to stand round.
    NoStar { place: Message },
    /// The system, named `place`, has `count` stars, and a ring world stands round one.
    ManyStars { place: Message, count: usize },
    /// `part` of the system named `place` is part of a ring world at `orbit`, within the slack
    /// of a radius the new ring stands at.
    RingOverlap {
        place: Message,
        part: RingPart,
        orbit: f64,
    },
    /// Any other reason, as the core words it.
    Other(Message),
}

/// What part of a ring world stands in a new ring's way.
#[derive(Debug, Clone, PartialEq)]
pub enum RingPart {
    /// Planet `planet`, named `name`.
    Segment {
        planet: u32,
        name: Message,
    },
    Row {
        megastructure: u32,
        kind: String,
    },
}

impl MegastructureRefusal {
    /// The reason as the player reads it.
    pub fn message(&self) -> Message {
        match self {
            Self::BypassPresent { place, kind } => Message::new("errors.refusal.bypass_present")
                .arg("place", place.clone())
                .arg("kind", kind),
            Self::HoldsMegastructure {
                planet,
                row: Some(row),
                ..
            } => Message::new("errors.refusal.holds_megastructure")
                .arg("planet", planet.clone())
                .arg("row", row.to_string()),
            Self::HoldsMegastructure {
                planet, row: None, ..
            } => Message::new("errors.refusal.megastructure_built").arg("planet", planet.clone()),
            Self::HoldsOrbital { planet, .. } => {
                Message::new("errors.refusal.holds_orbital").arg("planet", planet.clone())
            }
            Self::RoundSatellite { planet, orbits, .. } => {
                Message::new("errors.refusal.round_satellite")
                    .arg("planet", planet.clone())
                    .arg("orbits", orbits.clone())
            }
            Self::NoStar { place } => {
                Message::new("errors.refusal.no_star").arg("place", place.clone())
            }
            Self::ManyStars { place, count } => Message::new("errors.refusal.many_stars")
                .arg("place", place.clone())
                .count(*count),
            Self::RingOverlap {
                place,
                part: RingPart::Segment { name, .. },
                orbit,
            } => Message::new("errors.refusal.ring_segment")
                .arg("name", name.clone())
                .arg("place", place.clone())
                .arg("orbit", crate::number(*orbit)),
            Self::RingOverlap {
                place,
                part:
                    RingPart::Row {
                        megastructure,
                        kind,
                    },
                orbit,
            } => Message::new("errors.refusal.ring_row")
                .arg("megastructure", megastructure.to_string())
                .arg("kind", kind)
                .arg("place", place.clone())
                .arg("orbit", crate::number(*orbit)),
            Self::Other(reason) => reason.clone(),
        }
    }
}

impl fmt::Display for MegastructureRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message().fmt(f)
    }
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

/// Who has a precursor whose global flag, which keeps it to one empire of a galaxy, the
/// galaxy holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrecursorTaker {
    /// The empire holding its intro flag.
    Given(u32),
    /// The empire whose origin chose it before the survey, which the intro still goes to.
    Reserved(u32),
    /// No empire shows it.
    Unknown,
}

/// The edit [`OpError::MegastructureKept`] turns away from a megastructure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MegastructureEdit {
    Delete,
    Move,
    SetType,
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
