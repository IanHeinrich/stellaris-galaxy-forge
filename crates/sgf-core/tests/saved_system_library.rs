//! The player's list of saved systems, on a folder of its own: what each file is called, which
//! names are taken, and what no id, name or file can do.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use sgf_core::ops::{BodyName, GivenName, PrimaryName};
use sgf_core::saved_system::library::{Library, LibraryError};
use sgf_core::saved_system::{FORMAT, MAX_BYTES, SavedSystem, SavedSystemError};
use tempfile::TempDir;

const FIRST: &[u8] = include_bytes!("../../../testdata/saved-system-1.json");

struct List {
    dir: TempDir,
    library: Library,
}

/// A name as the player reads it, in a game that knows one key.
fn reads(name: &BodyName) -> String {
    match name {
        BodyName::Fixed(key) if key == "NAME_Sol" => "Sol".to_owned(),
        name => name.text().to_owned(),
    }
}

fn typed(name: &str) -> BodyName {
    BodyName::Typed(name.to_owned())
}

fn named(name: BodyName) -> SavedSystem {
    let mut saved = SavedSystem::from_json(FIRST).expect("the first format");
    saved.system.name = name;
    saved
}

impl List {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let library = Library::new(dir.path().join("app/my-systems"));
        Self { dir, library }
    }

    fn folder(&self) -> PathBuf {
        self.dir.path().join("app/my-systems")
    }

    /// Save a system called `name`; its id and the name it got.
    fn save(&self, name: BodyName) -> (String, String) {
        let listed = (self.library)
            .save(named(name), None, None, reads)
            .expect("save");
        (listed.id, reads(&listed.saved.system.name))
    }

    /// Import a file called `file` that holds `bytes`.
    fn import(&self, file: &str, bytes: &[u8]) -> Result<(String, String), LibraryError> {
        let path = self.dir.path().join(file);
        fs::write(&path, bytes).expect("write");
        let listed = self.library.import(&path, reads)?;
        Ok((listed.id, reads(&listed.saved.system.name)))
    }

    /// The id and the name of each, sorted.
    fn names(&self) -> Vec<(String, String)> {
        let systems = self.library.list().expect("list").systems.into_iter();
        let mut names: Vec<(String, String)> = systems
            .map(|listed| (listed.id, reads(&listed.saved.system.name)))
            .collect();
        names.sort();
        names
    }

    /// Every file in the folder.
    fn files(&self) -> Vec<String> {
        let entries = fs::read_dir(self.folder()).expect("the folder");
        let name = |entry: fs::DirEntry| entry.file_name().into_string().expect("UTF-8");
        let mut files: Vec<String> = entries.map(|e| name(e.expect("an entry"))).collect();
        files.sort();
        files
    }
}

fn pair(id: &str, name: &str) -> (String, String) {
    (id.to_owned(), name.to_owned())
}

#[test]
fn a_system_is_saved_read_renamed_exported_and_deleted() {
    let list = List::new();
    assert_eq!(list.names(), [], "no folder yet");
    let (id, _) = list.save(typed("Emberfall"));
    assert_eq!(list.files(), ["Emberfall.json"]);
    assert_eq!(
        list.library.read(&id).expect("read"),
        named(typed("Emberfall"))
    );

    list.library
        .rename(&id, "  Cinder ", reads)
        .expect("rename");
    assert_eq!(list.names(), [pair("Emberfall", "Cinder")]);

    let out = list.dir.path().join("shared.json");
    list.library.export(&id, &out).expect("export");
    list.library.export(&id, &out).expect("export over it");
    assert_eq!(
        SavedSystem::read(&out).expect("read"),
        list.library.read(&id).expect("read")
    );

    list.library.delete(&id).expect("delete");
    assert_eq!(list.files(), Vec::<String>::new());
    for gone in [
        list.library.read(&id).map(drop),
        list.library.rename(&id, "Ash", reads),
        list.library.delete(&id),
        list.library.export(&id, &out),
        (list
            .library
            .save(named(typed("Ash")), None, Some(&id), reads))
        .map(drop),
    ] {
        assert!(matches!(gone, Err(LibraryError::Gone)), "{gone:?}");
    }
    assert_eq!(list.files(), Vec::<String>::new());
}

#[test]
fn a_taken_name_gets_the_next_number_in_any_letter_case() {
    let list = List::new();
    assert_eq!(
        list.save(typed("Emberfall")),
        pair("Emberfall", "Emberfall")
    );
    let again = [
        ("emberfall", "emberfall 2"),
        ("Emberfall 2", "Emberfall 3"),
        ("Emberfall", "Emberfall 4"),
        ("Emberfall 7", "Emberfall 7"),
        ("Emberfall 0", "Emberfall 0"),
        ("Emberfall 0", "Emberfall 0 2"),
        ("7", "7"),
        ("7", "7 2"),
    ];
    for (name, got) in again {
        let bytes = named(typed(name)).to_json();
        let imported = list.import("shared.json", bytes.as_bytes());
        assert_eq!(imported.expect("import"), pair(got, got));
    }
    let long = "x".repeat(256);
    list.save(typed(&long));
    let (_, name) = list.save(typed(&long));
    assert_eq!(name, format!("{} 2", "x".repeat(254)));
}

#[test]
fn a_replaced_system_keeps_its_id_and_may_keep_its_name() {
    let list = List::new();
    let (first, _) = list.save(typed("Emberfall"));
    list.save(typed("Cinder"));
    let save = |name: &str| {
        let saved = named(typed("Lachium"));
        let listed = list.library.save(saved, Some(name), Some(&first), reads);
        let listed = listed.expect("save");
        (listed.id, reads(&listed.saved.system.name))
    };
    assert_eq!(save("EMBERFALL"), pair("Emberfall", "EMBERFALL"));
    assert_eq!(save("Cinder"), pair("Emberfall", "Cinder 2"));
    assert_eq!(list.files(), ["Cinder.json", "Emberfall.json"]);
}

#[test]
fn a_key_is_taken_by_the_name_it_reads_as() {
    let list = List::new();
    let sol = || BodyName::Fixed("NAME_Sol".to_owned());
    let mut saved = named(sol());
    saved.system.star_name = PrimaryName::Named(GivenName::fixed("NAME_Sol"));
    saved.system.star.star_letter = None;
    let (id, name) = list.save(sol());
    assert_eq!((id.as_str(), name.as_str()), ("Sol", "Sol"));
    let second = (list.library)
        .save(saved.clone(), None, None, reads)
        .expect("save");
    assert_eq!(second.saved.system.name, typed("Sol 2"));
    let star = PrimaryName::Named(GivenName {
        name: typed("Sol 2"),
        fixed: true,
    });
    assert_eq!(second.saved.system.star_name, star, "its star follows");

    list.library.rename(&id, "Sol", reads).expect("rename");
    assert_eq!(list.library.read(&id).expect("read").system.name, sol());
    let refused = list.library.rename(&second.id, "sol ", reads);
    let refused = refused.expect_err("taken").message().to_string();
    assert_eq!(refused, "You already have a system called sol.");
    list.library.rename(&id, "Home", reads).expect("rename");
    list.library.rename(&second.id, "sol", reads).expect("free");
}

#[test]
fn a_name_no_system_can_have_is_refused_and_changes_nothing() {
    let list = List::new();
    let (id, _) = list.save(typed("Emberfall"));
    for name in ["", "  ", "a \"b\"", "a\nb", &"x".repeat(257)] {
        let renamed = list.library.rename(&id, name, reads);
        assert!(matches!(renamed, Err(LibraryError::Name(_))), "{renamed:?}");
        let saved = (list.library).save(named(typed("Ash")), Some(name), None, reads);
        assert!(matches!(saved, Err(LibraryError::Name(_))), "{saved:?}");
    }
    assert_eq!(list.names(), [pair("Emberfall", "Emberfall")]);
}

#[test]
fn every_system_gets_a_file_name_any_computer_takes() {
    let long = "\u{e9}".repeat(80);
    for (name, id) in [
        ("CON", "_CON"),
        ("nul.old", "_nul.old"),
        ("Com1", "_Com1"),
        ("LPT\u{b9}", "_LPT\u{b9}"),
        ("COM10", "COM10"),
        ("Console", "Console"),
        ("a/b:c*d?e<f>g|h", "a_b_c_d_e_f_g_h"),
        ("../../up", "_.._up"),
        ("Rest. . ", "Rest"),
        (".hidden", "hidden"),
        ("...", "system"),
        ("O'Neill's Reach", "O'Neill's Reach"),
        ("\u{592a}\u{967d}", "\u{592a}\u{967d}"),
        (long.as_str(), &long[..100]),
    ] {
        let list = List::new();
        assert_eq!(list.save(typed(name)), pair(id, name));
        assert_eq!(list.files(), [format!("{id}.json")]);
        assert_eq!(list.names(), [pair(id, name)]);
    }
}

#[test]
fn a_new_file_never_takes_the_place_of_another() {
    let list = List::new();
    let folder = list.folder();
    fs::create_dir_all(folder.join("Ash.json")).expect("a folder of that name");
    for (file, held) in [("EMBERFALL.json", "broken"), ("Cinder 2.json", "broken")] {
        fs::write(folder.join(file), held).expect("write");
    }
    assert_eq!(list.save(typed("Emberfall")).0, "Emberfall 2");
    assert_eq!(list.save(typed("Cinder")).0, "Cinder");
    assert_eq!(list.save(typed("Cinder?")).0, "Cinder_");
    assert_eq!(list.save(typed("Cinder*")).0, "Cinder_ 2");
    assert_eq!(list.save(typed("Ash")).0, "Ash 2");
    for file in ["EMBERFALL.json", "Cinder 2.json"] {
        let held = fs::read_to_string(folder.join(file)).expect("read");
        assert_eq!(held, "broken");
    }
}

#[test]
fn no_id_leads_outside_the_folder() {
    let list = List::new();
    list.save(typed("Emberfall"));
    let outside = list.dir.path().join("app/outside.json");
    fs::write(&outside, FIRST).expect("write");
    fs::create_dir(list.folder().join("sub")).expect("a folder");
    fs::write(list.folder().join("sub/inner.json"), FIRST).expect("write");
    let absolute = outside.with_extension("");
    for id in [
        "../outside",
        "..\\outside",
        "sub/inner",
        "sub\\inner",
        "./Emberfall",
        "Emberfall.json",
        "Emberfall.json:hidden",
        "Emberfall:hidden",
        "Emberfall.",
        "C:outside",
        "CON",
        "..",
        "",
        absolute.to_str().expect("UTF-8"),
    ] {
        let tries = [
            list.library.read(id).map(drop),
            list.library.rename(id, "Ash", reads),
            list.library.delete(id),
            list.library.export(id, &list.dir.path().join("out.json")),
            (list
                .library
                .save(named(typed("Ash")), None, Some(id), reads))
            .map(drop),
        ];
        for tried in tries {
            assert!(matches!(tried, Err(LibraryError::Gone)), "{id}: {tried:?}");
        }
    }
    assert_eq!(fs::read(&outside).expect("read"), FIRST);
    assert_eq!(list.files(), ["Emberfall.json", "sub"]);
    assert!(!list.dir.path().join("out.json").exists());
}

#[test]
fn a_file_that_holds_no_system_is_passed_over_and_left_alone() {
    let list = List::new();
    list.save(typed("Emberfall"));
    let newer = format!("{{ \"format\": {} }}", FORMAT + 1).into_bytes();
    let mut large = FIRST.to_vec();
    large.resize(MAX_BYTES + 1, b' ');
    let bad = [
        ("junk.json", b"not json".to_vec()),
        ("large.json", large),
        ("newer.json", newer),
    ];
    for (file, held) in &bad {
        fs::write(list.folder().join(file), held).expect("write");
    }
    fs::create_dir(list.folder().join("folder.json")).expect("a folder");
    fs::write(list.folder().join("notes.txt"), "mine").expect("write");

    let listing = list.library.list().expect("list");
    assert_eq!(listing.systems.len(), 1);
    let mut why: Vec<(&str, &SavedSystemError)> = (listing.skipped.iter())
        .map(|skipped| (skipped.file.as_str(), &skipped.why))
        .collect();
    why.sort_by_key(|(file, _)| *file);
    assert!(
        matches!(
            why[..],
            [
                ("folder.json", SavedSystemError::Unreadable(_)),
                ("junk.json", SavedSystemError::NotASystem),
                ("large.json", SavedSystemError::TooLarge),
                ("newer.json", SavedSystemError::Newer),
            ]
        ),
        "{why:?}"
    );
    for (file, held) in &bad {
        assert_eq!(&fs::read(list.folder().join(file)).expect("read"), held);
        let refused = list.import(file, held).expect_err("no system");
        assert!(matches!(refused, LibraryError::File { .. }), "{refused:?}");
    }
    let old = list.import("old-home.json", b"{}").expect_err("no system");
    assert_eq!(
        old.message(),
        "\"old-home.json\" isn't a Galaxy Forge system."
    );
    assert_eq!(list.names(), [pair("Emberfall", "Emberfall")]);
}

#[test]
fn an_export_into_the_lists_own_folder_is_refused() {
    let list = List::new();
    let (id, _) = list.save(typed("Emberfall"));
    list.save(typed("Cinder"));
    let folder = list.folder();
    fs::create_dir(folder.join("sub")).expect("a folder");
    let roundabout = list.dir.path().join("app/my-systems/sub/../Cinder.json");
    for to in [
        folder.join("Cinder.json"),
        folder.join("Emberfall.json"),
        folder.join("New.json"),
        folder.join("sub/New.json"),
        roundabout,
    ] {
        let refused = list.library.export(&id, &to).expect_err("its own folder");
        assert_eq!(
            refused.message().to_string(),
            "Galaxy Forge keeps My systems in this folder. Pick another folder."
        );
    }
    assert_eq!(list.files(), ["Cinder.json", "Emberfall.json", "sub"]);
    let both = [pair("Cinder", "Cinder"), pair("Emberfall", "Emberfall")];
    assert_eq!(list.names(), both);
    let beside = list.dir.path().join("app/my-systems-2.json");
    list.library.export(&id, &beside).expect("beside it");
}

#[test]
fn a_file_that_cant_be_read_is_neither_replaced_nor_deleted() {
    let list = List::new();
    let (id, _) = list.save(typed("Emberfall"));
    let path = list.folder().join("Emberfall.json");
    let newer = format!("{{ \"format\": {} }}", FORMAT + 1);
    fs::write(&path, &newer).expect("write");
    for refused in [
        (list
            .library
            .save(named(typed("Ash")), None, Some(&id), reads))
        .map(drop),
        list.library.delete(&id),
        list.library.rename(&id, "Ash", reads),
    ] {
        let why = match refused {
            Err(LibraryError::File { why, .. }) => why,
            other => panic!("{other:?}"),
        };
        assert_eq!(why, SavedSystemError::Newer);
        assert_eq!(fs::read_to_string(&path).expect("read"), newer);
    }
    assert_eq!(list.files(), ["Emberfall.json"]);
}

/// Make `link` a link to the folder `to`, which Windows lets anyone do with a junction.
fn link_folder(link: &Path, to: &Path) {
    #[cfg(windows)]
    {
        let args = ["/C", "mklink", "/J"];
        let made = std::process::Command::new("cmd")
            .args(args)
            .arg(link)
            .arg(to)
            .output();
        assert!(made.expect("cmd").status.success(), "a junction");
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(to, link).expect("a link");
}

#[test]
fn a_folder_that_is_a_broken_link_is_an_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let (link, gone) = (dir.path().join("my-systems"), dir.path().join("gone"));
    fs::create_dir(&gone).expect("a folder");
    link_folder(&link, &gone);
    fs::remove_dir(&gone).expect("remove it");
    let (send, answer) = mpsc::channel();
    thread::spawn(move || {
        let saved = Library::new(link).save(named(typed("Emberfall")), None, None, reads);
        let _ = send.send(saved.map(drop));
    });
    let answer = answer.recv_timeout(Duration::from_secs(20));
    let refused = answer.expect("an answer").expect_err("no folder");
    assert!(
        matches!(refused, LibraryError::NotWritten { .. }),
        "{refused:?}"
    );
}

#[cfg(windows)]
#[test]
fn a_file_another_program_has_open_is_waited_for() {
    use std::os::windows::fs::OpenOptionsExt;

    const SHARE_READ: u32 = 1;
    let list = List::new();
    let (id, _) = list.save(typed("Emberfall"));
    let mut options = fs::OpenOptions::new();
    let held = options.read(true).share_mode(SHARE_READ);
    let held = held.open(list.folder().join("Emberfall.json"));
    let held = held.expect("open it");
    let holder = thread::spawn(move || {
        thread::sleep(Duration::from_millis(300));
        drop(held);
    });
    list.library.rename(&id, "Cinder", reads).expect("rename");
    holder.join().expect("the holder");
    assert_eq!(list.names(), [pair("Emberfall", "Cinder")]);
}

#[cfg(unix)]
#[test]
fn an_exported_file_has_the_mode_of_any_other() {
    use std::os::unix::fs::PermissionsExt;

    let list = List::new();
    let (id, _) = list.save(typed("Emberfall"));
    let mode = |path: &Path| {
        let meta = fs::metadata(path).expect("the file");
        meta.permissions().mode() & 0o777
    };
    let (other, out) = (list.dir.path().join("other"), list.dir.path().join("out"));
    fs::write(&other, "").expect("write");
    list.library.export(&id, &out).expect("export");
    assert_eq!(mode(&out), mode(&other));
    fs::set_permissions(&out, fs::Permissions::from_mode(0o640)).expect("a mode");
    list.library.export(&id, &out).expect("export over it");
    assert_eq!(mode(&out), 0o640);
}

/// Two file names that read the same once what isn't Unicode is replaced.
#[cfg(any(windows, target_os = "linux"))]
fn not_unicode() -> [std::ffi::OsString; 2] {
    #[cfg(windows)]
    let name = |odd: u16| {
        use std::os::windows::ffi::OsStringExt;
        let wide: Vec<u16> = "a?.json".encode_utf16().collect();
        std::ffi::OsString::from_wide(&[&wide[..1], &[odd], &wide[2..]].concat())
    };
    #[cfg(windows)]
    let odd = [0xD800, 0xD801];
    #[cfg(not(windows))]
    let name = |odd: u8| {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec([b"a", &[odd][..], b".json"].concat())
    };
    #[cfg(not(windows))]
    let odd = [0xFE, 0xFF];
    odd.map(name)
}

#[cfg(any(windows, target_os = "linux"))]
#[test]
fn a_file_whose_name_is_not_unicode_is_left_out() {
    let list = List::new();
    list.save(typed("Emberfall"));
    for name in not_unicode() {
        assert_eq!(name.to_string_lossy(), "a\u{fffd}.json");
        fs::write(list.folder().join(name), FIRST).expect("write");
    }
    assert_eq!(list.names(), [pair("Emberfall", "Emberfall")]);
    let gone = list.library.delete("a\u{fffd}");
    assert!(matches!(gone, Err(LibraryError::Gone)), "{gone:?}");
}
