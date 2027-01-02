use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sgf_core::message::Message;
use sgf_core::views::{ErrorKind, SgfError};
use tauri::utils::config::BundleType;
use tauri::utils::platform::bundle_type;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

use super::io_error;
use crate::events::UPDATE_PROGRESS_EVENT;
use crate::known_problems;
use crate::links::RELEASES_URL;
use crate::log::Log;
use crate::state::relock;
use crate::views::{InstallKind, UpdateCheck, UpdateProgress, UpdateView};

/// An update a check found, with its bytes once they are downloaded and their signature checked.
#[derive(Clone)]
pub struct ParkedUpdate {
    pub update: Update,
    pub bytes: Option<Arc<[u8]>>,
}

/// The plugin's `Update` is the only thing that can install, and it does not cross
/// IPC, so it is parked here between the update commands.
#[derive(Default)]
pub struct UpdateState(Mutex<Option<ParkedUpdate>>);

impl UpdateState {
    /// Park what a check found. Bytes already downloaded stay only for the same release.
    pub fn put(&self, update: Option<Update>) {
        let mut parked = relock(&self.0);
        let old = parked.take();
        *parked = update.map(|update| ParkedUpdate {
            bytes: old
                .filter(|p| same_release(&p.update, &update))
                .and_then(|p| p.bytes),
            update,
        });
    }

    pub fn get(&self) -> Option<ParkedUpdate> {
        relock(&self.0).clone()
    }

    /// Keep the bytes downloaded for `update`, unless a check parked another release meanwhile.
    pub fn keep_bytes(&self, update: &Update, bytes: Vec<u8>) {
        if let Some(parked) = relock(&self.0).as_mut()
            && same_release(&parked.update, update)
        {
            parked.bytes = Some(bytes.into());
        }
    }
}

fn same_release(a: &Update, b: &Update) -> bool {
    a.version == b.version && a.signature == b.signature
}

/// How long an update may keep the player waiting for a server that says nothing: the default,
/// or what the app manages.
#[derive(Clone, Copy)]
pub struct UpdateLimits {
    /// How long a whole check may take.
    pub check: Duration,
    /// How long a download may go without a byte.
    pub idle: Duration,
}

impl Default for UpdateLimits {
    fn default() -> Self {
        Self {
            check: Duration::from_secs(30),
            idle: Duration::from_secs(60),
        }
    }
}

/// What the endpoint offers. The update keeps the idle limit, and has none on the whole download.
async fn find_update<R: Runtime>(app: &AppHandle<R>) -> Result<Option<Update>, Error> {
    let managed = app.try_state::<UpdateLimits>();
    let UpdateLimits { check, idle } = managed.map(|limits| *limits).unwrap_or_default();
    app.updater_builder()
        .timeout(check)
        .configure_client(move |client| client.read_timeout(idle))
        .build()?
        .check()
        .await
}

fn update_error(error: Error) -> SgfError {
    match error {
        Error::Reqwest(error) if error.is_timeout() => {
            SgfError::new(ErrorKind::Io, Message::new("errors.app.update_no_answer"))
        }
        error => io_error(error),
    }
}

/// Ask the endpoint what it offers, and park what it answers for `download_update`.
#[tauri::command]
pub async fn check_for_update<R: Runtime>(app: AppHandle<R>) -> Result<UpdateCheck, SgfError> {
    let current = app.package_info().version.to_string();
    let found = find_update(&app).await.map_err(update_error)?;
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
        .map_err(update_error)?;
    app.state::<UpdateState>().keep_bytes(&parked.update, bytes);
    Ok(())
}

/// Run the downloaded update, which stays parked for a retry if it fails. On Windows the
/// installer ends this process itself; elsewhere the app restarts.
#[tauri::command]
pub async fn install_update<R: Runtime>(app: AppHandle<R>) -> Result<(), SgfError> {
    let parked = app.state::<UpdateState>().get().ok_or_else(no_update)?;
    let bytes = parked.bytes.ok_or_else(no_update)?;
    close_for(&app, || parked.update.install(bytes).map_err(io_error))?;
    app.restart()
}

/// Run `install` with the run closed, as the Windows installer ends this process without the
/// app's exit event. The run goes on when it fails.
pub fn close_for<R: Runtime>(
    app: &AppHandle<R>,
    install: impl FnOnce() -> Result<(), SgfError>,
) -> Result<(), SgfError> {
    let crashed = crate::closing(app);
    install().inspect_err(|_| {
        let why = "the update wasn't installed, so this run goes on";
        app.state::<Log>().reopen(crashed, why);
    })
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
