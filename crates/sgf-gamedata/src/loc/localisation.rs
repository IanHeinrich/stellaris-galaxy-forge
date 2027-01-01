//! `localisation/**/*_l_<lang>.yml`: display names by key. The files are
//! not YAML (`docs/game-data-notes.md`, "Localisation"); each entry is one
//! line, ` key:0 "text"`, read by position of the first and closing `"`.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use sgf_core::projections::name::NameTemplate;

use super::grammar::{base, scope_slots};
use crate::install::layers::Layout;
use crate::install::script::ParsedDir;
use crate::{Diagnostic, Meter};

const MAX_REF_DEPTH: usize = 8;

#[derive(Debug, Default)]
pub struct Localisation {
    map: HashMap<String, String>,
    resolved: Mutex<HashMap<String, String>>,
    /// The display text of a key, which every caller of [`Self::get`] wants.
    display: Mutex<HashMap<String, String>>,
    /// What each `defined_text` of [`SCRIPTED_DIR`] says when none of its conditions hold: the
    /// key of a text, by the name `[GetSoldier]` calls it.
    pub(super) defaults: HashMap<String, String>,
    pub language: String,
    /// The requested language had no files at all, so every entry is English.
    pub fell_back: bool,
}

/// The names a text calls as `[GetSoldier]`, each a `defined_text` choosing between texts.
pub(crate) const SCRIPTED_DIR: &str = "common/scripted_loc";

fn scripted_defaults(
    layout: &Layout,
    diagnostics: &mut Vec<Diagnostic>,
) -> HashMap<String, String> {
    let dir = ParsedDir::load(layout, SCRIPTED_DIR, diagnostics);
    let mut out = HashMap::new();
    for (_, root, src) in dir.files() {
        for text in root.find_all("defined_text", src) {
            let scalar = |key: &str| text.find(key, src)?.scalar_str(src);
            if let (Some(name), Some(default)) = (scalar("name"), scalar("default")) {
                out.insert(name.to_owned(), default.to_owned());
            }
        }
    }
    out
}

impl Localisation {
    /// English first, then every file of `language` over it, so a key the
    /// language lacks still resolves; within each pass later files win and
    /// `replace/` files win over all.
    pub(crate) fn load(
        layout: &Layout,
        language: &str,
        diagnostics: &mut Vec<Diagnostic>,
        meter: &mut Meter<'_>,
    ) -> Self {
        let mut map = HashMap::new();
        let mut languages = vec!["english"];
        if language != "english" {
            languages.push(language);
        }
        let passes: Vec<(&str, Vec<PathBuf>)> = languages
            .into_iter()
            .map(|lang| {
                let (normal, replace) = layout.localisation_files(lang);
                (lang, normal.into_iter().chain(replace).collect())
            })
            .collect();
        let fell_back = passes
            .last()
            .is_some_and(|(lang, files)| *lang == language && files.is_empty());
        meter.expect(passes.iter().map(|(_, files)| files.len()).sum());
        for file in passes.iter().flat_map(|(_, files)| files) {
            match fs::read(file) {
                Ok(bytes) => parse_into(&mut map, &String::from_utf8_lossy(&bytes)),
                Err(e) => diagnostics.push(Diagnostic::Unreadable {
                    file: file.clone(),
                    reason: e.to_string(),
                }),
            }
            meter.tick();
        }
        Self {
            map,
            defaults: scripted_defaults(layout, diagnostics),
            resolved: Mutex::default(),
            display: Mutex::default(),
            language: language.to_owned(),
            fell_back,
        }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// The raw entry, references and markup intact.
    pub fn raw(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(String::as_str)
    }

    /// The display text of `key`, when it has any.
    pub fn name(&self, key: &str) -> Option<String> {
        self.get(key).filter(|text| !text.is_empty())
    }

    /// The display text of `key`, or the key made readable when it has none.
    pub fn name_or_readable(&self, key: &str) -> String {
        self.name(key).unwrap_or_else(|| Self::readable(key))
    }

    /// `star_lifting_system` as `Star Lifting System`.
    pub fn readable(key: &str) -> String {
        key.split('_')
            .filter(|word| !word.is_empty())
            .map(|word| {
                let mut chars = word.chars();
                chars
                    .next()
                    .map(|first| first.to_uppercase().chain(chars).collect::<String>())
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The display text: `$ref$` resolved, the plain variant of a name that varies by
    /// grammar, icon, colour and scope markup removed, whitespace trimmed. Memoised, as the callers ask for the
    /// same key once per system or per row.
    pub fn get(&self, key: &str) -> Option<String> {
        if let Some(done) = self
            .display
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(key)
        {
            return Some(done.clone());
        }
        let resolved = self.resolve_key(key, &mut Vec::new())?;
        let text = strip_markup(&base(&resolved), Scopes::Drop)
            .trim()
            .to_owned();
        self.display
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(key.to_owned(), text.clone());
        Some(text)
    }

    /// The text of a description, when it has any: as [`Self::get`], but a
    /// `[scope.GetName]` substitution reads as what it names, such as "this
    /// planet", where a name drops it.
    pub fn description(&self, key: &str) -> Option<String> {
        let resolved = self.resolve_key(key, &mut Vec::new())?;
        let text = strip_markup(&self.fill_concepts(&base(&resolved)), self.stand_ins())
            .trim()
            .to_owned();
        (!text.is_empty()).then_some(text)
    }

    /// The text of a description with the game's markup kept: as [`Self::description`], but
    /// `£icon£` and `§X` … `§!` colour codes stay in the text for the caller to draw.
    pub fn rich(&self, key: &str) -> Option<String> {
        let resolved = self.resolve_key(key, &mut Vec::new())?;
        let text = markup(
            &self.fill_concepts(&base(&resolved)),
            self.stand_ins(),
            true,
        )
        .trim()
        .to_owned();
        (!text.is_empty()).then_some(text)
    }

    /// [`Self::rich`], but `None` for a text the game puts words into that nothing here can stand
    /// in for, such as a list of names, which would leave a sentence with a hole in it.
    pub fn rich_whole(&self, key: &str) -> Option<String> {
        let resolved = self.resolve_key(key, &mut Vec::new())?;
        (!has_hole(&self.fill_concepts(&base(&resolved)))).then(|| self.rich(key))?
    }

    /// `text` with each link to a tooltip as the words the game shows for it: `['concept_pops',
    /// Pops]` as its own words, `['trait:trait_aquatic']` as the name of what it links to.
    pub(super) fn fill_concepts(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find("['") {
            let link = &rest[start + 2..];
            let Some((key, after)) = link.split_once('\'') else {
                break;
            };
            let Some((words, after)) = after.split_once(']') else {
                break;
            };
            out.push_str(&rest[..start]);
            match words.trim_start().strip_prefix(',') {
                Some(words) => out.push_str(words.trim()),
                None => {
                    let key = key.rsplit(':').next().unwrap_or(key);
                    out.push_str(&self.name(key).unwrap_or_default());
                }
            }
            rest = after;
        }
        out.push_str(rest);
        out
    }

    /// The stand-ins are English, so a text in another language marks the place instead.
    fn stand_ins(&self) -> Scopes {
        if self.fell_back || self.language == "english" {
            Scopes::StandIn
        } else {
            Scopes::Ellipsis
        }
    }

    /// `key`'s entry with references substituted and markup intact, in its plain variant.
    pub(crate) fn resolved(&self, key: &str) -> Option<String> {
        let resolved = self.resolve_key(key, &mut Vec::new())?;
        Some(base(&resolved).into_owned())
    }

    /// `text` with its references substituted and markup intact, in its plain variant.
    pub(super) fn resolve_text(&self, text: &str) -> String {
        base(&self.substitute(text, &mut Vec::new()).0).into_owned()
    }

    /// `key`'s entry as [`Self::get`] shows it, with every grammatical variant and tag kept for
    /// [`choose`](super::grammar::choose), and the spaces at its ends for the name it is part of.
    pub(crate) fn entry(&self, key: &str) -> Option<String> {
        let resolved = self.resolve_key(key, &mut Vec::new())?;
        Some(strip_markup(&resolved, Scopes::Drop))
    }

    /// [`Self::entry`] of `name`'s key, with a [`scope_slots`] slot for each scope the game kept as
    /// one of its variables.
    pub(crate) fn entry_of(&self, name: &NameTemplate) -> Option<String> {
        let mut text = self.resolve_key(&name.key, &mut Vec::new())?;
        if text.contains('[') {
            for variable in &name.variables {
                text = scope_slots(&text, &variable.name);
            }
        }
        Some(strip_markup(&text, Scopes::Drop))
    }

    /// `key`'s entry with references substituted. A reference to a key on
    /// the current chain, or deeper than [`MAX_REF_DEPTH`], stays literal;
    /// only fully resolved entries are memoised.
    fn resolve_key<'a>(&'a self, key: &'a str, chain: &mut Vec<&'a str>) -> Option<String> {
        if let Some(done) = self
            .resolved
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(key)
        {
            return Some(done.clone());
        }
        let raw = self.raw(key)?;
        if !raw.contains('$') {
            return Some(raw.to_owned());
        }
        chain.push(key);
        let (text, complete) = self.substitute(raw, chain);
        chain.pop();
        if complete {
            self.resolved
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(key.to_owned(), text.clone());
        }
        Some(text)
    }

    fn substitute<'a>(&'a self, text: &'a str, chain: &mut Vec<&'a str>) -> (String, bool) {
        let mut out = String::with_capacity(text.len());
        let mut complete = true;
        let mut rest = text;
        while let Some(start) = rest.find('$') {
            let Some(len) = rest[start + 1..].find('$') else {
                break;
            };
            let literal = &rest[start..start + len + 2];
            let inner = &rest[start + 1..start + 1 + len];
            let key = inner.split('|').next().unwrap_or(inner);
            out.push_str(&rest[..start]);
            let blocked = chain.contains(&key) || chain.len() >= MAX_REF_DEPTH;
            match (blocked, is_key(key)) {
                (false, true) => match self.resolve_key(key, chain) {
                    Some(value) if is_number_format(&value) => out.push_str(literal),
                    // An entry that is another under a new name keeps its variants.
                    Some(value) if literal == text => out.push_str(&value),
                    Some(value) => out.push_str(&base(&value)),
                    None => out.push_str(literal),
                },
                (true, true) => {
                    complete = false;
                    out.push_str(literal);
                }
                (_, false) => out.push_str(literal),
            }
            rest = &rest[start + len + 2..];
        }
        out.push_str(rest);
        (out, complete)
    }
}

/// A sequential-name number format (`name_system_l_english.yml`): a digit format in
/// parentheses or a conditional one with `def:` rules. `$ORD$ Fleet` keeps its placeholder
/// for the caller to render with the fleet's number.
fn is_number_format(value: &str) -> bool {
    let v = value.trim_start_matches("-1,").trim_start();
    (v.starts_with('(') && v.contains(":(")) || v.contains("def:")
}

fn is_key(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
}

fn parse_into(map: &mut HashMap<String, String>, text: &str) {
    for line in text.trim_start_matches('\u{feff}').lines() {
        if let Some((key, value)) = parse_line(line) {
            map.insert(key.to_owned(), value);
        }
    }
}

/// ` key:0 "text" # comment` → `(key, text)`; headers, comments and blank
/// lines are `None`. The value closes at the first `"` that only whitespace
/// or a `#` comment follows, so inner quotes survive.
fn parse_line(line: &str) -> Option<(&str, String)> {
    let line = line.trim_start();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let (key, rest) = line.split_once(':')?;
    let key = key.trim_end();
    if key.is_empty() || key.contains(char::is_whitespace) {
        return None;
    }
    let first = rest.find('"')?;
    if !rest[..first].trim().chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let body = &rest[first + 1..];
    let close = body.match_indices('"').map(|(i, _)| i).find(|&i| {
        let after = body[i + 1..].trim_start();
        after.is_empty() || after.starts_with('#')
    })?;
    Some((key, unescape(&body[..close])))
}

fn unescape(value: &str) -> String {
    if !value.contains('\\') {
        return value.to_owned();
    }
    value.replace("\\n", "\n").replace("\\\"", "\"")
}

/// What [`strip_markup`] does with a `[scope.Expression]` substitution, which
/// has no scope to fill it from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scopes {
    /// Remove it, as a name wants, but for words of its own that need nothing filled in.
    Drop,
    /// Put a stand-in for what it names, as running text wants.
    StandIn,
    /// Put `…` where a stand-in would go.
    Ellipsis,
}

/// Remove `£icon£` and `§X` … `§!` colour codes, keeping the text around and
/// inside colour spans, and `[…]` substitutions without a space, or put a
/// stand-in for one as `scopes` says.
pub(crate) fn strip_markup(text: &str, scopes: Scopes) -> String {
    markup(text, scopes, false)
}

/// [`strip_markup`], leaving `£icon£` and `§X` … `§!` in the text when `keep` is set.
pub(super) fn markup(text: &str, scopes: Scopes, keep: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        match c {
            '£' => {
                let rest = &text[i + c.len_utf8()..];
                match rest.find('£') {
                    Some(end) => {
                        let close = i + c.len_utf8() + end + '£'.len_utf8();
                        if keep {
                            out.push_str(&text[i..close]);
                        }
                        skip_to(&mut chars, close);
                    }
                    None => out.push(c),
                }
            }
            '§' => {
                let code = chars.next();
                if keep {
                    out.push(c);
                    out.extend(code.map(|(_, code)| code));
                }
            }
            '[' => {
                let rest = &text[i + 1..];
                match rest.find(']') {
                    Some(end) if rest[..end].contains("::") => {
                        let own = !rest[..end].contains('<');
                        if own || scopes != Scopes::Drop {
                            out.push_str(&worded(&rest[..end], scopes));
                        }
                        skip_to(&mut chars, i + 1 + end + 1);
                    }
                    Some(end) if end > 0 && !rest[..end].contains(char::is_whitespace) => {
                        let close = i + 1 + end + 1;
                        let taken = match (scopes, stand_in(&rest[..end])) {
                            (Scopes::StandIn, Some(word)) => {
                                push_stand_in(&mut out, word, &text[close..])
                            }
                            (Scopes::Ellipsis, Some(_)) => {
                                // "[a moon] [its name]" is one place.
                                if out.ends_with("… ") {
                                    out.pop();
                                } else {
                                    out.push('…');
                                }
                                0
                            }
                            _ => 0,
                        };
                        skip_to(&mut chars, close + taken);
                    }
                    _ => out.push(c),
                }
            }
            _ => out.push(c),
        }
    }
    out
}

/// Whether [`markup`] would take a `[scope.Expression]` out of `text` with nothing in its place.
fn has_hole(text: &str) -> bool {
    text.split('[').skip(1).any(|part| {
        part.split_once(']').is_some_and(|(expression, _)| {
            !expression.is_empty()
                && !expression.contains(char::is_whitespace)
                && !expression.contains("::")
                && stand_in(expression).is_none()
        })
    })
}

/// The words of `[Scope.GetName::a <1> plot|||vowel:an <1> plot]` in their plain variant, with a
/// stand-in for the name at `<1>`.
fn worded(expression: &str, scopes: Scopes) -> String {
    let (scope, words) = expression.split_once("::").unwrap_or((expression, ""));
    let name = match (scopes, stand_in(scope)) {
        (Scopes::Ellipsis, Some(_)) => "…",
        // "it" stands for a name alone, not inside a phrase about it.
        (_, Some(word)) if word != "it" => word,
        _ => "",
    };
    base(words)
        .replace("<1>", name)
        .split("  ")
        .collect::<Vec<_>>()
        .join(" ")
}

/// The scopes that say nothing of what they hold, so a name read through only
/// these is "it".
const BARE_SCOPES: [&str; 10] = [
    "root",
    "this",
    "from",
    "fromfrom",
    "fromfromfrom",
    "prev",
    "prevprev",
    "target",
    "recipient",
    "actor",
];

/// What a `[From.Planet.GetName]`-style expression reads as without a scope:
/// a pronoun, else the kind of name its function or nearest scope gives, else
/// "it" when it reads only [`BARE_SCOPES`]. `None` for what is to go: an
/// expression without a scope such as `[GetDate]`, one whose function gives no
/// name such as `[miner.GetIcon]`, a name through a scope saved under a name of
/// its own such as `[artisan.GetName]`, and what is not an expression, such as
/// `['concept_pops']`.
fn stand_in(expression: &str) -> Option<&'static str> {
    let expression = expression.split(['|', '&']).next()?;
    let parts: Vec<String> = expression
        .split('.')
        .map(|part| {
            let part = part.to_ascii_lowercase();
            part.strip_prefix("event_target:")
                .map_or(part.clone(), str::to_owned)
        })
        .collect();
    let valid = |part: &String| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ':'))
    };
    if !parts.iter().all(valid) {
        return None;
    }
    let (function, scopes) = parts.split_last()?;
    if scopes.is_empty() {
        return None;
    }
    match function.as_str() {
        "gethisher" | "getherhis" => return Some("their"),
        "getheshe" | "getshehe" => return Some("they"),
        "gethimher" | "getherhim" => return Some("them"),
        f if f.starts_with("getplanetmoon") => return Some("planet"),
        _ => {}
    }
    let names = ["name", "nameplural", "names"]
        .iter()
        .any(|end| function.ends_with(end));
    if !names {
        return None;
    }
    let kind = function.strip_prefix("get").unwrap_or(function);
    scope_stand_in(kind)
        .or_else(|| scopes.iter().rev().find_map(|scope| scope_stand_in(scope)))
        .or_else(|| {
            let bare = |scope: &String| BARE_SCOPES.contains(&scope.as_str());
            scopes.iter().all(bare).then_some("it")
        })
}

fn scope_stand_in(scope: &str) -> Option<&'static str> {
    Some(match scope {
        s if s.contains("species") => "this species",
        s if s.contains("leader") || s.contains("scientist") => "your scientist",
        s if s.contains("ruler") || s.contains("regnal") => "your ruler",
        s if s.contains("system") => "this system",
        s if s.contains("planet") || s.contains("homeworld") || s == "capital" => "this planet",
        s if s.contains("country") || s.contains("empire") || s == "owner" || s == "controller" => {
            "your empire"
        }
        _ => return None,
    })
}

/// `word` after `out`, read into the text around it: "the [x] system" is
/// "this system", "the [x]" is "it", "[x]'s" is "its", and a sentence's first
/// word is capitalised.
/// Returns how many bytes of `after` it took.
fn push_stand_in(out: &mut String, word: &str, after: &str) -> usize {
    if word == "it" || word.contains(' ') {
        drop_article(out);
    }
    let (word, taken) = match word.split_once(' ') {
        Some((determiner, noun)) => {
            let repeated = after
                .trim_start_matches("§!")
                .strip_prefix(' ')
                .and_then(|rest| rest.strip_prefix(noun))
                .is_some_and(|rest| !rest.starts_with(char::is_alphanumeric));
            (if repeated { determiner } else { word }, 0)
        }
        None if word == "it" && after.starts_with("'s") => ("its", 2),
        None => (word, 0),
    };
    let before = out.trim_end_matches([' ', '\t']);
    if before.is_empty() || before.ends_with(['.', '!', '?', '\n']) {
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    } else {
        out.push_str(word);
    }
    taken
}

/// A trailing "the ", which "it" and a stand-in with its own determiner do
/// not take.
fn drop_article(out: &mut String) {
    for article in ["the ", "The "] {
        if let Some(kept) = out.strip_suffix(article)
            && !kept.ends_with(char::is_alphanumeric)
        {
            let len = kept.len();
            out.truncate(len);
            return;
        }
    }
}

fn skip_to(chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>, offset: usize) {
    while chars.peek().is_some_and(|&(i, _)| i < offset) {
        chars.next();
    }
}
