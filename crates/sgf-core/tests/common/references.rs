//! Breaking one link of the 4.5 sample and reading what the reference check says of it.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use sgf_core::Span;
use sgf_core::document::Document;
use sgf_core::message::{Message, MessageArg};
use sgf_core::scan::{self, Value};
use sgf_core::session::Session;
use sgf_core::validate::{self, Issue, IssueCode, Severity, references};
use sgf_core::views::DocumentKind;

use super::{gone, leftovers};

pub const BROKEN: IssueCode = IssueCode::ReferenceBroken;
pub const MISMATCH: IssueCode = IssueCode::ReferenceMismatch;

pub fn check(bytes: &[u8]) -> Vec<Issue> {
    let index = scan::scan(bytes).expect("scan");
    references::check(bytes, &index).expect("check")
}

pub fn current(doc: &Document) -> Vec<u8> {
    doc.pieces().collect::<Vec<_>>().concat()
}

/// Each finding as its code, its English message and its systems.
pub fn described(issues: &[Issue]) -> Vec<(IssueCode, String, Vec<u32>)> {
    issues
        .iter()
        .map(|issue| (issue.code, issue.message.to_string(), issue.systems.clone()))
        .collect()
}

/// The findings `doc` has that the 4.5 sample as opened does not.
pub fn added(doc: &Document) -> Vec<(IssueCode, String, Vec<u32>)> {
    static OPENED: OnceLock<Vec<Issue>> = OnceLock::new();
    let before = OPENED.get_or_init(|| check(super::load_4_5().original()));
    let after = check(&current(doc));
    described(
        &after
            .into_iter()
            .filter(|issue| !before.contains(issue))
            .collect::<Vec<_>>(),
    )
}

/// The findings a save's edits leave that it did not have when it was opened, less the notes
/// on what an op leaves to the game: what would stop its next save, and what is left naming a
/// row that is gone at a place the table of links says no edit leaves one.
pub fn introduced(session: &Session) -> Vec<(IssueCode, String, Vec<u32>)> {
    if session.kind() != DocumentKind::Save {
        return Vec::new();
    }
    let edited = current(session.doc());
    let index = scan::scan(&edited).expect("scan");
    let original = session.doc().original();
    let opened = (original, session.doc().index());
    let left = leftovers::introduced(opened, (&edited, &index), &placed(session));
    let taken = gone::left(opened, (&edited, &index));
    let left = (left.into_iter().chain(taken)).map(|what| (MISMATCH, what, Vec::new()));
    let mut after = references::check(&edited, &index).expect("check");
    after.retain(|issue| issue.severity != Severity::Info);
    if after.is_empty() {
        return left.collect();
    }
    let mut found = described(&validate::added(&check(original), after));
    found.extend(left);
    found
}

/// The megastructures the save's edits put somewhere by themselves, added or moved.
fn placed(session: &Session) -> BTreeSet<u32> {
    fn read(message: &Message, placed: &mut BTreeSet<u32>) {
        if ["ops.added_megastructure", "ops.moved_megastructure"].contains(&message.key.as_str())
            && let Some(MessageArg::Text(id)) = message.args.get("id")
        {
            placed.extend(id.parse::<u32>());
        }
        if let Some(MessageArg::Message(edit)) = message.args.get("edit") {
            read(edit, placed);
        }
    }
    let mut placed = BTreeSet::new();
    for entry in session.history().undo {
        read(&entry.description, &mut placed);
    }
    placed
}

/// The save's edits left every link between its parts standing.
#[track_caller]
pub fn assert_consistent(session: &Session, label: &str) {
    let found = introduced(session);
    assert!(found.is_empty(), "{label}: broken links: {found:#?}");
}

/// The statement of entity `id` of the top-level section `section`, or of `inner` inside
/// it.
pub fn entity(doc: &Document, section: &str, inner: Option<&str>, id: u64) -> Span {
    let Some(inner) = inner else {
        return doc.index().entity(section, id).expect("the entity").stmt;
    };
    let Value::Block { open, close } = doc.index().section(section).expect("section").value else {
        panic!("{section} is no block");
    };
    let index = scan::scan_range(doc.original(), open + 1..close).expect("scan");
    index.entity(inner, id).expect("the entity").stmt
}

pub fn section(doc: &Document, key: &str) -> Span {
    doc.index().section(key).expect("section").stmt
}

/// Replace the one `from` in the bytes standing for `span` with `to`.
pub fn patch(doc: &mut Document, span: Span, from: &str, to: &str) {
    let text = String::from_utf8(doc.current(span).expect("bytes").to_vec()).expect("utf-8");
    assert_eq!(text.matches(from).count(), 1, "{from:?} once");
    doc.replace(span, text.replacen(from, to, 1).into_bytes())
        .expect("replace");
}

pub fn finding(code: IssueCode, message: &str, systems: &[u32]) -> (IssueCode, String, Vec<u32>) {
    (code, message.to_owned(), systems.to_vec())
}

/// Leave system `id` as a removed one: its entry and its planets' as tombstones, and no
/// cluster listing it. Everything else that stood in it is left live.
pub fn tombstone(doc: &mut Document, id: u64) {
    let system = entity(doc, "galactic_object", None, id);
    let text = String::from_utf8(system.slice(doc.original()).to_vec()).expect("utf-8");
    for line in text.lines() {
        if let Some(planet) = line.strip_prefix("\t\tplanet=") {
            let span = entity(
                doc,
                "planets",
                Some("planet"),
                planet.parse().expect("an id"),
            );
            doc.replace(span, format!("{planet}=none").into_bytes())
                .expect("replace");
        }
    }
    doc.replace(system, format!("{id}=none").into_bytes())
        .expect("replace");
    let clusters = section(doc, "clusters");
    let text = String::from_utf8(clusters.slice(doc.original()).to_vec()).expect("utf-8");
    let unlisted = text
        .replace(&format!(" {id} "), " ")
        .replace(&format!("\t{id} "), "\t");
    doc.replace(clusters, unlisted.into_bytes())
        .expect("replace");
}

/// The messages of the findings `doc` gains that carry `code`.
pub fn coded(doc: &Document, code: IssueCode) -> Vec<String> {
    let mut found = added(doc);
    found.retain(|(found, _, _)| *found == code);
    found.into_iter().map(|(_, message, _)| message).collect()
}
