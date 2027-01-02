//! An empire's name: `country.<id>.name` with the `custom_name=yes` mark that keeps the
//! game from generating a new one, and for the player's empire the gamestate header's
//! `name` and the `name` in the save's `meta`, which the load screen lists the save under.

use crate::Span;
use crate::cst::Node;
use crate::document::Document;
use crate::emit;
use crate::emit::quoted;
use crate::format::save::check_version;
use crate::format::save::write::empires::flag_colors::{Unreadable, for_player_meta};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{check_name, named_country};
use crate::ops::{BufEdit, Edit, OpError, Plan};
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
) -> Result<Message, OpError> {
    check_name(name)?;
    let mut changed = plan_country(plan, s, country, name)?;
    if s.graph.player_country == Some(country) {
        changed |= plan_header(plan, &s.doc, name)?;
    }
    changed |= for_player_meta(plan, s, country, |root, out| write_meta(root, out, name))?;
    if !changed {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.empire_name")
                .arg("country", named_country(&s.graph, country)),
        ));
    }
    Ok(Message::new("ops.renamed")
        .arg("old", named_country(&s.graph, country))
        .arg("new", name))
}

/// Write the country's new name with its `custom_name=yes` mark. Whether either changed.
fn plan_country(plan: &mut Plan, s: &Session, country: u32, name: &str) -> Result<bool, OpError> {
    let four = check_version(&s.doc).is_ok();
    let edit = plan.edit_country(&s.doc, country)?;
    let entity = edit.entity()?.clone();
    let node = entity
        .find(keys::NAME, &edit.buf)
        .ok_or_else(|| edit.parse_error(entity.span().start, "no name"))?;
    let write = literal_name(edit, node, name);
    let renamed = write.is_some();
    if let Some((span, text)) = write {
        edit.replace_span(span, text);
    }
    let marked = entity.find(keys::CUSTOM_NAME, &edit.buf).is_some();
    if !marked {
        mark_custom(edit, &entity, four)?;
    }
    Ok(renamed || !marked)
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

/// Write `name` as the gamestate header's `name`, returning whether it changed. A save
/// whose header has no name is left as it is.
fn plan_header(plan: &mut Plan, doc: &Document, name: &str) -> Result<bool, OpError> {
    let Some(section) = doc.index().section(keys::NAME) else {
        return Ok(false);
    };
    let edit = plan.edit_record(doc, Anchor::Original(section.stmt))?;
    let node = edit.entity()?;
    let span = node
        .scalar_span()
        .ok_or_else(|| edit.parse_error(node.span().start, "the header's name is a block"))?;
    if node.text(&edit.buf).as_deref() == Some(name) {
        return Ok(false);
    }
    edit.replace_span(span, quoted(name));
    Ok(true)
}

/// Write `name` as the `name` in the save's `meta`, returning whether it changed. A `meta`
/// with no name is left as it is.
fn write_meta(root: &Node, out: &mut BufEdit, name: &str) -> Result<bool, Unreadable> {
    let Some(node) = root.find(keys::NAME, out.buf) else {
        return Ok(false);
    };
    let span = node
        .scalar_span()
        .ok_or_else(|| (node.span().start, "the name is a block".to_owned()))?;
    if node.text(out.buf).as_deref() == Some(name) {
        return Ok(false);
    }
    out.replace_span(span, quoted(name));
    Ok(true)
}
