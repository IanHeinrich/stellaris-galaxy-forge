//! My systems, the player's list of saved systems.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use sgf_core::saved_system::library::Library;

/// The list, in the folder `run` names; until then there is none.
#[derive(Default)]
pub struct SavedSystems(OnceLock<Arc<Library>>);

impl SavedSystems {
    /// Keep the list in `folder`, set once.
    pub fn keep_in(&self, folder: PathBuf) {
        let _ = self.0.set(Arc::new(Library::new(folder)));
    }

    pub fn library(&self) -> Option<Arc<Library>> {
        self.0.get().cloned()
    }
}
