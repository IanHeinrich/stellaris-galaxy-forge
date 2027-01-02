//! Inflating the members of a `.sav`, no further than [`UnpackLimits`] allows.

use std::fs::File;
use std::io::{self, BufReader, Cursor, Read, Seek};
use std::path::Path;

use zip::ZipArchive;
use zip::read::ZipFile;
use zip::result::ZipError;

use super::{Error, damaged, zip_io};
use crate::message::Message;

/// Cap on the buffer a member's declared size preallocates, so a forged zip header can't
/// demand a huge allocation.
const PREALLOC_CAP: usize = 512 << 20;

/// The most bytes each member of a `.sav` may inflate to. Deflate packs a thousand bytes into
/// one, so a small crafted file could otherwise inflate to more than the memory holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnpackLimits {
    pub gamestate: u64,
    pub meta: u64,
}

impl Default for UnpackLimits {
    /// Far above any real save: the largest seen holds 272 MB of `gamestate` and 4 KB of `meta`.
    fn default() -> Self {
        Self {
            gamestate: 2 << 30,
            meta: 16 << 20,
        }
    }
}

/// The two members of a `.sav`, inflated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawSave {
    pub gamestate: Vec<u8>,
    pub meta: Vec<u8>,
}

/// Read and inflate both members of a `.sav`.
pub fn read_sav(path: impl AsRef<Path>) -> Result<RawSave, Error> {
    read_sav_within(path, UnpackLimits::default())
}

/// [`read_sav`], refusing a member that inflates past `limits` with [`Error::TooLarge`].
pub fn read_sav_within(path: impl AsRef<Path>, limits: UnpackLimits) -> Result<RawSave, Error> {
    let path = path.as_ref();
    read_members(&mut open(path)?, path, limits)
}

/// [`read_sav`] on the bytes of the file at `path`, already read.
pub(crate) fn read_sav_bytes(bytes: &[u8], path: &Path) -> Result<RawSave, Error> {
    read_members(&mut open_bytes(bytes, path)?, path, UnpackLimits::default())
}

/// Inflate both members of the `.sav` in `bytes`, the file at `path`, keeping neither: what is
/// read to its end has passed its CRC.
pub(crate) fn check_sav_bytes(bytes: &[u8], path: &Path) -> Result<(), Error> {
    let mut archive = open_bytes(bytes, path)?;
    let limits = UnpackLimits::default();
    for (name, limit) in [("gamestate", limits.gamestate), ("meta", limits.meta)] {
        inflate(&mut archive, path, name, limit, |entry, _| {
            io::copy(entry, &mut io::sink())
        })?;
    }
    Ok(())
}

fn read_members(
    archive: &mut ZipArchive<impl Read + Seek>,
    path: &Path,
    limits: UnpackLimits,
) -> Result<RawSave, Error> {
    let gamestate = read_member(archive, path, "gamestate", limits.gamestate)?;
    let meta = read_member(archive, path, "meta", limits.meta)?;
    Ok(RawSave { gamestate, meta })
}

pub(super) fn open(path: &Path) -> Result<ZipArchive<BufReader<File>>, Error> {
    let file = File::open(path).map_err(|source| io_err(path, source))?;
    ZipArchive::new(BufReader::new(file)).map_err(|source| read_err(path, zip_io(source)))
}

fn open_bytes<'b>(bytes: &'b [u8], path: &Path) -> Result<ZipArchive<Cursor<&'b [u8]>>, Error> {
    ZipArchive::new(Cursor::new(bytes)).map_err(|source| read_err(path, zip_io(source)))
}

fn member<'a, R: Read + Seek>(
    archive: &'a mut ZipArchive<R>,
    path: &Path,
    member: &'static str,
) -> Result<ZipFile<'a, R>, Error> {
    match archive.by_name(member) {
        Ok(entry) => Ok(entry),
        Err(ZipError::FileNotFound) => {
            let missing = Message::new("errors.archive.missing_member")
                .arg("path", path.display().to_string())
                .arg("member", member);
            Err(damaged(path, missing))
        }
        Err(source) => Err(read_err(path, zip_io(source))),
    }
}

pub(super) fn read_member(
    archive: &mut ZipArchive<impl Read + Seek>,
    path: &Path,
    name: &'static str,
    limit: u64,
) -> Result<Vec<u8>, Error> {
    inflate(archive, path, name, limit, |entry, size| {
        let cap = usize::try_from(size).unwrap_or(0).min(PREALLOC_CAP);
        let mut buf = Vec::with_capacity(cap);
        entry.read_to_end(&mut buf)?;
        Ok(buf)
    })
}

/// What `read` makes of the inflated member `name`, given its declared size, refused once it
/// has read past `limit` or fails as [`io::ErrorKind::FileTooLarge`]. The declared size can
/// lie, so it only refuses early.
pub(super) fn inflate<T>(
    archive: &mut ZipArchive<impl Read + Seek>,
    path: &Path,
    name: &'static str,
    limit: u64,
    read: impl FnOnce(&mut dyn Read, u64) -> io::Result<T>,
) -> Result<T, Error> {
    let too_large = || Error::TooLarge {
        path: path.to_path_buf(),
        member: name,
    };
    let entry = member(archive, path, name)?;
    let declared = entry.size();
    if declared > limit {
        return Err(too_large());
    }
    let mut entry = entry.take(limit + 1);
    let made = read(&mut entry, declared);
    if entry.limit() == 0 {
        return Err(too_large());
    }
    made.map_err(|source| match source.kind() {
        io::ErrorKind::FileTooLarge => too_large(),
        _ => read_err(path, source),
    })
}

fn io_err(path: &Path, source: io::Error) -> Error {
    Error::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// A read of the `.sav` at `path` that failed: the system's failures carry its code, and any
/// other is the file's own.
fn read_err(path: &Path, source: io::Error) -> Error {
    match source.raw_os_error() {
        Some(_) => io_err(path, source),
        None => damaged(path, Message::text(source.to_string())),
    }
}
