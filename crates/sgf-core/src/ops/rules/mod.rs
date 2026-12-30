//! What the graph says an op should do, before either format writes a byte.
//!
//! One module per subject: `lanes` for the links between systems, `systems` for where
//! they stand, `bodies` for where the planets and moons in one stand, `nebula` for the
//! clouds over them, `rotation` for a selection turned about a point, `fe_zone` for the
//! empty space Paint a Galaxy seats a fallen empire in. Nothing here reaches for a plan, an
//! edit or a document; both formats' writers start from these decisions and differ only in
//! the bytes they then splice.

pub(crate) mod bodies;
pub mod fe_zone;
pub(crate) mod lanes;
pub(crate) mod modifiers;
pub(crate) mod nebula;
pub(crate) mod rotation;
pub(crate) mod systems;

pub use systems::GALAXY_REACH;

use std::collections::BTreeSet;

use crate::cst::Node;
use crate::emit::coord;
use crate::entity::views::{EntityAddr, EntityKind};
use crate::lexer::closing_quote;
use crate::message::{Message, MessageArg, MessageList};
use crate::number;
use crate::ops::{OpError, TextFault};
use crate::projections::galaxy::{Galaxy, GalaxyGraph, LocalisedNames, display_name};
use crate::projections::geometry::written_angle;
use crate::projections::name::{NameTemplate, looks_like_key};

/// How far out, as a share of its system's `inner_radius`, the editor puts a megastructure it
/// adds outside the gravity well: where the game puts a relay it builds.
pub const RELAY_RADIUS_FACTOR: f64 = 1.05;

/// The model the game swaps an Arc Furnace's planet to, which hides it inside the furnace.
pub const FURNACE_ENTITY: &str = "invisible_turret_entity";

/// The planet flag an Arc Furnace sets on its planet. A structure whose build sets it and
/// [`FURNACE_ENTITY`] is a furnace, which may be moved onto a star: the game was seen to keep
/// the star's own model under one.
pub const FURNACE_FLAG: &str = crate::keys::HAS_ARC_FURNACE;

/// The highest level the base game gives a leader, and the last that brings a trait pick; it
/// loads one past it.
pub const TOP_LEADER_LEVEL: u32 = 10;

/// What an add of systems placed together says in the undo list, `added` the message that
/// names them: "Added the Junk Ratlings: 3 systems and 2 lanes".
pub fn added_group(added: &'static str, systems: usize, lanes: usize) -> Message {
    Message::new(added)
        .arg("systems", self::systems(systems))
        .arg("lanes", Message::new("counts.lane").count(lanes))
}

/// What adding a system statement with no name says in the undo list, as the add of one
/// does: "Added system #602 at (12.5, -3)", and the lanes laid with it, "with 2 lanes", as a
/// save's add counts them.
pub fn added_statement(id: u32, (x, y): (f64, f64), lanes: usize) -> Message {
    let added = Message::new("ops.added_system_at")
        .arg(
            "system",
            Message::new("core.entity_hash.system").arg("id", id.to_string()),
        )
        .arg("x", coord(x))
        .arg("y", coord(y));
    with_lanes(added, lanes)
}

/// `edit` followed by each of `clauses`: "Moved Sol #0; left Eye Nebula; updated 3 lane
/// lengths".
pub(crate) fn with_clauses(edit: Message, clauses: impl IntoIterator<Item = Message>) -> Message {
    clauses.into_iter().fold(edit, |edit, clause| {
        Message::new("ops.clause")
            .arg("edit", edit)
            .arg("clause", clause)
    })
}

/// `a, b and c` as a description lists `parts`, `None` for none.
pub(crate) fn listed<T: Into<MessageArg>>(parts: Vec<T>) -> Option<MessageArg> {
    (!parts.is_empty()).then(|| MessageList::and(parts).into())
}

/// `edit`, with what `parts` list: "Added Sol I #12 …, with 2 moons and 3 deposits", or
/// `edit` alone for none.
pub(crate) fn with_parts<T: Into<MessageArg>>(edit: Message, parts: Vec<T>) -> Message {
    match listed(parts) {
        Some(what) => Message::new("ops.with").arg("edit", edit).arg("what", what),
        None => edit,
    }
}

/// A count of each of `parts` there is any of: "2 moons", "3 deposits".
pub(crate) fn counted(parts: &[(usize, &'static str)]) -> Vec<Message> {
    parts
        .iter()
        .filter(|&&(n, _)| n > 0)
        .map(|&(n, key)| Message::new(key).count(n))
        .collect()
}

/// `edit`, with what `parts` list gone: "Set the class of …, removing 5 districts", or `edit`
/// alone for none.
pub(crate) fn with_removed<T: Into<MessageArg>>(edit: Message, parts: Vec<T>) -> Message {
    match listed(parts) {
        Some(what) => Message::new("ops.removing")
            .arg("edit", edit)
            .arg("what", what),
        None => edit,
    }
}

/// `n` systems, as a description counts them.
pub(crate) fn systems(n: usize) -> Message {
    Message::new("counts.system").count(n)
}

/// `added` and the `lanes` laid with it: "Added Sol #12 at (1, 2) with 2 lanes".
pub(crate) fn with_lanes(added: Message, lanes: usize) -> Message {
    match lanes {
        0 => added,
        n => Message::new("ops.with_lanes")
            .arg("edit", added)
            .arg("lanes", Message::new("counts.lane").count(n)),
    }
}

/// How a text stands in the file: between quotes, free of what would need an escape there, or
/// as a key the game looks up, one token of printable ASCII whether quoted or not.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Form {
    Quoted,
    Bare,
}

/// Refuse `text`, named `what` in the error, when it is empty or cannot stand in `form`.
pub(crate) fn check_text(what: &'static str, text: &str, form: Form) -> Result<(), OpError> {
    if text.is_empty() {
        return Err(OpError::EmptyText { what });
    }
    let (fits, fault) = match form {
        Form::Quoted => (quotable(text), TextFault::Quoted),
        Form::Bare => (
            text.bytes().all(|b| {
                b.is_ascii_graphic() && !matches!(b, b'{' | b'}' | b'=' | b'"' | b'#' | b'\\')
            }),
            TextFault::Bare,
        ),
    };
    if !fits {
        return Err(OpError::InvalidText {
            what,
            text: text.to_owned(),
            fault,
        });
    }
    Ok(())
}

/// A save's `key="…"` and a scenario's `name = "…"` are written the same way and share
/// the rule.
pub(crate) fn check_name(name: &str) -> Result<(), OpError> {
    check_text("errors.what.name", name, Form::Quoted)
}

/// Whether `node` is a quoted scalar that never closes its quote.
pub(crate) fn open_quote(node: &Node, src: &[u8]) -> bool {
    node.scalar_span().is_some_and(|span| {
        let scalar = span.slice(src);
        scalar.first() == Some(&b'"') && closing_quote(scalar, 0).is_none()
    })
}

/// Whether `text` can be written between quotes as it is. The game writes a quote as `\"`, but
/// no name typed with one has been checked in the game, so a new name holds none.
fn quotable(text: &str) -> bool {
    !text.contains(|c: char| matches!(c, '"' | '\\') || c.is_control())
}

/// A point about a system's centre as a description names it: `100 at 180°`.
pub(crate) fn polar(at: (f64, f64)) -> Message {
    let radius = at.0.hypot(at.1);
    let angle = written_angle((0.0, 0.0), at, radius);
    Message::new("ops.polar")
        .arg("radius", number(radius))
        .arg("angle", number(angle))
}

/// What a description calls system `system`: its name as the map shows it and its id
/// ("Ferragon #489"), or "system #489" when it has no name, the galaxy lacks it, or a name
/// the install does not localise still reads as a key once [`display_name`] has shortened it.
pub(crate) fn named(galaxy: &Galaxy, system: u32) -> Message {
    match galaxy.systems.get(&system) {
        Some(node) => labelled(galaxy, &node.name.key, node.name.literal, system),
        None => Message::new("core.entity_hash.system").arg("id", system.to_string()),
    }
}

/// The refusal `key` says about `system`, named by [`named`].
pub(crate) fn refused_at(galaxy: &Galaxy, key: &'static str, system: u32) -> OpError {
    OpError::refused(Message::new(key).arg("system", named(galaxy, system)))
}

/// The refusal `key` says about `country`, named by [`named_country`].
pub(crate) fn refused_of(graph: &GalaxyGraph, key: &'static str, country: u32) -> OpError {
    OpError::refused(Message::new(key).arg("country", named_country(graph, country)))
}

/// The refusal `key` says about the pair of systems `a` and `b`, each named by [`named`].
pub(crate) fn refused_between(galaxy: &Galaxy, key: &'static str, a: u32, b: u32) -> OpError {
    OpError::refused(
        Message::new(key)
            .arg("a", named(galaxy, a))
            .arg("b", named(galaxy, b)),
    )
}

/// What a description calls country `country`: its name as the map shows it and its id
/// ("United Nations of Earth #0"), or "empire #0" when no word of it reads as a name.
pub(crate) fn named_country(graph: &GalaxyGraph, country: u32) -> Message {
    let held = graph.countries.iter().find(|c| c.id == country);
    held.and_then(|held| called_country(graph, &held.name, country))
        .unwrap_or_else(|| Message::new("core.empire_id").arg("id", country.to_string()))
}

/// [`named_country`] for one named `name`; `None` when no word of it reads as a name.
pub(crate) fn called_country(
    graph: &GalaxyGraph,
    name: &NameTemplate,
    country: u32,
) -> Option<Message> {
    let shown = match name.literal || !name.variables.is_empty() {
        true => body_name(&graph.names, name),
        false => graph.names.get(&name.key).unwrap_or_else(|| name.shown()),
    };
    // A name format the install fills in, such as `%ADJECTIVE%`, shows as a name only with the
    // install's text.
    let reads = !shown.is_empty()
        && !shown.split(' ').any(looks_like_key)
        && !shown.contains(['%', '$', '[', ']']);
    reads.then(|| name_and_id(shown, country))
}

/// The words of `name` as `names`, the loaded install's text, or its own key gives them; empty
/// when no word reads as a name. A format key such as `%LEADER_2%` shows its variables in order.
pub(crate) fn shown_name(names: &LocalisedNames, name: &NameTemplate) -> String {
    if name.literal {
        return name.key.clone();
    }
    if name.variables.is_empty() {
        return names
            .get(&name.key)
            .filter(|text| !text.contains(['%', '$', '[', ']']))
            .unwrap_or_else(|| name.shown());
    }
    let parts: Vec<String> = name
        .variables
        .iter()
        .map(|variable| shown_name(names, &variable.value))
        .filter(|part| !part.is_empty())
        .collect();
    parts.join(" ")
}

/// What a description calls leader `leader` named `name`: its name as `names` gives it and its
/// id ("Wen Wan #587202589"), or "leader #587202589" when no word of it reads as a name.
pub(crate) fn named_leader(names: &LocalisedNames, name: &NameTemplate, leader: u32) -> Message {
    named_entity(names, name, EntityAddr::new(EntityKind::Leader, leader))
}

/// What a description calls entity `addr` named `name`: its name as `names` gives it and its id,
/// or its kind and id when no word of it reads as a name.
pub(crate) fn named_entity(
    names: &LocalisedNames,
    name: &NameTemplate,
    addr: EntityAddr,
) -> Message {
    match shown_name(names, name) {
        shown if shown.is_empty() => addr.heading(),
        shown => name_and_id(shown, addr.id),
    }
}

/// What a description calls the leader or species trait `key`: its name as `names` gives it, or
/// its key made readable ("Spark of genius").
pub(crate) fn named_trait(names: &LocalisedNames, key: &str) -> String {
    installed_name(names, key).unwrap_or_else(|| {
        let bare = ["leader_trait_", "trait_"]
            .iter()
            .find_map(|prefix| key.strip_prefix(prefix))
            .unwrap_or(key);
        capitalised(&display_name(bare))
    })
}

/// `name` as `names`, the loaded install's text, fills it in, when it has every text the name
/// needs and all of it reads as a name.
pub(crate) fn filled_name(names: &LocalisedNames, name: &NameTemplate) -> Option<String> {
    names
        .filled(name)
        .filter(|_| has_every_text(names, name))
        .filter(|shown| !shown.is_empty() && !shown.contains(['%', '$', '[', ']', '_']))
}

/// Whether `names` has the text of `name`'s key and of every variable's. Without it the install
/// fills in the key made readable, which passes for a name. A `%…%` key is the game's own format,
/// and a plain word such as `Allied` is its own text.
fn has_every_text(names: &LocalisedNames, name: &NameTemplate) -> bool {
    let key = name.key.as_str();
    let needs_text =
        !name.literal && !key.starts_with('%') && (key.contains('_') || looks_like_key(key));
    (!needs_text || names.get(key).is_some())
        && name
            .variables
            .iter()
            .all(|variable| has_every_text(names, &variable.value))
}

/// The text of `key` in `names`, when it has one that reads as a name.
fn installed_name(names: &LocalisedNames, key: &str) -> Option<String> {
    names
        .get(key)
        .filter(|text| !text.is_empty() && !text.contains(['%', '$', '[', ']']))
}

/// What a description calls the class or type `key`, such as `pc_ocean`: its name as `names` gives
/// it, or the key itself without an install.
pub(crate) fn type_name(names: &LocalisedNames, key: &str) -> String {
    installed_name(names, key).unwrap_or_else(|| key.to_owned())
}

/// What a description of a change calls the classes or types `old` and `new`: each as [`type_name`]
/// has it, or both keys when the two share a name, as the stages of some megastructures do.
pub(crate) fn changed_types(names: &LocalisedNames, old: &str, new: &str) -> (String, String) {
    let named = (type_name(names, old), type_name(names, new));
    match named.0 == named.1 {
        true => (old.to_owned(), new.to_owned()),
        false => named,
    }
}

/// What a refusal calls megastructure `id` of type `kind`: the type's name as `names` gives it, or
/// its key made readable, and the id ("Ring world ruined #4").
pub(crate) fn named_megastructure(names: &LocalisedNames, kind: &str, id: u32) -> Message {
    let name = installed_name(names, kind).unwrap_or_else(|| capitalised(&display_name(kind)));
    name_and_id(name, id)
}

/// `a` as `A` and `alpha` as `Alpha`.
pub(crate) fn capitalised(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// [`named`] for system `system` named `key`, which is written `literal=yes` when
/// `literal`: one `galaxy` does not hold yet.
pub(crate) fn labelled(galaxy: &Galaxy, key: &str, literal: bool, system: u32) -> Message {
    called_system(galaxy, key, literal, system)
        .unwrap_or_else(|| Message::new("core.entity_hash.system").arg("id", system.to_string()))
}

/// [`labelled`]; `None` when the name doesn't read as one.
pub(crate) fn called_system(
    galaxy: &Galaxy,
    key: &str,
    literal: bool,
    system: u32,
) -> Option<Message> {
    let shown = match literal {
        true => key.to_owned(),
        false => galaxy.names.get(key).unwrap_or_else(|| {
            Some(display_name(key))
                .filter(|shown| !shown.split(' ').any(looks_like_key))
                .unwrap_or_default()
        }),
    };
    (!shown.is_empty()).then(|| name_and_id(shown, system))
}

/// A name as shown and the id after it: "Sol #0".
pub(crate) fn name_and_id(name: String, id: u32) -> Message {
    Message::new("core.name_and_id")
        .arg("name", name)
        .arg("id", id.to_string())
}

/// The name every sentence calls a body by, empty when no word of `name` reads as one. `names`,
/// the loaded install's text, fills it in where it can: a moon's holds its planet's, which may be
/// a key only the install has. Else a format key such as `PLANET_NAME_FORMAT` shows its variables.
pub(crate) fn body_name(names: &LocalisedNames, name: &NameTemplate) -> String {
    filled_name(names, name).unwrap_or_else(|| name.shown())
}

/// What a description calls body `body` named `name`: its [`body_name`] and its id
/// ("Lachium I #2447"), or "planet #2447" when it has none.
pub(crate) fn named_body(names: &LocalisedNames, name: &NameTemplate, body: u32) -> Message {
    match body_name(names, name) {
        shown if shown.is_empty() => {
            Message::new("core.entity_hash.planet").arg("id", body.to_string())
        }
        shown => name_and_id(shown, body),
    }
}

/// The word a description puts before a body's name to say what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BodyWord {
    Planet,
    Moon,
    Star,
    Habitat,
    Asteroid,
}

/// [`named_body`] for a body of kind `kind` ("star Alari #0"), or the kind and id alone
/// ("star #0") when it has no [`body_name`]. A habitat named over its system goes without the
/// word, because the install's text for such a name says what it is ("Alar Habitat Complex #9").
pub(crate) fn named_as(
    names: &LocalisedNames,
    kind: BodyWord,
    name: &NameTemplate,
    body: u32,
) -> Message {
    let over_system = kind == BodyWord::Habitat && !name.variables.is_empty();
    if over_system && filled_name(names, name).is_some() {
        return named_body(names, name, body);
    }
    let (with_name, bare) = match kind {
        BodyWord::Planet => ("core.body.planet_named", "core.entity_hash.planet"),
        BodyWord::Moon => ("core.body.moon_named", "core.body.moon"),
        BodyWord::Star => ("core.body.star_named", "core.body.star"),
        BodyWord::Habitat => ("core.body.habitat_named", "core.body.habitat"),
        BodyWord::Asteroid => ("core.body.asteroid_named", "core.body.asteroid"),
    };
    let id = body.to_string();
    match body_name(names, name) {
        shown if shown.is_empty() => Message::new(bare).arg("id", id),
        shown => Message::new(with_name).arg("name", shown).arg("id", id),
    }
}

/// [`named`] for each of `ids`, joined by commas.
pub(crate) fn named_all(galaxy: &Galaxy, ids: &[u32]) -> MessageList {
    MessageList::comma(ids.iter().map(|&id| named(galaxy, id)))
}

/// A plural op's entries: at least one, and no system named twice.
pub(crate) fn each_once<T>(entries: &[T], id: impl Fn(&T) -> u32) -> Result<(), OpError> {
    if entries.is_empty() {
        return Err(OpError::NoEntries);
    }
    let mut seen = BTreeSet::new();
    for entry in entries {
        let id = id(entry);
        if !seen.insert(id) {
            return Err(OpError::DuplicateSystem(id));
        }
    }
    Ok(())
}

/// What a plural op over `n` systems is called: its one entry's own description, else the
/// plural message `many` counting them.
pub(crate) fn bulk_description(n: usize, one: Message, many: &'static str) -> Message {
    match n {
        1 => one,
        n => Message::new(many).count(n),
    }
}
