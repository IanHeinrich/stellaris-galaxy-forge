//! The capability sets the core writes into `app/src/generated/constants.ts`, against what the
//! commands report.
use serde_json::{Map, Value};

use crate::common::{SAMPLE_45, SCENARIO, open, webview};

const CAPABILITIES_TS: &str = include_str!("../../src/generated/constants.ts");

/// The `export const <name>: Capabilities = { … };` literal in the TS file, as JSON: its
/// keys quoted and the comma after each object's last field dropped.
fn ts_set(name: &str) -> Value {
    let head = format!("export const {name}: Capabilities = {{");
    let start = CAPABILITIES_TS
        .find(&head)
        .unwrap_or_else(|| panic!("constants.ts has no {name}"))
        + head.len();
    let body = &CAPABILITIES_TS[start..];
    let body = &body[..body.find("};").expect("the literal closes")];
    let mut json = String::from("{");
    for line in body.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        let line = match line.split_once(':') {
            Some((key, value)) => format!("\"{}\":{value}", key.trim()),
            None => line.to_owned(),
        };
        if line.starts_with('}') && json.ends_with(',') {
            json.pop();
        }
        json.push_str(&line);
    }
    if json.ends_with(',') {
        json.pop();
    }
    json.push('}');
    let set: Map<String, Value> =
        serde_json::from_str(&json).unwrap_or_else(|e| panic!("{name}: {e} in {json}"));
    Value::Object(set)
}

#[test]
fn the_app_holds_the_sets_the_documents_report() {
    let w = webview();
    let save = open(&w, SAMPLE_45).capabilities;
    assert_eq!(
        serde_json::to_value(save).unwrap(),
        ts_set("SAVE_CAPABILITIES")
    );

    let scenario = open(&w, SCENARIO).capabilities;
    assert_eq!(
        serde_json::to_value(scenario).unwrap(),
        ts_set("SCENARIO_CAPABILITIES")
    );
}
