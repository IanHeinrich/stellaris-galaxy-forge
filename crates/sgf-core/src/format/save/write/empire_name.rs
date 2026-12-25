//! An empire's name: `country.<id>.name` with the `custom_name=yes` mark that keeps the
//! game from generating a new one, and for the player's empire the gamestate header's
//! `name` and the `name` in the save's `meta`, which the load screen lists the save under.
//!
//! Undo is byte-exact through history, which restores the bytes each write displaced. The
//! inverse op is exact too: it carries a generated name's whole old value.

use crate::Span;
use crate::cst::Node;
use crate::document::Document;
use crate::emit;
use crate::emit::quoted;
use crate::format::save::check_version;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{check_name, check_name_value, named_country};
use crate::ops::{Edit, Op, OpError, ParseAt, Plan, Planned};
use crate::overlay::Anchor;
use crate::session::Session;

/// An empire's name, `country.<id>.name`, written as `{ key="…" literal=yes }` so the game shows it
/// as typed: a name that is already literal has only its key rewritten, and any other name is
/// replaced whole. A country without `custom_name=yes` gets it where the game writes it, so the
/// game keeps the name rather than generating a new one.
pub(crate) fn plan_rename(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    name: &str,
    value: Option<&str>,
    custom_name: bool,
) -> Result<Planned, OpError> {
    check_name(name)?;
    if let Some(value) = value {
        check_name_value(value, false)?;
    }
    let written = plan_country(plan, s, country, (name, value), custom_name)?;
    let mut changed = written.changed;
    let mut old_name = match &written.old_literal {
        Some(key) => key.clone(),
        None => stand_in(s, country),
    };
    if s.graph.player_country == Some(country) {
        if let Some(header) = plan_header(plan, &s.doc, name)? {
            changed |= header != name;
            old_name = header;
        }
        changed |= plan_meta(plan, &s.doc, name)?;
    }
    if !changed {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.empire_name").arg("country", country.to_string()),
        ));
    }
    let value =
        (written.old_literal.as_deref() != Some(old_name.as_str())).then_some(written.old_value);
    Ok(Planned {
        description: Message::new("ops.renamed")
            .arg("old", named_country(&s.graph, country))
            .arg("new", name),
        inverse: Op::RenameEmpire {
            country,
            name: old_name,
            value,
            custom_name: !written.marked,
        },
    })
}

/// What [`plan_country`] found and wrote.
struct Written {
    /// The old `name` value whole.
    old_value: String,
    /// The key the old name held, when it was a literal.
    old_literal: Option<String>,
    /// Whether this rename added `custom_name=yes`.
    marked: bool,
    changed: bool,
}

/// Write the country's new name, and add or take away its `custom_name=yes` mark.
fn plan_country(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    (name, value): (&str, Option<&str>),
    custom_name: bool,
) -> Result<Written, OpError> {
    let four = check_version(&s.doc).is_ok();
    let edit = plan.edit_country(&s.doc, country)?;
    let entity = edit.entity()?.clone();
    let node = entity
        .find(keys::NAME, &edit.buf)
        .ok_or_else(|| edit.parse_error(entity.span().start, "no name"))?;
    let old_value = edit.text(node.value_span()).to_owned();
    let literal = literal_key(node, &edit.buf);
    let write = match value {
        Some(value) => (value != old_value).then(|| (node.value_span(), value.into())),
        None => literal_name(edit, node, name),
    };
    let mut changed = write.is_some();
    if let Some((span, text)) = write {
        edit.replace_span(span, text);
    }
    let mark = entity.find(keys::CUSTOM_NAME, &edit.buf).map(Node::span);
    let marked = custom_name && mark.is_none();
    match (custom_name, mark) {
        (true, None) => mark_custom(edit, &entity, four)?,
        (false, Some(span)) => edit.bytes().remove_lines(span),
        _ => {}
    }
    changed |= marked || (!custom_name && mark.is_some());
    Ok(Written {
        old_value,
        old_literal: literal.map(|(_, key)| key),
        marked,
        changed,
    })
}

/// Add `custom_name=yes` where the game writes it: first in the country, after any
/// `save_on_death`, in a 4.x save, and after the adjective, else the name, in a 3.x one.
fn mark_custom(edit: &mut Edit, entity: &Node, four: bool) -> Result<(), OpError> {
    let src = &edit.buf;
    let at = if four {
        let first = entity
            .children()
            .iter()
            .find(|c| c.key_str(src) != Some(keys::SAVE_ON_DEATH))
            .ok_or_else(|| edit.parse_error(entity.span().start, "the country is empty"))?;
        if !edit.starts_line(first.span().start) {
            return Err(edit.parse_error(first.span().start, "a key shares its line"));
        }
        (edit.line_start(first.span().start), first.span().start)
    } else {
        let after = entity
            .find(keys::ADJECTIVE, src)
            .or_else(|| entity.find(keys::NAME, src))
            .ok_or_else(|| edit.parse_error(entity.span().start, "no name"))?;
        (edit.line_end(after.span().end), after.span().start)
    };
    let indent = edit.indent(at.1);
    edit.insert(at.0, emit::custom_name_line(&indent));
    Ok(())
}

/// What makes the name at `node` the literal `name`: its place and the text to write there;
/// `None` when it is that already.
pub(crate) fn literal_name(edit: &Edit, node: &Node, name: &str) -> Option<(Span, Vec<u8>)> {
    match literal_key(node, &edit.buf) {
        Some((_, key)) if key == name => None,
        Some((span, _)) => Some((span, quoted(name).into_bytes())),
        None => {
            let indent = edit.indent(node.span().start);
            Some((node.value_span(), emit::literal_name_value(&indent, name)))
        }
    }
}

/// The `key` of a `{ key="…" literal=yes }` name with no variables, and its span: the one
/// scalar a rename of such a name rewrites.
fn literal_key(name: &Node, src: &[u8]) -> Option<(Span, String)> {
    let literal = name.find(keys::LITERAL, src)?.scalar_str(src) == Some("yes");
    if !literal || name.find(keys::VARIABLES, src).is_some() {
        return None;
    }
    let key = name.find(keys::KEY, src)?;
    Some((key.scalar_span()?, key.text(src)?.into_owned()))
}

/// What the inverse names a country whose name the game generated: the stand-in the
/// projection reads, or its id when that cannot be written as a name.
fn stand_in(s: &Session, country: u32) -> String {
    s.graph
        .countries
        .iter()
        .find(|c| c.id == country)
        .map(|c| c.name_key.clone())
        .filter(|name| check_name(name).is_ok())
        .unwrap_or_else(|| format!("Empire {country}"))
}

/// Write `name` as the gamestate header's `name`, returning the name it held; `None` when
/// the header has none.
fn plan_header(plan: &mut Plan, doc: &Document, name: &str) -> Result<Option<String>, OpError> {
    let Some(section) = doc.index().section(keys::NAME) else {
        return Ok(None);
    };
    let edit = plan.edit_record(doc, Anchor::Original(section.stmt))?;
    let node = edit.entity()?;
    let span = node
        .scalar_span()
        .ok_or_else(|| edit.parse_error(node.span().start, "the header's name is a block"))?;
    let old = node.text(&edit.buf).unwrap_or_default().into_owned();
    if old != name {
        edit.replace_span(span, quoted(name));
    }
    Ok(Some(old))
}

/// Write `name` as the `name` in the save's `meta`, returning whether it changed. A `meta`
/// with no name is left as it is.
fn plan_meta(plan: &mut Plan, doc: &Document, name: &str) -> Result<bool, OpError> {
    let (root, mut out) = plan.edit_meta(doc)?;
    let Some(node) = root.find(keys::NAME, out.buf) else {
        return Ok(false);
    };
    let span = node
        .scalar_span()
        .ok_or_else(|| OpError::parse(ParseAt::Meta, node.span().start, "the name is a block"))?;
    if node.text(out.buf).as_deref() == Some(name) {
        return Ok(false);
    }
    out.replace_span(span, quoted(name));
    Ok(true)
}
