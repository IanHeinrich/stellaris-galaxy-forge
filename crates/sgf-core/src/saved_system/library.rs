//! The player's own list of saved systems, My systems: a folder with one file for each. A
//! system's id is the name of its file without `.json`, which never changes.
//!
//! An id is only ever compared with the names of the files in the folder, so none leads outside.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::{fs, io};

use super::naming::{Taken, stem};
use super::{MAX_BYTES, SavedSystem, SavedSystemError, check_kept_name};
use crate::message::Message;
use crate::ops::{BodyName, OpError};
use crate::views::{ErrorKind, SgfError};
use crate::whole_file;

const EXTENSION: &str = "json";

pub struct Library {
    folder: PathBuf,
    /// Held from reading the names in the list to writing one, so two systems never get the same.
    changing: Mutex<()>,
}

/// A system of the list.
#[derive(Debug, Clone, PartialEq)]
pub struct Listed {
    pub id: String,
    pub saved: SavedSystem,
}

/// Every system of the list, and why each file that holds none was passed over.
#[derive(Debug, Default)]
pub struct Listing {
    pub systems: Vec<Listed>,
    pub skipped: Vec<LibraryError>,
}

/// Why the list can't be read or changed.
#[derive(Debug)]
pub enum LibraryError {
    /// The folder can't be read, for this reason.
    Folder(String),
    /// No file of the list has the id.
    Gone,
    /// Another system of the list has the name.
    NameTaken(String),
    /// No system can have the name.
    Name(Box<OpError>),
    File {
        file: String,
        why: SavedSystemError,
    },
    NotWritten {
        file: String,
        detail: String,
    },
    NotDeleted {
        file: String,
        detail: String,
    },
}

impl LibraryError {
    pub fn message(&self) -> Message {
        match self {
            Self::Folder(detail) => {
                Message::new("errors.saved_system.folder").arg("detail", detail)
            }
            Self::Gone => Message::new("errors.saved_system.gone"),
            Self::NameTaken(name) => {
                Message::new("errors.saved_system.name_taken").arg("name", name)
            }
            Self::Name(e) => e.message(),
            Self::File { file, why } => why.message(file),
            Self::NotWritten { file, detail } => Message::new("errors.saved_system.not_written")
                .arg("file", file)
                .arg("detail", detail),
            Self::NotDeleted { file, detail } => Message::new("errors.saved_system.not_deleted")
                .arg("file", file)
                .arg("detail", detail),
        }
    }
}

impl From<LibraryError> for SgfError {
    fn from(e: LibraryError) -> Self {
        let kind = match e {
            LibraryError::Name(e) => return (*e).into(),
            LibraryError::Gone => ErrorKind::NotFound,
            LibraryError::NameTaken(_) => ErrorKind::Op,
            LibraryError::File {
                why: SavedSystemError::Unreadable(_),
                ..
            }
            | LibraryError::Folder(_)
            | LibraryError::NotWritten { .. }
            | LibraryError::NotDeleted { .. } => ErrorKind::Io,
            LibraryError::File { .. } => ErrorKind::Format,
        };
        Self::new(kind, e.message())
    }
}

impl From<OpError> for LibraryError {
    fn from(e: OpError) -> Self {
        Self::Name(Box::new(e))
    }
}

/// Each change takes `reads`, which gives a name as the player reads it, a key by its text.
impl Library {
    /// The list kept in `folder`, which the first system saved makes.
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            changing: Mutex::default(),
        }
    }

    /// Every system of the list, in no order.
    pub fn list(&self) -> Result<Listing, LibraryError> {
        let mut listing = Listing::default();
        for path in self.files()? {
            match read(&path) {
                Ok(saved) => listing.systems.push(Listed {
                    id: id_of(&path),
                    saved,
                }),
                Err(e) => listing.skipped.push(e),
            }
        }
        Ok(listing)
    }

    pub fn read(&self, id: &str) -> Result<SavedSystem, LibraryError> {
        read(&self.find(id)?)
    }

    /// Keep `saved`, named `name` when given, in place of the system `replace` or as a new one.
    /// When another system has its name, it gets the next number.
    pub fn save(
        &self,
        mut saved: SavedSystem,
        name: Option<&str>,
        replace: Option<&str>,
        reads: impl Fn(&BodyName) -> String,
    ) -> Result<Listed, LibraryError> {
        let _changing = self.changing();
        let replaced = replace.map(|id| self.find(id)).transpose()?;
        if let Some(name) = name {
            rename(&mut saved, name, &reads)?;
        }
        self.number(&mut saved, replace, &reads)?;
        let id = match replaced {
            Some(path) => {
                write(&path, &saved)?;
                id_of(&path)
            }
            None => self.add(&saved, &reads)?,
        };
        Ok(Listed { id, saved })
    }

    /// Name the system `id` `name`, refused when another system has that name.
    pub fn rename(
        &self,
        id: &str,
        name: &str,
        reads: impl Fn(&BodyName) -> String,
    ) -> Result<(), LibraryError> {
        let _changing = self.changing();
        let path = self.find(id)?;
        let mut saved = read(&path)?;
        if self.taken(Some(id), &reads)?.holds(name) {
            return Err(LibraryError::NameTaken(name.trim().to_owned()));
        }
        rename(&mut saved, name, &reads)?;
        write(&path, &saved)
    }

    pub fn delete(&self, id: &str) -> Result<(), LibraryError> {
        let _changing = self.changing();
        let path = self.find(id)?;
        fs::remove_file(&path).map_err(|e| LibraryError::NotDeleted {
            file: file_name(&path),
            detail: e.to_string(),
        })
    }

    /// Write the system `id` to the file at `path`, over one already there.
    pub fn export(&self, id: &str, path: &Path) -> Result<(), LibraryError> {
        write(path, &self.read(id)?)
    }

    /// Add the system in the file at `path` as a new one, with the next number when another has
    /// its name.
    pub fn import(
        &self,
        path: &Path,
        reads: impl Fn(&BodyName) -> String,
    ) -> Result<Listed, LibraryError> {
        self.save(read(path)?, None, None, reads)
    }

    fn changing(&self) -> MutexGuard<'_, ()> {
        self.changing
            .lock()
            .unwrap_or_else(|held| held.into_inner())
    }

    /// The files of the list; none when the folder isn't there.
    fn files(&self) -> Result<Vec<PathBuf>, LibraryError> {
        let entries = match fs::read_dir(&self.folder) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(LibraryError::Folder(e.to_string())),
        };
        let paths = entries.map(|entry| Ok(entry?.path()));
        let paths: io::Result<Vec<PathBuf>> = paths.collect();
        let mut paths = paths.map_err(|e| LibraryError::Folder(e.to_string()))?;
        paths.retain(|path| path.extension() == Some(OsStr::new(EXTENSION)));
        Ok(paths)
    }

    fn find(&self, id: &str) -> Result<PathBuf, LibraryError> {
        let mut files = self.files()?.into_iter();
        files
            .find(|path| id_of(path) == id)
            .ok_or(LibraryError::Gone)
    }

    /// The names of the systems in the list, the one of the system `besides` left out.
    fn taken(
        &self,
        besides: Option<&str>,
        reads: impl Fn(&BodyName) -> String,
    ) -> Result<Taken, LibraryError> {
        let systems = self.list()?.systems.into_iter();
        Ok(systems
            .filter(|listed| Some(listed.id.as_str()) != besides)
            .map(|listed| reads(&listed.saved.system.name))
            .collect())
    }

    /// Give `saved` the next number when a system of the list, `besides` aside, has its name.
    fn number(
        &self,
        saved: &mut SavedSystem,
        besides: Option<&str>,
        reads: impl Fn(&BodyName) -> String,
    ) -> Result<(), LibraryError> {
        let name = reads(&saved.system.name);
        let taken = self.taken(besides, &reads)?;
        match taken.holds(&name) {
            true => rename(saved, &taken.next(&name), reads),
            false => Ok(()),
        }
    }

    /// Write `saved` as a file of its own, and return its id.
    fn add(
        &self,
        saved: &SavedSystem,
        reads: impl Fn(&BodyName) -> String,
    ) -> Result<String, LibraryError> {
        let held: Taken = self.files()?.iter().map(|path| id_of(path)).collect();
        let stem = stem(&reads(&saved.system.name));
        let mut id = stem.clone();
        let mut n = 1;
        loop {
            if !held.holds(&id) {
                let path = self.folder.join(format!("{id}.{EXTENSION}"));
                match whole_file::write_new(&path, &bytes(&path, saved)?) {
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                    written => return written.map(|()| id).map_err(|e| not_written(&path, &e)),
                }
            }
            n += 1;
            id = format!("{stem} {n}");
        }
    }
}

/// Name `saved` `name`, trimmed. The name it reads as already leaves it its key.
fn rename(
    saved: &mut SavedSystem,
    name: &str,
    reads: impl Fn(&BodyName) -> String,
) -> Result<(), LibraryError> {
    let name = name.trim();
    if name != reads(&saved.system.name) {
        check_kept_name(name)?;
        saved.system.rename(name.to_owned());
    }
    Ok(())
}

fn read(path: &Path) -> Result<SavedSystem, LibraryError> {
    SavedSystem::read(path).map_err(|why| LibraryError::File {
        file: file_name(path),
        why,
    })
}

fn write(path: &Path, saved: &SavedSystem) -> Result<(), LibraryError> {
    whole_file::write(path, &bytes(path, saved)?).map_err(|e| not_written(path, &e))
}

/// `saved` as the file at `path` holds it, refused when it could not be read back. One read from
/// a file with no white space grows.
fn bytes(path: &Path, saved: &SavedSystem) -> Result<Vec<u8>, LibraryError> {
    let bytes = saved.to_json().into_bytes();
    match bytes.len() > MAX_BYTES {
        true => Err(LibraryError::File {
            file: file_name(path),
            why: SavedSystemError::TooLarge,
        }),
        false => Ok(bytes),
    }
}

fn not_written(path: &Path, e: &io::Error) -> LibraryError {
    LibraryError::NotWritten {
        file: file_name(path),
        detail: e.to_string(),
    }
}

fn id_of(path: &Path) -> String {
    let stem = path.file_stem().unwrap_or_default();
    stem.to_string_lossy().into_owned()
}

/// The name of the file at `path`, as a message names it.
pub fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}
