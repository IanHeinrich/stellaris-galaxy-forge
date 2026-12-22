//! `compat/known-problems.json` held to more than the app asks of it: the app skips an entry
//! it cannot read, so a typo there would leave a broken edit on. `compat/patch-topics.md`,
//! from which entries are written, names every op one can turn off.

use std::collections::BTreeSet;
use std::path::Path;

use semver::{Op as Compare, Version, VersionReq};
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::{Value, json};
use sgf_core::ops::Op;
use sgf_core::ops::switches::{OpSwitches, Skipped};
use strum::VariantNames;

use crate::common::examples::one_of_each;

/// The file's fields, read from its text because a [`Value`] keeps the last of two and says
/// nothing.
#[derive(Deserialize)]
#[allow(dead_code)]
struct Fields {
    format: IgnoredAny,
    checked: Option<IgnoredAny>,
    problems: Vec<ProblemFields>,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct ProblemFields {
    ops: Option<IgnoredAny>,
    game: Option<IgnoredAny>,
    save: Option<IgnoredAny>,
    app: Option<IgnoredAny>,
    content: Option<IgnoredAny>,
    level: Option<IgnoredAny>,
    harm: Option<IgnoredAny>,
    title: Option<IgnoredAny>,
    issue: Option<IgnoredAny>,
}

fn compat(file: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../compat")
        .join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The ops only undo writes, which no entry can turn off.
fn inverse_only() -> BTreeSet<&'static str> {
    one_of_each()
        .iter()
        .filter(|example| example.op().reach().inverse_only)
        .map(|example| example.name())
        .collect()
}

/// Whether `range` leaves out the versions below some version.
fn has_lower_bound(range: &VersionReq) -> bool {
    range
        .comparators
        .iter()
        .any(|comparator| !matches!(comparator.op, Compare::Less | Compare::LessEq))
}

/// The ranges `entry` gives for `field`, those that parse.
fn ranges(entry: &Value, field: &str) -> Vec<VersionReq> {
    let texts: Vec<&str> = match &entry[field] {
        Value::String(range) => vec![range],
        Value::Array(ranges) => ranges.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    texts
        .into_iter()
        .filter_map(|range| VersionReq::parse(range).ok())
        .collect()
}

/// What is wrong with the file `text` on Galaxy Forge `app`, a line each.
fn mistakes(text: &str, app: &str) -> Vec<String> {
    let app = Version::parse(app).expect("a version");
    let switches = match OpSwitches::parse(text) {
        Ok(switches) => switches,
        Err(e) => return vec![e.to_string()],
    };
    let file: Value = serde_json::from_str(text).expect("it parsed above");
    let problems = file["problems"].as_array().expect("it parsed above");
    let mut found = Vec::new();
    for field in file.as_object().expect("it parsed above").keys() {
        if !["format", "checked", "problems"].contains(&field.as_str()) {
            found.push(format!("unknown field {field}"));
        }
    }
    let checked = switches
        .checked()
        .and_then(|checked| Version::parse(checked).ok());
    if checked.is_none() {
        found.push("checked is not a version such as 4.6.2".to_owned());
    }
    for skipped in switches.skipped() {
        match skipped {
            Skipped::Entry { index, reason } => found.push(format!("problem {index}: {reason}")),
            Skipped::Op { index, name } => {
                // An entry for older versions may name an op since renamed.
                let app_ranges = ranges(&problems[*index], "app");
                if app_ranges.is_empty() || app_ranges.iter().any(|range| range.matches(&app)) {
                    found.push(format!("problem {index}: no op {name}"));
                }
            }
        }
    }
    if let Err(e) = serde_json::from_str::<Fields>(text)
        && e.to_string().contains("duplicate field")
    {
        found.push(e.to_string());
    }
    let inverse_only = inverse_only();
    for (index, problem) in problems.iter().enumerate() {
        for name in problem["ops"].as_array().into_iter().flatten() {
            if name
                .as_str()
                .is_some_and(|name| inverse_only.contains(name))
            {
                found.push(format!("problem {index}: only undo writes {name}"));
            }
        }
        if problem["ops"].as_array().is_some_and(Vec::is_empty) {
            found.push(format!("problem {index}: no ops"));
        }
        if problem["title"]
            .as_str()
            .is_some_and(|t| t.trim().is_empty())
        {
            found.push(format!("problem {index}: no title"));
        }
        if problem["content"]
            .as_str()
            .is_some_and(|c| c.trim().is_empty())
        {
            found.push(format!("problem {index}: content is blank"));
        }
        let unchecked = problem["harm"] == "unchecked";
        if problem["issue"] == 0 || (problem["issue"].is_null() && !unchecked) {
            found.push(format!("problem {index}: no issue"));
        }
        let reaches_checked = |range: &VersionReq| {
            !has_lower_bound(range) || checked.as_ref().is_some_and(|v| range.matches(v))
        };
        if unchecked && ranges(problem, "game").iter().any(reaches_checked) {
            found.push(format!(
                "problem {index}: an unchecked game range reaches versions already checked"
            ));
        }
        for field in ["game", "save", "app"] {
            let bare = ranges(problem, field)
                .into_iter()
                .flat_map(|range| range.comparators)
                .any(|comparator| comparator.op == Compare::Caret);
            if bare {
                found.push(format!(
                    "problem {index}: {field} has a bare version, which also matches later ones"
                ));
            }
        }
    }
    found
}

#[test]
fn the_known_problems_file_has_no_mistakes() {
    let found = mistakes(&compat("known-problems.json"), sgf_core::VERSION);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn a_mistake_in_the_known_problems_file_is_named() {
    let good = json!({
        "ops": ["DeleteMegastructure"],
        "game": [">=4.6, <4.6.3", "4.7.*"],
        "app": ["<0.33.0"],
        "level": "off",
        "harm": "crash",
        "title": "Deleting a megastructure",
        "issue": 317,
    });
    let check = |change: &dyn Fn(&mut Value)| {
        let mut entry = good.clone();
        change(&mut entry);
        let file = json!({ "format": 1, "checked": "4.6.2", "problems": [entry] });
        mistakes(&file.to_string(), "0.31.2")
    };
    assert_eq!(check(&|_| {}), Vec::<String>::new());
    assert_eq!(
        check(&|entry| {
            entry["ops"] = json!(["DemolishMegastructure"]);
            entry["app"] = json!(["<0.30.0"]);
        }),
        Vec::<String>::new(),
        "an entry for older versions may name an op since renamed"
    );
    let guess = |game: Value| {
        check(&move |entry: &mut Value| {
            entry["harm"] = json!("unchecked");
            entry["game"] = game.clone();
            entry.as_object_mut().expect("an entry").remove("issue");
        })
    };
    assert_eq!(guess(json!([">=4.7"])), Vec::<String>::new());

    let set = |field: &'static str, value: Value| {
        check(&move |entry: &mut Value| entry[field] = value.clone())
    };
    let without = |field: &'static str| {
        check(&move |entry: &mut Value| {
            entry.as_object_mut().expect("an entry").remove(field);
        })
    };
    for (found, expected) in [
        (
            set("ops", json!(["DeleteMegastucture"])),
            "no op DeleteMegastucture",
        ),
        (set("ops", json!([])), "no ops"),
        (set("gaem", json!([">=4.7"])), "unknown field `gaem`"),
        (set("game", json!([">=4.x.y"])), "range \">=4.x.y\""),
        (set("save", json!([])), "an empty list of version ranges"),
        (set("game", json!(["4.6.2"])), "game has a bare version"),
        (set("level", json!("of")), "unknown variant `of`"),
        (set("harm", json!("crashes")), "unknown variant `crashes`"),
        (set("title", json!(" ")), "no title"),
        (set("issue", json!(0)), "no issue"),
        (without("title"), "missing field `title`"),
        (without("issue"), "no issue"),
        (set("issue", Value::Null), "no issue"),
        (set("game", Value::Null), "expected a version range"),
        (set("save", Value::Null), "expected a version range"),
        (set("app", Value::Null), "expected a version range"),
        (set("content", Value::Null), "invalid type: null"),
        (set("content", json!(" ")), "content is blank"),
        (
            set("ops", json!(["RestoreEntities"])),
            "only undo writes \"RestoreEntities\"",
        ),
        (guess(json!(["<4.8"])), "reaches versions already checked"),
        (guess(json!(["<4.6"])), "reaches versions already checked"),
        (guess(json!([">=4.0"])), "reaches versions already checked"),
        (
            guess(json!([">=4.7", "*"])),
            "reaches versions already checked",
        ),
        (
            check(&|entry| {
                entry["harm"] = json!("unchecked");
                entry.as_object_mut().expect("an entry").remove("game");
            }),
            "an unchecked problem needs a game range",
        ),
        (without("ops"), "missing field `ops`"),
    ] {
        let [found] = &found[..] else {
            panic!("one mistake for {expected:?}, found {found:?}");
        };
        assert!(found.contains(expected), "{found}: expected {expected}");
    }
    assert_eq!(
        mistakes(
            r#"{ "format": 1, "problem": [], "problems": [] }"#,
            "0.31.2"
        ),
        [
            "unknown field problem",
            "checked is not a version such as 4.6.2"
        ]
    );
    let twice = json!({ "format": 1, "checked": "4.6.2", "problems": [good] })
        .to_string()
        .replace(r#""level":"off""#, r#""level":"off","level":"warn""#);
    let found = mistakes(&twice, "0.31.2");
    assert!(
        matches!(&found[..], [found] if found.contains("duplicate field `level`")),
        "{found:?}"
    );
    assert_eq!(mistakes("{ \"format\": 1,", "0.31.2").len(), 1);
}

#[test]
fn the_patch_topics_name_every_op_an_entry_can_turn_off() {
    let topics = compat("patch-topics.md");
    let named: BTreeSet<&str> = topics.split('`').skip(1).step_by(2).collect();
    let mut left_out = inverse_only();
    left_out.insert("Batch");
    let wanted: BTreeSet<&str> = Op::VARIANTS
        .iter()
        .copied()
        .filter(|name| !left_out.contains(name))
        .collect();
    let missing: Vec<_> = wanted.difference(&named).collect();
    let wrong: Vec<_> = named.difference(&wanted).collect();
    assert!(
        missing.is_empty(),
        "compat/patch-topics.md: add these ops under each topic whose patch notes could break \
         them: {missing:?}"
    );
    assert!(
        wrong.is_empty(),
        "compat/patch-topics.md: these are not ops an entry can turn off: {wrong:?}"
    );
}
