use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use sgf_core::message::Message;
use sgf_core::views::{ErrorKind, SgfError};
use tauri::utils::config::BundleType;
use tauri::utils::platform::bundle_type;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_updater::UpdaterExt;

use super::io_error;
use crate::known_problems;
use crate::state::UpdateState;
use crate::views::{InstallKind, UpdateCheck, UpdateProgress, UpdateView};

pub const UPDATE_PROGRESS_EVENT: &str = "sgf://update-progress";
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
pub fn is_locales_url(url: &str) -> bool {
    url.strip_prefix(LOCALES_URL).is_some_and(|tag| {
        !tag.is_empty() && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

/// Whether `url` is the guide's front page or a page under it.
pub fn is_guide_url(url: &str) -> bool {
    url.starts_with(GUIDE_URL)
}

/// The issues on GitHub, where a known problem is reported.
pub const ISSUES_URL: &str = "https://github.com/IanHeinrich/stellaris-galaxy-forge/issues/";

/// Whether `url` is one issue: [`ISSUES_URL`] and its number.
pub fn is_issue_url(url: &str) -> bool {
    url.strip_prefix(ISSUES_URL)
        .is_some_and(|issue| !issue.is_empty() && issue.chars().all(|c| c.is_ascii_digit()))
}

/// Ask the endpoint what it offers, and park what it answers for `download_update`.
#[tauri::command]
pub async fn check_for_update<R: Runtime>(app: AppHandle<R>) -> Result<UpdateCheck, SgfError> {
    let current = app.package_info().version.to_string();
    let found = app
        .updater()
        .map_err(io_error)?
        .check()
        .await
        .map_err(io_error)?;
    let update = found.as_ref().map(|u| UpdateView {
        version: u.version.clone(),
        notes: u.body.clone().unwrap_or_default(),
        date: u
            .raw_json
            .get("pub_date")
            .and_then(|v| v.as_str())
            .map(str::to_owned),
        install: install_kind(),
    });
    app.state::<UpdateState>().put(found);
    Ok(UpdateCheck {
        current,
        update,
        releases_url: RELEASES_URL.into(),
    })
}

fn no_update() -> SgfError {
    SgfError::new(ErrorKind::NotFound, Message::new("errors.app.no_update"))
}

/// Download the parked update and keep its bytes beside it, once the plugin has checked their
/// signature. An update already downloaded is not downloaded again.
#[tauri::command]
pub async fn download_update<R: Runtime>(app: AppHandle<R>) -> Result<(), SgfError> {
    let parked = app.state::<UpdateState>().get().ok_or_else(no_update)?;
    if parked.bytes.is_some() {
        return Ok(());
    }

    let downloaded = Arc::new(AtomicU64::new(0));
    let counted = Arc::clone(&downloaded);
    let chunked = app.clone();
    let finished = app.clone();
    let bytes = parked
        .update
        .download(
            move |chunk, total| {
                let chunk = chunk as u64;
                let downloaded = counted.fetch_add(chunk, Ordering::Relaxed) + chunk;
                let _ = chunked.emit(
                    UPDATE_PROGRESS_EVENT,
                    UpdateProgress {
                        downloaded,
                        total,
                        done: false,
                    },
                );
            },
            move || {
                let _ = finished.emit(
                    UPDATE_PROGRESS_EVENT,
                    UpdateProgress {
                        downloaded: downloaded.load(Ordering::Relaxed),
                        total: None,
                        done: true,
                    },
                );
            },
        )
        .await
        .map_err(io_error)?;
    app.state::<UpdateState>().keep_bytes(&parked.update, bytes);
    Ok(())
}

/// Run the downloaded update, which stays parked for a retry if it fails. On Windows the
/// installer ends this process itself; elsewhere the app restarts.
#[tauri::command]
pub async fn install_update<R: Runtime>(app: AppHandle<R>) -> Result<(), SgfError> {
    let parked = app.state::<UpdateState>().get().ok_or_else(no_update)?;
    let bytes = parked.bytes.ok_or_else(no_update)?;
    // The Windows installer ends this process without the app's exit event.
    crate::closing(&app);
    parked.update.install(bytes).map_err(io_error)?;
    app.restart()
}

/// Whether the list of edits known to be broken may be downloaded and used: the player's
/// "Check for updates at start". Nothing is asked for until this says so. It runs on the
/// caller's thread, so two changes of the setting land in the order they were made.
#[tauri::command]
pub fn allow_known_problems<R: Runtime>(app: AppHandle<R>, allowed: bool) {
    known_problems::allow(&app, allowed);
}

/// The package-manager formats need privilege escalation the app does not drive, and a
/// raw executable (the portable zip) has no bundle type patched in.
fn install_kind() -> InstallKind {
    match bundle_type() {
        Some(BundleType::Nsis | BundleType::Msi | BundleType::AppImage | BundleType::App) => {
            InstallKind::App
        }
        _ => InstallKind::Manual,
    }
}
