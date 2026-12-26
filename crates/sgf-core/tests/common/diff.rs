//! The report the op tests snapshot, and the round trips they assert.
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::ops::Range;

use sgf_core::document::Document;

use sgf_core::ops::{NewSystem, Op};
use sgf_core::projections::galaxy::GalaxyGraph;
use sgf_core::scan::Index;
use sgf_core::session::{OpResult, Session};
use sgf_core::validate::IssueCode;
use sgf_core::views::{DocumentKind, GalaxyView};
use similar::{Algorithm, ChangeTag, TextDiff};

use super::fixture::from_scenario_text;
use super::line_diff::{line_diff, middle, renumbered};
use super::references::assert_consistent;
use super::{current, holds, issues_at_open, reprojected};

/// Description, the systems the op touched, the issues that name one of those systems or the
/// galaxy as a whole and were not there, word for word, when the document opened, and the
/// unified diff (3 lines of context).
pub fn report(session: &Session, result: &OpResult) -> String {
    let mut out = report_head(session, result);
    write!(out, "{}", unified_diff(session, None)).unwrap();
    write!(out, "{}", meta_diff(session)).unwrap();
    out
}

/// What [`report`] says before its diffs.
fn report_head(session: &Session, result: &OpResult) -> String {
    let at_open: BTreeSet<(IssueCode, Vec<u32>, String)> = issues_at_open(session)
        .into_iter()
        .map(|issue| (issue.code, issue.systems, issue.message.to_string()))
        .collect();
    let mut out = String::new();
    writeln!(out, "{}", result.entry.description).unwrap();
    writeln!(out, "touched: {:?}", result.touched).unwrap();
    let mut others = 0;
    for issue in &result.issues {
        let about_the_galaxy = issue.systems.is_empty();
        if !about_the_galaxy && !issue.systems.iter().any(|id| result.touched.contains(id)) {
            others += 1;
        } else if !at_open.contains(&(issue.code, issue.systems.clone(), issue.message.to_string()))
        {
            writeln!(out, "{} {}: {}", issue.severity, issue.code, issue.message).unwrap();
        }
    }
    if others > 0 {
        writeln!(out, "… and {others} other issues").unwrap();
    }
    out
}

/// Description and the unified diff, for the ops whose subject is the text they write rather
/// than the systems they touch.
pub fn plain_report(session: &Session, result: &OpResult) -> String {
    let mut out = String::new();
    writeln!(out, "{}", result.entry.description).unwrap();
    write!(out, "{}", unified_diff(session, None)).unwrap();
    write!(out, "{}", meta_diff(session)).unwrap();
    out
}

/// The save's `meta` as a unified diff against the one it was opened with, led by a blank
/// line like the gamestate's; empty while `meta` stands as opened.
pub fn meta_diff(session: &Session) -> String {
    let before = String::from_utf8_lossy(session.doc().original_meta()).into_owned();
    let after = String::from_utf8_lossy(session.doc().meta()).into_owned();
    if before == after {
        return String::new();
    }
    let diff = TextDiff::from_lines(&before, &after);
    format!(
        "\n{}",
        diff.unified_diff().context_radius(3).header("meta", "meta")
    )
}

/// Apply `op` and describe it: its description, the renumbering it made if any, and the unified
/// diff it wrote against the bytes it found.
pub fn step_report(session: &mut Session, op: Op) -> String {
    let before = String::from_utf8_lossy(&current(session)).into_owned();
    let result = session.apply(op).expect("apply");
    let after = String::from_utf8_lossy(&current(session)).into_owned();
    let mut out = String::new();
    writeln!(out, "{}", result.entry.description).unwrap();
    if !result.renumbered.is_empty() {
        writeln!(out, "renumbered: {:?}", result.renumbered).unwrap();
    }
    write!(out, "{}", line_diff(&before, &after, ("before", "after"))).unwrap();
    out
}

/// The session's edits as a unified diff against the document as it was opened, cut to
/// its first `cap` lines and a count of the rest when a cap is given.
pub fn unified_diff(session: &Session, cap: Option<usize>) -> String {
    let original = String::from_utf8_lossy(session.doc().original()).into_owned();
    let edited = String::from_utf8_lossy(&current(session)).into_owned();
    let header = match session.kind() {
        DocumentKind::Save => "gamestate",
        DocumentKind::Scenario => "scenario",
    };
    let full = line_diff(&original, &edited, (header, header));
    let lines: Vec<&str> = full.lines().collect();
    match cap {
        Some(cap) if lines.len() > cap => format!(
            "\n{}\n… {} more lines",
            lines[..cap].join("\n"),
            lines.len() - cap
        ),
        _ => format!("\n{full}"),
    }
}

/// Snapshot the [`report`] of `op` applied to `session`.
#[track_caller]
pub fn snapshot(name: &str, mut session: Session, op: Op) {
    let result = session.apply(op).expect("apply");
    super::snapshot(name, &report(&session, &result));
}

/// Snapshot the [`plain_report`] of `op` applied to `session`.
#[track_caller]
pub fn plain_snapshot(name: &str, mut session: Session, op: Op) {
    let result = session.apply(op).expect("apply");
    super::snapshot(name, &plain_report(&session, &result));
}

/// [`consistent_step`] `op` on `session`, and snapshot its [`plain_report`], which diffs
/// against the document as opened.
#[track_caller]
pub fn snapshot_step(session: &mut Session, name: &str, op: Op) -> OpResult {
    let result = consistent_step(session, name, op);
    super::snapshot(name, &plain_report(session, &result));
    result
}

/// Apply `op` to the document as it was opened, undo it, redo it and undo it again: see
/// [`round_trip_step`]. The second undo too puts back the bytes and the galaxy the
/// session was opened with, and leaves nothing in the overlay.
pub fn round_trip(mut session: Session, op: Op) {
    assert!(
        holds(&session, session.doc().original()),
        "a round trip starts from the document as it was opened"
    );
    let opened = GalaxyView::from(session.graph());
    let label = format!("{op:?}");

    round_trip_step(&mut session, &label, op);

    session.undo().expect("undo again").expect("an op to undo");
    assert!(
        holds(&session, session.doc().original()),
        "{label}: the second undo drifted"
    );
    assert_eq!(
        GalaxyView::from(session.graph()),
        opened,
        "{label}: the second undo left a different galaxy"
    );
    assert!(
        !session.doc().is_dirty(),
        "{label}: undo left slots in the overlay"
    );
}

/// [`round_trip_step`] `op` on `session`, which leaves every link between the parts of the
/// save standing. The tests of the ops that write, take or move whole entries use it; reading
/// every link costs too much to do it after every op of the suite.
#[track_caller]
pub fn consistent_step(session: &mut Session, label: &str, op: Op) -> OpResult {
    let result = round_trip_step(session, label, op);
    assert_consistent(session, label);
    result
}

/// Apply `op` to the session as it stands, undo it and redo it, and leave it applied.
/// The op sent through JSON writes the same on a copy of the session (see
/// [`assert_replays`]), undo puts back the bytes and the galaxy from before, redo writes
/// what apply wrote, each moves one entry between the history's stacks, and after every
/// step the session agrees with a fresh open of its bytes (see [`assert_fresh`]). Returns
/// what the apply returned.
pub fn round_trip_step(session: &mut Session, label: &str, op: Op) -> OpResult {
    let before = current(session);
    let before_meta = session.doc().meta().to_vec();
    let before_graph = session.graph().clone();
    let before_view = GalaxyView::from(session.graph());
    let done = session.history().undo.len();
    // The clone carries the install context the op reads; a journal would have to record it.
    let replica = session.clone();
    let sent = serde_json::to_string(&op).unwrap_or_else(|e| panic!("{label}: serialise: {e}"));
    // JSON writes a non-finite float as null and cannot read it back. The op ignores its
    // spec's position, and the reroll test sends NaN and infinity there to prove it.
    let replays = !matches!(&op, Op::ReplaceSystemFromSpec { spec, .. }
        if !(spec.x.is_finite() && spec.y.is_finite()));

    let applied = session.apply(op).unwrap_or_else(|e| panic!("{label}: {e}"));
    let edited = current(session);
    let edited_meta = session.doc().meta().to_vec();
    assert!(
        edited != before || edited_meta != before_meta,
        "{label}: the op changed nothing"
    );
    if replays {
        assert_replays(replica, label, &sent, &edited, &edited_meta);
    }
    assert!(
        session.is_dirty(),
        "{label}: an edit leaves the session dirty"
    );
    assert_history(session, label, done + 1, 0);
    assert_fresh(session, label);
    let edited_graph = session.graph().clone();

    let undone = session.undo().expect("undo").expect("an op to undo");
    assert_eq!(undone.entry.description, applied.entry.description);
    assert!(
        holds(session, &before),
        "{label}: undo is not byte-identical"
    );
    assert_eq!(
        session.doc().meta(),
        before_meta,
        "{label}: undo left a different meta"
    );
    assert_eq!(
        GalaxyView::from(session.graph()),
        before_view,
        "{label}: undo left a different galaxy"
    );
    assert_history(session, label, done, 1);
    let undone_label = format!("{label} undone");
    match session.kind() {
        DocumentKind::Save => assert_same_galaxy(session.graph(), &before_graph, &undone_label),
        DocumentKind::Scenario => assert_fresh(session, &undone_label),
    }

    let redone = session.redo().expect("redo").expect("an op to redo");
    assert_eq!(redone.entry.description, applied.entry.description);
    assert!(
        holds(session, &edited),
        "{label}: redo wrote different bytes"
    );
    assert_eq!(
        session.doc().meta(),
        edited_meta,
        "{label}: redo wrote a different meta"
    );
    assert_history(session, label, done + 1, 0);
    assert!(session.redo().expect("redo").is_none());
    let redone_label = format!("{label} redone");
    match session.kind() {
        DocumentKind::Save => assert_same_galaxy(session.graph(), &edited_graph, &redone_label),
        DocumentKind::Scenario => assert_fresh(session, &redone_label),
    }
    applied
}

/// The op read back from `sent`, its JSON, equals the op sent, and applied to `replica`, the
/// session as it stood before, writes `edited` and `edited_meta` again.
fn assert_replays(
    mut replica: Session,
    label: &str,
    sent: &str,
    edited: &[u8],
    edited_meta: &[u8],
) {
    let op: Op = serde_json::from_str(sent).unwrap_or_else(|e| panic!("{label}: read back: {e}"));
    assert_eq!(
        serde_json::to_string(&op).expect("serialise again"),
        sent,
        "{label}: the op changed through JSON"
    );
    replica
        .apply(op)
        .unwrap_or_else(|e| panic!("{label}: replay: {e}"));
    assert!(
        holds(&replica, edited),
        "{label}: the replay wrote different bytes"
    );
    assert_eq!(
        replica.doc().meta(),
        edited_meta,
        "{label}: the replay wrote a different meta"
    );
}

fn assert_history(session: &Session, label: &str, undo: usize, redo: usize) {
    let history = session.history();
    assert_eq!(
        (history.undo.len(), history.redo.len()),
        (undo, redo),
        "{label}: undo and redo stacks"
    );
}

/// The session's galaxy is the one a fresh open of its bytes projects. A scenario's index
/// must agree too: what it lists, and the bytes the same follow-up edit writes on both.
pub fn assert_fresh(session: &Session, step: &str) {
    match session.kind() {
        DocumentKind::Save => {
            // Bytes read afresh hold no system an op added: that is the session's to know.
            let mut graph = session.graph().clone();
            graph.systems.values_mut().for_each(|s| s.added = false);
            assert_same_galaxy(&graph, &reprojected(session), step);
        }
        DocumentKind::Scenario => {
            let fresh = from_scenario_text(current(session));
            assert_same_galaxy(session.graph(), fresh.graph(), step);
            assert_eq!(index_view(session), index_view(&fresh), "{step}: index");
            let edited =
                Session::from_document(None, session.doc().clone()).expect("project the doc");
            assert_eq!(
                String::from_utf8_lossy(&probed(edited, probe(session))),
                String::from_utf8_lossy(&probed(fresh, probe(session))),
                "{step}: a follow-up edit"
            );
        }
    }
}

/// What a galaxy says beyond [`COMPARED`]: `baseline_component` and `baseline_components` count
/// the components of the file each was opened from, and the systems' owners are what `owners`
/// resolves to.
const NOT_COMPARED: [&str; 3] = ["baseline_component", "baseline_components", "owners"];

/// Every field [`assert_same_galaxy`] compares.
const COMPARED: [&str; 18] = [
    "bypasses",
    "core_radius",
    "countries",
    "galaxy_radius",
    "global_flags",
    "header",
    "kaleidoscope",
    "kind",
    "lgate",
    "nebulae",
    "order",
    "player_countries",
    "player_country",
    "settings",
    "setup",
    "systems",
    "waylines",
    "waystations",
];

fn assert_same_galaxy(now: &GalaxyGraph, then: &GalaxyGraph, step: &str) {
    // A line of the header is where it stood in the file as opened.
    let header = |graph: &GalaxyGraph| -> Vec<(String, String)> {
        let fields = graph.header.iter();
        fields.map(|f| (f.key.clone(), f.value.clone())).collect()
    };
    assert_eq!(now.systems, then.systems, "{step}: systems");
    assert_eq!(now.order, then.order, "{step}: order");
    assert_eq!(now.nebulae, then.nebulae, "{step}: nebulae");
    assert_eq!(header(now), header(then), "{step}: header");
    assert_eq!(now.kind, then.kind, "{step}: kind");
    assert_eq!(now.bypasses, then.bypasses, "{step}: bypasses");
    assert_eq!(now.waystations, then.waystations, "{step}: waystations");
    assert_eq!(now.waylines, then.waylines, "{step}: waylines");
    assert_eq!(now.galaxy_radius, then.galaxy_radius, "{step}: radius");
    assert_eq!(now.core_radius, then.core_radius, "{step}: core radius");
    assert_eq!(
        now.countries.len(),
        then.countries.len(),
        "{step}: countries"
    );
    for (now, then) in now.countries.iter().zip(&then.countries) {
        assert_eq!(now, then, "{step}: country {}", then.id);
    }
    assert_eq!(now.setup, then.setup, "{step}: setup");
    assert_eq!(now.settings, then.settings, "{step}: settings");
    assert_eq!(now.player_country, then.player_country, "{step}: player");
    assert_eq!(
        now.player_countries, then.player_countries,
        "{step}: players"
    );
    assert_eq!(now.lgate, then.lgate, "{step}: L-Gate");
    assert_eq!(now.kaleidoscope, then.kaleidoscope, "{step}: Kaleidoscope");
    assert_eq!(now.global_flags, then.global_flags, "{step}: global flags");
    assert_eq!(now.skipped(), then.skipped(), "{step}: skipped");
}

#[test]
fn a_field_of_the_galaxy_is_compared_or_named_as_left_out() {
    let graph = serde_json::to_value(super::open().graph()).expect("serialise");
    let fields = |value: &serde_json::Value| -> Vec<String> {
        let object = value.as_object().expect("an object");
        object.keys().cloned().collect()
    };
    let mut held = fields(&graph["galaxy"]);
    held.extend(fields(&graph).into_iter().filter(|key| key != "galaxy"));
    held.sort();
    let mut known = [&COMPARED[..], &NOT_COMPARED[..]].concat();
    known.sort_unstable();
    assert_eq!(held, known);
}

/// What a scenario's index says, without the anchors, which differ between an edited
/// document and a fresh open of its bytes.
fn index_view(session: &Session) -> String {
    let scenario = session.doc().scenario().expect("a scenario");
    let mut view = format!(
        "name {:?} core {:?} transform {} next {} nebulae {}\n",
        scenario.header.name,
        scenario.header.core_radius,
        scenario.header.has_coordinate_transform,
        scenario.next_id(),
        scenario.nebulae().len()
    );
    for stmt in &scenario.header.statements {
        writeln!(view, "header {} = {}", stmt.field.key, stmt.field.value).unwrap();
    }
    for (id, anchor) in scenario.systems() {
        let bytes = session.doc().current(anchor).expect("the system's bytes");
        writeln!(
            view,
            "system {id}: {}",
            String::from_utf8_lossy(bytes).trim()
        )
        .unwrap();
    }
    for lane in scenario.lane_statements() {
        writeln!(view, "lane {} {} {}", lane.from, lane.to, lane.prevent).unwrap();
    }
    view
}

/// Insertions at the header, among the systems, lanes and nebulae, and a removal, as one
/// edit: every place `session`'s index says a statement goes or stands.
fn probe(session: &Session) -> Op {
    let next = session
        .graph()
        .systems
        .keys()
        .max()
        .map_or(1, |max| max + 1);
    let mut ops = vec![
        Op::SetHeaderField {
            key: "sgf_probe".to_owned(),
            value: Some("1".to_owned()),
        },
        Op::AddSystems {
            systems: vec![NewSystem {
                system: next,
                x: 1.0,
                y: 1.0,
                name: None,
                initializer: None,
                spawn_weight: None,
                spawn_script: None,
            }],
        },
        Op::AddNebula {
            x: 5.0,
            y: 5.0,
            radius: 1.0,
            name: None,
        },
    ];
    if let Some(&first) = session.graph().order.first() {
        ops.push(Op::AddLane {
            a: next,
            b: first,
            bridge: false,
        });
    }
    if !session.graph().order.is_empty() {
        let last = session
            .graph()
            .order
            .last()
            .expect("a system for the probe to remove");
        ops.push(Op::RemoveSystem { system: *last });
    }
    Op::Batch {
        description: sgf_core::message::Message::new("ops.removed").arg("what", "the probe"),
        ops,
    }
}

fn probed(mut session: Session, probe: Op) -> Vec<u8> {
    session.apply(probe).expect("the probe");
    current(&session)
}

/// Remove `ids`, undo it, and assert the bytes and every projected system stand as they did.
pub fn assert_removal_undoes_exactly(mut session: Session, ids: &[u32]) {
    let opened = (current(&session), session.graph().systems.clone());
    session
        .apply(Op::RemoveSystems {
            systems: ids.to_vec(),
        })
        .expect("remove the systems");
    for id in ids {
        assert!(!session.graph().systems.contains_key(id), "{id} is gone");
    }
    session.undo().expect("undo").expect("an edit");
    assert_eq!(current(&session), opened.0);
    assert_eq!(session.graph().systems, opened.1);
}

/// [`report`], with the diff cut to the hunks that change a top-level `key=` block, for a
/// test whose claim is that block and not the rest of what the op writes.
pub fn section_report(session: &Session, result: &OpResult, key: &str) -> String {
    let head = report_head(session, result);
    let edited_bytes = current(session);
    let original = String::from_utf8_lossy(session.doc().original()).into_owned();
    let edited = String::from_utf8_lossy(&edited_bytes).into_owned();
    let before = blocks(session.doc().index(), session.doc().original(), key);
    let reindexed = Document::from_bytes(edited_bytes, session.doc().meta().to_vec())
        .expect("index the edited bytes");
    let after = blocks(reindexed.index(), reindexed.original(), key);
    let (original, edited, skipped) = middle(&original, &edited, 3);
    let diff = TextDiff::configure()
        .algorithm(Algorithm::Myers)
        .diff_lines(original, edited);
    let mut out = format!("{head}\n--- {key}\n+++ {key}\n");
    let mut unified = diff.unified_diff();
    for hunk in unified.context_radius(3).iter_hunks() {
        let inside = hunk.iter_changes().any(|change| match change.tag() {
            ChangeTag::Delete => change
                .old_index()
                .is_some_and(|i| within(&before, i + skipped)),
            ChangeTag::Insert => change
                .new_index()
                .is_some_and(|i| within(&after, i + skipped)),
            ChangeTag::Equal => false,
        });
        if inside {
            out.push_str(&renumbered(&hunk.to_string(), skipped));
        }
    }
    out
}

/// The line ranges of every top-level `key` statement the index of `bytes` holds.
fn blocks(index: &Index, bytes: &[u8], key: &str) -> Vec<Range<usize>> {
    let line_of = |at: usize| bytes[..at].iter().filter(|&&b| b == b'\n').count();
    index
        .sections_named(key)
        .map(|section| line_of(section.stmt.start)..line_of(section.stmt.end) + 1)
        .collect()
}

fn within(ranges: &[Range<usize>], line: usize) -> bool {
    ranges.iter().any(|range| range.contains(&line))
}
