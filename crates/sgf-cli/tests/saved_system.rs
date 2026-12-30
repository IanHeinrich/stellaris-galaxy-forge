//! `sgf save-system`, and `sgf add-system --file` of what it wrote.

use std::path::{Path, PathBuf};
use std::process::Output;

use sgf_core::ops::{BodyMarks, BodyName, BodySpec, MegastructureDismantle};
use sgf_core::saved_system::{KeptSystem, LayoutFlags, SavedSystem};
use sgf_core::session::Session;
use tempfile::TempDir;

use crate::common::{BARE_INSTALL, SAMPLE_4_5_LATE, SAMPLE_4_6_LATE, SCENARIO, ok, sgf, stdout};

/// The first format's sample file: a binary with a planet of its own name.
const FIRST: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/saved-system-1.json"
);
/// Free ground in the late 4.6 sample.
const AT: (f64, f64) = (12.0, -250.0);

fn text(path: &Path) -> &str {
    path.to_str().expect("a UTF-8 path")
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// `sgf save-system` of `system` of the late 4.5 sample; what it printed and the file.
fn save_system(dir: &TempDir, system: &str) -> (Output, PathBuf) {
    let file = dir.path().join("kept.json");
    let args = ["save-system", SAMPLE_4_5_LATE, "--system", system];
    let out = sgf(&[&args[..], &["--no-mods", "-o", text(&file)]].concat());
    ok(&out);
    (out, file)
}

/// `sgf add-system --file` to the late 4.6 sample; what it printed and the save.
fn add_file(dir: &TempDir, file: &Path, extra: &[&str]) -> (Output, PathBuf) {
    let sav = dir.path().join("added.sav");
    let args = ["add-system", SAMPLE_4_6_LATE, "--file", text(file)];
    let rest = ["--at", "12,-250", "--no-mods", "-o", text(&sav)];
    (sgf(&[&args[..], &rest, extra].concat()), sav)
}

/// The system of the save at `path` that stands at [`AT`], read back.
fn read_back(path: &Path, flags: &LayoutFlags) -> KeptSystem {
    let session = Session::open(path).expect("open the written save");
    let systems = &session.graph().systems;
    let id = systems
        .values()
        .find(|s| (s.x, s.y) == AT)
        .expect("a system where it was put")
        .id;
    session
        .save("errors.doing.keep_system")
        .expect("a save")
        .keep_system(
            id,
            &MegastructureDismantle::default(),
            flags,
            &BodyMarks::default(),
        )
        .expect("the added system")
        .system
}

/// Every flag of `system`, which its layout sets.
fn flags_of(system: &KeptSystem) -> LayoutFlags {
    fn of(body: &BodySpec, flags: &mut Vec<String>) {
        flags.extend(body.flags.iter().cloned());
        body.moons.iter().for_each(|moon| of(moon, flags));
    }
    let mut planet = Vec::new();
    of(&system.star, &mut planet);
    system.planets.iter().for_each(|body| of(body, &mut planet));
    LayoutFlags {
        star: system.flags.clone(),
        planet,
        ..LayoutFlags::default()
    }
}

/// Round where `body` stands, since a save holds a point to five decimals.
fn rounded(body: &mut BodySpec) {
    body.orbit = (body.orbit * 1e3).round();
    body.angle = (body.angle * 1e3).round();
    body.moons.iter_mut().for_each(rounded);
}

fn kept(path: &Path) -> SavedSystem {
    SavedSystem::from_json(&std::fs::read(path).expect("read the file")).expect("a saved system")
}

#[test]
fn a_system_saved_from_one_save_is_added_to_another_whole() {
    let dir = tempfile::tempdir().unwrap();
    let (out, file) = save_system(&dir, "0");
    let said = stdout(&out);
    assert!(
        said.contains("1 star, 5 planets, 3 moons, 0 asteroids, 0 belts"),
        "{said}"
    );
    for line in ["1 colony", "3 starbases", "1 fleet"] {
        assert!(said.contains(&format!("left behind: {line}\n")), "{said}");
    }
    // Its Dyson Swarm, Grand Archive and relay come only when an install tells what they are.
    let whole = said.contains(", 3 megastructures\n");
    let left = said.contains("left behind: 3 megastructures\n");
    assert!(whole != left, "{said}");
    assert!(said.contains(&format!("wrote {}", text(&file))), "{said}");
    let saved = kept(&file);
    assert!(saved.game.contains("v4.5"), "{}", saved.game);
    let date: Vec<usize> = saved.saved.split('-').map(str::len).collect();
    assert_eq!(date, [4, 2, 2], "{}", saved.saved);

    let (out, sav) = add_file(&dir, &file, &["--name", "Ian's Rest", "--lane", "1"]);
    ok(&out);
    let said = stdout(&out);
    assert!(said.contains("Added Ian's Rest #"), "{said}");
    assert!(said.contains(" and 1 lane"), "{said}");
    assert_eq!(sgf(&["validate", text(&sav)]).status.code(), Some(0));
    let mut expected = saved.system;
    assert_eq!(expected.megastructures.len(), if whole { 3 } else { 0 });
    let rows = Session::open(&sav).expect("open the written save");
    let details = rows.details().expect("details");
    let at = rows.graph().systems.values().find(|s| (s.x, s.y) == AT);
    let raw = details
        .raw(at.expect("the added system").id)
        .expect("its details");
    assert_eq!(raw.megastructures.len(), expected.megastructures.len());
    expected.megastructures.clear();
    expected.name = BodyName::Typed("Ian's Rest".to_owned());
    let mut added = read_back(&sav, &flags_of(&expected));
    // An install may replace the layout it lacks.
    added.initializer.clone_from(&expected.initializer);
    for system in [&mut added, &mut expected] {
        system.planets.iter_mut().for_each(rounded);
    }
    assert_eq!(added, expected);
}

/// A habitat comes with or without an install.
#[test]
fn a_habitat_comes_without_its_colony() {
    let dir = tempfile::tempdir().unwrap();
    let (out, file) = save_system(&dir, "43");
    let said = stdout(&out);
    assert!(said.contains(", 1 habitat, "), "{said}");
    assert!(said.contains("left behind: 1 colony\n"), "{said}");
    let (out, sav) = add_file(&dir, &file, &[]);
    ok(&out);
    assert!(stdout(&out).contains("1 habitat"), "{}", stdout(&out));
    assert_eq!(sgf(&["validate", text(&sav)]).status.code(), Some(0));
}

/// The sections of a ring world come with or without an install, which its ruin needs.
#[test]
fn a_ring_world_comes_without_its_colonies() {
    let dir = tempfile::tempdir().unwrap();
    let (out, file) = save_system(&dir, "474");
    let said = stdout(&out);
    assert!(said.contains(", 9 ring world sections, "), "{said}");
    assert!(said.contains("3 colonies"), "{said}");
    let (out, sav) = add_file(&dir, &file, &[]);
    ok(&out);
    assert!(stdout(&out).contains("1 ring world"), "{}", stdout(&out));
    assert_eq!(sgf(&["validate", text(&sav)]).status.code(), Some(0));
}

#[test]
fn a_file_keeps_its_names_without_a_new_one() {
    let dir = tempfile::tempdir().unwrap();
    let (out, sav) = add_file(&dir, Path::new(FIRST), &[]);
    ok(&out);
    let added = read_back(&sav, &LayoutFlags::default());
    assert_eq!(added.name, BodyName::Typed("O'Neill's Reach".to_owned()));
    let planet = added.planets[0].name.as_ref().expect("a name of its own");
    assert_eq!(planet.name.text(), "New Hope's End");
}

#[test]
fn a_file_that_is_no_saved_system_is_refused_by_name() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("bad.json");
    for (held, why) in [
        ("not json", "isn't a Galaxy Forge system."),
        (
            "{ \"format\": 99 }",
            "was saved by a newer version of Galaxy Forge.",
        ),
    ] {
        std::fs::write(&file, held).unwrap();
        let (out, sav) = add_file(&dir, &file, &[]);
        assert_eq!(out.status.code(), Some(1));
        let said = stderr(&out);
        assert!(
            said.contains(&format!("\"{}\" {why}", text(&file))),
            "{said}"
        );
        assert!(!sav.exists());
    }
    std::fs::write(&file, " ".repeat(2 * 1024 * 1024)).unwrap();
    let said = stderr(&add_file(&dir, &file, &[]).0);
    assert!(
        said.contains("too large to be a Galaxy Forge system"),
        "{said}"
    );
}

#[test]
fn what_the_install_lacks_is_warned_of_with_its_mod_and_still_added() {
    let dir = tempfile::tempdir().unwrap();
    let mut saved = kept(Path::new(FIRST));
    saved.system.planets[0].class = "pc_not_here".to_owned();
    saved
        .mods
        .insert("pc_not_here".to_owned(), "Far Stars".to_owned());
    let file = dir.path().join("modded.json");
    std::fs::write(&file, saved.to_json()).unwrap();
    let bare = BARE_INSTALL.to_str().expect("a UTF-8 path");
    let (out, sav) = add_file(&dir, &file, &["--install", bare]);
    ok(&out);
    let said = stderr(&out);
    let warning = "warning: planet class pc_not_here is not in your game data (from Far Stars)\n";
    assert_eq!(
        said.replace("\r\n", "\n").matches(warning).count(),
        1,
        "{said}"
    );
    assert_eq!(
        read_back(&sav, &LayoutFlags::default()).planets[0].class,
        "pc_not_here"
    );
}

#[test]
fn a_file_takes_the_place_of_every_rolling_option() {
    let dir = tempfile::tempdir().unwrap();
    for rolling in [
        &["--seed", "1"][..],
        &["--star-class", "sc_g"],
        &["--layout", "basic_init_01"],
        &["--cluster", "junk_ratlings"],
        &["--print-spec"],
        &["--then-reroll", "2"],
        &["--random-binary"],
        &["--random-trinary"],
        &["--arrangement", "binary_init_02", "--stars", "pc_g_star"],
    ] {
        let (out, sav) = add_file(&dir, Path::new(FIRST), rolling);
        assert_eq!(out.status.code(), Some(2), "{rolling:?}");
        assert!(stderr(&out).contains("cannot be used with"), "{rolling:?}");
        assert!(!sav.exists());
    }
}

#[test]
fn a_scenario_has_no_system_to_save() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("kept.json");
    let out = sgf(&["save-system", SCENARIO, "--system", "0", "-o", text(&file)]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).contains("this command reads saves only"));
    assert!(!file.exists());
}
