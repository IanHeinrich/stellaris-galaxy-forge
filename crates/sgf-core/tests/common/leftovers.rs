//! What a save's edits leave naming a planet or a system by its id once it is gone, in the
//! places the reference rules do not read: event targets, the survey and anomaly lists, dig
//! sites, deposits, orbit lines, fleets, and the flags whose names end in an id. It reads the
//! bytes for itself, so it holds the writers to what they wrote.

use std::collections::{BTreeMap, BTreeSet};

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

#[derive(Default)]
struct Save {
    /// Each live planet, and whether it is a habitat.
    planets: BTreeMap<u32, bool>,
    systems: BTreeSet<u32>,
    /// Each id a place holds, with that place.
    names: BTreeSet<(Named, u32, String)>,
    /// What is wrong whatever stood there when the save was opened.
    faults: BTreeSet<String>,
}

/// What `current` holds that `original` did not: a place naming a planet or a system that neither
/// holds, and a flag, a list or an order that agrees with nothing beside it.
pub fn introduced(original: &[u8], current: &[u8]) -> Vec<String> {
    let after = Save::read(current);
    let gone = |&&(named, id, _): &&(Named, u32, String)| !after.holds(named, id);
    if after.faults.is_empty() && !after.names.iter().any(|name| gone(&name)) {
        return Vec::new();
    }
    let before = Save::read(original);
    let left = (after.names.iter().filter(gone))
        .filter(|&name| !before.holds(name.0, name.1) && !before.names.contains(name))
        .map(|(named, id, place)| format!("{place} names {named:?} {id}, which is gone"));
    let faults = after.faults.difference(&before.faults).cloned();
    left.chain(faults).collect()
}

impl Save {
    fn read(src: &[u8]) -> Self {
        let index = scan::scan(src).expect("scan");
        let mut save = Self::default();
        let planets = inner(src, &index, "planets");
        for (id, bytes) in live(src, planets.as_ref(), "planet") {
            save.planets.insert(id, holds(bytes, HABITAT_CLASS));
        }
        save.systems = live(src, Some(&index), "galactic_object")
            .map(|(id, _)| id)
            .collect();
        let global = flags_of(src, index.section("flags").map(|section| section.stmt));

        let mut countries: BTreeMap<u32, Vec<String>> = BTreeMap::new();
        for (id, bytes) in live(src, Some(&index), "country") {
            let country = Block::of(bytes);
            countries.insert(id, country.flags());
            save.read_country(id, &country);
        }
        for (id, bytes) in live(src, planets.as_ref(), "planet") {
            if NAMED_FLAGS.iter().any(|(prefix, _)| holds(bytes, prefix)) {
                let flags = Block::of(bytes).flags();
                save.name_flags(&format!("planet {id}"), &flags);
                save.check_habitats(id, &flags);
            }
        }
        for (id, bytes) in live(src, Some(&index), "galactic_object") {
            save.read_system(id, &Block::of(bytes).flags(), &countries, &global);
        }
        for section in index.sections_named("saved_event_target") {
            let target = Block::of(section.stmt.slice(src));
            let named = match target.text(&["type"]).as_deref() {
                Some("planet") => Named::Planet,
                Some("galactic_object") => Named::System,
                _ => continue,
            };
            let name = target.text(&["name"]).unwrap_or_default();
            save.name(named, target.id(&["id"]), format!("event target {name}"));
        }
        let sites = inner(src, &index, "archaeological_sites");
        for (id, bytes) in live(src, sites.as_ref(), "sites") {
            let site = Block::of(bytes);
            save.name(
                Named::Planet,
                site.id(&["location", "id"]),
                format!("dig site {id}"),
            );
        }
        for (id, bytes) in live(src, Some(&index), "deposit") {
            if !holds(bytes, "deposit_holder=") || holds(bytes, "killed=yes") {
                continue;
            }
            let holder = Block::of(bytes).id(&["deposit_holder", "id"]);
            save.name(Named::Planet, holder, format!("deposit {id}"));
        }
        for (id, bytes) in live(src, Some(&index), "orbital_line") {
            let line = Block::of(bytes);
            let place = format!("orbit line {id}");
            save.name(Named::Planet, line.id(&["moon_of"]), place.clone());
            save.name(Named::System, line.id(&["coordinate", "origin"]), place);
        }
        for (id, bytes) in live(src, Some(&index), "megastructures") {
            let kind = Block::of(bytes).text(&["type"]).unwrap_or_default();
            if HABITAT_ORBITALS.contains(&kind.as_str()) && !save.any_habitat() {
                let left = format!("megastructure {id}, a {kind}, stands with no habitat left");
                save.faults.insert(left);
            }
        }
        for (id, bytes) in live(src, Some(&index), "fleet") {
            save.read_fleet(id, &Block::of(bytes), (src, planets.as_ref()));
        }
        save
    }

    fn holds(&self, named: Named, id: u32) -> bool {
        match named {
            Named::Planet => self.planets.contains_key(&id),
            Named::System => self.systems.contains(&id),
        }
    }

    fn any_habitat(&self) -> bool {
        self.planets.values().any(|&habitat| habitat)
    }

    fn name(&mut self, named: Named, id: Option<u32>, place: String) {
        if let Some(id) = id.filter(|&id| id != u32::MAX) {
            self.names.insert((named, id, place));
        }
    }

    fn name_flags(&mut self, holder: &str, flags: &[String]) {
        for flag in flags {
            for (prefix, named) in NAMED_FLAGS {
                let id = ending(flag, prefix);
                self.name(named, id, format!("{holder}'s flag {flag}"));
            }
        }
    }

    fn check_habitats(&mut self, host: u32, flags: &[String]) {
        for id in flags.iter().filter_map(|flag| ending(flag, "habitat")) {
            if self.planets.get(&id) == Some(&false) {
                let other = format!("planet {host}'s flag habitat{id} names no habitat");
                self.faults.insert(other);
            }
        }
    }

    fn read_country(&mut self, id: u32, country: &Block) {
        self.name_flags(&format!("country {id}"), &country.flags());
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
            self.faults.insert(empty);
        }
        for planet in anomalies.children() {
            let planet = planet
                .scalar_str(country.src)
                .and_then(|id| id.parse().ok());
            let place = format!("country {id}'s events.anomalies");
            self.name(Named::Planet, planet, place);
        }
    }

    fn read_system(
        &mut self,
        id: u32,
        flags: &[String],
        countries: &BTreeMap<u32, Vec<String>>,
        global: &[String],
    ) {
        self.name_flags(&format!("system {id}"), flags);
        for flag in flags {
            if flag == "has_habitat" && !self.any_habitat() {
                let left = format!("system {id} holds has_habitat with no habitat left");
                self.faults.insert(left);
            }
            if ending(flag, "sgf_start_system_").is_some_and(|named| named != id) {
                let other = format!("system {id}'s flag {flag} names another system");
                self.faults.insert(other);
            }
            for (prefix, intro, started) in START_FLAGS {
                let holds = |flags: &[String], flag: &str| flags.iter().any(|held| held == flag);
                // A sequence can take the intro alone off by hand, which the global outlives.
                let ended = ending(flag, prefix)
                    .and_then(|country| countries.get(&country))
                    .is_some_and(|country| !holds(country, intro) && !holds(global, started));
                if ended {
                    let left = format!("system {id}'s flag {flag} outlives its precursor");
                    self.faults.insert(left);
                }
            }
        }
    }

    fn read_fleet(&mut self, id: u32, fleet: &Block, (src, planets): (&[u8], Option<&Index>)) {
        let orbited = fleet.id(&["movement_manager", "orbit", "orbitable", "planet"]);
        self.name(Named::Planet, orbited, format!("fleet {id}'s orbit"));
        let build = ["current_order", "build_megastructure_fleet_order"];
        let within = |path: &[&'static str]| [&build[..], path].concat();
        let place = format!("fleet {id}'s build order");
        let planet = fleet.id(&within(&["planet"]));
        let system = fleet.id(&within(&["coordinate", "origin"]));
        self.name(Named::Planet, planet, place.clone());
        self.name(Named::System, system, place.clone());
        let stands = planet
            .and_then(|planet| planets?.entity("planet", u64::from(planet)))
            .filter(|planet| is_live(src, planet))
            .and_then(|planet| Block::of(planet.stmt.slice(src)).id(&["coordinate", "origin"]));
        if let (Some(planet), Some(system), Some(stands)) = (planet, system, stands)
            && system != stands
        {
            let other = format!("{place} is at {system}, and its planet {planet} in {stands}");
            self.faults.insert(other);
        }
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

/// The names in the top-level `flags` section at `stmt`.
fn flags_of(src: &[u8], stmt: Option<sgf_core::Span>) -> Vec<String> {
    let Some(stmt) = stmt else {
        return Vec::new();
    };
    let flags = Block::of(stmt.slice(src));
    keys(flags.children(&[]), flags.src)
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
