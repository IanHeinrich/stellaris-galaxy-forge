//! The op vocabulary: every edit the editor can make, and the row that says what each reaches.

use serde::{Deserialize, Serialize};
use strum::{EnumDiscriminants, EnumString, IntoStaticStr, VariantNames};
use ts_rs::TS;

use crate::date::GameDate;
use crate::format::save::system_spec::SystemSpec;
use crate::format::scenario::{FeLinkFlags, FeZone};
use crate::message::Message;
use crate::ops::OpError;
use crate::ops::payload::*;
use crate::ops::planet_class::*;
use crate::projections::galaxy::{LGateOutcome, SpawnScript};
use crate::views::leader_roster::{NewLeader, NewParagon};
use crate::views::{DocumentKind, OrbitPlacement};

#[derive(
    Debug,
    Clone,
    PartialEq,
    Serialize,
    Deserialize,
    TS,
    IntoStaticStr,
    VariantNames,
    EnumDiscriminants,
)]
#[strum_discriminants(name(OpKind), vis(pub(crate)), derive(EnumString))]
#[ts(export)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum Op {
    MoveSystem {
        system: u32,
        x: f64,
        y: f64,
    },
    AddLane {
        a: u32,
        b: u32,
        bridge: bool,
    },
    /// Several lanes from one system as one op: `from`'s new entries are written together, in the
    /// order given, and a system listed twice in `to` is refused.
    AddLanes {
        from: u32,
        to: Vec<(u32, bool)>,
    },
    RemoveLane {
        a: u32,
        b: u32,
    },
    /// Several lanes of one system as one op, `from`'s entries taken out together.
    RemoveLanes {
        from: u32,
        to: Vec<u32>,
    },
    IsolateSystem {
        system: u32,
    },
    /// Several systems moved as one; every lane touching any of them gets its length
    /// recomputed from the new positions of both ends.
    MoveSystems {
        moves: Vec<SystemMove>,
    },
    /// Two systems trade places on the map. Each spot keeps its lanes, with their lengths and
    /// bridge flags, so a lane between the two stays; everything else a system holds goes with it.
    /// The same system twice and an unknown system are refused.
    SwapSystems {
        system: u32,
        with: u32,
    },
    /// Several unrelated lanes as one op, each system's new entries written together. A lane listed
    /// twice, either way round, is refused.
    AddLanePairs {
        lanes: Vec<LanePair>,
    },
    /// Several unrelated lanes taken out as one op, each system's entries together.
    RemoveLanePairs {
        lanes: Vec<(u32, u32)>,
    },
    /// Every lane touching any of `systems`; a lane between two of them is removed once.
    /// Systems without lanes are allowed, but the op refuses with
    /// [`OpError::NoLanes`] (naming the first id) when no lane is removed at all.
    IsolateSystems {
        systems: Vec<u32>,
    },
    /// One lane's length rewritten to the `floor(distance)` the generator writes, on both ends;
    /// refuses with [`OpError::AlreadyNormal`] when it already stands there.
    NormaliseLaneLength {
        a: u32,
        b: u32,
    },
    /// Every lane touching one of `systems` whose length is not `floor(distance)`,
    /// rewritten to it as an integer; refuses with [`OpError::AlreadyNormal`] when none is stale.
    NormaliseLaneLengths {
        systems: Vec<u32>,
    },
    /// The `index`th nebula's centre. Nothing else moves: a save rewrites the member lists to what
    /// the radius now covers, and lane lengths are untouched.
    MoveNebula {
        index: usize,
        x: f64,
        y: f64,
    },
    /// A new nebula, which lands last and so takes the index `nebulae.len()`. `name` is
    /// the save's `key=` or the scenario's `name =`, empty when `None`. Every system its
    /// radius reaches joins it.
    AddNebula {
        x: f64,
        y: f64,
        radius: f64,
        name: Option<String>,
    },
    /// The `index`th nebula; its members join whatever other cloud covers them. Later nebulae
    /// renumber, so a held index is stale afterwards.
    RemoveNebula {
        index: usize,
    },
    /// The `index`th nebula's radius, about its fixed centre.
    SetNebulaRadius {
        index: usize,
        radius: f64,
    },
    /// The `index`th nebula's name, written as it stands: a cloud named by a localisation key is
    /// left naming the text instead. Empty is refused.
    RenameNebula {
        index: usize,
        name: String,
    },
    /// `systems` turned together by `degrees` about `pivot`, a point in the galaxy's coordinates.
    /// Positive degrees turn clockwise as the galaxy map shows it, which mirrors the file's x axis:
    /// a quarter turn about (0, 0) takes a system at (0, 10) to (10, 0). With `nebulae`, each
    /// nebula whose centre lies in or on the convex hull of the systems turns with them. It is
    /// applied as an [`Op::MoveSystems`] and then an [`Op::MoveNebula`] per nebula. An empty list,
    /// a system listed twice or missing, a number that is not finite, and a turn that leaves
    /// everything where it stands are refused.
    RotateSystems {
        systems: Vec<u32>,
        pivot: (f64, f64),
        degrees: f64,
        nebulae: bool,
    },
    /// A new `system` statement, its id `system` defaulting to one past the highest held. Scenario
    /// documents only; a save adds a system through [`Op::AddSystemFromSpec`]. A weight and a
    /// script together are refused (see [`Op::SetSpawnScript`]).
    AddSystem {
        system: Option<u32>,
        x: f64,
        y: f64,
        name: Option<String>,
        initializer: Option<String>,
        spawn_weight: Option<f64>,
        #[serde(default)]
        spawn_script: Option<SpawnScript>,
    },
    /// A scenario system and every hyperlane statement naming it, `prevent_hyperlane` included.
    ///
    /// In a save, only a system [`Op::AddSystemFromSpec`] added since the file was opened, with its
    /// bodies, megastructures and lanes. The systems added after it take the id below their own, so
    /// that ids stay dense. A system with a wormhole pair, whether removed or renumbered, is
    /// refused, and so is a removed system a fleet of the save stands in.
    RemoveSystem {
        system: u32,
    },
    /// Several systems as one op, each following the [`Op::AddSystem`] rules with its id given. An
    /// id listed twice is refused. Scenario documents only.
    AddSystems {
        systems: Vec<NewSystem>,
    },
    /// Several systems as one undo step, each as [`Op::RemoveSystem`]; a statement naming two of
    /// them is removed once. An id listed twice is refused.
    RemoveSystems {
        systems: Vec<u32>,
    },
    /// A save system the file held when it was opened, deleted with everything in it, as the game's
    /// `remove_system` leaves one a month on. Every id the file held stays as it is, and a system
    /// added later takes the id past the last, never the tombstone's. Refused are an empire's
    /// capital, a nomad empire's capital arkship, an empire's starting system, because deleting one
    /// has not been tried in game, and a wormhole or megastructure added since the file was opened.
    /// A system added since the file was opened goes as [`Op::RemoveSystem`] takes it. Save
    /// documents from Stellaris 4.6 only.
    DeleteSystem {
        system: u32,
    },
    /// A save system handed to another empire, given to one where none owns it, or left to no
    /// empire with a `country` of `None`. A system is owned by the empire holding its first
    /// starbase. A new owner gets what the old one holds there, or builds an outpost to its own
    /// design where nobody owns the system; with no new owner, the old one's starbases and stations
    /// go. Leaving a system to no empire is refused where the owner has a colony, occupied or not,
    /// or its capital arkship, and an outpost for an empire with no outpost design. Save documents
    /// from Stellaris 4 only.
    SetSystemOwner {
        system: u32,
        /// Written out even when `None`: a payload that lacks the key is refused, since no
        /// owner takes stations away.
        #[serde(with = "Option")]
        #[ts(as = "Option<u32>")]
        country: Option<u32>,
    },
    /// A system's name. In a scenario, the `name` of its `system` statement; empty takes the
    /// statement away, and the game names the system. In a save, only a system
    /// [`Op::AddSystemFromSpec`] added since the file was opened, with the names of its star,
    /// planets and moons; empty is refused.
    RenameSystem {
        system: u32,
        name: String,
    },
    /// The system's `initializer`, which `None` removes. The `spawn_weight` beside it is
    /// not touched: only [`Op::SetSpawnWeight`] writes one. Scenario documents only.
    SetInitializer {
        system: u32,
        initializer: Option<String>,
    },
    /// One header key, scenario documents only: `value` is the raw text right of `=`, and `None`
    /// removes the statement. A repeated key is read and written at its first statement, the one
    /// the game takes.
    SetHeaderField {
        key: String,
        value: Option<String>,
    },
    /// Several header keys as one undo step, each as [`Op::SetHeaderField`] with `Some`. A key
    /// listed twice is refused. Scenario documents only.
    SetHeaderKeys {
        entries: Vec<(String, String)>,
    },
    /// Every statement of one repeated header key as one undo step: one per value, in order, where
    /// the first stood, none when `values` is empty. Each value is the raw text right of `=`.
    /// Scenario documents only.
    SetHeaderList {
        key: String,
        values: Vec<String>,
    },
    /// The `base` of a system's `spawn_weight`: `None` removes it, and the statement with it when
    /// no `modifier` remains. Scenario documents only.
    SetSpawnWeight {
        system: u32,
        base: Option<f64>,
    },
    /// The scripted seat a system's `spawn_weight` states; `None` removes the statement. A system
    /// with no `initializer` gets one of the game's random empire starts. Scenario documents only.
    SetSpawnScript {
        system: u32,
        script: Option<SpawnScript>,
    },
    /// The Paint a Galaxy fallen empire zone a system anchors; `None` clears it. A zone
    /// whose ring holds another system, or whose centre lies off the map, is refused: the
    /// mod builds the fallen empire's systems in that ring. Scenario documents only.
    SetFeZone {
        system: u32,
        zone: Option<FeZone>,
    },
    /// The Paint a Galaxy wormhole pair joining `a` and `b`; `None` unpairs both. The two must
    /// differ and exist, and a number another system carries is refused. Scenario documents only.
    SetWormholePair {
        a: u32,
        b: u32,
        pair: Option<u32>,
    },
    /// Several systems' wormhole pairs, each set exactly as given, so that the two ends of a pair
    /// may hold different numbers or one of them none. Scenario documents only.
    SetWormholeEnds {
        entries: Vec<(u32, Option<u32>)>,
    },
    /// The systems Paint a Galaxy lays a hyperlane from into the zone `anchor` anchors, empty to
    /// clear; `anchor` must anchor a zone and may not be in `linked`. Scenario documents only.
    SetFeLinks {
        anchor: u32,
        linked: Vec<u32>,
    },
    /// Several systems' custom connection flags, each set exactly as given, even to a state the mod
    /// reads oddly, such as the custom flag without an id. Scenario documents only.
    SetFeLinkFlags {
        entries: Vec<(u32, FeLinkFlags)>,
    },
    /// Whether the game treats a system as an empire's home, which the plain profile writes on a
    /// seat it gives one of the game's ordinary systems. A system already as asked is refused; one
    /// holding only some of the statements is not marked, so marking it writes them whole. Scenario
    /// documents only.
    SetHomeSystem {
        system: u32,
        home: bool,
    },
    /// One `prevent_hyperlane` statement, barring the generator from linking `a` and `b`.
    /// A pair the file already links is refused: a file that both lays and forbids a lane
    /// leaves the generator undefined, so the lane goes first. Scenario documents only.
    PreventLane {
        a: u32,
        b: u32,
    },
    /// Every `prevent_hyperlane` naming `a` and `b`, whichever way round. Scenario
    /// documents only.
    AllowLane {
        a: u32,
        b: u32,
    },
    /// The L-Cluster outcome a save's global flags hold: every outcome flag goes, and the
    /// chosen outcome's flags are written dated like `game_started`. Refused for a galaxy
    /// with no L-Gate and once a gate has opened. Save documents only.
    SetLGateOutcome {
        outcome: LGateOutcome,
    },
    /// One setting in a save's top-level `galaxy` block, which the game goes on reading after the
    /// game has started. A word that would break the file's syntax and the value the setting
    /// already has are refused. A number outside the setup screen's range, a year that has passed
    /// and a word the editor doesn't know are written. Save documents only.
    SetGalaxySetting {
        setting: GalaxySetting,
    },
    /// The save's date, in the gamestate and in `meta`, with every dated value moved by the same
    /// days, so ages, history and deadlines keep their distance from today. A move that would put a
    /// dated value on one of the dates the game writes for "never" is refused, because the next
    /// move could not tell the two apart. Save documents only.
    SetDate {
        date: GameDate,
    },
    /// A save system's `star_class` and the `planet_class` of each of its star bodies, each written
    /// as given. Which bodies are stars and what they become is the caller's to say from the
    /// install's star classes; each must be one the system lists, once. A body whose class changes
    /// loses its own landscape, its `picture`, as in [`Op::SetBodyClass`]. Save documents only.
    SetStarClass {
        system: u32,
        class: String,
        bodies: Vec<StarBody>,
    },
    /// A save planet's `planet_size`, star bodies included, written as given: nothing holds it to
    /// the range its class allows. Zero is refused. Save documents only.
    SetBodySize {
        body: u32,
        size: u32,
    },
    /// A save planet's timed `modifier`: one item per entry of `days`, each lasting that many days
    /// or `-1` for ever. With `feature`, a planet feature (`pm_*`) whose static modifier `modifier`
    /// is, the planet gets that too, and `days` may be empty. Each of `flags` the planet lacks is
    /// set, dated the save's date. A system's star is refused, and so are a modifier
    /// the planet has, days of 0, more than `MAX_MODIFIER_COPIES` items, a flag that is not an
    /// identifier or is listed twice and a save before Stellaris 4.0. Save documents only.
    AddBodyModifier {
        body: u32,
        modifier: String,
        days: Vec<i32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        feature: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(optional, as = "Option<Vec<PlanetFlag>>")]
        flags: Vec<PlanetFlag>,
    },
    /// Every timed item naming `modifier` on a save planet, permanent or not, with `feature` every
    /// line naming that, and each of `flags` the planet holds. A system's star is refused, and so
    /// are a planet with neither the modifier nor the feature, an item whose days are not a number,
    /// a flag that is not an identifier or is listed twice and a save before Stellaris 4.0. Save
    /// documents only.
    RemoveBodyModifier {
        body: u32,
        modifier: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        feature: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(optional, as = "Option<Vec<PlanetFlag>>")]
        flags: Vec<PlanetFlag>,
    },
    /// A save planet's anomaly of type `category`, found by the player when the player has surveyed
    /// the planet. A star takes one as any body does. A planet that has an anomaly is refused, and
    /// so is a save before Stellaris 4.0. Save documents only.
    AddAnomaly {
        body: u32,
        category: String,
    },
    /// A save planet's anomaly, and the planet from every country's `events.anomalies`, the list
    /// going with its last planet. A planet without one is refused, and so is a save before
    /// Stellaris 4.0. Save documents only.
    RemoveAnomaly {
        body: u32,
    },
    /// Whether save country `country`, of any type, has surveyed planet, moon or star `body`. No
    /// anomaly is rolled and no survey event runs; found anomalies, stations and colonies stay. The
    /// game reads every body of a system the country owns as surveyed, whatever this writes. An
    /// unknown country, an unknown body and a body that is that way already are refused, and so is
    /// a save before Stellaris 3.10, whose countries list their surveys in `surveyed={ 0 1 2 }`.
    /// Save documents only.
    SetSurveyed {
        country: u32,
        body: u32,
        surveyed: bool,
    },
    /// [`Op::SetSurveyed`] for several bodies, with the country's list rewritten once however many
    /// there are. Bodies that are that way already are passed over, and it is refused when all of
    /// them are. Save documents only.
    SetSurveyedBodies {
        country: u32,
        bodies: Vec<u32>,
        surveyed: bool,
    },
    /// A system revealed to save country `country`, of any type: its id last in the country's
    /// `visited_objects`, and nothing else. On load the game, seen on 4.6.2 only, builds the rest
    /// of what the country knows from that list: `terra_incognita`, `intel_level` and
    /// `highest_intel_level`. A country without the list gets one. An unknown country, an unknown
    /// system and one the country has visited are refused. Save documents only.
    AddVisitedSystem {
        country: u32,
        system: u32,
    },
    /// [`Op::AddVisitedSystem`] for several systems, in the order given, with the country's list
    /// rewritten once however many there are. Systems the country has visited are passed over, and
    /// it is refused when it has visited all of them. Save documents only.
    AddVisitedSystems {
        country: u32,
        systems: Vec<u32>,
    },
    /// An empire's map border and fill, the fifth and sixth entries of its `flag.colors`, which the
    /// game paints its territory in only under `flag.use_map_color=yes`. `Some` writes both and
    /// turns that on; `None` turns it off and mirrors the first two flag colours into them, as the
    /// game does. Needs the six-entry list Stellaris 4.5 writes. Save documents only.
    SetEmpireMapColors {
        country: u32,
        colors: Option<MapColorPair>,
    },
    /// An empire's flag: its emblem, its background file and the first two entries of
    /// `flag.colors`, each written as given. Without `flag.use_map_color=yes`, a fifth or sixth
    /// entry that matched the first or second follows it, as the game keeps them. The player's
    /// empire has its flag in the save's `meta` rewritten the same way, which the load screen
    /// draws. Save documents only.
    SetEmpireFlag {
        country: u32,
        flag: EmpireFlag,
    },
    /// A pre-FTL country's age, as the game's `set_pre_ftl_age_effect` leaves one, its new
    /// buildings aside. Without a `start`, for an age the install does not know, only the age, its
    /// flag and the progress to the next one are written. The capital's buildings and jobs stay the
    /// old age's until the game sets the next one. Refused for an unknown country, a key that is
    /// not an identifier and, with [`OpError::Unchanged`], the age the country has already. Save
    /// documents only, and Stellaris 4.x ones for a start with deposits.
    SetPreFtlAge {
        country: u32,
        /// The age's key, `bronze_age`.
        age: String,
        /// The age's name, for the description only; without it the description names `age`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        name: Option<String>,
        /// What the age brings; filled from the install.
        #[serde(default, skip_serializing_if = "PreFtlAgeStart::is_empty")]
        #[ts(optional, as = "Option<PreFtlAgeStart>")]
        start: PreFtlAgeStart,
    },
    /// A pre-FTL country, its colonies and its fleets, as the game leaves them the month after the
    /// colony is destroyed. The planet stays, as a tomb world with [`PreFtlRemains::TombWorld`].
    /// Refused for an unknown country, a country whose `type` is not `primitive`, whose sectors
    /// would be left naming a dead country, and what [`Op::RemoveColony`] refuses. Stellaris 4.x
    /// save documents only.
    DeletePreFtl {
        country: u32,
        leave: PreFtlRemains,
    },
    /// An empire's name, which the game then shows as typed. The player's empire is renamed in the
    /// save's header and its `meta` too, which the load screen lists the save under. The adjective,
    /// species names and homeworld name stay. Empty is refused, and so is a name that changes
    /// nothing. Save documents only.
    RenameEmpire {
        country: u32,
        name: String,
    },
    /// What an empire has of one resource. A country without an economy, such as a pre-FTL
    /// civilisation, an amount that is not finite, a resource that is not an identifier and the
    /// amount it has already are refused. An amount below 0 or over the empire's storage and a
    /// resource the install does not know are not, because the game loads them. Save documents
    /// only.
    SetStoredResource {
        country: u32,
        resource: String,
        amount: f64,
        /// The resources the game lists before `resource`; filled from the install's definition
        /// order.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(optional, as = "Option<Vec<String>>")]
        after: Vec<String>,
    },
    /// A living leader's `level`. In a Stellaris 4.x save, and but for an envoy, a raise adds trait
    /// picks and lowering takes as many of the waiting ones back; a raise that starts the picks
    /// offers `offer`. A level of 0, one past 32 bits with a sign, a leader the save does not hold
    /// or keeps as dead, the level it has already and an `offer` with a key that is not an
    /// identifier are refused; a level over the top one is not, because the game loads it. Save
    /// documents only.
    SetLeaderLevel {
        leader: u32,
        level: u32,
        /// The traits the leader picks from first; rolled from the install.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(optional, as = "Option<Vec<String>>")]
        offer: Vec<String>,
    },
    /// A living leader's age on the save's date. An age the save would store past 32 bits with a
    /// sign, a leader the save does not hold or keeps as dead and the age it has already are
    /// refused. Save documents only.
    SetLeaderAge {
        leader: u32,
        age: u32,
    },
    /// A living leader's name as typed: the `full_names` of its `name`, and of the copy the
    /// `design` of a leader made in the empire creator has. Its `regnal_number` and
    /// `use_full_regnal_name` stay. A leader the save does not hold or keeps as dead, an empty
    /// name, one that cannot be quoted, the literal name it has already and a save that writes a
    /// `first_name` instead, such as a 3.4 one, are refused. Save documents only.
    RenameLeader {
        leader: u32,
        name: String,
    },
    /// What an empire believes: the whole set of its `ethos`. How many points a set may cost and
    /// which ethics exclude each other are rules of the install, so no set is refused for those. An
    /// empty set, a repeated ethic, one that is not an identifier, the set it has already and a
    /// country with no ethos, such as a space creature, are. Save documents only.
    SetEmpireEthics {
        country: u32,
        ethics: Vec<String>,
    },
    /// A civic written last in an empire's `government.civics`, whether or not the empire meets its
    /// requirements, because the game keeps one that is not met and leaves it inactive. The date of
    /// the next reform and the council stay as they are. A civic it has, one that is not an
    /// identifier and a country with no government are refused. Save documents only.
    AddCivic {
        country: u32,
        civic: String,
    },
    /// A civic taken out of an empire's government, with the council seat it brings where `seat`
    /// names it; the leader who sat there stays with the empire. A `seat` the empire does not have
    /// changes nothing. A civic it lacks, a `seat` every council has, such as the head of research,
    /// and a country with no government are refused. Save documents only.
    RemoveCivic {
        country: u32,
        civic: String,
        /// The councillor type the civic brings; filled from the install's councillors.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        seat: Option<String>,
    },
    /// A trait a living leader gains, in place of the lower tiers of it in `replaces`. The game
    /// runs no `on_gained_effect` for it. Whether the leader could gain the trait in the game is
    /// not asked, because the game keeps and lists one of another class, one whose opposite the
    /// leader has and one past the usual number. A trait it has already, a key that is not an
    /// identifier and a leader the save does not hold or keeps as dead are refused. Stellaris 4.x
    /// save documents only.
    AddLeaderTrait {
        leader: u32,
        r#trait: String,
        /// The lower tiers of `trait`, held or not; filled from the install.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(optional, as = "Option<Vec<String>>")]
        replaces: Vec<String>,
    },
    /// A trait a living leader loses, with every line that names it. One it does not have, a key
    /// that is not an identifier and a leader the save does not hold or keeps as dead are refused.
    /// Stellaris 4.x save documents only.
    RemoveLeaderTrait {
        leader: u32,
        r#trait: String,
    },
    /// A trait a species gains. Every pop of that species has it, in every empire, and no other
    /// species of its family does. Whether the species could have the trait in the game is not
    /// asked, because the game keeps opposites, a trait of another archetype and any number of
    /// traits. A trait it has already, a key that is not an identifier and a species the save does
    /// not hold are refused. Save documents only.
    AddSpeciesTrait {
        species: u32,
        r#trait: String,
    },
    /// A trait a species loses, with every line that names it, since a save may list one twice. The
    /// game puts back the `trait_organic` of an organic species that lacks it. A trait it does not
    /// have, a key that is not an identifier and a species the save does not hold are refused. Save
    /// documents only.
    RemoveSpeciesTrait {
        species: u32,
        r#trait: String,
    },
    /// A candidate hired: out of the pool of the empire that has them as one, whose last candidate
    /// takes the place left, onto the end of its `owned_leaders`, with the save's date as
    /// `recruitment_date`, as the game hires one. An empire at its leader cap is not refused,
    /// because the game keeps the leaders over it. A leader the save does not hold or keeps as dead
    /// and one in no pool are refused. Stellaris 4.x save documents only.
    RecruitLeader {
        leader: u32,
    },
    /// A new leader of an empire, hired on the save's date and posted nowhere. Everything written
    /// is in `leader`, whose keys are written as given: only an empty one or one that cannot be
    /// written, a level of 0, a number past 32 bits with a sign, and a species, planet or ship the
    /// save does not hold are refused, and so is a country without `owned_leaders`. Stellaris 4.x
    /// save documents only.
    AddLeader {
        country: u32,
        leader: Box<NewLeader>,
    },
    /// A paragon, a named leader the game's scripts make once, hired by an empire with the species,
    /// event target, flags, variables, deposits and waiting events that go beside them. An empire
    /// at its leader cap is not refused, and neither is a paragon who died or left. Refused are
    /// what [`Op::AddLeader`] refuses, anything else in `paragon` that is empty or cannot be
    /// written, a variable listed twice or with a value that is no finite number, a species the
    /// save does not hold, `events` for a country without a `standard_event_module`, `global_flags`
    /// in a save without a top-level `flags` block, and a paragon
    /// [`get_paragon_presence`](crate::entity::get_paragon_presence) finds alive. Stellaris 4.x
    /// save documents only.
    AddParagon {
        country: u32,
        paragon: Box<NewParagon>,
    },
    /// Gray, the leader who turns into a ship or an army, on their way to an empire: the event the
    /// game's own story makes them with, left waiting on the country to fire on the next day
    /// played. An empire no player runs is not refused, though the game was not seen to pick a form
    /// for one. Refused are a country the save does not hold, one without a
    /// `standard_event_module`, and a second Gray, on their way or made already, because the game
    /// keeps track of the last alone. Stellaris 4.x save documents only.
    AddGray {
        country: u32,
    },
    /// A leader an empire owns dismissed, ruler and heir included: they leave every post they hold,
    /// and the event still waiting to start their story goes. A leader the save does not hold or
    /// keeps as dead and one no empire owns, such as a candidate, are refused. A leader
    /// [`Op::AddLeader`] added since the file was opened gives their slot back. Stellaris 4.x save
    /// documents only.
    RemoveLeader {
        leader: u32,
    },
    /// A leader an empire owns moved to `country`, ruler and heir included: they leave every post
    /// they hold and are posted nowhere. Their `creator`, species, traits and flags stay, and what
    /// their story has set on the old empire goes over or is copied. A leader the save does not
    /// hold or keeps as dead, one no empire owns, a country without `owned_leaders` and the empire
    /// that has them already are refused. Stellaris 4.x save documents only.
    SetLeaderEmpire {
        leader: u32,
        country: u32,
    },
    /// A new save system with its bodies, their deposits and its lanes, written as the game writes
    /// a system it spawns by script. A system standing in a nebula's radius joins that nebula. A
    /// point farther from the centre than [`crate::ops::rules::GALAXY_REACH`] times the galaxy's
    /// radius is refused. Stellaris 4.x save documents only.
    AddSystemFromSpec {
        spec: SystemSpec,
    },
    /// A new deposit of type `kind` on a save planet, a star, moon or colony included, written as
    /// the game writes one: an entry of the `deposit` table in the lowest dead slot one generation
    /// on, or past the highest, and its id last in the planet's `deposits`, which the planet gains
    /// when it has none. The type is written as given: only an empty one, or one that is not an
    /// identifier, is refused. Stellaris 4.x save documents only.
    AddDeposit {
        body: u32,
        kind: String,
    },
    /// A deposit of a save planet, a colony included, as the game removes one. A station working it
    /// is left standing. A deposit held by no planet is refused. Stellaris 4.x save documents only.
    RemoveDeposit {
        deposit: u32,
    },
    /// A line the game draws at `orbit` about a save system's centre, or about its body `around`,
    /// that stands apart from every body. An orbit that is not above zero, a body the system does
    /// not list and a line the system lists already at that orbit about the same centre are
    /// refused, and so is a save with no `orbital_line` table. Save documents only.
    AddOrbitalLine {
        system: u32,
        orbit: f64,
        around: Option<u32>,
    },
    /// One of a save system's orbit lines taken out: its entry becomes the tombstone `<id>=none`
    /// and its id leaves the system's `orbital_line`, which goes with its last id. A line an
    /// [`Op::AddOrbitalLine`] wrote gives its slot back, as [`Op::RemoveDeposit`] gives back an
    /// added deposit's. A line the system does not list is refused.
    RemoveOrbitalLine {
        system: u32,
        line: u32,
    },
    /// A save system [`Op::AddSystemFromSpec`] added since the file was opened, rolled again in
    /// place. Its id, position and lanes stay: the spec's `x`, `y` and `lanes` are ignored. The
    /// megastructures added in it go with its old bodies. One holding a planet the file held is
    /// refused. Save documents only.
    ReplaceSystemFromSpec {
        system: u32,
        spec: SystemSpec,
    },
    /// The `nebula`th nebula's members made turbulent or calm. A member already so is left alone,
    /// and a nebula none of whose members would change is refused. A home system is made turbulent
    /// too, which the game never does; the description names it. Stellaris 4.x save documents only.
    SetNebulaTurbulent {
        nebula: usize,
        turbulent: bool,
    },
    /// A save body put at `radius` and `angle` about its parent's point: the system centre for a
    /// planet, its `moon_of` body for a moon. Angles are degrees, written normalised to [0, 360).
    /// Its moons, the fleets parked in orbit, the megastructures tied to it and the orbit lines
    /// about it move with it, and the system's `inner_radius` grows when the body reaches past it.
    /// `system` must be the body's own. A body at the system's centre and a ring world segment are
    /// refused. Stellaris 4.x save documents only.
    MoveBody {
        system: u32,
        body: u32,
        radius: f64,
        angle: f64,
    },
    /// A save body made a moon of the body `parent` names, a planet of it when that is a star, or a
    /// planet of the system's centre, then put at `radius` and `angle` about its new parent as
    /// [`Op::MoveBody`] puts it. A parent outside the system, a moon, the body itself or one of its
    /// moons, and a parent at the system's centre are refused, and so are the primary body, a ring
    /// world segment and a body with moons made a moon of a planet. Stellaris 4.x save documents
    /// only.
    SetBodyParent {
        system: u32,
        body: u32,
        parent: Parent,
        radius: f64,
        angle: f64,
    },
    /// A save's natural wormhole put at `radius` and `angle` about its system's star, as
    /// [`Op::MoveBody`] places a planet. Angles are degrees, written normalised to [0, 360). Only
    /// `coordinate.x` and `.y` of the `natural_wormholes` entry are written: a wormhole has no
    /// orbit, and the system's `inner_radius` is left as it is. An entry whose bypass is not a
    /// `wormhole`, such as a shroud tunnel, is refused. Stellaris 4.x save documents only.
    MoveWormhole {
        wormhole: u32,
        radius: f64,
        angle: f64,
    },
    /// A natural wormhole pair between save systems `a` and `b`, just outside each system's
    /// `inner_radius` where `at` gives no points. A pair of one system, and a system that already
    /// has a natural wormhole or a shroud tunnel, are refused. Stellaris 4.x save documents only.
    AddWormholePair {
        a: u32,
        b: u32,
        /// The two ends' points in place of the ones the op picks, as when a pair is written again
        /// at fresh ids where it stood.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        at: Option<PairPoints>,
    },
    /// The natural wormhole pair between save systems `a` and `b`, named in either order. Two
    /// systems that are not the ends of one wormhole are refused, a shroud tunnel included, and so
    /// is a wormhole whose other end has no `natural_wormholes` entry. Stellaris 4.x save documents
    /// only.
    RemoveWormholePair {
        a: u32,
        b: u32,
    },
    /// The ring bit of a save body's `binary_flags`, set when `ring` and cleared when not: the
    /// statement is written before `entity_planet_class` or `coordinate` when the body has none,
    /// and goes when only the bit set beside any other is left. The body's class is not checked. A
    /// ring given to a moon, a body with the moon bit, is refused, and a ring bit already as asked
    /// is refused with [`OpError::Unchanged`]; a moon's ring may still be taken off. Stellaris 4.x
    /// save documents only.
    SetBodyRing {
        body: u32,
        ring: bool,
    },
    /// A save planet's model: `entity_name="<entity>"` written on the line after its `entity=N`,
    /// which stays, or rewritten in place, or removed with the `binary_flags` bit an initializer's
    /// model sets when `None`. The model is written as given, on any class: only one that is not an
    /// identifier is refused, and so are a star and a model already as asked. A class change in
    /// game drops the model. Stellaris 4.x save documents only.
    SetBodyModel {
        body: u32,
        entity: Option<String>,
    },
    /// A save body's landscape, the picture behind it in the planet view: `picture="<key>"`
    /// rewritten where it stands, or written on the line after `planet_size`, or removed when
    /// `None`, so the body shows its class's own. A star takes one as any body does. The key is
    /// written as given, with or without art in the install. Text that would break the file's
    /// syntax and a landscape already as asked are refused. A class change drops the landscape.
    /// Save documents only.
    SetBodyLandscape {
        body: u32,
        landscape: Option<String>,
    },
    /// A save planet's class, written as the game's `change_pc` writes one, so the planet takes the
    /// new class's own model and landscape, or `model` where the game names one as it builds a
    /// planet of that class. The install knows what each class is and the bytes do not, so the
    /// caller says, in `from` for the class the planet has and `to` for the new one. A colony's
    /// districts of each type `districts` names take the type given there, as the game's
    /// `convert_to` does, or go with their zones, buildings and queued districts of the type
    /// where it gives none. A `model` that is not an identifier, a star, a class that never changes
    /// taken from or to, a built world taken to or from a class not of its shape, any other colony
    /// taken from or to a class not open to colonies, a `from` that is not the planet's class, a
    /// planet with a megastructure and a class it already has are refused. Stellaris 4.x save
    /// documents only.
    SetBodyClass {
        body: u32,
        from: PlanetClassRule,
        to: PlanetClassRule,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(optional, as = "Option<Vec<DistrictChange>>")]
        districts: Vec<DistrictChange>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        model: Option<String>,
    },
    /// A new asteroid belt of type `kind` at `radius`, last in the system's `asteroid_belts`, which
    /// the system gains when it has none. A belt reaching past the system's bodies and belts, or
    /// outside its `inner_radius`, grows that radius as a moved body does. Stellaris 4.x save
    /// documents only.
    AddBelt {
        system: u32,
        kind: String,
        radius: f64,
    },
    /// The `index`th belt of the system's `asteroid_belts`, counted from 0; the block goes with its
    /// last belt. Stellaris 4.x save documents only.
    RemoveBelt {
        system: u32,
        index: usize,
    },
    /// The `index`th belt's `inner_radius`. Its asteroids stay where they are; the app moves them
    /// in the same [`Op::Batch`]. A belt moved past the system's reach grows its `inner_radius` as
    /// [`Op::AddBelt`] does. Stellaris 4.x save documents only.
    SetBeltRadius {
        system: u32,
        index: usize,
        radius: f64,
    },
    /// The `index`th belt's `type`, written as given: only one that is not an identifier is
    /// refused. Stellaris 4.x save documents only.
    SetBeltKind {
        system: u32,
        index: usize,
        kind: String,
    },
    /// A save system's `inner_radius`, with `outer_radius` the session's outer offset past it. A
    /// radius inside the system's outermost body or belt, or below the session's smallest inner
    /// radius, is refused unless it is no smaller than the value the system already holds.
    /// Stellaris 4.x save documents only.
    SetInnerRadius {
        system: u32,
        radius: f64,
    },
    /// A save planet and its moons taken from their system into system `to`, with their colonies,
    /// stations, orbit lines and the fleets parked there. The planet keeps its angle about the
    /// centre on an orbit past the new system's reach, or goes to `at` when given. A moon, or a
    /// planet of a companion star, becomes a planet of the new system's centre. A star, a system
    /// with no bodies to join, a ring world segment and a planet or moon with a megastructure are
    /// refused, and so is an owned planet or moon another country controls. Stellaris 4.x save
    /// documents only.
    MoveBodyToSystem {
        body: u32,
        to: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        at: Option<OrbitPlacement>,
    },
    /// A save fleet stood at point `at` of system `system` with its ships, in orbit of planet
    /// `body` when given, and left idle. Any fleet moves, a station's, a starbase's and one in
    /// combat among them, and a starbase whose fleet moves stays in its system's list. A fleet or
    /// system the save lacks, a point that is not finite, a body of another system and a fleet
    /// already parked there are refused. Stellaris 4.x save documents only.
    MoveFleet {
        fleet: u32,
        system: u32,
        at: (f64, f64),
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        body: Option<u32>,
    },
    /// A save fleet deleted with its ships, the armies aboard and the leaders of both, and with the
    /// starbase it is the station of. Any fleet goes, an empire's only one and one in combat among
    /// them, but the arkship that is an empire's capital is refused, because it leaves the empire
    /// with no valid capital, and so is a fleet the save lacks. Stellaris 4.x save documents only.
    DeleteFleet {
        fleet: u32,
    },
    /// A save planet's or moon's name, shown as typed; its moons, named after it, take the new name
    /// in theirs. An empty name, a name the body already has, and a star are refused: the system's
    /// primary body, or a body of a star's class, whose planets hold its name in copies of their
    /// own. Save documents only.
    RenameBody {
        body: u32,
        name: String,
    },
    /// The colony on a save planet or moon, as the game's `destroy_colony` leaves it, while the
    /// planet stays. A country whose `capital` it was gets the colony with the most pops of those
    /// it keeps. Refused for an army aboard a ship and a megastructure on or around the planet.
    /// Stellaris 4.x save documents only.
    RemoveColony {
        body: u32,
    },
    /// A save planet and its moons, or a moon alone, as the game's `remove_planet` leaves it, with
    /// any colony, station, dig site and anomaly on them. A star, an uncolonised body a starbase
    /// orbits, a ring world segment, which goes with the whole ring as [`Op::DeleteRingWorld`]
    /// takes it, and a megastructure on or around it are refused, as is any colony
    /// [`Op::RemoveColony`] refuses. A body added since the file was opened gives its slots back, a
    /// habitat among them with what its add tied to its host, and is refused while it has moons.
    /// Stellaris 4.x save documents only.
    DeleteBody {
        body: u32,
    },
    /// A `megastructures` row the file held, as the game leaves one it destroys, with the bypass it
    /// brings and the marks its type leaves on its body. The body and its colony stay. With
    /// `dismantle`, the modifiers, deposits and owner variables the type's dismantle takes back go
    /// too. A row standing in no system, a ring world's row, which goes with the whole ring as
    /// [`Op::DeleteRingWorld`] takes it, a bypass of any kind but a gateway, hyper relay, L-Gate or
    /// quantum catapult, and a modifier, deposit type or variable that is not an identifier are
    /// refused. A row [`Op::AddMegastructure`] added since the file was opened goes as
    /// [`Op::RemoveMegastructure`] takes it. Stellaris 4.x save documents only.
    DeleteMegastructure {
        megastructure: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        dismantle: Option<MegastructureDismantle>,
        /// What the types of the rows on its body leave there; filled from the install.
        #[serde(default, skip_serializing_if = "BodyMarks::is_empty")]
        #[ts(optional, as = "Option<BodyMarks>")]
        marks: BodyMarks,
    },
    /// A save system's ring world, whole: its segments as [`Op::DeleteBody`] takes a body and its
    /// rows as [`Op::DeleteMegastructure`] takes a row, with the flags that would keep the system
    /// from hosting another. With `radius`, only what stands within 5 of it from the system's
    /// centre goes; without it, every ring of the system. `rings` says which flags go with a ring,
    /// the base game's without it. Refused for a system with no segment or row at `radius`, a
    /// radius that is not above 0, another megastructure on or around a segment, and any colony
    /// [`Op::RemoveColony`] refuses. Stellaris 4.x save documents only.
    DeleteRingWorld {
        system: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        radius: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        rings: Option<Vec<RingFlags>>,
    },
    /// A new planet, or a moon of the planet `spec.moon_of` names, in save system `system`, written
    /// as the game writes a body it spawns, `at` its radius and angle about its parent's point. The
    /// spec's moons follow it, each at its own placement about it. Without a name in the spec, a
    /// planet takes the next numeral, a moon the next letter and an asteroid a name from the save's
    /// pool. A moon of a star, a moon or an asteroid, a parent outside the system, a spec with both
    /// `moon_of` and moons, a moon with a ring and an asteroid with moons or a `moon_of` are
    /// refused. Stellaris 4.x save documents only.
    AddBody {
        system: u32,
        spec: NewBody,
        at: OrbitPlacement,
    },
    /// A finished habitat round save body `body`, a planet or a star, as the game's
    /// `spawn_habitat_effect` leaves one, with no owner and no colony. It orbits `body` at
    /// `habitat.at`, or when habitats orbit `body` already, at that radius and halfway across the
    /// widest gap between their angles. With `habitat.orbital`, the row a restored Habitat Central
    /// Complex leaves is written too, unless the body has one. A body that orbits a planet, as a
    /// moon or a habitat does, a placement that is not finite or not past 0, a size of 0, and a
    /// class, name, variable, model, type, culture or flag that cannot be written are refused.
    /// Stellaris 4.x save documents only.
    AddHabitat {
        body: u32,
        habitat: NewHabitat,
    },
    /// A ring world round the single star of save system `system`, as the game's build chain leaves
    /// one with each section at its own stage: planets for a finished, restored or damaged section,
    /// a `megastructures` row for a frame or a ruined one. Every other body, belt and megastructure
    /// stays; the deletions that clear the system as the game's frame does go first in the same
    /// [`Op::Batch`]. A system with no star or more than one, one with a ring world within 5 of a
    /// radius the new ring's sections stand at, an unknown owner, no sections, a section with no
    /// planets, a size of 0, a placement that is not finite or not past 0, a modifier of 0 days, of
    /// more than a save holds or listed twice, and a class, name, model, flag, modifier or type
    /// that cannot be written are refused. Stellaris 4.x save documents only.
    AddRingWorld {
        system: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        owner: Option<u32>,
        ring: NewRingWorld,
    },
    /// A new archaeological dig site of type `site_type` on a save planet, a moon or colony
    /// included: an entry last in `archaeological_sites.sites`, its id one past the highest the
    /// save has held since it was opened, written as the game writes a site nobody has dug, with
    /// `difficulty` its first stage's. The game fills in which countries see it. The type is
    /// written as given: only an empty one, or one that is not an identifier, is refused, and so
    /// are a star, a planet that has a site and a save before Stellaris 4.0. Save documents only.
    AddDigSite {
        body: u32,
        site_type: String,
        difficulty: i32,
    },
    /// A dig site's entry, dug or not, taken out whole. Nothing else is written: the order of a
    /// fleet excavating the site, which names its id, is left for the game to drop on its first
    /// day. A site that is not on a planet is refused, and so is a save before Stellaris 4.0. Save
    /// documents only.
    RemoveDigSite {
        site: u32,
    },
    /// A global event target named `name`, by which the game's events find what `target` names: a
    /// top-level `saved_event_target` block naming its type and id, with the null `opener_id`,
    /// written after the last such block the save holds, or after its global `flags` when it holds
    /// none. A name the save already holds, one that is empty or not an identifier, and a body,
    /// system or country the save does not hold are refused, and so is a save before Stellaris 4.0.
    /// Save documents only.
    AddEventTarget {
        name: String,
        target: EventTargetOf,
    },
    /// A flag on the galaxy, a save system, body or country: `<name>=<date>` dated the save's date,
    /// last in the holder's `flags` block. A system, body or country without the block gets it
    /// where the game writes it, indented as the entity is. A name the holder has already, and one
    /// that is empty or would not read as one key, are refused; any other name is written as given.
    /// Save documents only.
    AddFlag {
        holder: FlagHolder,
        name: String,
    },
    /// Every line of the flag `name` in the holder's `flags` block, plain, timed, a timer past its
    /// days or a value of any other shape, so a name listed twice loses both lines; a system's,
    /// body's or country's block goes with its last flag, and the galaxy's stays. A flag the holder
    /// does not have is refused, and so is a name that is empty or would not read as one key. Save
    /// documents only.
    RemoveFlag {
        holder: FlagHolder,
        name: String,
    },
    /// The start of precursor `precursor`'s chain for save country `country`, as the precursor's
    /// intro leaves it when a survey fires it, with what `start.planet` places on planet `body`.
    /// `precursor` is the key `common/precursor_civilizations` gives it, the star flag of its
    /// region. A country that holds other precursors keeps them. Refused with
    /// [`OpError::Unchanged`] when the country holds one of the start's flags or chains, or a
    /// holder one of the planet's flags; when the galaxy holds one of the start's global flags,
    /// unless the country holds one of `start.chosen_flags` ([`OpError::PrecursorTaken`]); when no
    /// system carries the region's flag; without a `body` when the start places something
    /// ([`OpError::PrecursorNeedsPlanet`]) and with one when it places nothing; and as
    /// [`Op::AddDigSite`] and [`Op::AddAnomaly`] refuse their planet. Save documents only.
    AddPrecursor {
        country: u32,
        precursor: String,
        /// The precursor's name, for the description only; without it the description names
        /// `precursor`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        body: Option<u32>,
        start: PrecursorStart,
    },
    /// What [`Op::AddPrecursor`] writes, taken out, from planet `body`. Without a `body` it is the
    /// planet an add of this session placed the start on, else the first holding the start's dig
    /// site or anomaly. Refused once the chain has gone on ([`OpError::PrecursorProgressed`]); with
    /// [`OpError::Unchanged`] when the country holds none of the start's flags and chains; with a
    /// `body` when the start places nothing, as the add refuses it; and without one when the start
    /// places only flags. The survey and the `prevent_anomaly` bit an add of this session set go
    /// too, unless another start on the planet needs them or a later edit surveyed the planet. A
    /// start the save held when it was opened leaves both. Save documents only.
    RemovePrecursor {
        country: u32,
        precursor: String,
        /// The precursor's name, for the description only.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        body: Option<u32>,
        start: PrecursorStart,
    },
    /// A new `megastructures` row of type `spec.kind` in save system `system`, written finished,
    /// with the bypass, construction and planet the spec gives it. The body may hold other rows.
    /// The game's other build effects do not run, and on load it gives every row to the owner of
    /// its system. Refused are an unknown owner, a body outside the system, one that is not a star
    /// for a `star_only` type, a second orbital on a body, a body flag no megastructure leaves, a
    /// bypass other than a gateway, a relay or an L-Gate, a second bypass of that kind in the
    /// system, a construction the system or its owner cannot take, a planet round no body or round
    /// one that orbits a planet, one with a size of 0, a placement that is not finite or not past 0
    /// or a modifier of 0 days or of more than a save holds, anything listed twice or that cannot
    /// be written, and a save before Stellaris 4.0.
    ///
    /// In a scenario, a ruin: on the main star, [`MegastructurePlace::Body`] naming
    /// [`STAR_BODY`](crate::format::scenario::placed::STAR_BODY), or at a free point about the
    /// centre. Its id is read from where it stands, as [`crate::format::scenario::placed`] says.
    /// Anything else in the spec, any other place, a second ruin on the star and a system holding
    /// as many ruins as take an id are refused.
    AddMegastructure {
        system: u32,
        spec: NewMegastructure,
    },
    /// A `megastructures` row [`Op::AddMegastructure`] or [`Op::AddHabitat`] added since the file
    /// was opened, taken out again with its bypass, the flags its add wrote and as much of its
    /// construction as is still there. A row the file held is refused. Stellaris 4.x save
    /// documents.
    ///
    /// A scenario's ruin the editor writes, whether the file held it or an add wrote it: a scenario
    /// keeps no record of which. A ruin in another shape, such as one with an owner, is refused.
    RemoveMegastructure {
        megastructure: u32,
    },
    /// A save `megastructures` row moved within its system, the file's own or one
    /// [`Op::AddMegastructure`] added. A row standing at a point of its own, such as a gateway,
    /// goes to [`MegastructurePlace::Free`]; a row tied to a body goes to
    /// [`MegastructurePlace::Body`], at the body's point, or to [`MegastructurePlace::Beside`], at
    /// a point of its own, and what marks it on its body goes with it. Which types the game draws
    /// on their body whatever their point is, and which stage of an Arc Furnace may stand on a
    /// star, are the caller's to know. Refused are a row with no system, a ring world's row, a
    /// bypass other than a gateway, a relay or an L-Gate, a row on the body it made, a point sent
    /// to a body or the reverse, a body outside the system, a second orbital on a body, a body
    /// shared with another row unless `marks` hold the type of every row on both bodies, a furnace
    /// without its flag sent to a star, a point that is not finite and the place it stands at
    /// already. Stellaris 4.x save documents.
    ///
    /// A scenario's ruin the editor writes at a free point goes to another free point; one on the
    /// star stays there. A ruin in another shape, a body or a place beside one, and the point it
    /// stands at already are refused.
    MoveMegastructure {
        megastructure: u32,
        at: MegastructurePlace,
        /// What the types of the rows on its old and new body leave there; filled from the
        /// install.
        #[serde(default, skip_serializing_if = "BodyMarks::is_empty")]
        #[ts(optional, as = "Option<BodyMarks>")]
        marks: BodyMarks,
    },
    /// A save `megastructures` row given type `kind` in place, as the game upgrades one: its id,
    /// owner, point and body stay, and an upgrade under way stops. What `from` says the old type's
    /// build left goes, but for what `to` holds or another row leaves, as `marks` say, and what
    /// `to` says the new type's build leaves is written. A row with no system, a ring world's row,
    /// the type it has already, `kinds` without the row's own type or `kind`, a type, flag,
    /// modifier or variable that is not an identifier and a modifier on a body outside the system
    /// are refused. Stellaris 4.x save documents only.
    SetMegastructureType {
        megastructure: u32,
        kind: String,
        /// The types the row may take: every stage of its type's build chain and of each chain
        /// linked to it by `upgrade_from`, either way, its own included; filled from the install.
        /// A list without the row's own type says the install does not define it.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(optional, as = "Option<Vec<String>>")]
        kinds: Vec<String>,
        /// What the types of the rows on its body, in its system and of its owner leave; filled
        /// from the install.
        #[serde(default, skip_serializing_if = "BodyMarks::is_empty")]
        #[ts(optional, as = "Option<BodyMarks>")]
        marks: BodyMarks,
        /// What the row's type leaves; filled from the install.
        #[serde(default, skip_serializing_if = "MegastructureLeaves::is_empty")]
        #[ts(optional, as = "Option<MegastructureLeaves>")]
        from: MegastructureLeaves,
        /// What `kind` leaves; filled from the install.
        #[serde(default, skip_serializing_if = "MegastructureLeaves::is_empty")]
        #[ts(optional, as = "Option<MegastructureLeaves>")]
        to: MegastructureLeaves,
    },
    /// Each save system's `coordinate.visual_height`, how far above or below the galactic plane the
    /// map draws its star; `None` takes the key out. An empty list, an id listed twice and a height
    /// that is not a finite number are refused. There is no op for one system's height: it is a
    /// list of one. Save documents only.
    SetSystemHeights {
        heights: Vec<SystemHeight>,
    },
    /// An ambient object of type `kind` in a scenario system, at `x`, `y` about the system's main
    /// star in the save frame. The game measures the point from that star, which stands off the
    /// centre in a binary, and the core does not read the initializer that places it, so the caller
    /// gives the point about it. A type that is not an identifier, a point that is not finite and a
    /// system holding as many ambient objects as take an id are refused. Scenario documents only.
    AddAmbientObject {
        system: u32,
        kind: String,
        x: f64,
        y: f64,
    },
    /// An ambient object the editor writes, moved to `x`, `y` about its system's main star: only
    /// its distance and angle are rewritten. An unknown one, one in a shape the editor does not
    /// write and the point it stands at already are refused. Scenario documents only.
    MoveAmbientObject {
        ambient_object: u32,
        x: f64,
        y: f64,
    },
    /// An ambient object the editor writes taken out, both its statements, with its `effect` block
    /// when nothing else stands in it and the system has no other. A scenario keeps no record of
    /// whether the file held it or an add wrote it, so either goes, as [`Op::RemoveBodyModifier`]
    /// takes a planet's modifier. An unknown one and one in a shape the editor does not write are
    /// refused. Scenario documents only.
    RemoveAmbientObject {
        ambient_object: u32,
    },
    /// A scenario system's modifier, `add_modifier = { modifier = "<modifier>" days = -1 }` at the
    /// end of its last `effect` block, which the system gains when it has none. A modifier that is
    /// not an identifier and one the block adds already are refused. Scenario documents only.
    AddSystemModifier {
        system: u32,
        modifier: String,
    },
    /// A scenario system's modifier as [`Op::AddSystemModifier`] writes it, taken out of its last
    /// `effect` block, with the block as [`Op::RemoveAmbientObject`] takes it, whether the file
    /// held it or an add wrote it. A modifier the block does not add and one written in another
    /// shape, such as one lasting some days, are refused. Scenario documents only.
    RemoveSystemModifier {
        system: u32,
        modifier: String,
    },
    /// Several ops as one edit and one undo step, applied in order; a refused member
    /// leaves the document as it was before the first. Not nested.
    Batch {
        description: Message,
        ops: Vec<Op>,
    },
}

impl Op {
    /// The variant's name, for an error that has to name the op.
    pub fn name(&self) -> &'static str {
        self.into()
    }

    /// What the op reaches beyond the bytes it writes: the document kinds that take it, the
    /// details it stales, whether it reclassifies, whether it needs a 4.x save and whether it
    /// takes a second step.
    pub fn reach(&self) -> OpReach {
        let row = OpKind::from(self).reach();
        let placed = row.details(DetailsReach::Bodies).whole_entries();
        match self {
            // A body's flags stand on its page, which the details hold.
            Self::AddFlag { holder, .. } | Self::RemoveFlag { holder, .. } => match holder {
                FlagHolder::Body { .. } => row.details(DetailsReach::InPlace),
                FlagHolder::Galaxy | FlagHolder::System { .. } | FlagHolder::Country { .. } => row,
            },
            // What a start places on a planet is whole entries and stands on that planet's page.
            Self::AddPrecursor { start, .. } | Self::RemovePrecursor { start, .. }
                if !start.planet.is_empty() =>
            {
                placed
            }
            Self::SetPreFtlAge { start, .. } if !start.deposits.is_empty() => placed,
            Self::Batch { ops, .. } => ops.iter().map(Self::reach).fold(row, OpReach::with),
            _ => row,
        }
    }

    /// Refuse the op before any format sees it when `kind` does not take it.
    pub(crate) fn check_kind(&self, kind: DocumentKind) -> Result<(), OpError> {
        if self.reach().kinds.contains(kind) {
            Ok(())
        } else {
            Err(OpError::Unsupported {
                op: Message::text(self.name()),
                kind,
            })
        }
    }
}

impl OpKind {
    /// The row of an op of this kind. [`Op::reach`] adds what only its payload says.
    const fn reach(self) -> OpReach {
        use DetailsReach::{Bodies, InPlace, Owners, Placements, Rebuild, SaveBodies};
        match self {
            Self::MoveSystem
            | Self::AddLane
            | Self::AddLanes
            | Self::RemoveLane
            | Self::RemoveLanes
            | Self::IsolateSystem
            | Self::MoveSystems
            | Self::SwapSystems
            | Self::AddLanePairs
            | Self::RemoveLanePairs
            | Self::IsolateSystems
            | Self::MoveNebula
            | Self::AddNebula
            | Self::RemoveNebula
            | Self::SetNebulaRadius
            | Self::RenameNebula
            | Self::RotateSystems => OpReach::of(BOTH),
            Self::RenameSystem => OpReach::of(BOTH).details(SaveBodies).reclassifies(),
            Self::RemoveSystem | Self::RemoveSystems => {
                OpReach::of(BOTH).details(Bodies).reclassifies()
            }
            Self::SetDate => OpReach::of(SAVE).details(Bodies),
            Self::SetSurveyed
            | Self::SetSurveyedBodies
            | Self::AddVisitedSystem
            | Self::AddVisitedSystems
            | Self::SetBodyLandscape
            | Self::AddSpeciesTrait
            | Self::RemoveSpeciesTrait
            | Self::AddFlag
            | Self::RemoveFlag => OpReach::of(SAVE),
            // It writes tombstones, not entries, and names the version it needs itself.
            Self::DeleteSystem => OpReach::of(SAVE).details(Bodies).reclassifies(),
            // A scenario's lanes carry no length: the game measures them from the two ends.
            // It holds no global flags, countries or planets either: the game rolls the
            // outcome and creates the empires when it starts, and its stars and bodies come
            // from the initializers. The game ignores the `z` of a scenario position.
            Self::NormaliseLaneLength
            | Self::NormaliseLaneLengths
            | Self::SetLGateOutcome
            | Self::SetGalaxySetting
            | Self::SetEmpireMapColors
            | Self::SetEmpireFlag
            | Self::RenameEmpire
            | Self::SetStoredResource
            | Self::SetLeaderLevel
            | Self::SetLeaderAge
            | Self::RenameLeader
            | Self::SetEmpireEthics
            | Self::AddCivic
            | Self::RemoveCivic
            | Self::SetSystemHeights
            | Self::AddPrecursor
            | Self::RemovePrecursor
            | Self::SetPreFtlAge => OpReach::of(SAVE),
            Self::AddEventTarget
            | Self::AddLeaderTrait
            | Self::RemoveLeaderTrait
            | Self::RecruitLeader
            | Self::AddLeader
            | Self::AddParagon
            | Self::AddGray
            | Self::RemoveLeader
            | Self::SetLeaderEmpire => OpReach::of(SAVE).whole_entries(),
            Self::SetStarClass | Self::SetBodySize | Self::RenameBody => {
                OpReach::of(SAVE).details(InPlace)
            }
            Self::AddSystemFromSpec => OpReach::of(SAVE)
                .details(Bodies)
                .reclassifies()
                .whole_entries()
                .follow_up(),
            Self::ReplaceSystemFromSpec => {
                OpReach::of(SAVE).details(Bodies).reclassifies().follow_up()
            }
            // The game dresses a scenario's nebula members itself when it starts.
            Self::SetNebulaTurbulent => OpReach::of(SAVE).whole_entries(),
            Self::AddBodyModifier
            | Self::RemoveBodyModifier
            | Self::AddAnomaly
            | Self::RemoveAnomaly
            | Self::MoveBody
            | Self::SetBodyParent
            | Self::MoveWormhole
            | Self::SetBodyRing
            | Self::SetBodyModel
            | Self::SetBodyClass
            | Self::AddBelt
            | Self::RemoveBelt
            | Self::SetBeltRadius
            | Self::SetBeltKind
            | Self::SetInnerRadius => OpReach::of(SAVE).details(InPlace).whole_entries(),
            // A 3.x save writes its lines as a 4.x save does.
            Self::AddOrbitalLine | Self::RemoveOrbitalLine => OpReach::of(SAVE).details(InPlace),
            Self::AddDeposit
            | Self::RemoveDeposit
            | Self::RemoveColony
            | Self::DeleteBody
            | Self::AddBody
            | Self::AddHabitat
            | Self::AddDigSite
            | Self::RemoveDigSite => OpReach::of(SAVE).details(Bodies).whole_entries(),
            Self::AddWormholePair
            | Self::RemoveWormholePair
            | Self::MoveBodyToSystem
            | Self::MoveFleet
            | Self::DeleteFleet
            | Self::DeletePreFtl
            | Self::DeleteMegastructure
            | Self::SetMegastructureType
            | Self::DeleteRingWorld
            | Self::AddRingWorld => OpReach::of(SAVE).details(Rebuild).whole_entries(),
            Self::SetSystemOwner => OpReach::of(SAVE).details(Owners).whole_entries(),
            // A save's initializers, spawns, fallen empire zones and wormholes are the game's
            // to set, and it has neither a scenario header nor a generator to prevent a lane
            // from. It adds and names a system through the save ops, which write the bodies a
            // scenario statement leaves out.
            Self::SetHeaderField
            | Self::SetHeaderKeys
            | Self::SetHeaderList
            | Self::SetSpawnWeight
            | Self::SetFeZone
            | Self::SetFeLinks
            | Self::SetFeLinkFlags
            | Self::SetHomeSystem
            | Self::PreventLane
            | Self::AllowLane => OpReach::of(SCENARIO),
            // A scenario's details list what its effect block places.
            Self::AddMegastructure | Self::RemoveMegastructure | Self::MoveMegastructure => {
                OpReach::of(BOTH).details(Placements).whole_entries()
            }
            Self::AddAmbientObject
            | Self::MoveAmbientObject
            | Self::RemoveAmbientObject
            | Self::AddSystemModifier
            | Self::RemoveSystemModifier => OpReach::of(SCENARIO).details(Placements),
            Self::SetWormholePair | Self::SetWormholeEnds => OpReach::of(SCENARIO).reclassifies(),
            // A scripted seat may bring an initializer with it.
            Self::AddSystem | Self::AddSystems | Self::SetInitializer | Self::SetSpawnScript => {
                OpReach::of(SCENARIO).details(Rebuild).reclassifies()
            }
            // Its members narrow it.
            Self::Batch => OpReach::of(Kinds::ALL),
        }
    }
}

const SAVE: Kinds = Kinds::of(DocumentKind::Save);
const SCENARIO: Kinds = Kinds::of(DocumentKind::Scenario);
const BOTH: Kinds = SAVE.or(SCENARIO);

/// A set of document kinds, one bit each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kinds(u8);

impl Kinds {
    /// Every kind: what a batch takes before its members narrow it.
    pub const ALL: Self = Self(u8::MAX);

    pub const fn of(kind: DocumentKind) -> Self {
        Self(1 << kind as u8)
    }

    pub const fn or(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn contains(self, kind: DocumentKind) -> bool {
        self.0 & Self::of(kind).0 != 0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The kinds that take the op named `name`, none when there is no such op.
    pub fn of_op(name: &str) -> Self {
        name.parse().map_or(Self(0), |op: OpKind| op.reach().kinds)
    }
}

impl std::ops::BitAnd for Kinds {
    type Output = Self;

    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}

/// One op's row: see [`Op::reach`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpReach {
    /// The document kinds that take the op.
    pub kinds: Kinds,
    pub details: DetailsReach,
    /// Whether the op can move how the systems it touched are classified: the initializer a
    /// classification is read from, the name it is labelled by, or the star flags the
    /// scripts place a wormhole by.
    pub reclassifies: bool,
    /// Whether the op writes whole entries, which only a 4.x save lays out as it does.
    pub whole_entries: bool,
    /// Whether the op has a second step, planned once its first is committed.
    pub follow_up: bool,
}

impl OpReach {
    const fn of(kinds: Kinds) -> Self {
        Self {
            kinds,
            details: DetailsReach::Untouched,
            reclassifies: false,
            whole_entries: false,
            follow_up: false,
        }
    }

    const fn details(self, details: DetailsReach) -> Self {
        Self { details, ..self }
    }

    const fn reclassifies(self) -> Self {
        Self {
            reclassifies: true,
            ..self
        }
    }

    const fn whole_entries(self) -> Self {
        Self {
            whole_entries: true,
            ..self
        }
    }

    const fn follow_up(self) -> Self {
        Self {
            follow_up: true,
            ..self
        }
    }

    /// A batch's row with `member` added to it.
    fn with(self, member: Self) -> Self {
        Self {
            kinds: self.kinds & member.kinds,
            details: self.details.with(member.details),
            reclassifies: self.reclassifies || member.reclassifies,
            whole_entries: self.whole_entries || member.whole_entries,
            follow_up: self.follow_up || member.follow_up,
        }
    }
}

/// Which systems' details an op leaves stale, and how they come up to date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailsReach {
    Untouched,
    /// The systems it rewrote, read again in place: the planets it rewrote and the belts,
    /// inner radius and wormhole points of the systems it rewrote.
    InPlace,
    /// In a save, only the systems whose bodies it wrote, since a save system's lanes
    /// rewrite its neighbours; in a scenario, whose systems have no bodies, every system it
    /// rewrote. The projection is built again.
    Bodies,
    /// [`Self::Bodies`] in a save and nothing in a scenario, where the op writes only a
    /// statement's own text.
    SaveBodies,
    /// Every system it rewrote, read again in place with any other the edit moved a fleet, a
    /// starbase or a capital of from one empire to another.
    Owners,
    /// Every system it rewrote, with the projection built again.
    Rebuild,
    /// [`Self::Rebuild`] in a save. In a scenario, every system it rewrote, whose bodies stand
    /// as they were: the op writes only what the system's `effect` block places, so what the
    /// app holds of the bodies the initializer rolls stays.
    Placements,
}

impl DetailsReach {
    pub fn stales(self) -> bool {
        self != Self::Untouched
    }

    fn with(self, other: Self) -> Self {
        match (self, other) {
            (Self::Untouched, reach) | (reach, Self::Untouched) => reach,
            (a, b) if a == b => a,
            (Self::Bodies, Self::SaveBodies) | (Self::SaveBodies, Self::Bodies) => Self::Bodies,
            _ => Self::Rebuild,
        }
    }
}
