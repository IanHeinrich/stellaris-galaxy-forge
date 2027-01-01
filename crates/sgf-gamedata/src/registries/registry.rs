//! The shape every definition registry shares: entries keyed by their
//! definition key, last key wins.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::Diagnostic;
use crate::install::layers::Layout;
use crate::install::script::{self, Def, ParsedDir, Variables};

/// A definition read from one `common/` directory, one entry per key.
pub(crate) trait FromDef: Sized {
    const DIR: &'static str;

    /// True for a definition under `DIR` that this registry does not represent, left out
    /// before `read` is called. Most registries keep the default: every definition counts.
    fn skip(_def: &Def) -> bool {
        false
    }

    fn read(key: String, def: &Def) -> Self;
}

#[derive(Debug, Clone)]
pub struct Registry<T>(BTreeMap<String, T>);

impl<T> Default for Registry<T> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

impl<T> Registry<T> {
    pub fn get(&self, key: &str) -> Option<&T> {
        self.0.get(key)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.0.values()
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = (&str, &T)> {
        self.0.iter().map(|(key, value)| (key.as_str(), value))
    }

    pub(crate) fn insert(&mut self, key: String, value: T) {
        self.0.insert(key, value);
    }

    pub(crate) fn get_mut(&mut self, key: &str) -> Option<&mut T> {
        self.0.get_mut(key)
    }
}

/// Every definition of `T::DIR` across the layout, keyed, last key wins.
pub(crate) fn load<T: FromDef>(
    layout: &Layout,
    globals: &Arc<Variables>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Registry<T> {
    from_defs(&script::parse_dir(layout, T::DIR, globals, diagnostics))
}

/// The registry `defs`, the definitions of `T::DIR`, feed.
pub(crate) fn from_defs<T: FromDef>(defs: &BTreeMap<String, Def>) -> Registry<T> {
    defs.iter()
        .filter(|(_, def)| !T::skip(def))
        .map(|(key, def)| (key.clone(), T::read(key.clone(), def)))
        .collect()
}

impl<T> FromIterator<(String, T)> for Registry<T> {
    fn from_iter<I: IntoIterator<Item = (String, T)>>(entries: I) -> Self {
        Self(entries.into_iter().collect())
    }
}

/// Definitions in the order the files define them, found by key too.
#[derive(Debug, Clone)]
pub struct InOrder<T> {
    entries: Vec<T>,
    places: HashMap<String, usize>,
}

impl<T> Default for InOrder<T> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            places: HashMap::new(),
        }
    }
}

impl<T> InOrder<T> {
    pub fn get(&self, key: &str) -> Option<&T> {
        self.entries.get(*self.places.get(key)?)
    }

    /// The one at `place` in the order.
    pub fn at(&self, place: usize) -> Option<&T> {
        self.entries.get(place)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.entries.iter()
    }

    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.entries.iter_mut()
    }
}

/// Entries whose keys do not repeat.
impl<T> FromIterator<(String, T)> for InOrder<T> {
    fn from_iter<I: IntoIterator<Item = (String, T)>>(entries: I) -> Self {
        let mut out = Self::default();
        for (key, value) in entries {
            out.places.insert(key, out.entries.len());
            out.entries.push(value);
        }
        out
    }
}

/// Every definition of `T::DIR` across the layout, in filename then file order. A key a later
/// file repeats keeps its place and is read as that file writes it.
pub(crate) fn load_in_order<T: FromDef>(
    layout: &Layout,
    globals: &Arc<Variables>,
    diagnostics: &mut Vec<Diagnostic>,
) -> InOrder<T> {
    in_order(
        ParsedDir::load(layout, T::DIR, diagnostics),
        globals,
        diagnostics,
    )
}

/// [`load_in_order`] of a directory already parsed.
pub(crate) fn in_order<T: FromDef>(
    dir: ParsedDir,
    globals: &Arc<Variables>,
    diagnostics: &mut Vec<Diagnostic>,
) -> InOrder<T> {
    dir.into_defs_in_order(globals, diagnostics)
        .into_iter()
        .filter(|(_, def)| !T::skip(def))
        .map(|(key, def)| (key.clone(), T::read(key, &def)))
        .collect()
}
