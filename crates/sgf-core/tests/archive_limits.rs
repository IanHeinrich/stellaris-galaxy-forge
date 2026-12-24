//! Reading a `.sav` made to unpack to far more than a save holds, whatever size its zip
//! headers declare.
use std::path::{Path, PathBuf};

use sgf_core::archive::{self, Error, RawSave, UnpackLimits};
use sgf_core::backup;
use sgf_core::document;
use sgf_core::session::{Session, SessionError};

const META: &[u8] = b"version=\"Cygnus v4.5.0\"\nname=\"Empire\"\ndate=\"2200.01.01\"\n";
const GALAXY: &str = "galaxy={ template=\"small\" }\n";

/// Write a `.sav` of `gamestate` and `meta` as `name` in `dir`.
fn sav(dir: &Path, name: &str, gamestate: &[u8], meta: &[u8]) -> PathBuf {
    let path = dir.join(name);
    archive::write_sav(&path, std::iter::once(gamestate), meta).expect("write");
    path
}

/// A readable `meta` that spaces take past the limit the app reads with.
fn huge_meta() -> Vec<u8> {
    let mut meta = META.to_vec();
    meta.resize(UnpackLimits::default().meta as usize + 1, b' ');
    meta
}

/// Make both zip headers of `member` declare that it unpacks to `size` bytes.
fn declare(path: &Path, member: &str, size: u32) {
    patch_headers(path, member, 24, size);
}

/// Write `value` into the central zip header of `member` at `field`, and into the local one,
/// where the same field stands two bytes earlier.
fn patch_headers(path: &Path, member: &str, field: usize, value: u32) {
    let mut zip = std::fs::read(path).unwrap();
    let u16_at = |zip: &[u8], at: usize| usize::from(u16::from_le_bytes([zip[at], zip[at + 1]]));
    let u32_at =
        |zip: &[u8], at: usize| u32::from_le_bytes(zip[at..at + 4].try_into().unwrap()) as usize;
    let end = zip.windows(4).rposition(|w| w == b"PK\x05\x06").unwrap();
    let mut at = u32_at(&zip, end + 16);
    loop {
        assert_eq!(&zip[at..at + 4], b"PK\x01\x02", "no {member} in the zip");
        let name = u16_at(&zip, at + 28);
        if &zip[at + 46..at + 46 + name] == member.as_bytes() {
            break;
        }
        at += 46 + name + u16_at(&zip, at + 30) + u16_at(&zip, at + 32);
    }
    let local = u32_at(&zip, at + 42);
    zip[at + field..at + field + 4].copy_from_slice(&value.to_le_bytes());
    zip[local + field - 2..local + field + 2].copy_from_slice(&value.to_le_bytes());
    std::fs::write(path, zip).unwrap();
}

#[track_caller]
fn assert_too_large<T: std::fmt::Debug>(read: Result<T, Error>, name: &str, sav: &Path) {
    assert!(
        matches!(&read, Err(Error::TooLarge { path, member }) if path == sav && *member == name),
        "{read:?}"
    );
}

#[test]
fn a_member_is_read_up_to_its_limit_and_refused_one_byte_past_it() {
    let dir = tempfile::tempdir().unwrap();
    let gamestate = format!("{}{GALAXY}", "x=1\n".repeat(50_000));
    let path = sav(dir.path(), "game.sav", gamestate.as_bytes(), META);
    let exact = UnpackLimits {
        gamestate: gamestate.len() as u64,
        meta: META.len() as u64,
    };

    let whole = RawSave {
        gamestate: gamestate.clone().into_bytes(),
        meta: META.to_vec(),
    };
    assert_eq!(archive::read_sav_within(&path, exact).unwrap(), whole);
    let settings = archive::read_galaxy_settings_within(&path, exact).unwrap();
    assert_eq!(settings.template.as_deref(), Some("small"));

    let gamestate_short = UnpackLimits {
        gamestate: exact.gamestate - 1,
        ..exact
    };
    let meta_short = UnpackLimits {
        meta: exact.meta - 1,
        ..exact
    };
    // As the zip declares its sizes, then with each member said to hold ten bytes.
    for lies in [false, true] {
        if lies {
            declare(&path, "gamestate", 10);
            declare(&path, "meta", 10);
        }
        assert_too_large(
            archive::read_sav_within(&path, gamestate_short),
            "gamestate",
            &path,
        );
        assert_too_large(archive::read_sav_within(&path, meta_short), "meta", &path);
        assert_too_large(
            archive::read_galaxy_settings_within(&path, gamestate_short),
            "gamestate",
            &path,
        );
    }
}

#[test]
fn a_member_exactly_at_its_limit_still_has_its_checksum_checked() {
    const CRC: usize = 16;
    let dir = tempfile::tempdir().unwrap();
    let path = sav(dir.path(), "game.sav", GALAXY.as_bytes(), META);
    let exact = UnpackLimits {
        gamestate: GALAXY.len() as u64,
        meta: META.len() as u64,
    };
    archive::read_sav_within(&path, exact).expect("whole");

    patch_headers(&path, "gamestate", CRC, 0);
    let read = archive::read_sav_within(&path, exact);
    assert!(matches!(&read, Err(Error::Damaged { .. })), "{read:?}");
}

#[test]
fn a_galaxy_block_far_larger_than_the_game_writes_is_not_parsed() {
    let dir = tempfile::tempdir().unwrap();
    let gamestate = format!("galaxy={{ {}}}\n", "a ".repeat(9 << 20));
    let path = sav(dir.path(), "game.sav", gamestate.as_bytes(), META);
    assert_too_large(archive::read_galaxy_settings(&path), "gamestate", &path);
}

#[test]
fn a_gamestate_that_declares_more_than_the_limit_is_refused_unread() {
    let dir = tempfile::tempdir().unwrap();
    let path = sav(dir.path(), "game.sav", GALAXY.as_bytes(), META);
    declare(&path, "gamestate", 3 << 30);
    assert_too_large(archive::read_sav(&path), "gamestate", &path);
    assert_too_large(archive::read_galaxy_settings(&path), "gamestate", &path);

    let backup = dir.path().join("game.sav.bak-20260101-000000");
    std::fs::rename(&path, &backup).unwrap();
    let restored = backup::restore(&path, &backup, |_| {}).map(drop);
    assert!(
        matches!(&restored, Err(document::Error::BackupUnreadable { .. })),
        "{restored:?}"
    );
    assert!(!path.exists());
}

#[test]
fn a_save_whose_meta_unpacks_past_the_limit_is_not_read_opened_or_restored() {
    let dir = tempfile::tempdir().unwrap();
    let path = sav(dir.path(), "game.sav", GALAXY.as_bytes(), META);
    let backup = sav(
        dir.path(),
        "game.sav.bak-20260101-000000",
        GALAXY.as_bytes(),
        &huge_meta(),
    );
    declare(&backup, "meta", 10);

    assert_too_large(archive::read_meta_only(&backup), "meta", &backup);

    let opened = Session::open(&backup).map(drop).expect_err("refused");
    let SessionError::Document(document::Error::Archive(opened)) = opened else {
        panic!("{opened:?}")
    };
    let wording = opened.message();
    assert_too_large::<()>(Err(opened), "meta", &backup);

    let before = std::fs::read(&path).unwrap();
    let restored = backup::restore(&path, &backup, |_| {}).map(drop);
    assert!(
        matches!(&restored, Err(document::Error::BackupUnreadable { detail, .. }) if *detail == wording),
        "{restored:?}"
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
}
