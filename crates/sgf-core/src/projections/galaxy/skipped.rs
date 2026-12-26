//! What the readers of a save went past because it can't be read. It stays in the file byte for
//! byte, and each part of it is an issue.

use std::collections::{BTreeMap, HashMap};

use crate::keys;
use crate::projections::galaxy::ProjectionError;

/// One entry or section a reader left out.
#[derive(Debug, Clone, PartialEq)]
pub struct Skip {
    pub error: ProjectionError,
    /// The systems it is known to stand in.
    pub systems: Vec<u32>,
    /// The name it goes by, when it has no id: a nebula's.
    pub name: Option<String>,
}

/// Every entry and section the readers left out, each once.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Skipped(BTreeMap<(&'static str, Option<u64>), Skip>);

impl Skipped {
    /// What was read, or `None` once what can't be is listed.
    pub(crate) fn keep<T>(&mut self, read: Result<T, ProjectionError>) -> Option<T> {
        self.keep_in(&[], read)
    }

    /// [`Self::keep`] of something that stands in `systems`.
    pub(crate) fn keep_in<T>(
        &mut self,
        systems: &[u32],
        read: Result<T, ProjectionError>,
    ) -> Option<T> {
        match read {
            Ok(read) => Some(read),
            Err(error) => {
                self.list_in(systems, error);
                None
            }
        }
    }

    /// List `error`. An entry with several parts that can't be read is listed for the first.
    pub(crate) fn list(&mut self, error: ProjectionError) {
        self.list_in(&[], error);
    }

    /// [`Self::list`] of something that stands in `systems`.
    pub(crate) fn list_in(&mut self, systems: &[u32], error: ProjectionError) {
        self.add(systems, error);
    }

    /// [`Self::list_in`] of something that goes by the name `name`.
    pub(crate) fn list_named(&mut self, name: String, systems: &[u32], error: ProjectionError) {
        self.add(systems, error).name = Some(name);
    }

    fn add(&mut self, systems: &[u32], error: ProjectionError) -> &mut Skip {
        let skip = self.0.entry(error.place()).or_insert(Skip {
            error,
            systems: Vec::new(),
            name: None,
        });
        for &system in systems {
            if !skip.systems.contains(&system) {
                skip.systems.push(system);
            }
        }
        skip
    }

    /// Forget what was left out of `section`, which is about to be read again.
    pub(crate) fn forget(&mut self, section: &str) {
        self.0.retain(|(name, _), _| *name != section);
    }

    /// Forget entry `id` of `section`, which is about to be read again.
    pub(crate) fn forget_entry(&mut self, section: &'static str, id: u32) {
        self.0.remove(&(section, Some(u64::from(id))));
    }

    /// Say which system each entry listed for `section` stands in, by its id in `systems`.
    pub(crate) fn stand_in(&mut self, section: &str, systems: &HashMap<u32, u32>) {
        for ((name, id), skip) in &mut self.0 {
            let id = id.and_then(|id| u32::try_from(id).ok());
            if *name == section
                && let Some(&system) = id.and_then(|id| systems.get(&id))
                && !skip.systems.contains(&system)
            {
                skip.systems.push(system);
            }
        }
    }

    /// Why the first system that was left out can't be read.
    pub(crate) fn unread_system(&self) -> Option<&ProjectionError> {
        self.0
            .iter()
            .find(|((section, _), _)| *section == keys::GALACTIC_OBJECT)
            .map(|(_, skip)| &skip.error)
    }

    /// Whether system `id`'s entry was left out: the save holds it, and the galaxy doesn't.
    pub(crate) fn holds_system(&self, id: u32) -> bool {
        self.0
            .contains_key(&(keys::GALACTIC_OBJECT, Some(u64::from(id))))
    }

    /// The systems whose entries were left out, ascending.
    pub(crate) fn systems(&self) -> impl Iterator<Item = u32> {
        self.0
            .keys()
            .filter(|(section, _)| *section == keys::GALACTIC_OBJECT)
            .filter_map(|(_, id)| u32::try_from((*id)?).ok())
    }

    /// Each entry left out.
    pub(crate) fn all(&self) -> impl Iterator<Item = &Skip> {
        self.0.values()
    }

    /// Each entry left out, less the ones `known` lists too.
    pub(crate) fn beyond<'s>(&'s self, known: &'s Self) -> impl Iterator<Item = &'s Skip> {
        self.0
            .iter()
            .filter(|(place, skip)| known.0.get(place).is_none_or(|k| k.error != skip.error))
            .map(|(_, skip)| skip)
    }
}
