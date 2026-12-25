//! The key shape of a `gamestate`: every key path with how often it occurs, and the
//! difference between two, so a game update shows which keys the core reads moved.
//!
//! Values are not shape. An entity id collapses to `#`, an anonymous block to `[]`, and
//! the names under `flags`, `variables` and `ship_names`, which are free-form data, to
//! `*`.

use std::collections::BTreeMap;

use crate::cst::{self, CstError, Node};
use crate::keys;
use crate::scan::{self, ScanError};

const ID: &str = "#";
const ANONYMOUS: &str = "[]";
const FREE_FORM: &str = "*";
/// Blocks whose keys are data, not shape.
const FREE_FORM_BLOCKS: &[&str] = &[keys::FLAGS, keys::VARIABLES, keys::SHIP_NAMES];
const SEPARATOR: char = '/';

#[derive(Debug, thiserror::Error)]
pub enum Error {
    Scan(#[from] ScanError),
    Section {
        section: String,
        #[source]
        source: CstError,
    },
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Scan(e) => write!(f, "gamestate: {e}"),
            Self::Section { section, source } => write!(f, "{section}: {source}"),
        }
    }
}

/// The paths of one shape that the other lacks, in path order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShapeDiff {
    pub added: Vec<String>,
    pub removed: Vec<String>,
}

/// Every key path in `bytes` with its count, parsed one top-level section at a time.
pub fn key_paths(bytes: &[u8]) -> Result<BTreeMap<String, usize>, Error> {
    let index = scan::scan(bytes)?;
    let mut paths = BTreeMap::new();
    let mut path = String::new();
    for section in index.sections() {
        // A whole section of a late save, such as its pops, holds nearly as many nodes as an
        // entity may, so none is refused for its size.
        let root = cst::parse_within(section.stmt.slice(bytes), section.stmt.start, usize::MAX)
            .map_err(|source| Error::Section {
                section: scan::key_name(bytes, section).into_owned(),
                source,
            })?;
        walk(&root, bytes, &mut path, &mut paths);
    }
    Ok(paths)
}

/// The paths in `new` that `old` lacks and the other way round; counts are not compared.
pub fn diff(old: &BTreeMap<String, usize>, new: &BTreeMap<String, usize>) -> ShapeDiff {
    ShapeDiff {
        added: new
            .keys()
            .filter(|p| !old.contains_key(*p))
            .cloned()
            .collect(),
        removed: old
            .keys()
            .filter(|p| !new.contains_key(*p))
            .cloned()
            .collect(),
    }
}

/// The top-level section a path belongs to: its first component.
pub fn section_of(path: &str) -> &str {
    path.split(SEPARATOR).next().unwrap_or(path)
}

fn walk(node: &Node, src: &[u8], path: &mut String, paths: &mut BTreeMap<String, usize>) {
    let free_form = path
        .rsplit(SEPARATOR)
        .next()
        .is_some_and(|block| FREE_FORM_BLOCKS.contains(&block));
    for child in node.children() {
        let component = match child.key {
            _ if free_form => FREE_FORM.into(),
            Some(key) => {
                let key = scan::unquote(key.slice(src));
                if is_id(key) {
                    ID.into()
                } else {
                    String::from_utf8_lossy(key)
                }
            }
            None if child.children().is_empty() && child.scalar_span().is_some() => continue,
            None => ANONYMOUS.into(),
        };
        let len = path.len();
        push(path, &component);
        count(paths, path);
        walk(child, src, path, paths);
        path.truncate(len);
    }
}

fn push(path: &mut String, component: &str) {
    if !path.is_empty() {
        path.push(SEPARATOR);
    }
    path.push_str(component);
}

fn count(paths: &mut BTreeMap<String, usize>, path: &str) {
    match paths.get_mut(path) {
        Some(n) => *n += 1,
        None => {
            paths.insert(path.to_owned(), 1);
        }
    }
}

fn is_id(key: &[u8]) -> bool {
    !key.is_empty() && key.iter().all(u8::is_ascii_digit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::paths::KEY_PATHS;

    const FIXTURE: &[u8] = b"galaxy={ shape=elliptical design=x }\ncountry={ 0={ flags={ a=1 b={ days=2 } } flag={ colors={ \"red\" \"blue\" } } } 1=none }\nnebula={ galactic_object={ 3 4 } }\nnebula={ galactic_object={ 5 } }\nlist={ { x=1 } { x=2 } }\ndeep={ a={ b={ c={ d={ e={ f=1 } } } } } }\n";

    #[test]
    fn paths_collapse_ids_lists_and_free_form_blocks() {
        let paths = key_paths(FIXTURE).unwrap();
        let listed: Vec<(&str, usize)> = paths.iter().map(|(p, n)| (p.as_str(), *n)).collect();
        assert_eq!(
            listed,
            [
                ("country", 1),
                ("country/#", 2),
                ("country/#/flag", 1),
                ("country/#/flag/colors", 1),
                ("country/#/flags", 1),
                ("country/#/flags/*", 2),
                ("country/#/flags/*/days", 1),
                ("deep", 1),
                ("deep/a", 1),
                ("deep/a/b", 1),
                ("deep/a/b/c", 1),
                ("deep/a/b/c/d", 1),
                ("deep/a/b/c/d/e", 1),
                ("deep/a/b/c/d/e/f", 1),
                ("galaxy", 1),
                ("galaxy/design", 1),
                ("galaxy/shape", 1),
                ("list", 1),
                ("list/[]", 2),
                ("list/[]/x", 2),
                ("nebula", 2),
                ("nebula/galactic_object", 2),
            ]
        );
    }

    /// A `gamestate` that holds a key at `row` of the key path list.
    fn holding(row: &str) -> String {
        let mut words: Vec<&str> = row.split('/').collect();
        let last = words.pop().unwrap();
        let mut text = format!("{}=1", if last == ID { "1" } else { last });
        if last == ANONYMOUS {
            text = "{ x=1 }".to_owned();
        }
        for word in words.into_iter().rev() {
            text = match word {
                ID => format!("1={{ {text} }}"),
                ANONYMOUS => format!("{{ {text} }}"),
                word => format!("{word}={{ {text} }}"),
            };
        }
        text
    }

    #[test]
    fn every_row_of_the_key_path_list_is_deep_enough_to_be_listed() {
        let unlisted: Vec<&str> = KEY_PATHS
            .iter()
            .map(|row| row.path)
            // A flag's or a variable's name is data, listed as `*`.
            .filter(|row| {
                let words: Vec<&str> = row.split('/').collect();
                !words
                    .windows(2)
                    .any(|pair| FREE_FORM_BLOCKS.contains(&pair[0]) && pair[1] != FREE_FORM)
            })
            .filter(|row| {
                !key_paths(holding(row).as_bytes())
                    .unwrap()
                    .contains_key(*row)
            })
            .collect();
        assert_eq!(unlisted, Vec::<&str>::new());
    }

    #[test]
    fn diff_lists_what_each_side_lacks_and_ignores_counts() {
        let old = key_paths(FIXTURE).unwrap();
        let mut new = old.clone();
        new.remove("galaxy/design");
        new.insert("galaxy/arm".to_owned(), 1);
        *new.get_mut("nebula").unwrap() = 9;
        let d = diff(&old, &new);
        assert_eq!(d.added, ["galaxy/arm"]);
        assert_eq!(d.removed, ["galaxy/design"]);
        assert_eq!(section_of("galaxy/design"), "galaxy");
        assert_eq!(section_of("galaxy"), "galaxy");
    }
}
