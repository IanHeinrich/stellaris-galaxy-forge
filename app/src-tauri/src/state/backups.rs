//! The records of what each save changed, written on a thread of their own.

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{self, Sender};

use sgf_core::backup::Unrecorded;
use sgf_core::document::SaveOutcome;

use super::relock;

/// The records of what each save changed, kept in the file `run` names; until then none are.
/// Each one writes the whole file again, which can take over a second once it is full, so one
/// thread writes them behind the saves, in the order they landed.
#[derive(Default)]
pub struct BackupRecords(Mutex<Option<RecordWriter>>);

struct RecordWriter {
    file: PathBuf,
    queue: Sender<RecordJob>,
}

enum RecordJob {
    Write(Unrecorded),
    /// Answered once everything queued before it is written.
    Flush(Sender<()>),
}

impl BackupRecords {
    /// Keep the records in `file`.
    pub fn keep_in(&self, file: PathBuf) {
        let (queue, jobs) = mpsc::channel();
        let written = file.clone();
        std::thread::spawn(move || {
            for job in jobs {
                match job {
                    // The save has landed; without its record the backup lists all the same.
                    RecordJob::Write(record) => drop(record.write(&written)),
                    RecordJob::Flush(done) => drop(done.send(())),
                }
            }
        });
        *relock(&self.0) = Some(RecordWriter { file, queue });
    }

    /// Queue the record of `outcome`, which just landed.
    pub fn record(&self, outcome: &SaveOutcome) {
        if let Some(writer) = &*relock(&self.0)
            && let Ok(record) = Unrecorded::of(outcome)
        {
            let _ = writer.queue.send(RecordJob::Write(record));
        }
    }

    /// The records file, once every record queued so far is in it.
    pub fn flushed(&self) -> Option<PathBuf> {
        let (done, written) = mpsc::channel();
        let file = {
            let slot = relock(&self.0);
            let writer = slot.as_ref()?;
            let _ = writer.queue.send(RecordJob::Flush(done));
            writer.file.clone()
        };
        let _ = written.recv();
        Some(file)
    }
}
