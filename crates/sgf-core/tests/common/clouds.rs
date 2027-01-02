//! The rows of a save's `ambient_object` table, which hold its nebula clouds.
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::ops::Range;

use super::line_diff::line_diff;

/// The table's rows in `text`, inside its braces; empty in a document without the table.
fn table(text: &str) -> Range<usize> {
    const OPEN: &str = "\nambient_object=\n{\n";
    let Some(at) = text.find(OPEN) else {
        return 0..0;
    };
    let start = at + OPEN.len();
    let end = text[start..].find("\n}\n").expect("the table's end") + start + 1;
    start..end
}

/// Each row of the table in `text` by its id, whole, the dead ones too.
fn rows(text: &str) -> Vec<(u32, &str)> {
    let rows = &text[table(text)];
    let mut starts = Vec::new();
    let mut at = 0;
    for line in rows.split_inclusive('\n') {
        let id = line
            .strip_prefix('\t')
            .and_then(|line| line.split_once('='));
        if let Some(id) = id.and_then(|(id, _)| id.parse().ok()) {
            starts.push((id, at));
        }
        at += line.len();
    }
    let ends = starts.iter().skip(1).map(|&(_, at)| at).chain([at]);
    let spans = starts.iter().zip(ends);
    spans.map(|(&(id, at), end)| (id, &rows[at..end])).collect()
}

/// The live rows of the table in `text`.
pub fn ambient_objects(text: &str) -> BTreeMap<u32, &str> {
    let live = |&(_, row): &(u32, &str)| !row.ends_with("=none\n");
    rows(text).into_iter().filter(live).collect()
}

/// The system a row's object stands in.
pub fn system_of(row: &str) -> u32 {
    let (_, origin) = row.rsplit_once("origin=").expect("an origin");
    let (id, _) = origin.split_once('\n').expect("the line's end");
    id.parse().expect("a system")
}

/// `text` without the rows `ids`.
fn without(text: &str, ids: &[u32]) -> String {
    let span = table(text);
    let kept = rows(text).into_iter().filter(|(id, _)| !ids.contains(id));
    let kept: String = kept.map(|(_, row)| row).collect();
    [&text[..span.start], &kept, &text[span.end..]].concat()
}

/// The line diff of `before` against `after`. An object only one of them holds is shown after
/// it, beside the one the other holds in the same system and without the dead row it leaves,
/// for a diff in the order of the ids pairs it with another system's.
pub fn diff_by_system(before: &str, after: &str) -> String {
    let (old, new) = (ambient_objects(before), ambient_objects(after));
    let mut moved: BTreeMap<u32, [Option<&str>; 2]> = BTreeMap::new();
    let mut ids = Vec::new();
    for (side, held, other) in [(0, &old, &new), (1, &new, &old)] {
        for (&id, &row) in held.iter().filter(|(id, _)| !other.contains_key(id)) {
            let taken = moved.entry(system_of(row)).or_default()[side].replace(row);
            assert!(taken.is_none(), "two objects of a system went or came");
            ids.push(id);
        }
    }
    let names = ("before", "after");
    if ids.is_empty() {
        return line_diff(before, after, names);
    }
    let mut out = line_diff(&without(before, &ids), &without(after, &ids), names);
    for (system, [old, new]) in moved {
        writeln!(out, "\nthe ambient object of system {system}").unwrap();
        out += &line_diff(old.unwrap_or(""), new.unwrap_or(""), names);
    }
    out
}
