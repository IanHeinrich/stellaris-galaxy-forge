//! The id lists a save entity holds, such as a planet's `moons = { 3 7 }`, and a system's
//! `planet=` lines: taking ids out, and putting them in where the game writes them.

use std::fmt::Display;

use crate::Span;
use crate::cst::Node;
use crate::emit::system::planet_lines;
use crate::emit::{Lines, inline};
use crate::format::save::write::place::{Place, find_at, insert_key};
use crate::keys;
use crate::ops::{Edit, ListBegun, OpError};

/// A list of ids or texts: the blocks it stands inside, where the game writes it there, and what it
/// becomes when its last id goes.
pub(crate) struct List {
    pub(super) within: &'static [&'static str],
    pub(super) place: Place,
    pub(super) emptied: Emptied,
}

/// What a list left with nothing in it becomes.
#[derive(Clone, Copy)]
pub(super) enum Emptied {
    Goes,
    Stays,
    /// It holds the null id.
    Nulled,
}

impl List {
    /// The game writes no empty one, so it goes with its last id.
    pub(crate) const fn goes(place: Place) -> Self {
        Self::new(place, Emptied::Goes)
    }

    /// It stays, empty.
    pub(crate) const fn stays(place: Place) -> Self {
        Self::new(place, Emptied::Stays)
    }

    /// It holds the null id once its last id goes.
    pub(crate) const fn nulled(place: Place) -> Self {
        Self::new(place, Emptied::Nulled)
    }

    const fn new(place: Place, emptied: Emptied) -> Self {
        Self {
            within: &[],
            place,
            emptied,
        }
    }

    /// The list in the block at the path `within`, not in the entity itself.
    pub(crate) const fn inside(self, within: &'static [&'static str]) -> Self {
        Self { within, ..self }
    }

    /// The list's block in what `edit` holds, when it has one.
    pub(crate) fn find<'e>(&self, edit: &'e Edit) -> Result<Option<&'e Node>, OpError> {
        let within = find_at(edit, self.within)?;
        Ok(within.and_then(|block| block.find(self.place.key, &edit.buf)))
    }
}

/// The ids the list block holds, with their spans.
pub(crate) fn items(edit: &Edit, block: &Node) -> Vec<(u32, Span)> {
    block
        .children()
        .iter()
        .filter(|item| item.key.is_none())
        .filter_map(|item| Some((item.scalar_str(&edit.buf)?.parse().ok()?, item.span())))
        .collect()
}

/// The ids the entity's `list` holds; none when it has no such list.
pub(crate) fn held(edit: &Edit, list: &List) -> Result<Vec<u32>, OpError> {
    let ids = list.find(edit)?.map(|block| items(edit, block));
    Ok(ids.into_iter().flatten().map(|(id, _)| id).collect())
}

/// Those of `ids` the entity's `list` does not hold.
pub(crate) fn missing(edit: &Edit, list: &List, ids: &[u32]) -> Result<Vec<u32>, OpError> {
    let held = held(edit, list)?;
    Ok(ids
        .iter()
        .copied()
        .filter(|id| !held.contains(id))
        .collect())
}

/// Take `ids` out of the entity's `list`, which may be missing. Returns how many items went.
pub(crate) fn unlist(edit: &mut Edit, list: &List, ids: &[u32]) -> Result<usize, OpError> {
    match list.find(edit)?.cloned() {
        Some(block) => Ok(unlist_in(edit, &block, list, ids)),
        None => Ok(0),
    }
}

/// [`unlist`] for one `block` of a `list` the entity holds several of, eating the blanks after each
/// id. A list earlier writers of the plan took the rest of is emptied with them.
pub(crate) fn unlist_in(edit: &mut Edit, block: &Node, list: &List, ids: &[u32]) -> usize {
    let listed: Vec<Span> = items(edit, block)
        .into_iter()
        .filter(|&(id, span)| ids.contains(&id) && !edit.taken(span))
        .map(|(_, span)| span)
        .collect();
    let Some(&first) = listed.first() else {
        return 0;
    };
    let all = listed.len() == block.children().len();
    let mut gone = listed.as_slice();
    match list.emptied {
        Emptied::Goes if edit.empties(block, &listed) => {
            edit.bytes().remove_statement(block.span());
            return listed.len();
        }
        Emptied::Nulled if all => {
            edit.replace_span(first, crate::NULL_ID.to_string());
            gone = &listed[1..];
        }
        _ => {}
    }
    for &item in gone {
        let end = item.end
            + edit.buf[item.end..]
                .iter()
                .take_while(|&&b| b == b' ' || b == b'\t')
                .count();
        edit.replace_span(Span::new(item.start, end), Vec::new());
    }
    listed.len()
}

/// Put `ids` last in the entity's `list`, writing it where the game does when the entity has none.
pub(crate) fn append(edit: &mut Edit, list: &List, ids: &[u32]) -> Result<(), OpError> {
    if ids.is_empty() {
        return Ok(());
    }
    match last_item(edit, list)? {
        Some(last) => {
            let items: String = ids.iter().map(|id| format!(" {id}")).collect();
            edit.insert(last.end, items.into_bytes());
            Ok(())
        }
        None => write_whole(edit, list, statement, |items| items.extend(texts(ids))),
    }
}

/// Put `ids` in the entity's `list`, which the game keeps in ascending order: see [`append`].
pub(crate) fn insert_sorted(edit: &mut Edit, list: &List, ids: &[u32]) -> Result<(), OpError> {
    if ids.is_empty() {
        return Ok(());
    }
    if last_item(edit, list)?.is_none() {
        return write_whole(edit, list, statement, |items| {
            items.extend(texts(ids));
            items.sort_by_key(|id| id.parse::<u32>().ok());
        });
    }
    let held = list.find(edit)?.map(|block| items(edit, block));
    let held = held.unwrap_or_default();
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    let mut last = Vec::new();
    for id in ids {
        match held.iter().find(|&&(item, _)| item > id) {
            Some((_, next)) => edit.insert(next.start, format!("{id} ").into_bytes()),
            None => last.push(id),
        }
    }
    append(edit, list, &last)
}

/// The last thing the entity's `list` holds; none for a list that is empty or missing.
fn last_item(edit: &Edit, list: &List) -> Result<Option<Span>, OpError> {
    let Some(block) = list.find(edit)? else {
        return Ok(None);
    };
    if block.scalar_span().is_some() {
        let reason = format!("{} is not a block", list.place.key);
        return Err(edit.parse_error(block.span().start, reason));
    }
    Ok(block.children().last().map(Node::span))
}

fn texts(ids: &[u32]) -> impl Iterator<Item = String> {
    ids.iter().map(u32::to_string)
}

/// Write the entity's `list` whole, as `statement` lays its items out, with what `change` makes of
/// those an earlier call wrote it with. The entity as read shows none of them, so the list is
/// written again over that call's rather than a second time.
pub(super) fn write_whole(
    edit: &mut Edit,
    list: &List,
    statement: fn(&[u8], &str, &[String]) -> String,
    change: impl FnOnce(&mut Vec<String>),
) -> Result<(), OpError> {
    let key = list.place.key;
    let same = |begun: &ListBegun| begun.within == list.within && begun.key == key;
    let earlier = edit.begun.iter().position(same);
    let mut items = earlier.map_or_else(Vec::new, |i| edit.begun[i].items.clone());
    change(&mut items);
    let splice = edit.splices.len();
    match list.find(edit)?.map(Node::span) {
        Some(span) => {
            let text = statement(&edit.indent(span.start), key, &items);
            edit.bytes().replace_statement(span, &text);
        }
        None => insert_key(edit, list.within, &list.place, |indent| {
            statement(indent, key, &items)
        })?,
    }
    match earlier {
        Some(i) => {
            edit.splices.swap(edit.begun[i].splice, splice);
            edit.splices.truncate(splice);
            edit.begun[i].items = items;
        }
        None => edit.begun.push(ListBegun {
            within: list.within,
            key,
            splice,
            items,
        }),
    }
    Ok(())
}

/// A list `key` of `ids`, as a statement whose first line takes `indent` from the line it
/// is written on.
pub(crate) fn statement<T: Display>(indent: &[u8], key: &str, ids: &[T]) -> String {
    let mut w = Lines::new(indent);
    w.list(0, key, ids);
    inline(indent, &w.into_bytes())
}

/// The `key` statements of `block` whose id, as `id_of` reads it, is one of `ids`.
pub(crate) fn statements_naming(
    block: &Node,
    src: &[u8],
    key: &str,
    ids: &[u32],
    id_of: impl Fn(&Node, &[u8]) -> Option<u32>,
) -> Vec<Span> {
    block
        .find_all(key, src)
        .filter(|statement| id_of(statement, src).is_some_and(|id| ids.contains(&id)))
        .map(Node::span)
        .collect()
}

/// Take out each `key` statement of `block` whose id, as `id_of` reads it, is one of `ids`.
pub(crate) fn drop_statements_naming(
    edit: &mut Edit,
    block: &Node,
    key: &str,
    ids: &[u32],
    id_of: impl Fn(&Node, &[u8]) -> Option<u32>,
) {
    for span in statements_naming(block, &edit.buf, key, ids, id_of) {
        edit.bytes().remove_statement(span);
    }
}

/// The id a statement such as `leader=12` holds.
pub(crate) fn own_id(statement: &Node, src: &[u8]) -> Option<u32> {
    statement.scalar_str(src)?.parse().ok()
}

pub(crate) fn unlist_planets(edit: &mut Edit, ids: &[u32]) -> Result<(), OpError> {
    let spans = statements_naming(edit.entity()?, &edit.buf, keys::PLANET, ids, own_id);
    for span in spans {
        edit.require_alone_on_line(span, "a planet statement")?;
        edit.bytes().remove_lines(span);
    }
    Ok(())
}

/// Write a `planet=` line per id after the system's last, in its indentation.
pub(crate) fn list_planets(edit: &mut Edit, ids: &[u32]) -> Result<(), OpError> {
    let last = edit
        .entity()?
        .find_all(keys::PLANET, &edit.buf)
        .last()
        .map(Node::span)
        .ok_or_else(|| edit.parse_error(0, "the system lists no bodies"))?;
    edit.require_alone_on_line(last, "a planet statement")?;
    let indent = edit.indent(last.start);
    edit.insert(edit.line_end(last.end), planet_lines(&indent, ids));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{append, insert_sorted};
    use crate::format::save::write::{lists, text_list};
    use crate::ops::{Edit, Plan};
    use crate::session::Session;

    const SAMPLE: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/4.5-day-one.sav"
    );

    fn written(edit: &Edit) -> Vec<&str> {
        let texts = edit.splices.iter().map(|(_, text)| text);
        texts
            .map(|text| std::str::from_utf8(text).unwrap())
            .collect()
    }

    /// Planet 1 lists no moons and system 1 no colonies.
    #[test]
    fn a_list_written_an_id_at_a_time_is_written_once() {
        let session = Session::open(SAMPLE).expect("the sample");
        let doc = &session.doc;
        let mut plan = Plan::new();

        let edit = plan.edit(doc, 1).expect("the system");
        for id in [9, 7, 8] {
            append(edit, &lists::system::COLONIES, &[id]).unwrap();
            append(edit, &lists::system::FLEET_PRESENCE, &[id]).unwrap();
        }
        let list = |key: &str| format!("\t\t{key}=\n\t\t{{\n\t\t\t9 7 8 \n\t\t}}\n");
        assert_eq!(written(edit), [list("colonies"), list("fleet_presence")]);

        let edit = plan.edit_planet(doc, 1, 169).expect("the planet");
        for id in [9, 7, 8] {
            insert_sorted(edit, &lists::planet::MOONS, &[id]).unwrap();
        }
        let moons = "\t\t\tmoons=\n\t\t\t{\n\t\t\t\t7 8 9 \n\t\t\t}\n";
        assert_eq!(written(edit), [moons]);
    }

    #[test]
    fn a_list_of_texts_written_over_twice_is_written_once() {
        let session = Session::open(SAMPLE).expect("the sample");
        let mut plan = Plan::new();
        let edit = plan.edit_country(&session.doc, 0).expect("the country");
        for texts in [vec!["a".to_owned()], vec!["b".to_owned(), "c".to_owned()]] {
            text_list::write(edit, &lists::country::CIVICS, &texts).unwrap();
        }
        let list = "\t\t\tcivics=\n\t\t\t{\n\t\t\t\t\"b\"\n\t\t\t\t\"c\"\n\t\t\t}\n";
        assert_eq!(written(edit), [list, ""]);
    }
}
