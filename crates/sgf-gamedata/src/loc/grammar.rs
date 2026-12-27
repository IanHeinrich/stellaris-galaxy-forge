//! The grammar a localised name carries (`localisation/99_README_GRAMMAR.txt` in the install):
//! `Солнце|||gen:Солнца` is a text with a variant for the genitive, and `Тина&!fem` a text
//! tagged feminine, for the name around it to pick its own variant by.

use std::borrow::Cow;

pub(crate) const VARIANT: &str = "|||";
const TAGS: &str = "&!";

/// A text chosen from an entry: without its tags, which are kept beside it.
pub(crate) struct Chosen {
    pub text: String,
    /// The tags the text adds for the name around it.
    pub tags: Vec<String>,
    /// The slots whose tags pass on to the name around it; every slot's when `None`.
    pub forwards: Option<Vec<String>>,
}

impl Chosen {
    pub(crate) fn plain(text: String) -> Self {
        Self {
            text,
            tags: Vec::new(),
            forwards: None,
        }
    }
}

/// The variant of `entry` that `tags` select: the last whose every required tag is there, so an
/// entry runs from its general variant to its specific ones.
pub(crate) fn choose(entry: &str, tags: &[String]) -> Chosen {
    let parts = variants(entry);
    let chosen = parts
        .iter()
        .skip(1)
        .rev()
        .find_map(|part| {
            let (needs, text) = part.split_once(':')?;
            listed(needs)
                .all(|need| tags.iter().any(|tag| tag == need))
                .then_some(text)
        })
        .unwrap_or(parts[0]);
    untagged(match parts.len() {
        1 => chosen,
        _ => chosen.trim_start(),
    })
}

/// The text of `entry` with no tags to select a variant by, and its own tags taken off.
pub(crate) fn base(entry: &str) -> Cow<'_, str> {
    if !entry.contains(VARIANT) && !entry.contains(TAGS) {
        return Cow::Borrowed(entry);
    }
    Cow::Owned(untagged(variants(entry)[0]).text)
}

/// `text` with each `[variable]`, and each `[variable&gen]`, as a `$slot$` of that name. The game
/// keeps what a scope gave a name as a variable called by the scope's words, `prev.GetName`.
pub(crate) fn scope_slots(text: &str, variable: &str) -> String {
    let open = format!("[{variable}");
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(&open) {
        let after = &rest[at + open.len()..];
        out.push_str(&rest[..at]);
        match after.split_once(']') {
            Some((asks, tail)) if asks.is_empty() || asks.starts_with('&') => {
                out.push_str(&format!("${variable}{asks}$"));
                rest = tail;
            }
            _ => {
                out.push_str(&open);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A slot's name and the tags it asks of the name that fills it: `1&gen` → `1`, `gen`.
pub(crate) fn slot(name: &str) -> (&str, impl Iterator<Item = &str>) {
    let (name, asks) = name.split_once('&').unwrap_or((name, ""));
    (name, listed(asks))
}

fn listed(tags: &str) -> impl Iterator<Item = &str> {
    tags.split(',').map(str::trim).filter(|tag| !tag.is_empty())
}

/// `entry` at each `|||` outside a `[scope::expression|||fem:other]`, which has variants of its own.
fn variants(entry: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut start, mut depth) = (0, 0_usize);
    let mut skip = 0;
    for (i, c) in entry.char_indices() {
        match c {
            _ if i < skip => {}
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            '|' if depth == 0 && entry[i..].starts_with(VARIANT) => {
                parts.push(&entry[start..i]);
                start = i + VARIANT.len();
                skip = start;
            }
            _ => {}
        }
    }
    parts.push(&entry[start..]);
    parts
}

fn untagged(text: &str) -> Chosen {
    let mut out = String::with_capacity(text.len());
    let (mut tags, mut forwards) = (Vec::new(), None);
    let mut rest = text;
    while let Some(at) = rest.find(TAGS) {
        out.push_str(&rest[..at]);
        let after = &rest[at + TAGS.len()..];
        let end = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | ',')))
            .unwrap_or(after.len());
        for tag in listed(&after[..end]) {
            if tag.bytes().all(|b| b.is_ascii_digit()) {
                forwards
                    .get_or_insert_with(Vec::new)
                    .extend((tag != "0").then(|| tag.to_owned()));
            } else {
                tags.push(tag.to_owned());
            }
        }
        rest = &after[end..];
    }
    out.push_str(rest);
    Chosen {
        text: out,
        tags,
        forwards,
    }
}
