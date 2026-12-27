//! My systems, the player's list of saved systems.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use sgf_core::saved_system::SavedSystemError;
use sgf_core::saved_system::library::{Library, Skipped};

use super::relock;

#[derive(Default)]
pub struct SavedSystems {
    /// The list, in the folder `run` names; until then there is none.
    library: OnceLock<Arc<Library>>,
    /// Why each file the list passed over was last passed over in this run, by its name.
    skipped: Mutex<HashMap<String, SavedSystemError>>,
}

impl SavedSystems {
    /// Keep the list in `folder`, set once.
    pub fn keep_in(&self, folder: PathBuf) {
        let _ = self.library.set(Arc::new(Library::new(folder)));
    }

    pub fn library(&self) -> Option<Arc<Library>> {
        self.library.get().cloned()
    }

    /// Those of `skipped` that were not passed over before in this run, or for another reason.
    pub fn newly_skipped<'s>(&self, skipped: &'s [Skipped]) -> Vec<&'s Skipped> {
        let mut before = relock(&self.skipped);
        let mut is_new = |now: &&Skipped| {
            before.insert(now.file.clone(), now.why.clone()).as_ref() != Some(&now.why)
        };
        skipped.iter().filter(|now| is_new(now)).collect()
    }
}
