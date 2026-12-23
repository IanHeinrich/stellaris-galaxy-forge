use std::io;
use std::sync::Arc;

use axum::body::{Body, HttpBody};
use http_body_util::BodyExt;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use tokio::time::{Instant, timeout_at};

use crate::App;
use crate::config::UPLOAD_PROGRESS;
use crate::refusal::Refusal;
use crate::state::{Charge, Connection};
use crate::store::{Folder, Kind};

const FIRST_BYTES: usize = 4;

/// One file on its way in. Unless it was kept, dropping it removes the partial file and gives its
/// bytes back, whether it was refused, timed out or the client went away.
struct Arriving {
    app: Arc<App>,
    ticket: String,
    kind: Kind,
    folder: Folder,
    charge: Charge,
    kept: bool,
}

impl Arriving {
    fn begin(app: Arc<App>, ticket: String, kind: Kind, from: Connection) -> Result<Self, Refusal> {
        let now = app.now();
        let folder = app.state().begin_upload(&ticket, kind, from, now)?;
        Ok(Self {
            app,
            ticket,
            kind,
            folder,
            charge: Charge::new(from),
            kept: false,
        })
    }

    fn fits(&self, more: u64) -> Result<(), Refusal> {
        let (now, disk) = (self.app.now(), self.app.disk());
        self.app
            .state()
            .fits(&self.ticket, self.kind, &self.charge, more, now, disk)
    }

    fn charge(&mut self, more: u64) -> Result<(), Refusal> {
        let (now, disk) = (self.app.now(), self.app.disk());
        self.app
            .state()
            .charge(&self.ticket, self.kind, &mut self.charge, more, now, disk)
    }

    fn keep(mut self, part: std::fs::File, first_bytes: &[u8]) -> io::Result<()> {
        let store = &self.app.store;
        store.keep_part(&self.folder, self.kind, part, first_bytes)?;
        self.kept = true;
        Ok(())
    }
}

impl Drop for Arriving {
    fn drop(&mut self) {
        if !self.kept {
            let _ = std::fs::remove_file(self.app.store.part_path(&self.folder, self.kind));
        }
        self.app.state().end_upload(
            &self.ticket,
            self.kind,
            &self.folder,
            &self.charge,
            self.kept,
        );
        self.app.wake.notify_one();
    }
}

/// Writes the body to the disk piece by piece.
pub async fn receive(
    app: Arc<App>,
    ticket: String,
    kind: Kind,
    from: Connection,
    mut body: Body,
) -> Result<(), Refusal> {
    let (idle, whole) = (app.config.limits.upload_idle, app.config.limits.upload_time);
    let mut arriving = Arriving::begin(app, ticket, kind, from)?;
    arriving.fits(body.size_hint().lower())?;

    let path = arriving.app.store.part_path(&arriving.folder, kind);
    let mut part = File::create(path).await.map_err(on_disk)?;
    let mut first_bytes = Vec::with_capacity(FIRST_BYTES);
    let end = Instant::now() + whole;
    let mut stalled = Instant::now() + idle;
    let mut progress = 0;
    while let Some(frame) = timeout_at(stalled.min(end), body.frame())
        .await
        .map_err(|_| Refusal::Timeout)?
    {
        let Ok(data) = frame.map_err(|_| Refusal::Invalid)?.into_data() else {
            continue;
        };
        arriving.charge(data.len() as u64)?;
        let missing = FIRST_BYTES - first_bytes.len();
        first_bytes.extend(data.iter().take(missing));
        part.write_all(&data).await.map_err(on_disk)?;
        progress += data.len() as u64;
        if progress >= UPLOAD_PROGRESS {
            progress = 0;
            stalled = Instant::now() + idle;
        }
    }
    part.flush().await.map_err(on_disk)?;
    let part = part.into_std().await;
    tokio::task::spawn_blocking(move || arriving.keep(part, &first_bytes))
        .await
        .map_err(|_| Refusal::Server)?
        .map_err(on_disk)
}

fn on_disk(error: io::Error) -> Refusal {
    eprintln!("could not store a file: {error}");
    Refusal::Server
}
