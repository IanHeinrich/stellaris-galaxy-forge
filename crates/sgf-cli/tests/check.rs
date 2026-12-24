//! `sgf check`.
use sgf_core::document::Document;

use crate::common::{SAMPLE, SAMPLE_4_5, SCENARIO, SampleCopy, broken, sgf, stdout};

const ISSUES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/issues.sav");

/// The sample with cluster 3 naming a system that is not there.
fn broken_cluster() -> SampleCopy {
    broken(&[(
        "clusters",
        "\t\t\t12 27 42 43 45",
        "\t\t\t999 12 27 42 43 45",
    )])
}

/// What `sgf check` prints for `args`, once it exits `code`.
fn check(args: &[&str], code: i32) -> String {
    let out = sgf(&[&["check"], args].concat());
    let text = stdout(&out);
    assert_eq!(
        out.status.code(),
        Some(code),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    text
}

/// A copy of the 4.5 sample with `from` made `to` throughout one top-level section.
fn renamed(section: &str, from: &str, to: &str) -> SampleCopy {
    let mut doc = Document::load(SAMPLE_4_5).expect("load the sample");
    let span = doc.index().section(section).expect("the section").stmt;
    let text = String::from_utf8(span.slice(doc.original()).to_vec()).expect("utf-8");
    doc.replace(span, text.replace(from, to).into_bytes())
        .expect("replace");
    SampleCopy::of(&doc)
}

#[test]
fn check_lists_a_required_key_the_save_lacks() {
    let copy = renamed("galactic_object", "star_class=", "star_klass=");
    let line = "\nunfamiliar: the editor does not know this shape\n  \
                no galactic_object has star_class\ncheck: ";
    let out = sgf(&["check", copy.path()]);
    assert!(stdout(&out).contains(line), "{}", stdout(&out));

    let out = sgf(&["check", copy.path(), "--json"]);
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON");
    assert_eq!(
        report["unfamiliar"],
        serde_json::json!(["no galactic_object has star_class"])
    );

    let out = sgf(&["check", copy.path(), "--against", copy.path()]);
    assert!(
        stdout(&out).contains("\nunfamiliar: none\n"),
        "{}",
        stdout(&out)
    );
}

#[test]
fn check_passes_a_vanilla_save_and_its_warnings() {
    let text = check(&[SAMPLE], 0);
    for line in [
        "\nroundtrip: byte-identical (",
        "\nvalidate: 1 warning(s), 0 error(s), 2 note(s) (",
        "\n  warning system_isolated: system 790",
        "\nreferences: 0 warning(s), 0 error(s), 0 note(s) from ",
        "\nunfamiliar: none\ncheck: passed\n",
    ] {
        assert!(text.contains(line), "{line:?} in {text}");
    }
}

#[test]
fn check_fails_a_save_with_validator_errors() {
    let text = check(&[ISSUES], 1);
    assert!(text.contains("\n  error lane_self: "), "{text}");
    assert!(text.ends_with("\ncheck: failed\n"), "{text}");
    let last_error = text.rfind("\n  error ").expect("an error");
    let first_warning = text.find("\n  warning ").expect("a warning");
    assert!(last_error < first_warning, "errors come first: {text}");
}

#[test]
fn check_fails_a_broken_reference_and_passes_a_mismatch() {
    let text = check(&[broken_cluster().path()], 1);
    assert!(
        text.contains(
            "\n  error reference_broken: clusters 3: objects names galactic_object 999, \
             which the save does not hold.\n"
        ),
        "{text}"
    );

    let counter = broken(&[("last_created_system", "=600", "=599")]);
    let text = check(&[counter.path()], 0);
    assert!(
        text.contains("\n  warning reference_mismatch: last_created_system is 599"),
        "{text}"
    );
}

#[test]
fn against_reports_only_what_the_original_does_not_have() {
    let copy = broken_cluster();
    let copy = copy.path();
    let text = check(&[copy, "--against", SAMPLE_4_5], 1);
    assert_eq!(text.matches("\n  ").count(), 1, "{text}");
    assert!(text.contains("\n  error reference_broken: "), "{text}");

    let text = check(&[copy, "--against", copy], 0);
    assert!(!text.contains("\n  "), "{text}");

    let text = check(&[ISSUES, "--against", ISSUES], 0);
    assert!(!text.contains("\n  "), "{text}");
}

#[test]
fn against_knows_a_gap_again_once_the_ids_run_higher() {
    let gap = |added: &str, last: &str| {
        broken(&[
            (
                "galactic_object",
                "\n\t600=\n",
                &format!("{added}\n\t600=\n"),
            ),
            ("last_created_system", "=600", &format!("={last}")),
        ])
    };
    let before = gap("\n\t602=none", "602");
    let after = gap("\n\t602=none\n\t603=none", "603");
    let after = after.path();
    assert!(check(&[after], 1).contains("no entry for id 601"));
    check(&[after, "--against", before.path()], 0);
}

#[test]
fn json_holds_the_verdict_and_every_issue() {
    let copy = broken_cluster();
    let text = check(&[copy.path(), "--json"], 1);
    let report: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(report["passed"], false);
    assert_eq!(report["against"], serde_json::Value::Null);
    assert_eq!(report["roundtrip"]["identical"], true);
    assert!(report["references"]["seconds"].is_number());
    let issues = report["references"]["issues"].as_array().expect("a list");
    assert_eq!(issues.len(), 1, "{text}");
    assert_eq!(issues[0]["code"], "reference_broken");
    assert_eq!(issues[0]["severity"], "error");
    let message = &issues[0]["message"];
    assert_eq!(message["key"], "validation.references.missing");
}

#[test]
fn check_exits_2_on_a_file_that_is_no_save() {
    let text = check(&[SCENARIO], 2);
    assert!(text.contains("this command reads saves only"), "{text}");
    check(&["no-such-file.sav"], 2);
    check(&[SAMPLE, "--against", "no-such-file.sav"], 2);
}
