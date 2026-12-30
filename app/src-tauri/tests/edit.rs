//! Edit / undo / redo IPC commands end to end, through the mock runtime, on the real sample save.
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::json;
use sgf_app_lib::events::DAMAGE_FOUND_EVENT;
use sgf_app_lib::log::start_in;
use sgf_core::archive;
use sgf_core::entity::PlanetPage;
use sgf_core::projections::galaxy::BypassLink;
use sgf_core::validate::Issue;
use sgf_core::views::details::SystemDetails;
use sgf_core::views::{EditResult, ErrorKind, OpenResult, SystemDetail};
use tauri::{Listener, Manager};

use crate::common;
use common::{
    SAMPLE, SAMPLE_34, SAMPLE_45, SAMPLE_46, invoke, kind, open, opened, webview, with_game_data,
};

/// A 3.4 save has none of the capabilities that add systems, so the shell refuses the command
/// before the core sees it.
#[test]
fn a_3_4_save_is_refused_the_added_system_commands() {
    let w = opened(SAMPLE_34);
    let refused = invoke::<EditResult>(&w, "remove_added_systems", json!({ "ids": [1] }))
        .expect_err("a 3.4 save takes no added system");
    assert_eq!(refused.kind, ErrorKind::Op);
    assert_eq!(
        refused.message,
        "This document has no systems added since you opened it."
    );
}

/// The army is on no page, so only the refused edit reads it.
#[test]
fn damage_a_refused_edit_finds_is_told_of_logged_and_listed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("damaged.sav");
    let save = archive::read_sav(SAMPLE_46).expect("read");
    let text = String::from_utf8(save.gamestate).expect("text");
    let army = "\narmy=\n{\n\t0=\n\t{\n";
    let spoilt = text.replacen(army, &format!("{army}spoilt==yes\n"), 1);
    assert_ne!(spoilt, text);
    archive::write_sav(&path, [spoilt.as_bytes()].into_iter(), &save.meta).expect("write");

    let w = webview();
    start_in(w.app_handle(), dir.path().join("logs"), None);
    let told = Arc::new(AtomicUsize::new(0));
    let heard = Arc::clone(&told);
    w.app_handle().listen_any(DAMAGE_FOUND_EVENT, move |_| {
        heard.fetch_add(1, Ordering::SeqCst);
    });
    open(&w, &path);
    assert_eq!(damaged(&w), [""; 0]);
    assert_eq!(told.load(Ordering::SeqCst), 0);

    let delete = json!({ "op": { "type": "DeleteSystem", "system": 121 } });
    for _ in 0..2 {
        let refused = invoke::<EditResult>(&w, "apply_op", delete.clone()).expect_err("refused");
        let said = "Army #0 is damaged, so this can't be done. See Issues.";
        assert_eq!(refused.message, said);
        assert_eq!(damaged(&w), ["Army #0 is damaged"]);
        assert_eq!(told.load(Ordering::SeqCst), 1);
    }
    let log = std::fs::read_dir(dir.path().join("logs")).expect("the log folder");
    let log = log.map(|file| std::fs::read_to_string(file.unwrap().path()).unwrap());
    let line = "Damaged save: army 0: '=' after '=' at byte 13";
    assert_eq!(log.collect::<String>().matches(line).count(), 1);
}

/// The map lists the system from the start, and removing a nebula looks through the systems.
#[test]
fn damage_listed_already_is_not_told_of_or_logged_again() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("damaged.sav");
    let save = archive::read_sav(SAMPLE_46).expect("read");
    let mut text = String::from_utf8(save.gamestate).expect("text");
    for (section, head) in [
        ("army", "\n\t0=\n\t{\n"),
        ("galactic_object", "\n\t1=\n\t{\n"),
    ] {
        let start = text
            .find(&format!("\n{section}=\n{{"))
            .expect("the section");
        let at = start + text[start..].find(head).expect("the row") + head.len();
        text.insert_str(at, "spoilt==yes\n");
    }
    archive::write_sav(&path, [text.as_bytes()].into_iter(), &save.meta).expect("write");

    let w = webview();
    start_in(w.app_handle(), dir.path().join("logs"), None);
    let told = Arc::new(AtomicUsize::new(0));
    let heard = Arc::clone(&told);
    w.app_handle().listen_any(DAMAGE_FOUND_EVENT, move |_| {
        heard.fetch_add(1, Ordering::SeqCst);
    });
    let logged = || {
        let log = std::fs::read_dir(dir.path().join("logs")).expect("the log folder");
        let log = log.map(|file| std::fs::read_to_string(file.unwrap().path()).unwrap());
        let log = log.collect::<String>();
        let damaged = log
            .lines()
            .filter_map(|line| line.split_once("Damaged save: "));
        damaged.map(|(_, said)| said.to_owned()).collect::<Vec<_>>()
    };
    open(&w, &path);
    assert_eq!(damaged(&w), ["Elgerot #1 is damaged"]);

    let nebula = json!({ "op": { "type": "RemoveNebula", "index": 1 } });
    let _ = invoke::<serde_json::Value>(&w, "check_op", nebula);
    assert_eq!(told.load(Ordering::SeqCst), 0);
    assert_eq!(logged(), [""; 0]);

    let delete = json!({ "op": { "type": "DeleteSystem", "system": 121 } });
    let _ = invoke::<EditResult>(&w, "apply_op", delete);
    assert_eq!(told.load(Ordering::SeqCst), 1);
    assert_eq!(logged(), ["army 0: '=' after '=' at byte 13"]);
}

fn damaged(w: &tauri::WebviewWindow<tauri::test::MockRuntime>) -> Vec<String> {
    let issues = invoke::<Vec<Issue>>(w, "get_issues", json!({})).expect("the issues");
    let damaged = issues
        .iter()
        .filter(|issue| issue.code.as_str() == "entry_skipped");
    damaged.map(|issue| issue.message.to_string()).collect()
}

#[test]
fn edit_undo_redo() {
    let w = webview();

    assert_eq!(
        kind(invoke::<EditResult>(
            &w,
            "apply_op",
            json!({ "op": { "type": "MoveSystem", "system": 0, "x": 1.0, "y": 1.0 } })
        )),
        ErrorKind::NoSession,
        "apply_op before any open"
    );
    assert_eq!(
        kind(invoke::<Option<EditResult>>(&w, "undo", json!({}))),
        ErrorKind::NoSession,
        "undo before any open"
    );

    let opened: OpenResult = invoke(&w, "open_document", json!({ "path": SAMPLE })).expect("open");
    let original = opened
        .galaxy
        .systems
        .iter()
        .find(|s| s.id == 0)
        .expect("system 0 in the opened galaxy")
        .clone();

    assert_eq!(
        invoke::<Option<EditResult>>(&w, "undo", json!({})).expect("undo with nothing applied"),
        None,
        "nothing to undo right after open"
    );
    assert_eq!(
        invoke::<Option<EditResult>>(&w, "redo", json!({})).expect("redo with nothing undone"),
        None,
        "nothing to redo right after open"
    );

    let moved: EditResult = invoke(
        &w,
        "apply_op",
        json!({ "op": { "type": "MoveSystem", "system": 0, "x": -150.0, "y": 60.0 } }),
    )
    .expect("move system 0");
    assert!(moved.dirty, "move dirties the session");
    assert_eq!(moved.history.undo.len(), 1, "one op on the undo stack");
    assert!(moved.history.redo.is_empty(), "nothing to redo yet");
    assert_eq!(moved.entry.seq, 1, "first applied op is seq 1");
    assert!(
        !moved.entry.description.to_string().is_empty(),
        "move has a description"
    );
    assert_eq!(
        moved.delta.systems.len(),
        6,
        "system 0 plus its 5 neighbours: {:?}",
        moved.delta.systems
    );
    let moved_system = moved
        .delta
        .systems
        .iter()
        .find(|s| s.id == 0)
        .expect("system 0 in the move delta");
    assert_eq!(moved_system.x, -150.0, "moved x");
    assert_eq!(moved_system.y, 60.0, "moved y");

    let detail: SystemDetail =
        invoke(&w, "get_system", json!({ "id": 0 })).expect("get_system after move");
    assert_eq!(detail.system.x, -150.0, "get_system reflects the move");
    assert_eq!(detail.system.y, 60.0, "get_system reflects the move");

    let linked: EditResult = invoke(
        &w,
        "apply_op",
        json!({ "op": { "type": "AddLane", "a": 789, "b": 790, "bridge": false } }),
    )
    .expect("add lane 789-790");
    let mut linked_ids: Vec<u32> = linked.delta.systems.iter().map(|s| s.id).collect();
    linked_ids.sort_unstable();
    assert_eq!(
        linked_ids,
        vec![789, 790],
        "add lane touches exactly its two endpoints"
    );
    for s in &linked.delta.systems {
        let other = if s.id == 789 { 790 } else { 789 };
        assert_eq!(
            s.lanes.len(),
            1,
            "system {} should have exactly one lane: {:?}",
            s.id,
            s.lanes
        );
        assert_eq!(s.lanes[0].to, other, "system {} lane target", s.id);
    }
    assert_eq!(linked.history.undo.len(), 2, "two ops on the undo stack");

    assert_eq!(
        kind(invoke::<EditResult>(
            &w,
            "apply_op",
            json!({ "op": { "type": "AddLane", "a": 789, "b": 790, "bridge": false } })
        )),
        ErrorKind::Op,
        "789 and 790 are already linked"
    );
    assert_eq!(
        kind(invoke::<EditResult>(
            &w,
            "apply_op",
            json!({ "op": { "type": "MoveSystem", "system": 999999, "x": 0.0, "y": 0.0 } })
        )),
        ErrorKind::NotFound,
        "System #999999 doesn't exist."
    );

    let undo_lane = invoke::<Option<EditResult>>(&w, "undo", json!({}))
        .expect("undo the add-lane")
        .expect("something to undo");
    assert_eq!(undo_lane.entry.seq, 2, "undo reports the op it undid");
    assert_eq!(undo_lane.history.undo.len(), 1, "one op remains applied");
    assert_eq!(
        undo_lane.history.redo.len(),
        1,
        "the undone op is now redoable"
    );
    let mut undo_lane_ids: Vec<u32> = undo_lane.delta.systems.iter().map(|s| s.id).collect();
    undo_lane_ids.sort_unstable();
    assert_eq!(
        undo_lane_ids,
        vec![789, 790],
        "undoing the lane touches its endpoints"
    );
    for s in &undo_lane.delta.systems {
        assert!(
            s.lanes.is_empty(),
            "system {} should be unlinked again: {:?}",
            s.id,
            s.lanes
        );
    }

    let undo_move = invoke::<Option<EditResult>>(&w, "undo", json!({}))
        .expect("undo the move")
        .expect("something to undo");
    assert_eq!(undo_move.entry.seq, 1, "undo reports the op it undid");
    assert!(!undo_move.dirty, "back at the state open produced");
    let restored = undo_move
        .delta
        .systems
        .iter()
        .find(|s| s.id == 0)
        .expect("system 0 in the undo delta");
    assert_eq!(restored.x, original.x, "system 0 x restored");
    assert_eq!(restored.y, original.y, "system 0 y restored");

    assert_eq!(
        invoke::<Option<EditResult>>(&w, "undo", json!({})).expect("undo with nothing left"),
        None,
        "no third op to undo"
    );

    let redone = invoke::<Option<EditResult>>(&w, "redo", json!({}))
        .expect("redo the move")
        .expect("something to redo");
    assert_eq!(redone.entry.seq, 1, "redo reports the op it redid");
    assert!(redone.dirty, "redoing the move dirties the session again");

    let isolated: EditResult = invoke(
        &w,
        "apply_op",
        json!({ "op": { "type": "IsolateSystem", "system": 0 } }),
    )
    .expect("isolate system 0");
    assert!(
        isolated.history.redo.is_empty(),
        "applying a fresh op drops the redo stack"
    );
    let isolated_system = isolated
        .delta
        .systems
        .iter()
        .find(|s| s.id == 0)
        .expect("system 0 in the isolate delta");
    assert!(
        isolated_system.lanes.is_empty(),
        "system 0 has no lanes left"
    );
    assert!(
        isolated.issues.iter().any(|i| i.systems.contains(&0)),
        "isolating system 0 should raise an issue naming it: {:?}",
        isolated.issues
    );
}

#[test]
fn a_body_moved_onto_another_raises_an_overlap_and_undo_names_the_move() {
    let w = common::opened(common::SAMPLE_45);
    let before: Vec<Issue> = invoke(&w, "warm_details", json!({})).expect("warm");
    assert!(
        before.iter().all(|i| i.code.as_str() != "bodies_overlap"),
        "the sample opens with no overlap"
    );

    let details: Vec<SystemDetails> =
        invoke(&w, "get_system_details", json!({ "ids": [1] })).expect("system 1");
    let details = &details[0];
    let spot = |id: u32| {
        let p = details.planets.iter().find(|p| p.id == id).expect("planet");
        let (x, y) = p.layout.as_ref().and_then(|l| l.at).expect("a point");
        (x.hypot(y), y.atan2(x).to_degrees())
    };
    let (radius, angle) = spot(587);
    let moved: EditResult = invoke(
        &w,
        "apply_op",
        json!({ "op": { "type": "MoveBody", "system": 1, "body": 588, "radius": radius, "angle": angle } }),
    )
    .expect("move 588 onto 587");
    assert!(
        moved
            .entry
            .description
            .to_string()
            .starts_with("Moved planet Xu Nur III #588"),
        "{}",
        moved.entry.description
    );
    assert!(
        moved
            .issues
            .iter()
            .any(|i| i.code.as_str() == "bodies_overlap"),
        "the move reports the overlap"
    );

    let undone = invoke::<Option<EditResult>>(&w, "undo", json!({}))
        .expect("undo")
        .expect("something to undo");
    assert_eq!(undone.entry.description, moved.entry.description);
    assert!(
        undone
            .issues
            .iter()
            .all(|i| i.code.as_str() != "bodies_overlap")
    );
}

#[test]
fn a_wormhole_pair_added_and_undone_sends_the_bypass_links() {
    let w = opened(SAMPLE_45);
    let pair = BypassLink::Wormhole { a: 1, b: 140 };
    let added: EditResult = invoke(
        &w,
        "apply_op",
        json!({ "op": { "type": "AddWormholePair", "a": 1, "b": 140 } }),
    )
    .expect("add the pair");
    let links = added.delta.bypasses.expect("the delta lists the links");
    assert!(links.contains(&pair), "{links:?}");

    let undone = invoke::<Option<EditResult>>(&w, "undo", json!({}))
        .expect("undo")
        .expect("something to undo");
    let links = undone.delta.bypasses.expect("the delta lists the links");
    assert!(!links.contains(&pair), "{links:?}");
}

fn class_op(from: &str, from_change: &str, to: &str, to_change: &str) -> serde_json::Value {
    json!({
        "type": "SetBodyClass",
        "body": 585,
        "from": { "class": from, "change": from_change, "models": 3 },
        "to": { "class": to, "change": to_change, "models": 3 },
    })
}

/// Planet 585 is barren and uncolonised. The rules a caller sends with a class change are
/// replaced by the install's, so a rule that lies changes nothing.
#[test]
fn a_class_change_takes_its_rules_from_the_install() {
    let w = opened(SAMPLE_45);
    let error = invoke::<EditResult>(
        &w,
        "apply_op",
        json!({ "op": class_op("pc_barren", "uncolonised", "pc_ocean", "any") }),
    )
    .expect_err("no game data");
    assert_eq!(error.kind, ErrorKind::Op);
    assert_eq!(error.message, "Load game data to change a planet class.");

    let Some((w, _)) = with_game_data(SAMPLE_45) else {
        return;
    };
    let lie = class_op("pc_barren", "uncolonised", "pc_habitat", "any");
    let refused = invoke::<EditResult>(&w, "apply_op", json!({ "op": lie }));
    assert_eq!(
        refused.expect_err("a habitat").message,
        "Can't turn pc_barren into pc_habitat. A built world changes only to another of its shape."
    );
    let batch = json!({
        "type": "Batch",
        "description": { "key": "ops.set", "args": { "what": "two classes" } },
        "ops": [class_op("pc_barren", "uncolonised", "pc_ringworld_habitable", "any")],
    });
    let refused = invoke::<EditResult>(&w, "apply_op", json!({ "op": batch }));
    assert_eq!(
        refused.expect_err("a ring world in a batch").message,
        "Can't turn pc_barren into pc_ringworld_habitable. A built world changes only to another of its shape."
    );
    let unknown = class_op("pc_barren", "uncolonised", "pc_no_such_class", "any");
    let refused = invoke::<EditResult>(&w, "apply_op", json!({ "op": unknown }));
    assert_eq!(
        refused.expect_err("an unknown class").message,
        "The install has no planet class pc_no_such_class."
    );

    let honest = class_op("pc_barren", "never", "pc_ocean", "never");
    let changed: EditResult =
        invoke(&w, "apply_op", json!({ "op": honest })).expect("the install's rules allow it");
    assert_eq!(
        changed.entry.description.to_string(),
        "Set the class of Xu Nur I #585 from Barren World to Ocean World"
    );
}

/// Lachium I (2447) is a shattered ring with a colony: the install, and not the caller, says it
/// may become a ring segment and what its city district becomes there.
#[test]
fn a_shattered_ring_becomes_a_segment_by_the_installs_rules() {
    let Some((w, _)) = with_game_data(SAMPLE_45) else {
        return;
    };
    let op = json!({
        "type": "SetBodyClass",
        "body": 2447,
        "from": { "class": "pc_shattered_ring_habitable", "change": "never", "models": 1 },
        "to": { "class": "pc_ringworld_habitable", "change": "never", "models": 1 },
    });
    invoke::<EditResult>(&w, "apply_op", json!({ "op": op })).expect("another of its shape");
    let page: PlanetPage = invoke(&w, "get_planet_page", json!({ "id": 2447 })).expect("the page");
    assert_eq!(page.class, "pc_ringworld_habitable");
    let districts = page.colony.expect("a colony").districts;
    assert_eq!(districts[0].kind, "district_rw_city");
    assert_eq!(page.entity_name, None);
}

/// Habitat 6268 made a Synaptic Lathe has the model the install's megastructure gives one. Its
/// system has no owner to build a habitat, so a habitat again has its class's own.
#[test]
fn a_habitat_made_a_lathe_takes_the_installs_model() {
    let Some((w, _)) = with_game_data(SAMPLE_45) else {
        return;
    };
    let look = |from: &str, to: &str| {
        let op = json!({
            "type": "SetBodyClass",
            "body": 6268,
            "from": { "class": from, "change": "never", "models": 1 },
            "to": { "class": to, "change": "never", "models": 1 },
        });
        invoke::<EditResult>(&w, "apply_op", json!({ "op": op })).expect("another of its shape");
        let page: PlanetPage =
            invoke(&w, "get_planet_page", json!({ "id": 6268 })).expect("the page");
        (page.class, page.entity_name)
    };
    let (habitat, lathe) = ("pc_habitat", "pc_cosmogenesis_world");
    let phase_1 = "neural_calculator_phase_1_entity".to_owned();
    assert_eq!(look(habitat, lathe), (lathe.to_owned(), Some(phase_1)));
    assert_eq!(look(lathe, habitat), (habitat.to_owned(), None));
}
