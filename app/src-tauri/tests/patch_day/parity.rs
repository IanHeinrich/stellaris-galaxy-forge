//! The patch-day edits as the app makes them, against the same edits as `sgf apply` makes them.

use std::path::Path;

use serde_json::json;
use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_gamedata::GameData;

use super::run::{Edit, Miss, Run, Tried};
use super::{Job, attempt, clear, share};
use crate::common::{GAME_DATA, SAMPLE_45, SAMPLE_46};

/// How many copies of the save are open at once.
const OPEN: usize = 4;

fn bytes(session: &Session) -> Vec<u8> {
    session.doc().pieces().collect::<Vec<_>>().concat()
}

/// Applies `ops` to `session` one by one, as `sgf apply` does; the save they make.
fn applied(session: &mut Session, gd: &GameData, ops: &[Op]) -> Result<Vec<u8>, String> {
    for op in ops {
        let op = GameData::complete(Some(gd), session, op.clone()).map_err(|e| e.to_string())?;
        session.apply(op).map_err(|e| e.to_string())?;
    }
    Ok(bytes(session))
}

/// Makes the edit of `row` in the app and then by `sgf apply`'s steps, which must write the same;
/// `Ok(false)` for an edit whose command builds it, which no edit file asks for. An edit that
/// needed a command before it is made again in the app's own session, since a save opened again
/// no longer knows what was added to it.
fn same(run: &mut Run, gd: &GameData, source: &str, row: &Job) -> Result<bool, Miss> {
    run.taken.clear();
    run.ops.clear();
    let steps = attempt(run, row.op, row.edit)?.len();
    let Some(Some(last)) = run.ops.last().cloned() else {
        return Ok(false);
    };
    let app = run.read(bytes);
    let whole: Option<Vec<Op>> = run.ops.drain(..).collect();
    let file = match whole.filter(|ops| ops.len() == steps) {
        Some(ops) => {
            let mut session = Session::open(Path::new(source)).expect("open the sample");
            GameData::fit(Some(gd), &mut session);
            applied(&mut session, gd, &ops)
        }
        None => {
            run.back_to(steps - 1)?;
            run.change(|session| applied(session, gd, &[last]))
        }
    };
    let file = file.map_err(|why| Miss::Panicked(format!("sgf apply: {why}")))?;
    if file == app {
        return Ok(true);
    }
    let at = file.iter().zip(&app).take_while(|(a, b)| a == b).count();
    Err(Miss::Panicked(format!(
        "sgf apply parts from the app at byte {at}"
    )))
}

/// The rows of `rows` no save could be tried on, after comparing the rest on `source`.
fn compare(gd: &GameData, source: &str, rows: Vec<Job>, wrong: &mut Vec<String>) -> Vec<Job> {
    let mut runs: Vec<Run> = std::thread::scope(|scope| {
        let opening: Vec<_> = (0..OPEN)
            .map(|_| scope.spawn(|| Run::open(Path::new(source))))
            .collect();
        (opening.into_iter())
            .map(|run| run.join().expect("the save opens"))
            .collect()
    });
    let results = share(&mut runs, &rows, |run, row| {
        let result = same(run, gd, source, row);
        let _ = clear(run, 0, result.as_ref().err());
        result
    });
    let mut left = Vec::new();
    for (row, result) in rows.into_iter().zip(results) {
        match result {
            Ok(_) => {}
            Err(Miss::Panicked(why)) => wrong.push(format!("{}: {why}", row.name)),
            Err(_) => left.push(row),
        }
    }
    left
}

/// Deletes the Shroud Seal of the 4.5 sample, which leaves a modifier on its system that only the
/// install tells of.
fn delete_shroud_seal(run: &mut Run) -> Tried {
    let args = json!({ "megastructure": 2 });
    run.send(Edit::Command("delete_megastructure", args))?;
    match run.made().last() {
        Some(made) if made.ends_with("and took back 1 modifier") => Ok(()),
        made => Err(Miss::Panicked(format!("took nothing back: {made:?}"))),
    }
}

/// Each edit an edit file can hold, on the 4.5 sample, and on the 4.6 one where that takes it.
#[test]
fn the_app_and_sgf_apply_write_the_same_save() {
    let Some(gd) = GAME_DATA.as_ref() else {
        return;
    };
    let mut rows = Job::all();
    rows.push(Job {
        name: "DeleteMegastructure (Shroud Seal)".to_owned(),
        op: "DeleteMegastructure",
        topic: "",
        edit: delete_shroud_seal,
    });
    let mut wrong = Vec::new();
    let left = compare(gd, SAMPLE_45, rows, &mut wrong);
    let left = compare(gd, SAMPLE_46, left, &mut wrong);
    wrong.extend(left.iter().map(|row| format!("{}: not made", row.name)));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
