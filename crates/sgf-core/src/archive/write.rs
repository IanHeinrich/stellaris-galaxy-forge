//! Writing a file beside its place, reading it back, and only then putting it there.

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use zip::result::ZipError;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

use super::replace::{persist, temp_beside};
use super::{Error, Place, STEP, Written, clear_left_behind, not_saved, zip_io};
use crate::message::Message;

/// The share of the progress a write reports for writing; reading the file back takes the
/// rest.
const WRITE_SHARE: f64 = 0.75;

/// The progress reported once the file is read back, before the format's check.
const READ_BACK_END: f64 = 0.95;

/// The sink a writer body pours the document's pieces into.
type Sink<'w> = dyn FnMut(&mut dyn Write) -> Result<(), Error> + 'w;

/// [`write_sav_with`] with no progress, checking only that the file reads back as written;
/// returns the new backup's path.
pub fn write_sav<'a>(
    path: impl AsRef<Path>,
    pieces: impl Iterator<Item = &'a [u8]>,
    meta: &[u8],
) -> Result<Option<PathBuf>, Error> {
    let place = Place::new(path.as_ref())?;
    let written = write_sav_with(&place, pieces, meta, |_, _| Ok(()), |_| {})?;
    Ok(written.backup)
}

/// Write a `.sav` from `pieces` (concatenated into `gamestate`) and `meta`.
///
/// The archive is built in a temp file beside `place` and read back from disk: both members
/// must inflate to exactly the bytes meant, and `check` must pass the `gamestate` and `meta`
/// read back. Only then is a file already there copied to
/// `<file name>.bak-YYYYmmdd-HHMMSS` and replaced by the temp file in one step.
///
/// `progress` gets the fraction done about once per megabyte, writing taking the first three
/// quarters and reading back most of the rest, then `1.0` once the file is in place.
pub fn write_sav_with<'a>(
    place: &Place<'_>,
    pieces: impl Iterator<Item = &'a [u8]>,
    meta: &[u8],
    check: impl FnOnce(&[u8], &[u8]) -> Result<(), Message>,
    progress: impl FnMut(f64),
) -> Result<Written, Error> {
    let path = place.path;
    let body = |file: &File, gamestate: &mut Sink<'_>| {
        let mut zip = ZipWriter::new(BufWriter::new(file));
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .last_modified_time(DateTime::default());
        zip.start_file("gamestate", options)
            .map_err(|source| not_saved(path, zip_io(source)))?;
        gamestate(&mut zip)?;
        zip.start_file("meta", options)
            .map_err(|source| not_saved(path, zip_io(source)))?;
        zip.write_all(meta)
            .map_err(|source| not_saved(path, source))?;
        let mut out = zip
            .finish()
            .map_err(|source| not_saved(path, zip_io(source)))?;
        out.flush().map_err(|source| not_saved(path, source))
    };
    let verify = |file: File, pieces: &[&[u8]], progress: &mut dyn FnMut(f64)| {
        let said = |source: ZipError| Wrong::of(zip_io(source));
        let mut zip = ZipArchive::new(BufReader::new(file)).map_err(said)?;
        let gamestate = read_back(zip.by_name("gamestate").map_err(said)?, pieces, progress)?;
        let written_meta = read_back(zip.by_name("meta").map_err(said)?, &[meta], &mut |_| {})?;
        check(&gamestate, &written_meta).map_err(Wrong::Contents)
    };
    streamed(place, pieces, progress, body, verify)
}

/// Write a scenario script from `pieces` as plain text.
///
/// The text is built in a temp file beside `place`, read back, and put in place under the
/// same rule as [`write_sav_with`], `check` taking the text read back.
pub fn write_text_with<'a>(
    place: &Place<'_>,
    pieces: impl Iterator<Item = &'a [u8]>,
    check: impl FnOnce(&[u8]) -> Result<(), Message>,
    progress: impl FnMut(f64),
) -> Result<Written, Error> {
    let path = place.path;
    let body = |file: &File, text: &mut Sink<'_>| {
        let mut out = BufWriter::new(file);
        text(&mut out)?;
        out.flush().map_err(|source| not_saved(path, source))
    };
    let verify = |file: File, pieces: &[&[u8]], progress: &mut dyn FnMut(f64)| {
        check(&read_back(file, pieces, progress)?).map_err(Wrong::Contents)
    };
    streamed(place, pieces, progress, body, verify)
}

/// Write `bytes` as they are, under the same rule as [`write_sav_with`]: what is read back must
/// be `bytes`.
pub(crate) fn write_bytes_with(
    place: &Place<'_>,
    bytes: &[u8],
    progress: impl FnMut(f64),
) -> Result<Written, Error> {
    let body = |mut file: &File, contents: &mut Sink<'_>| contents(&mut file);
    let verify = |file: File, pieces: &[&[u8]], progress: &mut dyn FnMut(f64)| {
        read_back(file, pieces, progress).map(drop)
    };
    let pieces = std::iter::once(bytes);
    streamed(place, pieces, progress, body, verify)
}

/// What stopped a new file from being read back as it was meant.
enum Wrong {
    /// The system would not read it, which says nothing of what it holds.
    System(io::Error),
    Contents(Message),
}

impl Wrong {
    /// A read that failed: the system's failures carry its code, and any other is the file's own.
    fn of(source: io::Error) -> Self {
        match source.raw_os_error() {
            Some(_) => Self::System(source),
            None => Self::Contents(Message::text(source.to_string())),
        }
    }
}

/// [`built`], whose failure says what stands at `place` then.
fn streamed<'a>(
    place: &Place<'_>,
    pieces: impl Iterator<Item = &'a [u8]>,
    progress: impl FnMut(f64),
    body: impl FnOnce(&File, &mut Sink<'_>) -> Result<(), Error>,
    verify: impl FnOnce(File, &[&[u8]], &mut dyn FnMut(f64)) -> Result<(), Wrong>,
) -> Result<Written, Error> {
    built(place, pieces, progress, body, verify).map_err(|e| place.looked_at(e))
}

/// Build the file in a temp file beside `place`, read it back with `verify`, and only then
/// put it in place under the backup rule, as [`persist`] does. `body` wraps the
/// temp file in whatever the format needs and calls the sink it is handed to pour `pieces`
/// in; `verify` reads the temp file reopened from disk and says what is wrong with it. A file
/// that fails replaces nothing and is deleted, as is one whose place something else wrote
/// meanwhile.
fn built<'a>(
    place: &Place<'_>,
    pieces: impl Iterator<Item = &'a [u8]>,
    mut progress: impl FnMut(f64),
    body: impl FnOnce(&File, &mut Sink<'_>) -> Result<(), Error>,
    verify: impl FnOnce(File, &[&[u8]], &mut dyn FnMut(f64)) -> Result<(), Wrong>,
) -> Result<Written, Error> {
    let path = place.path;
    clear_left_behind(path);
    let pieces: Vec<&[u8]> = pieces.collect();
    let total: usize = pieces.iter().map(|p| p.len()).sum();
    let tmp = temp_beside(path).map_err(|source| not_saved(path, source))?;
    let mut written = 0usize;
    let mut reported = 0usize;
    let mut pour = |out: &mut dyn Write| -> Result<(), Error> {
        for chunk in pieces.iter().flat_map(|piece| piece.chunks(STEP)) {
            out.write_all(chunk)
                .map_err(|source| not_saved(path, source))?;
            written += chunk.len();
            if written - reported >= STEP {
                reported = written;
                progress(written as f64 / total as f64 * WRITE_SHARE);
            }
        }
        Ok(())
    };
    body(tmp.as_file(), &mut pour)?;
    // Durable before the replace, so a crash can't leave a truncated file at the save's name.
    tmp.as_file()
        .sync_all()
        .map_err(|source| not_saved(path, source))?;
    progress(WRITE_SHARE);
    let written = tmp.reopen().map_err(|source| not_saved(path, source))?;
    let mut reading = |f: f64| {
        progress(WRITE_SHARE + f.min(1.0) * (READ_BACK_END - WRITE_SHARE));
    };
    verify(written, &pieces, &mut reading).map_err(|wrong| match wrong {
        Wrong::System(source) => not_saved(path, source),
        Wrong::Contents(detail) => Error::Unverified {
            path: path.to_path_buf(),
            detail,
        },
    })?;
    let written = persist(place, tmp)?;
    progress(1.0);
    Ok(written)
}

/// `from` read to its end, refused as soon as it strays from `pieces` one after another.
/// Reading a zip member to its end checks its CRC. `progress` gets the fraction read.
fn read_back(
    mut from: impl Read,
    pieces: &[&[u8]],
    progress: &mut dyn FnMut(f64),
) -> Result<Vec<u8>, Wrong> {
    let total: usize = pieces.iter().map(|p| p.len()).sum();
    let mut expected = Expected { pieces, at: 0 };
    let differs = || Wrong::Contents(Message::new("errors.archive.read_back"));
    let mut bytes = Vec::with_capacity(total);
    loop {
        let start = bytes.len();
        let n = (&mut from)
            .take(STEP as u64)
            .read_to_end(&mut bytes)
            .map_err(Wrong::of)?;
        if n == 0 {
            break;
        }
        if !expected.next_is(&bytes[start..]) {
            return Err(differs());
        }
        progress(bytes.len() as f64 / total.max(1) as f64);
    }
    if !expected.is_done() {
        return Err(differs());
    }
    Ok(bytes)
}

/// The bytes a file should hold, as the pieces still to be matched and how far into the
/// first of them the match has got.
struct Expected<'p> {
    pieces: &'p [&'p [u8]],
    at: usize,
}

impl Expected<'_> {
    /// Match `chunk` against the bytes that come next.
    fn next_is(&mut self, mut chunk: &[u8]) -> bool {
        while !chunk.is_empty() {
            self.skip_matched();
            let Some(piece) = self.pieces.first() else {
                return false;
            };
            let n = (piece.len() - self.at).min(chunk.len());
            if piece[self.at..self.at + n] != chunk[..n] {
                return false;
            }
            self.at += n;
            chunk = &chunk[n..];
        }
        true
    }

    fn is_done(&mut self) -> bool {
        self.skip_matched();
        self.pieces.is_empty()
    }

    fn skip_matched(&mut self) {
        while let Some(piece) = self.pieces.first()
            && self.at == piece.len()
        {
            self.pieces = &self.pieces[1..];
            self.at = 0;
        }
    }
}
