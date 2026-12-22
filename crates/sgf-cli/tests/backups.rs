//! `sgf backups` and `sgf restore`.
use std::path::Path;

use crate::common::{SAMPLE, SCENARIO, backups, edit, ok, sgf, stdout};

/// `source` copied into `dir` as `name` and edited in place by `sgf apply`, which leaves a
/// backup of it.
fn edited_in(dir: &Path, source: &str, name: &str) -> String {
    let path = dir.join(name);
    std::fs::copy(source, &path).unwrap();
    let path = path.to_str().unwrap().to_owned();
    let op = serde_json::json!({ "type": "MoveSystem", "system": 0, "x": -150.0, "y": 60.0 });
    ok(&sgf(&["apply", &path, edit(&op).to_str().unwrap()]));
    path
}

#[test]
fn a_restored_backup_is_undone_by_restoring_the_one_it_made() {
    for (source, name, holds) in [
        (SAMPLE, "game.sav", "United Nations of Earth 2 2206.11.16"),
        (SCENARIO, "map.txt", "scenario"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let doc = edited_in(dir.path(), source, name);
        let edited = std::fs::read(&doc).unwrap();
        let [original] = &backups(dir.path())[..] else {
            panic!("one backup");
        };

        let listed = sgf(&["backups", &doc]);
        ok(&listed);
        let listed = stdout(&listed);
        assert!(
            listed.starts_with(&format!("{original}: replaced 20")),
            "{listed}"
        );
        assert!(listed.contains(&format!(", {holds}, ")), "{listed}");
        assert!(listed.trim_end().ends_with(" MB, original"), "{listed}");

        let restored = sgf(&["restore", &doc, original]);
        ok(&restored);
        assert!(std::fs::read(&doc).unwrap() == std::fs::read(source).unwrap());
        let printed = stdout(&restored);
        let displaced = printed
            .lines()
            .find_map(|line| line.strip_prefix("backup "))
            .unwrap_or_else(|| panic!("{printed}"));

        let again = sgf(&["restore", &doc, original]);
        ok(&again);
        assert_eq!(
            stdout(&again).trim_end(),
            format!("{doc} already matches this backup")
        );
        assert_eq!(backups(dir.path()).len(), 2);

        ok(&sgf(&["restore", &doc, displaced]));
        assert!(std::fs::read(&doc).unwrap() == edited);
    }
}

#[test]
fn a_protected_backup_says_so_and_is_restored_by_the_name_listed() {
    let dir = tempfile::tempdir().unwrap();
    let doc = edited_in(dir.path(), SCENARIO, "map.txt");
    let original = backups(dir.path()).remove(0);
    let kept = "map.txt.bak-20990101-000000-kept";
    std::fs::copy(dir.path().join(&original), dir.path().join(kept)).unwrap();

    let listed = stdout(&sgf(&["backups", &doc]));
    let lines: Vec<&str> = listed.lines().collect();
    assert!(
        lines[0].starts_with(&format!("{kept}: replaced 2099")),
        "{listed}"
    );
    assert!(lines[0].ends_with(" MB, never deleted"), "{listed}");
    assert!(lines[1].ends_with(" MB, original"), "{listed}");

    ok(&sgf(&["restore", &doc, kept]));
    assert!(std::fs::read(&doc).unwrap() == std::fs::read(SCENARIO).unwrap());
    assert!(dir.path().join(kept).exists());
}

#[test]
fn a_backup_that_cannot_be_restored_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let doc = edited_in(dir.path(), SAMPLE, "game.sav");
    let edited = std::fs::read(&doc).unwrap();
    let original = backups(dir.path()).remove(0);
    let bytes = std::fs::read(dir.path().join(&original)).unwrap();
    std::fs::write(dir.path().join(&original), &bytes[..bytes.len() / 2]).unwrap();

    for (backup, why) in [
        (original.as_str(), "can't be read, so nothing was changed"),
        (SAMPLE, "is not a backup of"),
    ] {
        let refused = sgf(&["restore", &doc, backup]);
        assert_eq!(refused.status.code(), Some(1));
        let error = String::from_utf8_lossy(&refused.stderr).into_owned();
        assert!(error.contains(why), "{error}");
    }

    assert!(std::fs::read(&doc).unwrap() == edited);
    assert_eq!(backups(dir.path()), [original]);
    let listed = stdout(&sgf(&["backups", &doc]));
    assert!(listed.contains(", can't be read, "), "{listed}");
}

#[test]
fn a_file_with_no_backups_says_so_and_a_missing_one_fails() {
    let dir = tempfile::tempdir().unwrap();
    let doc = dir.path().join("map.txt");
    let doc = doc.to_str().unwrap();

    assert_eq!(sgf(&["backups", doc]).status.code(), Some(1));

    std::fs::copy(SCENARIO, doc).unwrap();
    let none = sgf(&["backups", doc]);
    ok(&none);
    assert_eq!(stdout(&none).trim_end(), format!("backups: {doc} has none"));
}
