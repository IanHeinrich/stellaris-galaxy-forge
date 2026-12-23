//! The reports on disk, one folder each. A folder is the only record of a report, so a restart
//! learns what is held, what came today and which issues are missing from the folders alone.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::clock;
use crate::report::Report;

/// No 0 O 1 I L 2 Z 5 S 8 B U, which are read as one another.
const ALPHABET: &[u8; 24] = b"ACDEFGHJKMNPQRTVWXY34679";
const NUMBER_PREFIX: &str = "GF-";
const NUMBER_LETTERS: usize = 6;
const DATE_LEN: usize = 10;

const REPORT: &str = "report.json";
const ISSUE: &str = "issue.json";
const PART: &str = "part";

/// The name of a report's folder, `2026-12-22-GF-ACDEFG`. Names sort by date.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Folder(String);

impl Folder {
    fn new(now: u64, number: &str) -> Self {
        Self(format!("{}-{number}", clock::date(now)))
    }

    pub fn parse(name: &str) -> Option<Self> {
        let (date, rest) = name.split_at_checked(DATE_LEN)?;
        let date_ok = date.bytes().enumerate().all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        });
        let letters = rest.strip_prefix('-')?.strip_prefix(NUMBER_PREFIX)?;
        let number_ok = letters.len() == NUMBER_LETTERS
            && letters.bytes().all(|letter| ALPHABET.contains(&letter));
        (date_ok && number_ok).then(|| Self(name.to_owned()))
    }

    pub fn name(&self) -> &str {
        &self.0
    }

    pub fn number(&self) -> &str {
        &self.0[DATE_LEN + 1..]
    }

    fn date(&self) -> &str {
        &self.0[..DATE_LEN]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Log,
    PreviousLog,
    Document,
    Backup,
    GameLog,
}

impl Kind {
    pub const ALL: [Self; 5] = [
        Self::Log,
        Self::PreviousLog,
        Self::Document,
        Self::Backup,
        Self::GameLog,
    ];

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Log => "log",
            Self::PreviousLog => "previous-log",
            Self::Document => "document",
            Self::Backup => "backup",
            Self::GameLog => "game-log",
        }
    }

    pub fn is_log(self) -> bool {
        match self {
            Self::Log | Self::PreviousLog | Self::GameLog => true,
            Self::Document | Self::Backup => false,
        }
    }

    /// A save is a zip and a scenario is text, so the first bytes tell them apart.
    fn file_name(self, first_bytes: &[u8]) -> String {
        let save = !self.is_log() && first_bytes.starts_with(b"PK\x03\x04");
        format!("{}.{}", self.name(), if save { "sav" } else { "txt" })
    }

    fn part_name(self) -> String {
        format!("{}.{PART}", self.name())
    }
}

/// How far a report's issue has come. No file means nobody has tried.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum IssueState {
    /// Written before the request goes out. Whether GitHub made the issue isn't known.
    Sending,
    Made {
        issue: u64,
    },
}

/// What the folders say at start.
#[derive(Default)]
pub struct Survey {
    pub held_bytes: u64,
    pub reports_today: u64,
    pub bytes_today: u64,
    /// With the time each one came.
    pub without_issue: Vec<(Folder, u64)>,
}

pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn open(root: &Path) -> io::Result<Self> {
        fs::create_dir_all(root)?;
        let probe = root.join(".write-check");
        File::create(&probe)?;
        fs::remove_file(&probe)?;
        Ok(Self {
            root: root.to_owned(),
        })
    }

    pub fn free_disk(&self) -> u64 {
        fs4::available_space(&self.root).unwrap_or(0)
    }

    /// Reads every folder and removes the half-received files a crash left.
    pub fn survey(&self, now: u64) -> io::Result<Survey> {
        let today = clock::date(now);
        let mut survey = Survey::default();
        for folder in self.folders()? {
            for kind in Kind::ALL {
                let _ = fs::remove_file(self.part_path(&folder, kind));
            }
            let bytes = self.file_bytes(&folder);
            survey.held_bytes += bytes;
            if folder.date() == today {
                survey.reports_today += 1;
                survey.bytes_today += bytes;
            }
            let complete = self.path(&folder).join(REPORT).exists();
            if complete && !matches!(self.issue_state(&folder), Some(IssueState::Made { .. })) {
                let received = self.report(&folder).map_or(now, |report| report.received);
                survey.without_issue.push((folder, received));
            }
        }
        Ok(survey)
    }

    /// Only real directories with a name this server gives, never a link to one.
    fn folders(&self) -> io::Result<Vec<Folder>> {
        let mut folders = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            let folder = entry.file_name().to_str().and_then(Folder::parse);
            if let Some(folder) = folder
                && entry.file_type()?.is_dir()
            {
                folders.push(folder);
            }
        }
        Ok(folders)
    }

    pub fn create(&self, now: u64, report: &Report) -> io::Result<Folder> {
        let folder = self.create_folder(now)?;
        let written = self
            .write(&folder, REPORT, report)
            .and_then(|()| sync_dir(&self.root));
        if let Err(error) = written {
            let _ = fs::remove_dir_all(self.path(&folder));
            return Err(error);
        }
        Ok(folder)
    }

    fn create_folder(&self, now: u64) -> io::Result<Folder> {
        let taken = self.folders()?;
        loop {
            let number = random_number()?;
            if taken.iter().any(|folder| folder.number() == number) {
                continue;
            }
            let folder = Folder::new(now, &number);
            match fs::create_dir(self.path(&folder)) {
                Ok(()) => return Ok(folder),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
    }

    pub fn exists(&self, folder: &Folder) -> bool {
        self.path(folder).is_dir()
    }

    pub fn report(&self, folder: &Folder) -> io::Result<Report> {
        self.read(folder, REPORT)
    }

    pub fn issue_state(&self, folder: &Folder) -> Option<IssueState> {
        match self.read(folder, ISSUE) {
            Ok(state) => Some(state),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(_) => Some(IssueState::Sending),
        }
    }

    pub fn set_issue_state(&self, folder: &Folder, state: IssueState) -> io::Result<()> {
        self.write(folder, ISSUE, &state)
    }

    pub fn part_path(&self, folder: &Folder, kind: Kind) -> PathBuf {
        self.path(folder).join(kind.part_name())
    }

    /// Gives a received file its name, once it is safely on the disk.
    pub fn keep_part(
        &self,
        folder: &Folder,
        kind: Kind,
        part: File,
        first_bytes: &[u8],
    ) -> io::Result<()> {
        part.sync_all()?;
        drop(part);
        let path = self.path(folder);
        fs::rename(
            self.part_path(folder, kind),
            path.join(kind.file_name(first_bytes)),
        )?;
        // The file is there under its name. A directory that can't be synced only matters if the
        // power fails now.
        let _ = sync_dir(&path);
        Ok(())
    }

    /// The files a player sent, with their sizes.
    pub fn files(&self, folder: &Folder) -> Vec<(String, u64)> {
        let path = self.path(folder);
        Kind::ALL
            .into_iter()
            .flat_map(|kind| ["sav", "txt"].map(|extension| format!("{}.{extension}", kind.name())))
            .filter_map(|name| {
                let metadata = fs::symlink_metadata(path.join(&name)).ok()?;
                metadata.is_file().then_some((name, metadata.len()))
            })
            .collect()
    }

    fn file_bytes(&self, folder: &Folder) -> u64 {
        self.files(folder).iter().map(|(_, bytes)| bytes).sum()
    }

    /// Deletes the folders from before the day of `oldest`, and says how many bytes of files each
    /// one held.
    pub fn delete_before(&self, oldest: u64) -> io::Result<Vec<(Folder, u64)>> {
        let oldest = clock::date(oldest);
        let mut deleted = Vec::new();
        for folder in self.folders()? {
            if folder.date() >= oldest.as_str() {
                continue;
            }
            let bytes = self.file_bytes(&folder);
            match fs::remove_dir_all(self.path(&folder)) {
                Ok(()) => deleted.push((folder, bytes)),
                Err(error) => eprintln!("{}: could not delete: {error}", folder.name()),
            }
        }
        Ok(deleted)
    }

    fn path(&self, folder: &Folder) -> PathBuf {
        self.root.join(folder.name())
    }

    fn read<T: DeserializeOwned>(&self, folder: &Folder, name: &str) -> io::Result<T> {
        let bytes = fs::read(self.path(folder).join(name))?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// Writes the whole file or leaves the old one, whenever the power fails.
    fn write(&self, folder: &Folder, name: &str, value: &impl Serialize) -> io::Result<()> {
        let path = self.path(folder);
        let part = path.join(format!("{name}.{PART}"));
        let mut file = File::create(&part)?;
        file.write_all(&serde_json::to_vec_pretty(value)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&part, path.join(name))?;
        sync_dir(&path)
    }
}

/// A rename lasts through a power cut only once its directory is on the disk.
#[cfg(unix)]
fn sync_dir(path: &Path) -> io::Result<()> {
    File::open(path)?.sync_all()
}

#[cfg(not(unix))]
fn sync_dir(_path: &Path) -> io::Result<()> {
    Ok(())
}

pub fn random<const N: usize>() -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(io::Error::other)?;
    Ok(bytes)
}

fn random_number() -> io::Result<String> {
    let mut number = NUMBER_PREFIX.to_owned();
    while number.len() < NUMBER_PREFIX.len() + NUMBER_LETTERS {
        let [byte] = random()?;
        // 240 is the last multiple of 24 in a byte, so every letter is as likely.
        if byte < 240 {
            number.push(ALPHABET[usize::from(byte) % ALPHABET.len()] as char);
        }
    }
    Ok(number)
}
