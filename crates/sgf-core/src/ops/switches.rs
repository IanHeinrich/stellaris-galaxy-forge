//! The edits the known problems file turns off (`compat/README.md`): reading the file, and
//! matching its entries to the versions and the op.

use semver::{Version, VersionReq};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use strum::VariantNames;
use ts_rs::TS;

use crate::format::save::version_numbers;
use crate::message::Message;
use crate::ops::{self, Applied, Kinds, Op};
use crate::projections::galaxy::GalaxyGraph;
use crate::views::DocumentKind;

/// The file format this version reads.
const FORMAT: u64 = 1;

/// The known problems file as read; empty by default, which turns nothing off.
#[derive(Debug, Clone, Default)]
pub struct OpSwitches {
    checked: Option<String>,
    entries: Vec<Entry>,
    skipped: Vec<Skipped>,
}

/// Why the whole file is unusable, for a log: the caller goes on as if there were no file.
#[derive(Debug, thiserror::Error)]
pub enum SwitchesError {
    #[error("the known problems file is not JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("the known problems file is not in format {FORMAT}")]
    Format,
    #[error("the known problems file has no list of problems")]
    NoProblems,
}

/// Something in the file this version cannot read, and so leaves out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Skipped {
    /// The whole entry at `index`.
    Entry { index: usize, reason: String },
    /// One op name of the entry at `index`, whose other ops stay.
    Op { index: usize, name: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ProblemLevel")]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// The edit still applies.
    Warn,
    /// The edit is refused.
    Off,
}

/// What the edit was seen to do to the save, or that nobody has looked yet, the worst first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export, rename = "ProblemHarm")]
#[serde(rename_all = "lowercase")]
pub enum Harm {
    Crash,
    Lost,
    Wrong,
    /// A guess for a new Stellaris version, so an entry with it gives `game`.
    Unchecked,
}

/// An entry of the file that is in force for the open document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct KnownProblem {
    /// Those the document's kind takes.
    pub ops: Vec<String>,
    /// The definition key or pattern the ops are limited to, which only the core matches;
    /// `None` for the ops whatever they name.
    pub content: Option<String>,
    pub level: Level,
    pub harm: Harm,
    pub title: String,
    pub issue: Option<u32>,
    /// The Stellaris version the entry matched; `None` when it is not about one.
    pub version: Option<String>,
    /// Whether the newest Galaxy Forge is without the problem.
    pub fixed_by_update: bool,
    /// What the player reads: why an edit turned off is refused, or the warning after one still
    /// on.
    pub message: Message,
}

/// The versions an entry is matched against, each `None` when unknown.
#[derive(Debug, Clone, Default)]
pub(crate) struct Versions {
    installed: Option<Version>,
    saved: Option<Version>,
    app: Option<Version>,
}

impl Versions {
    pub(crate) fn read(installed: Option<&str>, saved: &str, app: &str) -> Self {
        Self {
            installed: installed.and_then(read_version),
            saved: read_version(saved),
            app: read_version(app),
        }
    }

    /// The same install and app with a save written by `saved`.
    pub(crate) fn for_save(&self, saved: &str) -> Self {
        Self {
            saved: read_version(saved),
            ..self.clone()
        }
    }

    pub(crate) fn installed(&self) -> Option<String> {
        self.installed.as_ref().map(Version::to_string)
    }

    /// The installed version, or the save's when no install was found.
    fn game(&self) -> Option<&Version> {
        self.installed.as_ref().or(self.saved.as_ref())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    #[serde(rename = "ops")]
    names: Vec<String>,
    #[serde(skip)]
    ops: Vec<&'static str>,
    #[serde(default, deserialize_with = "given")]
    game: Option<Ranges>,
    #[serde(default, deserialize_with = "given")]
    save: Option<Ranges>,
    #[serde(default, deserialize_with = "given")]
    app: Option<Ranges>,
    #[serde(default, deserialize_with = "given")]
    content: Option<String>,
    level: Level,
    harm: Harm,
    title: String,
    issue: Option<u32>,
}

/// A field that narrows an entry. A `null` is refused rather than read as left out, which would
/// widen the entry to everything.
fn given<'de, D: Deserializer<'de>, T: Deserialize<'de>>(field: D) -> Result<Option<T>, D::Error> {
    T::deserialize(field).map(Some)
}

/// Version ranges, any of which may match.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "OneOrMany")]
struct Ranges(Vec<VersionReq>);

#[derive(Deserialize)]
#[serde(untagged, expecting = "expected a version range or a list of them")]
enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

impl TryFrom<OneOrMany> for Ranges {
    type Error = String;

    fn try_from(ranges: OneOrMany) -> Result<Self, String> {
        let ranges = match ranges {
            OneOrMany::One(range) => vec![range],
            OneOrMany::Many(ranges) => ranges,
        };
        if ranges.is_empty() {
            return Err("an empty list of version ranges".to_owned());
        }
        ranges
            .iter()
            .map(|range| VersionReq::parse(range).map_err(|e| format!("range {range:?}: {e}")))
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

impl Ranges {
    fn hold(&self, version: Option<&Version>) -> bool {
        version.is_some_and(|version| self.0.iter().any(|range| range.matches(version)))
    }
}

impl OpSwitches {
    /// Read the file, leaving out what this version does not know, so a file written for a
    /// newer version still turns off the rest.
    pub fn parse(text: &str) -> Result<Self, SwitchesError> {
        let file: Value = serde_json::from_str(text)?;
        if file.get("format").and_then(Value::as_u64) != Some(FORMAT) {
            return Err(SwitchesError::Format);
        }
        let problems = file
            .get("problems")
            .and_then(Value::as_array)
            .ok_or(SwitchesError::NoProblems)?;
        let mut switches = Self {
            checked: file
                .get("checked")
                .and_then(Value::as_str)
                .map(str::to_owned),
            ..Self::default()
        };
        for (index, problem) in problems.iter().enumerate() {
            match Entry::deserialize(problem) {
                Ok(entry) if entry.harm == Harm::Unchecked && entry.game.is_none() => {
                    switches.skipped.push(Skipped::Entry {
                        index,
                        reason: "an unchecked problem needs a game range".to_owned(),
                    });
                }
                Ok(entry) => switches.keep(index, entry),
                Err(e) => switches.skipped.push(Skipped::Entry {
                    index,
                    reason: e.to_string(),
                }),
            }
        }
        Ok(switches)
    }

    fn keep(&mut self, index: usize, mut entry: Entry) {
        for name in std::mem::take(&mut entry.names) {
            match Op::VARIANTS.iter().find(|&&known| known == name) {
                Some(known) => entry.ops.push(known),
                None => self.skipped.push(Skipped::Op { index, name }),
            }
        }
        if !entry.ops.is_empty() {
            self.entries.push(entry);
        }
    }

    /// The newest Stellaris version the edits were tested on, as the file words it.
    pub fn checked(&self) -> Option<&str> {
        self.checked.as_deref()
    }

    /// The Stellaris version `installed` as 4.7, when it is newer than [`Self::checked`] by its
    /// first two numbers. `None` too when either is unknown.
    pub fn newer_than_checked(&self, installed: &str) -> Option<String> {
        let checked = read_version(self.checked()?)?;
        let installed = read_version(installed)?;
        ((installed.major, installed.minor) > (checked.major, checked.minor))
            .then(|| format!("{}.{}", installed.major, installed.minor))
    }

    /// What [`Self::parse`] left out, in the order of the file.
    pub fn skipped(&self) -> &[Skipped] {
        &self.skipped
    }

    /// How many entries were read.
    pub fn count(&self) -> usize {
        self.entries.len()
    }

    /// The level and title of each entry in force for the Stellaris version `installed` and the
    /// Galaxy Forge version `app` with no document open, so without those about a save's version.
    pub fn in_force_without_a_document(
        &self,
        installed: Option<&str>,
        app: &str,
    ) -> Vec<(Level, &str)> {
        self.ranked(&Versions::read(installed, "", app))
            .into_iter()
            .map(|entry| (entry.level, entry.title.as_str()))
            .collect()
    }

    /// The entries in force that have an op a document of `kind` takes, the one that answers for
    /// an op before the others that name it.
    pub(crate) fn in_force(&self, versions: &Versions, kind: DocumentKind) -> Vec<KnownProblem> {
        self.ranked(versions)
            .into_iter()
            .map(|entry| entry.known(versions, kind))
            .filter(|problem| !problem.ops.is_empty())
            .collect()
    }

    /// The entry in force that covers `op`, an `off` one before a `warn` one.
    pub(crate) fn known(
        &self,
        versions: &Versions,
        kind: DocumentKind,
        graph: &GalaxyGraph,
        op: &Op,
    ) -> Option<KnownProblem> {
        self.ranked(versions)
            .into_iter()
            .find(|entry| entry.covers(graph, op))
            .map(|entry| entry.known(versions, kind))
    }

    /// The `off` entry in force that covers an edit already made, the one with the worst harm of
    /// several, by the ops it was made of then: the document may no longer hold what they name.
    pub(crate) fn turned_off_since(
        &self,
        versions: &Versions,
        kind: DocumentKind,
        applied: &Applied,
    ) -> Option<KnownProblem> {
        self.ranked(versions)
            .into_iter()
            .filter(|entry| entry.level == Level::Off)
            .filter(|entry| applied.every_op().any(|op| entry.names(op)))
            .min_by_key(|entry| entry.harm)
            .map(|entry| entry.known(versions, kind))
    }

    /// The entries in force: an `off` one before a `warn` one, then one that updating leaves in
    /// force before one it does not, since updating is suggested only when it helps, then what
    /// was seen before a guess.
    fn ranked(&self, versions: &Versions) -> Vec<&Entry> {
        let mut entries: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|entry| entry.applies_to(versions))
            .collect();
        entries.sort_by_key(|entry| {
            (
                entry.level == Level::Warn,
                entry.fixed_by_update(),
                entry.harm == Harm::Unchecked,
            )
        });
        entries
    }
}

impl Entry {
    fn applies_to(&self, versions: &Versions) -> bool {
        let holds = |ranges: &Option<Ranges>, version: Option<&Version>| {
            ranges.as_ref().is_none_or(|ranges| ranges.hold(version))
        };
        holds(&self.game, versions.game())
            && holds(&self.save, versions.saved.as_ref())
            && holds(&self.app, versions.app.as_ref())
    }

    /// The Stellaris version the entry matched, if it is about one.
    fn version(&self, versions: &Versions) -> Option<String> {
        let version = match (&self.game, &self.save) {
            (Some(_), _) => versions.game(),
            (None, Some(_)) => versions.saved.as_ref(),
            (None, None) => None,
        };
        version.map(shown)
    }

    fn known(&self, versions: &Versions, kind: DocumentKind) -> KnownProblem {
        let taken = self.ops.iter().filter(|op| Kinds::of_op(op).contains(kind));
        KnownProblem {
            ops: taken.map(|op| (*op).to_owned()).collect(),
            content: self.content.clone(),
            level: self.level,
            harm: self.harm,
            title: self.title.clone(),
            issue: self.issue,
            version: self.version(versions),
            fixed_by_update: self.fixed_by_update(),
            message: self.message(versions),
        }
    }

    fn message(&self, versions: &Versions) -> Message {
        let version = self.version(versions);
        let game = version.is_some();
        let key = match self.level {
            Level::Off => match (self.harm, game, self.fixed_by_update()) {
                (Harm::Crash, true, false) => "errors.op.turned_off.crash.game",
                (Harm::Crash, true, true) => "errors.op.turned_off.crash.game_update",
                (Harm::Crash, false, false) => "errors.op.turned_off.crash.app",
                (Harm::Crash, false, true) => "errors.op.turned_off.crash.app_update",
                (Harm::Lost, true, false) => "errors.op.turned_off.lost.game",
                (Harm::Lost, true, true) => "errors.op.turned_off.lost.game_update",
                (Harm::Lost, false, false) => "errors.op.turned_off.lost.app",
                (Harm::Lost, false, true) => "errors.op.turned_off.lost.app_update",
                (Harm::Wrong, true, false) => "errors.op.turned_off.wrong.game",
                (Harm::Wrong, true, true) => "errors.op.turned_off.wrong.game_update",
                (Harm::Wrong, false, false) => "errors.op.turned_off.wrong.app",
                (Harm::Wrong, false, true) => "errors.op.turned_off.wrong.app_update",
                (Harm::Unchecked, _, _) => "errors.op.turned_off.unchecked",
            },
            Level::Warn => match (self.harm, game) {
                (_, false) => "errors.op.warned.app",
                (Harm::Unchecked, true) => "errors.op.warned.unchecked",
                (Harm::Crash | Harm::Lost | Harm::Wrong, true) => "errors.op.warned.game",
            },
        };
        match version {
            Some(version) => Message::new(key).arg("version", version),
            None => Message::new(key),
        }
    }

    /// Whether the entry is for some versions of Galaxy Forge and not for the newest.
    fn fixed_by_update(&self) -> bool {
        let newest = Version::new(u64::MAX, 0, 0);
        self.app
            .as_ref()
            .is_some_and(|app| !app.hold(Some(&newest)))
    }

    /// Whether the entry names `op`, a member of it or an op it is made of. One that cannot
    /// be composed names no others: the apply refuses it for its own reason.
    fn covers(&self, graph: &GalaxyGraph, op: &Op) -> bool {
        if self.names(op) {
            return true;
        }
        match op {
            Op::Batch { ops, .. } => ops.iter().any(|op| self.covers(graph, op)),
            op => match ops::composed(graph, op) {
                Some(Ok((_, ops))) => ops.iter().any(|op| self.covers(graph, op)),
                Some(Err(_)) | None => false,
            },
        }
    }

    fn names(&self, op: &Op) -> bool {
        self.ops.contains(&op.name())
            && self
                .content
                .as_deref()
                .is_none_or(|pattern| holds_content(op, pattern))
    }
}

/// Whether any text in `op`'s payload matches `pattern`.
fn holds_content(op: &Op, pattern: &str) -> bool {
    fn any(value: &Value, pattern: &str) -> bool {
        match value {
            Value::String(text) => matches(pattern, text),
            Value::Array(items) => items.iter().any(|item| any(item, pattern)),
            Value::Object(fields) => fields.values().any(|field| any(field, pattern)),
            Value::Null | Value::Bool(_) | Value::Number(_) => false,
        }
    }
    let Ok(mut payload) = serde_json::to_value(op) else {
        return false;
    };
    if let Some(fields) = payload.as_object_mut() {
        // The op's own name, and what the install says of other structures.
        for field in ["type", "marks", "dismantle"] {
            fields.remove(field);
        }
    }
    any(&payload, pattern)
}

/// Whether `text` is `pattern`, in which each `*` stands for any text.
fn matches(pattern: &str, text: &str) -> bool {
    let mut parts = pattern.split('*');
    let head = parts.next().unwrap_or_default();
    let Some(tail) = parts.next_back() else {
        return pattern == text;
    };
    let Some(mut rest) = text
        .strip_prefix(head)
        .and_then(|rest| rest.strip_suffix(tail))
    else {
        return false;
    };
    parts.all(|part| match rest.find(part) {
        Some(at) => {
            rest = &rest[at + part.len()..];
            true
        }
        None => false,
    })
}

/// `Cygnus v4.5.0`, `v4.4.6` or `4.7`, padded to the three numbers a range is tested on.
fn read_version(text: &str) -> Option<Version> {
    let mut numbers = version_numbers(text).map(u64::from);
    let major = numbers.next()?;
    let minor = numbers.next().unwrap_or(0);
    let patch = numbers.next().unwrap_or(0);
    Some(Version::new(major, minor, patch))
}

/// A version as Stellaris names it: 4.7, and 4.7.1 after it.
fn shown(version: &Version) -> String {
    match version.patch {
        0 => format!("{}.{}", version.major, version.minor),
        _ => version.to_string(),
    }
}
