//! Templated names (`NameTemplate`) as the game shows them: the key's
//! localisation with its `$slot$`s filled from the template's variables, plus
//! the two formats the engine resolves in code, `%SEQ%` and `%ACRONYM%`.

use sgf_core::emit::roman;
use sgf_core::projections::galaxy::display_name;
use sgf_core::projections::name::{NameTemplate, NameVariable};

use super::grammar::{Chosen, VARIANT, choose, slot};
use crate::Localisation;

const MAX_DEPTH: usize = 8;
/// The game's sequential name: `fmt` is a key whose text holds a number format placeholder,
/// `num` the number.
const SEQUENTIAL_KEY: &str = "%SEQ%";
/// The game's ship prefix: the acronym of the name its `base` variable holds.
const ACRONYM_KEY: &str = "%ACRONYM%";
/// The game's species or empire adjective: `adjective` names the noun, `1` the word it
/// qualifies.
const ADJECTIVE_KEY: &str = "%ADJECTIVE%";
/// `adj_NN<ending>` turns a noun into an adjective by its last letters, and `adj_format`
/// places an adjective that has no `$1$` slot.
const ADJECTIVE_PATTERN: &str = "adj_NN";
const ADJECTIVE_FORMAT: &str = "adj_format";
const ADJECTIVE_SLOT: &str = "$1$";

/// A name's text with the grammatical tags it gives the name around it.
struct Named {
    text: String,
    tags: Vec<String>,
}

impl Named {
    fn plain(text: String) -> Self {
        Self {
            text,
            tags: Vec::new(),
        }
    }
}

impl Localisation {
    /// The text the game shows for a templated name: the key's localisation with every
    /// `$name$` placeholder replaced by the variable of that name, then the variables no
    /// placeholder consumed appended in order. Without game data the caller shows
    /// [`NameTemplate::stand_in`] instead.
    pub fn resolve_template(&self, name: &NameTemplate) -> String {
        let text = self.resolve(name, &[], 0).text;
        match name.literal {
            true => text,
            false => text.trim().to_owned(),
        }
    }

    /// `template` in the form its place in a longer name asks for with `context`, such as `gen`.
    /// It has a space at each end where its entry has one, as `High ` in `$affix$$base$` does.
    fn resolve(&self, template: &NameTemplate, context: &[String], depth: usize) -> Named {
        if template.literal {
            return Named::plain(template.key.clone());
        }
        if template.key == SEQUENTIAL_KEY {
            let fmt = variable(template, "fmt").map_or("", |v| v.key.as_str());
            let num = variable(template, "num")
                .map_or("0", |v| v.key.as_str())
                .parse()
                .unwrap_or(0);
            let format = self.entry(fmt).unwrap_or_else(|| display_name(fmt));
            return Named::plain(self.sequential(&choose(&format, context).text, num, context));
        }
        if template.key == ACRONYM_KEY {
            return Named::plain(variable(template, "base").map_or_else(String::new, |base| {
                acronym(&self.resolve(base, &[], depth + 1).text)
            }));
        }
        let adjective = (template.key == ADJECTIVE_KEY).then(|| variable(template, "adjective"));
        // What fills the slots decides the variant, and the variant what its slots ask for.
        let filling = |slot: &NameVariable| adjective.is_none() || slot.name != "adjective";
        let tags = |varies: bool| {
            let mut tags = context.to_vec();
            if varies && depth < MAX_DEPTH {
                for slot in template.variables.iter().filter(|v| filling(v)) {
                    tags.extend(self.resolve(&slot.value, &[], depth + 1).tags);
                }
            }
            tags
        };
        let entry = match adjective {
            Some(Some(noun)) if depth < MAX_DEPTH => {
                Chosen::plain(self.adjective(noun, &tags(true), depth + 1))
            }
            Some(_) => Chosen::plain(ADJECTIVE_SLOT.to_owned()),
            None => {
                let entry = format_key(&template.key)
                    .map(str::to_owned)
                    .or_else(|| self.entry(&template.key))
                    .unwrap_or_else(|| display_name(&template.key));
                choose(&entry, &tags(entry.contains(VARIANT)))
            }
        };
        if depth >= MAX_DEPTH {
            return Named::plain(collapse(&fill(&entry.text, |_| String::new())));
        }
        let text = self.restore_slots(&entry.text, template);
        let mut consumed: Vec<&str> = if adjective.is_some() {
            vec!["adjective"]
        } else {
            Vec::new()
        };
        let mut tags = entry.tags;
        let mut pass_on = |slot: &str, named: &Named| {
            if entry
                .forwards
                .as_ref()
                .is_none_or(|slots| slots.iter().any(|s| s == slot))
            {
                tags.extend(named.tags.iter().cloned());
            }
        };
        let filled = fill(&text, |placeholder| {
            let (name, asks) = slot(placeholder);
            match variable(template, name) {
                Some(value) => {
                    consumed.push(name);
                    let context: Vec<String> = context
                        .iter()
                        .cloned()
                        .chain(asks.map(str::to_owned))
                        .collect();
                    let named = self.resolve(value, &context, depth + 1);
                    pass_on(name, &named);
                    named.text
                }
                None => String::new(),
            }
        });
        let starts = entry.text.starts_with(char::is_whitespace);
        let mut ends = entry.text.ends_with(char::is_whitespace);
        let mut parts = vec![filled];
        for v in &template.variables {
            if !consumed.contains(&v.name.as_str()) {
                let named = self.resolve(&v.value, context, depth + 1);
                pass_on(&v.name, &named);
                parts.push(named.text);
                ends = false;
            }
        }
        let edge = |spaced| if spaced { " " } else { "" };
        let text = collapse(&parts.join(" "));
        Named {
            text: format!("{}{text}{}", edge(starts), edge(ends)),
            tags,
        }
    }

    /// The adjective for `noun` in the form `tags` ask for, with its `$1$` slot: the noun's own
    /// `_adj` entry when it has one, else the noun through the install's `adj_NN` ending
    /// patterns.
    fn adjective(&self, noun: &NameTemplate, tags: &[String], depth: usize) -> String {
        if !noun.literal && noun.variables.is_empty() {
            let explicit = self
                .entry(&format!("{}_adj", noun.key))
                .filter(|text| !text.trim().is_empty());
            if let Some(text) = explicit {
                return self.with_adjective_slot(choose(text.trim(), tags).text, tags);
            }
        }
        self.adjectivize(self.resolve(noun, &[], depth).text.trim(), tags)
    }

    /// The pattern for the noun's last two letters, else its last letter, else the
    /// zero-letter one. The matched ending is dropped and the rest takes the `*`. A noun
    /// no pattern matches stays as it is.
    fn adjectivize(&self, noun: &str, tags: &[String]) -> String {
        let letters: Vec<char> = noun.chars().collect();
        for ending_len in [2, 1, 0] {
            let Some(split) = letters.len().checked_sub(ending_len) else {
                continue;
            };
            let ending = letters[split..].iter().collect::<String>().to_lowercase();
            if let Some(pattern) = self.raw(&format!("{ADJECTIVE_PATTERN}{ending}")) {
                let stem: String = letters[..split].iter().collect();
                return choose(pattern, tags).text.replace('*', &stem);
            }
        }
        self.with_adjective_slot(noun.to_owned(), tags)
    }

    fn with_adjective_slot(&self, adjective: String, tags: &[String]) -> String {
        if adjective.contains(ADJECTIVE_SLOT) {
            return adjective;
        }
        let format = self.raw(ADJECTIVE_FORMAT).unwrap_or("adj $1$");
        choose(format, tags).text.replacen("adj", &adjective, 1)
    }

    /// `$ORD$ Fleet` with 2 → `2nd Fleet`: the number formats of `name_system_l_<lang>.yml`
    /// (`C`/`CC`/`CCC` cardinals, `CC0` zero-based, `R` roman, `HEX`, `ORD`/`ORD0` ordinals, `N`
    /// plain); an unknown format shows the plain number.
    fn sequential(&self, format: &str, num: i64, context: &[String]) -> String {
        fill(format, |name| match name {
            "CC" => format!("{num:0>2}"),
            "CCC" => format!("{num:0>3}"),
            "CC0" => format!("{:0>2}", num - 1),
            "R" => roman(usize::try_from(num).unwrap_or(0)),
            "HEX" => format!("{num:x}"),
            "ORD" | "ORD0" => self
                .raw(name)
                .and_then(|rules| ordinal_by(&choose(rules, context).text, num))
                .unwrap_or_else(|| ordinal(if name == "ORD" { num } else { num - 1 })),
            _ => num.to_string(),
        })
    }

    /// A `$NAME$` slot whose name is itself a localisation key (`NAME`, `PLANET`, `SYSTEM`)
    /// arrives already filled with that entry's generic text, so put the slot back before
    /// filling it from the template's own variables.
    fn restore_slots(&self, text: &str, template: &NameTemplate) -> String {
        let mut out = text.to_owned();
        for var in &template.variables {
            let slot = format!("${}$", var.name);
            if out.contains(&slot) {
                continue;
            }
            let Some(word) = self.get(&var.name).filter(|w| !w.is_empty()) else {
                continue;
            };
            let mut found = out.find(&word);
            while let Some(at) = found {
                if stands_alone(&out, at, word.len()) {
                    break;
                }
                let next = at + out[at..].chars().next().map_or(1, char::len_utf8);
                found = out[next..].find(&word).map(|i| next + i);
            }
            if let Some(at) = found {
                out = format!("{}{slot}{}", &out[..at], &out[at + word.len()..]);
            }
        }
        out
    }
}

/// Format keys the game resolves in code rather than through localisation.
fn format_key(key: &str) -> Option<&'static str> {
    match key {
        "%ADJ%" | "%LEADER_1%" => Some("$1$"),
        "%LEADER_2%" => Some("$1$ $2$"),
        _ => None,
    }
}

fn variable<'a>(template: &'a NameTemplate, name: &str) -> Option<&'a NameTemplate> {
    template
        .variables
        .iter()
        .find(|v| v.name == name)
        .map(|v| &v.value)
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Replace every `$name$` with what `value` makes of `name`. A name is never empty, so
/// the first `$` of a `$$` is text and the second one opens a placeholder.
fn fill<'t>(text: &'t str, mut value: impl FnMut(&'t str) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('$') {
        let Some(len) = rest[start + 1..].find('$') else {
            break;
        };
        if len == 0 {
            out.push_str(&rest[..start + 1]);
            rest = &rest[start + 1..];
            continue;
        }
        out.push_str(&rest[..start]);
        out.push_str(&value(&rest[start + 1..start + 1 + len]));
        rest = &rest[start + len + 2..];
    }
    out.push_str(rest);
    out
}

fn stands_alone(text: &str, at: usize, len: usize) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    !text[..at].chars().next_back().is_some_and(word)
        && !text[at + len..].chars().next().is_some_and(word)
}

/// `num` by an ordinal's rules, `1:1ère, n10+2:$C$nd, def:$C$ème`: the first whose condition
/// holds, with the number for its `$C$` or `N`. A leading `-1` counts from zero.
fn ordinal_by(rules: &str, num: i64) -> Option<String> {
    let mut num = num;
    for rule in rules.split(',').map(str::trim) {
        if rule == "-1" {
            num -= 1;
        } else if let Some((condition, text)) = rule.split_once(':')
            && applies(condition.trim(), num)?
        {
            let text = text.replace("$C$", "N");
            return Some(text.replacen('N', &num.to_string(), 1));
        }
    }
    None
}

/// Whether a rule's condition holds for `num`: `def` always, `3` for 3, `n10+1` for 1, 11, 21 and
/// `n100+10+(0-9)` for 10 to 19, 110 to 119. `None` for one of another shape.
fn applies(condition: &str, num: i64) -> Option<bool> {
    if condition == "def" {
        return Some(true);
    }
    let Some(cycle) = condition.strip_prefix('n') else {
        return Some(condition.parse::<i64>().ok()? == num);
    };
    let mut parts = cycle.split('+');
    let left = num.rem_euclid(parts.next()?.parse().ok().filter(|n| *n > 0)?);
    let (mut low, mut high) = (0, 0);
    for part in parts {
        let range = part.trim_start_matches('(').trim_end_matches(')');
        let (from, to) = range.split_once('-').unwrap_or((range, range));
        low += from.parse::<i64>().ok()?;
        high += to.parse::<i64>().ok()?;
    }
    Some((low..=high).contains(&left))
}

/// The English ordinal, for an install without the rules.
fn ordinal(num: i64) -> String {
    let suffix = match (num % 100, num % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{num}{suffix}")
}

/// `%ACRONYM%`, the engine's ship prefix: the initials of the base name's capitalised
/// words ("United Nations of Earth" → "UNE").
fn acronym(base: &str) -> String {
    base.split_whitespace()
        .filter_map(|word| word.chars().next())
        .filter(|c| c.is_uppercase())
        .collect()
}
