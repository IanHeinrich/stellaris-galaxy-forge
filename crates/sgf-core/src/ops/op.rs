//! The op vocabulary: every edit the editor can make, and the row that says what each reaches.

use serde::{Deserialize, Serialize};
use strum::{IntoStaticStr, VariantNames};
use ts_rs::TS;

use crate::date::GameDate;
use crate::format::save::system_spec::SystemSpec;
use crate::format::scenario::{FeLinkFlags, FeZone};
use crate::message::Message;
use crate::ops::OpError;
use crate::ops::payload::*;
use crate::projections::galaxy::{LGateOutcome, SpawnScript};
use crate::views::leader_roster::{NewLeader, NewParagon};
use crate::views::{DocumentKind, FlagValue, OrbitPlacement};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, IntoStaticStr, VariantNames)]
#[ts(export)]
#[serde(tag = "type")]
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
    /// Several lanes from one system as one op: `from`'s new entries are written together, in
    /// the order given, and a system listed twice in `to` is refused. It is what
    /// [`Op::IsolateSystem`] and [`Op::RemoveLanes`] invert to, so that undo puts `from`'s
    /// list back in its order.
    AddLanes {
        from: u32,
        to: Vec<(u32, bool)>,
    },
    RemoveLane {
        a: u32,
        b: u32,
    },
    /// Several lanes of one system as one op, `from`'s entries taken out together. The
    /// inverse is one [`Op::AddLanes`], which puts them back in their order.
    RemoveLanes {
        from: u32,
        to: Vec<u32>,
    },
    SetLaneLength {
        a: u32,
        b: u32,
        length: f64,
    },
    IsolateSystem {
        system: u32,
    },
    /// Several systems moved as one; every lane touching any of them gets its length
    /// recomputed from the new positions of both ends.
    MoveSystems {
        moves: Vec<SystemMove>,
    },
    /// Two systems trade places on the map. Each spot keeps its lanes, with their lengths
    /// and bridge flags, so a lane between the two stays; everything else a system holds
    /// goes with it. A save swaps the `coordinate` x, y and `visual_height`, the `arm` and
    /// the `hyperlane` blocks, names `with` for `system` and `system` for `with` in every
    /// other system's lane entries, and keeps the nebula member lists in step as
    /// [`Op::MoveSystems`] does. A scenario swaps the two `position` values and the ends of
    /// every `add_hyperlane` and `prevent_hyperlane` naming either. The same system twice
    /// and an unknown system are refused. Its own inverse, followed in a save by the
    /// [`Op::SetNebulaFootprints`] that puts back the footprints its member changes took.
    SwapSystems {
        system: u32,
        with: u32,
    },
    /// Several unrelated lanes as one op, each system's new entries written together. A lane
    /// listed twice, either way round, is refused. It is what [`Op::RemoveLanePairs`] and
    /// [`Op::IsolateSystems`] invert to.
    AddLanePairs {
        lanes: Vec<LanePair>,
    },
    /// Several unrelated lanes taken out as one op, each system's entries together. The
    /// inverse is one [`Op::AddLanePairs`] that carries each lane's bridge flag.
    RemoveLanePairs {
        lanes: Vec<(u32, u32)>,
    },
    /// Every lane touching any of `systems`; a lane between two of them is removed once.
    /// Systems without lanes are allowed, but the op refuses with
    /// [`OpError::NoLanes`] (naming the first id) when no lane is removed at all.
    IsolateSystems {
        systems: Vec<u32>,
    },
    /// Several lane lengths as one op, each following the [`Op::SetLaneLength`] rules. A lane
    /// listed twice, either way round, is refused. Its own inverse, and what
    /// [`Op::NormaliseLaneLengths`] inverts to.
    SetLaneLengths {
        lanes: Vec<LaneLength>,
    },
    /// One lane's length rewritten to the `floor(distance)` the generator writes, on both
    /// ends; refuses with [`OpError::AlreadyNormal`] when it already stands there. The inverse is
    /// the [`Op::SetLaneLength`] that puts the old length back.
    NormaliseLaneLength {
        a: u32,
        b: u32,
    },
    /// Every lane touching one of `systems` whose length is not `floor(distance)`,
    /// rewritten to it as an integer; refuses with [`OpError::AlreadyNormal`] when none is stale.
    NormaliseLaneLengths {
        systems: Vec<u32>,
    },
    /// The `index`th nebula's centre. Nothing else moves: a save rewrites the member lists
    /// to what the radius now covers, and lane lengths are untouched. Its own inverse.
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
    /// The `index`th nebula; its members join whatever other cloud covers them. Later
    /// nebulae renumber, so a held index is stale afterwards. The inverse writes the
    /// nebula back, but last rather than where it stood.
    RemoveNebula {
        index: usize,
    },
    /// The `index`th nebula's radius, about its fixed centre; its own inverse.
    SetNebulaRadius {
        index: usize,
        radius: f64,
    },
    /// The `index`th nebula's name, written as it stands: a cloud named by a localisation
    /// key is left naming the text instead. Empty is refused; the inverse carries the name
    /// it displaced.
    RenameNebula {
        index: usize,
        name: String,
    },
    /// `systems` turned together by `degrees` about `pivot`, a point in the galaxy's
    /// coordinates. Positive degrees turn clockwise as the galaxy map shows it, which
    /// mirrors the file's x axis: a quarter turn about (0, 0) takes a system at (0, 10) to
    /// (10, 0). With `nebulae`, each nebula whose centre lies in or on the convex hull of the
    /// systems where they stand turns with them. It writes what an [`Op::MoveSystems`] to
    /// the turned positions, rounded as the file holds them, and then an [`Op::MoveNebula`]
    /// per nebula would write, so a save gives each cloud the members its radius covers once
    /// the systems have moved. An empty list, a system listed twice or missing, a pivot or
    /// angle that is not a finite number, and a turn that leaves everything where it stands,
    /// as a whole number of turns does, are refused. The inverse is the [`Op::Batch`] of
    /// those ops' inverses.
    RotateSystems {
        systems: Vec<u32>,
        pivot: (f64, f64),
        degrees: f64,
        nebulae: bool,
    },
    /// A new `system` statement, its id `system` defaulting to one past the highest held.
    /// Scenario documents only; a save adds a system through [`Op::AddSystemFromSpec`]. A weight and a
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
    /// A scenario system and every hyperlane statement naming it, `prevent_hyperlane`
    /// included. The inverse is a batch that restores the system's statement text and
    /// each distinct lane and prevented pair between systems the graph holds. Undo through
    /// history stays byte-exact in either kind of document.
    ///
    /// A save removes only a system [`Op::AddSystemFromSpec`] added since the file was opened,
    /// with its bodies, their deposits, its lanes on both ends and its nebula member lines.
    /// A reused slot gets its tombstone back, the name returns to the pool of unused star
    /// or black hole names the add took it from, and `last_created_system` goes down, or back
    /// to what the file held once no added system is left. The
    /// systems added after it take the id below their own, so that ids stay dense. A system
    /// with a wormhole pair, whether removed or renumbered, is refused, and so is a removed
    /// system a fleet of the save stands in. Its orbit lines go
    /// with it, and a renumbered system's lines about its bodies take its new id as their
    /// `origin`. The inverse adds the system again, read back as a spec, at the end of the list, which
    /// joins it to the nebula it stands in; then its bridges, the lane lengths that are not
    /// `floor(distance)`, its nebula footprint and its height are put back. The bytes come back exactly
    /// only for the last system added, with nothing written to its neighbours since. A
    /// lane's entry on the other end comes back last in that system's list. A system taken
    /// from among the added ones comes back at the next id, its bodies and deposits one
    /// generation on in the slots they had. A lane whose two ends disagreed comes back with
    /// one length. A country that surveyed its bodies or visited it no longer lists them, and
    /// the inverse doesn't put that back. Undo through history is byte-exact either way.
    RemoveSystem {
        system: u32,
    },
    /// Several systems as one op, each following the [`Op::AddSystem`] rules with its id
    /// given. An id listed twice is refused. The inverse is one [`Op::RemoveSystems`], and it
    /// is what that op's inverse puts back. Scenario documents only.
    AddSystems {
        systems: Vec<NewSystem>,
    },
    /// Several systems as one undo step, each as [`Op::RemoveSystem`]; a statement naming
    /// two of them is removed once. An id listed twice is refused. The inverse restores
    /// what [`Op::RemoveSystem`]'s does, for every system; undo through history stays
    /// byte-exact.
    RemoveSystems {
        systems: Vec<u32>,
    },
    /// A save system the file held when it was opened, deleted as the game's `remove_system`
    /// leaves one a month on: its entry and its planets' become tombstones, its lanes go from
    /// the other ends and its id from every block of `clusters`, its sector's `systems`, each
    /// cosmic storm's cluster `objects` and `path` (the storm's `storm_current_path_index`
    /// lowered past it) and the countries' anomaly lists. Every id the file held stays as it
    /// is, and a system added later takes the id past the last, never the tombstone's. What
    /// stands in it goes first: each colony as [`Op::RemoveColony`] takes one, an ownerless one
    /// too; each station; each starbase with its station ship, fleet and queues, out of waystation
    /// networks; every other fleet in it with its ships, its template, the armies and colonies
    /// aboard them and the leaders of ships and armies, who leave what [`Op::RemoveLeader`] takes
    /// one from; each fleet out of its owner's `owned_fleets` and `sensor_range_fleets`, out of
    /// the dig site or astral rift it works in another system, and out of a system elsewhere it
    /// stands in, or whose body, starbase place or astral rift it is the station of, as
    /// [`Op::DeleteFleet`] takes it; each
    /// megastructure row as [`Op::DeleteMegastructure`] takes one;
    /// each natural wormhole with its other end, and a shroud tunnel's one end, their rows
    /// emptied; each dig site on its planets, astral rift in it and psionic aura it is the
    /// source of as tombstones, an aura leaving its country's list and the other systems in it,
    /// and a fleet exploring the rift coming back as [`Op::RemoveLeader`] brings one back,
    /// which is not to here;
    /// and a pre-FTL country whose homeworld it holds, with its leaders, situations, spy
    /// networks and the other countries' relations with it. What else names the system is
    /// left for the game, as 4.6.0 leaves it: deposits, survey lists, intel, saved event
    /// targets, fleets elsewhere headed there, a sector's capital, a nebula's member lines, the
    /// rim. An empire's capital, a nomad empire's capital arkship (a starbase of type
    /// `sarkship_capital`, listed or standing there through its station's fleet), and a
    /// wormhole or megastructure added since the file was opened, which undo could not put
    /// back, are refused, and so is an empire's starting
    /// system, because deleting one has not been tried in game. A system added since the file
    /// was opened goes as [`Op::RemoveSystem`] takes it, with that op's inverse. Otherwise the
    /// inverse is the [`Op::RestoreEntities`] that writes back every entity it rewrote. Save
    /// documents from Stellaris 4.6 only.
    DeleteSystem {
        system: u32,
    },
    /// A save system handed to another empire, given to one where none owns it, or left to no
    /// empire with a `country` of `None`. A system is owned by the empire holding its first
    /// starbase.
    ///
    /// To hand it over, the owner gives `country` what it holds there: the starbases' and
    /// orbital stations' fleets, out of its `owned_fleets` and `sensor_range_fleets` and into
    /// `country`'s, the last only for a fleet it listed there itself; its colonies, by the
    /// planet's `owner` and `controller`, both countries' `owned_planets`,
    /// `controlled_colonies` and `controlled_planets`, and the garrison armies; the uncolonised
    /// bodies it controls; and the construction queues it owns at any of them, with the
    /// `paying_country` of the items it queued there. The governors of those colonies and the
    /// leaders of those armies stay with it, posted nowhere, and keep a council seat. When its
    /// capital is handed over, the first colony left in its `owned_planets` takes the capital's
    /// place; with none left it loses its `capital`, and the game removes it within a day. A
    /// `country` without a `capital` gets the first colony it is handed as one. A colony
    /// another empire occupies goes to `country` too, leaves the occupier's lists and has its
    /// queues enabled, while the occupying armies are left to the game, which removes them on
    /// load. The game brings the sectors, the megastructures and the countries'
    /// `owned_megastructures` into line itself, so they are not written. Mobile fleets and what
    /// any other country holds in the system stay as they are, and so do military stations that
    /// are no starbase's, such as a marauder clan's void dwellings: fleets of
    /// `shipclass_military_station` that stay with their country.
    ///
    /// To leave it to no empire, the op takes what the owner holds there: its starbases and
    /// orbital stations go as [`Op::DeleteFleet`] takes them, which leaves the null id in the
    /// system's first place for a starbase and the owner in its `previous_owner`, and every
    /// body it still controls loses its `controller`. The sector and the megastructures are the
    /// game's to bring into line. A system where the owner has a colony, occupied or not, or
    /// its capital arkship is refused.
    ///
    /// To give `country` a system no empire owns, the op builds it an outpost to its own
    /// outpost design: a starbase, first in the system's `starbases`, with its station ship and
    /// fleet beside the star, the first body the system lists, and its construction queue. The
    /// star names the country as its `controller` and the fleet as its `orbital_defence`, and
    /// the country lists both. A star where another country has a station keeps that country as
    /// its `controller`. The ship takes the full hull, shields and armour of another outpost of
    /// the empire, and the game works out their maximums. An empire with no outpost design is
    /// refused.
    ///
    /// The inverse is the [`Op::RestoreEntities`] that writes back every entity it rewrote and
    /// takes out those it added. Save documents from Stellaris 4 only.
    SetSystemOwner {
        system: u32,
        /// Written out even when `None`: a payload that lacks the key is refused, since no
        /// owner takes stations away.
        #[serde(with = "Option")]
        #[ts(as = "Option<u32>")]
        country: Option<u32>,
    },
    /// A system's name. In a scenario, the `name` of its `system` statement; empty takes
    /// the statement away, and the game names the system. In a save, only a system
    /// [`Op::AddSystemFromSpec`] added since the file was opened: its own name and the
    /// names of its star, planets and moons, which carry it as text. The old name goes back
    /// to the pool of unused star or black hole names the add took it from, and the new one
    /// leaves whichever of those pools holds it. A save refuses an empty name. The inverse
    /// carries the name displaced.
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
    /// One header key, scenario documents only: `value` is the raw text right of `=`, and
    /// `None` removes the statement. A repeated key is read and written at its first
    /// statement, the one the game takes. The inverse carries the text displaced.
    SetHeaderField {
        key: String,
        value: Option<String>,
    },
    /// Several header keys as one undo step, each as [`Op::SetHeaderField`] with `Some`.
    /// A key listed twice is refused. The inverse omits a key this added: it describes the
    /// change, and undo puts the bytes back exactly. Scenario documents only.
    SetHeaderKeys {
        entries: Vec<(String, String)>,
    },
    /// Every statement of one repeated header key as one undo step: one per value, in
    /// order, where the first stood, none when `values` is empty. Each value is the raw
    /// text right of `=`; the inverse carries the values held. Scenario documents only.
    SetHeaderList {
        key: String,
        values: Vec<String>,
    },
    /// The `base` of a system's `spawn_weight`: `None` removes it, and the statement with
    /// it when no `modifier` remains. A base that is not a number inverts to `None`.
    /// Scenario documents only.
    SetSpawnWeight {
        system: u32,
        base: Option<f64>,
    },
    /// The scripted seat a system's `spawn_weight` states; `None` removes the statement.
    /// A system with no `initializer` gets one of the game's random empire starts, which
    /// the inverse omits: undo puts the bytes back exactly. Scenario documents only.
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
    /// The Paint a Galaxy wormhole pair joining `a` and `b`; `None` unpairs both. The two
    /// must differ and exist, and a number another system carries is refused. The inverse
    /// puts both ends' old pairs back, each as its own entry. Scenario documents only.
    SetWormholePair {
        a: u32,
        b: u32,
        pair: Option<u32>,
    },
    /// One system's wormhole pair alone: what a [`Op::SetWormholePair`] inverts to when
    /// the two ends held different numbers, or one held none. Scenario documents only.
    SetWormholeEnds {
        entries: Vec<(u32, Option<u32>)>,
    },
    /// The systems Paint a Galaxy lays a hyperlane from into the zone `anchor` anchors,
    /// empty to clear; `anchor` must anchor a zone and may not be in `linked`. Inverts to
    /// a [`Op::SetFeLinkFlags`] over the systems written. Scenario documents only.
    SetFeLinks {
        anchor: u32,
        linked: Vec<u32>,
    },
    /// Several systems' custom connection flags, each set exactly as given: what a
    /// [`Op::SetFeLinks`] inverts to, and the way to a state the mod reads oddly, such
    /// as the custom flag without an id. Scenario documents only.
    SetFeLinkFlags {
        entries: Vec<(u32, FeLinkFlags)>,
    },
    /// Whether the game treats a system as an empire's home, which the plain profile writes
    /// on a seat it gives one of the game's ordinary systems: `home` writes the
    /// `empire_home_system` star flag and a guarded `if` that generates the starting
    /// deposits and sizes the capital at the end of the system's `effect` block, and
    /// `false` takes out only those, with an earlier `if` behind the same guard, leaving
    /// the block's other statements as they are. A system already as asked is refused; one
    /// holding only some of those statements is not marked, so marking it writes them whole.
    /// The inverse of marking takes out both statements, and undo puts the bytes back as
    /// they were.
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
    /// One setting in a save's top-level `galaxy` block, which the game goes on reading
    /// after the game has started: the value of its line, a word written as given and a number
    /// with up to five decimals. The rest of the block stays as it is, and a key the block lacks
    /// goes after its last entry. A word that would break the file's syntax is refused, and
    /// so is the value the setting already has. A number outside the setup screen's range, a
    /// year that has passed and a word the editor doesn't know are written. The inverse is
    /// the [`Op::RestoreGalaxySetting`] that puts the old text back. Save documents only.
    SetGalaxySetting {
        setting: GalaxySetting,
    },
    /// What `key` held in a save's `galaxy` block before an [`Op::SetGalaxySetting`]: `text` as
    /// it stood, or its line taken out when `text` is `None`. The description is that edit's.
    /// Only an inverse: the session refuses it from [`crate::session::Session::apply`], and
    /// undo reaches it through the bytes. The inverse carries the text displaced. Save
    /// documents only.
    #[ts(skip)]
    RestoreGalaxySetting {
        description: Message,
        key: String,
        text: Option<String>,
    },
    /// The save's date, in the gamestate and in `meta`, with every dated value moved by the
    /// same days, so ages, history and deadlines keep their distance from today: each date,
    /// quoted or bare, each hour count in a `flags` block and each pop faction's
    /// `unformable_since`, a day count. The dates the game writes for "never"
    /// (`0.01.01`, `-5070.07.21` and `9999.01.01`), countdowns in days and the galaxy's years
    /// after 2200 stay, and so does text a player gave that reads as a date. A move that would
    /// put a dated value on one of those three is refused, because undoing it could not tell
    /// the two apart. The inverse carries the date displaced. Save documents only.
    SetDate {
        date: GameDate,
    },
    /// A save system's `star_class` and the `planet_class` of each of its star bodies,
    /// each written as given. Which bodies are stars and what they become is the caller's
    /// to say from the install's star classes; each must be one the system lists, once.
    /// A body whose class changes loses its own landscape, its `picture`, as in
    /// [`Op::SetBodyClass`]. The inverse carries the class, body classes and landscapes
    /// displaced. Save documents only.
    SetStarClass {
        system: u32,
        class: String,
        bodies: Vec<StarBody>,
    },
    /// A save planet's `planet_size`, star bodies included, written as given: nothing
    /// holds it to the range its class allows. Zero is refused; the inverse carries the
    /// size displaced. Save documents only.
    SetBodySize {
        body: u32,
        size: u32,
    },
    /// A save planet's timed `modifier`, written as given: one `timed_modifier` item per
    /// entry of `days`, each lasting that many days or `-1` for ever, added last as the
    /// game's `add_modifier` does. With `feature`, a planet feature (`pm_*`) whose static
    /// modifier `modifier` is, its `planet_modifier` line goes before `entity` too, unless the
    /// planet has it, and `days` may be empty. Days are written as given, a negative count
    /// that a save holds included. Each of `flags` the planet lacks goes last in its planet
    /// `flags`, dated its `date` or the save's date; a flag it holds is left as it is. A
    /// system's star is refused, and so are a modifier the planet has, days of 0, more than
    /// `MAX_MODIFIER_COPIES` items, a flag that is not an identifier or is listed twice and a
    /// save before Stellaris 4.0. The inverse removes what it wrote, the flags it wrote
    /// included. Save documents only.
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
    /// Every `timed_modifier` item naming `modifier` on a save planet, permanent or not, as
    /// the game's `remove_modifier` takes it, with `feature` every `planet_modifier` line
    /// naming that, and every line of each of `flags` the planet holds, its `flags` block
    /// with the last. A flag held as a timed block stays. A system's star is refused, and so
    /// are a planet with neither the modifier nor the feature, an item whose days are not a
    /// number, a flag that is not an identifier or is listed twice and a save before
    /// Stellaris 4.0. The inverse adds back what it took, each item with its days and each
    /// flag once with the date of its first line. Save documents only.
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
    /// A save planet's anomaly, `anomaly="<category>"` written after its `planet_orbitals`
    /// as given. Without `found_by`, the planet also goes last in the player's
    /// `events.anomalies` when the player has surveyed it, because the game lists an
    /// anomaly only when a survey turns it up; with it, in the lists of those countries,
    /// each once. A star takes one as any body does. A planet that has an anomaly is refused,
    /// and so is a save before Stellaris 4.0. The inverse removes what it wrote. Save
    /// documents only.
    AddAnomaly {
        body: u32,
        category: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        found_by: Option<Vec<u32>>,
    },
    /// A save planet's anomaly, and the planet from every country's `events.anomalies`,
    /// the list going with its last planet. A planet without one is refused, and so is a
    /// save before Stellaris 4.0. The inverse adds it back with the countries that had
    /// found it. Save documents only.
    RemoveAnomaly {
        body: u32,
    },
    /// Whether save country `country`, of any type, has surveyed planet, moon or star `body`.
    /// With `surveyed`, the body goes in the country's `surveyed_deposit_holders`, which the
    /// game keeps in `type`, `id` order; a country without the list gets one. A body no other
    /// country lists also gets what the game writes for a first surveyor: `surveyed_by` when
    /// it names nobody, and the surveyed bit of `binary_flags`, or `surveyed=yes` where a save
    /// of 3.10 to 3.14 writes no `binary_flags`. A body another country lists, as an empire
    /// lists its home system from the start, gets the list entry alone. No anomaly is rolled
    /// and no survey event runs, and an anomaly waiting on the body stays unfound. Without
    /// `surveyed`, the body leaves the list, which goes with its last entry, and loses a
    /// `surveyed_by` naming the country; the bit or `surveyed=yes` stays, as it does when the
    /// game's own `set_surveyed` takes a survey back. Found anomalies, stations and colonies
    /// stay as well. The game reads every body of a system the country owns as surveyed,
    /// whatever the list says. An unknown country, an unknown body and a body that is that way
    /// already are refused, and so is a save before Stellaris 3.10, whose countries list their
    /// surveys in `surveyed={ 0 1 2 }`. The inverse is the same op the other way with `marks`.
    /// Save documents only.
    SetSurveyed {
        country: u32,
        body: u32,
        surveyed: bool,
        /// What is written in place of what a survey writes, so that the body and the list get
        /// back what they held; filled only by the inverse of this op.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        marks: Option<SurveyMarks>,
    },
    /// [`Op::SetSurveyed`] for several bodies, with the country's list rewritten once however
    /// many there are. Bodies that are that way already are passed over, and it is refused when
    /// all of them are. The inverse is a batch of [`Op::SetSurveyed`], which rewrites the list
    /// once for each body it changed; undo puts the recorded bytes back in one go. Save
    /// documents only.
    SetSurveyedBodies {
        country: u32,
        bodies: Vec<u32>,
        surveyed: bool,
    },
    /// A system revealed to save country `country`, of any type: its id last in the country's
    /// `visited_objects`, and nothing else. On load the game, seen on 4.6.2 only, builds the
    /// rest of what the country knows from that list: `terra_incognita`, `intel_level` and
    /// `highest_intel_level`. A country without the list gets one. An unknown country, an
    /// unknown system and one the country has visited are refused. The inverse is
    /// [`Op::RemoveVisitedSystem`]. Save documents only.
    AddVisitedSystem {
        country: u32,
        system: u32,
    },
    /// [`Op::AddVisitedSystem`] for several systems, in the order given, with the country's
    /// list rewritten once however many there are. Systems the country has visited are passed
    /// over, and it is refused when it has visited all of them. The inverse is a batch of
    /// [`Op::RemoveVisitedSystem`]. Save documents only.
    AddVisitedSystems {
        country: u32,
        systems: Vec<u32>,
    },
    /// A system's id out of save country `country`'s `visited_objects`, and the list with its
    /// last id: only ever the inverse of [`Op::AddVisitedSystem`]. A system the list does not
    /// hold is refused. The inverse is [`Op::AddVisitedSystem`], which puts the id last. Save
    /// documents only.
    #[ts(skip)]
    RemoveVisitedSystem {
        country: u32,
        system: u32,
    },
    /// An empire's map border and fill, the fifth and sixth entries of its `flag.colors`,
    /// which the game paints its territory in only under `flag.use_map_color=yes`. `Some`
    /// writes both and turns that on; `None` turns it off and mirrors the first two flag
    /// colours into them, as the game does. Needs the six-entry list Stellaris 4.5 writes.
    /// The inverse carries the pair displaced only when map colours were on: it describes
    /// the change, and undo puts the bytes back exactly. Save documents only.
    SetEmpireMapColors {
        country: u32,
        colors: Option<MapColorPair>,
    },
    /// An empire's flag: its emblem, its background file and the first two entries of
    /// `flag.colors`, each written as given. Without `flag.use_map_color=yes`, a fifth or
    /// sixth entry that matched the first or second follows it, as the game keeps them.
    /// The player's empire has its flag in the save's `meta` rewritten the same way, which
    /// the load screen draws. The inverse carries the flag displaced. Save documents only.
    SetEmpireFlag {
        country: u32,
        flag: EmpireFlag,
    },
    /// A pre-FTL country's age, as the game's `set_pre_ftl_age_effect` leaves one, its new
    /// buildings aside: the country's `preftl_age` and the flag named after it, in place of the
    /// old age's flag and `start.cleared_flags`, with `start.flags`, each dated the save's date;
    /// the government's `type`, authority and civics; the emblem, background and first two
    /// colours of its flag; and `start.deposits` on the planet of its capital. Each
    /// `pre_ftl_tech_progress_situation` the country lists starts again in place, at no progress
    /// and with no flags, so it keeps the one situation it has; one with none gets none. Without
    /// a `start`, for an age the install does not know, the field, the age's flag and the
    /// situation are written alone. A part the country lacks, such as a government, is passed
    /// over. The capital's buildings and jobs stay the old age's until the game sets the next
    /// one, and the colony's designation is the game's to change on the next month. Refused for
    /// an unknown country, with [`OpError::Unchanged`] when the country's age and age flags are
    /// already these, and for a key that is not an identifier. The inverse is the
    /// [`Op::RestoreEntities`] that writes back the country and its situations, batched with an
    /// [`Op::RemoveDeposit`] per deposit added. Save documents only, and Stellaris 4.x ones for
    /// a start with deposits.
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
    /// A pre-FTL country, its colonies and its fleets, as the game leaves them the month after
    /// the colony is destroyed. Each colony it owns goes as [`Op::RemoveColony`] takes one, each
    /// fleet it owns, such as the station it has in orbit in the early space age, as
    /// [`Op::DeleteFleet`] takes one, but that its system gets no `previous_owner`, and then the
    /// country as [`Op::DeleteSystem`] takes a pre-FTL one: the country, its leaders and
    /// situations and the spy networks on it or of it become tombstones, and the other
    /// countries' relations with it go. The planet stays, its `original_owner` naming the dead
    /// country as the game leaves it. A [`PreFtlRemains::TombWorld`] also gives the homeworld
    /// its class, with that class's own model and landscape, its deposits, last in the planet's
    /// list, and those of its flags the planet lacks, dated the save's date; the planet's other
    /// deposits and its features stay, where the game rolls new ones. Another country's
    /// observation post over the planet stays. Refused for an unknown country, a country whose
    /// `type` is not `primitive`, whose sectors would be left naming a dead country, and what [`Op::RemoveColony`] refuses. The inverse is the [`Op::RestoreEntities`] that
    /// writes back every entity it rewrote, batched with an [`Op::RemoveDeposit`] per deposit
    /// added. Stellaris 4.x save documents only.
    DeletePreFtl {
        country: u32,
        leave: PreFtlRemains,
    },
    /// An empire's name, `country.<id>.name`, written as `{ key="…" literal=yes }` so the
    /// game shows it as typed: a name that is already literal has only its key rewritten,
    /// and any other name is replaced whole. The player's empire also has the gamestate
    /// header's `name` and the `name` in the save's `meta` rewritten, which the load screen
    /// lists the save under. A country without `custom_name=yes` gets it where the game
    /// writes it, so the game keeps the name rather than generating a new one. The
    /// adjective, species names and homeworld name stay. Empty is refused, and so is a
    /// name that changes nothing. The inverse carries the player's old header name, or the
    /// old name, the old `name` value whole when it was not a literal, and `custom_name`
    /// off when the rename added it. Save documents only.
    RenameEmpire {
        country: u32,
        name: String,
        /// The country's whole `name` value, written as it stands in place of the literal
        /// block `name` makes: what the inverse carries for a name the game generated. The
        /// header and `meta` still take `name`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        value: Option<String>,
        /// `false` takes the country's `custom_name=yes` away: what the inverse carries
        /// when the rename added it. `true`, the default, adds the mark when missing.
        #[serde(default = "yes")]
        #[ts(optional, as = "Option<bool>")]
        custom_name: bool,
    },
    /// What an empire has of one resource: the `<resource>=<amount>` line of its
    /// `modules.standard_economy_module.resources`, written to five decimals. An `amount` of 0
    /// takes the line out, and the block with its last line, as the game writes neither. A line
    /// the block lacks goes after the last one it holds of `after`, else first, and a module with
    /// no block gets one. A country without the module, such as a pre-FTL civilisation, an amount
    /// that is not finite, a resource that is not an identifier and the amount it has already are
    /// refused. An amount below 0 or over the empire's storage and a resource the install does not
    /// know are not, because the game loads them. The inverse is the same op with the old amount and, for a line taken out, the
    /// lines before it; or the [`Op::RestoreEntities`] that writes the country back, where this op
    /// would not write the old bytes the same. Save documents only.
    SetStoredResource {
        country: u32,
        resource: String,
        amount: f64,
        /// The resources the game lists before `resource`; filled from the install's definition
        /// order, and by the inverse from the block.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(optional, as = "Option<Vec<String>>")]
        after: Vec<String>,
    },
    /// A living leader's `level`. Lowering it takes out the leader's `experience`, which counts
    /// within a level; raising it keeps that. In a Stellaris 4.x save, and but for an envoy, each
    /// level up to [`crate::ops::rules::TOP_LEADER_LEVEL`] is a trait pick. A raise adds them to
    /// the ones waiting: an offer is on the table as `available_trait` lines, and
    /// `available_trait_selections` counts the picks after it. With no offer there it writes
    /// `offer` as the first of the picks, and none of them when `offer` is empty. Lowering takes
    /// as many of the waiting picks back, the offer last. A level of 0, one past 32 bits with a
    /// sign, a leader the save does not hold or keeps as dead, the level it has already and an
    /// `offer` with a key that is not an identifier are refused; a level over the top one is not,
    /// because the game loads it. The inverse is the same op with the old level, or the
    /// [`Op::RestoreEntities`] that writes the leader back, where that would not write the old
    /// bytes. Save documents only.
    SetLeaderLevel {
        leader: u32,
        level: u32,
        /// The traits the leader picks from first; rolled from the install, and by the inverse
        /// the ones taken back.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(optional, as = "Option<Vec<String>>")]
        offer: Vec<String>,
    },
    /// A living leader's age on the save's date. The save stores the age on the leader's own
    /// `date`, so this writes `age` less the whole years since then, its `days_frozen` not
    /// counted. For a leader younger than those years it writes `age=0` and moves `date` to the
    /// birthday, the save's day and month `age` years back and those days further, as the game
    /// dates a leader it hired; or to the day before one that [`Op::SetDate`] reads as "never".
    /// An age the save would store past 32 bits with a sign, a leader the save does not hold or
    /// keeps as dead and the age it has already are refused. The inverse is as
    /// [`Op::SetLeaderLevel`]'s. Save documents only.
    SetLeaderAge {
        leader: u32,
        age: u32,
    },
    /// A living leader's name as typed: the `full_names` of its `name`, and of the copy the
    /// `design` of a leader made in the empire creator has. Its `regnal_number` and
    /// `use_full_regnal_name` stay. A leader the save does not hold or keeps as dead, an empty
    /// name, one that cannot be quoted, the literal name it has already and a save that writes a
    /// `first_name` instead, such as a 3.4 one, are refused. The inverse is as
    /// [`Op::SetLeaderLevel`]'s, so a name the game made comes back whole. Save documents only.
    RenameLeader {
        leader: u32,
        name: String,
    },
    /// What an empire believes: the whole set of its `ethos`, in the order given, each in the
    /// place of one it had, as `ethic="…"` lines or in the `ethics` list, whichever the save
    /// writes. How many points a set may cost and which ethics exclude each other are rules of
    /// the install, so no set is refused for those. An empty set, a repeated ethic, one that is
    /// not an identifier, the set it has already and a country with no ethos, such as a space
    /// creature, are. The inverse is the same op with the old set, or the
    /// [`Op::RestoreEntities`] that writes the country back, where that would not write the old
    /// bytes. Save documents only.
    SetEmpireEthics {
        country: u32,
        ethics: Vec<String>,
    },
    /// A civic written last in an empire's `government.civics`, whether or not the empire meets
    /// its requirements, because the game keeps one that is not met and leaves it inactive. The
    /// date of the next reform and the council stay as they are. A civic it has, one that is not
    /// an identifier and a country with no government are refused. The inverse is
    /// [`Op::RemoveCivic`] with no `seat`. Save documents only.
    AddCivic {
        country: u32,
        civic: String,
    },
    /// A civic taken out of an empire's `government.civics`, and the list with its last. Where
    /// `seat` names the council seat the civic brings, that goes as the game takes it: its row
    /// of `council_positions` becomes a tombstone, its id and type leave the government's lists,
    /// and the leader who sat there loses its `council_location` and stays with the empire. A
    /// `seat` the empire does not have changes nothing. A civic it lacks, a `seat` every council
    /// has, such as the head of research, and a country with no government are refused. The
    /// inverse is [`Op::AddCivic`] for a civic that stood last and took no seat, else the
    /// [`Op::RestoreEntities`] that writes back what this rewrote. Save documents only.
    RemoveCivic {
        country: u32,
        civic: String,
        /// The councillor type the civic brings; filled from the install's councillors.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        seat: Option<String>,
    },
    /// A trait a living leader gains, as a `traits="…"` line. It takes the place of the first of
    /// `replaces` the leader has, the others it has going with that one. With none of them it
    /// goes after the leader's last trait, or before its `level` where the game writes the first.
    /// The game runs no `on_gained_effect` for it. Whether the leader could gain the trait in the
    /// game is not asked, because the game keeps and lists one of another class, one whose
    /// opposite the leader has and one past the usual number. A trait it has already, a key that
    /// is not an identifier and a leader the save does not hold or keeps as dead are refused. The
    /// inverse is [`Op::RemoveLeaderTrait`], or this op with the trait replaced, where that
    /// writes the old bytes, else the [`Op::RestoreEntities`] that writes the leader back.
    /// Stellaris 4.x save documents only.
    AddLeaderTrait {
        leader: u32,
        r#trait: String,
        /// The lower tiers of `trait`, held or not; filled from the install.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(optional, as = "Option<Vec<String>>")]
        replaces: Vec<String>,
    },
    /// A trait a living leader loses, with every line that names it. One it does not have, a key
    /// that is not an identifier and a leader the save does not hold or keeps as dead are
    /// refused. The inverse is [`Op::AddLeaderTrait`] where that writes the old bytes, as for
    /// the last trait, else the [`Op::RestoreEntities`] that writes the leader back. Stellaris
    /// 4.x save documents only.
    RemoveLeaderTrait {
        leader: u32,
        r#trait: String,
    },
    /// A trait a species gains, written last in the `traits` of its `species_db` row. Every pop of
    /// that species has it, in every empire, and no other species of its family does. The game
    /// keeps the list as written and works out what its pops make and where they can live again
    /// within a month. Whether the species could have the trait in the game is not asked, because
    /// the game keeps opposites, a trait of another archetype, any number of traits and any number
    /// of climate preferences. A trait it has already, a key that is not an identifier and a
    /// species the save does not hold are refused. The inverse is [`Op::RemoveSpeciesTrait`] where
    /// that writes the old bytes, else the [`Op::RestoreEntities`] that writes the row back. Save
    /// documents only.
    AddSpeciesTrait {
        species: u32,
        r#trait: String,
    },
    /// A trait a species loses, with every line that names it, since a save may list one twice.
    /// The game puts back the `trait_organic` of an organic species that lacks it. A trait it does
    /// not have, a key that is not an identifier and a species the save does not hold are refused.
    /// The inverse is [`Op::AddSpeciesTrait`] where that writes the old bytes, as for the last
    /// trait, else the [`Op::RestoreEntities`] that writes the row back. Save documents only.
    RemoveSpeciesTrait {
        species: u32,
        r#trait: String,
    },
    /// A candidate hired: out of the pool of the empire that has them as one, whose last
    /// candidate takes the place left, onto the end of its `owned_leaders`, with the save's date
    /// as `recruitment_date`, as the game hires one. An empire at its leader cap is not refused,
    /// because the game keeps the leaders over it. A leader the save does not hold or keeps as
    /// dead and one in no pool are refused. The inverse is the [`Op::RestoreEntities`] that writes
    /// both entities back. Stellaris 4.x save documents only.
    RecruitLeader {
        leader: u32,
    },
    /// A new leader last in an empire's `owned_leaders`, hired on the save's date and posted
    /// nowhere, written as the game writes one it makes. They take the lowest dead slot of the
    /// `leaders` table one generation on, or past the highest, and `last_created_leader` takes
    /// their id. Everything written is in `leader`, whose keys are written as given: only an empty
    /// one or one that cannot be written, a level of 0, a number past 32 bits with a sign, and a
    /// species, planet or ship the save does not hold are refused, and so is a country without
    /// `owned_leaders`. The inverse is [`Op::RemoveLeader`], or for a leader with a flag of an
    /// [`event_story`](crate::entity::event_story) the [`Op::RestoreEntities`] that leaves that
    /// story alone. Stellaris 4.x save documents only.
    AddLeader {
        country: u32,
        leader: Box<NewLeader>,
    },
    /// A paragon, a named leader the game's scripts make once, last in an empire's `owned_leaders`.
    /// The leader is written as [`Op::AddLeader`] writes one, with the lines a paragon's entry has
    /// beside them, and as a species of their own, a `species_db` row past the highest, or as the
    /// species of the save `species` names. The global `saved_event_target` named `event_target`
    /// names them: the save's one when it has it, as after they died, else a new one. Each of
    /// `global_flags` the save lacks is set on its date, and so is each of `country_flags` the
    /// country lacks, in its `flags`. Each of `variables` the country lacks goes in its place by
    /// name in the country's `variables`, and one it has keeps its value. Each of
    /// `capital_deposits` the planet of the country's capital has none of is added to it as
    /// [`Op::AddDeposit`] adds one, and a country without such a planet gets none. Each of `events`
    /// not waiting on the country already is left there as [`Op::AddGray`] leaves one.
    /// `last_created_species_ref` stays, as the game numbers its next species past the row. An
    /// empire at its leader cap is not refused, and neither is a paragon who died or left. Refused
    /// are what [`Op::AddLeader`] refuses in a leader or a country, a word of the species, the
    /// target, a flag, a variable, a deposit or an event that is empty or cannot be written, a
    /// variable listed twice or with a value that is no finite number, a species the save does not
    /// hold, `events` for a country without a `standard_event_module`, and a paragon
    /// [`get_paragon_presence`](crate::entity::get_paragon_presence) finds alive. One with
    /// `global_flags` is refused too in a save without a top-level `flags` block, as
    /// [`Op::AddFlag`] is, though every save the game writes has one. The inverse is the
    /// [`Op::RestoreEntities`] that takes the rows out and writes back what this rewrote, in a
    /// batch after an [`Op::RemoveDeposit`] for each deposit added. Stellaris 4.x save documents
    /// only.
    AddParagon {
        country: u32,
        paragon: Box<NewParagon>,
    },
    /// Gray, the leader who turns into a ship or an army, on their way to an empire: the event the
    /// game's own story makes them with, left waiting on the country to fire on the next day
    /// played. The game then makes Gray's country and leader and has the empire meet them, and
    /// the player picks a form. The event goes after the last `delayed_event` of the country's
    /// `standard_event_module`, or first in a module without any, in the shape the game writes
    /// one. An empire no player runs is not refused, though the game was not seen to pick a form
    /// for one. Refused are a country the save does not hold, one without that module, and a
    /// second Gray, on their way or made already, because the game keeps track of the last alone.
    /// The inverse is the [`Op::RestoreEntities`] that writes the country back. Stellaris 4.x
    /// save documents only.
    AddGray {
        country: u32,
    },
    /// A leader an empire owns dismissed. Their entry becomes a tombstone, and they leave
    /// `owned_leaders`, their council seat, and the ship, army or colony they lead; an empire
    /// losing its `ruler` or `heir` loses that line, and the heir takes over on the first day, or
    /// the game makes a new ruler. An envoy leaves the relations, spy network, federation,
    /// galactic community and shroud patron they are at, an advocate their ideology, and a first
    /// contact under way waits for another. An astral rift the leader is exploring keeps its
    /// progress and waits for another explorer. Its fleet, which the game would keep missing in
    /// action until 9999, comes back idle to the point it went missing from, to its owner's
    /// capital, a planet or an arkship, when that names no system the save holds, and with neither
    /// to the centre of the system nearest to where it is missing. The top-level `saved_leaders`
    /// get the null id for them. What else names them is left, as the game leaves it for a leader
    /// who dies: saved event targets, the scopes of events under way, finished rifts, dig sites
    /// and first contacts, and a country's own `saved_leaders`. An event still waiting on the
    /// empire to start their story goes, for the paragons whose story
    /// [`event_story`](crate::entity::event_story) knows, and so does the flag the hire set
    /// beside it. That flag goes from a story under way too when the game takes it off for a
    /// leader who dies. Both stay while another of the empire's leaders has the leader flag the
    /// story goes by. A leader the save does not hold or keeps as dead and one no empire owns,
    /// such as a candidate, are refused. The inverse is the [`Op::RestoreEntities`] that writes
    /// back every entity it rewrote.
    ///
    /// A leader [`Op::AddLeader`] added since the file was opened gives their slot back: a dead
    /// one they took gets its tombstone back, and one past the end of the table goes with them
    /// when no other follows it. One a saved event target names, as it does a paragon,
    /// leaves a tombstone of their own instead, so that no later leader takes the id.
    /// `last_created_leader` goes back to the leader added in the highest slot, which after a
    /// dismissal may not be the last one added. Stellaris 4.x save documents only.
    RemoveLeader {
        leader: u32,
    },
    /// A leader an empire owns moved to `country`, ruler and heir included: they leave what
    /// [`Op::RemoveLeader`] takes a leader from, but `saved_leaders`, and go last in the new
    /// empire's `owned_leaders`, posted nowhere, with its id as their `country`. Their `creator`,
    /// species, traits and flags stay. When the game starts a story from one of their traits, as it
    /// does from Keides', the new empire also gets each flag that stops it which the old one holds,
    /// with its value, and the old one keeps them. When the old empire counts how far a leader with
    /// one of their traits has come, as it does for Orun Veyth, the new one gets the count,
    /// or keeps its own when that is as high or higher, and the flag beside it in the same way. The
    /// deposit that count works through,
    /// as Th'aal Hask'Guron's does, is added to the new empire's capital as [`Op::AddParagon`] adds
    /// one, and the old capital keeps its own. An event [`Op::RemoveLeader`] would take goes over
    /// with the days it has left, and its flag with it, where
    /// [`story_can_start`](crate::entity::story_can_start). A leader the save does not hold or
    /// keeps as dead, one no empire owns, a country without `owned_leaders` and the empire that has
    /// them already are refused. The inverse is the [`Op::RestoreEntities`] that writes back every
    /// entity it rewrote, in a batch after an [`Op::RemoveDeposit`] for a deposit added. Stellaris
    /// 4.x save documents only.
    SetLeaderEmpire {
        leader: u32,
        country: u32,
    },
    /// A new save system with its bodies, their deposits and its lanes, written as the
    /// game writes a system it spawns by script. It takes `last_created_system + 1`, which
    /// must be the number of systems the save holds, and takes that number when the counter
    /// holds the null id; planets and deposits take the lowest
    /// dead slot of their tables first. Its name leaves the save's pool of unused star
    /// names, or failing that of black hole names, when one holds it. A system standing
    /// in a nebula's radius joins that nebula, as a system moved there does. A point farther
    /// from the centre than [`crate::ops::rules::GALAXY_REACH`] times the galaxy's radius is
    /// refused. The inverse is [`Op::RemoveSystem`]. Stellaris 4.x save documents only.
    AddSystemFromSpec {
        spec: SystemSpec,
    },
    /// A new deposit of type `kind` on a save planet, a star, moon or colony included,
    /// written as the game writes one: an entry of the `deposit` table in the lowest dead
    /// slot one generation on, or past the highest, and its id last in the planet's
    /// `deposits`, which the planet gains when it has none. The type is written as given:
    /// only an empty one, or one that is not an identifier, is refused. The inverse is
    /// [`Op::RemoveDeposit`]. Stellaris 4.x save documents only.
    AddDeposit {
        body: u32,
        kind: String,
    },
    /// A deposit of a save planet, a colony included, as the game removes one: its entry becomes
    /// the tombstone `<id>=none` and its id leaves the planet's `deposits`, which goes with
    /// its last id. A station working it is left standing. A deposit an
    /// [`Op::AddDeposit`] wrote gives its slot back: a reused slot gets back the
    /// tombstone that stood there before the add, and an appended one goes when it is last,
    /// else becomes a tombstone. A deposit held by no planet is refused. The inverse adds
    /// one of the same type to the same planet. Stellaris 4.x save documents only.
    RemoveDeposit {
        deposit: u32,
    },
    /// A line the game draws at `orbit` about a save system's centre, or about its body
    /// `around`, that stands apart from every body: an entry of the `orbital_line` table with
    /// the id past the highest it has held, and that id in the system's `orbital_line`, which
    /// the system gains after its `planet` lines when it has none. A line about the centre
    /// names the null id as its `moon_of` and stands at 0, 0; one about a body names the
    /// body, its point and the system. The coordinate ends `randomized=no` as the table's
    /// other entries do, or in a table with none as 3.x and 4.6 saves write it. An orbit
    /// that is not above zero, a body the system does not list and a line the system lists
    /// already at that orbit about the same centre are refused, and so is a save with no
    /// table. The inverse is [`Op::RemoveOrbitalLine`]. Save documents only.
    AddOrbitalLine {
        system: u32,
        orbit: f64,
        around: Option<u32>,
        /// The id to write the line back as, which only the inverse of
        /// [`Op::RemoveOrbitalLine`] fills: the slot its tombstone stands in, or the one past
        /// the end. An id the table holds a line as is refused.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        line: Option<u32>,
        /// The coordinate to write back, which only the same inverse fills, so a line about a
        /// body the save no longer holds, or one that has moved, goes back as it stood. With
        /// `line` given, `around` is not checked against the system's bodies.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        coordinate: Option<LineCoordinate>,
    },
    /// One of a save system's orbit lines taken out: its entry becomes the tombstone
    /// `<id>=none` and its id leaves the system's `orbital_line`, which goes with its last
    /// id. A line an [`Op::AddOrbitalLine`] wrote gives its slot back, as
    /// [`Op::RemoveDeposit`] gives back an added deposit's. A line the system does not list
    /// is refused. The inverse writes the line back with its id.
    RemoveOrbitalLine {
        system: u32,
        line: u32,
    },
    /// A save system [`Op::AddSystemFromSpec`] added since the file was opened, rolled again
    /// in place: its star class, initializer, belts, radii and bodies with their deposits
    /// become the spec's, and its id, position and lanes stay: the spec's `x`, `y` and
    /// `lanes` are ignored. The old bodies' slots and asteroid names are freed before the
    /// new bodies take theirs, and a new name swaps places in the pools of unused star
    /// and black hole names as [`Op::RenameSystem`] does. The orbit lines about the old
    /// bodies go, since the new bodies may take their ids; the lines about the centre stay. A
    /// country that surveyed the old bodies no longer lists them, and the inverse doesn't put
    /// that back. The inverse rolls the old system back in,
    /// read back as a spec that carries the system's position and lanes as they stand.
    /// Save documents only.
    ReplaceSystemFromSpec {
        system: u32,
        spec: SystemSpec,
    },
    /// The `nebula`th nebula's members made turbulent or calm. A turbulent member carries
    /// `turbulent_nebula` and a `turbulent_nebula_*` cloud; a calm one neither, its cloud
    /// swapped back to a calm type its star class takes. A member already so is left
    /// alone, and a nebula none of whose members would change is refused. A home system
    /// is made turbulent too, which the game never does; the description names it. The
    /// inverse is the [`Op::SetNebulaFootprints`] that puts back each member it changed.
    /// Stellaris 4.x save documents only.
    SetNebulaTurbulent {
        nebula: usize,
        turbulent: bool,
    },
    /// Each system's nebula footprint set as given: its `nebula_cloaking` and
    /// `turbulent_nebula` modifiers, and its cloud, the last nebula ambient object it
    /// lists. A cloud with another id takes that one's place, written back in its own
    /// slot. What the inverse of a nebula op carries, so that undoing it puts back the
    /// clouds and modifiers its members had rather than new ones. The inverse carries the
    /// footprints displaced. Stellaris 4.x save documents only.
    SetNebulaFootprints {
        footprints: Vec<NebulaFootprint>,
    },
    /// A save body put at `radius` and `angle` about its parent's point: the system centre
    /// for a planet, its `moon_of` body for a moon. Angles are degrees, written normalised
    /// to [0, 360). Its `orbit` becomes the radius, and every moon under it moves by the
    /// same step with its own `orbit` kept. Each fleet parked in orbit of a body that moves,
    /// one in the system's `fleet_presence` whose `movement_manager` is `move_idle` and
    /// names the body, moves by the body's step with its ships: stations, an Orbital Ring's
    /// station fleet and fleets parked there alike, with those docked at a starbase that
    /// moves. So does each `megastructures` row tied
    /// to a body that moves, and each orbit line drawn about one. An orbit line at the body's
    /// old orbit about what it orbits takes its new orbit, unless another body shares the old
    /// one or a line stands at the new one; the inverse is then a [`Op::Batch`] that also
    /// writes those lines back by id where they stood. A fleet on its way stays where it is.
    /// `system` must be the body's own. A body at the system's centre and a ring world segment
    /// are refused. When
    /// the body now reaches further than the system did, or outside its `inner_radius`,
    /// that radius grows to the body's reach plus its margin, and the inverse is a
    /// [`Op::Batch`] that also puts it back. Stellaris 4.x save documents only.
    MoveBody {
        system: u32,
        body: u32,
        radius: f64,
        angle: f64,
    },
    /// A save body made a moon of the body `parent` names, a planet of it when that is a
    /// star, or a planet of the system's centre, then put at `radius` and `angle` about its
    /// new parent as
    /// [`Op::MoveBody`] puts it. `moon_of` and both parents' `moons` are written, and
    /// the moon bit of `binary_flags` is set for a moon and cleared otherwise. A parent
    /// outside the system, a moon, the body itself or one of its moons, and a parent at the
    /// system's centre are refused, and so are the primary body, a ring world segment and a
    /// body with moons made a moon of a planet. The inverse puts the old parent back. Stellaris 4.x save
    /// documents only.
    SetBodyParent {
        system: u32,
        body: u32,
        parent: Parent,
        radius: f64,
        angle: f64,
    },
    /// A save's natural wormhole put at `radius` and `angle` about its system's star, as
    /// [`Op::MoveBody`] places a planet. Angles are degrees, written normalised to
    /// [0, 360). Only `coordinate.x` and `.y` of the `natural_wormholes` entry are written: a
    /// wormhole has no orbit, and the system's `inner_radius` is left as it is. An entry
    /// whose bypass is not a `wormhole`, such as a shroud tunnel, is refused. The inverse
    /// moves it back to its old point. Stellaris 4.x save documents only.
    MoveWormhole {
        wormhole: u32,
        radius: f64,
        angle: f64,
    },
    /// A natural wormhole pair between save systems `a` and `b`, written with only what the
    /// game does not fill in on load. Each end gets a `natural_wormholes` entry holding its
    /// point and its bypass, and a `bypasses` entry holding `type="wormhole"`, `active=yes`,
    /// the other end's bypass as `linked_to` and its `natural_wormholes` entry as `owner`;
    /// each table's new ids follow its highest. Each system lists its end in a
    /// `natural_wormholes` list after its `hyperlane` block, or after `star_class` without
    /// one. The game fills in the systems' `bypasses` lists and each country's
    /// `usable_bypasses` on load. `a`'s end stands at 180° and `b`'s at 90°, just outside
    /// each system's `inner_radius`, where the game puts a pair it spawns without a random
    /// position. A pair of one system, and a system that already has a natural wormhole or
    /// a shroud tunnel, are refused. The inverse is [`Op::RemoveWormholePair`].
    /// Stellaris 4.x save documents only.
    AddWormholePair {
        a: u32,
        b: u32,
        /// The two ends' points in place of the ones the op picks: what the inverse of
        /// [`Op::RemoveWormholePair`] carries, so that the pair comes back where it stood.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        at: Option<PairPoints>,
    },
    /// The natural wormhole pair between save systems `a` and `b`, named in either order.
    /// Both ends' `natural_wormholes` and `bypasses` entries are erased, and their ids leave
    /// both systems' `natural_wormholes` and `bypasses` lists, each list going with its last
    /// id. Each country's `usable_bypasses` is left for the game to rebuild on load, and a
    /// fleet's `bypass_from` and `bypass_to` are left as they are. Two systems that are not
    /// the ends of one wormhole are refused, a shroud tunnel included, and so is a wormhole
    /// whose other end has no `natural_wormholes` entry. The inverse adds the pair back at
    /// the points it stood at, numbered as [`Op::AddWormholePair`] numbers a new one.
    /// Stellaris 4.x save documents only.
    RemoveWormholePair {
        a: u32,
        b: u32,
    },
    /// The ring bit of a save body's `binary_flags`, set when `ring` and cleared when not:
    /// the statement is written before `entity_planet_class` or `coordinate` when the body
    /// has none, and goes when only the bit set beside any other is left. The body's class
    /// is not checked. A ring given to a moon, a body with the moon bit, is refused, and a
    /// ring bit already as asked is refused with [`OpError::Unchanged`]; a moon's ring may
    /// still be taken off. The inverse flips `ring`. Stellaris 4.x save documents
    /// only.
    SetBodyRing {
        body: u32,
        ring: bool,
    },
    /// A save planet's model: `entity_name="<entity>"` written on the line after its
    /// `entity=N`, which stays, or rewritten in place, or removed with the `binary_flags` bit
    /// an initializer's model sets when `None`. The model is written as given, on any class:
    /// only one that is not an identifier is refused, and so are a star and a model already
    /// as asked. A class change in game drops the model. The inverse sets the old one back,
    /// without that bit. Stellaris 4.x save documents only.
    SetBodyModel {
        body: u32,
        entity: Option<String>,
    },
    /// A save body's landscape, the picture behind it in the planet view: `picture="<key>"`
    /// rewritten where it stands, or written on the line after `planet_size`, or removed when
    /// `None`, so the body shows its class's own. A star takes one as any body does. The key
    /// is written as given, with or without art in the install. Text that would break the
    /// file's syntax and a landscape already as asked are refused. A class change drops the
    /// landscape. The inverse sets the old one back. Save documents only.
    SetBodyLandscape {
        body: u32,
        landscape: Option<String>,
    },
    /// A save planet's class, written as the game's `change_pc` writes one: `planet_class`
    /// becomes `to`'s class, and `entity_name` and `picture` go, so the planet takes the new
    /// class's own model and landscape. `entity` becomes 0 when it is past the `models` `to`
    /// has, and stays otherwise. `binary_flags`, deposits, modifiers and the colony stay as they are. The install
    /// knows what each class is and the bytes do not, so the caller says, in `from` for the
    /// class the planet has and `to` for the new one. A star, a class that never changes
    /// taken from or to, a colony taken from or to a class not open to colonies, a `from`
    /// that is not the planet's class, a planet with a megastructure and a class it already
    /// has are refused. `look`, when given, is written in place of that model, index and
    /// landscape, and its index must be below the `models` `to` has: it is what the inverse
    /// carries, so that undoing a change puts back the look the planet had. Stellaris 4.x save documents only.
    SetBodyClass {
        body: u32,
        from: PlanetClassRule,
        to: PlanetClassRule,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        look: Option<PlanetLook>,
    },
    /// A new asteroid belt of type `kind` at `radius`, last in the system's
    /// `asteroid_belts`, which the system gains when it has none. A belt reaching past the
    /// system's bodies and belts, or outside its `inner_radius`, grows that radius as a moved
    /// body does. The inverse is [`Op::RemoveBelt`] at the new last index, batched with
    /// the old inner radius when it grew. Stellaris 4.x save documents only.
    AddBelt {
        system: u32,
        kind: String,
        radius: f64,
    },
    /// The `index`th belt of the system's `asteroid_belts`, counted from 0; the block goes
    /// with its last belt. The inverse adds it back, last. Stellaris 4.x save documents only.
    RemoveBelt {
        system: u32,
        index: usize,
    },
    /// The `index`th belt's `inner_radius`. Its asteroids stay where they are; the app
    /// moves them in the same [`Op::Batch`]. A belt moved past the system's reach grows its
    /// `inner_radius` as [`Op::AddBelt`] does. Its own inverse, batched with the old
    /// inner radius when it grew. Stellaris 4.x save documents only.
    SetBeltRadius {
        system: u32,
        index: usize,
        radius: f64,
    },
    /// The `index`th belt's `type`, written as given: only one that is not an identifier
    /// is refused. Its own inverse. Stellaris 4.x save documents only.
    SetBeltKind {
        system: u32,
        index: usize,
        kind: String,
    },
    /// A save system's `inner_radius`, with `outer_radius` the session's outer offset past
    /// it. A radius inside the system's outermost body or belt, or below the session's
    /// smallest inner radius, is refused unless it is no smaller than the value the system
    /// already holds. Its own inverse. Stellaris 4.x save documents only.
    SetInnerRadius {
        system: u32,
        radius: f64,
    },
    /// A save planet and its moons taken from their system into system `to`: their
    /// `planet=` lines leave the old system and follow the new one's last, and their
    /// `origin` becomes `to`. The planet keeps its angle about the centre on an orbit the
    /// inner radius offset past the new system's reach, or goes to `at` when given, as
    /// [`Op::MoveBody`] places a body. Its moons keep their places about it, and the
    /// new system's `inner_radius` grows as a moved body's does. A moon, or a planet of a
    /// companion star, becomes a planet of the new system's centre: it leaves its parent's
    /// `moons` and loses `moon_of` and the moon bit. The colony of each colonised body
    /// moves between the two systems' `colonies`, and the station fleet of each body with
    /// one between their `fleet_presence`, it and its ships taking the new `origin`, their
    /// points shifted with the body. So does each fleet parked in orbit of a moved body, with
    /// the starbase of an Orbital Ring or a citadel among them, which goes last in the new
    /// system's `starbases`, and each fleet docked at such a starbase. The first of the old
    /// system's `starbases` owns it and stays, as every other fleet does. A construction ship's
    /// order to build a megastructure at a moved body has its `coordinate` carried the same way.
    /// Each orbit line drawn about a moved body leaves the old system's `orbital_line` for the new
    /// one's, taking `to` as its `origin` and its point shifted with the body. A planet's line at
    /// its old orbit about the centre moves to the new system at its new orbit, by
    /// [`Op::MoveBody`]'s rule, the new system's lines standing for the old one's. A star, a
    /// system with no bodies to join, a ring world segment and a planet or moon with a
    /// megastructure are refused, and so is an owned planet or moon another country controls. The
    /// inverse moves it back to its old point, batched with the old inner radius when it grew.
    /// Stellaris 4.x save documents only.
    MoveBodyToSystem {
        body: u32,
        to: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        at: Option<OrbitPlacement>,
    },
    /// A save fleet stood at point `at` of system `system` with its ships, in orbit of planet
    /// `body` when given. It is left as the game leaves an idle fleet: `move_idle`, with no
    /// path, target or order. Its patrol (`auto_movement`) and its script's `actions` go too,
    /// because the game sends a fleet home for either, and a dig site or an astral rift it
    /// works holds no fleet, a rift still being explored keeping its progress for the next
    /// explorer. The fleet's coordinate and each ship's `coordinate` and
    /// `target_coordinate` take the point, the ships keeping their places about the fleet, and
    /// `combat.coordinate` the system. The fleet leaves the old system's `fleet_presence` for
    /// the new one's, and its ships the old one's `aura_presence` and `ftl_inhibitor_presence`
    /// for the new one's, as a colony aboard does `ship_colonies`. A fleet missing in action
    /// comes back from hyperspace, its `return_date` and `mia_from` cleared. Any fleet moves, a
    /// station's, a starbase's and one in combat among them, and a starbase whose fleet moves stays
    /// in its system's list. A fleet or system the save lacks, a point that is not finite, a body
    /// of another system and
    /// a fleet already parked there are refused. The inverse is the [`Op::RestoreEntities`]
    /// that writes back every entity it rewrote. Stellaris 4.x save documents only.
    MoveFleet {
        fleet: u32,
        system: u32,
        at: (f64, f64),
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        body: Option<u32>,
    },
    /// A save fleet deleted as [`Op::DeleteSystem`] takes one in its system: the fleet, its
    /// ships, its template, the armies aboard and the leaders of both become tombstones, and
    /// leave their countries' lists. A colony aboard goes as [`Op::RemoveColony`] takes one.
    /// The fleet leaves its system's `fleet_presence`, its ships `aura_presence` and
    /// `ftl_inhibitor_presence` and the colony `ship_colonies`, and a dig site or an astral
    /// rift it works holds no fleet, a rift still being explored keeping its progress for the
    /// next explorer. A starbase whose station is one of the ships goes too, with its
    /// queues, as the game removes an outpost: out of waystation networks and out of the
    /// system's `starbases`, where the first place holds the null id and `previous_owner` its
    /// owner. A body the fleet was the station or the starbase of loses `orbital_defence` or
    /// `shipclass_orbital_station` and, when it has no colony and no other station, its
    /// controller. A leader who goes leaves what [`Op::RemoveLeader`] takes one from. An astral
    /// rift it was the station of loses its station and its owner. The
    /// owner, a guardian's country included, other fleets' orders, those orbiting the starbase
    /// and saved event targets are left for the game. Any fleet goes, an empire's only one and
    /// one in combat among them, but the arkship that is an empire's capital is refused,
    /// because it leaves the empire with no valid capital, and so is a fleet the save lacks.
    /// The inverse is the [`Op::RestoreEntities`] that writes back every entity it rewrote.
    /// Stellaris 4.x save documents only.
    DeleteFleet {
        fleet: u32,
    },
    /// A save planet's or moon's name, written as the game writes a name a player typed:
    /// `name={ key="<name>" literal=yes }`. Each moon, and each moon of a moon, whose name
    /// holds the body's old name as the value of a `PARENT` variable, as
    /// `SUBPLANET_NAME_FORMAT` names a moon after its planet, holds the new one there. A
    /// moon holding something else there keeps it. A [`NewName::Block`] is written in place
    /// of the literal instead: it is what the inverse carries, so that undoing a rename puts
    /// back the name as it stood. An empty name, a name the body already has, and a star are refused: the
    /// system's primary body, or a body of a star's class, whose planets hold its name in
    /// copies of their own. Save documents only.
    RenameBody {
        body: u32,
        name: NewName,
    },
    /// The colony on a save planet or moon, as the game's `destroy_colony` leaves it, while
    /// the planet stays: the planet loses `colony`, `owner`, `controller`, `colonize_date`
    /// and `orbital_defence`. The colony, its pop groups, jobs, districts, zones and
    /// buildings, its defence armies and its orbital ring's starbase, ships, fleet, queues
    /// and the construction items in those queues become tombstones. A system's own
    /// starbase that `orbital_defence` names stays. The colony leaves its system's
    /// `colonies`, and the owner's colony, planet, army and fleet lists lose what went, as
    /// do an occupier's and the armies' owners'. Their queues at the planet are left with no
    /// owner, as the game leaves them, and the items in them stay. A country whose
    /// `capital` it was gets the colony with the most pops of those it keeps. A species'
    /// `home_planet` is left for the game. Refused for an army aboard a ship and a
    /// megastructure on or around the planet. The inverse is the [`Op::RestoreEntities`] that writes back every entity it rewrote. Stellaris 4.x
    /// save documents only.
    RemoveColony {
        body: u32,
    },
    /// A save planet and its moons, or a moon alone, as the game's `remove_planet` leaves
    /// it: each body's entry becomes `<id>=none` and its `planet=` line leaves the system.
    /// A moon deleted alone leaves its parent's `moons`. A colonised body first loses its
    /// colony as [`Op::RemoveColony`] takes it, and a mining or research station goes with
    /// the body it works: its fleet and ships become tombstones and leave the system's
    /// `fleet_presence` and the controller's `owned_fleets` and `controlled_planets`. An
    /// uncolonised body a country controls with no station leaves its `controlled_planets`.
    /// Deposits, survey lists, event targets, fleets in orbit and orphaned construction
    /// queues are left for the game. A dig site on a deleted body goes as
    /// [`Op::RemoveDigSite`] takes it, and the body leaves each country's `events.anomalies`
    /// as [`Op::RemoveAnomaly`] takes it out. A habitat's host loses its `habitat<id>` flag,
    /// and the system its `has_habitat` flag once no habitat is left in it. A star, an
    /// uncolonised body a starbase orbits, a ring world segment, which goes with the whole
    /// ring as [`Op::DeleteRingWorld`] takes it, and a megastructure on or around it are
    /// refused, as is any colony
    /// [`Op::RemoveColony`] refuses. The inverse is the [`Op::RestoreEntities`] that
    /// writes back every entity it rewrote, batched with an [`Op::AddDigSite`] per site it
    /// removed. A body [`Op::AddBody`] added since the file was opened goes as
    /// [`Op::RemoveBody`] takes it, and is refused while it has moons; its inverse adds
    /// it back, then its site and anomaly. Stellaris 4.x save documents only.
    DeleteBody {
        body: u32,
    },
    /// A `megastructures` row the file held, as the game leaves one it destroys: the row becomes
    /// `<id>=none`, and its id leaves its system's `megastructures` and its owner's
    /// `owned_megastructures`, each list going with its last id. Its body no longer names it, in
    /// its `megastructure` key or, from Stellaris 4.6, its `megastructures` list, nor does any
    /// other planet whose list kept its id. A 4.5 key naming it names the newest row left on the
    /// body instead: the last added since the file was opened, else the one with the highest id,
    /// a guess until a save the game wrote shows which. Alone on its body, the row takes the
    /// planet flags `has_megastructure`, `has_arc_furnace`, `ruined_orbital_ring_planet` and
    /// `has_orbital`, with a Galactic Hall's `has_galactic_hall_megastructure` and `megastructure`
    /// going with `has_megastructure`, and an Arc Furnace's
    /// `entity_name="invisible_turret_entity"`. Beside other rows it takes only a mark `marks`
    /// say its type leaves and every row left is known not to, so without `marks` a shared body
    /// keeps them all. The body and
    /// its colony stay. A row with `save_on_death=1` is logged in `dead_mega_structure` as the game
    /// logs it: a `map` line from its id to a new `objects` entry holding its type and system. A
    /// row with a `gateway`, `relay_bypass`, `lgate` or `quantum_catapult` bypass takes it along:
    /// the bypass row is emptied, and its id leaves the system's `bypasses` and every other
    /// bypass's `connections`, `active_connections` and `linked_to`. Each country's
    /// `usable_bypasses` and a fleet's `bypass_from` and `bypass_to` are left for the game, as
    /// [`Op::RemoveWormholePair`] leaves them. The system's and owner's flags stay. With
    /// `dismantle`, what the type's dismantle takes back goes too: each `timed_modifier` item of
    /// the system and its bodies naming one of its modifiers, each deposit of its types on those
    /// bodies, which becomes a tombstone and leaves its body's `deposits`, and each owner variable
    /// it lowers, unless that would take the variable below 0. A row upgrading goes with its
    /// `upgrade` block. A row standing in no system, a ring world's row, which goes with the whole
    /// ring as [`Op::DeleteRingWorld`] takes it, a bypass of any other kind, and a modifier,
    /// deposit type or variable that is not an identifier are refused. The inverse is the
    /// [`Op::RestoreEntities`] that writes back every entity it rewrote. A row
    /// [`Op::AddMegastructure`] added since the file was opened goes as [`Op::RemoveMegastructure`]
    /// takes it. Stellaris 4.x save documents only.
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
    /// A save system's ring world, whole: each segment, a body whose class starts with
    /// `pc_ringworld` (the damaged ones too) or `pc_shattered_ring`, goes as
    /// [`Op::DeleteBody`] takes a body, with its moons, its colony and the station working
    /// it, and each `megastructures` row the session's ring world types name, by the type's
    /// key starting with `ring_world` or `ringworld` for a type the install does not define,
    /// goes as [`Op::DeleteMegastructure`] takes a row. With `radius`, only the segments and
    /// rows standing within 5 of it from the system's centre go; without it, every ring of
    /// the system. The system loses the flags of each ring deleted: those of each entry of
    /// `rings` whose radius is within 5 of where the ring stands, a ring with nothing standing
    /// off the star standing at 45, and none for a ring no entry lists. Without `rings`, the
    /// only entry is the base game's ring at 45, with `ring_world_built` and `ring_section_1`
    /// to `ring_section_3`. When no segment or ring row is left in the system, it also loses
    /// every flag named as a section of an entry, its `sections` prefix followed by digits.
    /// Its star loses the planet
    /// flag `has_megastructure` unless a ring world segment or row is left in the system or
    /// a row left names the star. A fleet of the system that orbits a deleted segment and does not go
    /// with it, such as a fallen empire's deep-space citadel, stays where it stands and
    /// orbits the star instead: its `movement_manager.orbit.orbitable.planet` names the star.
    /// The system's other bodies and flags, its debris and the owners' flags stay. Refused
    /// for a system with no segment or row at `radius`, a radius that is not above 0,
    /// another megastructure on or around a segment, and any colony [`Op::RemoveColony`]
    /// refuses. The inverse is the
    /// [`Op::RestoreEntities`] that writes back every entity it rewrote, batched with an
    /// [`Op::AddDigSite`] per site it removed. Stellaris 4.x save documents only.
    DeleteRingWorld {
        system: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        radius: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        rings: Option<Vec<RingFlags>>,
    },
    /// Save entities written back whole, each over whatever stands for it now: what
    /// [`Op::RemoveColony`], [`Op::DeleteBody`], [`Op::DeleteMegastructure`],
    /// [`Op::MoveMegastructure`], [`Op::DeleteRingWorld`], [`Op::DeleteSystem`],
    /// [`Op::DeletePreFtl`], [`Op::SetPreFtlAge`], [`Op::MoveFleet`], [`Op::DeleteFleet`],
    /// [`Op::RemoveLeader`], [`Op::SetLeaderEmpire`], [`Op::AddParagon`] and [`Op::AddGray`]
    /// invert to.
    /// Each text must be one statement keyed by its id, the entity or its tombstone. Only an inverse: the session
    /// refuses it from [`crate::session::Session::apply`], and undo reaches it through the
    /// bytes. The inverse carries the texts displaced. In a scenario, each entity is a whole
    /// `system` statement, [`SavedTable::System`] by its id: what a scenario's
    /// [`Op::MoveMegastructure`], [`Op::RemoveMegastructure`], [`Op::MoveAmbientObject`],
    /// [`Op::RemoveAmbientObject`] and [`Op::RemoveSystemModifier`] invert to, so that a
    /// statement taken out comes back where it stood and every id read from its place with it.
    #[ts(skip)]
    RestoreEntities {
        description: Message,
        entities: Vec<SavedEntity>,
    },
    /// A new planet, or a moon of the planet `spec.moon_of` names, in save system `system`,
    /// written as the game writes a body it spawns: its entry and its deposits' take the
    /// lowest dead slot of their tables one generation on, or the slot past the highest. It
    /// stands `at` its radius and angle about its parent's point, the system's centre for a
    /// planet, and the system lists it after its last `planet=` line. A moon gets `moon_of`
    /// and the moon bit, and its planet lists it in `moons`. The spec's moons follow it, each
    /// at its own placement about it, listed after it. Its model, its timed modifiers with
    /// their days and its planet features are written as the spec gives them, each modifier
    /// held to the rules of [`Op::AddBodyModifier`]. Without a name in the spec, a planet
    /// takes the numeral after the highest of the system's numbered planets and a moon the
    /// letter after its planet's highest; the spec's moons are lettered a, b, … after it, but
    /// for those with a name. An asteroid takes a name from the save's pool of asteroid
    /// names, as an added system's asteroids do, and a fixed name key is written with the
    /// layout's bit. When the body lies past the system's `inner_radius`, that radius grows
    /// to its reach plus its margin. The game builds its construction queue when it loads,
    /// and nobody has surveyed it. A moon of a star, a moon or an asteroid, a parent
    /// outside the system, a spec with both `moon_of` and moons, a moon with a ring and an
    /// asteroid with moons or a `moon_of` are refused. The inverse is [`Op::RemoveBody`] for each moon, last
    /// first, then for the body, batched with the old inner radius when it grew. Stellaris
    /// 4.x save documents only.
    AddBody {
        system: u32,
        spec: NewBody,
        at: OrbitPlacement,
    },
    /// A save planet or moon [`Op::AddBody`] added since the file was opened, taken out
    /// again: its entry and its deposits' give their slots back as a removed system's bodies
    /// do, its `planet=` line goes, and so does its id from its planet's `moons` and from the
    /// surveys of every country, which the inverse doesn't put back. An
    /// asteroid's name goes back to the pool it came from. A body the file held, and one
    /// with moons, are refused. The inverse adds it back, read as a spec,
    /// at the radius and angle it stood at. An added habitat goes with its host's `habitat<id>`
    /// flag, and with its system's `has_habitat` flag once no habitat is left in it. The
    /// orbital added with the host's habitats goes with the last of them added since the file
    /// was opened: the row the host names, added since then, when the host has
    /// `has_orbital`, with that flag. An orbital [`Op::AddMegastructure`] added stays.
    /// Its inverse is the [`Op::AddHabitat`] that adds it back
    /// at the angle it stood at, [`HabitatPlacement::AtAngle`], with the orbital's culture when
    /// that is not its owner's. Any other planet that orbits a
    /// body without the moon bit, as [`Op::AddMegastructure`] spawns one, inverts to the
    /// [`Op::AddSpawnedPlanet`] that writes it back round that body as it stood.
    /// Stellaris 4.x save documents only.
    RemoveBody {
        body: u32,
    },
    /// A finished habitat round save body `body`, a planet or a star, as the game's
    /// `spawn_habitat_effect` leaves one: a new planet entry, taking a slot as [`Op::AddBody`]
    /// does, with no owner and no colony. It orbits `body` at `habitat.at`; with
    /// [`HabitatPlacement::AwayFromHabitats`], when habitats orbit `body` already, at that
    /// radius and halfway across the widest gap between their angles instead. It names `body`
    /// in `moon_of` without the moon bit, and has the planet flags `habitat.flags`, each dated
    /// the save's date. `body` lists it in `moons` and gets the flag `habitat<id>`, the system
    /// lists it after its last `planet=` line and gets `has_habitat` when it has none, and the
    /// inner radius grows when the habitat lies past it. The game builds its construction queue
    /// when it loads. With `habitat.orbital`, as a restored Habitat Central Complex leaves
    /// one, a finished `megastructures` row of that type also stands at `body`'s coordinates,
    /// named with the system's name, with its owner and its own culture or else the owner's:
    /// the system and the owner list it, and `body` names it in `megastructure=<id>`, or from
    /// 4.6 its `megastructures` list, and gets the flag `has_orbital`. A body that has
    /// `has_orbital` already gets the habitat without the orbital. A body that orbits a planet,
    /// as a moon or a habitat does, a placement that is not finite or not past 0, a size of 0,
    /// and a class, name, variable, model, type, culture or flag that cannot be written are
    /// refused. The inverse is [`Op::RemoveBody`], batched with the old inner radius when it
    /// grew. Stellaris 4.x save documents only.
    AddHabitat {
        body: u32,
        habitat: NewHabitat,
    },
    /// A planet a build effect spawned round save body `body`, written back as
    /// [`Op::AddMegastructure`] writes its `spec.planet`: a new planet entry, taking a slot as
    /// [`Op::AddBody`] does, with no owner and no colony, at `planet.at` about `body`. It
    /// names `body` in `moon_of` without the moon bit, has its model, its timed modifiers and
    /// its planet flags, each dated the save's date, and is named with its key. `body` lists
    /// it in `moons`, the system lists it after its last `planet=` line, and the inner radius
    /// grows when it lies past it. A body that orbits a planet, a placement that is not finite
    /// or not past 0, a size of 0, a modifier of 0 days, of more than a save holds or listed
    /// twice, and a class, name, model, flag or modifier that cannot be written are refused.
    /// Only an inverse, of [`Op::RemoveBody`] on such a planet: the session refuses it from
    /// [`crate::session::Session::apply`]. The inverse is [`Op::RemoveBody`], batched with the
    /// old inner radius when it grew. Stellaris 4.x save documents only.
    #[ts(skip)]
    AddSpawnedPlanet {
        body: u32,
        planet: NewPlanet,
    },
    /// A ring world round the single star of save system `system`, as the game's build
    /// chain leaves one with each section at its own stage: each finished, restored or
    /// damaged section's planets written as [`Op::AddHabitat`] writes a planet, round the
    /// system's centre with no `moon_of`, no owner and no colony, its flags dated the save's
    /// date and the habitable section's megastructure icon bit set; each frame or ruined
    /// section a `megastructures` row as [`Op::AddMegastructure`] writes one, at its point and
    /// on no body, with its name, owned by `owner` when the row takes the owner and in its
    /// `graphical_culture` when it has one. The system lists the planets
    /// after its last `planet=` line and the rows in `megastructures`, the owner lists its rows
    /// in `owned_megastructures`, and the system gets each of `ring.system_flags` it lacks,
    /// each of `ring.system_variables` at its value, and the star each of `ring.star_flags`
    /// it lacks. Rows and segments on the base game's angles stand
    /// where the game's spawn lands, which overshoots the radius a little. Every other body and
    /// belt stays, and so does every other megastructure, a Dyson Sphere round the star included:
    /// [`Op::DeleteBody`] and [`Op::RemoveBelt`] in the same [`Op::Batch`] clear the system
    /// first, as the game's frame does, after [`Op::DeleteMegastructure`] for each row that names
    /// a body they delete; a ring world the system holds already stays. Each segment's timed
    /// modifiers are written with their days. The owner's country flags are not written.
    /// The inner radius grows when a segment lies past it. A system with no star or more than
    /// one, one with a ring world segment or row standing within 5 of a radius the new ring's
    /// sections stand at, an unknown owner, no sections, a section with no planets, a size
    /// of 0, a placement that is not finite or not past 0, a modifier of 0 days, of more than a save holds or
    /// listed twice, and a class, name, model, flag, modifier or type that cannot be written
    /// are refused. The inverse is [`Op::RemoveRingWorld`],
    /// batched with the old inner radius when it grew. Stellaris 4.x save documents only.
    AddRingWorld {
        system: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        owner: Option<u32>,
        ring: NewRingWorld,
    },
    /// The ring world [`Op::AddRingWorld`] wrote this session, taken out again: its planets and
    /// rows give their slots back as [`Op::RemoveBody`] and [`Op::RemoveMegastructure`] give
    /// them back, the system and the owner stop listing them, and the system and the star
    /// lose the flags the add gave them, and the system's variables go back to the values they
    /// held. A country that surveyed its planets no longer lists them, and the inverse doesn't
    /// put that back. A planet or row the file held is refused. Only an
    /// inverse: the session refuses it from [`crate::session::Session::apply`]. The inverse
    /// is the [`Op::AddRingWorld`] that wrote it. Save documents only.
    #[ts(skip)]
    RemoveRingWorld {
        system: u32,
        written: RingWorldWritten,
    },
    /// A new archaeological dig site of type `site_type` on a save planet, a moon or colony
    /// included: an entry last in `archaeological_sites.sites`, its id one past the highest
    /// the save has held since it was opened, written as the game writes a site nobody has
    /// dug, with `difficulty` its first stage's. The game fills in which countries see it. The
    /// type is written as given: only an empty one, or one that is not an identifier, is
    /// refused, and so are a star, a planet that has a site and a save before Stellaris 4.0. The inverse is [`Op::RemoveDigSite`]. Save documents only.
    AddDigSite {
        body: u32,
        site_type: String,
        difficulty: i32,
    },
    /// A dig site's entry, dug or not, taken out whole. Nothing else is written: the order of
    /// a fleet excavating the site, which names its id, is left for the game to drop on its
    /// first day. A site that is
    /// not on a planet is refused, and so is a save before Stellaris 4.0. The inverse adds a
    /// site of the same type and current difficulty to the same planet; undo puts the entry
    /// back as it stood. Save documents only.
    RemoveDigSite {
        site: u32,
    },
    /// A global event target named `name`, by which the game's events find what `target`
    /// names: a top-level `saved_event_target` block naming its type and id, with the null
    /// `opener_id`, written after the last such block the save holds, or after its global
    /// `flags` when it holds none. A name the save already holds, one that is empty or not an
    /// identifier, and a body, system or country the save does not hold are refused, and so
    /// is a save before Stellaris 4.0. The inverse is [`Op::RemoveEventTarget`]. Save
    /// documents only.
    AddEventTarget {
        name: String,
        target: EventTargetOf,
    },
    /// The global event target named `name`, its block taken out whole. A name the save does
    /// not hold is refused, and so are a target the file held when it was opened and one of
    /// a type [`Op::AddEventTarget`] does not write. Only an inverse: the session refuses it from
    /// [`crate::session::Session::apply`]. The inverse is the [`Op::AddEventTarget`] that
    /// writes it again. Save documents only.
    #[ts(skip)]
    RemoveEventTarget {
        name: String,
    },
    /// A flag on the galaxy, a save system, body or country: `<name>=<date>` dated the save's
    /// date, last in the holder's `flags` block. A system, body or country without the block
    /// gets it where the game writes it, indented as the entity is. A name the holder has
    /// already, and one that is empty or would not read as one key, are refused; any other
    /// name is written as given. The inverse is [`Op::RemoveFlag`]. Save documents only.
    AddFlag {
        holder: FlagHolder,
        name: String,
        /// The value written in place of a plain flag dated today; filled only by the inverse
        /// of [`Op::RemoveFlag`], so that undoing it writes back a timed flag, or a value of
        /// another shape, as it stood. An other value that does not read as one value is
        /// refused.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        value: Option<FlagValue>,
    },
    /// Every line of the flag `name` in the holder's `flags` block, plain, timed, a timer past
    /// its days or a value of any other shape, so a name listed twice loses both lines; a
    /// system's, body's or country's block goes with its last flag, and the galaxy's stays. A
    /// flag the holder does not have is refused, and so is a name that is empty or would not
    /// read as one key. The inverse is the [`Op::AddFlag`] that writes back the value of the
    /// first line only. Save documents only.
    RemoveFlag {
        holder: FlagHolder,
        name: String,
    },
    /// The start of precursor `precursor`'s chain for save country `country`, as the
    /// precursor's intro leaves it when a survey fires it: each of `start.country_flags` on
    /// the country, dated the save's date, each of `start.global_flags` in the global flags,
    /// and for each of `start.event_chains` an `event_chain` record in the country's `events`,
    /// its scope the country alone. What `start.planet` places goes on planet `body`: the dig
    /// site as [`Op::AddDigSite`] writes one, the deposit as [`Op::AddDeposit`] does, the
    /// anomaly as [`Op::AddAnomaly`] does, found by the country, `surveyed_by` naming the
    /// country with a site or an anomaly when the planet names nobody, so the game shows the
    /// site, the `prevent_anomaly` bit of `binary_flags`, and
    /// the flags on the planet, its system and the country, a flag named by a scope ending in
    /// that one's id, all dated the save's date. `precursor` is the key
    /// `common/precursor_civilizations` gives it, the star flag of its region. A country that
    /// holds other precursors keeps them, and is given this one beside them. Refused with
    /// [`OpError::Unchanged`] when the country holds one of the start's flags or chains, begun
    /// or completed, or a holder already has one of the planet's flags; when the galaxy holds
    /// one of the start's global flags, which keep the precursor to one empire
    /// ([`OpError::PrecursorTaken`]); when no system carries the region's flag; without a
    /// `body` when the start places something ([`OpError::PrecursorNeedsPlanet`]) and with one
    /// when it places nothing; and as [`Op::AddDigSite`] and [`Op::AddAnomaly`] refuse their
    /// planet. One of `start.chosen_flags` on the country, a Lost Makers origin's choice of
    /// this precursor, lets it past the global flags, as the intro's trigger does; while any
    /// empire holds one, the global flags are the origin's and are not written. The inverse is
    /// [`Op::RemovePrecursor`]. Save documents only.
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
        /// What is written in place of the start, each flag with its value and each record
        /// as its text, in the places they stood; filled only by the inverse of
        /// [`Op::RemovePrecursor`], so that undoing it writes back what it took. A record
        /// that is not one `event_chain` block of one of the start's chains is refused.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        restore: Option<PrecursorRemoved>,
    },
    /// What [`Op::AddPrecursor`] writes, taken out: the start's country flags and global
    /// flags, the country's `event_chain` records of its chains, and what `start.planet`
    /// placed on planet `body`, or on the planet holding the start's dig site or anomaly when
    /// `body` is omitted: the site, a deposit of the type, the anomaly, and the flags. Refused
    /// once the chain has gone on ([`OpError::PrecursorProgressed`]): a counter of one of
    /// those records above 0, one of the chains or `start.progress_chains` begun or
    /// completed, one of `start.progress_flags` on the country, the dig site gone, dug, or past
    /// its first stage or clue, or the anomaly gone. Refused with [`OpError::Unchanged`] when
    /// the country holds none of the start's flags and chains; with a `body` when the start
    /// places nothing, as the add refuses it; and without one when the start places only
    /// flags. The start's global flags stay while an empire holds one of
    /// `start.chosen_flags`. The inverse is the [`Op::AddPrecursor`] that writes back what it
    /// took, the country's flags and records as they stood. Save documents only.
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
        /// What the add set that the planet and the country lacked, which this puts back as
        /// it was; filled only by the inverse of [`Op::AddPrecursor`]. Without it,
        /// `surveyed_by` and `binary_flags` stay and the planet leaves every empire's
        /// `events.anomalies`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        marked: Option<PrecursorMarked>,
    },
    /// A new `megastructures` row of type `spec.kind` in save system `system`, written finished:
    /// at the slot past the highest the table has used, at generation 0, with no
    /// `save_on_death`. With an `owner`, the row names it and its `graphical_culture`, and the
    /// owner lists it in `owned_megastructures`; on load the game gives every row to the
    /// owner of its system, whatever the row names. With a `culture`, the row names that
    /// `graphical_culture` in place of the owner's, owned or not. A row on a
    /// [`NewMegastructurePlace::Body`] stands at the body's point and names it, one
    /// [`NewMegastructurePlace::Beside`] a body at its own point, and the body names it in
    /// `megastructure=<id>`, in place of another row it named, or from 4.6 last in its
    /// `megastructures` list, and gets the place's `body_flags`. The body may hold other rows. The system lists the row in `megastructures`. With `bypass`, a `bypasses` row owned by the
    /// new row is written past the highest, connected both ways to the relays of the systems
    /// a lane joins to `system` or to every other gateway, and to nothing for an L-Gate, which
    /// the game links when it opens. The system lists it in `bypasses`, and for an L-Gate gets
    /// the flag `lgate`, dated the save's day one, when it has none; the game fills in the
    /// bypass's lock fields on load. With `construction`, what the
    /// type's construction adds is written as the game leaves it: each modifier as an item
    /// of its body's or the system's `timed_modifier`, which the entity gains when it has
    /// none, each deposit as [`Op::AddDeposit`] writes one, and each owner variable raised,
    /// written in its place among the owner's `variables` when the owner has none of it. A
    /// deposit on a body the file held and a deletion has left as `<id>=none` is written
    /// naming it, with no planet to list it, as the deletion left it. With `spec.planet`, the
    /// planet its completion spawns is written round the body as [`Op::AddHabitat`] writes a
    /// habitat, with no owner and no colony: `moon_of` the body without the moon bit, its
    /// flags dated the save's date and each of its timed modifiers with its days, listed by
    /// the system after its last `planet=` line and by the body in `moons`, and the inner
    /// radius grows when it lies past it.
    /// The game's other build effects do not run. An unknown country, a body outside the
    /// system, a row whose `body_flags` hold `has_orbital` on a body that has that flag, as the
    /// game keeps one orbital to a body, a body that is not a star for a `star_only` type, a body flag that is not one a megastructure
    /// leaves or that is listed twice, a bypass other than a gateway, a relay or an L-Gate, a
    /// second bypass of that kind in the system, a type or culture that is not an identifier, a
    /// point that is not finite and a save before Stellaris 4.0 are refused, and so are a
    /// construction modifier the entity has already or that is listed twice, one that lasts no days, a construction body outside the system, a
    /// variable with no owner or raised by 0, and a modifier, deposit type or variable that
    /// is not an identifier. With a planet, a point of its own with no body, a body that
    /// orbits a planet, a size of 0, a placement that is not finite or not past 0, a modifier
    /// of 0 days, of more than a save holds or listed twice, and a class, name, model, flag or
    /// modifier that cannot be written are refused too. The inverse is
    /// [`Op::RemoveMegastructure`] with the construction and `left_out`, after
    /// [`Op::RemoveBody`] for the planet in a batch with the old inner radius when it grew.
    ///
    /// A scenario writes a ruin as a `spawn_megastructure` at the end of the system's last
    /// `effect` block, which the system gains when it has none: on the main star,
    /// [`MegastructurePlace::Body`] naming [`STAR_BODY`](crate::format::scenario::placed::STAR_BODY),
    /// as `planet = star`, or at a free point about the centre as its distance and the game's
    /// angle with `random_pos = no`. Its id is read from where it stands, as
    /// [`crate::format::scenario::placed`] says. An owner, a culture, a bypass, a construction,
    /// a planet, a name, body flags, any other body, a place beside a body, a second ruin on
    /// the star and a system holding as many ruins as take an id are refused.
    AddMegastructure {
        system: u32,
        spec: NewMegastructure,
    },
    /// A `megastructures` row [`Op::AddMegastructure`] or [`Op::AddHabitat`] added since the
    /// file was opened, taken out again: it gives its slot back as an added body does, and it
    /// is unlinked as
    /// [`Op::DeleteMegastructure`] unlinks a row: its id leaves the system's
    /// `megastructures`, the owner's `owned_megastructures` and the body's `megastructure` or
    /// `megastructures`, and the body loses the planet flags its add wrote, `body_flags` or the
    /// add's record of them, or without either, those [`Op::DeleteMegastructure`] takes without
    /// marks.
    /// The row's bypass is erased, and its id leaves the system's `bypasses` and every other
    /// bypass's lists; an L-Gate's system loses the flag `lgate` unless it had the flag when the
    /// file was opened. What the add's construction wrote goes too, as much of it as is still
    /// there: each modifier item, each deposit, a body's deleted since included, which gives
    /// its slot back as [`Op::RemoveDeposit`] gives back an added one, and each variable
    /// lowered, its line going at 0 and the owner's `variables` with its last line when the
    /// file held neither.
    /// A row the file held is refused. The inverse is the [`Op::AddMegastructure`] that adds
    /// it back as it stood: its type, name, place, owner, its culture when that is not the
    /// owner's, and bypass, the body flags the removal took,
    /// what was taken back as its construction, and `left_out`. Stellaris 4.x save documents.
    ///
    /// A scenario's ruin the editor writes is taken out of its `effect` block, with the block
    /// when nothing else stands in it and the system has no other, whether the file held it
    /// or an add wrote it: a scenario keeps no record of which, as
    /// [`Op::RemoveBodyModifier`] takes a planet's modifier. A ruin in another shape, such as
    /// one with an owner, and a construction or `left_out` are refused. The inverse is the
    /// [`Op::RestoreEntities`] that writes the system's statement back as it stood.
    RemoveMegastructure {
        megastructure: u32,
        /// What the add's construction wrote; filled only by the inverse of
        /// [`Op::AddMegastructure`]. Without it, the construction of the add that wrote the
        /// row this session, earlier in the same batch included, is taken back.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        construction: Option<MegastructureConstruction>,
        /// How many effects of the add's construction it left out; filled only by the
        /// inverse of [`Op::AddMegastructure`], whose description the re-add repeats.
        #[serde(default, skip_serializing_if = "is_zero")]
        #[ts(optional, as = "Option<u32>")]
        left_out: u32,
        /// The planet flags the add wrote on the row's body, which the body did not have; filled
        /// only by the inverse of [`Op::AddMegastructure`]. Without it, those the add that wrote
        /// the row this session wrote.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        body_flags: Option<Vec<String>>,
    },
    /// A save `megastructures` row moved within its system, the file's own or one
    /// [`Op::AddMegastructure`] added. A row standing at a point of its own, such as a gateway,
    /// a Hyper Relay, an L-Gate or the Shroud Seal, goes to [`MegastructurePlace::Free`]: only its
    /// `coordinate.x` and `.y` are written, and its bypass and every link stay. A row tied to a
    /// body goes to [`MegastructurePlace::Body`], at the body's point, or to
    /// [`MegastructurePlace::Beside`], at a point of its own; the game keeps either point.
    /// Its own body again only changes its coordinate. Another body of the system becomes the
    /// row's `planet`, whatever other rows it holds: the old body loses the row's place in its
    /// `megastructures` list, or its `megastructure` key, which names the newest row left, and
    /// the flags and the model [`Op::DeleteMegastructure`] takes with the same `marks`. The new
    /// body gets the key, in place of one naming another row, or a place last in the list, each
    /// of those flags on the old body that `marks` don't rule out for the row's type, with its
    /// date, unless the new body has it already, and an Arc Furnace's model in place of any of
    /// its own when the row hid its old body, unless the new body is a star, which keeps its
    /// model. An Arc Furnace is a row whose planet has that
    /// model and the flag `has_arc_furnace`, or on a star the flag alone. Which types the game
    /// draws on their body whatever their point is, and which stage of a furnace may stand on
    /// a star, are the caller's to know. A row with no system, a ring world's row, a bypass
    /// other than a gateway, a relay or an L-Gate, a row at a point sent to a body or a row on a
    /// body sent to a free point, a row on the body it made, which has the planet flag
    /// `megastructure` without `has_galactic_hall_megastructure`, a row whose planet has the
    /// furnace's model without its flag sent to a star, a body outside the system, a row that
    /// leaves `has_orbital` sent to a body that has it, a move onto or off a body another row
    /// holds unless `marks` hold the type of every row on both bodies, a point that is not
    /// finite and the place it stands at already are refused. The inverse is the
    /// [`Op::RestoreEntities`] that writes back every entity it rewrote. Stellaris 4.x save
    /// documents.
    ///
    /// A scenario's ruin the editor writes at a free point goes to another free point: only
    /// its distance and angle are rewritten. One on the star stays there. A ruin in another
    /// shape, a body or a place beside one, and the point it stands at already are refused.
    /// The inverse is the [`Op::RestoreEntities`] that writes the system's statement back.
    MoveMegastructure {
        megastructure: u32,
        at: MegastructurePlace,
        /// What the types of the rows on its old and new body leave there; filled from the
        /// install.
        #[serde(default, skip_serializing_if = "BodyMarks::is_empty")]
        #[ts(optional, as = "Option<BodyMarks>")]
        marks: BodyMarks,
    },
    /// A save `megastructures` row given type `kind` in place, as the game upgrades one: its
    /// `type` is rewritten and its id, owner, point, body and `save_on_death` stay. Its `upgrade`
    /// block goes, so an upgrade under way stops. What `from` says the old type's build left
    /// goes, but for what `to` holds or another row leaves, as `marks` say, a type they hold
    /// nothing of keeping every mark: each of its body flags, unless another row on the body
    /// leaves it; each of its star flags, unless another row in the system does; each of its
    /// owner's flags, unless another row of the owner does; each `timed_modifier` item of the
    /// system and its bodies naming one of its modifiers, unless another row on that body, or
    /// in the system for the system's, leaves it; each deposit of a type it gives a body, the
    /// save's own too; and each owner variable it raises, lowered as far as it stays at 0 or
    /// above. What `to` says the new type's build leaves is then written: each flag the body,
    /// the system or the owner lacks, dated the save's date, each modifier its entity lacks and
    /// each deposit, as [`Op::AddMegastructure`] writes its construction, and each owner
    /// variable raised. The body's class and model stay as they are, and so does a deposit the new
    /// type's build removes that the old type's didn't give. A row with no system, a ring world's
    /// row, the type it has already, no `kinds`, `kinds` without the row's own type, a type
    /// `kinds` does not hold, a type, flag, modifier or variable that is not an identifier and a
    /// modifier on a body outside the system are refused. The inverse is the same op with the old
    /// type, `from` holding what this one wrote and `to` what it took off. Stellaris 4.x save
    /// documents only.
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
        /// What the row's type leaves; filled from the install, and by the inverse with what the
        /// change wrote.
        #[serde(default, skip_serializing_if = "MegastructureLeaves::is_empty")]
        #[ts(optional, as = "Option<MegastructureLeaves>")]
        from: MegastructureLeaves,
        /// What `kind` leaves; filled from the install, and by the inverse with what the change
        /// took off.
        #[serde(default, skip_serializing_if = "MegastructureLeaves::is_empty")]
        #[ts(optional, as = "Option<MegastructureLeaves>")]
        to: MegastructureLeaves,
    },
    /// Each save system's `coordinate.visual_height`, how far above or below the galactic
    /// plane the map draws its star; `None` takes the key out. A system without one, as
    /// 3.x saves write them, gets it last in its `coordinate` block. A height that would be
    /// written as 0 is written as 0.00001, because the game reads 0 as unset and puts a
    /// height of its own in its place. An empty list, an id listed twice and a height that
    /// is not a finite number are refused. There is no op for one system's height: it is a
    /// list of one. The inverse carries the heights displaced, `None` where there was none.
    /// Save documents only.
    SetSystemHeights {
        heights: Vec<SystemHeight>,
    },
    /// An ambient object of type `kind` in a scenario system, at `x`, `y` about the system's
    /// main star in the save frame. The game measures the point from that star, which stands
    /// off the centre in a binary, and the core does not read the initializer that places it,
    /// so the caller gives the point about it. Written at the end of the system's last
    /// `effect` block, which the system gains when it has none, as
    /// `create_ambient_object = { type = "<kind>" location = this }` and the
    /// `last_created_ambient_object` that sets its distance and the game's angle. A type that
    /// is not an identifier, a point that is not finite and a system holding as many ambient
    /// objects as take an id are refused. The inverse is [`Op::RemoveAmbientObject`].
    /// Scenario documents only.
    AddAmbientObject {
        system: u32,
        kind: String,
        x: f64,
        y: f64,
    },
    /// An ambient object the editor writes, moved to `x`, `y` about its system's main star:
    /// only its distance and angle are rewritten. An unknown one, one in a shape the editor
    /// does not write and the point it stands at already are refused. The inverse is the
    /// [`Op::RestoreEntities`] that writes the system's statement back.
    /// Scenario documents only.
    MoveAmbientObject {
        ambient_object: u32,
        x: f64,
        y: f64,
    },
    /// An ambient object the editor writes taken out, both its statements, with its `effect`
    /// block when nothing else stands in it and the system has no other. A scenario keeps no
    /// record of whether the file held it or an add wrote it, so either goes, as
    /// [`Op::RemoveBodyModifier`] takes a planet's modifier. An unknown one and one in a shape
    /// the editor does not write are refused. The inverse is the [`Op::RestoreEntities`]
    /// that writes the system's statement back as it stood. Scenario documents only.
    RemoveAmbientObject {
        ambient_object: u32,
    },
    /// A scenario system's modifier, `add_modifier = { modifier = "<modifier>" days = -1 }`
    /// at the end of its last `effect` block, which the system gains when it has none. A
    /// modifier that is not an identifier and one the block adds already are refused. The
    /// inverse is [`Op::RemoveSystemModifier`]. Scenario documents only.
    AddSystemModifier {
        system: u32,
        modifier: String,
    },
    /// A scenario system's modifier as [`Op::AddSystemModifier`] writes it, taken out of its
    /// last `effect` block, with the block as [`Op::RemoveAmbientObject`] takes it, whether
    /// the file held it or an add wrote it. A modifier the block does not add and one written
    /// in another shape, such as one lasting some days, are refused. The inverse is the
    /// [`Op::RestoreEntities`] that writes the system's statement back. Scenario documents
    /// only.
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
        use DetailsReach::{Bodies, InPlace, Owners, Placements, Rebuild, SaveBodies};
        match self {
            Self::MoveSystem { .. }
            | Self::AddLane { .. }
            | Self::AddLanes { .. }
            | Self::RemoveLane { .. }
            | Self::RemoveLanes { .. }
            | Self::IsolateSystem { .. }
            | Self::MoveSystems { .. }
            | Self::SwapSystems { .. }
            | Self::AddLanePairs { .. }
            | Self::RemoveLanePairs { .. }
            | Self::IsolateSystems { .. }
            | Self::MoveNebula { .. }
            | Self::AddNebula { .. }
            | Self::RemoveNebula { .. }
            | Self::SetNebulaRadius { .. }
            | Self::RenameNebula { .. }
            | Self::RotateSystems { .. } => OpReach::of(BOTH),
            Self::RenameSystem { .. } => OpReach::of(BOTH).details(SaveBodies).reclassifies(),
            Self::RemoveSystem { .. } | Self::RemoveSystems { .. } => {
                OpReach::of(BOTH).details(Bodies).reclassifies()
            }
            Self::SetDate { .. } => OpReach::of(SAVE).details(Bodies),
            Self::SetSurveyed { .. }
            | Self::SetSurveyedBodies { .. }
            | Self::AddVisitedSystem { .. }
            | Self::AddVisitedSystems { .. } => OpReach::of(SAVE),
            Self::RemoveVisitedSystem { .. } => OpReach::of(SAVE).inverse_only(),
            // It writes tombstones, not entries, and names the version it needs itself.
            Self::DeleteSystem { .. } => OpReach::of(SAVE).details(Bodies).reclassifies(),
            // A scenario's lanes carry no length: the game measures them from the two ends.
            // It holds no global flags, countries or planets either: the game rolls the
            // outcome and creates the empires when it starts, and its stars and bodies come
            // from the initializers. The game ignores the `z` of a scenario position.
            Self::SetLaneLength { .. }
            | Self::SetLaneLengths { .. }
            | Self::NormaliseLaneLength { .. }
            | Self::NormaliseLaneLengths { .. }
            | Self::SetLGateOutcome { .. }
            | Self::SetGalaxySetting { .. }
            | Self::SetEmpireMapColors { .. }
            | Self::SetEmpireFlag { .. }
            | Self::RenameEmpire { .. }
            | Self::SetStoredResource { .. }
            | Self::SetLeaderLevel { .. }
            | Self::SetLeaderAge { .. }
            | Self::RenameLeader { .. }
            | Self::SetEmpireEthics { .. }
            | Self::AddCivic { .. }
            | Self::RemoveCivic { .. }
            | Self::SetSystemHeights { .. }
            | Self::AddPrecursor { .. }
            | Self::RemovePrecursor { .. }
            | Self::SetPreFtlAge { .. } => self.placing_reach(),
            // A body's flags stand on its page, which the details hold.
            Self::AddFlag { holder, .. } | Self::RemoveFlag { holder, .. } => match holder {
                FlagHolder::Body { .. } => OpReach::of(SAVE).details(InPlace),
                FlagHolder::Galaxy | FlagHolder::System { .. } | FlagHolder::Country { .. } => {
                    OpReach::of(SAVE)
                }
            },
            Self::RestoreGalaxySetting { .. } => OpReach::of(SAVE).inverse_only(),
            Self::SetBodyLandscape { .. }
            | Self::AddSpeciesTrait { .. }
            | Self::RemoveSpeciesTrait { .. } => OpReach::of(SAVE),
            Self::AddEventTarget { .. }
            | Self::AddLeaderTrait { .. }
            | Self::RemoveLeaderTrait { .. }
            | Self::RecruitLeader { .. }
            | Self::AddLeader { .. }
            | Self::AddParagon { .. }
            | Self::AddGray { .. }
            | Self::RemoveLeader { .. }
            | Self::SetLeaderEmpire { .. } => OpReach::of(SAVE).whole_entries(),
            Self::RemoveEventTarget { .. } => OpReach::of(SAVE).whole_entries().inverse_only(),
            Self::SetStarClass { .. } | Self::SetBodySize { .. } | Self::RenameBody { .. } => {
                OpReach::of(SAVE).details(InPlace)
            }
            Self::AddSystemFromSpec { .. } => OpReach::of(SAVE)
                .details(Bodies)
                .reclassifies()
                .whole_entries()
                .follow_up(),
            Self::ReplaceSystemFromSpec { .. } => {
                OpReach::of(SAVE).details(Bodies).reclassifies().follow_up()
            }
            // The game dresses a scenario's nebula members itself when it starts.
            Self::SetNebulaTurbulent { .. } | Self::SetNebulaFootprints { .. } => {
                OpReach::of(SAVE).whole_entries()
            }
            Self::AddBodyModifier { .. }
            | Self::RemoveBodyModifier { .. }
            | Self::AddAnomaly { .. }
            | Self::RemoveAnomaly { .. }
            | Self::MoveBody { .. }
            | Self::SetBodyParent { .. }
            | Self::MoveWormhole { .. }
            | Self::SetBodyRing { .. }
            | Self::SetBodyModel { .. }
            | Self::SetBodyClass { .. }
            | Self::AddBelt { .. }
            | Self::RemoveBelt { .. }
            | Self::SetBeltRadius { .. }
            | Self::SetBeltKind { .. }
            | Self::SetInnerRadius { .. } => OpReach::of(SAVE).details(InPlace).whole_entries(),
            // A 3.x save writes its lines as a 4.x save does.
            Self::AddOrbitalLine { .. } | Self::RemoveOrbitalLine { .. } => {
                OpReach::of(SAVE).details(InPlace)
            }
            Self::AddDeposit { .. }
            | Self::RemoveDeposit { .. }
            | Self::RemoveColony { .. }
            | Self::DeleteBody { .. }
            | Self::AddBody { .. }
            | Self::RemoveBody { .. }
            | Self::AddHabitat { .. }
            | Self::AddDigSite { .. }
            | Self::RemoveDigSite { .. } => OpReach::of(SAVE).details(Bodies).whole_entries(),
            Self::AddSpawnedPlanet { .. } => OpReach::of(SAVE)
                .details(Bodies)
                .whole_entries()
                .inverse_only(),
            // A megastructure written back stands in its system's details, though no body
            // of the system is rewritten, and so does what a scenario's effect block places.
            // It writes back text the save held, so a 3.x save takes it too.
            Self::RestoreEntities { .. } => OpReach::of(BOTH).details(Placements).inverse_only(),
            Self::AddWormholePair { .. }
            | Self::RemoveWormholePair { .. }
            | Self::MoveBodyToSystem { .. }
            | Self::MoveFleet { .. }
            | Self::DeleteFleet { .. }
            | Self::DeletePreFtl { .. }
            | Self::DeleteMegastructure { .. }
            | Self::SetMegastructureType { .. }
            | Self::DeleteRingWorld { .. }
            | Self::AddRingWorld { .. } => OpReach::of(SAVE).details(Rebuild).whole_entries(),
            Self::SetSystemOwner { .. } => OpReach::of(SAVE).details(Owners).whole_entries(),
            Self::RemoveRingWorld { .. } => OpReach::of(SAVE)
                .details(Rebuild)
                .whole_entries()
                .inverse_only(),
            // A save's initializers, spawns, fallen empire zones and wormholes are the game's
            // to set, and it has neither a scenario header nor a generator to prevent a lane
            // from. It adds and names a system through the save ops, which write the bodies a
            // scenario statement leaves out.
            Self::SetHeaderField { .. }
            | Self::SetHeaderKeys { .. }
            | Self::SetHeaderList { .. }
            | Self::SetSpawnWeight { .. }
            | Self::SetFeZone { .. }
            | Self::SetFeLinks { .. }
            | Self::SetFeLinkFlags { .. }
            | Self::SetHomeSystem { .. }
            | Self::PreventLane { .. }
            | Self::AllowLane { .. } => OpReach::of(SCENARIO),
            // A scenario's details list what its effect block places.
            Self::AddMegastructure { .. }
            | Self::RemoveMegastructure { .. }
            | Self::MoveMegastructure { .. } => {
                OpReach::of(BOTH).details(Placements).whole_entries()
            }
            Self::AddAmbientObject { .. }
            | Self::MoveAmbientObject { .. }
            | Self::RemoveAmbientObject { .. }
            | Self::AddSystemModifier { .. }
            | Self::RemoveSystemModifier { .. } => OpReach::of(SCENARIO).details(Placements),
            Self::SetWormholePair { .. } | Self::SetWormholeEnds { .. } => {
                OpReach::of(SCENARIO).reclassifies()
            }
            // A scripted seat may bring an initializer with it.
            Self::AddSystem { .. }
            | Self::AddSystems { .. }
            | Self::SetInitializer { .. }
            | Self::SetSpawnScript { .. } => OpReach::of(SCENARIO).details(Rebuild).reclassifies(),
            Self::Batch { ops, .. } => ops
                .iter()
                .map(Self::reach)
                .fold(OpReach::of(Kinds::ALL), OpReach::with),
        }
    }

    /// A precursor's start or a pre-FTL age that places something on a planet writes whole
    /// entries and stands on that planet's page; any other writes only the country and records.
    fn placing_reach(&self) -> OpReach {
        let places = match self {
            Self::AddPrecursor { start, .. } | Self::RemovePrecursor { start, .. } => {
                !start.planet.is_empty()
            }
            Self::SetPreFtlAge { start, .. } => !start.deposits.is_empty(),
            _ => false,
        };
        match places {
            true => OpReach::of(SAVE)
                .details(DetailsReach::Bodies)
                .whole_entries(),
            false => OpReach::of(SAVE),
        }
    }

    /// Refuse an op that is only an inverse, alone or in a batch, when it is sent from outside.
    pub fn check_sendable(&self) -> Result<(), OpError> {
        if self.reach().inverse_only {
            Err(OpError::InverseOnly(self.name()))
        } else {
            Ok(())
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

const SAVE: Kinds = Kinds::of(DocumentKind::Save);
const SCENARIO: Kinds = Kinds::of(DocumentKind::Scenario);
const BOTH: Kinds = SAVE.or(SCENARIO);

fn yes() -> bool {
    true
}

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

    /// The kinds that take the op named `name`, as [`Op::reach`] gives them for a whole op.
    pub fn of_op(name: &str) -> Self {
        match name {
            "Batch" => Self::ALL,
            "MoveSystem"
            | "MoveSystems"
            | "SwapSystems"
            | "RotateSystems"
            | "RenameSystem"
            | "RemoveSystem"
            | "RemoveSystems"
            | "AddLane"
            | "AddLanes"
            | "AddLanePairs"
            | "RemoveLane"
            | "RemoveLanes"
            | "RemoveLanePairs"
            | "IsolateSystem"
            | "IsolateSystems"
            | "AddNebula"
            | "MoveNebula"
            | "RemoveNebula"
            | "RenameNebula"
            | "SetNebulaRadius"
            | "AddMegastructure"
            | "MoveMegastructure"
            | "RemoveMegastructure"
            | "RestoreEntities" => BOTH,
            "SetHeaderField"
            | "SetHeaderKeys"
            | "SetHeaderList"
            | "SetSpawnWeight"
            | "SetSpawnScript"
            | "SetInitializer"
            | "SetHomeSystem"
            | "SetFeZone"
            | "SetFeLinks"
            | "SetFeLinkFlags"
            | "PreventLane"
            | "AllowLane"
            | "AddSystem"
            | "AddSystems"
            | "AddSystemModifier"
            | "RemoveSystemModifier"
            | "AddAmbientObject"
            | "MoveAmbientObject"
            | "RemoveAmbientObject"
            | "SetWormholePair"
            | "SetWormholeEnds" => SCENARIO,
            _ => SAVE,
        }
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
    /// Whether the op is only ever an inverse, which the session refuses from outside.
    pub inverse_only: bool,
}

impl OpReach {
    const fn of(kinds: Kinds) -> Self {
        Self {
            kinds,
            details: DetailsReach::Untouched,
            reclassifies: false,
            whole_entries: false,
            follow_up: false,
            inverse_only: false,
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

    const fn inverse_only(self) -> Self {
        Self {
            inverse_only: true,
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
            inverse_only: self.inverse_only || member.inverse_only,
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
