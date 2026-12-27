//! What every `sgf` test shares: the binary, the sample files and the checks on its output.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::LazyLock;

use sgf_core::document::Document;
use tempfile::TempDir;

pub const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.4-early.sav");
pub const SAMPLE_4_5: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/4.5-day-one.sav"
);
pub const SAMPLE_4_6: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/4.6-day-one.sav"
);
pub const SCENARIO: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/4.4-early.scenario.txt"
);
pub const SAMPLE_4_5_LATE: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.5-late.sav");
pub const SAMPLE_4_6_LATE: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.6-late.sav");
/// The system the in-game spike added to the 4.5 sample, as an `add-system` spec.
pub const MURA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/mura.json");
/// The system the in-game spike added to the 4.4 sample, as an `add-system` spec.
pub const DORELLION: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/dorellion.json");

/// A spec under `tests/fixtures`, by its file stem.
pub fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/{name}.json", env!("CARGO_MANIFEST_DIR"))
}

pub fn sgf(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sgf"))
        .args(args)
        .output()
        .expect("run sgf")
}

/// An install that defines nothing, so what a command writes is the same on every machine.
pub static BARE_INSTALL: LazyLock<PathBuf> = LazyLock::new(|| {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("bare-install");
    let names = dir.join("localisation/english");
    std::fs::create_dir_all(dir.join("common")).expect("the common folder");
    std::fs::create_dir_all(&names).expect("the names' folder");
    std::fs::write(names.join("bare_l_english.yml"), "l_english:\n").expect("the names");
    dir
});

/// `sgf apply` with `args`, on an install that defines nothing.
pub fn apply(args: &[&str]) -> Output {
    let install = BARE_INSTALL.to_str().expect("a UTF-8 path");
    let mut all = vec!["apply", "--install", install, "--no-mods"];
    all.extend(args);
    sgf(&all)
}

pub fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The command exited 0; the failure shows what it printed to stderr.
pub fn ok(out: &Output) {
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The backups a save in place left in `dir`, by name.
pub fn backups(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.contains(".bak-"))
        .collect();
    names.sort();
    names
}

/// Whether `out` failed for want of a Stellaris install, which skips the test unless
/// `SGF_REQUIRE_INSTALL` is set.
pub fn without_install(out: &Output) -> bool {
    let missing = String::from_utf8_lossy(&out.stderr).contains("no Stellaris install found");
    let required = std::env::var_os("SGF_REQUIRE_INSTALL").is_some_and(|v| !v.is_empty());
    assert!(!(missing && required), "SGF_REQUIRE_INSTALL is set");
    if missing {
        eprintln!("skipped: no Stellaris install");
    }
    missing
}

/// Run `sgf` with `args` and `-o` a new file, expecting success; what it printed and the file.
pub fn edited(args: &[&str]) -> (String, tempfile::TempPath) {
    edited_by(sgf, args)
}

/// [`edited`] through `run`, such as [`apply`].
pub fn edited_by(run: impl Fn(&[&str]) -> Output, args: &[&str]) -> (String, tempfile::TempPath) {
    let out = tempfile::Builder::new()
        .suffix(".sav")
        .tempfile()
        .expect("a temporary file")
        .into_temp_path();
    let mut args = args.to_vec();
    args.extend(["-o", out.to_str().expect("a UTF-8 path")]);
    let out_run = run(&args);
    ok(&out_run);
    (stdout(&out_run), out)
}

/// An edit file for `sgf apply` that holds `op`.
pub fn edit(op: &serde_json::Value) -> tempfile::TempPath {
    let file = tempfile::Builder::new()
        .suffix(".json")
        .tempfile()
        .expect("a temporary file");
    std::fs::write(file.path(), op.to_string()).expect("write the edit");
    file.into_temp_path()
}

/// `AddSystemFromSpec` for the spec at `path`, as an edit file's op.
pub fn add_system_op(path: &str) -> serde_json::Value {
    let spec: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("read the spec"))
            .expect("the spec as JSON");
    serde_json::json!({ "type": "AddSystemFromSpec", "spec": spec })
}

/// A save in a temporary folder of its own.
pub struct SampleCopy {
    path: PathBuf,
    _dir: TempDir,
}

impl SampleCopy {
    pub fn of(doc: &Document) -> Self {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("copy.sav");
        doc.save_as(&path).expect("save the copy");
        Self { path, _dir: dir }
    }

    pub fn path(&self) -> &str {
        self.path.to_str().expect("a UTF-8 path")
    }
}

/// A copy of the 4.5 sample with, in each named top-level section, the one `from` made `to`.
pub fn broken(patches: &[(&str, &str, &str)]) -> SampleCopy {
    let mut doc = Document::load(SAMPLE_4_5).expect("load the sample");
    for &(section, from, to) in patches {
        let span = doc.index().section(section).expect("the section").stmt;
        let text = String::from_utf8(span.slice(doc.original()).to_vec()).expect("utf-8");
        assert_eq!(text.matches(from).count(), 1, "{from:?} once");
        doc.replace(span, text.replacen(from, to, 1).into_bytes())
            .expect("replace");
    }
    SampleCopy::of(&doc)
}
