//! `sgf add-body`, rolled from the install's rules.
use crate::common::{SAMPLE_4_5, ok, sgf, stdout, without_install};

#[test]
fn add_body_rolls_a_body_from_a_seed_and_writes_it() {
    let dir = tempfile::tempdir().unwrap();
    let out_path = dir.path().join("rolled.sav");
    let out_str = out_path.to_str().unwrap();
    let moon = sgf(&[
        "add-body",
        SAMPLE_4_5,
        "408",
        "--moon-of",
        "138",
        "--class",
        "pc_desert",
        "--size",
        "8",
        "--radius",
        "15",
        "--angle",
        "90",
        "--seed",
        "7",
        "--no-mods",
        "-o",
        out_str,
    ]);
    if without_install(&moon) {
        return;
    }
    ok(&moon);
    let text = stdout(&moon);
    assert!(text.contains("Added moon Meissa IVa #"), "{text}");
    assert!(text.contains("of Meissa IV #138 in Meissa #408"), "{text}");
    assert!(text.contains("(pc_desert, size 8)"), "{text}");
    assert_eq!(sgf(&["validate", out_str]).status.code(), Some(0));
}

#[test]
fn add_body_adds_an_asteroid_class_as_a_moon() {
    let dir = tempfile::tempdir().unwrap();
    let out_path = dir.path().join("rolled.sav");
    let moon = sgf(&[
        "add-body",
        SAMPLE_4_5,
        "408",
        "--moon-of",
        "138",
        "--class",
        "pc_asteroid",
        "--size",
        "4",
        "--radius",
        "15",
        "--angle",
        "90",
        "--seed",
        "7",
        "--no-mods",
        "-o",
        out_path.to_str().unwrap(),
    ]);
    if without_install(&moon) {
        return;
    }
    ok(&moon);
    let text = stdout(&moon);
    assert!(text.contains("Added moon Meissa IVa #"), "{text}");
}

#[test]
fn add_body_without_a_seed_is_a_usage_error() {
    let dir = tempfile::tempdir().unwrap();
    let never = dir.path().join("never.sav");
    let out = sgf(&[
        "add-body",
        SAMPLE_4_5,
        "408",
        "--class",
        "pc_desert",
        "--size",
        "12",
        "--radius",
        "45",
        "--angle",
        "0",
        "-o",
        never.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("--seed"), "{err}");
    assert!(!never.exists());
}
