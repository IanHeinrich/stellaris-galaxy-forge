//! A save that is cut short or damaged, and what the player reads when opening it.
use std::path::{Path, PathBuf};

use sgf_core::archive;
use sgf_core::document;
use sgf_core::session::{Session, SessionError};

use crate::common::SAMPLE;
use crate::common::fixture::GRAMMAR;

const META: &[u8] = b"version=\"Corvus v4.5\"\nname=\"Realm\"\ndate=\"2230.01.01\"\n";

fn refusal(path: &Path) -> String {
    let opened = Session::open(path).map(drop);
    opened.expect_err("it cannot be opened").to_string()
}

fn damaged(path: &Path) -> String {
    format!(
        "{} can't be opened. This save is damaged or incomplete.",
        path.display()
    )
}

#[test]
fn a_save_that_cannot_be_read_is_called_damaged() {
    let dir = tempfile::tempdir().unwrap();
    let whole = std::fs::read(SAMPLE).unwrap();
    let half = whole.len() / 2;
    let mut flipped = whole.clone();
    flipped[half] ^= 0xff;
    let zeros_first = [vec![0; 4096], whole[4096..].to_vec()].concat();
    let raw = |name: &str, bytes: &[u8]| {
        let path = dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    };
    let zipped = |name: &str, gamestate: &[u8], meta: &[u8]| {
        let path = dir.path().join(name);
        archive::write_sav(&path, std::iter::once(gamestate), meta).unwrap();
        path
    };
    let cases: [PathBuf; 12] = [
        raw("cut_half.sav", &whole[..half]),
        raw("cut_10_bytes.sav", &whole[..10]),
        raw("flipped.sav", &flipped),
        raw("empty.sav", b""),
        raw("zeros.SAV", &[0; 5000]),
        raw("zeros_first.sav", &zeros_first),
        raw("page.sav", b"<html>not a save</html>"),
        raw("game.sav.bak-20260101-000000", b""),
        zipped("cut_gamestate.sav", b"galaxy={ a=1", META),
        zipped("empty_gamestate.sav", b"", META),
        zipped("blank_gamestate.sav", b" \n\t", META),
        zipped("cut_meta.sav", b"galaxy={ a=1 }", b"name={"),
    ];
    for path in &cases {
        assert_eq!(refusal(path), damaged(path));
    }
}

#[test]
fn a_scenario_is_never_called_a_save_whatever_its_name() {
    let dir = tempfile::tempdir().unwrap();
    let write = |name: &str, bytes: &[u8]| {
        let path = dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    };
    Session::open(write("whole.sav", &GRAMMAR.bytes())).expect("a scenario by its bytes");

    let half_typed = b"static_galaxy_scenario = {\n\tname = \"half typed\"\n";
    for name in ["half.txt", "half.sav"] {
        let said = refusal(&write(name, half_typed));
        assert!(said.contains("unterminated block"), "{said}");
    }
    let said = refusal(&write("empty.txt", b""));
    assert!(said.contains("no `static_galaxy_scenario` block"), "{said}");
}

#[test]
fn a_save_that_is_not_there_is_not_called_damaged() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("gone.sav");
    let opened = Session::open(&path).map(drop);
    assert!(
        matches!(&opened, Err(SessionError::Document(document::Error::Io { path: p, .. })) if *p == path),
        "{opened:?}"
    );
}
