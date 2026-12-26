use std::path::Path;

use super::*;

#[derive(Deserialize)]
struct Cases {
    messages: HashMap<String, Text>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    locale: String,
    key: String,
    #[serde(default)]
    args: BTreeMap<String, MessageArg>,
    expected: String,
}

#[test]
fn formats_the_shared_english_cases_as_the_app_does() {
    let cases: Cases = serde_json::from_str(include_str!(
        "../../../../app/src/lib/i18n/formatCases.json"
    ))
    .expect("formatCases.json parses");
    let english: Vec<&Case> = cases.cases.iter().filter(|c| c.locale == "en").collect();
    assert!(!english.is_empty());
    for case in english {
        let formatted = format(&|key| cases.messages.get(key), &case.key, &case.args);
        assert_eq!(formatted, case.expected, "{}", case.key);
    }
}

#[test]
fn sends_args_as_the_app_reads_them() {
    let message = Message::new("core.text")
        .count(2)
        .arg("radius", 2.5)
        .arg("inner", Message::new("core.sentence"))
        .arg("names", MessageList::and(["Sol", "Vega"]));
    let json = serde_json::to_string(&message).expect("serialises");
    assert_eq!(
        json,
        r#"{"key":"core.text","args":{"inner":{"key":"core.sentence"},"n":2,"names":{"join":"and","items":["Sol","Vega"]},"radius":2.5}}"#
    );
    assert_eq!(
        serde_json::from_str::<Message>(&json).expect("deserialises"),
        message
    );
}

#[test]
fn reads_a_bare_string_as_its_text() {
    let read: Message = serde_json::from_str(r#""Moved Sol""#).expect("deserialises");
    assert_eq!(read.key, TEXT);
    assert_eq!(read.to_string(), "Moved Sol");
}

#[test]
fn formats_a_long_list() {
    let names = (0..20_000).map(|id| format!("system #{id}"));
    let list = Message::listed(MessageList::and(names)).expect("a list");
    assert!(
        list.to_string()
            .ends_with("system #19998 and system #19999")
    );
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "{text} in core.sentence")]
fn showing_a_message_without_its_argument_panics_in_a_debug_build() {
    let nested = MessageList::comma([Message::new("core.sentence")]);
    Message::listed(nested).expect("a list").to_string();
}

/// Every key the crates and the app's shell can send, found as a string literal
/// `"<area>.<rest>"` whose area names a file in `locales/en`, since keys are written out at
/// the call that sends them.
#[test]
fn every_key_the_crates_send_has_an_english_message() {
    let english = english();
    let areas: Vec<String> = ENGLISH_FILES
        .iter()
        .map(|(file, _)| file.trim_end_matches(".json").to_owned())
        .collect();
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut keys = Vec::new();
    for entry in std::fs::read_dir(&crates).expect("crates/") {
        let src = entry.expect("a crate").path().join("src");
        if src.is_dir() {
            literal_keys(&src, &areas, &mut keys);
        }
    }
    literal_keys(&crates.join("../app/src-tauri/src"), &areas, &mut keys);
    assert!(keys.iter().any(|(_, key)| key.starts_with("ops.")));
    let missing: Vec<String> = keys
        .iter()
        .filter(|(_, key)| !english.contains_key(key))
        .map(|(file, key)| format!("{key} in {file}"))
        .collect();
    assert!(missing.is_empty(), "no English message for {missing:#?}");
    let ordinal: Vec<&String> = keys
        .iter()
        .map(|(_, key)| key)
        .filter(|key| matches!(&english[*key], Text::Plural(forms) if forms.contains_key("type")))
        .collect();
    assert!(
        ordinal.is_empty(),
        "only the app picks an ordinal form, so the core sends none: {ordinal:#?}"
    );
}

fn literal_keys(dir: &Path, areas: &[String], keys: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).expect("a source folder") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            literal_keys(&path, areas, keys);
            continue;
        }
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).expect("a source file");
        for (at, _) in source.match_indices('"') {
            let rest = &source[at + 1..];
            let len = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
                .unwrap_or(rest.len());
            let (candidate, after) = rest.split_at(len);
            let Some((area, tail)) = candidate.split_once('.') else {
                continue;
            };
            if after.starts_with('"') && !tail.is_empty() && areas.iter().any(|a| a == area) {
                keys.push((path.display().to_string(), candidate.to_owned()));
            }
        }
    }
}
