//! `sgf details`.
use std::process::{Command, Stdio};

use crate::common::{MURA, SAMPLE_4_5, add_system_op, apply, edit, edited_by, ok, sgf, stdout};

#[test]
fn details_lists_the_resources_of_a_system_an_edit_added() {
    let op = edit(&add_system_op(MURA));
    let (_, path) = edited_by(apply, &[SAMPLE_4_5, op.to_str().unwrap()]);
    let out = sgf(&["details", path.to_str().unwrap(), "601"]);
    ok(&out);
    let details = stdout(&out);
    let resources = details
        .lines()
        .find_map(|line| line.strip_prefix("resources: "))
        .expect("the resources line");
    assert!(resources.contains("energy"), "Mura's d_energy_5: {details}");
}

/// The reader is gone before the save is read, as `| head` can be.
#[test]
fn a_reader_that_stops_early_is_no_error() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_sgf"))
        .args(["details", SAMPLE_4_5, "169"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run sgf");
    drop(child.stdout.take());
    let out = child.wait_with_output().expect("sgf ends");
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
    ok(&out);
}
