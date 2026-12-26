//! The reverse reference index: which script names which flag, event target
//! or initializer, which event each on_action fires, and every country a
//! `create_country` defines.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::{fs, io};

use sgf_core::cst::{self, Node};
use sgf_core::projections::galaxy::FlagRef;

use crate::empires::paragons;
use crate::empires::precursor_intros::{IntroError, IntroReplay};
use crate::initializers::Initializers;
use crate::install::layers::{Layout, VANILLA};
use crate::install::scenarios::SCENARIO_DIR;
use crate::install::script::{self, Def, FileLines, LineStarts, ParsedDir, Variables, line_of};
use crate::report::on_every_core;
use crate::scripts::chain::{self, Chain};
use crate::scripts::claims::{self, Claims};
use crate::scripts::scan::{self, Dir, Scan};
use crate::scripts::scope::SAVES_TARGET;
use crate::scripts::view::ScriptRef;
use crate::{Diagnostic, Meter};

/// Which kind of script a reference sits in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteKind {
    Initializer,
    ScriptedEffect,
    Event,
    OnAction,
}

/// One script naming a flag, an event target or an initializer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefSite {
    /// The key the reference was written with, `has_star_flag`.
    pub verb: &'static str,
    /// The definition key, event id or on_action name that owns the line.
    pub owner: String,
    pub kind: SiteKind,
    pub location: ScriptRef,
}

/// A country a `create_country` block defines, and what it can be found by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedCountry {
    pub name_key: String,
    pub country_type: String,
    /// `flag.colors`, the `"null"` placeholders removed.
    pub colors: Vec<String>,
    pub icon: Option<FlagRef>,
    pub background: Option<FlagRef>,
    pub country_flags: Vec<String>,
    pub saves_targets: Vec<String>,
    pub location: ScriptRef,
}

/// A `prescripted_countries` entry, keyed by the initializer it starts in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prescripted {
    pub name_key: String,
    pub colors: Vec<String>,
    pub icon: Option<FlagRef>,
    pub background: Option<FlagRef>,
    pub location: ScriptRef,
}

/// A `common/fallen_empires` entry, keyed by the initializer its home system starts from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FallenEmpire {
    /// `fallen_machine_empire`.
    pub key: String,
    /// The `create_country` name, unless it is `random`.
    pub name_key: Option<String>,
    pub country_type: String,
    /// The first ethic of the country's `ethos`, `ethic_fanatic_materialist`.
    pub ethic: Option<String>,
    pub colors: Vec<String>,
    pub icon: Option<FlagRef>,
    pub background: Option<FlagRef>,
    pub location: ScriptRef,
}

/// Where a depth-0 `event = { … }` block is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventLoc {
    pub file: PathBuf,
    /// Byte offset of the block's `{`, the statement [`ParsedScript::at`] finds.
    pub offset: usize,
    pub line: u32,
    /// The event chain its `event_chain` names it a step of.
    pub chain: Option<String>,
}

/// One script file's bytes and CST, parsed once and shared by everyone who
/// reaches the file.
#[derive(Debug)]
pub struct ParsedScript {
    pub src: Vec<u8>,
    pub root: Node,
}

impl ParsedScript {
    /// The depth-0 statement covering `offset`.
    pub fn at(&self, offset: usize) -> Option<&Node> {
        self.root.children().get(self.place_of(offset)?)
    }

    /// Which depth-0 statement covers `offset`.
    pub(crate) fn place_of(&self, offset: usize) -> Option<usize> {
        let mut statements = self.root.children().iter();
        statements.position(|node| node.span().range().contains(&offset))
    }
}

/// What the scripts do with planet classes: give a planet one's look, or make a planet one.
#[derive(Debug, Default)]
pub(crate) struct ClassUses {
    /// Every class a planet is given the look of.
    pub pictures: HashSet<String>,
    /// What a `set_planet_entity`'s `picture` names, a class or not.
    pub landscapes: HashSet<String>,
    /// Every class a planet is made or turned into, some written with a `$parameter$` in
    /// place of part of the key.
    pub placed: HashSet<String>,
}

impl ClassUses {
    /// Whether a script makes a planet `class`: a value names it, or a value with a
    /// `$parameter$` in it could, each parameter standing for any run of characters. A value
    /// that is all parameter but for `pc_`, such as `pc_$climate$`, could be any class and is
    /// left to the values its callers pass.
    pub(crate) fn places(&self, class: &str) -> bool {
        self.placed.contains(class)
            || self
                .placed
                .iter()
                .filter(|value| value.contains('$'))
                .any(|value| {
                    let literals = literals(value);
                    says_which(&literals) && fits(&literals, class)
                })
    }
}

/// The text of `pattern` between its `$parameter$`s, first to last, the first and last
/// empty where a parameter starts or ends it.
pub(crate) fn literals(pattern: &str) -> Vec<&str> {
    let mut parts: Vec<&str> = pattern.split('$').collect();
    if parts.len().is_multiple_of(2) {
        parts.push("");
    }
    parts.into_iter().step_by(2).collect()
}

/// Whether a pattern's text, `pc_` aside, has a letter or a digit to tell classes apart by.
fn says_which(literals: &[&str]) -> bool {
    let text = literals.concat();
    text.strip_prefix("pc_")
        .unwrap_or(&text)
        .bytes()
        .any(|b| b.is_ascii_alphanumeric())
}

/// Whether `key` is what a pattern of these `literals` reads as once each `$parameter$` in it
/// is filled in.
pub(crate) fn fits(literals: &[&str], key: &str) -> bool {
    let (first, last) = (literals[0], literals[literals.len() - 1]);
    let Some(mut rest) = key
        .strip_prefix(first)
        .and_then(|rest| rest.strip_suffix(last))
    else {
        return false;
    };
    for literal in &literals[1..literals.len() - 1] {
        let Some(at) = rest.find(literal) else {
            return false;
        };
        rest = &rest[at + literal.len()..];
    }
    true
}

#[derive(Debug, Default)]
pub struct ScriptIndex {
    refs: HashMap<String, Vec<RefSite>>,
    global_writes: HashMap<String, Vec<RefSite>>,
    /// Every event a mod layer defines, the base game's own left out.
    mod_events: HashMap<String, Vec<ScriptRef>>,
    fired_by: HashMap<String, Vec<String>>,
    effects: BTreeMap<String, Def>,
    by_country_flag: HashMap<String, CreatedCountry>,
    by_saved_target: HashMap<String, CreatedCountry>,
    prescripted: HashMap<String, Prescripted>,
    fallen_empires: HashMap<String, FallenEmpire>,
    events: HashMap<String, EventLoc>,
    /// The event files a leader is hired in, in the order the game reads them.
    hire_files: Vec<PathBuf>,
    claims: Claims,
    class_uses: ClassUses,
    /// Files parsed on demand, a failed parse remembered as `None`.
    parsed: Mutex<HashMap<PathBuf, Option<Arc<ParsedScript>>>>,
    /// Initializer chains walked on demand, one per initializer key.
    chains: Mutex<HashMap<String, Arc<Chain>>>,
    /// Precursor intros replayed on demand, by the precursor's region flag.
    intros: Mutex<HashMap<String, Result<IntroReplay, IntroError>>>,
    layout: Layout,
}

/// The directories read for their own sake, and whether one's files are parsed here only to
/// say which cannot be: nobody else parses `events` or `common/on_actions` as they load.
pub(crate) const DIRS: [(&str, Dir, SiteKind, bool); 3] = [
    (EFFECTS_DIR, Dir::Effects, SiteKind::ScriptedEffect, false),
    (EVENTS_DIR, Dir::Events, SiteKind::Event, true),
    (ON_ACTIONS_DIR, Dir::OnActions, SiteKind::OnAction, true),
];

pub(crate) const EFFECTS_DIR: &str = "common/scripted_effects";
pub(crate) const EVENTS_DIR: &str = "events";
pub(crate) const ON_ACTIONS_DIR: &str = "common/on_actions";
pub(crate) const PRESCRIPTED_DIR: &str = "prescripted_countries";
pub(crate) const FALLEN_EMPIRES_DIR: &str = "common/fallen_empires";
pub(crate) const GOVERNMENTS_DIR: &str = "common/governments";
pub(crate) const INLINE_SCRIPTS_DIR: &str = "common/inline_scripts";

/// The other directories whose scripts give a planet a class or a class's look, or name a
/// class a species lives on, read for nothing else.
pub(crate) const CLASS_USE_DIRS: [&str; 17] = [
    "common/decisions",
    "common/megastructures",
    "common/buildings",
    INLINE_SCRIPTS_DIR,
    "common/special_projects",
    "common/situations",
    "common/relics",
    "common/terraform",
    "common/archaeological_site_types",
    "common/astral_rifts",
    "common/ascension_perks",
    "common/traditions",
    "common/policies",
    GOVERNMENTS_DIR,
    "common/traits",
    PRESCRIPTED_DIR,
    SCENARIO_DIR,
];

/// How many files are read at once, their bytes held until each is scanned.
const BATCH: usize = 64;

/// What stops the script `bytes` of `file` being parsed.
fn parse_error(file: &Path, bytes: &[u8]) -> Option<Diagnostic> {
    let e = cst::parse_script(bytes, 0).err()?;
    Some(Diagnostic::ParseError {
        file: file.to_path_buf(),
        offset: e.offset,
        reason: e.reason.to_owned(),
    })
}

impl ScriptIndex {
    pub(crate) fn load(
        layout: &Layout,
        initializers: &Initializers,
        globals: &Arc<Variables>,
        diagnostics: &mut Vec<Diagnostic>,
        meter: &mut Meter<'_>,
    ) -> Self {
        let mut index = Self {
            layout: layout.clone(),
            ..Self::default()
        };
        let dirs = DIRS.map(|(rel, dir, kind, report)| (layout.files_in(rel), dir, kind, report));
        let class_files: Vec<PathBuf> = CLASS_USE_DIRS
            .iter()
            .flat_map(|dir| layout.files_in(dir))
            .collect();
        let effect_files = dirs[0].0.clone();
        // A part for each file parsed or scanned, and one for each of the last three reads.
        meter.expect(
            effect_files.len()
                + dirs.iter().map(|(files, ..)| files.len()).sum::<usize>()
                + class_files.len()
                + 3,
        );
        // A mod overriding a vanilla effect is the point of a mod, not a
        // diagnostic; anything else this parse finds still is.
        let mut parsing = Vec::new();
        index.effects = ParsedDir::read(EFFECTS_DIR, effect_files, &mut parsing, meter)
            .into_defs(globals, &mut parsing);
        diagnostics.extend(
            parsing
                .into_iter()
                .filter(|d| !matches!(d, Diagnostic::Override { .. })),
        );
        index.scan_initializers(initializers);
        for (files, dir, kind, report) in dirs {
            for batch in files.chunks(BATCH) {
                let read = on_every_core(batch, |file| {
                    let bytes = fs::read(file)?;
                    let broken = report.then(|| parse_error(file, &bytes)).flatten();
                    Ok((bytes, broken))
                });
                for (file, read) in batch.iter().zip(read) {
                    index.ingest(file, read, dir, kind, diagnostics);
                    meter.tick();
                }
            }
        }
        index.read_prescripted(layout, globals, diagnostics);
        meter.tick();
        index.read_fallen_empires(layout, globals, diagnostics);
        meter.tick();
        for file in class_files {
            index.read_class_uses(file, diagnostics);
            meter.tick();
        }
        let claims = claims::build(&index, layout);
        meter.tick();
        index.claims = claims;
        index
    }

    /// The initializer directory is scanned from the bytes [`Initializers`]
    /// already read and parsed, so its files are opened exactly once.
    fn scan_initializers(&mut self, initializers: &Initializers) {
        for (file, bytes) in initializers.sources() {
            self.record(&file, &bytes, Dir::Initializers, SiteKind::Initializer);
            if contains(&bytes, b"create_country") {
                self.read_countries(&file, &bytes);
            }
        }
    }

    /// Every script in loaded game data that names `token`.
    pub fn references(&self, token: &str) -> &[RefSite] {
        self.refs.get(token).map_or(&[][..], Vec::as_slice)
    }

    /// Every script in loaded game data that sets or removes the global flag `flag`.
    pub fn global_flag_writes(&self, flag: &str) -> &[RefSite] {
        self.global_writes.get(flag).map_or(&[][..], Vec::as_slice)
    }

    /// Where the loaded mods define the event with this id, in the order the game reads the files.
    pub fn mod_event_definitions(&self, id: &str) -> &[ScriptRef] {
        self.mod_events.get(id).map_or(&[][..], Vec::as_slice)
    }

    /// Where the event with this id is written; when two files define it,
    /// the one loaded last, as the game reads them.
    pub fn event(&self, id: &str) -> Option<&EventLoc> {
        self.events.get(id)
    }

    /// The ids of the events that `caller`, an on_action or an event, fires, in id order.
    pub(crate) fn events_fired_by(&self, caller: &str) -> Vec<&str> {
        let mut ids: Vec<&str> = self
            .fired_by
            .iter()
            .filter(|(_, callers)| callers.iter().any(|each| each == caller))
            .map(|(id, _)| id.as_str())
            .collect();
        ids.sort_unstable();
        ids
    }

    /// The event files an option tagged as hiring a leader may be in.
    pub(crate) fn hire_files(&self) -> &[PathBuf] {
        &self.hire_files
    }

    /// The ids of the events that name `chain` as the chain they are a step of, in id order.
    pub fn events_in_chain(&self, chain: &str) -> Vec<&str> {
        let mut ids: Vec<&str> = self
            .events
            .iter()
            .filter(|(_, event)| event.chain.as_deref() == Some(chain))
            .map(|(id, _)| id.as_str())
            .collect();
        ids.sort_unstable();
        ids
    }

    /// `file` read and parsed, at most once per index: a claim walk reaches
    /// the same event file from many systems and shares these bytes.
    pub fn parsed(&self, file: &Path) -> Option<Arc<ParsedScript>> {
        let mut cache = self.parsed.lock().unwrap_or_else(PoisonError::into_inner);
        cache
            .entry(file.to_path_buf())
            .or_insert_with(|| {
                let src = fs::read(file).ok()?;
                let root = cst::parse_script(&src, 0).ok()?;
                Some(Arc::new(ParsedScript { src, root }))
            })
            .clone()
    }

    /// `initializer`'s chain, kept per index: the walk is a pure function of
    /// the key, so two callers racing on one key simply walk it twice, and the
    /// inspector asks for it on every system it opens.
    pub fn chain(&self, initializers: &Initializers, initializer: &str) -> Arc<Chain> {
        if let Some(done) = self
            .chains
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(initializer)
        {
            return done.clone();
        }
        let walked = Arc::new(chain::walk(self, initializers, initializer));
        self.chains
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(initializer.to_owned())
            .or_insert(walked)
            .clone()
    }

    /// What `replay` reads of `precursor`'s intro, kept per index. The replay reads the
    /// variables, dig sites and anomalies too, and a change to any of those reads everything
    /// again, this index included.
    pub(crate) fn intro(
        &self,
        precursor: &str,
        replay: impl FnOnce() -> Result<IntroReplay, IntroError>,
    ) -> Result<IntroReplay, IntroError> {
        let intros = || self.intros.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(done) = intros().get(precursor) {
            return done.clone();
        }
        let read = replay();
        intros().insert(precursor.to_owned(), read.clone());
        read
    }

    /// The systems the game-start events claim before the player's first frame.
    pub fn claims(&self) -> &Claims {
        &self.claims
    }

    /// The on_actions and events that fire `event`, in the order found.
    pub fn callers_of(&self, event: &str) -> &[String] {
        self.fired_by.get(event).map_or(&[][..], Vec::as_slice)
    }

    pub fn effect(&self, key: &str) -> Option<&Def> {
        self.effects.get(key)
    }

    /// Every scripted effect, by key.
    pub(crate) fn effects(&self) -> impl Iterator<Item = &Def> {
        self.effects.values()
    }

    pub fn country_of_flag(&self, flag: &str) -> Option<&CreatedCountry> {
        self.by_country_flag.get(flag)
    }

    pub fn country_of_target(&self, token: &str) -> Option<&CreatedCountry> {
        self.by_saved_target.get(token)
    }

    pub fn prescripted(&self, initializer: &str) -> Option<&Prescripted> {
        self.prescripted.get(initializer)
    }

    pub fn fallen_empire(&self, initializer: &str) -> Option<&FallenEmpire> {
        self.fallen_empires.get(initializer)
    }

    pub fn is_empty(&self) -> bool {
        self.refs.is_empty() && self.effects.is_empty()
    }

    pub(crate) fn class_uses(&self) -> &ClassUses {
        &self.class_uses
    }

    /// A reference to `line` of `file`, named by the layer the file came from.
    pub fn script_ref(&self, file: &Path, line: u32) -> ScriptRef {
        script_ref(&self.layout, file, line)
    }

    /// The reference to a node's first byte, in the file its `Def` came from.
    pub(crate) fn node_ref(&self, def_file: &Path, src: &[u8], node: &Node) -> ScriptRef {
        self.script_ref(def_file, line_of(src, node.span().start))
    }

    /// One file as it was read, with what stops it being parsed.
    fn ingest(
        &mut self,
        file: &Path,
        read: io::Result<(Vec<u8>, Option<Diagnostic>)>,
        dir: Dir,
        kind: SiteKind,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let (bytes, broken) = match read {
            Ok(read) => read,
            Err(e) => {
                diagnostics.push(Diagnostic::Unreadable {
                    file: file.to_path_buf(),
                    reason: e.to_string(),
                });
                return;
            }
        };
        diagnostics.extend(broken);
        self.record(file, &bytes, dir, kind);
        if dir == Dir::Events && contains(&bytes, paragons::HIRE.as_bytes()) {
            self.hire_files.push(file.to_path_buf());
        }
        if contains(&bytes, b"create_country") {
            self.read_countries(file, &bytes);
        }
    }

    fn read_class_uses(&mut self, file: PathBuf, diagnostics: &mut Vec<Diagnostic>) {
        match fs::read(&file) {
            Ok(bytes) => self.add_class_uses(&mut scan::scan(&bytes, Dir::Effects)),
            Err(e) => diagnostics.push(Diagnostic::Unreadable {
                file,
                reason: e.to_string(),
            }),
        }
    }

    fn add_class_uses(&mut self, scanned: &mut Scan) {
        self.class_uses.pictures.extend(scanned.pictures.drain(..));
        self.class_uses
            .landscapes
            .extend(scanned.landscapes.drain(..));
        self.class_uses.placed.extend(scanned.classes.drain(..));
    }

    /// One file's references, event calls and planet class uses.
    fn record(&mut self, file: &Path, bytes: &[u8], dir: Dir, kind: SiteKind) {
        let mut scanned = scan::scan(bytes, dir);
        self.add_class_uses(&mut scanned);
        for hit in scanned.hits {
            let location = script_ref(&self.layout, file, hit.line);
            self.refs.entry(hit.token).or_default().push(RefSite {
                verb: hit.verb,
                owner: hit.owner,
                kind,
                location,
            });
        }
        for write in scanned.global_writes {
            let location = script_ref(&self.layout, file, write.line);
            self.global_writes
                .entry(write.token)
                .or_default()
                .push(RefSite {
                    verb: write.verb,
                    owner: write.owner,
                    kind,
                    location,
                });
        }
        for fired in scanned.fired {
            self.fired_by.entry(fired.event).or_default().push(fired.by);
        }
        for event in scanned.events {
            let location = script_ref(&self.layout, file, event.line);
            if location.layer != VANILLA {
                self.mod_events
                    .entry(event.id.clone())
                    .or_default()
                    .push(location);
            }
            self.events.insert(
                event.id,
                EventLoc {
                    file: file.to_path_buf(),
                    offset: event.offset,
                    line: event.line,
                    chain: event.chain,
                },
            );
        }
    }

    /// The `create_country` blocks of one file. One that does not parse is reported where its
    /// directory is read, and all that is lost here is a territory's name and colours.
    fn read_countries(&mut self, file: &Path, bytes: &[u8]) {
        let Ok(root) = cst::parse_script(bytes, 0) else {
            return;
        };
        let mut blocks = Vec::new();
        created_countries(&root, bytes, &mut blocks);
        let lines = LineStarts::of(bytes);
        for (block, next) in blocks {
            let location = script_ref(&self.layout, file, lines.line_of(block.span().start));
            let Some(mut country) = read_country(block, bytes, location) else {
                continue;
            };
            if let Some(scope) = next.filter(|n| n.key_str(bytes) == Some("last_created_country")) {
                country
                    .country_flags
                    .extend(values_of(scope, "set_country_flag", bytes));
                country.saves_targets.extend(saved_targets(scope, bytes));
            }
            for flag in &country.country_flags {
                self.by_country_flag.insert(flag.clone(), country.clone());
            }
            for target in &country.saves_targets {
                self.by_saved_target.insert(target.clone(), country.clone());
            }
        }
    }

    fn read_prescripted(
        &mut self,
        layout: &Layout,
        globals: &Arc<Variables>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let defs = script::parse_dir(layout, PRESCRIPTED_DIR, globals, diagnostics);
        let mut lines = FileLines::default();
        for def in in_file_order(&layout.files_in(PRESCRIPTED_DIR), &defs) {
            let src = &def.src;
            let Some(initializer) = def.scalar("initializer") else {
                continue;
            };
            let Some(name_key) = def.node.find("name", src).and_then(|name| name.text(src)) else {
                continue;
            };
            let flag = def.node.find("empire_flag", src);
            let location = script_ref(&self.layout, &def.file, lines.line_of(def));
            self.prescripted.insert(
                initializer.to_owned(),
                Prescripted {
                    name_key: name_key.into_owned(),
                    colors: flag.map(|f| colors(f, src)).unwrap_or_default(),
                    icon: flag.and_then(|f| flag_ref(f, "icon", src)),
                    background: flag.and_then(|f| flag_ref(f, "background", src)),
                    location,
                },
            );
        }
    }

    fn read_fallen_empires(
        &mut self,
        layout: &Layout,
        globals: &Arc<Variables>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let defs = script::parse_dir(layout, FALLEN_EMPIRES_DIR, globals, diagnostics);
        let mut lines = FileLines::default();
        for def in in_file_order(&layout.files_in(FALLEN_EMPIRES_DIR), &defs) {
            let src = &def.src;
            let Some(initializer) = def.scalar("initializer") else {
                continue;
            };
            let mut blocks = Vec::new();
            created_countries(&def.node, src, &mut blocks);
            let country = blocks.first().map(|(block, _)| *block);
            let flag = country.and_then(|c| c.find("flag", src));
            let location = script_ref(&self.layout, &def.file, lines.line_of(def));
            self.fallen_empires.insert(
                initializer.to_owned(),
                FallenEmpire {
                    key: def.node.key_str(src).unwrap_or_default().to_owned(),
                    name_key: country
                        .and_then(|c| c.find("name", src)?.text(src))
                        .filter(|name| name != "random")
                        .map(Cow::into_owned),
                    country_type: country
                        .and_then(|c| c.find("type", src)?.scalar_str(src))
                        .unwrap_or("fallen_empire")
                        .to_owned(),
                    ethic: country
                        .and_then(|c| c.find("ethos", src)?.find("ethic", src)?.scalar_str(src))
                        .map(str::to_owned),
                    colors: flag.map(|f| colors(f, src)).unwrap_or_default(),
                    icon: flag.and_then(|f| flag_ref(f, "icon", src)),
                    background: flag.and_then(|f| flag_ref(f, "background", src)),
                    location,
                },
            );
        }
    }
}

/// `defs` in the order the game reads them: by file, then by where each
/// block sits in it, rather than by the key [`script::parse_dir`] maps them on.
fn in_file_order<'d>(files: &[PathBuf], defs: &'d BTreeMap<String, Def>) -> Vec<&'d Def> {
    let rank: HashMap<&Path, usize> = files
        .iter()
        .enumerate()
        .map(|(at, file)| (file.as_path(), at))
        .collect();
    let mut ordered: Vec<&Def> = defs.values().collect();
    ordered.sort_by_key(|def| {
        (
            rank.get(def.file.as_path()).copied().unwrap_or(usize::MAX),
            def.node.span().start,
        )
    });
    ordered
}

/// Every `create_country` block, each with the statement that follows it.
/// A guardian names itself in a `last_created_country` sibling rather than
/// inside the block, so the block alone is not the whole country.
fn created_countries<'n>(node: &'n Node, src: &[u8], out: &mut Vec<(&'n Node, Option<&'n Node>)>) {
    let children = node.children();
    for (at, child) in children.iter().enumerate() {
        if child.key_str(src) == Some("create_country") {
            out.push((child, children.get(at + 1)));
        }
        created_countries(child, src, out);
    }
}

fn read_country(block: &Node, src: &[u8], location: ScriptRef) -> Option<CreatedCountry> {
    let name = block.find("name", src)?;
    let name_key = name
        .text(src)
        .or_else(|| name.find("key", src)?.text(src))?;
    let flag = block.find("flag", src);
    Some(CreatedCountry {
        name_key: name_key.into_owned(),
        country_type: block
            .find("type", src)
            .and_then(|t| t.scalar_str(src))
            .unwrap_or("default")
            .to_owned(),
        colors: flag.map(|f| colors(f, src)).unwrap_or_default(),
        icon: flag.and_then(|f| flag_ref(f, "icon", src)),
        background: flag.and_then(|f| flag_ref(f, "background", src)),
        country_flags: values_of(block, "set_country_flag", src),
        saves_targets: saved_targets(block, src),
        location,
    })
}

fn saved_targets(node: &Node, src: &[u8]) -> Vec<String> {
    SAVES_TARGET
        .iter()
        .flat_map(|key| values_of(node, key, src))
        .collect()
}

fn values_of(node: &Node, key: &str, src: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    script::find_deep(node, key, src, &mut found);
    found
        .into_iter()
        .filter_map(|n| n.scalar_str(src))
        .map(str::to_owned)
        .collect()
}

fn colors(flag: &Node, src: &[u8]) -> Vec<String> {
    script::list_items(flag, "colors", src)
        .into_iter()
        .filter(|c| c != "null")
        .collect()
}

fn flag_ref(flag: &Node, key: &str, src: &[u8]) -> Option<FlagRef> {
    let layer = flag.find(key, src)?;
    Some(FlagRef {
        category: layer.find("category", src)?.scalar_str(src)?.to_owned(),
        file: layer.find("file", src)?.scalar_str(src)?.to_owned(),
    })
}

fn script_ref(layout: &Layout, file: &Path, line: u32) -> ScriptRef {
    let (path, layer) = match layout.layer_of(file) {
        Some((layer, rel)) => (rel, layer.name.as_str()),
        None => (file.to_string_lossy().replace('\\', "/"), "unknown"),
    };
    ScriptRef {
        file: Some(file.display().to_string()),
        display: format!("{path}:{line}"),
        line,
        layer: layer.to_owned(),
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}
