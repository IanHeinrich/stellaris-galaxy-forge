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
    use std::fs::OpenOptions;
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
