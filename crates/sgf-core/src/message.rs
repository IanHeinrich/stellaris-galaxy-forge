//! Text for the player as a message key and its arguments. The app formats a [`Message`] in the
//! player's language from `app/src/locales`; its `Display` is the core's one English formatter,
//! for the CLI, logs and snapshots, and follows `app/src/lib/i18n/format.ts`.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::sync::OnceLock;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use ts_rs::TS;

include!(concat!(env!("OUT_DIR"), "/locales_en.rs"));

/// The message that is its argument `text` alone.
const TEXT: &str = "core.text";

/// A message by its key in `app/src/locales/en`, with the arguments its placeholders take. A
/// plural message picks its form on the argument `n`. Read from a file, a bare string is its text.
#[derive(Clone, PartialEq, Serialize, TS)]
#[ts(export, rename = "MessageRef")]
pub struct Message {
    pub key: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub args: BTreeMap<String, MessageArg>,
}

/// An argument: a string as written, a number in the locale's digits, a message formatted in
/// turn, or a list of any of them.
#[derive(Clone, Debug, PartialEq, Deserialize, TS)]
#[ts(export)]
#[serde(untagged)]
pub enum MessageArg {
    Text(String),
    Number(f64),
    Message(Message),
    List(MessageList),
}

/// Arguments shown one after another, joined as the language joins a list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MessageList {
    pub join: ListJoin,
    pub items: Vec<MessageArg>,
}

/// How a list is joined: `a, b and c`, or `a, b, c`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ListJoin {
    And,
    Comma,
}

impl MessageList {
    /// `items` with "and" before the last, where the language says one.
    pub fn and<T: Into<MessageArg>>(items: impl IntoIterator<Item = T>) -> Self {
        Self::joined(ListJoin::And, items)
    }

    /// `items` joined by commas, with no "and" before the last.
    pub fn comma<T: Into<MessageArg>>(items: impl IntoIterator<Item = T>) -> Self {
        Self::joined(ListJoin::Comma, items)
    }

    fn joined<T: Into<MessageArg>>(join: ListJoin, items: impl IntoIterator<Item = T>) -> Self {
        Self {
            join,
            items: items.into_iter().map(Into::into).collect(),
        }
    }
}

impl Message {
    pub fn new(key: &'static str) -> Self {
        debug_assert!(
            english().contains_key(key),
            "no English for the message {key}"
        );
        Self {
            key: key.to_owned(),
            args: BTreeMap::new(),
        }
    }

    /// Text shown as it was written: a name, or what the operating system or a file said.
    pub fn text(text: impl Into<String>) -> Self {
        Self::new(TEXT).arg("text", text.into())
    }

    /// `self` with `value` for its placeholder `{name}`.
    pub fn arg(mut self, name: &'static str, value: impl Into<MessageArg>) -> Self {
        self.args.insert(name.to_owned(), value.into());
        self
    }

    /// A list where a message is asked for; `None` for an empty one.
    pub fn listed(list: MessageList) -> Option<Self> {
        (!list.items.is_empty()).then(|| Self::new(TEXT).arg("text", list))
    }

    /// `self` with the count `n` its plural form is chosen on.
    pub fn count(self, n: usize) -> Self {
        self.arg("n", n)
    }
}

impl From<String> for MessageArg {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<&str> for MessageArg {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<&String> for MessageArg {
    fn from(text: &String) -> Self {
        Self::Text(text.clone())
    }
}

impl From<usize> for MessageArg {
    fn from(n: usize) -> Self {
        Self::Number(n as f64)
    }
}

impl From<u32> for MessageArg {
    fn from(n: u32) -> Self {
        Self::Number(f64::from(n))
    }
}

impl From<i32> for MessageArg {
    fn from(n: i32) -> Self {
        Self::Number(f64::from(n))
    }
}

impl From<f64> for MessageArg {
    fn from(n: f64) -> Self {
        Self::Number(n)
    }
}

impl From<&Message> for MessageArg {
    fn from(message: &Message) -> Self {
        Self::Message(message.clone())
    }
}

impl From<Message> for MessageArg {
    fn from(message: Message) -> Self {
        Self::Message(message)
    }
}

impl From<MessageList> for MessageArg {
    fn from(list: MessageList) -> Self {
        Self::List(list)
    }
}

impl<'de> Deserialize<'de> for Message {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Written {
            Text(String),
            Message {
                key: String,
                #[serde(default)]
                args: BTreeMap<String, MessageArg>,
            },
        }
        Ok(match Written::deserialize(deserializer)? {
            Written::Text(text) => Self::text(text),
            Written::Message { key, args } => Self { key, args },
        })
    }
}

impl Serialize for MessageArg {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Text(text) => serializer.serialize_str(text),
            // A whole number goes as one, as the app's JSON writes it.
            Self::Number(n) if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 => {
                serializer.serialize_i64(*n as i64)
            }
            Self::Number(n) => serializer.serialize_f64(*n),
            Self::Message(message) => message.serialize(serializer),
            Self::List(list) => list.serialize(serializer),
        }
    }
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let english = english();
        debug_assert!(
            unfilled(self).is_empty(),
            "no argument for {:?}",
            unfilled(self)
        );
        f.write_str(&format(&|key| english.get(key), &self.key, &self.args))
    }
}

/// The placeholders of `message`, and of the messages in its arguments, with no argument.
fn unfilled(message: &Message) -> Vec<String> {
    let mut missing: Vec<String> = match english().get(&message.key) {
        Some(text) => text
            .forms()
            .flat_map(placeholders)
            .filter(|name| !message.args.contains_key(*name))
            .map(|name| format!("{{{name}}} in {}", message.key))
            .collect(),
        None => Vec::new(),
    };
    missing.extend(message.args.values().flat_map(unfilled_in));
    missing
}

fn unfilled_in(arg: &MessageArg) -> Vec<String> {
    match arg {
        MessageArg::Text(_) | MessageArg::Number(_) => Vec::new(),
        MessageArg::Message(message) => unfilled(message),
        MessageArg::List(list) => list.items.iter().flat_map(unfilled_in).collect(),
    }
}

/// A message equals text that is its English, so an assertion compares what the CLI prints.
impl PartialEq<str> for Message {
    fn eq(&self, other: &str) -> bool {
        let english = self.to_string();
        english == other
    }
}

impl PartialEq<&str> for Message {
    fn eq(&self, other: &&str) -> bool {
        self == *other
    }
}

impl PartialEq<String> for Message {
    fn eq(&self, other: &String) -> bool {
        self == other.as_str()
    }
}

/// A message's English text, so a debug print and an assertion read as the history does.
impl fmt::Debug for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.to_string(), f)
    }
}

/// A message as a language file writes it: its text, or one text per plural category.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Text {
    Plain(String),
    Plural(BTreeMap<String, String>),
}

impl Text {
    fn forms(&self) -> impl Iterator<Item = &str> {
        let (plain, plural) = match self {
            Self::Plain(text) => (Some(text.as_str()), None),
            Self::Plural(forms) => (None, Some(forms.values().map(String::as_str))),
        };
        plain.into_iter().chain(plural.into_iter().flatten())
    }
}

/// The name at the start of `text`, when `}` closes it: what follows a placeholder's `{`.
fn placeholder(text: &str) -> Option<&str> {
    let len = text
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(text.len());
    (len > 0 && text[len..].starts_with('}')).then(|| &text[..len])
}

/// The names `text` inserts, in order.
fn placeholders(text: &str) -> impl Iterator<Item = &str> {
    text.match_indices('{')
        .filter_map(|(open, _)| placeholder(&text[open + 1..]))
}

/// Every English message by key, read from the files `build.rs` embeds.
fn english() -> &'static HashMap<String, Text> {
    static ENGLISH: OnceLock<HashMap<String, Text>> = OnceLock::new();
    ENGLISH.get_or_init(|| {
        let mut all = HashMap::new();
        for (file, text) in ENGLISH_FILES {
            let messages: HashMap<String, Text> = serde_json::from_str(text)
                .unwrap_or_else(|e| panic!("app/src/locales/en/{file}: {e}"));
            all.extend(messages);
        }
        all
    })
}

/// The message `key` names, with `args` inserted. A placeholder with no argument stays as
/// written, and a key with no message reads as the key.
fn format<'a>(
    lookup: &dyn Fn(&str) -> Option<&'a Text>,
    key: &str,
    args: &BTreeMap<String, MessageArg>,
) -> String {
    let Some(message) = lookup(key) else {
        return key.to_owned();
    };
    let chosen = match message {
        Text::Plain(text) => text.as_str(),
        Text::Plural(forms) => {
            let category = match args.get("n") {
                Some(MessageArg::Number(n)) if english_number(n.abs()) == "1" => Some("one"),
                _ => None,
            };
            category
                .and_then(|category| forms.get(category))
                .or_else(|| forms.get("other"))
                .map_or("", String::as_str)
        }
    };
    let mut out = String::with_capacity(chosen.len());
    let mut rest = chosen;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match placeholder(after).and_then(|name| Some((name, args.get(name)?))) {
            Some((name, arg)) => {
                out.push_str(&format_arg(lookup, arg));
                rest = &after[name.len() + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn format_arg<'a>(lookup: &dyn Fn(&str) -> Option<&'a Text>, arg: &MessageArg) -> String {
    match arg {
        MessageArg::Text(text) => text.clone(),
        MessageArg::Number(n) => english_number(*n),
        MessageArg::Message(message) => format(lookup, &message.key, &message.args),
        MessageArg::List(list) => {
            let items: Vec<String> = list
                .items
                .iter()
                .map(|item| format_arg(lookup, item))
                .collect();
            english_list(list.join, &items)
        }
    }
}

/// `items` as English lists them: `a, b and c`, or `a, b, c`.
fn english_list(join: ListJoin, items: &[String]) -> String {
    match (join, items) {
        (ListJoin::And, [rest @ .., last]) if !rest.is_empty() => {
            format!("{} and {last}", rest.join(", "))
        }
        _ => items.join(", "),
    }
}

/// `1600` as English writes it, `1,600`: grouped in thousands, rounded to three decimals with
/// a half away from zero, and with no sign once it rounds to zero, as the app's `Intl` does.
fn english_number(n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_owned();
    }
    if n.is_infinite() {
        return if n < 0.0 { "-∞" } else { "∞" }.to_owned();
    }
    let written = rounded(n.abs());
    let (whole, decimals) = written.split_once('.').unwrap_or((&written, ""));
    let mut out = String::new();
    if n < 0.0 && (whole != "0" || !decimals.is_empty()) {
        out.push('-');
    }
    for (i, digit) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    if !decimals.is_empty() {
        out.push('.');
        out.push_str(decimals);
    }
    out
}

/// `n`, not negative, at most three decimals long. It rounds the digits `n` is written with,
/// because the binary fraction behind 1.0005 lies below the half.
fn rounded(n: f64) -> String {
    let written = n.to_string();
    let Some((whole, decimals)) = written.split_once('.') else {
        return written;
    };
    if decimals.len() <= 3 {
        return written;
    }
    let mut digits: Vec<u8> = whole.bytes().chain(decimals.bytes().take(3)).collect();
    if decimals.as_bytes()[3] >= b'5' {
        let nines = digits.iter().rev().take_while(|&&d| d == b'9').count();
        let carried = digits.len() - nines;
        digits[carried..].fill(b'0');
        match carried {
            0 => digits.insert(0, b'1'),
            at => digits[at - 1] += 1,
        }
    }
    let digits: String = digits.into_iter().map(char::from).collect();
    let (whole, decimals) = digits.split_at(digits.len() - 3);
    match decimals.trim_end_matches('0') {
        "" => whole.to_owned(),
        decimals => format!("{whole}.{decimals}"),
    }
}

#[cfg(test)]
mod tests {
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
        let cases: Cases =
            serde_json::from_str(include_str!("../../../app/src/lib/i18n/formatCases.json"))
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
            .filter(
                |key| matches!(&english[*key], Text::Plural(forms) if forms.contains_key("type")),
            )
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
}
