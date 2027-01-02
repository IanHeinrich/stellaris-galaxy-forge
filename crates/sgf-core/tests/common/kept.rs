//! Systems kept from a save and added back, compared through the save's own text.
use std::collections::{BTreeMap, BTreeSet};

use sgf_core::cst::{self, Node};
use sgf_core::entity::EntityKind;
use sgf_core::ops::{
    BodyMarks, LaneEnd, MegastructureDismantle, MegastructureMarks, Op, OpError, RingMarks,
    SpecDigSite, SystemAdd, SystemExtras,
};
use sgf_core::saved_system::{Kept, KeptDigSite, KeptSystem, LayoutFlags, LeftKind};
use sgf_core::session::Session;

use super::{entity_text, from_text, text};

pub const FIXED_NAME: u32 = 1;
pub const PREVENT_ANOMALY: u32 = 8;
/// The megastructure icon.
pub const ICON: u32 = 16;
pub const RING: u32 = 256;
pub const MOON: u32 = 512;

pub fn try_keep(
    session: &Session,
    system: u32,
    gone: &MegastructureDismantle,
) -> Result<Kept, OpError> {
    session
        .save("errors.doing.keep_system")
        .expect("a save")
        .keep_system(system, gone, &LayoutFlags::default(), &BodyMarks::default())
}

/// The types of the megastructures standing in `session`'s save that an install says the editor
/// adds or keeps, with what each leaves.
pub fn carried(session: &Session) -> BodyMarks {
    let details = session.details().expect("details");
    let systems = session.graph().order.iter();
    let rows = systems
        .filter_map(|&id| details.raw(id))
        .flat_map(|raw| &raw.megastructures);
    let kinds: BTreeSet<&str> = rows.map(|row| row.kind.as_str()).collect();
    let marks = |kind: &str| MegastructureMarks {
        flags: match kind.ends_with("_orbital") {
            true => vec!["has_orbital".to_owned()],
            false => [
                "has_megastructure",
                "has_arc_furnace",
                "ruined_orbital_ring_planet",
            ]
            .map(str::to_owned)
            .to_vec(),
        },
        modifiers: match kind {
            "shroud_seal" => vec!["shroud_seal_modifier".to_owned()],
            _ => Vec::new(),
        },
        ..MegastructureMarks::default()
    };
    let kinds = kinds.into_iter();
    BodyMarks(kinds.map(|kind| (kind.to_owned(), marks(kind))).collect())
}

/// What the base game's ring world leaves, and the variable a mod's counts its sections in.
pub fn ring_flags() -> LayoutFlags {
    let owned = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    LayoutFlags {
        ring: RingMarks {
            system_flags: owned(&[
                "ring_world_built",
                "ring_section_1",
                "ring_section_2",
                "ring_section_3",
            ]),
            system_variables: owned(&["ring_segments"]),
            star_flags: owned(&["has_megastructure"]),
            section_flags: owned(&["megastructure"]),
        },
        ..LayoutFlags::default()
    }
}

/// System `system` with its megastructures of the types `carried` holds and what a ring world
/// leaves.
#[track_caller]
pub fn keep_with(session: &Session, system: u32, carried: &BodyMarks) -> Kept {
    session
        .save("errors.doing.keep_system")
        .expect("a save")
        .keep_system(
            system,
            &MegastructureDismantle::default(),
            &ring_flags(),
            carried,
        )
        .unwrap_or_else(|e| panic!("system {system}: {e}"))
}

#[track_caller]
pub fn keep(session: &Session, system: u32) -> Kept {
    try_keep(session, system, &MegastructureDismantle::default())
        .unwrap_or_else(|e| panic!("system {system}: {e}"))
}

/// How many of `kind` the copy leaves behind.
pub fn left(kept: &Kept, kind: LeftKind) -> u32 {
    let counts: Vec<u32> = kept
        .left
        .iter()
        .filter(|left| left.kind == kind)
        .map(|left| left.count)
        .collect();
    assert!(counts.len() <= 1, "{kind:?} is listed once: {counts:?}");
    counts.first().copied().unwrap_or(0)
}

/// `system` as the add takes it at `at`, each dig site as hard as an install might say.
fn system_add(system: KeptSystem, at: (f64, f64)) -> SystemAdd {
    let site = |site: &KeptDigSite| SpecDigSite {
        body: site.body,
        site_type: site.site_type.clone(),
        difficulty: 2,
        days: None,
    };
    SystemAdd {
        extras: SystemExtras {
            anomalies: system.anomalies.clone(),
            dig_sites: system.dig_sites.iter().map(site).collect(),
            orbit_lines: system.orbit_lines.clone(),
            inner_radius: system.inner_radius,
            habitats: system.habitats.clone(),
            megastructures: system.megastructures.clone(),
            ring_world: system.ring_world(),
            ..SystemExtras::default()
        },
        spec: system.into_spec(at, false),
    }
}

pub fn add_op(
    session: &Session,
    systems: impl IntoIterator<Item = (KeptSystem, (f64, f64))>,
) -> Result<Op, OpError> {
    add_op_with(session, systems, &[])
}

/// [`add_op`] with `lanes` laid.
pub fn add_op_with(
    session: &Session,
    systems: impl IntoIterator<Item = (KeptSystem, (f64, f64))>,
    lanes: &[(LaneEnd, LaneEnd)],
) -> Result<Op, OpError> {
    let systems = systems
        .into_iter()
        .map(|(system, at)| system_add(system, at));
    session
        .save("errors.doing.add_systems")
        .expect("a save")
        .add_systems_op(systems.collect(), lanes, true, None)
}

/// Add `system` at `at` and return its id.
#[track_caller]
pub fn add(session: &mut Session, system: KeptSystem, at: (f64, f64)) -> u32 {
    let op = add_op(session, [(system, at)]).expect("an op");
    session.apply(op).expect("the add").created.systems[0]
}

/// A planet as its entry in the save's text reads.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub keys: BTreeSet<String>,
    pub class: String,
    pub size: String,
    pub at: (String, String),
    pub entity: String,
    pub entity_name: Option<String>,
    pub picture: Option<String>,
    /// Each item of `timed_modifier` as its keys and values.
    pub timed: Vec<Vec<(String, String)>>,
    pub features: Vec<String>,
    /// The types of the deposits the save holds live.
    pub deposits: Vec<String>,
    pub orbit: String,
    pub flags: u32,
    pub name: String,
    pub name_key: String,
    /// The numeral or letter of a name built from its parent's.
    pub numeral: Option<String>,
    pub moon_of: Option<u32>,
}

fn scalar(node: &Node, key: &str, src: &[u8]) -> Option<String> {
    Some(node.find(key, src)?.text(src)?.into_owned())
}

/// The ids in the list `key` of `node`.
fn listed(node: &Node, key: &str, src: &[u8]) -> Vec<u32> {
    let ids = node.find(key, src).map_or(&[][..], Node::children);
    ids.iter()
        .filter_map(|id| id.scalar_str(src)?.parse().ok())
        .collect()
}

/// The value of `node` as the text holds it, its white space aside.
fn on_one_line(node: &Node, src: &[u8]) -> String {
    let text = std::str::from_utf8(node.value_span().slice(src)).expect("utf-8");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Each of `keys` with its value in system `id`'s entry, as the save's text holds it.
#[track_caller]
pub fn system_lines<const N: usize>(
    session: &Session,
    id: u32,
    keys: [&'static str; N],
) -> [(&'static str, Option<String>); N] {
    let text = entity_text(session, EntityKind::System, id);
    let src = text.as_bytes();
    let root = cst::parse(src, 0).expect("the entry parses");
    let node = &root.children()[0];
    keys.map(|key| (key, node.find(key, src).map(|line| on_one_line(line, src))))
}

/// Planet `id`'s entry as the save's text holds it.
#[track_caller]
pub fn entry(session: &Session, id: u32) -> Entry {
    let text = entity_text(session, EntityKind::Planet, id);
    let src = text.as_bytes();
    let root = cst::parse(src, 0).expect("the entry parses");
    let node = &root.children()[0];
    let coordinate = node.find("coordinate", src).expect("a coordinate");
    let axis = |key| scalar(coordinate, key, src).expect("a number");
    let items = node
        .find("timed_modifier", src)
        .and_then(|timed| timed.find("items", src))
        .map_or(&[][..], Node::children);
    let pairs = |item: &Node| {
        let pair = |line: &Node| {
            let key = line.key_str(src)?.to_owned();
            Some((key, line.text(src)?.into_owned()))
        };
        item.children().iter().filter_map(pair).collect()
    };
    let name = node.find("name", src).expect("a name");
    let numeral = name.find("variables", src).and_then(|variables| {
        let mut variables = variables.children().iter();
        let held = variables.find(|v| scalar(v, "key", src).as_deref() == Some("NUMERAL"))?;
        scalar(held.find("value", src)?, "key", src)
    });
    Entry {
        keys: node
            .children()
            .iter()
            .filter_map(|line| line.key_str(src).map(str::to_owned))
            .collect(),
        class: scalar(node, "planet_class", src).expect("a class"),
        size: scalar(node, "planet_size", src).expect("a size"),
        at: (axis("x"), axis("y")),
        entity: scalar(node, "entity", src).expect("an entity"),
        entity_name: scalar(node, "entity_name", src),
        picture: scalar(node, "picture", src),
        timed: items.iter().map(pairs).collect(),
        features: node
            .find_all("planet_modifier", src)
            .filter_map(|line| Some(line.text(src)?.into_owned()))
            .collect(),
        deposits: listed(node, "deposits", src)
            .into_iter()
            .filter_map(|id| deposit(session, id))
            .collect(),
        orbit: scalar(node, "orbit", src).expect("an orbit"),
        flags: scalar(node, "binary_flags", src).map_or(0, |flags| flags.parse().expect("flags")),
        name: on_one_line(name, src),
        name_key: scalar(name, "key", src).unwrap_or_default(),
        numeral,
        moon_of: scalar(node, "moon_of", src).map(|id| id.parse().expect("an id")),
    }
}

fn deposit(session: &Session, id: u32) -> Option<String> {
    use sgf_core::entity::{EntityAddr, get_entity_source};
    let text = get_entity_source(session.doc(), EntityAddr::new(EntityKind::Deposit, id))
        .ok()?
        .text;
    let src = text.as_bytes();
    let root = cst::parse(src, 0).expect("the deposit parses");
    scalar(&root.children()[0], "type", src)
}

/// The bodies the save's text lists for `system`.
pub fn bodies(session: &Session, system: u32) -> Vec<u32> {
    let text = entity_text(session, EntityKind::System, system);
    text.lines()
        .filter_map(|line| line.trim().strip_prefix("planet=")?.parse().ok())
        .collect()
}

/// The save of `session` with its one entry `held` written as `edited`.
#[track_caller]
pub fn with_entry(session: &Session, held: &str, edited: &str) -> Session {
    let save = text(session);
    assert_eq!(save.matches(held).count(), 1);
    from_text(save.replace(held, edited), session.doc().meta().to_vec())
}

/// Each key of an entry with its values, on one line.
pub fn lines(session: &Session, kind: EntityKind, id: u32) -> BTreeMap<String, Vec<String>> {
    let text = entity_text(session, kind, id);
    let src = text.as_bytes();
    let root = cst::parse(src, 0).expect("the entry parses");
    let mut held: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in root.children()[0].children() {
        let value = std::str::from_utf8(line.value_span().slice(src)).expect("utf-8");
        let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
        let key = line.key_str(src).expect("a key").to_owned();
        held.entry(key).or_default().push(value);
    }
    held
}

/// The keys only `held` has, only `written` has, and those with another value.
pub fn differ(
    held: &BTreeMap<String, Vec<String>>,
    written: &BTreeMap<String, Vec<String>>,
    into: &mut [BTreeSet<String>; 3],
) {
    for (key, value) in held {
        match written.get(key) {
            None => into[0].insert(key.clone()),
            Some(other) if other != value => into[2].insert(key.clone()),
            Some(_) => continue,
        };
    }
    let more = written.keys().filter(|key| !held.contains_key(*key));
    into[1].extend(more.cloned());
}

pub fn key_set(keys: &[&str]) -> BTreeSet<String> {
    keys.iter().map(|key| (*key).to_owned()).collect()
}
