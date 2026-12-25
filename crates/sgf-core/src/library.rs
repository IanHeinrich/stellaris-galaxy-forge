//! What an Open screen lists as saves: where this machine keeps them, and what stands in
//! each campaign folder. Reading a `.sav` itself is [`crate::archive`]'s job; this only
//! finds the files and opens as few of them as a listing needs.

mod user_dir;

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use std::{fs, io, slice};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::archive::{SaveMeta, read_meta_only};
pub use user_dir::{
    IgnoredGameDataPath, UserDir, UserDirLookup, UserDirSource, holds_playset, is_user_dir,
    resolve_user_dir,
};

/// Stellaris on Steam, which names its Steam Cloud directory.
const STELLARIS_APP_ID: &str = "281990";

/// The folder the game writes saves into, under the user folder and under Steam Cloud's.
const SAVE_GAMES: &str = "save games";

/// One `.sav` found under a Stellaris save directory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SaveFile {
    pub path: String,
    /// The folder the file sits in; the game lists these as campaigns.
    pub campaign: String,
    pub file_name: String,
    /// `None` when the archive could not be read; the entry is still listed.
    pub meta: Option<SaveMeta>,
    /// Last modification, seconds since the Unix epoch.
    #[ts(type = "number")]
    pub modified: i64,
    #[ts(type = "number")]
    pub size: u64,
    /// Under a Steam Cloud directory, where Steam may overwrite the file with its cloud copy.
    pub cloud: bool,
}

/// A campaign folder as a save list shows it before its saves are read: the file names
/// it holds, when it was last written, and the header of its newest save (one archive
/// opened per folder, not one per save).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CampaignListing {
    /// The folder itself, the argument [`list_campaign_saves`] takes.
    pub dir: String,
    /// The folder's name, which the game lists as the campaign.
    pub name: String,
    /// Empire name of the newest save.
    pub empire: Option<String>,
    /// Every save's file name, newest first, from the folder listing alone.
    pub file_names: Vec<String>,
    /// Newest save's modification, seconds since the Unix epoch.
    #[ts(type = "number")]
    pub newest: i64,
    /// Read from the newest save only; `None` when that archive could not be read.
    pub meta: Option<SaveMeta>,
    /// See [`SaveFile::cloud`].
    pub cloud: bool,
}

/// The save directory under the user folder `user_dir`, when it exists.
pub fn find_save_dirs(user_dir: Option<&Path>) -> Vec<PathBuf> {
    user_dir
        .map(|dir| dir.join(SAVE_GAMES))
        .filter(|p| p.is_dir())
        .into_iter()
        .collect()
}

/// The save directories this machine has: the one under the user folder `user_dir`, then
/// the Steam Cloud ones.
pub fn save_roots(user_dir: Option<&Path>) -> Vec<(PathBuf, bool)> {
    find_save_dirs(user_dir)
        .into_iter()
        .map(|d| (d, false))
        .chain(find_cloud_save_dirs().into_iter().map(|d| (d, true)))
        .collect()
}

/// Every campaign folder under [`save_roots`], newest first.
pub fn list_campaigns(user_dir: Option<&Path>) -> Vec<CampaignListing> {
    list_campaigns_in(&save_roots(user_dir))
}

/// Every folder under `roots` holding at least one `.sav`, newest first: each root
/// itself, for the saves the game wrote loose, and each of its campaign folders.
pub fn list_campaigns_in(roots: &[(PathBuf, bool)]) -> Vec<CampaignListing> {
    let mut campaigns: Vec<CampaignListing> = roots
        .iter()
        .flat_map(|(dir, cloud)| {
            std::iter::once(dir.clone())
                .chain(subdirs(dir))
                .filter_map(|d| campaign_listing(&d, *cloud))
        })
        .collect();
    campaigns.sort_by(|a, b| b.newest.cmp(&a.newest).then(a.dir.cmp(&b.dir)));
    campaigns
}

/// Every `.sav` directly in the campaign folder `dir`, newest first.
pub fn list_campaign_saves(dir: &Path) -> Vec<SaveFile> {
    list_campaign_saves_in(dir, is_cloud_save(dir))
}

/// [`list_campaign_saves`] with the Steam Cloud flag supplied rather than discovered.
pub fn list_campaign_saves_in(dir: &Path, cloud: bool) -> Vec<SaveFile> {
    let mut saves = Vec::new();
    collect_saves(dir, &dir_name(dir), cloud, &mut saves);
    sort_newest_first(&mut saves);
    saves
}

/// `dir` as a campaign, or `None` when it holds no save. Only the newest save's archive
/// is opened.
fn campaign_listing(dir: &Path, cloud: bool) -> Option<CampaignListing> {
    let mut entries = sav_entries(dir);
    entries.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.path.cmp(&b.path)));
    let newest = entries.first()?;
    let meta = read_meta_only(&newest.path).ok();
    Some(CampaignListing {
        dir: dir.to_string_lossy().into_owned(),
        name: dir_name(dir),
        empire: meta.as_ref().map(|m| m.name.clone()),
        newest: newest.modified,
        meta,
        cloud,
        file_names: entries.into_iter().map(|e| e.file_name).collect(),
    })
}

fn sort_newest_first(saves: &mut [SaveFile]) {
    saves.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.path.cmp(&b.path)));
}

fn dir_name(dir: &Path) -> String {
    dir.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn subdirs(dir: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs
}

/// A `.sav` found on disk, before its archive is opened.
struct SavEntry {
    path: PathBuf,
    file_name: String,
    modified: i64,
    size: u64,
}

/// Every `.sav` directly under `dir`, in whatever order the filesystem gives them.
fn sav_entries(dir: &Path) -> Vec<SavEntry> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_file()
                || !path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("sav"))
            {
                return None;
            }
            let md = entry.metadata().ok()?;
            Some(SavEntry {
                path,
                file_name: entry.file_name().to_string_lossy().into_owned(),
                modified: md
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX)),
                size: md.len(),
            })
        })
        .collect()
}

fn collect_saves(dir: &Path, campaign: &str, cloud: bool, out: &mut Vec<SaveFile>) {
    out.extend(sav_entries(dir).into_iter().map(|entry| SaveFile {
        path: entry.path.to_string_lossy().into_owned(),
        campaign: campaign.to_owned(),
        file_name: entry.file_name,
        meta: read_meta_only(&entry.path).ok(),
        modified: entry.modified,
        size: entry.size,
        cloud,
    }));
}

/// Steam Cloud save directories that exist on this machine, one per Steam account.
/// Steam may overwrite a file under these with its cloud copy.
pub fn find_cloud_save_dirs() -> Vec<PathBuf> {
    cloud_dirs_under(&steam_roots())
}

/// `userdata/<account>/281990/remote/save games` under each Steam install in `roots`.
pub fn cloud_dirs_under(roots: &[PathBuf]) -> Vec<PathBuf> {
    look_for_cloud_dirs(roots).0
}

/// [`cloud_dirs_under`], and each folder that is there but couldn't be looked through.
fn look_for_cloud_dirs(roots: &[PathBuf]) -> (Vec<PathBuf>, Vec<(PathBuf, io::Error)>) {
    const TAIL: [&str; 3] = [STELLARIS_APP_ID, "remote", SAVE_GAMES];
    let mut found = Vec::new();
    let mut unread = Vec::new();
    for root in roots {
        let userdata = root.join("userdata");
        let accounts = match fs::read_dir(&userdata) {
            Ok(accounts) => accounts,
            Err(e) => {
                if !is_absent(&e) {
                    unread.push((userdata, e));
                }
                continue;
            }
        };
        for account in accounts {
            let account = match account {
                Ok(account) => account.path(),
                Err(e) => {
                    unread.push((userdata.clone(), e));
                    continue;
                }
            };
            let dir = TAIL.iter().fold(account.clone(), |p, part| p.join(part));
            match fs::metadata(&dir) {
                Ok(meta) if meta.is_dir() => found.push(dir),
                Err(e) if !is_absent(&e) => unread.push((account, e)),
                _ => {}
            }
        }
    }
    (found, unread)
}

/// Whether `e` says that nothing is there, rather than that it couldn't be looked at.
fn is_absent(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

/// Whether a file is at `path`; fails when that couldn't be looked at.
pub fn is_file(path: &Path) -> io::Result<bool> {
    match fs::metadata(path) {
        Ok(meta) => Ok(meta.is_file()),
        Err(e) if is_absent(&e) => Ok(false),
        Err(e) => Err(e),
    }
}

/// Whether `path` lies under a Steam Cloud save directory of this machine, as far as they can be
/// read.
pub fn is_cloud_save(path: &Path) -> bool {
    is_cloud_save_in(path, &find_cloud_save_dirs())
}

/// [`is_cloud_save`], but fails when `path` lies under a Steam folder that couldn't be read.
pub fn check_cloud_save(path: &Path) -> io::Result<bool> {
    let (found, unread) = look_for_cloud_dirs(&steam_roots());
    if is_cloud_save_in(path, &found) {
        return Ok(true);
    }
    let over = |(dir, _): &(PathBuf, io::Error)| is_cloud_save_in(path, slice::from_ref(dir));
    match unread.into_iter().find(over) {
        Some((_, e)) => Err(e),
        None => Ok(false),
    }
}

/// Whether `path` lies under one of `cloud_dirs`. Paths are canonicalised when they exist
/// (the file's parent suffices for a file not written yet), otherwise compared as given.
pub fn is_cloud_save_in(path: &Path, cloud_dirs: &[PathBuf]) -> bool {
    cloud_dirs
        .iter()
        .any(|dir| match (canonical(path), fs::canonicalize(dir)) {
            (Some(p), Ok(d)) => p.starts_with(d),
            _ => path.starts_with(dir),
        })
}

/// Steam installs this machine may have: `STEAM_PATH`, then the platform defaults.
pub fn steam_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = std::env::var_os("STEAM_PATH")
        .map(PathBuf::from)
        .into_iter()
        .collect();
    if cfg!(windows) {
        roots.extend(
            ["ProgramFiles(x86)", "ProgramFiles"]
                .iter()
                .filter_map(std::env::var_os)
                .map(|dir| PathBuf::from(dir).join("Steam")),
        );
    } else if cfg!(target_os = "macos") {
        roots.extend(dirs::home_dir().map(|h| h.join("Library/Application Support/Steam")));
    } else {
        roots.extend(
            dirs::home_dir()
                .into_iter()
                .flat_map(|h| [h.join(".steam/steam"), h.join(".local/share/Steam")]),
        );
    }
    roots
}

fn canonical(path: &Path) -> Option<PathBuf> {
    fs::canonicalize(path).ok().or_else(|| {
        let parent = fs::canonicalize(path.parent()?).ok()?;
        Some(parent.join(path.file_name()?))
    })
}
