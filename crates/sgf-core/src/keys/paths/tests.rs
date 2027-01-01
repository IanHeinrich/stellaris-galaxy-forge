use crate::validate::links::Table;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use super::*;
use crate::format::save::version_numbers;
use crate::keys::ALL;
use crate::{Span, archive, cst, scan};

const TESTDATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata");

/// The first version whose sample saves are held to the list. The 3.x sample is there for lane
/// edits and predates much of what the core reads.
const HELD_FROM: Version = (4, 0);

/// The parts of a path that stand for an id, a block without a key and any name.
const SIGNS: [&str; 3] = ["#", "[]", "*"];

/// The words of the paths that no code names, as they only lead to a key.
const NAMES: &[&str] = &["pop_factions", "physics", "society", "engineering"];

type Written = BTreeMap<String, Vec<Span>>;

struct Sample {
    name: String,
    version: Version,
    gamestate: Vec<u8>,
    /// The keys at each listed path it writes.
    written: Written,
}

/// Every sample save, read once for all the tests.
fn samples() -> &'static [Sample] {
    static SAMPLES: OnceLock<Vec<Sample>> = OnceLock::new();
    SAMPLES.get_or_init(|| {
        let samples = std::thread::scope(|scope| {
            let reads: Vec<_> = sample_saves()
                .into_iter()
                .map(|path| scope.spawn(move || read(&path)))
                .collect();
            reads.into_iter().map(|read| read.join().unwrap()).collect()
        });
        assert_ne!(Vec::len(&samples), 0, "no .sav in {TESTDATA}");
        samples
    })
}

fn sample_saves() -> Vec<PathBuf> {
    let mut saves: Vec<PathBuf> = std::fs::read_dir(TESTDATA)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "sav"))
        .collect();
    saves.sort();
    saves
}

fn read(path: &Path) -> Sample {
    let save = archive::read_sav(path).unwrap();
    let version = archive::parse_meta(&save.meta).unwrap().version;
    let mut numbers = version_numbers(&version);
    let version = (numbers.next().unwrap(), numbers.next().unwrap());
    Sample {
        name: path.file_name().unwrap().to_string_lossy().into_owned(),
        version,
        written: paths_written(&save.gamestate),
        gamestate: save.gamestate,
    }
}

/// The listed paths `gamestate` writes, each with the span of every key at it.
fn paths_written(gamestate: &[u8]) -> Written {
    let mut wanted = HashSet::new();
    for KeyPath { path, .. } in KEY_PATHS {
        wanted.insert(*path);
        wanted.extend(path.match_indices('/').map(|(at, _)| &path[..at]));
    }
    let mut written = BTreeMap::new();
    let index = scan::scan(gamestate).unwrap();
    for section in index.sections() {
        if wanted.contains(scan::key_name(gamestate, section).as_ref()) {
            let root = cst::parse_within(
                section.stmt.slice(gamestate),
                section.stmt.start,
                usize::MAX,
            );
            walk(&root.unwrap(), gamestate, "", &wanted, &mut written);
        }
    }
    written
}

fn walk(node: &cst::Node, src: &[u8], within: &str, wanted: &HashSet<&str>, written: &mut Written) {
    for child in node.children() {
        let key = child
            .key
            .map(|key| String::from_utf8_lossy(scan::unquote(key.slice(src))));
        let names = match &key {
            Some(key) if key.bytes().all(|b| b.is_ascii_digit()) => ["#", "*"],
            Some(key) => [key.as_ref(), "*"],
            None => ["[]", "[]"],
        };
        for name in BTreeSet::from(names) {
            let path = match within {
                "" => name.to_owned(),
                _ => format!("{within}/{name}"),
            };
            if wanted.contains(path.as_str()) {
                walk(child, src, &path, wanted, written);
                let keys = written.entry(path).or_default();
                keys.extend(child.key);
            }
        }
    }
}

/// Nobody is playing this game, so it has no `player` to ask of it.
const NOBODY_PLAYS: &str = "4.5-late.sav";

/// The paths `sample` should write and `written` lacks.
fn missing(sample: &Sample, written: &Written) -> Vec<&'static str> {
    KEY_PATHS
        .iter()
        .filter(|row| matches!(row.held.presence, Presence::Always | Presence::Sampled))
        .filter(|row| row.is_of(Some(sample.version)) && !written.contains_key(row.path))
        .map(|row| row.path)
        .filter(|path| !(sample.name == NOBODY_PLAYS && path.split('/').next() == Some("player")))
        .collect()
}

#[test]
fn each_sample_save_writes_every_path_of_its_version() {
    let mut lacking = Vec::new();
    for sample in samples().iter().filter(|s| s.version >= HELD_FROM) {
        for path in missing(sample, &sample.written) {
            lacking.push(format!("{path} is not written by {}", sample.name));
        }
    }
    assert!(
        lacking.is_empty(),
        "the game no longer writes a key here, or a sample save lacks it and its row in \
         KEY_PATHS should say why:\n{}",
        lacking.join("\n")
    );
}

#[test]
fn every_path_is_written_by_the_sample_saves_its_row_says() {
    let mut wrong = Vec::new();
    for row in KEY_PATHS {
        let mut writers = samples()
            .iter()
            .filter(|s| s.written.contains_key(row.path));
        let path = row.path;
        if row.held.presence == Presence::Unsampled {
            wrong.extend(writers.map(|s| format!("{path} is unsampled, yet {} has it", s.name)));
            continue;
        }
        if !writers.clone().any(|s| row.is_of(Some(s.version))) {
            wrong.push(format!("{path} is written by no sample save"));
        }
        let outside = |s: &&Sample| s.version >= HELD_FROM && !row.is_of(Some(s.version));
        if let Some(sample) = writers.find(outside) {
            wrong.push(format!("{path} is written by {} too", sample.name));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_paths_and_the_keys_name_the_same_words() {
    let paths: Vec<&str> = KEY_PATHS.iter().map(|row| row.path).collect();
    let unique: HashSet<&str> = paths.iter().copied().collect();
    assert_eq!(unique.len(), paths.len(), "a path is listed twice");

    let named: HashSet<&str> = paths.iter().flat_map(|path| path.split('/')).collect();
    let unplaced: Vec<_> = ALL.iter().filter(|key| !named.contains(*key)).collect();
    assert!(unplaced.is_empty(), "no path in KEY_PATHS: {unplaced:?}");

    let tables: HashSet<&str> = Table::all().flat_map(|t| t.path().split('/')).collect();
    let known = |word: &&str| {
        [ALL, &SIGNS[..], NAMES]
            .iter()
            .any(|words| words.contains(word))
            || tables.contains(word)
    };
    let unknown: Vec<_> = named.iter().filter(|word| !known(word)).collect();
    assert!(
        unknown.is_empty(),
        "neither a key, nor in the path of a table, nor in NAMES: {unknown:?}"
    );
}

/// The notice looks for the `always` keys of a table only where it looks for the table, and
/// steps into the blocks of an entry by name alone.
#[test]
fn the_notice_can_look_for_every_path_it_should() {
    let ends = KEY_PATHS
        .iter()
        .flat_map(|row| [row.held.from, row.held.until]);
    let versions: BTreeSet<Option<Version>> = ends.collect();
    for row in KEY_PATHS {
        if row.held.presence != Presence::Always {
            continue;
        }
        let path = row.path;
        let (table, key) = path.split_once("/#/").unwrap_or((path, ""));
        let named = |part: &str| part.split('/').all(|word| !SIGNS.contains(&word));
        assert!(
            named(table) && named(key),
            "{path} is out of the notice's reach"
        );
        for version in versions.iter().filter(|version| row.always_in(**version)) {
            assert!(
                KEY_PATHS
                    .iter()
                    .any(|row| row.path == table && row.always_in(*version)),
                "{path} is always in {version:?}, and {table} isn't"
            );
        }
    }
}

/// An older sample can still have a `rare` path that the game no longer writes. When a newer
/// sample comes in, read what this list gains.
#[test]
fn the_rare_paths_the_newest_sample_lacks_are_known() {
    let newest = samples().iter().max_by_key(|sample| sample.version);
    let newest = newest.expect("a sample save");
    let lacking: Vec<&str> = KEY_PATHS
        .iter()
        .filter(|row| row.held.presence == Presence::Rare && row.is_of(Some(newest.version)))
        .map(|row| row.path)
        .filter(|path| !newest.written.contains_key(*path))
        .collect();
    insta::assert_snapshot!(format!("{}\n{}", newest.name, lacking.join("\n")));
}

/// Each of these keys stands in another table too, so looking for the word alone misses it.
#[test]
fn a_key_renamed_in_one_table_is_missed() {
    const RENAMED: [&str; 10] = [
        "army/#/owner",
        "army/#/type",
        "construction/queue_mgr/queues/#/location",
        "leaders/#/location",
        "megastructures/#/planet",
        "megastructures/#/type",
        "planets/planet/#/flags",
        "sectors/#/name",
        "starbase_mgr/starbases/#/type",
        "zones/#/buildings",
    ];
    for sample in samples().iter().filter(|s| s.version >= HELD_FROM) {
        let mut keys: Vec<Span> = RENAMED
            .iter()
            .flat_map(|path| sample.written[*path].iter().copied())
            .collect();
        keys.sort_by_key(|key| key.start);
        let mut gamestate = Vec::with_capacity(sample.gamestate.len() + keys.len());
        let mut copied = 0;
        for key in keys {
            gamestate.extend_from_slice(&sample.gamestate[copied..key.end]);
            gamestate.push(b'2');
            copied = key.end;
        }
        gamestate.extend_from_slice(&sample.gamestate[copied..]);

        let mut lost = missing(sample, &paths_written(&gamestate));
        lost.retain(|path| {
            let (parent, _) = path.rsplit_once('/').expect("a path in a table");
            !RENAMED.iter().any(|renamed| parent.starts_with(renamed))
        });
        assert_eq!(lost, RENAMED, "{}", sample.name);
    }
}
