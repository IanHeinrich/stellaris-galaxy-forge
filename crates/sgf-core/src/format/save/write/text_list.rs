//! The texts a save entity holds a line each, such as an empire's `civics = { "a" "b" }` or a
//! leader's `traits="a"` lines: reading them, taking one out, and writing another after the last.

use crate::cst::Node;
use crate::emit::{Lines, inline, quoted};
use crate::format::save::read::government::{Held, items, lines};
use crate::format::save::write::id_list::{Emptied, List, write_whole};
use crate::format::save::write::place::{Place, find_at, insert_key};
use crate::ops::{Edit, OpError};

/// The `key` lines of the block at `path` below the entity (the entity itself for none), in file
/// order; none where the entity has no such block.
pub(crate) fn read(edit: &Edit, path: &[&str], key: &str) -> Result<Vec<Held>, OpError> {
    let block = find_at(edit, path)?;
    Ok(block.map_or_else(Vec::new, |block| lines(block, key, &edit.buf)))
}

/// Take every one of those lines naming `text` out, and return whether there was one.
pub(crate) fn take(edit: &mut Edit, path: &[&str], key: &str, text: &str) -> Result<bool, OpError> {
    let mut held = read(edit, path, key)?;
    held.retain(|each| each.key == text);
    for each in &held {
        edit.bytes().remove_statement(each.statement);
    }
    Ok(!held.is_empty())
}

/// Write a statement `place.key`, as `text` gives it for an indentation, after the last the block
/// at `path` holds, or where `place` says when it holds none.
pub(crate) fn append_statement(
    edit: &mut Edit,
    path: &[&str],
    place: &Place,
    text: impl FnOnce(&[u8]) -> String,
) -> Result<(), OpError> {
    let block = find_at(edit, path)?;
    let last = block.and_then(|block| block.find_all(place.key, &edit.buf).last());
    match last.map(Node::span) {
        Some(last) => {
            let text = text(&edit.indent(last.start));
            edit.bytes().insert_after(last.end, &text);
            Ok(())
        }
        None => insert_key(edit, path, place, text),
    }
}

/// The texts the entity's `list` holds, in file order; none when it has no such list.
pub(crate) fn listed(edit: &Edit, list: &List) -> Result<Vec<Held>, OpError> {
    let block = list.find(edit)?;
    Ok(block.map_or_else(Vec::new, |block| items(block, &edit.buf)))
}

/// Take every `text` out of the entity's `list`, and return whether it held one.
pub(crate) fn unlist(edit: &mut Edit, list: &List, text: &str) -> Result<bool, OpError> {
    let mut held = listed(edit, list)?;
    held.retain(|item| item.key == text);
    let whole = list
        .find(edit)?
        .filter(|block| held.len() == block.children().len())
        .map(Node::span);
    match (whole, list.emptied) {
        _ if held.is_empty() => return Ok(false),
        (Some(whole), Emptied::Goes) => edit.bytes().remove_statement(whole),
        _ => {
            for item in held {
                edit.bytes().remove_statement(item.statement);
            }
        }
    }
    Ok(true)
}

/// Put `text` last in the entity's `list`, writing it where the game does when the entity has none.
pub(crate) fn append(edit: &mut Edit, list: &List, text: &str) -> Result<(), OpError> {
    match listed(edit, list)?.last() {
        Some(last) => {
            let text = quoted(text);
            edit.bytes().insert_after(last.statement.end, &text);
            Ok(())
        }
        None => write_whole(edit, list, statement, |items| items.push(text.to_owned())),
    }
}

/// Make the entity's `list` hold `texts` alone, writing it where the game does when the entity has
/// none.
pub(crate) fn write(edit: &mut Edit, list: &List, texts: &[String]) -> Result<(), OpError> {
    write_whole(edit, list, statement, |items| *items = texts.to_vec())
}

/// A list `key` of `texts`, as a statement whose first line takes `indent` from the line it is
/// written on.
fn statement(indent: &[u8], key: &str, texts: &[String]) -> String {
    let mut w = Lines::new(indent);
    w.open(0, key);
    for text in texts {
        w.line(1, &quoted(text));
    }
    w.close(0);
    inline(indent, &w.into_bytes())
}
