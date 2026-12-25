//! One edit of every kind on a save of the player's choice, for loading in the game after an
//! update. With `SGF_PATCH_DAY_SAVE` naming a save and `SGF_PATCH_DAY_OUT` an empty folder, the
//! edited saves and their list, `edits.json`, are written there.

mod empires;
mod kept;
mod leaders;
mod map;
mod planets;
mod rows;
mod run;
mod structures;

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, absolute};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use serde_json::{Value, json};
use sgf_core::ops::{Kinds, Op};
use sgf_core::views::DocumentKind;
use strum::VariantNames;

use crate::common::install_version;
use kept::{undone, written};
use rows::{How, ROWS, Row};
use run::{Miss, Run, Tried};

/// Edits in one group save, about. More hides which of them the game refused.
const GROUP: usize = 10;

/// How many copies of the save are open at once. Writing the edited saves takes most of the time.
const WORKERS: usize = 8;

/// The ops each topic of `compat/patch-topics.md` names.
fn topics() -> BTreeMap<&'static str, Vec<&'static str>> {
    let text = include_str!("../../../compat/patch-topics.md");
    (text.split("\n## ").skip(1))
        .map(|topic| {
            let (heading, body) = topic.split_once('\n').unwrap_or((topic, ""));
            (heading.trim(), body.split('`').skip(1).step_by(2).collect())
        })
        .collect()
}

#[test]
fn every_op_has_a_row() {
    let mut named: Vec<&str> = ROWS.iter().map(|row| row.op).collect();
    named.dedup();
    assert_eq!(
        named,
        Op::VARIANTS,
        "a row for each op, in the ops' order, and its forms after it"
    );
    for op in ROWS.chunk_by(|a, b| a.op == b.op) {
        let forms: BTreeSet<_> = op.iter().map(|row| row.form).collect();
        assert!(op[0].form.is_none(), "{} starts with a form", op[0].op);
        assert_eq!(forms.len(), op.len(), "{} has a form twice", op[0].op);
    }
    let topics = topics();
    for Row { op, how, .. } in ROWS {
        let in_saves = Kinds::of_op(op).contains(DocumentKind::Save);
        match how {
            How::Tried(topic, _) => {
                assert!(in_saves, "{op} is a scenario op");
                let ops = topics.get(topic);
                let named = ops.is_some_and(|ops| ops.contains(op));
                assert!(named, "compat/patch-topics.md names {op} under {topic:?}");
            }
            How::Scenario => assert!(!in_saves, "a save takes {op}"),
            How::Inverse(fields) => {
                let mut sample: Value = serde_json::from_str(fields).expect(op);
                sample["type"] = json!(op);
                let sample: Op = serde_json::from_value(sample).expect(op);
                assert!(sample.reach().inverse_only, "{op} can be sent by itself");
            }
            How::NotTried(reason) => assert!(!reason.is_empty(), "{op} has no reason"),
        }
    }
}

/// A row to try.
struct Job {
    /// The op, with its form in brackets.
    name: String,
    op: &'static str,
    topic: &'static str,
    edit: fn(&mut Run) -> Tried,
}

struct Made {
    /// What was done, the last being the edit itself.
    steps: Vec<String>,
    file: Option<String>,
    /// What Save finds wrong with the links between parts of the save.
    broken: Vec<String>,
}

/// What came of one edit by itself.
struct Single {
    made: Result<Made, Miss>,
    /// Why undoing it did not give the save back.
    undo: Option<String>,
    notes: Vec<String>,
}

/// Makes `edit` after what the save holds already; the descriptions of what it did.
fn attempt(run: &mut Run, op: &str, edit: fn(&mut Run) -> Tried) -> Result<Vec<String>, Miss> {
    let before = run.made().len();
    let tried = catch_unwind(AssertUnwindSafe(|| edit(run))).unwrap_or_else(|panic| {
        let text = (panic.downcast_ref::<String>().map(String::as_str))
            .or_else(|| panic.downcast_ref::<&str>().copied());
        Err(Miss::Panicked(text.unwrap_or("no message").to_owned()))
    });
    tried?;
    if let Some(sent) = run.sent.filter(|sent| *sent != op && *sent != "Batch") {
        return Err(Miss::Panicked(format!("the row sent {sent}")));
    }
    let steps = run.made().split_off(before);
    if steps.is_empty() {
        return Err(Miss::Panicked("the row made no edit".to_owned()));
    }
    Ok(steps)
}

/// Undoes the edits after the first `kept`. When `miss` or the undo has left the save unfit it is
/// opened again, without the first `kept`, and the reason given.
fn clear(run: &mut Run, kept: usize, miss: Option<&Miss>) -> Result<(), String> {
    let undone = match miss {
        Some(crash @ Miss::Panicked(_)) => Err(crash.to_string()),
        _ => run.back_to(kept).map_err(|miss| miss.to_string()),
    };
    let cleared = match undone {
        Ok(()) if kept == 0 && !run.same_as_source() => {
            Err("the save does not read as it did when opened".to_owned())
        }
        other => other,
    };
    if cleared.is_err() {
        run.reopen();
    }
    cleared
}

fn slug(topic: &str) -> String {
    let words = topic.split(|c: char| !c.is_ascii_alphanumeric());
    let words: Vec<String> = (words.filter(|word| !word.is_empty()))
        .map(str::to_lowercase)
        .collect();
    words.join("-")
}

/// Makes one edit on the save as it was opened and writes `single/<op>.sav`.
fn single(run: &mut Run, out: &Path, row: &Job) -> Single {
    let Job { name, op, edit, .. } = row;
    run.taken.clear();
    let made = attempt(run, op, *edit).and_then(|steps| {
        let mut made = Made {
            steps,
            file: None,
            broken: Vec::new(),
        };
        if !run.same_as_source() {
            let file = format!("single/{name}.sav");
            made.broken = run.save(&out.join(&file))?;
            made.file = Some(file);
        }
        Ok(made)
    });
    let notes = passed_over(run, name);
    let undo = clear(run, 0, made.as_ref().err()).err();
    let undo = undo.filter(|_| !matches!(made, Err(Miss::Panicked(_))));
    Single { made, undo, notes }
}

fn passed_over(run: &mut Run, by: &str) -> Vec<String> {
    (run.passed_over.drain(..))
        .map(|why| format!("{by} passed over a target: {why}"))
        .collect()
}

/// Puts `edits`, all of one topic, in as few saves as they fit in without one undoing another;
/// their entries of the list, and what there is to say of them. Those that take something out come
/// last, because an add writes over the slot a removal left.
fn group(run: &mut Run, out: &Path, edits: &[&Job]) -> (Vec<Value>, Vec<String>) {
    let mut groups = Vec::new();
    let mut notes = Vec::new();
    let mut left: Vec<&Job> = edits.to_vec();
    left.sort_by_key(|row| row.op.starts_with("Remove") || row.op.starts_with("Delete"));
    while !left.is_empty() {
        run.taken.clear();
        let mut name = slug(left[0].topic);
        if !groups.is_empty() {
            name = format!("{name}-{}", groups.len() + 1);
        }
        let mut ops: Vec<&str> = Vec::new();
        let mut made = Vec::new();
        let mut states = vec![run.read(|s| written(s.doc()))];
        let mut next = Vec::new();
        let mut crashed = None;
        for row in &left {
            if ops.len() == GROUP {
                next.push(*row);
                continue;
            }
            let (kept, taken) = (run.made().len(), run.taken.clone());
            let tried = attempt(run, row.op, row.edit);
            notes.extend(passed_over(run, &format!("{} in {name}", row.name)));
            match tried {
                Ok(steps) => {
                    states.push(run.read(|s| written(s.doc())));
                    let lost = run.read(|s| undone(s.doc().original(), &ops, &states));
                    if let Some(lost) = lost {
                        notes.push(format!("{} is not in {name}: it {lost}", row.name));
                        states.pop();
                        if let Err(why) = clear(run, kept, None) {
                            notes.push(format!("{name}: {} was not undone: {why}", row.name));
                            crashed = Some(&row.name);
                            break;
                        }
                        run.taken = taken;
                        next.push(*row);
                        continue;
                    }
                    ops.push(&row.name);
                    made.push(json!({ "op": row.name, "steps": steps }));
                }
                Err(miss) => {
                    notes.push(format!("{} is not in {name}: {miss}", row.name));
                    if clear(run, kept, Some(&miss)).is_err() {
                        crashed = Some(&row.name);
                        break;
                    }
                    run.taken = taken;
                    next.push(*row);
                }
            }
        }
        if let Some(crashed) = crashed {
            left.retain(|row| row.name != *crashed);
            continue;
        }
        if ops.is_empty() {
            break;
        }
        let file = format!("group/{name}.sav");
        match run.save(&out.join(&file)) {
            Ok(broken) => groups.push(json!({
                "name": name, "file": file, "ops": ops, "edits": made, "broken_links": broken,
            })),
            Err(miss) => notes.push(format!("{file} was not written: {miss}")),
        }
        if let Err(why) = clear(run, 0, None) {
            notes.push(format!("{name} was not undone: {why}"));
        }
        left = next;
    }
    (groups, notes)
}

/// What `work` makes of each of `items`, in their order, shared out between `runs`.
fn share<T: Sync, R: Send>(
    runs: &mut [Run],
    items: &[T],
    work: impl Fn(&mut Run, &T) -> R + Sync,
) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(BTreeMap::new());
    std::thread::scope(|scope| {
        for run in runs {
            scope.spawn(|| {
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(at) else { break };
                    let result = work(run, item);
                    done.lock().expect("no worker panicked").insert(at, result);
                }
            });
        }
    });
    let done = done.into_inner().expect("no worker panicked");
    done.into_values().collect()
}

#[test]
fn one_edit_of_every_kind_for_patch_day() {
    let paths = ["SGF_PATCH_DAY_SAVE", "SGF_PATCH_DAY_OUT"].map(std::env::var_os);
    let [Some(source), Some(out)] = paths else {
        println!("skipped: SGF_PATCH_DAY_SAVE or SGF_PATCH_DAY_OUT unset");
        return;
    };
    let source = absolute(source).expect("the save's path");
    let out = absolute(out).expect("the out folder's path");
    std::fs::create_dir_all(&out).expect("the out folder");
    let mut held = std::fs::read_dir(&out).expect("the out folder");
    assert!(held.next().is_none(), "{} is not empty", out.display());
    for folder in ["single", "group"] {
        std::fs::create_dir(out.join(folder)).expect(folder);
    }

    let started = Instant::now();
    let game_version = install_version().expect("no Stellaris install was found");
    let mut runs: Vec<Run> = std::thread::scope(|scope| {
        let opening: Vec<_> = (0..WORKERS)
            .map(|_| scope.spawn(|| Run::open(&source)))
            .collect();
        (opening.into_iter())
            .map(|run| run.join().expect("the save opens"))
            .collect()
    });

    let mut rows = Vec::new();
    let mut not_tried = Vec::new();
    for Row { op, form, how } in ROWS {
        let reason = match how {
            How::Tried(topic, edit) => {
                let form = form.map(|form| format!(" ({form})"));
                rows.push(Job {
                    name: format!("{op}{}", form.unwrap_or_default()),
                    op,
                    topic,
                    edit: *edit,
                });
                continue;
            }
            How::Scenario => "a scenario edit, which no save takes",
            How::Inverse(_) => "only made by undoing another",
            How::NotTried(reason) => reason,
        };
        not_tried.push(json!({ "op": op, "reason": reason }));
    }

    let mut edits = Vec::new();
    let mut failed = Vec::new();
    let mut notes = Vec::new();
    let mut topics: Vec<(&str, Vec<&Job>)> = Vec::new();
    let singles = share(&mut runs, &rows, |run, row| single(run, &out, row));
    for (
        row,
        Single {
            made,
            undo,
            notes: said,
        },
    ) in rows.iter().zip(singles)
    {
        let Job { name, topic, .. } = row;
        notes.extend(said);
        if let Some(why) = undo {
            notes.push(format!("{name} was not undone: {why}"));
            failed.push(json!({ "op": name, "topic": topic, "reason": format!("undo: {why}") }));
        }
        let made = match made {
            Ok(made) => made,
            Err(miss) => {
                failed.push(json!({ "op": name, "topic": topic, "reason": miss.to_string() }));
                continue;
            }
        };
        let (description, setup) = made.steps.split_last().expect("an edit");
        edits.push(json!({
            "op": name, "topic": topic, "description": description, "setup": setup,
            "file": made.file, "same_as_source": made.file.is_none(),
            "broken_links": made.broken,
        }));
        if made.file.is_none() {
            continue;
        }
        match topics.iter_mut().find(|(name, _)| name == topic) {
            Some((_, rows)) => rows.push(row),
            None => topics.push((topic, vec![row])),
        }
    }
    let mut groups = Vec::new();
    for (saves, said) in share(&mut runs, &topics, |run, (_, rows)| group(run, &out, rows)) {
        groups.extend(saves);
        notes.extend(said);
    }

    println!(
        "{} edits, {} groups, {} failed and {} not tried in {:.0?}",
        edits.len(),
        groups.len(),
        failed.len(),
        not_tried.len(),
        started.elapsed()
    );
    for miss in &failed {
        println!("{}: {}", miss["op"], miss["reason"]);
    }
    for note in &notes {
        println!("{note}");
    }
    let list = json!({
        "format": 1,
        "source": source,
        "save_version": runs[0].version,
        "game_version": game_version,
        "edits": edits,
        "groups": groups,
        "failed": failed,
        "not_tried": not_tried,
        "notes": notes,
    });
    let list = serde_json::to_string_pretty(&list).expect("the list");
    std::fs::write(out.join("edits.json"), list + "\n").expect("the list is written");
}
