//! The app's own links on the web, which the app reads from `app/src/generated/shell.ts`, and which
//! links it opens.

use sgf_gamedata::views::WorkshopLinks;

pub const RELEASES_URL: &str =
    "https://github.com/IanHeinrich/stellaris-galaxy-forge/releases/latest";
pub const GUIDE_URL: &str = "https://ianheinrich.github.io/stellaris-galaxy-forge/";
/// The app's own Steam Workshop page, where a player can rate it.
pub const WORKSHOP_URL: &str = "https://steamcommunity.com/sharedfiles/filedetails/?id=3805578137";
/// The discussion on that page where a player posts a bug.
pub const BUG_REPORTS_URL: &str =
    "https://steamcommunity.com/workshop/filedetails/discussion/3805578137/362140865547843122/";

/// The folder of one language's app text on GitHub, where a player can correct a translation.
pub const LOCALES_URL: &str =
    "https://github.com/IanHeinrich/stellaris-galaxy-forge/tree/main/app/src/locales/";

/// Whether `url` is the folder of one language's app text: [`LOCALES_URL`] and a language tag.
fn is_locales_url(url: &str) -> bool {
    url.strip_prefix(LOCALES_URL).is_some_and(|tag| {
        !tag.is_empty() && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

/// Whether `url` is the guide's front page or a page under it.
fn is_guide_url(url: &str) -> bool {
    url.starts_with(GUIDE_URL)
}

/// The issues on GitHub, where a known problem is reported.
pub const ISSUES_URL: &str = "https://github.com/IanHeinrich/stellaris-galaxy-forge/issues/";

/// Whether `url` is one issue: [`ISSUES_URL`] and its number.
fn is_issue_url(url: &str) -> bool {
    url.strip_prefix(ISSUES_URL)
        .is_some_and(|issue| !issue.is_empty() && issue.chars().all(|c| c.is_ascii_digit()))
}

/// The Stellaris wiki, where the pages on ship parts give their numbers.
pub const WIKI_URL: &str = "https://stellaris.paradoxwikis.com/";

/// Whether `url` is one of the app's own links: the releases page, the app's Workshop page and its
/// bug reports, the guide, a language's app text, an issue on GitHub, the
/// Stellaris wiki and the [`WorkshopLinks`] pages.
pub fn is_ours(url: &str) -> bool {
    url == RELEASES_URL
        || url == WORKSHOP_URL
        || url == BUG_REPORTS_URL
        || is_guide_url(url)
        || is_locales_url(url)
        || is_issue_url(url)
        || url.starts_with(WIKI_URL)
        || WorkshopLinks::default().contains(url)
}
