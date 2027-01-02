//! Names as the save writes them: a localisation key with the variables its format
//! string substitutes, nested to any depth (`PLANET_NAME_FORMAT` over a `STAR_NAME_1_OF_2`
//! over a `SPEC_` key), or a plain scalar.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The key of a planet the game numbers after its star.
pub(crate) const PLANET_NAME: &str = "PLANET_NAME_FORMAT";
/// The key of a moon it letters after its planet.
pub(crate) const MOON_NAME: &str = "SUBPLANET_NAME_FORMAT";
/// What the key of each star of a system with several starts with, `STAR_NAME_1_OF_2`.
const STAR_NAME: &str = "STAR_NAME_";
/// The key of an asteroid it names from the save's pool, a prefix and a suffix written as one word.
pub(crate) const ASTEROID_NAME: &str = "ASTEROID_NAME_FORMAT";
pub(crate) const ASTEROID_PREFIX_VAR: &str = "prefix";
pub(crate) const ASTEROID_SUFFIX_VAR: &str = "suffix";
/// The key of a ring world section with no name of its own.
pub(crate) const RING_SECTION_NAME: &str = "NAME_Ring_Section";
/// The key of a habitat no colony has named, and its variable, which the system's name fills in.
pub(crate) const HABITAT_NAME: &str = "HABITAT_PLANET_NAME";
pub(crate) const SYSTEM_NAME_VAR: &str = "prev.solar_system.GetName";

use crate::as_u32;
use crate::cst::Node;
use crate::keys;
use crate::projections::galaxy::display_name;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NameTemplate {
    pub key: String,
    /// `literal=yes`: the key is shown as written, never looked up.
    pub literal: bool,
    pub variables: Vec<NameVariable>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NameVariable {
    pub name: String,
    pub value: NameTemplate,
}

/// Whether a name is a localisation key (`NAME_N_Maw`, `NAME_Corellia`) rather than the
/// name itself (`Coruscant`, `Far Cloud`). Both formats keep the same rule: a scenario
/// reads a name this way, and a save writes `literal=yes` beside the key when it is false,
/// so the game shows what the user typed instead of hunting for a key it has not got.
pub fn looks_like_key(text: &str) -> bool {
    let identifier = text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && text.starts_with(|c: char| c.is_ascii_uppercase());
    identifier && (text.contains('_') || !text.contains(|c: char| c.is_ascii_lowercase()))
}

/// How many names deep a name is read. A name is shown, copied and sent by recursion, so one
/// nested thousands deep overflows the stack. The deepest a save has been seen to hold is 17.
const DEEPEST_NAME: usize = 100;

impl NameTemplate {
    /// The name as a description shows it: a literal as written, a key that reads as a name
    /// shortened, else its variables' names in order, a moon's letter straight after its planet's
    /// name as the game writes it. Empty when no word reads as a name.
    ///
    /// A companion star's planets are named by the moon's format too, over a star's name whose
    /// letter only the install's text has. Without the letter, a space keeps the numeral apart.
    pub fn shown(&self) -> String {
        if self.literal {
            return self.key.clone();
        }
        if let Some((prefix, suffix)) = self.asteroid_parts() {
            return format!("{prefix}{suffix}");
        }
        let own = display_name(&self.key);
        if !own.is_empty() && !own.split(' ').any(looks_like_key) {
            return own;
        }
        let parts: Vec<String> = self
            .variables
            .iter()
            .map(|variable| variable.value.shown())
            .filter(|shown| !shown.is_empty())
            .collect();
        let of_star = |v: &NameVariable| v.value.key.starts_with(STAR_NAME);
        let joined = self.key == MOON_NAME && !self.variables.iter().any(of_star);
        parts.join(if joined { "" } else { " " })
    }

    /// The prefix and suffix an asteroid's name holds; `None` for any other name.
    pub(crate) fn asteroid_parts(&self) -> Option<(&str, &str)> {
        if self.literal || self.key != ASTEROID_NAME {
            return None;
        }
        let variable = |wanted: &str| {
            let held = self.variables.iter().find(|v| v.name == wanted)?;
            Some(held.value.key.as_str())
        };
        Some((
            variable(ASTEROID_PREFIX_VAR)?,
            variable(ASTEROID_SUFFIX_VAR)?,
        ))
    }

    /// `name` is the `name=` node: a `{ key=… literal=… variables={…} }` block or a scalar.
    /// The variables of a name past [`DEEPEST_NAME`] are left out. A variable with no value, as a
    /// station that orbits no planet has for `PLANET`, is empty text.
    pub fn parse(name: &Node, src: &[u8]) -> Self {
        Self::parse_to(name, src, DEEPEST_NAME)
    }

    fn parse_to(name: &Node, src: &[u8], deeper: usize) -> Self {
        let key = name
            .find(keys::KEY, src)
            .and_then(|k| k.text(src))
            .or_else(|| name.text(src))
            .unwrap_or_default()
            .into_owned();
        let literal = name
            .find(keys::LITERAL, src)
            .and_then(|n| n.scalar_str(src))
            .is_some_and(|s| s == "yes");
        let variables = name
            .find(keys::VARIABLES, src)
            .filter(|_| deeper > 0)
            .map(|vars| {
                vars.children()
                    .iter()
                    .map(|var| NameVariable {
                        name: var
                            .find(keys::KEY, src)
                            .and_then(|k| k.text(src))
                            .unwrap_or_default()
                            .into_owned(),
                        value: var.find(keys::VALUE, src).map_or_else(
                            || self::literal(""),
                            |v| Self::parse_to(v, src, deeper - 1),
                        ),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            key,
            literal,
            variables,
        }
    }

    pub fn plain(key: &str) -> Self {
        Self {
            key: key.to_owned(),
            literal: false,
            variables: Vec::new(),
        }
    }

    /// A leader's name of two parts, as a 4.x save writes it.
    pub fn two_part(first: Self, second: Self) -> Self {
        format("%LEADER_2%", vec![("1", first), ("2", second)])
    }

    /// Every non-literal key in the tree, depth-first.
    pub fn keys(&self) -> Vec<&str> {
        let mut keys = Vec::new();
        self.collect_keys(&mut keys);
        keys
    }

    fn collect_keys<'a>(&'a self, keys: &mut Vec<&'a str>) {
        if !self.literal {
            keys.push(&self.key);
        }
        for var in &self.variables {
            var.value.collect_keys(keys);
        }
    }

    /// The no-game-data stand-in: a format-template key (`%ADJECTIVE%`, `AofB`) is
    /// replaced by its variables' stand-ins joined in order, so "%ADJECTIVE% Sovereignty"
    /// becomes "SPEC_RihiNar Sovereignty"; any other key is kept as written.
    pub fn stand_in(&self) -> String {
        let parts: Vec<String> = self
            .variables
            .iter()
            .map(|v| v.value.stand_in())
            .filter(|s| !s.is_empty())
            .collect();
        if parts.is_empty() || !(self.key.starts_with('%') || self.key == "AofB") {
            return self.key.clone();
        }
        parts.join(if self.key == "AofB" { " of " } else { " " })
    }
}

pub(crate) fn format(key: &str, variables: Vec<(&str, NameTemplate)>) -> NameTemplate {
    NameTemplate {
        key: key.to_owned(),
        literal: false,
        variables: variables
            .into_iter()
            .map(|(name, value)| NameVariable {
                name: name.to_owned(),
                value,
            })
            .collect(),
    }
}

pub(crate) fn literal(text: &str) -> NameTemplate {
    NameTemplate {
        literal: true,
        ..NameTemplate::plain(text)
    }
}

/// `a`, `b`, … `z`, `aa`, `ab`, …
pub fn letter(index: usize) -> String {
    let this = char::from(b'a' + (index % 26) as u8);
    match index / 26 {
        0 => this.to_string(),
        n => format!("{}{this}", letter(n - 1)),
    }
}

/// The name key of the `k`th of the `n` stars a system letters.
pub(crate) fn star_name_key(k: u32, n: u32) -> String {
    format!("{STAR_NAME}{k}_OF_{n}")
}

/// The name key of each of a system's star bodies, in the order the system lists them,
/// given whether each has a name of its own: `None` for one that has, and
/// `STAR_NAME_k_OF_n` for the `k`th of the `n` that have not. The Great Wound's one unnamed
/// black hole of eleven is `STAR_NAME_1_OF_1`.
pub fn star_name_keys(named: impl IntoIterator<Item = bool>) -> Vec<Option<String>> {
    let named: Vec<bool> = named.into_iter().collect();
    let n = as_u32(named.iter().filter(|&&named| !named).count());
    let mut k = 0;
    named
        .into_iter()
        .map(|named| {
            (!named).then(|| {
                k += 1;
                star_name_key(k, n)
            })
        })
        .collect()
}

/// Each value of a variable keyed by one of `variable_keys` inside the name `name`, at any
/// depth, that `matches`. The walk does not go inside a value that matches.
pub(crate) fn variable_values<'n>(
    name: &'n Node,
    src: &[u8],
    variable_keys: &[&str],
    matches: &dyn Fn(&Node) -> bool,
) -> Vec<&'n Node> {
    let mut out = Vec::new();
    walk_variables(name, src, variable_keys, matches, &mut out);
    out
}

fn walk_variables<'n>(
    name: &'n Node,
    src: &[u8],
    variable_keys: &[&str],
    matches: &dyn Fn(&Node) -> bool,
    out: &mut Vec<&'n Node>,
) {
    let Some(variables) = name.find(keys::VARIABLES, src) else {
        return;
    };
    for variable in variables.children() {
        let Some(value) = variable.find(keys::VALUE, src) else {
            continue;
        };
        let keyed = variable
            .find(keys::KEY, src)
            .and_then(|key| key.scalar_str(src))
            .is_some_and(|key| variable_keys.contains(&key));
        if keyed && matches(value) {
            out.push(value);
        } else {
            walk_variables(value, src, variable_keys, matches, out);
        }
    }
}
