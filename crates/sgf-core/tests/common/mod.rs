//! Shared sample-save scaffolding for sgf-core's integration tests.
#![allow(dead_code)]

pub mod batch;
pub mod brush;
pub mod clouds;
pub mod damage;
pub mod diff;
pub mod edit;
pub mod examples;
pub mod export;
pub mod fixture;
pub mod gone;
pub mod kept;
pub mod leftovers;
pub mod line_diff;
pub mod paint;
pub mod references;
pub mod spec;
pub mod written;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};
use std::time::SystemTime;

use sgf_core::archive::{self, MetaFlag};
use sgf_core::document::Document;
use sgf_core::entity::{EntityAddr, EntityKind, get_entity_source};
use sgf_core::format::save::details::{HeuristicResolver, RawPlanet};
use sgf_core::ops::{NewLeader, NewParagon, Op, OpError};
use sgf_core::projections::galaxy::{CountryNode, GalaxyGraph};
use sgf_core::projections::name::NameTemplate;
use sgf_core::session::{OpResult, Session};
use sgf_core::validate::{Issue, IssueCode};
use sgf_core::views::details::WormholeSummary;
use sgf_core::views::leader_roster::{NewSpecies, ParagonSpecies};
use sgf_core::views::{DocumentKind, OrbitPlacement};

pub const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.4-early.sav");
/// A Stellaris 4.5.0 save on its first day, whose player empire set independent map colours.
pub const SAMPLE_4_5: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/4.5-day-one.sav"
);
/// A Stellaris 4.6.0 save on its first day, whose planets list their megastructures.
pub const SAMPLE_4_6: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/4.6-day-one.sav"
);
/// Two late games, far larger than the rest: 4.5.0 in 2420 and 4.6.2 in 2300. Neither is
/// cached, so open one only in a test about the whole save.
pub const SAMPLE_4_5_LATE: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.5-late.sav");
pub const SAMPLE_4_6_LATE: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.6-late.sav");
/// A Stellaris 3.4.5 save, which writes each block's opening brace on its key's line.
pub const SAMPLE_3_4: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/3.4.sav");

/// The centre of the first nebula (Phantom Streak Miasma), which lists 108 first.
pub const NEBULA_0_CENTRE: (f64, f64) = (66.15, -136.85);

/// A clear patch of sky between Demon's Eye and the Weeping Ghost: a radius of 40 there
/// reaches four systems, one of which Demon's Eye lists today.
pub const NEW_NEBULA: (f64, f64, f64) = (-57.5, -305.0, 40.0);

/// Each sample save read and indexed once per test binary, for its opener to clone.
static SAMPLE_DOCUMENT: OnceLock<Document> = OnceLock::new();
static SAMPLE_4_5_DOCUMENT: OnceLock<Document> = OnceLock::new();
static SAMPLE_4_6_DOCUMENT: OnceLock<Document> = OnceLock::new();
static SAMPLE_3_4_DOCUMENT: OnceLock<Document> = OnceLock::new();

/// Every cached sample with its path, for [`issues_at_open`] to recognise.
static CACHED: [(&OnceLock<Document>, &str); 4] = [
    (&SAMPLE_DOCUMENT, SAMPLE),
    (&SAMPLE_4_5_DOCUMENT, SAMPLE_4_5),
    (&SAMPLE_4_6_DOCUMENT, SAMPLE_4_6),
    (&SAMPLE_3_4_DOCUMENT, SAMPLE_3_4),
];

fn cached(cache: &'static OnceLock<Document>, path: &str) -> &'static Document {
    cache.get_or_init(|| Document::load(path).unwrap_or_else(|e| panic!("load {path}: {e}")))
}

/// The 4.4 sample's document as the cache holds it.
pub fn load() -> Document {
    cached(&SAMPLE_DOCUMENT, SAMPLE).clone()
}

pub fn load_4_5() -> Document {
    cached(&SAMPLE_4_5_DOCUMENT, SAMPLE_4_5).clone()
}

pub fn load_4_6() -> Document {
    cached(&SAMPLE_4_6_DOCUMENT, SAMPLE_4_6).clone()
}

pub fn load_3_4() -> Document {
    cached(&SAMPLE_3_4_DOCUMENT, SAMPLE_3_4).clone()
}

/// The slot of `cache` among [`CACHED`].
fn slot(cache: &'static OnceLock<Document>) -> usize {
    CACHED
        .iter()
        .position(|(sample, _)| std::ptr::eq(*sample, cache))
        .expect("a cached sample")
}

/// A copy of the session the sample opens to, which each binary builds once.
fn open_cached(cache: &'static OnceLock<Document>, path: &str) -> Session {
    static OPENED: [OnceLock<Mutex<Session>>; CACHED.len()] =
        [const { OnceLock::new() }; CACHED.len()];
    let session = OPENED[slot(cache)].get_or_init(|| {
        let doc = cached(cache, path).clone();
        let session = Session::from_document(Some(PathBuf::from(path)), doc)
            .unwrap_or_else(|e| panic!("open {path}: {e}"));
        Mutex::new(session)
    });
    session
        .lock()
        .unwrap_or_else(|held| held.into_inner())
        .clone()
}

pub fn open() -> Session {
    open_cached(&SAMPLE_DOCUMENT, SAMPLE)
}

pub fn open_4_5() -> Session {
    open_cached(&SAMPLE_4_5_DOCUMENT, SAMPLE_4_5)
}

pub fn open_4_6() -> Session {
    open_cached(&SAMPLE_4_6_DOCUMENT, SAMPLE_4_6)
}

pub fn open_3_4() -> Session {
    open_cached(&SAMPLE_3_4_DOCUMENT, SAMPLE_3_4)
}

/// A session on a copy of the 4.4 sample in `dir`, opened from that copy.
pub fn open_copy(dir: &Path) -> (Session, PathBuf) {
    let path = dir.join("4.4-early.sav");
    std::fs::copy(SAMPLE, &path).expect("copy the sample");
    (Session::open(&path).expect("open the copy"), path)
}

/// The names of the files in `dir` that start with `prefix`.
pub fn files_in(dir: &Path, prefix: &str) -> BTreeSet<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(prefix))
        .collect()
}

/// Every file in `dir`: its bytes and when it was last written.
pub fn contents(dir: &Path) -> BTreeMap<String, (Vec<u8>, SystemTime)> {
    files_in(dir, "")
        .into_iter()
        .map(|name| {
            let path = dir.join(&name);
            let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
            (name, (std::fs::read(&path).unwrap(), modified))
        })
        .collect()
}

pub fn current(session: &Session) -> Vec<u8> {
    session.doc().pieces().collect::<Vec<_>>().concat()
}

/// Whether the session's current bytes are `bytes`, read in place: a sample is too large to
/// copy for every comparison.
pub fn holds(session: &Session, bytes: &[u8]) -> bool {
    let mut rest = bytes;
    for piece in session.doc().pieces() {
        match rest.strip_prefix(piece) {
            Some(after) => rest = after,
            None => return false,
        }
    }
    rest.is_empty()
}

/// The session's current bytes as text, for a scenario.
pub fn text(session: &Session) -> String {
    String::from_utf8(current(session)).expect("utf-8")
}

/// The projection the session's current bytes would build, with no file involved.
pub fn reprojected(session: &Session) -> GalaxyGraph {
    let doc = Document::from_bytes(current(session), session.doc().meta().to_vec())
        .expect("index the current bytes");
    GalaxyGraph::build(&doc).expect("project the current bytes")
}

/// The issues the session's document raised as it was opened.
pub fn issues_at_open(session: &Session) -> Vec<Issue> {
    static SAMPLE_ISSUES: [OnceLock<Vec<Issue>>; 4] = [const { OnceLock::new() }; 4];
    let original = session.doc().original();
    for ((cache, path), issues) in CACHED.into_iter().zip(&SAMPLE_ISSUES) {
        if cache
            .get()
            .is_some_and(|sample| std::ptr::eq(sample.original(), original))
        {
            return issues
                .get_or_init(|| galaxy_issues(&open_cached(cache, path)))
                .clone();
        }
    }
    let doc = match session.kind() {
        DocumentKind::Save => {
            Document::from_bytes(original.to_vec(), session.doc().meta().to_vec())
        }
        DocumentKind::Scenario => Document::from_scenario_bytes(original.to_vec()),
    };
    let opened = Session::from_document(None, doc.expect("index the original bytes"))
        .expect("project the original bytes");
    galaxy_issues(&opened)
}

/// The issues `session` finds in its galaxy, leaving out what the document says of itself,
/// which every op's report lists.
fn galaxy_issues(session: &Session) -> Vec<Issue> {
    let mut issues = session.validate();
    issues.retain(|issue| issue.code != IssueCode::CoordinateTransform);
    issues
}

/// The 4.4 sample with `edit` applied to its gamestate: see [`open_edited_sample`].
pub fn open_edited(edit: impl FnOnce(&mut String)) -> Session {
    open_edited_sample(SAMPLE, |gamestate, _| edit(gamestate))
}

/// The sample save at `path` with `edit` applied to its gamestate and its meta, as a
/// session with no path: the way to reach a galaxy the committed saves do not hold.
pub fn open_edited_sample(path: &str, edit: impl FnOnce(&mut String, &mut String)) -> Session {
    let (cache, _) = CACHED
        .into_iter()
        .find(|(_, cached)| *cached == path)
        .unwrap_or_else(|| panic!("{path} is no sample save"));
    let sample = cached(cache, path);
    let mut gamestate = String::from_utf8(sample.original().to_vec()).expect("utf-8");
    let mut meta = String::from_utf8(sample.meta().to_vec()).expect("utf-8");
    edit(&mut gamestate, &mut meta);
    from_text(gamestate, meta.into_bytes())
}

/// A save holding `gamestate` and `meta`, as a session with no path.
pub fn from_text(gamestate: String, meta: Vec<u8>) -> Session {
    let doc = Document::from_bytes(gamestate.into_bytes(), meta).expect("index the edited save");
    Session::from_document(None, doc).expect("project the edited save")
}

/// The 4.4 sample with its details projection built, shared by the tests that only read
/// it.
pub fn warmed() -> MutexGuard<'static, Session> {
    static WARMED: LazyLock<Mutex<Session>> = LazyLock::new(|| {
        let mut session = open();
        session.warm_details().expect("build details");
        Mutex::new(session)
    });
    WARMED.lock().unwrap_or_else(|held| held.into_inner())
}

/// `session` with its details built. A sample as it opened, with nothing applied or undone, is
/// swapped for a copy of that sample warmed once per binary.
pub fn warm(mut session: Session) -> Session {
    static WARM: [OnceLock<Mutex<Session>>; 4] = [const { OnceLock::new() }; 4];
    let original = session.doc().original();
    let sample = CACHED.into_iter().find(|(cache, _)| {
        cache
            .get()
            .is_some_and(|sample| std::ptr::eq(sample.original(), original))
    });
    match sample {
        Some((cache, path))
            if session.history().undo.is_empty()
                && session.history().redo.is_empty()
                && !session.is_dirty() =>
        {
            let warmed = WARM[slot(cache)].get_or_init(|| {
                let mut session = open_cached(cache, path);
                session.warm_details().expect("build details");
                Mutex::new(session)
            });
            warmed
                .lock()
                .unwrap_or_else(|held| held.into_inner())
                .clone()
        }
        _ => {
            session.warm_details().expect("build details");
            session
        }
    }
}

/// The session's findings, each as its code, systems and message.
pub fn findings(session: &Session) -> BTreeSet<(IssueCode, Vec<u32>, String)> {
    session
        .validate()
        .into_iter()
        .map(|issue| (issue.code, issue.systems, issue.message.to_string()))
        .collect()
}

/// A refusal case: what is refused, and whether an error is the refusal it should meet.
pub type Refused<T> = (T, fn(&OpError) -> bool);

/// The issues of `code`.
pub fn coded(issues: &[Issue], code: IssueCode) -> Vec<&Issue> {
    issues.iter().filter(|issue| issue.code == code).collect()
}

/// The message of the one issue of `code`.
#[track_caller]
pub fn only_message(issues: &[Issue], code: IssueCode) -> String {
    match coded(issues, code)[..] {
        [issue] => issue.message.to_string(),
        ref found => panic!("one {code} issue, found {found:?}"),
    }
}

/// The bodies the details list for system `id`, star first.
pub fn planets(session: &Session, id: u32) -> Vec<RawPlanet> {
    let details = session.details().expect("details");
    let system = details
        .raw(id)
        .unwrap_or_else(|| panic!("system {id}'s details"));
    system.planets.clone()
}

/// How many entries of the name database's `list` block hold `name`.
pub fn pooled(session: &Session, list: &str, name: &str) -> usize {
    let text = text(session);
    let start = text
        .find(&format!("\n\t{list}=\n"))
        .unwrap_or_else(|| panic!("the {list} pool"));
    let end = start + text[start..].find("\t}\n").expect("the pool's end");
    text[start..end]
        .matches(&format!("\t\t\"{name}\"\n"))
        .count()
}

/// The wormholes the details read in system `system`.
pub fn wormholes(session: &Session, system: u32) -> Vec<WormholeSummary> {
    let details = session.details().expect("details");
    details
        .resolve(system, &HeuristicResolver, false)
        .expect("the system's details")
        .wormholes
}

/// A natural wormhole, as the details read it.
pub fn wormhole(id: u32, bypass: u32, partner: u32, x: f64, y: f64) -> WormholeSummary {
    WormholeSummary {
        id,
        bypass,
        kind: "wormhole".to_owned(),
        partner: Some(partner),
        x,
        y,
    }
}

/// `read` finds `expected` in the session's countries, in a reload of its bytes and in the
/// app's delta; then undo writes back the gamestate and `meta` as
/// they were opened. Returns `meta` as the op left it.
#[track_caller]
pub fn assert_country_edit<T: PartialEq + Debug>(
    mut session: Session,
    result: OpResult,
    read: impl Fn(&[CountryNode]) -> T,
    expected: &T,
    label: &str,
) -> Vec<u8> {
    assert_eq!(&read(&session.graph().countries), expected, "{label}");
    assert_eq!(
        &read(&reprojected(&session).countries),
        expected,
        "{label}: reload"
    );
    let edit = session.edit_result(result.clone());
    assert_eq!(
        &read(&edit.delta.countries),
        expected,
        "{label}: reaches the app"
    );
    let edited_meta = session.doc().meta().to_vec();
    session.undo().expect("undo").expect("an edit");
    assert!(holds(&session, session.doc().original()), "{label}: undo");
    assert_eq!(
        session.doc().meta(),
        session.doc().original_meta(),
        "{label}: undo puts meta back"
    );
    edited_meta
}

/// The orbit and angle `body` stands at about `around`, or about the centre of `system`.
pub fn orbit_of(session: &Session, system: u32, body: u32, around: Option<u32>) -> OrbitPlacement {
    let planets = planets(session, system);
    let at = |id: u32| {
        let planet = planets.iter().find(|p| p.id == id).expect("a planet");
        planet.at.expect("a point")
    };
    let (x, y) = at(body);
    let (cx, cy) = around.map_or((0.0, 0.0), at);
    OrbitPlacement {
        radius: (x - cx).hypot(y - cy),
        angle: (y - cy).atan2(x - cx).to_degrees(),
    }
}

/// The whole sample gamestate, decompressed straight from the archive.
pub fn gamestate() -> Vec<u8> {
    archive::read_sav(SAMPLE)
        .unwrap_or_else(|e| panic!("{e}; is git-lfs installed and pulled?"))
        .gamestate
}

/// `insta::assert_snapshot!`, with each test file's snapshots under a folder named after it.
#[track_caller]
pub fn snapshot(name: &str, value: &str) {
    let caller = std::panic::Location::caller().file();
    let file = Path::new(caller)
        .file_stem()
        .expect("a test file")
        .to_string_lossy();
    let path = format!("../snapshots/{file}");
    insta::with_settings!({snapshot_path => path, prepend_module_to_snapshot => false}, {
        insta::assert_snapshot!(name, value);
    });
}

/// The first `n` points, row by row, of a lattice `gap` apart that lie inside the galaxy and
/// at least `gap` from every system the session holds.
pub fn free_spots(session: &Session, n: usize, gap: f64) -> Vec<(f64, f64)> {
    let graph = session.graph();
    let radius = graph.galaxy_radius;
    let steps = (radius / gap).floor() as i32;
    let lattice = (-steps..=steps).flat_map(|row| {
        (-steps..=steps).map(move |col| (f64::from(col) * gap, f64::from(row) * gap))
    });
    let spots: Vec<(f64, f64)> = lattice
        .filter(|&(x, y)| {
            x.hypot(y) <= radius
                && graph
                    .systems
                    .values()
                    .all(|s| (s.x - x).hypot(s.y - y) >= gap)
        })
        .take(n)
        .collect();
    assert_eq!(spots.len(), n, "{n} free spots {gap} apart");
    spots
}

/// The ids of the bodies the details list for system `id`, star first.
pub fn planet_ids(session: &Session, id: u32) -> Vec<u32> {
    planets(session, id).iter().map(|p| p.id).collect()
}

/// The names the name database's `list` block holds, in file order.
pub fn pool_names(session: &Session, list: &str) -> Vec<String> {
    let text = text(session);
    let start = text
        .find(&format!("\n\t{list}=\n\t{{\n"))
        .unwrap_or_else(|| panic!("the {list} pool"));
    let end = start + text[start..].find("\t}\n").expect("the pool's end");
    text[start..end]
        .lines()
        .filter_map(|line| line.strip_prefix("\t\t\"")?.strip_suffix('"'))
        .map(str::to_owned)
        .collect()
}

/// The country `id` among `countries`.
#[track_caller]
pub fn country(countries: &[CountryNode], id: u32) -> &CountryNode {
    countries
        .iter()
        .find(|c| c.id == id)
        .unwrap_or_else(|| panic!("country {id}"))
}

/// `names` as owned strings, to compare with a country's colours.
pub fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&n| n.to_owned()).collect()
}

/// The flag `meta` holds.
#[track_caller]
pub fn meta_flag(meta: &[u8]) -> MetaFlag {
    archive::parse_meta(meta)
        .expect("read meta")
        .flag
        .expect("a flag in meta")
}

/// The current text of entity `id` of `kind`, as the Source tab shows it.
#[track_caller]
pub fn entity_text(session: &Session, kind: EntityKind, id: u32) -> String {
    get_entity_source(session.doc(), EntityAddr::new(kind, id))
        .unwrap_or_else(|e| panic!("{kind:?} {id}: {e}"))
        .text
}

/// Apply each op of `refusals` to `session`, which refuses it with exactly its message.
/// Nothing is written: the bytes, the history and the dirty flag stand as they did.
#[track_caller]
pub fn assert_refusals<'a>(
    session: &mut Session,
    refusals: impl IntoIterator<Item = (Op, &'a str)>,
) {
    let bytes = current(session);
    let done = session.history().undo.len();
    let dirty = session.is_dirty();
    for (op, message) in refusals {
        let error = session.apply(op).expect_err(message);
        assert_eq!(error.to_string(), message);
    }
    assert_eq!(current(session), bytes, "a refusal wrote bytes");
    assert_eq!(session.history().undo.len(), done, "a refusal made history");
    assert_eq!(session.is_dirty(), dirty, "a refusal dirtied the session");
}

/// `session` saved to a file and opened again from it.
#[track_caller]
pub fn reopened(session: &mut Session) -> Session {
    let dir = tempfile::tempdir().expect("a temp dir");
    let extension = match session.kind() {
        DocumentKind::Save => "sav",
        DocumentKind::Scenario => "txt",
    };
    let path = dir.path().join(format!("reopened.{extension}"));
    session.save_as(&path).expect("save");
    Session::open(&path).expect("reopen")
}

/// What [`field_step`] read of a field, and what the op returned.
pub struct FieldStep<T> {
    pub result: OpResult,
    pub before: T,
    pub after: T,
}

/// Round-trip and snapshot `op` on `session`, and read a field of the session before it, after
/// it, undone and redone: undo puts the field and the bytes back, redo the new field. Leaves
/// the op applied.
#[track_caller]
pub fn field_step<T: PartialEq + std::fmt::Debug>(
    session: &mut Session,
    name: &str,
    op: Op,
    read: impl Fn(&Session) -> T,
) -> FieldStep<T> {
    let before = read(session);
    let bytes = current(session);
    let result = diff::snapshot_step(session, name, op);
    let after = read(session);
    session.undo().expect("undo").expect("something to undo");
    assert_eq!(current(session), bytes, "{name}: undo");
    assert_eq!(read(session), before, "{name}: undone");
    session.redo().expect("redo").expect("something to redo");
    assert_eq!(read(session), after, "{name}: redone");
    FieldStep {
        result,
        before,
        after,
    }
}

/// Baron Vyctor Jariden as the game's scripts make him.
pub fn jariden() -> NewParagon {
    let text = |value: &str| Some(value.to_owned());
    let list = |keys: &[&str]| keys.iter().map(|&key| key.to_owned()).collect();
    NewParagon {
        class: "commander".to_owned(),
        tier: "leader_tier_renowned".to_owned(),
        portrait: "par_renown_01".to_owned(),
        name: NameTemplate {
            key: "NAME_militarist1".to_owned(),
            ..NameTemplate::default()
        },
        age: 45,
        level: 4,
        gender: text("male"),
        traits: list(&[
            "subclass_commander_councilor",
            "leader_trait_military_overseer",
            "leader_trait_fleet_organizer",
            "leader_trait_artillerist",
            "leader_trait_melancholic",
        ]),
        ethic: text("ethic_militarist"),
        species: ParagonSpecies::New(NewSpecies {
            class: "AQUATIC".to_owned(),
            name_list: text("AQUATIC2"),
            traits: list(&["trait_enduring", "trait_pc_arctic_preference"]),
        }),
        custom_description: text("militarist1"),
        custom_catch_phrase: text("militarist1_catch_phrase"),
        immortal: false,
        event_leader: false,
        hide_age: false,
        flags: list(&["renowned_militarist1"]),
        event_target: text("renowned_militarist1"),
        global_flags: list(&["militarist_leader_1"]),
        country_flags: Vec::new(),
        variables: Vec::new(),
        capital_deposits: Vec::new(),
        events: Vec::new(),
    }
}

/// The species made for `paragon`.
pub fn made_for(paragon: &mut NewParagon) -> &mut NewSpecies {
    match &mut paragon.species {
        ParagonSpecies::New(species) => species,
        ParagonSpecies::Held { .. } => panic!("a species of the save"),
    }
}

/// A level 1 scientist of species `species` with a typed name and nothing optional.
pub fn new_leader(species: u32) -> NewLeader {
    NewLeader {
        class: "scientist".to_owned(),
        species,
        portrait: "human".to_owned(),
        name: NameTemplate {
            key: "Ada Lovelace".to_owned(),
            literal: true,
            variables: Vec::new(),
        },
        age: 30,
        level: 1,
        ..NewLeader::default()
    }
}
