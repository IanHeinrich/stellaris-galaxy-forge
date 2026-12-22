//! Saving a document whose edits broke a link between two parts of the save, through the save
//! commands: a session with one real edit, and a byte patch standing in for an editor bug.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sgf_app_lib::state::AppState;
use sgf_core::document::Document;
use sgf_core::session::Session;
use sgf_core::validate::IssueCode;
use sgf_core::views::{EditResult, ErrorKind, SaveReply, SaveResult};
use tauri::test::MockRuntime;
use tauri::{Manager, WebviewWindow};
use tempfile::TempDir;

use crate::common::{SAMPLE_45, invoke, kind, webview};

const NAME: &str = "4.5-day-one.sav";

/// The app with a copy of the 4.5 sample open.
struct Opened {
    w: WebviewWindow<MockRuntime>,
    path: PathBuf,
    dir: TempDir,
}

impl Opened {
    /// The copy at `path` as `patched` leaves its bytes, one system moved.
    fn new(dir: TempDir, path: PathBuf, patched: impl FnOnce(&mut Document)) -> Self {
        let w = webview();
        let mut doc = Document::load(&path).expect("load the copy");
        patched(&mut doc);
        let session = Session::from_document(Some(path.clone()), doc).expect("a session");
        *w.app_handle()
            .state::<AppState>()
            .0
            .lock()
            .expect("the lock") = Some(session);
        let moved: EditResult = invoke(
            &w,
            "apply_op",
            json!({ "op": { "type": "MoveSystem", "system": 0, "x": -150.0, "y": 60.0 } }),
        )
        .expect("move system 0");
        assert!(moved.dirty);
        Self { w, path, dir }
    }

    fn edited(patched: impl FnOnce(&mut Document)) -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join(NAME);
        std::fs::copy(SAMPLE_45, &path).expect("copy sample");
        Self::new(dir, path, patched)
    }

    fn save(&self, accept_mismatches: bool) -> SaveReply {
        let args = json!({ "force": false, "acceptMismatches": accept_mismatches });
        invoke(&self.w, "save", args).expect("an answer")
    }

    fn files(&self) -> BTreeSet<String> {
        std::fs::read_dir(self.dir.path())
            .expect("the folder")
            .map(|entry| {
                let name = entry.expect("an entry").file_name();
                name.to_string_lossy().into_owned()
            })
            .collect()
    }

    /// The file on disk is the sample still, alone in its folder.
    fn untouched(&self) {
        assert!(bytes(&self.path) == bytes(SAMPLE_45));
        assert_eq!(self.files(), BTreeSet::from([NAME.to_owned()]));
    }
}

fn bytes(path: impl AsRef<Path>) -> Vec<u8> {
    std::fs::read(path).expect("the file reads")
}

fn replace(doc: &mut Document, table: &str, id: u64, edit: impl FnOnce(String) -> String) {
    let span = doc.index().entity(table, id).expect("the entity").stmt;
    let text = String::from_utf8(span.slice(doc.original()).to_vec()).expect("utf-8");
    let edited = edit(text.clone());
    assert_ne!(text, edited);
    doc.replace(span, edited.into_bytes()).expect("replace");
}

/// Mining station fleet 362 loses its only ship, which the game crashes on.
fn lose_a_ship(doc: &mut Document) {
    replace(doc, "ships", 2044, |_| "2044=none".to_owned());
}

/// Two systems list starbase 35, which the game played on with.
fn list_a_starbase_twice(doc: &mut Document) {
    replace(doc, "galactic_object", 9, |text| {
        text.replacen("\t\t\t4294967295 \n", "\t\t\t35 \n", 1)
    });
}

#[test]
fn a_link_the_game_crashes_on_leaves_the_file_as_it_was_and_only_a_copy_is_written() {
    let opened = Opened::edited(lose_a_ship);
    for accept in [false, true] {
        let SaveReply::LinksBroken { findings } = opened.save(accept) else {
            panic!("the save was not refused");
        };
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].code, IssueCode::ReferenceBroken);
        opened.untouched();
    }

    let copy = |path: &Path| -> Result<SaveResult, _> {
        let args: Value = json!({ "path": path });
        invoke(&opened.w, "save_copy", args)
    };
    assert_eq!(kind(copy(&opened.path)), ErrorKind::Io);
    opened.untouched();

    let beside = opened.dir.path().join("copy.sav");
    let written = copy(&beside).expect("a copy");
    assert_eq!(Path::new(&written.path), beside);
    assert!(written.dirty, "the edits are still unsaved");
    assert!(bytes(&opened.path) == bytes(SAMPLE_45));
    assert!(matches!(opened.save(false), SaveReply::LinksBroken { .. }));
}

#[test]
fn links_that_only_disagree_are_saved_once_the_player_agrees() {
    let opened = Opened::edited(list_a_starbase_twice);
    let SaveReply::LinksDisagree { findings } = opened.save(false) else {
        panic!("the save did not ask");
    };
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].code, IssueCode::ReferenceMismatch);
    opened.untouched();

    let SaveReply::Saved(saved) = opened.save(true) else {
        panic!("the save was not written");
    };
    assert!(!saved.dirty);
    assert!(bytes(saved.backup_path.expect("a backup")) == bytes(SAMPLE_45));
}

#[test]
fn a_link_that_was_broken_when_the_file_was_opened_saves_silently() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join(NAME);
    let mut doc = Document::load(SAMPLE_45).expect("load the sample");
    lose_a_ship(&mut doc);
    list_a_starbase_twice(&mut doc);
    doc.save_as(&path).expect("write the broken save");
    let opened = Opened::new(dir, path, |_| {});
    assert!(matches!(opened.save(false), SaveReply::Saved(_)));
}

/// The colony's `carrier` is text the rules cannot read, beside a fault they would refuse.
#[test]
fn a_save_the_check_cannot_read_saves_silently() {
    let opened = Opened::edited(|doc| {
        lose_a_ship(doc);
        replace(doc, "colony", 0, |text| {
            text.replacen("reference=2\n", "reference==2\n", 1)
        });
    });
    assert!(matches!(opened.save(false), SaveReply::Saved(_)));
}
