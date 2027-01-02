//! One table of a save as the reference rules read it.

use std::collections::{HashMap, HashSet};

impl<'t, T> Held<'t, T> {
    /// What `part` picks of what was read.
    pub(super) fn map<U>(self, part: impl FnOnce(&'t T) -> &'t U) -> Held<'t, U> {
        match self {
            Self::Missing => Held::Missing,
            Self::Unread => Held::Unread,
            Self::Read(read) => Held::Read(part(read)),
        }
    }
}

/// The entries of one table: each id in file order with whether it is live rather than a
/// tombstone, and what the rules read from the live ones.
pub(super) struct Table<T> {
    pub entries: Vec<(u32, bool)>,
    /// The first live entry of each id.
    pub live: HashMap<u32, T>,
    /// The live entries that can't be read: they count as there, and what they hold isn't known.
    pub unread: HashSet<u32>,
}

/// What a table has under an id.
pub(super) enum Held<'t, T> {
    Missing,
    /// A live entry that can't be read.
    Unread,
    Read(&'t T),
}

impl<T> Table<T> {
    pub(super) fn empty() -> Self {
        Self {
            entries: Vec::new(),
            live: HashMap::new(),
            unread: HashSet::new(),
        }
    }

    pub(super) fn has(&self, id: u32) -> bool {
        !matches!(self.held(id), Held::Missing)
    }

    pub(super) fn held(&self, id: u32) -> Held<'_, T> {
        match self.live.get(&id) {
            Some(read) => Held::Read(read),
            None if self.unread.contains(&id) => Held::Unread,
            None => Held::Missing,
        }
    }

    /// What was read of a live entry; `None` for one that isn't there or can't be read.
    pub(super) fn get(&self, id: u32) -> Option<&T> {
        self.live.get(&id)
    }

    /// The live entries that were read, in file order, an id held twice given once.
    pub(super) fn iter(&self) -> impl Iterator<Item = (u32, &T)> {
        let mut seen = HashSet::new();
        self.entries
            .iter()
            .filter(move |&&(id, live)| live && seen.insert(id))
            .filter_map(|&(id, _)| Some((id, self.live.get(&id)?)))
    }
}
