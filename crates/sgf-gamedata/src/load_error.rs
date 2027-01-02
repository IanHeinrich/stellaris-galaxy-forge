//! Why no game data loaded.

use std::path::PathBuf;

use sgf_core::message::Message;

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    NoInstall { searched: Vec<PathBuf> },
}

impl LoadError {
    /// Why no game data loaded, as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::NoInstall { searched } if searched.is_empty() => {
                Message::new("errors.no_install_no_steam")
            }
            Self::NoInstall { searched } => {
                Message::new("errors.no_install").arg("searched", join_paths(searched))
            }
        }
    }
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

fn join_paths(paths: &[PathBuf]) -> String {
    paths
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join(", ")
}
