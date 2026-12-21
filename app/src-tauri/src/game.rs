//! Whether Stellaris is running on this machine, found by its process.

use std::ffi::OsStr;

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

/// The game's process id, the lowest when several match, so the answer holds from one save to
/// the next; `None` when it is not running or the process list can't be read.
pub fn running_pid() -> Option<u32> {
    let mut system = System::new();
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    system
        .processes()
        .values()
        .filter(|process| is_stellaris(process.name()))
        .map(|process| process.pid().as_u32())
        .min()
}

/// `stellaris.exe` on Windows, and also under Proton; `stellaris` on Linux and macOS.
fn is_stellaris(name: &OsStr) -> bool {
    let name = name.to_string_lossy();
    name.eq_ignore_ascii_case("stellaris") || name.eq_ignore_ascii_case("stellaris.exe")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_matches_on_every_platform_and_nothing_else_does() {
        for name in ["stellaris.exe", "Stellaris.exe", "stellaris", "Stellaris"] {
            assert!(is_stellaris(OsStr::new(name)), "{name}");
        }
        for name in [
            "Stellaris Galaxy Forge.exe",
            "sgf-app.exe",
            "stellaris.exe.bak",
            "Paradox Launcher.exe",
            "dowser.exe",
        ] {
            assert!(!is_stellaris(OsStr::new(name)), "{name}");
        }
    }
}
