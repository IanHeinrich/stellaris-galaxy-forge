//! Putting a finished file in place of the player's: the temp file it is built in, the backup
//! of what stood there, the swap, and why one did not happen.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use tempfile::{Builder, NamedTempFile};

use super::{Error, STEP, Stopped};
use crate::backup;
use crate::paths::folder_of;

/// What the name of every temp file made here starts with, before [`TEMP_RANDOM`] letters and
/// digits. A crash leaves the file behind, and [`clear_left_behind`] knows it by this name.
const TEMP_PREFIX: &str = ".galaxy-forge-tmp-";

const TEMP_RANDOM: usize = 6;

/// How long a temp file stands before it is taken for one a crash left. No save runs as long.
const LEFT_BEHIND: Duration = Duration::from_secs(24 * 60 * 60);

/// How long a step is tried again for while another program has the file open.
const PATIENCE: Duration = Duration::from_secs(2);

const PAUSE: Duration = Duration::from_millis(50);

/// A file's length and modification time, enough to tell that something rewrote it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DiskStamp {
    len: u64,
    modified: SystemTime,
}

impl DiskStamp {
    /// `None` only when the system says there is no file at `path`: a file it will not give the
    /// details of is an error, and may well be there.
    pub(crate) fn read(path: &Path) -> io::Result<Option<Self>> {
        let meta = match fs::metadata(path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        Self::of(&meta).map(Some)
    }

    fn of(meta: &fs::Metadata) -> io::Result<Self> {
        Ok(Self {
            len: meta.len(),
            modified: meta.modified()?,
        })
    }
}

/// An empty temp file beside `path`, deleted when it drops.
pub(super) fn temp_beside(path: &Path) -> io::Result<NamedTempFile> {
    let mut code = None;
    // Opened here because the crate marks its own as temporary, which the swap would keep, and
    // names the temp file in what it says went wrong.
    let made = Builder::new()
        .prefix(TEMP_PREFIX)
        .rand_bytes(TEMP_RANDOM)
        .make_in(folder_of(path), |at| {
            let mut options = OpenOptions::new();
            options.read(true).write(true).create_new(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            options.open(at).inspect_err(|e| code = e.raw_os_error())
        });
    made.map_err(|e| code.map_or(e, io::Error::from_raw_os_error))
}

/// Delete the temp files that crashes left in the folder of `path`; best effort. Only a file
/// named exactly as [`temp_beside`] names one, and last written over a day ago, is deleted.
pub(crate) fn clear_left_behind(path: &Path) {
    let Ok(entries) = fs::read_dir(folder_of(path)) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        if !name.to_str().is_some_and(is_temp_name) {
            continue;
        }
        let path = entry.path();
        // The folder's own listing can hold an old time for a file still being written.
        let old = fs::symlink_metadata(&path).is_ok_and(|meta| {
            let age = meta.modified().map(|at| at.elapsed().unwrap_or_default());
            meta.is_file() && age.is_ok_and(|age| age > LEFT_BEHIND)
        });
        if old {
            let _ = fs::remove_file(path);
        }
    }
}

fn is_temp_name(name: &str) -> bool {
    name.strip_prefix(TEMP_PREFIX).is_some_and(|random| {
        random.len() == TEMP_RANDOM && random.bytes().all(|b| b.is_ascii_alphanumeric())
    })
}

/// Where a new file goes, and what must not be lost when it takes its place.
#[derive(Clone, Copy, Debug)]
pub struct Place<'a> {
    pub(super) path: &'a Path,
    /// The file there as the caller knows it, `None` for none. One something else has written
    /// since is left alone.
    pub(super) stood: Option<DiskStamp>,
    /// The backups that making room for a new one leaves.
    pub(super) spare: &'a [&'a Path],
}

impl<'a> Place<'a> {
    /// `path`, over the file that is there now.
    pub fn new(path: &'a Path) -> Result<Self, Error> {
        let stood = DiskStamp::read(path).map_err(|source| not_saved(path, source))?;
        Ok(Self::over(path, stood))
    }

    pub(crate) fn path(&self) -> &'a Path {
        self.path
    }

    pub(crate) fn over(path: &'a Path, stood: Option<DiskStamp>) -> Self {
        let spare = &[];
        Self { path, stood, spare }
    }

    pub(crate) fn sparing(self, spare: &'a [&'a Path]) -> Self {
        Self { spare, ..self }
    }

    fn changed(&self) -> Error {
        Error::ChangedOnDisk {
            path: self.path.to_path_buf(),
            edits: false,
        }
    }

    /// `e`, which ended a write here, saying that the file is as it was only when it is. One
    /// that has changed is what the player must hear of first.
    pub(super) fn looked_at(&self, e: Error) -> Error {
        let Error::NotSaved {
            path,
            stopped,
            source,
            edits,
            ..
        } = e
        else {
            return e;
        };
        let now = DiskStamp::read(&path);
        if now
            .as_ref()
            .is_ok_and(|now| now.is_some() && *now != self.stood)
        {
            return self.changed();
        }
        Error::NotSaved {
            path,
            stopped,
            source,
            stands: now.is_ok_and(|now| now.is_some()),
            edits,
        }
    }
}

/// What a write did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    /// The copy made of the file that was there.
    pub backup: Option<PathBuf>,
    /// `false` when the file already held these bytes, so it was left alone.
    pub written: bool,
    /// The file as this write left it, whatever has happened to it since.
    pub(crate) stamp: Option<DiskStamp>,
}

/// Copy any file at `place` to a backup, then move `tmp` over it in one step, so the path
/// holds the old file or the new one whatever fails. A `tmp` that already matches the file
/// byte for byte is dropped instead, leaving the file untouched. The backups are then pruned,
/// all but the new one and those to spare.
///
/// A file something else wrote is left alone, with [`Error::ChangedOnDisk`]. One that is gone
/// is no conflict: it is written again, and a backup already made of it stays.
pub(super) fn persist(place: &Place<'_>, tmp: NamedTempFile) -> Result<Written, Error> {
    let &Place { path, stood, spare } = place;
    // Closed, so that its time is final and no handle of ours is in the way of the rename.
    let tmp = tmp.into_temp_path();
    let stop = |source| not_replaced(path, &tmp, source);
    let stands = DiskStamp::read(path).map_err(stop)?;
    if stands.is_some() && same_bytes(path, &tmp).unwrap_or(false) {
        return Ok(Written {
            backup: None,
            written: false,
            stamp: stands,
        });
    }
    if stands.is_some() && stands != stood {
        return Err(place.changed());
    }
    if refuses_replacing(path) {
        return Err(stop(io::ErrorKind::PermissionDenied.into()));
    }
    let backup = match stands {
        Some(stands) => match back_up(path, stands)? {
            BackUp::Made(backup) => Some(backup),
            BackUp::Gone => None,
            BackUp::Changed => return Err(place.changed()),
        },
        None => None,
    };
    if backup.is_some() {
        // On disk before the swap, so a crash can't leave the new file and no old one.
        sync_folder(path);
    }
    let stamp = DiskStamp::read(&tmp).map_err(stop)?;
    // Only what has a backup may be replaced, so a file that was gone and is back may not.
    let expected = backup.as_ref().and(stands);
    let moved = move_over(path, &tmp, expected).map_err(stop);
    if !matches!(moved, Ok(true)) {
        if let Some(backup) = &backup {
            drop_backup(backup, path, expected);
        }
        return Err(moved.err().unwrap_or_else(|| place.changed()));
    }
    let mut tmp = tmp;
    tmp.disable_cleanup(true);
    sync_folder(path);
    if let Some(made) = &backup {
        let spared = [spare, &[made.as_path()]].concat();
        backup::prune(path, &spared);
    }
    Ok(Written {
        backup,
        written: true,
        stamp,
    })
}

/// Delete the backup a swap that failed made of `path`, but only while the file still stands as
/// it `stood`: otherwise the backup may be the one copy left of it.
fn drop_backup(backup: &Path, path: &Path, stood: Option<DiskStamp>) {
    if DiskStamp::read(path).is_ok_and(|now| now == stood) {
        let _ = fs::remove_file(backup);
    }
}

/// Rename `tmp` to `path`; `false`, with nothing done, when there is a file at `path` that is
/// not as it `stood`.
fn move_over(path: &Path, tmp: &Path, stood: Option<DiskStamp>) -> io::Result<bool> {
    patiently(|| {
        let now = DiskStamp::read(path)?;
        if now.is_some() && now != stood {
            return Ok(false);
        }
        // The standard rename also replaces a file that is open, where its holder shares it.
        fs::rename(tmp, path).map(|()| true)
    })
}

/// `step`, tried again for a while when it fails as a file another program has open does.
fn patiently<T>(mut step: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let mut patience = Patience::default();
    loop {
        match step() {
            Err(e) if patience.waits_after(&e) => {}
            done => return done,
        }
    }
}

/// How long a step has been tried again for, from its first failure.
#[derive(Default)]
struct Patience(Option<Instant>);

impl Patience {
    /// Whether to try again after `e`, having waited a little.
    fn waits_after(&mut self, e: &io::Error) -> bool {
        let waits = may_be_held(e) && self.0.get_or_insert_with(Instant::now).elapsed() < PATIENCE;
        if waits {
            thread::sleep(PAUSE);
        }
        waits
    }
}

const ACCESS_DENIED: i32 = 5;
const SHARING_VIOLATION: i32 = 32;
const LOCK_VIOLATION: i32 = 33;

/// Whether Windows says this of a file another program has open, among other things.
fn may_be_held(e: &io::Error) -> bool {
    let held = [ACCESS_DENIED, SHARING_VIOLATION, LOCK_VIOLATION];
    cfg!(windows) && e.raw_os_error().is_some_and(|code| held.contains(&code))
}

/// The failure of a save to `path` that `source` stopped. What it says of the file there is for
/// [`Place::looked_at`] to find out, and of the edits for the caller.
pub(crate) fn not_saved(path: &Path, source: io::Error) -> Error {
    stopped_by(what_stopped(path, None, &source), path, source)
}

/// [`not_saved`], where `ours` is the file of our own the step was about.
fn not_replaced(path: &Path, ours: &Path, source: io::Error) -> Error {
    stopped_by(what_stopped(path, Some(ours), &source), path, source)
}

fn stopped_by(stopped: Stopped, path: &Path, source: io::Error) -> Error {
    Error::NotSaved {
        path: path.to_path_buf(),
        stopped,
        source,
        stands: false,
        edits: false,
    }
}

fn what_stopped(path: &Path, ours: Option<&Path>, source: &io::Error) -> Stopped {
    match source.kind() {
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Stopped::NoRoom,
        // Windows also says so of a folder it keeps an unknown program out of.
        io::ErrorKind::NotFound if folder_of(path).try_exists().is_ok_and(|there| !there) => {
            Stopped::FolderMissing
        }
        io::ErrorKind::PermissionDenied if refuses_replacing(path) => Stopped::ReadOnly,
        _ => held(path, ours, source).unwrap_or(Stopped::Other),
    }
}

/// Whether the file at `path` is marked read-only, which on Windows keeps it from being
/// replaced. Elsewhere the folder's permissions decide that.
fn refuses_replacing(path: &Path) -> bool {
    cfg!(windows)
        && fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.permissions().readonly())
}

/// Which file another program has open, when that is what `source` says. A write touches the
/// player's file and our own new ones, and Windows names neither, so each is asked for.
#[cfg(windows)]
fn held(path: &Path, ours: Option<&Path>, source: &io::Error) -> Option<Stopped> {
    use std::os::windows::fs::OpenOptionsExt;

    const DELETE: u32 = 0x0001_0000;
    let is_open = |path: &Path, options: &mut OpenOptions| {
        let asked = options.open(path);
        asked.is_err_and(|e| e.raw_os_error() == Some(SHARING_VIOLATION))
    };
    let unmovable = |path: &Path| is_open(path, OpenOptions::new().access_mode(DELETE));
    let in_use = |theirs: bool| match theirs {
        true => Stopped::InUse,
        false => Stopped::NewFileInUse,
    };
    match source.raw_os_error()? {
        SHARING_VIOLATION => Some(in_use(unmovable(path))),
        // Who locks a file may share it all the same.
        LOCK_VIOLATION => {
            let mut alone = OpenOptions::new();
            Some(in_use(is_open(path, alone.read(true).share_mode(0))))
        }
        // It says this of a missing right too.
        ACCESS_DENIED if unmovable(path) => Some(Stopped::InUse),
        ACCESS_DENIED if ours.is_some_and(unmovable) => Some(Stopped::NewFileInUse),
        _ => None,
    }
}

#[cfg(not(windows))]
fn held(_path: &Path, _ours: Option<&Path>, source: &io::Error) -> Option<Stopped> {
    (source.kind() == io::ErrorKind::ResourceBusy).then_some(Stopped::InUse)
}

/// How copying a file to a backup went.
#[derive(Debug, PartialEq, Eq)]
enum BackUp {
    Made(PathBuf),
    /// It is gone, and nothing was made.
    Gone,
    /// Something else wrote it meanwhile, so the copy may be of two halves, and nothing was made.
    Changed,
}

/// Copy the file at `path`, as it `stood`, to a new backup beside it with its modified time. A
/// copy rather than a hard link, because a synced folder may upload a link as the same file.
fn back_up(path: &Path, stood: DiskStamp) -> Result<BackUp, Error> {
    let stop = |source| not_saved(path, source);
    let copy = patiently(|| {
        let mut source = match File::open(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            source => source?,
        };
        let copy = copied(path, &mut source)?;
        Ok(Some((copy, DiskStamp::of(&source.metadata()?)?)))
    });
    let Some((copy, read)) = copy.map_err(stop)? else {
        return Ok(BackUp::Gone);
    };
    let now = DiskStamp::read(path).map_err(stop)?;
    // A file deleted once it was open was still read whole, and this is then its one copy.
    if read != stood || now.is_some_and(|now| now != stood) {
        return Ok(match now {
            Some(_) => BackUp::Changed,
            None => BackUp::Gone,
        });
    }
    named_as_backup(path, copy, stood.modified).map(BackUp::Made)
}

/// The bytes of `path`, read from `source`, in a temp file. The copy is whole and on disk before
/// it takes a backup's name, because a crash part way would leave a cut-off file that is kept
/// as the original for good.
fn copied(path: &Path, source: &mut impl Read) -> io::Result<NamedTempFile> {
    let copy = temp_beside(path)?;
    let mut out = BufWriter::with_capacity(STEP, copy.as_file());
    io::copy(source, &mut out)?;
    out.flush()?;
    drop(out);
    copy.as_file().sync_all()?;
    Ok(copy)
}

/// Give `copy` the name of a new backup of `path`, and `modified` as its time. The time is set
/// last, because an old one would let [`clear_left_behind`] delete the copy under its temp name.
fn named_as_backup(
    path: &Path,
    mut copy: NamedTempFile,
    modified: SystemTime,
) -> Result<PathBuf, Error> {
    let mut patience = Patience::default();
    loop {
        let to = backup::path_for(path);
        // Another writer may take the name between the check and the rename.
        match copy.persist_noclobber(&to) {
            Ok(file) => {
                let _ = file.set_modified(modified);
                return Ok(to);
            }
            Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => copy = e.file,
            Err(e) if patience.waits_after(&e.error) => copy = e.file,
            Err(e) => return Err(not_replaced(path, e.file.path(), e.error)),
        }
    }
}

/// Flush the folder entry the replace changed, as unix needs for the rename to survive a
/// crash; best effort.
#[cfg(unix)]
fn sync_folder(path: &Path) {
    if let Ok(folder) = File::open(folder_of(path)) {
        let _ = folder.sync_all();
    }
}

#[cfg(not(unix))]
fn sync_folder(_path: &Path) {}

fn same_bytes(path: &Path, tmp: &Path) -> io::Result<bool> {
    let mut existing = File::open(path)?;
    let mut fresh = File::open(tmp)?;
    if existing.metadata()?.len() != fresh.metadata()?.len() {
        return Ok(false);
    }
    let mut left = vec![0u8; STEP];
    let mut right = vec![0u8; STEP];
    loop {
        let n = existing.read(&mut left)?;
        if n == 0 {
            return Ok(true);
        }
        fresh.read_exact(&mut right[..n])?;
        if left[..n] != right[..n] {
            return Ok(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(dir: &Path) -> Vec<String> {
        let entries = fs::read_dir(dir).unwrap();
        entries
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }

    /// The backup [`back_up`] makes of `path`.
    fn made(path: &Path, stood: DiskStamp) -> PathBuf {
        match back_up(path, stood).expect("back up") {
            BackUp::Made(backup) => backup,
            other => panic!("no backup: {other:?}"),
        }
    }

    /// Gives a little, then fails, noting at every read what stands in `dir`.
    struct CutOff<'a> {
        dir: &'a Path,
        left: usize,
        seen: Vec<Vec<String>>,
    }

    impl Read for CutOff<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.seen.push(names(self.dir));
            if self.left == 0 {
                return Err(io::Error::other("cut off"));
            }
            self.left -= 1;
            buf.fill(b'x');
            Ok(buf.len())
        }
    }

    #[test]
    fn a_backup_takes_its_name_only_once_its_copy_is_whole() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        fs::write(&path, b"old").unwrap();
        let mut source = CutOff {
            dir: dir.path(),
            left: 2,
            seen: Vec::new(),
        };

        copied(&path, &mut source).expect_err("the copy is cut off");

        assert_eq!(source.seen.len(), 3);
        for seen in &source.seen {
            let copy: Vec<_> = seen.iter().filter(|name| *name != "game.sav").collect();
            assert_eq!(copy.len(), 1, "{seen:?}");
            assert!(
                !copy[0].contains(".bak-") && !copy[0].ends_with(".sav"),
                "a crash here leaves {copy:?}"
            );
        }
        assert_eq!(names(dir.path()), ["game.sav"]);

        let stood = DiskStamp::read(&path).unwrap().expect("a file");
        assert_eq!(fs::read(made(&path, stood)).unwrap(), b"old");
        assert_eq!(names(dir.path()).len(), 2);
    }

    #[test]
    fn a_file_written_over_while_it_is_copied_makes_no_backup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        fs::write(&path, b"old").unwrap();
        let stood = DiskStamp::read(&path).unwrap().expect("a file");
        fs::write(&path, b"newer").unwrap();

        assert_eq!(back_up(&path, stood).expect("back up"), BackUp::Changed);

        assert_eq!(names(dir.path()), ["game.sav"]);
    }

    #[test]
    fn a_file_changed_after_its_backup_is_not_replaced_and_one_deleted_is() {
        for (newer, replaced) in [(Some(b"newer"), false), (None, true)] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("game.sav");
            fs::write(&path, b"old").unwrap();
            let stood = DiskStamp::read(&path).unwrap();
            let backup = made(&path, stood.unwrap());
            match newer {
                Some(newer) => fs::write(&path, newer).unwrap(),
                None => fs::remove_file(&path).unwrap(),
            }

            let tmp = temp_beside(&path).unwrap().into_temp_path();
            assert_eq!(move_over(&path, &tmp, stood).unwrap(), replaced);
            drop(tmp);
            drop_backup(&backup, &path, stood);

            let left = fs::read(&path).unwrap();
            assert_eq!(left, newer.map_or(Vec::new(), |newer| newer.to_vec()));
            assert_eq!(fs::read(&backup).unwrap(), b"old", "the backup stays");
            assert_eq!(names(dir.path()).len(), 2, "no temp file is left");
        }
    }

    #[test]
    fn a_file_gone_before_it_is_copied_makes_no_backup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        fs::write(&path, b"old").unwrap();
        let stood = DiskStamp::read(&path).unwrap().expect("a file");
        fs::remove_file(&path).unwrap();

        assert_eq!(back_up(&path, stood).expect("back up"), BackUp::Gone);

        assert!(names(dir.path()).is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn a_held_copy_is_waited_for_and_never_blamed_on_the_players_file() {
        use std::os::windows::fs::OpenOptionsExt;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        fs::write(&path, b"old").unwrap();
        for held_for in [Duration::from_millis(600), PATIENCE * 2] {
            let copy = copied(&path, &mut b"old".as_slice()).unwrap();
            // As a scanner does: it shares the file, but not its name.
            let mut scanner = OpenOptions::new();
            let scanner = scanner.read(true).share_mode(3).open(copy.path()).unwrap();
            let letting_go = thread::spawn(move || {
                thread::sleep(held_for);
                drop(scanner);
            });

            let named = named_as_backup(&path, copy, SystemTime::now());

            if held_for < PATIENCE {
                assert_eq!(fs::read(named.expect("a backup")).unwrap(), b"old");
            } else {
                let Err(Error::NotSaved { stopped, .. }) = named else {
                    panic!("{named:?}");
                };
                assert_eq!(stopped, Stopped::NewFileInUse);
            }
            letting_go.join().unwrap();
        }
    }

    #[test]
    fn a_backup_of_a_file_that_still_stands_goes_with_the_swap_that_failed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        fs::write(&path, b"old").unwrap();
        let stood = DiskStamp::read(&path).unwrap();
        let backup = made(&path, stood.unwrap());

        drop_backup(&backup, &path, stood);

        assert_eq!(names(dir.path()), ["game.sav"]);
    }

    #[test]
    fn a_failure_is_told_by_what_the_system_says() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        let gone = dir.path().join("gone").join("game.sav");
        for (at, kind, stopped) in [
            (&path, io::ErrorKind::StorageFull, Stopped::NoRoom),
            (&path, io::ErrorKind::QuotaExceeded, Stopped::NoRoom),
            (&gone, io::ErrorKind::NotFound, Stopped::FolderMissing),
            (&path, io::ErrorKind::NotFound, Stopped::Other),
            (&path, io::ErrorKind::PermissionDenied, Stopped::Other),
        ] {
            assert_eq!(what_stopped(at, None, &kind.into()), stopped, "{kind:?}");
        }
        #[cfg(windows)]
        for (code, stopped) in [(112, Stopped::NoRoom), (32, Stopped::NewFileInUse)] {
            let source = io::Error::from_raw_os_error(code);
            assert_eq!(what_stopped(&path, None, &source), stopped, "error {code}");
        }
    }
}
