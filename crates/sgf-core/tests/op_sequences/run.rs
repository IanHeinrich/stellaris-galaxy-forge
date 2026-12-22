//! Runs the sequences of edits and checks what each leaves in the save.

use std::cell::Cell;

use proptest::prelude::*;
use proptest::test_runner::{Config, RngSeed, TestCaseError, TestRunner};
use sgf_core::ops::Op;
use sgf_core::scan::scan;

use super::{Sample, Step, op};
use crate::common::line_diff::line_diff;
use crate::common::references::introduced;
use crate::common::{current, holds};

/// How many steps a run tried and how many it applied.
#[derive(Default)]
struct Tally {
    steps: Cell<usize>,
    applied: Cell<usize>,
}

/// Apply `sequence`, then undo and redo it all, failing with the ops applied so far.
fn check(sample: &Sample, sequence: &[Step], tally: &Tally) -> Result<(), TestCaseError> {
    let mut session = sample.session.clone();
    let mut done: Vec<Op> = Vec::new();
    let mut bytes = current(&session);
    let fail = |done: &[Op], what: String| {
        let ops: Vec<String> = done.iter().map(|op| format!("  {op:?}")).collect();
        TestCaseError::fail(format!(
            "{}: {what}\nops applied:\n{}",
            sample.label,
            ops.join("\n")
        ))
    };
    for &step in sequence {
        tally.steps.set(tally.steps.get() + 1);
        let Some(op) = op(sample, &session, step) else {
            continue;
        };
        let depth = session.history().undo.len();
        if let Err(error) = session.apply(op.clone()) {
            if !holds(&session, &bytes) || session.history().undo.len() != depth {
                done.push(op);
                return Err(fail(
                    &done,
                    format!("the last op was refused ({error}) but wrote"),
                ));
            }
            continue;
        }
        tally.applied.set(tally.applied.get() + 1);
        done.push(op);
        bytes = current(&session);
        if let Err(error) = scan(&bytes) {
            return Err(fail(&done, format!("the bytes no longer scan: {error:?}")));
        }
    }

    let broken = introduced(&session);
    if !broken.is_empty() {
        return Err(fail(&done, format!("the edits broke links: {broken:#?}")));
    }

    let edited_meta = session.doc().meta().to_vec();
    for _ in &done {
        if session
            .undo()
            .map_err(|e| fail(&done, format!("undo: {e}")))?
            .is_none()
        {
            return Err(fail(&done, "undo found nothing to undo".to_owned()));
        }
    }
    let original = session.doc().original().to_vec();
    if !holds(&session, &original) {
        let diff = excerpt(&original, &current(&session));
        return Err(fail(&done, format!("undoing every op left\n{diff}")));
    }
    if session.doc().meta() != session.doc().original_meta() {
        return Err(fail(
            &done,
            "undoing every op left a different meta".to_owned(),
        ));
    }
    for _ in &done {
        if session
            .redo()
            .map_err(|e| fail(&done, format!("redo: {e}")))?
            .is_none()
        {
            return Err(fail(&done, "redo found nothing to redo".to_owned()));
        }
    }
    if !holds(&session, &bytes) {
        let diff = excerpt(&bytes, &current(&session));
        return Err(fail(&done, format!("redoing every op wrote\n{diff}")));
    }
    if session.doc().meta() != edited_meta {
        return Err(fail(
            &done,
            "redoing every op wrote a different meta".to_owned(),
        ));
    }
    Ok(())
}

/// The first 80 lines of the line diff of `expected` against `found`.
fn excerpt(expected: &[u8], found: &[u8]) -> String {
    let diff = line_diff(
        &String::from_utf8_lossy(expected),
        &String::from_utf8_lossy(found),
        ("expected", "found"),
    );
    diff.lines().take(80).collect::<Vec<_>>().join("\n")
}

/// Run `cases` sequences of up to `steps` edits on `sample` from a fixed seed, and require
/// that at least half the steps found a target the session took.
pub(super) fn run(sample: &Sample, seed: u64, cases: u32, steps: usize) {
    let config = Config {
        cases,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(seed),
        max_shrink_iters: 512,
        ..Config::default()
    };
    let step = (
        prop::sample::select(sample.kinds.clone()),
        any::<u32>(),
        any::<u32>(),
    );
    let tally = Tally::default();
    let result = TestRunner::new(config).run(&prop::collection::vec(step, 1..=steps), |sequence| {
        check(sample, &sequence, &tally)
    });
    if let Err(error) = result {
        panic!("{} (seed {seed}): {error}", sample.label);
    }
    let (tried, applied) = (tally.steps.get(), tally.applied.get());
    assert!(
        applied * 2 >= tried,
        "{}: only {applied} of {tried} steps applied; the generators miss their targets",
        sample.label
    );
}
