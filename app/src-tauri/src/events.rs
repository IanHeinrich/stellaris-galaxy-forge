//! The names of the events the shell emits, written to `app/src/generated/shell.ts` for the app.

pub const PROGRESS_EVENT: &str = "sgf://progress";
pub const GAME_DATA_CHANGED_EVENT: &str = "sgf://gamedata-changed";
pub const DOCUMENT_CHANGED_EVENT: &str = "sgf://document-changed";
pub const DAMAGE_FOUND_EVENT: &str = "sgf://damage-found";
pub const KNOWN_PROBLEMS_CHANGED_EVENT: &str = "sgf://known-problems-changed";
pub const CRASHED_EVENT: &str = "sgf://crashed";
pub const BUG_REPORT_EVENT: &str = "sgf://bug-report";
pub const LINK_EVENT: &str = "sgf://link";
pub const UPDATE_PROGRESS_EVENT: &str = "sgf://update-progress";
