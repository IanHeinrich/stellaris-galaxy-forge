//! What a save's edits leave naming a planet or a system by its id once it is gone, in the
//! places the reference rules do not read: event targets, the survey and anomaly lists, dig
//! sites, deposits, orbit lines, fleets, and the flags whose names end in an id. It reads the
//! bytes for itself, so it holds the writers to what they wrote.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, OnceLock, PoisonError, RwLock};

use sgf_core::cst::{self, Node};
use sgf_core::scan::{self, Entity, Index, Value};

/// What a flag's name ends in the id of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Named {
    Planet,
    System,
}

/// The flags named for a planet or a system, by what stands before the id: a habitat's on its
/// host, a precursor's in the base game, and those of the start `common::examples` makes up.
const NAMED_FLAGS: [(&str, Named); 4] = [
    ("habitat", Named::Planet),
    ("zroni_arc_chain_", Named::Planet),
    ("sgf_start_planet_", Named::Planet),
    ("sgf_start_system_", Named::System),
];

/// The system flags a precursor's start names for its country, each with the intro flag of the
/// country and the global flag that stand with it.
const START_FLAGS: [(&str, &str, &str); 2] = [
    ("first_grunur_site", "baol_intro", "baol_started"),
    ("first_zroni_site", "zroni_intro", "zroni_started"),
];

const HABITAT_CLASS: &str = "\"pc_habitat\"";
const HABITAT_ORBITALS: [&str; 2] = ["habitat_major_orbital", "habitat_minor_orbital"];

/// What one statement says that this reads. Every place in it is worded with its own id, so the
/// same bytes always say the same.
#[derive(Default)]
struct Facts {
    /// Each id a place in it holds, with that place.
    names: Vec<(Named, u32, String)>,
    /// A country's or a system's flags, and those of a planet that ends one in an id.
    flags: Vec<String>,
    /// What is wrong with it whatever stands beside it.
    faults: Vec<String>,
    /// A planet's class is a habitat's.
    habitat: bool,
    /// A habitat orbital's type, and the planet it stands on.
    orbital: Option<(String, Option<u32>)>,
    /// The planet and the system a fleet is under order to build at.
    build: Option<(u32, u32)>,
}

/// A table this reads, or a section that stands for one entity.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Table {
    Planet,
    System,
    Country,
    Site,
    Deposit,
    Line,
    Megastructure,
    Fleet,
    Target,
    Global,
}

/// A save as its statements say it.
struct Save<'s> {
    src: &'s [u8],
    /// Each live planet's statement.
    planets: BTreeMap<u32, &'s [u8]>,
    systems: BTreeMap<u32, Arc<Facts>>,
    countries: BTreeMap<u32, Arc<Facts>>,
    global: Arc<Facts>,
    /// Each live entity that says anything, by its table.
    facts: Vec<(Table, u32, Arc<Facts>)>,
}

/// What `current` holds that `original` did not: a place naming a planet or a system that neither
/// holds, and a flag, a list or an order that agrees with nothing beside it. The rows of `placed`
/// were put where they stand by themselves, so an orbital among them needs no habitat.
pub fn introduced(
    (original, opened): (&[u8], &Index),
    (current, index): (&[u8], &Index),
    placed: &BTreeSet<u32>,
) -> Vec<String> {
    let after = Save::read(current, index);
    let gone: BTreeSet<_> = (after.names())
        .filter(|&(named, id, _)| !after.holds(*named, *id))
        .collect();
    let faults = after.faults();
    let bare = after.bare_flags();
    let mut lone = after.lone_orbitals();
    lone.retain(|id, _| !placed.contains(id));
    if gone.is_empty() && faults.is_empty() && bare.is_empty() && lone.is_empty() {
        return Vec::new();
    }
    let before = Save::read(original, opened);
    let held: BTreeSet<_> = before.names().collect();
    let left = (gone.into_iter())
        .filter(|name| !before.holds(name.0, name.1) && !held.contains(name))
        .map(|(named, id, place)| format!("{place} names {named:?} {id}, which is gone"));
    let faults = faults
        .difference(&before.faults())
        .cloned()
        .collect::<Vec<_>>();
    let flagged = before.bare_flags();
    let bare = (bare.into_iter())
        .filter(|system| !flagged.contains(system) && !after.flags_ahead(*system, &before))
        .map(|system| format!("system {system} holds has_habitat with no habitat left"));
    let stood = before.lone_orbitals();
    let lone = (lone.into_iter())
        .filter(|(id, _)| !stood.contains_key(id))
        .map(|(id, kind)| format!("megastructure {id}, a {kind}, stands with no habitat left"));
    left.chain(faults).chain(bare).chain(lone).collect()
}

impl<'s> Save<'s> {
    fn read(src: &'s [u8], index: &Index) -> Self {
        let planets = inner(src, index, "planets");
        let sites = inner(src, index, "archaeological_sites");
        let planets: Vec<_> = live(src, planets.as_ref(), "planet").collect();
        let mut statements: Vec<(Table, u32, &[u8])> = Vec::new();
        let mut add = |table, rows: &mut dyn Iterator<Item = (u32, &'s [u8])>| {
            statements.extend(rows.map(|(id, bytes)| (table, id, bytes)));
        };
        add(Table::Planet, &mut planets.iter().copied());
        add(Table::Site, &mut live(src, sites.as_ref(), "sites"));
        for (table, key) in [
            (Table::System, "galactic_object"),
            (Table::Country, "country"),
            (Table::Deposit, "deposit"),
            (Table::Line, "orbital_line"),
            (Table::Megastructure, "megastructures"),
            (Table::Fleet, "fleet"),
        ] {
            add(table, &mut live(src, Some(index), key));
        }
        let targets = index.sections_named("saved_event_target");
        add(
            Table::Target,
            &mut targets.map(|target| (0, target.stmt.slice(src))),
        );
        let mut facts = facts(&statements);
        let global = index.section("flags").map(|flags| flags.stmt.slice(src));
        let global = Facts::of(Table::Global, 0, global.unwrap_or_default());
        let take = |wanted: Table| -> BTreeMap<u32, Arc<Facts>> {
            let of = facts.iter().filter(|(table, ..)| *table == wanted);
            of.map(|(_, id, facts)| (*id, facts.clone())).collect()
        };
        let (systems, countries) = (take(Table::System), take(Table::Country));
        facts.retain(|(.., facts)| !facts.is_empty());
        Self {
            src,
            planets: planets.into_iter().collect(),
            systems,
            countries,
            global: Arc::new(global),
            facts,
        }
    }

    fn holds(&self, named: Named, id: u32) -> bool {
        match named {
            Named::Planet => self.planets.contains_key(&id),
            Named::System => self.systems.contains_key(&id),
        }
    }

    fn names(&self) -> impl Iterator<Item = &(Named, u32, String)> {
        self.facts.iter().flat_map(|(.., facts)| &facts.names)
    }

    fn of(&self, wanted: Table) -> impl Iterator<Item = (u32, &Facts)> {
        let of = self
            .facts
            .iter()
            .filter(move |(table, ..)| *table == wanted);
        of.map(|(_, id, facts)| (*id, &**facts))
    }

    /// The system planet `id` stands in.
    fn stands(&self, id: u32) -> Option<u32> {
        Block::of(self.planets.get(&id)?).id(&["coordinate", "origin"])
    }

    fn habitats(&self) -> BTreeSet<u32> {
        let habitats = self.of(Table::Planet).filter(|(_, facts)| facts.habitat);
        habitats.map(|(id, _)| id).collect()
    }

    /// Each habitat a planet's flag names, with that planet.
    fn hosts(&self) -> Vec<(u32, u32)> {
        let named = |(host, facts): (u32, &Facts)| {
            let ids: Vec<u32> = (facts.flags.iter())
                .filter_map(|flag| ending(flag, "habitat"))
                .collect();
            ids.into_iter().map(move |id| (id, host))
        };
        self.of(Table::Planet).flat_map(named).collect()
    }

    /// The systems that hold `has_habitat` and no habitat.
    fn bare_flags(&self) -> BTreeSet<u32> {
        let flagged = |facts: &Facts| facts.flags.iter().any(|flag| flag == "has_habitat");
        let mut bare: BTreeSet<u32> = (self.systems.iter())
            .filter(|(_, facts)| flagged(facts))
            .map(|(&id, _)| id)
            .collect();
        if !bare.is_empty() {
            for system in self.habitats().into_iter().filter_map(|id| self.stands(id)) {
                bare.remove(&system);
            }
        }
        bare
    }

    /// Whether `system` can hold the `has_habitat` of a habitat that has moved away since the save
    /// was `before`: the flag stays where the habitat was added, or stood, until the habitat goes.
    /// An added habitat was added where the planet it is round stands, unless that has moved too.
    fn flags_ahead(&self, system: u32, before: &Save) -> bool {
        let hosts: BTreeMap<u32, u32> = self.hosts().into_iter().collect();
        self.habitats().into_iter().any(|habitat| {
            let still = match hosts.get(&habitat) {
                _ if before.planets.contains_key(&habitat) => habitat,
                Some(&host) => host,
                None => return true,
            };
            let (stood, stands) = (before.stands(still), self.stands(still));
            stood == Some(system) || stands == Some(system) || (still != habitat && stood != stands)
        })
    }

    /// The habitat orbitals on a body no habitat is round, each with its type.
    fn lone_orbitals(&self) -> BTreeMap<u32, &str> {
        let habitats = self.habitats();
        let hosts = self.hosts().into_iter();
        let with: BTreeSet<u32> = hosts
            .filter(|(id, _)| habitats.contains(id))
            .map(|(_, host)| host)
            .collect();
        (self.of(Table::Megastructure))
            .filter_map(|(id, facts)| Some((id, facts.orbital.as_ref()?)))
            .filter(|(_, (_, planet))| !planet.is_some_and(|planet| with.contains(&planet)))
            .map(|(id, (kind, _))| (id, kind.as_str()))
            .collect()
    }

    /// What is wrong whatever stood there when the save was opened.
    fn faults(&self) -> BTreeSet<String> {
        let mut faults: BTreeSet<String> = (self.facts.iter())
            .flat_map(|(.., facts)| facts.faults.iter().cloned())
            .collect();
        let habitats = self.habitats();
        let hosts = self.hosts();
        for &(id, host) in &hosts {
            if self.planets.contains_key(&id) && !habitats.contains(&id) {
                faults.insert(format!("planet {host}'s flag habitat{id} names no habitat"));
            }
        }
        for (&id, facts) in &self.systems {
            self.check_start(id, &facts.flags, &mut faults);
        }
        for (id, facts) in self.of(Table::Fleet) {
            if let Some((planet, system)) = facts.build
                && let Some(stands) = self.stands(planet).filter(|&stands| stands != system)
            {
                faults.insert(format!(
                    "fleet {id}'s build order is at {system}, and its planet {planet} in {stands}"
                ));
            }
        }
        faults
    }

    fn check_start(&self, id: u32, flags: &[String], faults: &mut BTreeSet<String>) {
        for flag in flags {
            for (prefix, intro, started) in START_FLAGS {
                let holds = |facts: &Facts, flag: &str| facts.flags.iter().any(|f| f == flag);
                // A sequence can take the intro alone off by hand, which the global outlives.
                let ended = ending(flag, prefix)
                    .and_then(|country| self.countries.get(&country))
                    .is_some_and(|country| !holds(country, intro) && !holds(&self.global, started));
                if ended {
                    faults.insert(format!("system {id}'s flag {flag} outlives its precursor"));
                }
            }
        }
    }
}

/// What each of `statements` says. A statement is parsed the first time its bytes are met, and
/// the samples' thousands stand unchanged in nearly every document.
fn facts(statements: &[(Table, u32, &[u8])]) -> Vec<(Table, u32, Arc<Facts>)> {
    type Met = RwLock<HashMap<(Table, u64), Arc<Facts>>>;
    static MET: OnceLock<Met> = OnceLock::new();
    let met = MET.get_or_init(RwLock::default);
    let key = |table: Table, bytes: &[u8]| {
        let mut hasher = DefaultHasher::new();
        bytes.hash(&mut hasher);
        (table, hasher.finish())
    };
    let keys: Vec<_> = (statements.iter())
        .map(|&(table, _, bytes)| key(table, bytes))
        .collect();
    let mut found: Vec<Option<Arc<Facts>>> = {
        let met = met.read().unwrap_or_else(PoisonError::into_inner);
        keys.iter().map(|key| met.get(key).cloned()).collect()
    };
    let mut new = Vec::new();
    for ((found, &key), &(table, id, bytes)) in found.iter_mut().zip(&keys).zip(statements) {
        if found.is_none() {
            let facts = Arc::new(Facts::of(table, id, bytes));
            new.push((key, facts.clone()));
            *found = Some(facts);
        }
    }
    if !new.is_empty() {
        let mut met = met.write().unwrap_or_else(PoisonError::into_inner);
        met.extend(new);
    }
    (statements.iter().zip(found))
        .filter_map(|(&(table, id, _), facts)| Some((table, id, facts?)))
        .collect()
}

impl Facts {
    fn of(table: Table, id: u32, bytes: &[u8]) -> Self {
        let mut facts = Self::default();
        match table {
            Table::Planet => {
                facts.habitat = holds(bytes, HABITAT_CLASS);
                if NAMED_FLAGS.iter().any(|(prefix, _)| holds(bytes, prefix)) {
                    facts.take_flags(&format!("planet {id}"), Block::of(bytes).flags());
                }
            }
            Table::System => facts.read_system(id, Block::of(bytes).flags()),
            Table::Country => facts.read_country(id, &Block::of(bytes)),
            Table::Site => {
                let planet = Block::of(bytes).id(&["location", "id"]);
                facts.name(Named::Planet, planet, format!("dig site {id}"));
            }
            Table::Deposit => {
                if holds(bytes, "deposit_holder=") && !holds(bytes, "killed=yes") {
                    let holder = Block::of(bytes).id(&["deposit_holder", "id"]);
                    facts.name(Named::Planet, holder, format!("deposit {id}"));
                }
            }
            Table::Line => {
                let line = Block::of(bytes);
                let place = format!("orbit line {id}");
                facts.name(Named::Planet, line.id(&["moon_of"]), place.clone());
                facts.name(Named::System, line.id(&["coordinate", "origin"]), place);
            }
            Table::Megastructure => {
                let row = Block::of(bytes);
                let kind = row.text(&["type"]).unwrap_or_default();
                if HABITAT_ORBITALS.contains(&kind.as_str()) {
                    facts.orbital = Some((kind, row.id(&["planet"])));
                }
            }
            Table::Fleet => facts.read_fleet(id, &Block::of(bytes)),
            Table::Target => facts.read_target(&Block::of(bytes)),
            Table::Global => {
                if !bytes.is_empty() {
                    let flags = Block::of(bytes);
                    facts.flags = keys(flags.children(&[]), flags.src);
                }
            }
        }
        facts
    }

    fn is_empty(&self) -> bool {
        self.names.is_empty()
            && self.flags.is_empty()
            && self.faults.is_empty()
            && !self.habitat
            && self.orbital.is_none()
            && self.build.is_none()
    }

    fn name(&mut self, named: Named, id: Option<u32>, place: String) {
        if let Some(id) = id.filter(|&id| id != u32::MAX) {
            self.names.push((named, id, place));
        }
    }

    fn take_flags(&mut self, holder: &str, flags: Vec<String>) {
        for flag in &flags {
            for (prefix, named) in NAMED_FLAGS {
                let id = ending(flag, prefix);
                self.name(named, id, format!("{holder}'s flag {flag}"));
            }
        }
        self.flags = flags;
    }

    fn read_country(&mut self, id: u32, country: &Block) {
        self.take_flags(&format!("country {id}"), country.flags());
        for holder in country.children(&["surveyed_deposit_holders"]) {
            if country.scalar(holder, "type").as_deref() == Some("0") {
                let planet = country.scalar(holder, "id").and_then(|id| id.parse().ok());
                let place = format!("country {id}'s surveyed_deposit_holders");
                self.name(Named::Planet, planet, place);
            }
        }
        let Some(anomalies) = country.find(&["events", "anomalies"]) else {
            return;
        };
        if anomalies.children().is_empty() {
            let empty = format!("country {id} holds an empty events.anomalies");
            self.faults.push(empty);
        }
        for planet in anomalies.children() {
            let planet = planet
                .scalar_str(country.src)
                .and_then(|id| id.parse().ok());
            let place = format!("country {id}'s events.anomalies");
            self.name(Named::Planet, planet, place);
        }
    }

    fn read_system(&mut self, id: u32, flags: Vec<String>) {
        for flag in &flags {
            if ending(flag, "sgf_start_system_").is_some_and(|named| named != id) {
                let other = format!("system {id}'s flag {flag} names another system");
                self.faults.push(other);
            }
        }
        self.take_flags(&format!("system {id}"), flags);
    }

    fn read_target(&mut self, target: &Block) {
        let named = match target.text(&["type"]).as_deref() {
            Some("planet") => Named::Planet,
            Some("galactic_object") => Named::System,
            _ => return,
        };
        let name = target.text(&["name"]).unwrap_or_default();
        self.name(named, target.id(&["id"]), format!("event target {name}"));
    }

    fn read_fleet(&mut self, id: u32, fleet: &Block) {
        let orbited = fleet.id(&["movement_manager", "orbit", "orbitable", "planet"]);
        self.name(Named::Planet, orbited, format!("fleet {id}'s orbit"));
        let build = ["current_order", "build_megastructure_fleet_order"];
        let within = |path: &[&'static str]| [&build[..], path].concat();
        let place = format!("fleet {id}'s build order");
        let planet = fleet.id(&within(&["planet"]));
        let system = fleet.id(&within(&["coordinate", "origin"]));
        self.name(Named::Planet, planet, place.clone());
        self.name(Named::System, system, place);
        self.build = planet.zip(system);
    }
}

/// One statement on its own, parsed.
struct Block<'s> {
    src: &'s [u8],
    root: Node,
}

impl<'s> Block<'s> {
    fn of(src: &'s [u8]) -> Self {
        let root = cst::parse(src, 0).expect("parse");
        Self { src, root }
    }

    fn find(&self, path: &[&str]) -> Option<&Node> {
        let entity = self.root.children().first()?;
        path.iter()
            .try_fold(entity, |node, key| node.find(key, self.src))
    }

    fn children(&self, path: &[&str]) -> &[Node] {
        self.find(path).map(Node::children).unwrap_or_default()
    }

    fn text(&self, path: &[&str]) -> Option<String> {
        let text = self.find(path)?.scalar_str(self.src)?;
        Some(text.trim_matches('"').to_owned())
    }

    fn id(&self, path: &[&str]) -> Option<u32> {
        self.text(path)?.parse().ok()
    }

    fn scalar(&self, node: &Node, key: &str) -> Option<String> {
        node.find(key, self.src)?
            .scalar_str(self.src)
            .map(str::to_owned)
    }

    fn flags(&self) -> Vec<String> {
        keys(self.children(&["flags"]), self.src)
    }
}

fn keys(nodes: &[Node], src: &[u8]) -> Vec<String> {
    let names = nodes.iter().filter_map(|node| node.key_str(src));
    names.map(str::to_owned).collect()
}

/// The id `flag` ends in after `prefix`.
fn ending(flag: &str, prefix: &str) -> Option<u32> {
    flag.strip_prefix(prefix)?.parse().ok()
}

fn holds(bytes: &[u8], text: &str) -> bool {
    memchr::memmem::find(bytes, text.as_bytes()).is_some()
}

/// The index of what stands inside the top-level section `section`.
fn inner(src: &[u8], index: &Index, section: &str) -> Option<Index> {
    let Value::Block { open, close } = index.section(section)?.value else {
        return None;
    };
    Some(scan::scan_range(src, open + 1..close).expect("scan"))
}

fn is_live(src: &[u8], entity: &Entity) -> bool {
    let text = entity.stmt.slice(src);
    let value = text.splitn(2, |&byte| byte == b'=').nth(1);
    value.is_some_and(|value| value.trim_ascii_start().starts_with(b"{"))
}

/// The live entities of `table`, each with its statement.
fn live<'s>(
    src: &'s [u8],
    index: Option<&Index>,
    table: &str,
) -> impl Iterator<Item = (u32, &'s [u8])> + use<'s> {
    let entities: Vec<(u32, &[u8])> = index
        .into_iter()
        .flat_map(|index| index.entities(table))
        .filter(|entity| is_live(src, entity))
        .map(|entity| {
            let id = u32::try_from(entity.id).expect("an id");
            (id, entity.stmt.slice(src))
        })
        .collect();
    entities.into_iter()
}
