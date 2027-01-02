//! The patch-day edits as the app makes them, against the same edits as `sgf apply` makes them.

use std::path::Path;

use serde_json::json;
use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_gamedata::GameData;
use sgf_gamedata::views::{CivicSeat, GovernmentView, LeaderTraitView, StrategicResourceView};

use super::run::{Edit, Miss, Run, Tried, no_target, op};
use super::{Job, attempt, clear, share};
use crate::common::{GAME_DATA, SAMPLE_45, SAMPLE_45_LATE, SAMPLE_46, SAMPLE_46_LATE};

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

/// The rows whose edit a command of the app builds, so that no edit file asks for it: they are not
/// compared.
const BUILT_BY_COMMANDS: &[&str] = &[
    "AddBody",
    "AddHabitat",
    "AddMegastructure",
    "AddMegastructure (gateway)",
    "AddNebula",
    "AddRingWorld",
    "AddSystemFromSpec",
    "AddSystemFromSpec (special layout)",
    "RemoveSystems",
    "ReplaceSystemFromSpec",
];

/// The rows of `rows` no save could be tried on, after comparing the rest on `source`. `built`
/// takes the names of those a command builds.
fn compare(
    gd: &GameData,
    source: &str,
    rows: Vec<Job>,
    (wrong, built): (&mut Vec<String>, &mut Vec<String>),
) -> Vec<Job> {
    let mut runs: Vec<Run> = std::thread::scope(|scope| {
        let opening: Vec<_> = (0..OPEN.min(rows.len()))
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
            Ok(true) => {}
            Ok(false) => built.push(row.name),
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

/// Gives the player's empire a strategic resource it holds none of, which goes among those it
/// holds in the install's order.
fn store_new_resource(run: &mut Run) -> Tried {
    let defs: Vec<StrategicResourceView> = run.call("get_strategic_resources", json!({}))?;
    let resource = "volatile_motes";
    let after: Vec<&str> = (defs.iter().map(|def| def.key.as_str()))
        .take_while(|key| *key != resource)
        .collect();
    run.send(op(json!({
        "type": "SetStoredResource", "country": 0, "resource": resource, "amount": 50.0,
        "after": after,
    })))
}

/// Takes a civic with a council seat of its own off an empire that has picked the seat.
fn remove_seated_civic(run: &mut Run) -> Tried {
    let (country, civic) = (53, "civic_fanatic_purifiers");
    let view: GovernmentView = run.call("get_government", json!({ "id": country }))?;
    let row = view.civics.into_iter().find(|row| row.civic == civic);
    let Some(CivicSeat::Picked { seat }) = row.map(|row| row.seat) else {
        return no_target("no seat goes with the civic");
    };
    run.send(op(json!({
        "type": "RemoveCivic", "country": country, "civic": civic, "seat": seat,
    })))
}

/// Raises a leader who has traits, whose offer holds what those leave open.
fn raise_with_an_offer(run: &mut Run) -> Tried {
    let args = json!({ "country": 16777220, "leader": 285212672, "level": 5 });
    let raise: Op = run.call("leader_level_op", args)?;
    match &raise {
        Op::SetLeaderLevel { offer, .. } if !offer.is_empty() => run.send(Edit::of(raise)),
        _ => no_target("a level with no offer"),
    }
}

/// Gives a leader the next tier of a trait they have, which goes in that trait's place.
fn add_higher_tier(run: &mut Run) -> Tried {
    let defs: Vec<LeaderTraitView> = run.call("get_leader_traits", json!({}))?;
    for (_, leader) in run.leaders(|leader| leader.traits.len() > 1)? {
        let higher = defs.iter().find(|def| {
            def.classes.contains(&leader.class)
                && def.replaces.iter().any(|key| leader.traits.contains(key))
        });
        if let Some(def) = higher {
            return run.send(op(json!({
                "type": "AddLeaderTrait", "leader": leader.id, "trait": def.key,
                "replaces": def.replaces,
            })));
        }
    }
    no_target("no leader with a trait of a higher tier")
}

type Make = fn(&mut Run) -> Tried;

/// The edits of the 4.5 sample whose bytes hang on what the install fills in, where the patch-day
/// row of the op picks one that would come out the same without it.
const FILLED_IN: &[(&str, &str, Make)] = &[
    ("DeleteMegastructure", "Shroud Seal", delete_shroud_seal),
    ("SetStoredResource", "new resource", store_new_resource),
    ("RemoveCivic", "with a seat", remove_seated_civic),
    ("SetLeaderLevel", "with an offer", raise_with_an_offer),
    ("AddLeaderTrait", "higher tier", add_higher_tier),
];

/// Each edit an edit file can hold, on the 4.5 sample, on the 4.6 one where that takes it, on
/// the late one for what takes a truce or a subject, and on the late 4.5 one for what takes a war.
/// The app sends what the install fills in, and the edit file leaves it out.
#[test]
fn the_app_and_sgf_apply_write_the_same_save() {
    let Some(gd) = GAME_DATA.as_ref() else {
        return;
    };
    let mut rows = Job::all();
    rows.extend(FILLED_IN.iter().map(|&(op, form, edit)| Job {
        name: format!("{op} ({form})"),
        op,
        topic: "",
        edit,
    }));
    let (mut wrong, mut built) = (Vec::new(), Vec::new());
    let left = compare(gd, SAMPLE_45, rows, (&mut wrong, &mut built));
    let left = compare(gd, SAMPLE_46, left, (&mut wrong, &mut built));
    let left = compare(gd, SAMPLE_46_LATE, left, (&mut wrong, &mut built));
    let left = compare(gd, SAMPLE_45_LATE, left, (&mut wrong, &mut built));
    wrong.extend(left.iter().map(|row| format!("{}: not made", row.name)));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    built.sort();
    assert_eq!(built, BUILT_BY_COMMANDS, "the rows not compared");
}
