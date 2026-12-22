//! `common/name_lists`: the `character_names` a new leader is named from, as its
//! `README_NAME_LISTS.txt` has the game draw one.

use std::sync::Arc;

use sgf_core::cst::Node;
use sgf_core::projections::name::NameTemplate;

use crate::Diagnostic;
use crate::install::layers::Layout;
use crate::install::script::{self, Def, Variables, list_items};
use crate::registries::registry::Registry;
use crate::rng::Rng;

pub(crate) const DIR: &str = "common/name_lists";

pub(crate) const FEMALE: &str = "female";
pub(crate) const MALE: &str = "male";

pub(crate) type NameLists = Registry<NameList>;

/// The names of a species' characters, by culture, each with its `weight`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NameList {
    cultures: Vec<(Culture, f64)>,
}

#[derive(Debug, Clone, PartialEq)]
struct Culture {
    full: Names,
    first: Names,
    second: Names,
}

/// One list of names for either gender, and one for each.
#[derive(Debug, Clone, PartialEq)]
struct Names {
    any: Vec<String>,
    female: Vec<String>,
    male: Vec<String>,
}

impl Names {
    fn read(culture: &Node, key: &str, src: &[u8]) -> Self {
        let list = |key: &str| list_items(culture, key, src);
        Self {
            any: list(key),
            female: list(&format!("{key}_{FEMALE}")),
            male: list(&format!("{key}_{MALE}")),
        }
    }

    fn of(&self, gender: &str) -> &[String] {
        match gender {
            FEMALE => &self.female,
            MALE => &self.male,
            _ => &self.any,
        }
    }

    /// The names a leader of `gender` can have: those of the gender, else those of either.
    fn open(&self, gender: Option<&str>) -> &[String] {
        match gender.map(|gender| self.of(gender)) {
            Some(names) if !names.is_empty() => names,
            _ => &self.any,
        }
    }
}

impl Culture {
    /// One of the genders the culture has names for, for a leader who has none.
    fn stand_in(&self, rng: &mut Rng) -> Option<&'static str> {
        let named = |gender: &&str| {
            let lists = [&self.full, &self.first, &self.second];
            lists.iter().any(|names| !names.of(gender).is_empty())
        };
        let genders: Vec<_> = [FEMALE, MALE].into_iter().filter(named).collect();
        rng.pick(&genders).copied()
    }
}

impl NameList {
    fn read(def: &Def) -> Self {
        let src = &def.src;
        let cultures = def.node.find("character_names", src);
        let cultures = cultures.map(Node::children).unwrap_or_default();
        let read = |culture: &Node| {
            let names = |key| Names::read(culture, key, src);
            let read = Culture {
                full: names("full_names"),
                first: names("first_names"),
                second: names("second_names"),
            };
            (read, def.number_in(culture, "weight").unwrap_or(1.0))
        };
        Self {
            cultures: cultures.iter().map(read).collect(),
        }
    }

    /// A name for a leader of `gender`, `None` for one without: a full name, or a first and a
    /// second one, each as likely where the culture has both.
    pub(crate) fn draw(&self, rng: &mut Rng, gender: Option<&str>) -> Option<NameTemplate> {
        let culture = rng.weighted(&self.cultures)?;
        let gender = gender.or_else(|| culture.stand_in(rng));
        let [full, first, second] =
            [&culture.full, &culture.first, &culture.second].map(|names| names.open(gender));
        let two = !first.is_empty() && !second.is_empty();
        if !full.is_empty() && (!two || rng.pick(&[true, false]) == Some(&true)) {
            return rng.pick(full).map(|name| NameTemplate::plain(name));
        }
        let first = NameTemplate::plain(rng.pick(first)?);
        Some(match rng.pick(second) {
            Some(second) => NameTemplate::two_part(first, NameTemplate::plain(second)),
            None => first,
        })
    }
}

/// Every name list, by its key.
pub(crate) fn load(
    layout: &Layout,
    globals: &Arc<Variables>,
    diagnostics: &mut Vec<Diagnostic>,
) -> NameLists {
    script::parse_dir(layout, DIR, globals, diagnostics)
        .into_iter()
        .map(|(key, def)| (key, NameList::read(&def)))
        .collect()
}
