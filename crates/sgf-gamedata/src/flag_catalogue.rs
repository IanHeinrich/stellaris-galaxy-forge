//! Every flag the install and the loaded mods set, test or remove, read from `common/`,
//! `events/` and `map/`: where each is used, by which object, and what a test does there.
//! Nothing about what a flag means is written here; it is all read from the scripts, and the
//! labels from the localisation when a view asks ([`view`]).

pub(crate) mod scan;
pub mod view;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::install::layers::{Layout, VANILLA};
use crate::install::script::{Keeps, Variables};
use crate::report::on_every_core;
use crate::scripts::index::{INLINE_SCRIPTS_DIR, fits, literals};
use crate::scripts::scan::Dir;
use crate::scripts::scope::PLANET_HOLDERS;
use crate::{Meter, PrecursorCivilizations};

/// The folders below a layer root whose scripts are read for flags.
pub(crate) const ROOTS: [&str; 3] = ["common", "events", "map"];
/// How many files are scanned between two ticks of the meter.
const BATCH: usize = 256;
/// The fewest letters a `$parameter$` template keeps besides its parameters to be matched
/// against names: `$A$_$B$` could be any flag.
const TEMPLATE_LETTERS: usize = 4;

/// The holder a flag is set on, named as the save names it; the scripts write a system's as
/// `star`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum FlagLevel {
    Global,
    System,
    Planet,
    Country,
    Leader,
    Species,
    Fleet,
    Ship,
    Pop,
    PopFaction,
}

impl FlagLevel {
    pub const ALL: [Self; 10] = [
        Self::Global,
        Self::System,
        Self::Planet,
        Self::Country,
        Self::Leader,
        Self::Species,
        Self::Fleet,
        Self::Ship,
        Self::Pop,
        Self::PopFaction,
    ];

    /// The word the scripts write between the verb and `_flag`: `star` in `has_star_flag`.
    /// A planet's is `carrier` too.
    pub fn script_word(self) -> &'static str {
        match self {
            Self::Global => "global",
            Self::System => "star",
            Self::Planet => "planet",
            Self::Country => "country",
            Self::Leader => "leader",
            Self::Species => "species",
            Self::Fleet => "fleet",
            Self::Ship => "ship",
            Self::Pop => "pop",
            Self::PopFaction => "pop_faction",
        }
    }

    /// The level the flags of the scripts' `word` are listed at.
    pub fn of_script(word: &str) -> Option<Self> {
        if PLANET_HOLDERS.contains(&word) {
            return Some(Self::Planet);
        }
        Self::ALL
            .into_iter()
            .find(|level| level.script_word() == word)
    }
}

/// What a script does with a flag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FlagAction {
    /// `set_*_flag`, `set_timed_*_flag`, or a name in an initializer's, a planet's or a civic's
    /// `flags = { … }`.
    Set { lasts: Lasts },
    /// `has_*_flag`; `role` is what the block it sits in does with the object.
    Test { role: Option<TestRole> },
    /// `remove_*_flag`.
    Remove,
}

/// How long a set flag stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Lasts {
    /// Until something removes it.
    Permanent,
    /// A `set_timed_*_flag` of a constant length, months taken as 30 days and years as 360.
    Days { days: u32 },
    /// A `set_timed_*_flag` whose length is not a constant.
    Varies,
}

/// What a test does to the object it sits in, by the block that holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum TestRole {
    /// In a `trigger`, `potential`, `allow` or `possible`.
    Allows,
    /// As [`Self::Allows`], under a `NOT` or `NOR`.
    Blocks,
    /// In a `spawn_chance`, `ai_weight`, `weight` or `modifier`.
    Weights,
}

/// A name the scripts build when they run, rather than one flag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FlagTemplate {
    /// `prospected_by@from`: the save writes the base with the scope's id appended.
    Scoped { base: String, scope: String },
    /// A `$parameter$` or `[scope]` the caller fills in.
    Parameter,
    /// An `@variable` no file defines.
    UnresolvedVariable,
}

impl FlagTemplate {
    pub fn of(name: &str) -> Option<Self> {
        if name.contains('$') || name.contains('[') {
            return Some(Self::Parameter);
        }
        if name.starts_with('@') {
            return Some(Self::UnresolvedVariable);
        }
        let (base, scope) = name.split_once('@')?;
        Some(Self::Scoped {
            base: base.to_owned(),
            scope: scope.to_owned(),
        })
    }
}

/// A set of flags the picker offers together, worked out from what the scripts do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FlagGroup {
    /// The system flags `common/precursor_civilizations` names, which galaxy generation sets.
    PrecursorRegions,
    /// System flags the initializers, on_actions or scripted effects test.
    SpawnMarkers,
    /// Flags an event sets.
    SetByEvent,
    /// Flags the playset tests and nothing in it sets.
    OnlyTested,
    /// Flags a mod's files set, test or remove, by the mod's name.
    Mod { name: String },
}

/// A file read, and what its folder says of it.
#[derive(Debug)]
struct SourceFile {
    path: PathBuf,
    /// Into [`FlagCatalogue::layers`].
    layer: usize,
    /// Below the layer root, with forward slashes.
    rel: String,
    dir: Dir,
}

impl SourceFile {
    /// The folder below the layer root: `events`, `common/anomalies`.
    fn folder(&self) -> &str {
        self.rel.rsplit_once('/').map_or("", |(dir, _)| dir)
    }

    /// The directory whose definitions a later one of the same name overrides, by
    /// [`Keeps`]: `events`, or `common/anomalies` for every file below it. `None` where the
    /// game keeps every definition: `map/` and the on_actions, whose events add up.
    fn definitions(&self) -> Option<&str> {
        if self.dir == Dir::OnActions {
            return None;
        }
        let mut parts = self.rel.match_indices('/').map(|(at, _)| at);
        match self.dir {
            Dir::Events => parts.next(),
            _ if self.rel.starts_with("common/") => {
                parts.next();
                parts.next()
            }
            _ => None,
        }
        .map(|end| &self.rel[..end])
    }

    /// An inline script's name, as an `inline_script` calls it.
    fn script_name(&self) -> &str {
        let rel = self.rel.strip_suffix(".txt").unwrap_or(&self.rel);
        rel.strip_prefix(INLINE_SCRIPTS_DIR)
            .and_then(|rest| rest.strip_prefix('/'))
            .unwrap_or(rel)
    }
}

#[derive(Debug)]
struct ScriptObject {
    /// Into [`FlagCatalogue::files`].
    file: usize,
    /// `None` for a whole inline script, named by its file.
    key: Option<String>,
    labels: Vec<String>,
}

#[derive(Debug)]
struct Site {
    /// Into [`FlagCatalogue::objects`].
    object: usize,
    line: u32,
    action: FlagAction,
    option: Option<String>,
    variable: Option<String>,
}

#[derive(Debug, Default)]
struct Flag {
    sites: Vec<Site>,
    /// The `$parameter$` templates of the same level, set somewhere, that can make this name.
    templates: Vec<String>,
    /// `common/precursor_civilizations` names it, so galaxy generation sets it.
    precursor: bool,
}

#[derive(Debug, Default)]
pub struct FlagCatalogue {
    layers: Vec<String>,
    files: Vec<SourceFile>,
    objects: Vec<ScriptObject>,
    flags: BTreeMap<(FlagLevel, String), Flag>,
}

impl FlagCatalogue {
    /// Every winning file of `common/`, `events/` and `map/` read for flags, `@variables`
    /// from `globals`, and the precursors' region flags.
    pub(crate) fn load(
        layout: &Layout,
        globals: &Variables,
        precursors: &PrecursorCivilizations,
        meter: &mut Meter<'_>,
    ) -> Self {
        let mut catalogue = Self {
            layers: layout.layers.iter().map(|l| l.name.clone()).collect(),
            ..Self::default()
        };
        let files: Vec<SourceFile> = ROOTS
            .iter()
            .flat_map(|root| layout.winners_in(root))
            .map(|winner| SourceFile {
                dir: Dir::of(&winner.rel),
                path: winner.path,
                layer: winner.layer,
                rel: winner.rel,
            })
            .collect();
        meter.expect(files.len());
        let mut scans = Vec::with_capacity(files.len());
        for batch in files.chunks(BATCH) {
            // A file no one can read is reported by the loader of its own folder.
            scans.extend(on_every_core(batch, |file| {
                fs::read(&file.path)
                    .ok()
                    .map(|bytes| scan::scan(&bytes, file.dir, globals))
            }));
            for _ in batch {
                meter.tick();
            }
        }
        catalogue.files = files;
        let mut sites = Vec::new();
        for (file, scanned) in scans.into_iter().enumerate() {
            let Some(scanned) = scanned else {
                continue;
            };
            let first = catalogue.objects.len();
            catalogue
                .objects
                .extend(scanned.objects.into_iter().map(|object| ScriptObject {
                    file,
                    key: object.key,
                    labels: object.labels,
                }));
            sites.extend(scanned.sites.into_iter().map(|site| (first, site)));
        }
        let overridden = catalogue.overridden();
        for (first, site) in sites {
            let object = first + site.object;
            if overridden.contains(&object) {
                continue;
            }
            catalogue
                .flags
                .entry((site.level, site.name))
                .or_default()
                .sites
                .push(Site {
                    object,
                    line: site.line,
                    action: site.action,
                    option: site.option,
                    variable: site.variable,
                });
        }
        for def in precursors.iter() {
            catalogue
                .flags
                .entry((FlagLevel::System, def.key.clone()))
                .or_default()
                .precursor = true;
        }
        catalogue.match_templates();
        catalogue
    }

    /// The objects a definition of the same name in a later file replaces, or an earlier one
    /// keeps out, as [`Keeps`] has it for their directory.
    fn overridden(&self) -> HashSet<usize> {
        let mut by_name: HashMap<(&str, &str), Vec<usize>> = HashMap::new();
        for (at, object) in self.objects.iter().enumerate() {
            let file = &self.files[object.file];
            if let (Some(dir), Some(key)) = (file.definitions(), object.key.as_deref()) {
                by_name.entry((dir, key)).or_default().push(at);
            }
        }
        let mut lost = HashSet::new();
        for ((dir, _), copies) in by_name {
            let kept = match Keeps::of(dir) {
                Keeps::First => copies[0],
                Keeps::Last => copies[copies.len() - 1],
            };
            lost.extend(copies.into_iter().filter(|at| *at != kept));
        }
        lost
    }

    /// Links each name to the `$parameter$` templates set at its level that can make it.
    fn match_templates(&mut self) {
        let mut templates: BTreeMap<FlagLevel, Vec<(String, Vec<String>)>> = BTreeMap::new();
        for ((level, name), flag) in &self.flags {
            let parts = literals(name);
            let lettered = parts.concat().len() >= TEMPLATE_LETTERS;
            if name.contains('$') && lettered && flag.sites.iter().any(Site::sets) {
                let parts = parts.into_iter().map(str::to_owned).collect();
                templates
                    .entry(*level)
                    .or_default()
                    .push((name.clone(), parts));
            }
        }
        for ((level, name), flag) in &mut self.flags {
            if FlagTemplate::of(name).is_some() {
                continue;
            }
            flag.templates = templates
                .get(level)
                .into_iter()
                .flatten()
                .filter(|(_, parts)| {
                    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
                    fits(&parts, name)
                })
                .map(|(template, _)| template.clone())
                .collect();
        }
    }

    pub fn len(&self) -> usize {
        self.flags.len()
    }

    pub fn is_empty(&self) -> bool {
        self.flags.is_empty()
    }

    /// How many names the catalogue holds at `level`.
    pub fn count(&self, level: FlagLevel) -> usize {
        self.at(level).count()
    }

    pub fn contains(&self, level: FlagLevel, name: &str) -> bool {
        self.flags.contains_key(&(level, name.to_owned()))
    }

    /// Whether anything in the playset sets the flag: a script, a template that can make the
    /// name, or galaxy generation for a precursor's region. `None` for a name not held.
    pub fn is_set(&self, level: FlagLevel, name: &str) -> Option<bool> {
        self.get(level, name).map(Flag::is_set)
    }

    /// The groups that hold a flag of `level`, each with how many, in the order the picker
    /// shows them: precursor regions, spawn markers, set by an event, only tested, then one
    /// for each mod in load order.
    pub fn groups(&self, level: FlagLevel) -> Vec<(FlagGroup, usize)> {
        let fixed = [
            FlagGroup::PrecursorRegions,
            FlagGroup::SpawnMarkers,
            FlagGroup::SetByEvent,
            FlagGroup::OnlyTested,
        ];
        let mods = self
            .layers
            .iter()
            .filter(|name| *name != VANILLA)
            .map(|name| FlagGroup::Mod { name: name.clone() });
        fixed
            .into_iter()
            .chain(mods)
            .map(|group| {
                let count = self.in_group(level, &group).len();
                (group, count)
            })
            .filter(|(_, count)| *count > 0)
            .collect()
    }

    /// The names of `level` in `group`, in name order.
    pub fn names_in(&self, level: FlagLevel, group: &FlagGroup) -> Vec<&str> {
        self.in_group(level, group)
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    }

    fn get(&self, level: FlagLevel, name: &str) -> Option<&Flag> {
        self.flags.get(&(level, name.to_owned()))
    }

    fn at(&self, level: FlagLevel) -> impl Iterator<Item = (&str, &Flag)> {
        self.flags
            .range((level, String::new())..)
            .take_while(move |((at, _), _)| *at == level)
            .map(|((_, name), flag)| (name.as_str(), flag))
    }

    fn in_group(&self, level: FlagLevel, group: &FlagGroup) -> Vec<(&str, &Flag)> {
        self.at(level)
            .filter(|(_, flag)| self.holds(level, flag, group))
            .collect()
    }

    fn holds(&self, level: FlagLevel, flag: &Flag, group: &FlagGroup) -> bool {
        let dir = |site: &Site| self.file_of(site).dir;
        match group {
            FlagGroup::PrecursorRegions => flag.precursor,
            FlagGroup::SpawnMarkers => {
                level == FlagLevel::System
                    && flag.sites.iter().any(|site| {
                        site.tests()
                            && matches!(
                                dir(site),
                                Dir::Initializers | Dir::OnActions | Dir::Effects
                            )
                    })
            }
            FlagGroup::SetByEvent => flag
                .sites
                .iter()
                .any(|site| site.sets() && dir(site) == Dir::Events),
            FlagGroup::OnlyTested => !flag.is_set() && flag.sites.iter().any(Site::tests),
            FlagGroup::Mod { name } => flag
                .sites
                .iter()
                .any(|site| self.layers[self.file_of(site).layer] == *name),
        }
    }

    fn file_of(&self, site: &Site) -> &SourceFile {
        &self.files[self.objects[site.object].file]
    }
}

impl Flag {
    fn is_set(&self) -> bool {
        self.precursor || !self.templates.is_empty() || self.sites.iter().any(Site::sets)
    }
}

impl Site {
    fn sets(&self) -> bool {
        matches!(self.action, FlagAction::Set { .. })
    }

    fn tests(&self) -> bool {
        matches!(self.action, FlagAction::Test { .. })
    }
}
