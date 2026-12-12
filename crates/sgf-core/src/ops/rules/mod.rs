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

use crate::cst::{self, Node};
use crate::emit::coord;
use crate::keys;
use crate::ops::OpError;
use crate::projections::galaxy::{Galaxy, GalaxyGraph, display_name};
use crate::projections::geometry::written_angle;
use crate::projections::name::{NameTemplate, looks_like_key};
use crate::{number, plural};

/// How far out, as a share of its system's `inner_radius`, the editor puts a megastructure it
/// adds outside the gravity well: where the game puts a relay it builds.
pub const RELAY_RADIUS_FACTOR: f64 = 1.05;

/// The model the game swaps an Arc Furnace's planet to, which hides it inside the furnace.
pub const FURNACE_ENTITY: &str = "invisible_turret_entity";

/// The planet flag an Arc Furnace sets on its planet. A structure whose build sets it and
/// [`FURNACE_ENTITY`] is a furnace, which may be moved onto a star: the game was seen to keep
/// the star's own model under one.
pub const FURNACE_FLAG: &str = crate::keys::HAS_ARC_FURNACE;

/// What an add of systems placed together says in the undo list, `group` what a sentence
/// calls them: "Added the Junk Ratlings: 3 systems and 2 lanes".
pub fn added_group(group: &str, systems: usize, lanes: usize) -> String {
    format!(
        "Added {group}: {} and {}",
        plural(systems, "system"),
        plural(lanes, "lane")
    )
}

/// What adding a system statement with no name says in the undo list, as the add of one
/// does: "Added system #602 at (12.5, -3)", and the lanes laid with it, "with 2 lanes", as a
/// save's add counts them.
pub fn added_statement(id: u32, (x, y): (f64, f64), lanes: usize) -> String {
    let added = format!("Added system #{id} at ({}, {})", coord(x), coord(y));
    match lanes {
        0 => added,
        n => format!("{added} with {}", plural(n, "lane")),
    }
}

/// How a text stands in the file: between quotes, which the game reads with no escaping,
/// or as a key the game looks up, one token of printable ASCII whether quoted or not.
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
    let fits = match form {
        Form::Quoted => quotable(text),
        Form::Bare => text.bytes().all(|b| {
            b.is_ascii_graphic() && !matches!(b, b'{' | b'}' | b'=' | b'"' | b'#' | b'\\')
        }),
    };
    if !fits {
        return Err(OpError::InvalidText {
            what,
            text: text.to_owned(),
        });
    }
    Ok(())
}

/// A save's `key="…"` and a scenario's `name = "…"` are written the same way and share
/// the rule.
pub(crate) fn check_name(name: &str) -> Result<(), OpError> {
    check_text("a name", name, Form::Quoted)
}

/// Refuse a name's value given whole unless `name=<value>` reads as one statement to its
/// end. The lexer runs an unterminated quote to the end of its input, so a quoted value is
/// checked for its closing quote too. A `block` must also be a `{ … }` naming a key.
pub(crate) fn check_name_value(value: &str, block: bool) -> Result<(), OpError> {
    let what = if block {
        "a name block"
    } else {
        "a name value"
    };
    check_value_as(what, value, |named, src| {
        !block
            || named.scalar_span().is_none()
                && !NameTemplate::parse(named, src).key.is_empty()
                && value.ends_with('}')
    })
}

/// Refuse a value, named `what` in the error, given whole unless `key=<value>` reads as one
/// statement to its end, as [`check_name_value`] checks a name's.
pub(crate) fn check_value(what: &'static str, value: &str) -> Result<(), OpError> {
    check_value_as(what, value, |_, _| true)
}

/// [`check_value`], with `fits` asked of the statement too.
fn check_value_as(
    what: &'static str,
    value: &str,
    fits: impl Fn(&Node, &[u8]) -> bool,
) -> Result<(), OpError> {
    if value.trim().is_empty() {
        return Err(OpError::EmptyText { what });
    }
    let text = format!("{}={value}", keys::NAME);
    let src = text.as_bytes();
    let whole = cst::parse(src, 0).is_ok_and(|root| match root.children() {
        [named] => named.span().end == src.len() && !open_quote(named, src) && fits(named, src),
        _ => false,
    });
    if !whole {
        return Err(OpError::InvalidText {
            what,
            text: value.to_owned(),
        });
    }
    Ok(())
}

/// Whether `node` is a quoted scalar that never closes its quote.
fn open_quote(node: &Node, src: &[u8]) -> bool {
    node.scalar_span().is_some_and(|span| {
        let scalar = span.slice(src);
        scalar.first() == Some(&b'"') && (scalar.len() < 2 || scalar.last() != Some(&b'"'))
    })
}

/// Whether `text` can be written between quotes, which the game reads with no escaping.
fn quotable(text: &str) -> bool {
    !text.contains(['"', '\\', '\n', '\r'])
}

/// What a description calls system `system`: its name as the map shows it and its id
/// ("Ferragon #489"), or "system #489" when it has no name, the galaxy lacks it, or a name
/// the install does not localise still reads as a key once [`display_name`] has shortened it.
/// A point about a system's centre as a description names it: `100 at 180°`.
pub(crate) fn polar(at: (f64, f64)) -> String {
    let radius = at.0.hypot(at.1);
    let angle = written_angle((0.0, 0.0), at, radius);
    format!("{} at {}°", number(radius), number(angle))
}

pub(crate) fn named(galaxy: &Galaxy, system: u32) -> String {
    match galaxy.systems.get(&system) {
        Some(node) => labelled(galaxy, &node.name.key, node.name.literal, system),
        None => format!("system #{system}"),
    }
}

/// What a description calls country `country`: its name as the map shows it and its id
/// ("United Nations of Earth #0"), or "empire #0" when no word of it reads as a name.
pub(crate) fn named_country(graph: &GalaxyGraph, country: u32) -> String {
    let shown = graph
        .countries
        .iter()
        .find(|c| c.id == country)
        .map(|c| match c.name.literal || !c.name.variables.is_empty() {
            true => c.name.shown(),
            false => graph
                .names
                .get(&c.name.key)
                .unwrap_or_else(|| c.name.shown()),
        })
        // A name format the install fills in, such as `%ADJECTIVE%`, shows as a name only
        // with the install's text.
        .filter(|shown| {
            !shown.is_empty()
                && !shown.split(' ').any(looks_like_key)
                && !shown.contains(['%', '$', '[', ']'])
        })
        .unwrap_or_default();
    match shown.is_empty() {
        true => format!("empire #{country}"),
        false => format!("{shown} #{country}"),
    }
}

/// [`named`] for system `system` named `key`, which is written `literal=yes` when
/// `literal`: one `galaxy` does not hold yet.
pub(crate) fn labelled(galaxy: &Galaxy, key: &str, literal: bool, system: u32) -> String {
    let shown = match literal {
        true => key.to_owned(),
        false => galaxy.names.get(key).unwrap_or_else(|| {
            Some(display_name(key))
                .filter(|shown| !shown.split(' ').any(looks_like_key))
                .unwrap_or_default()
        }),
    };
    if shown.is_empty() {
        format!("system #{system}")
    } else {
        format!("{shown} #{system}")
    }
}

/// What a description calls body `body` named `name`: its name as shown and its id
/// ("Lachium I #2447"), or "planet #2447" when no word of it reads as a name. A format key
/// such as `PLANET_NAME_FORMAT` shows its variables in order.
pub(crate) fn named_body(name: &NameTemplate, body: u32) -> String {
    let shown = name.shown();
    if shown.is_empty() {
        format!("planet #{body}")
    } else {
        format!("{shown} #{body}")
    }
}

/// [`named_body`] for a body of kind `kind` ("star Alari #0"), or the kind and id alone
/// ("star #0") when no word of its name reads as a name.
pub(crate) fn named_as(kind: &str, name: &NameTemplate, body: u32) -> String {
    match name.shown() {
        shown if shown.is_empty() => format!("{kind} #{body}"),
        shown => format!("{kind} {shown} #{body}"),
    }
}

/// [`named`] for each of `ids`, joined by commas.
pub(crate) fn named_all(galaxy: &Galaxy, ids: &[u32]) -> String {
    let names: Vec<String> = ids.iter().map(|&id| named(galaxy, id)).collect();
    names.join(", ")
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

/// What a plural op over `n` systems is called: its one entry's own description, else
/// `many` followed by the count.
pub(crate) fn bulk_description(n: usize, one: String, many: &str) -> String {
    match n {
        1 => one,
        n => format!("{many} {}", plural(n, "system")),
    }
}
