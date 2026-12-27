//! My systems end to end: a system saved from one sample save, listed, shared, and added to
//! another.
use std::path::Path;

use serde_json::{Value, json};
use sgf_app_lib::log::{Log, start_in};
use sgf_app_lib::state::saved_systems::SavedSystems;
use sgf_app_lib::views::{ImportedSystem, SavedSystemList};
use sgf_core::ops::BodyName;
use sgf_core::views::{EditResult, ErrorKind};
use sgf_gamedata::saved_systems::SavedSystemPick;
use tauri::test::MockRuntime;
use tauri::{Manager, WebviewWindow};
use tempfile::TempDir;

use crate::common;
use common::{SAMPLE_34, SAMPLE_45, SAMPLE_46, SCENARIO, invoke, kind, open, webview};

type Window = WebviewWindow<MockRuntime>;

/// Keep the list of `w` in a folder of its own.
fn listed_in(w: &Window) -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let folder = dir.path().join("my-systems");
    w.state::<SavedSystems>().keep_in(folder);
    dir
}

fn list(w: &Window) -> Vec<SavedSystemPick> {
    let mut list: SavedSystemList = invoke(w, "get_saved_systems", json!({})).expect("the list");
    list.systems.sort_by(|a, b| a.id.cmp(&b.id));
    list.systems
}

/// Why each file that can't be read is not in the list, sorted.
fn unread(w: &Window) -> Vec<String> {
    let list: SavedSystemList = invoke(w, "get_saved_systems", json!({})).expect("the list");
    let mut unread: Vec<String> = list.unread.iter().map(ToString::to_string).collect();
    unread.sort();
    unread
}

fn names(w: &Window) -> Vec<(String, String)> {
    let pair = |pick: SavedSystemPick| (pick.id, pick.name.text().to_owned());
    list(w).into_iter().map(pair).collect()
}

fn pair(id: &str, name: &str) -> (String, String) {
    (id.to_owned(), name.to_owned())
}

fn save(w: &Window, system: u32, name: Option<&str>, replace: Option<&str>) -> SavedSystemPick {
    let args = json!({ "system": system, "name": name, "replace": replace });
    invoke(w, "save_system", args).expect("save the system")
}

/// The open document as it would be saved.
fn written(w: &Window, dir: &Path) -> Vec<u8> {
    let path = dir.join("copy.sav");
    let _ = std::fs::remove_file(&path);
    invoke::<Value>(w, "save_copy", json!({ "path": path })).expect("a copy");
    let session = sgf_core::session::Session::open(&path).expect("open the copy");
    session.doc().original().to_vec()
}

#[test]
fn a_system_saved_with_its_edits_is_shown_and_added_to_another_save() {
    let Some((w, opened)) = common::with_game_data(SAMPLE_45) else {
        return;
    };
    let dir = listed_in(&w);
    let spot = (opened.galaxy.galaxy_radius + 40.0, 0.0);
    let pick = json!({ "kind": "class", "star_class": "sc_g" });
    let args = json!({ "seed": 7, "x": spot.0, "y": spot.1, "pick": pick, "links": [] });
    let added: EditResult = invoke(&w, "add_random_system", args).expect("add a system");
    let system = added.delta.systems.iter().find(|s| s.added);
    let system = system.expect("the added system").id;
    let op = json!({ "op": { "type": "RenameSystem", "system": system, "name": "Emberfall" } });
    invoke::<EditResult>(&w, "apply_op", op).expect("rename it");

    let preview: Value =
        invoke(&w, "preview_saved_system", json!({ "system": system })).expect("a preview");
    assert_eq!(preview["name"], json!({ "Fixed": "Emberfall" }));
    assert_eq!(preview["left"], json!([]));
    let saved = save(&w, system, None, None);
    assert_eq!(saved.id, "Emberfall");
    assert_eq!(saved.name, BodyName::Fixed("Emberfall".to_owned()));
    assert_eq!(json!(saved.summary), preview["summary"]);
    assert_eq!(saved.missing, []);
    assert_eq!(saved.summary.star_classes[0].key, "sc_g");
    assert_eq!(list(&w), [saved]);

    let opened = open(&w, SAMPLE_46);
    let before = written(&w, dir.path());
    let (x, y) = (opened.galaxy.galaxy_radius + 40.0, 0.0);
    let at = json!({ "id": "Emberfall", "x": x, "y": y });
    let shown: Value = invoke(&w, "show_saved_system", at).expect("show it");
    assert_eq!(shown.as_array().map(Vec::len), Some(1));

    let ask = |link: u32| json!({ "id": "Emberfall", "x": x, "y": y, "links": [link] });
    let refused = invoke::<EditResult>(&w, "add_saved_system", ask(4_000_000));
    assert!(refused.is_err(), "no such system to join");
    let near = opened.galaxy.systems[0].id;
    let result: EditResult = invoke(&w, "add_saved_system", ask(near)).expect("add it");
    assert_eq!(result.history.undo.len(), 1, "one step");
    let node = result.delta.systems.iter().find(|s| s.added);
    let node = node.expect("the added system");
    let to: Vec<u32> = node.lanes.iter().map(|lane| lane.to).collect();
    assert_eq!(to, [near]);
    assert_eq!(node.name.key, "Emberfall");
    let details: Vec<Value> =
        invoke(&w, "get_system_details", json!({ "ids": [node.id] })).expect("its details");
    assert_eq!(shown[0]["details"], details[0]);

    invoke::<Option<EditResult>>(&w, "undo", json!({})).expect("undo it");
    assert!(written(&w, dir.path()) == before, "the same bytes");

    open(&w, SCENARIO);
    let at = json!({ "id": "Emberfall", "x": 0.0, "y": 0.0 });
    let add = json!({ "id": "Emberfall", "x": 0.0, "y": 0.0, "links": [] });
    for refused in [
        invoke::<Value>(&w, "show_saved_system", at),
        invoke::<Value>(&w, "add_saved_system", add),
    ] {
        let refused = refused.expect_err("a scenario");
        assert_eq!(refused.kind, ErrorKind::Op);
        assert_eq!(
            refused.message,
            "Saved systems can't be added to this document."
        );
    }
}

#[test]
fn the_list_is_kept_without_game_data() {
    let w = webview();
    let dir = listed_in(&w);
    let folder = dir.path().join("my-systems");
    assert_eq!(names(&w), []);
    open(&w, SAMPLE_45);

    let first = save(&w, 0, Some("Emberfall"), None);
    let again = save(&w, 0, Some("emberfall "), None);
    assert_eq!(again.name.text(), "emberfall 2");
    let replaced = save(&w, 1, Some("Cinder"), Some(&first.id));
    assert_eq!(replaced.id, "Emberfall");
    let both = [
        pair("Emberfall", "Cinder"),
        pair("emberfall 2", "emberfall 2"),
    ];
    assert_eq!(names(&w), both);

    let shared = dir.path().join("Shared.json");
    let args = json!({ "id": "Emberfall", "path": shared });
    invoke::<()>(&w, "export_saved_system", args).expect("export it");
    let bad = dir.path().join("old-home.json");
    std::fs::write(&bad, "{}").expect("write");
    let gone = dir.path().join("gone.json");
    let args = json!({ "paths": [bad, shared, gone, shared] });
    let imported: Vec<ImportedSystem> =
        invoke(&w, "import_saved_systems", args).expect("import them");
    let added = |id: &str| ImportedSystem::Added {
        file: "Shared.json".to_owned(),
        id: id.to_owned(),
    };
    let [refused, second, missing, third] = &imported[..] else {
        panic!("an answer a file: {imported:?}");
    };
    assert_eq!([second, third], [&added("Cinder 2"), &added("Cinder 3")]);
    for (answer, name, why) in [
        (
            refused,
            "old-home.json",
            "\"old-home.json\" isn't a Galaxy Forge system.",
        ),
        (missing, "gone.json", "\"gone.json\" can't be opened."),
    ] {
        let ImportedSystem::Refused { file, reason } = answer else {
            panic!("{answer:?}");
        };
        assert_eq!(file, name);
        assert!(reason.to_string().starts_with(why), "{reason}");
    }

    let args = json!({ "id": "Cinder 2", "name": "Ash" });
    invoke::<()>(&w, "rename_saved_system", args.clone()).expect("rename it");
    let args = json!({ "id": "Cinder 3", "name": "ash" });
    assert_eq!(
        kind(invoke::<()>(&w, "rename_saved_system", args)),
        ErrorKind::Op,
        "taken"
    );
    let delete = json!({ "id": "Emberfall" });
    invoke::<()>(&w, "delete_saved_system", delete.clone()).expect("delete it");
    let again = invoke::<()>(&w, "delete_saved_system", delete);
    assert_eq!(kind(again), ErrorKind::NotFound);
    let left = [
        pair("Cinder 2", "Ash"),
        pair("Cinder 3", "Cinder 3"),
        pair("emberfall 2", "emberfall 2"),
    ];
    assert_eq!(names(&w), left);

    start_in(w.app_handle(), dir.path().join("logs"), None);
    assert_eq!(unread(&w), Vec::<String>::new());
    let broken = folder.join("broken.json");
    std::fs::write(&broken, "not json").expect("write");
    std::fs::write(folder.join("other.json"), "{}").expect("write");
    let [junk, other, newer] = [
        "\"broken.json\" isn't a Galaxy Forge system.",
        "\"other.json\" isn't a Galaxy Forge system.",
        "\"broken.json\" was saved by a newer version of Galaxy Forge. Update the app to use it.",
    ];
    assert_eq!(names(&w), left);
    assert_eq!(unread(&w), [junk, other]);
    assert_eq!(std::fs::read_to_string(&broken).expect("read"), "not json");
    std::fs::write(&broken, "{ \"format\": 999 }").expect("write");
    assert_eq!(names(&w), left);
    assert_eq!(unread(&w), [newer, other]);
    let log = w.state::<Log>().recent();
    for why in [junk, other, newer] {
        let entry = format!("My systems: {why}");
        let logged = log.iter().filter(|e| e.ends_with(&entry)).count();
        assert_eq!(logged, 1, "{why}: {log:?}");
    }

    let add = json!({ "id": "Cinder 2", "x": 0.0, "y": 0.0, "links": [] });
    let refused = invoke::<EditResult>(&w, "add_saved_system", add).expect_err("no game data");
    assert!(refused.message.to_string().contains("game data"));
}

#[test]
fn only_a_save_the_editor_can_add_to_has_systems_to_save() {
    let w = webview();
    let _dir = listed_in(&w);
    let save = json!({ "system": 0, "name": null, "replace": null });
    let nothing = invoke::<Value>(&w, "save_system", save.clone());
    assert_eq!(kind(nothing), ErrorKind::NoSession);
    for path in [SCENARIO, SAMPLE_34] {
        let capable = open(&w, path).capabilities.added_systems;
        assert!(!capable, "what the app asks before it offers to save one");
        for command in ["preview_saved_system", "save_system"] {
            let refused = invoke::<Value>(&w, command, save.clone());
            assert_eq!(kind(refused), ErrorKind::Op, "{command} {path}");
        }
    }
    assert_eq!(names(&w), []);
}
