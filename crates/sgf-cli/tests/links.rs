//! `sgf links`. The late save's list is what `scripts/game-update.sh` holds a new version's late
//! save against.

use std::path::{Path, PathBuf};

use crate::common::{SAMPLE_4_6, ok, sgf, stdout};

const SAMPLE_4_6_LATE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.6-late.sav");

/// `UPDATE_LINKS=1` writes the committed list anew.
fn assert_lists(sample: &str, name: &str) {
    let out = sgf(&["links", sample]);
    ok(&out);
    let listed = stdout(&out).replace("\r\n", "\n");
    let committed: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    if std::env::var_os("UPDATE_LINKS").is_some() {
        std::fs::write(&committed, &listed).expect("write the list");
    }
    let expected = std::fs::read_to_string(&committed).expect("read the list");
    let new: Vec<_> = (listed.lines())
        .filter(|line| !expected.lines().any(|had| had == *line))
        .collect();
    assert_eq!(new, Vec::<&str>::new(), "lines {name} lacks");
    assert_eq!(listed, expected, "{name}");
}

#[test]
fn links_of_the_day_one_sample_are_as_committed() {
    assert_lists(SAMPLE_4_6, "links-4.6-day-one.txt");
}

#[test]
fn links_of_the_late_sample_are_as_committed() {
    assert_lists(SAMPLE_4_6_LATE, "links-4.6-late.txt");
}
