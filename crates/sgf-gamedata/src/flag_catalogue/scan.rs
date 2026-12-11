//! One pass over a script file's bytes for every flag it sets, tests or removes, with the
//! object that holds each and the block a test sits in, walked by [`crate::scripts::scan::walk`].

use std::collections::HashMap;

use crate::condition;
use crate::install::script::Variables;
use crate::scripts::scan::{Dir, Top, Visit, walk};

use super::{FlagAction, FlagLevel, Lasts, TestRole};

/// A top-level block that holds a flag, or the whole file where [`Dir::whole_file`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RawObject {
    /// The name [`Top::name`] gives it; `None` for a whole file.
    pub key: Option<String>,
    /// Its `title` and `name`, in that order: the localisation keys it can be named by.
    pub labels: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RawSite {
    /// Into [`FileScan::objects`].
    pub object: usize,
    pub level: FlagLevel,
    /// The name, an `@variable` replaced by its value.
    pub name: String,
    /// The `@variable` the name was written as.
    pub variable: Option<String>,
    pub line: u32,
    pub action: FlagAction,
    /// The localisation key of the event option the site sits in.
    pub option: Option<String>,
}

#[derive(Debug, Default)]
pub(crate) struct FileScan {
    pub objects: Vec<RawObject>,
    pub sites: Vec<RawSite>,
}

pub(crate) fn scan(src: &[u8], dir: Dir, globals: &Variables) -> FileScan {
    let src = src.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(src);
    let mut flags = Flags::new(dir);
    walk(src, dir, &mut flags);
    flags.finish(globals)
}

/// Blocks whose `flags = { … }` names planet flags.
const PLANET_BLOCKS: [&str; 3] = ["planet", "moon", "spawn_planet"];

/// A block whose conditions pick what an effect or a count runs on, or which branch of an
/// `if` a trigger takes, rather than whether the object can happen.
const PICKS: &str = "limit";

/// Whether a test in a block of this key allows or weighs the object.
fn role_of(key: &str) -> Option<TestRole> {
    match key {
        "trigger" | "potential" | "allow" | "possible" => Some(TestRole::Allows),
        "spawn_chance" | "ai_weight" | "weight" | "modifier" => Some(TestRole::Weights),
        _ => None,
    }
}

/// The role of a test inside `frames`, innermost last: the nearest block that allows or
/// weighs, an allowing one turned to blocking by an odd number of negating connectives
/// between. A test in a `limit` first has none.
fn role(frames: &[Option<&str>]) -> Option<TestRole> {
    let mut negated = false;
    for key in frames.iter().rev().flatten() {
        if *key == PICKS {
            return None;
        }
        match role_of(key) {
            Some(TestRole::Allows) if negated => return Some(TestRole::Blocks),
            Some(role) => return Some(role),
            None if condition::negates(key) => negated = !negated,
            None => {}
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verb {
    Set,
    SetTimed,
    Has,
    Remove,
}

/// `set_timed_star_flag` as what it does and the level it does it at.
fn verb(key: &str) -> Option<(Verb, FlagLevel)> {
    let rest = key.strip_suffix("_flag")?;
    let (verb, level) = if let Some(level) = rest.strip_prefix("set_timed_") {
        (Verb::SetTimed, level)
    } else if let Some(level) = rest.strip_prefix("set_") {
        (Verb::Set, level)
    } else if let Some(level) = rest.strip_prefix("has_") {
        (Verb::Has, level)
    } else {
        (Verb::Remove, rest.strip_prefix("remove_")?)
    };
    Some((verb, FlagLevel::of_script(level)?))
}

/// How long a timed flag lasts as written: the value and the days in one of its unit.
type Written = (String, u32);

#[derive(Debug)]
enum Pending {
    Set,
    Timed(Option<Written>),
    Test(Option<TestRole>),
    Remove,
}

#[derive(Debug)]
struct PendingSite {
    level: FlagLevel,
    name: String,
    line: u32,
    action: Pending,
    option: Option<usize>,
}

/// A `verb = { flag = … days = … }` block still open.
#[derive(Debug)]
struct VerbBlock {
    depth: usize,
    verb: Verb,
    level: FlagLevel,
    role: Option<TestRole>,
    option: Option<usize>,
    flag: Option<(String, u32)>,
    lasts: Option<Written>,
}

/// What one top-level block has said of its labels and options so far, and its sites.
#[derive(Debug, Default)]
struct Block {
    title: Option<String>,
    name: Option<String>,
    options: Vec<Option<String>>,
    pending: Vec<PendingSite>,
}

struct Flags<'a> {
    dir: Dir,
    /// How many outer frames name the object rather than a block within it.
    base: usize,
    block: Block,
    /// The open event option: its depth and its place in [`Block::options`].
    option: Option<(usize, usize)>,
    verb: Option<VerbBlock>,
    /// The open `flags = { … }` list that names flags: its depth and their level.
    flags: Option<(usize, FlagLevel)>,
    vars: HashMap<&'a str, &'a str>,
    objects: Vec<RawObject>,
    sites: Vec<(usize, PendingSite, Option<String>)>,
}

impl<'a> Visit<'a> for Flags<'a> {
    fn open(&mut self, opener: Option<&'a str>, frames: &[Option<&'a str>]) {
        let Some(opener) = opener else {
            return;
        };
        let depth = frames.len() + 1;
        if let Some((verb, level)) = verb(opener) {
            self.verb = Some(VerbBlock {
                depth,
                verb,
                level,
                role: role(self.inner(frames)),
                option: self.current_option(),
                flag: None,
                lasts: None,
            });
        } else if opener == "flags" {
            self.flags = self.flags_level(frames).map(|level| (depth, level));
        } else if opener == "option" && self.dir == Dir::Events && depth == 2 {
            self.option = Some((depth, self.block.options.len()));
            self.block.options.push(None);
        }
    }

    fn close(&mut self, frames: &[Option<&'a str>]) {
        let depth = frames.len();
        if self.verb.as_ref().is_some_and(|v| v.depth == depth)
            && let Some(block) = self.verb.take()
        {
            self.close_verb(block);
        }
        if self.flags.is_some_and(|(at, _)| at == depth) {
            self.flags = None;
        }
        if self.option.is_some_and(|(at, _)| at == depth) {
            self.option = None;
        }
    }

    fn assign(&mut self, key: &'a str, value: &'a str, line: u32, frames: &[Option<&'a str>]) {
        let depth = frames.len();
        if depth == 0
            && let Some(name) = key.strip_prefix('@')
        {
            self.vars.insert(name, value);
            return;
        }
        if depth < self.base {
            return;
        }
        if let Some(block) = self.verb.as_mut()
            && block.depth == depth
        {
            match key {
                "flag" => block.flag = Some((value.to_owned(), line)),
                "days" => block.lasts = Some((value.to_owned(), 1)),
                "months" => block.lasts = Some((value.to_owned(), 30)),
                "years" => block.lasts = Some((value.to_owned(), 360)),
                _ => {}
            }
            return;
        }
        if !self.dir.whole_file() {
            self.describe(key, value, frames);
        }
        if let Some((verb, level)) = verb(key) {
            let action = match verb {
                Verb::Set => Pending::Set,
                Verb::SetTimed => Pending::Timed(None),
                Verb::Has => Pending::Test(role(self.inner(frames))),
                Verb::Remove => Pending::Remove,
            };
            self.push(level, value, line, action);
        }
    }

    fn bare(&mut self, word: &'a str, line: u32, frames: &[Option<&'a str>]) {
        if let Some((depth, level)) = self.flags
            && depth == frames.len()
        {
            self.push(level, word, line, Pending::Set);
        }
    }

    /// The finished top-level block becomes an object, if it holds a flag.
    fn flush(&mut self, top: &Top<'a>) {
        let block = std::mem::take(&mut self.block);
        self.option = None;
        if block.pending.is_empty() {
            return;
        }
        let key = match self.dir.whole_file() {
            true => None,
            false => top.name().map(str::to_owned),
        };
        let object = self.objects.len();
        self.objects.push(RawObject {
            key,
            labels: block.title.into_iter().chain(block.name).collect(),
        });
        for site in block.pending {
            let option = site
                .option
                .and_then(|at| block.options.get(at).cloned().flatten());
            self.sites.push((object, site, option));
        }
    }
}

impl<'a> Flags<'a> {
    fn new(dir: Dir) -> Self {
        Self {
            dir,
            base: usize::from(!dir.whole_file()),
            block: Block::default(),
            option: None,
            verb: None,
            flags: None,
            vars: HashMap::new(),
            objects: Vec::new(),
            sites: Vec::new(),
        }
    }

    /// The frames within the object.
    fn inner<'f>(&self, frames: &'f [Option<&'a str>]) -> &'f [Option<&'a str>] {
        &frames[self.base.min(frames.len())..]
    }

    /// The level of the flags a `flags = { … }` opening inside `frames` lists, if it lists any.
    fn flags_level(&self, frames: &[Option<&str>]) -> Option<FlagLevel> {
        if self
            .inner(frames)
            .iter()
            .flatten()
            .any(|key| PLANET_BLOCKS.contains(key))
        {
            return Some(FlagLevel::Planet);
        }
        if self.dir.whole_file() || frames.len() != 1 {
            return None;
        }
        match self.dir {
            Dir::Initializers => Some(FlagLevel::System),
            Dir::Governments => Some(FlagLevel::Country),
            _ => None,
        }
    }

    fn current_option(&self) -> Option<usize> {
        self.option.map(|(_, at)| at)
    }

    fn close_verb(&mut self, block: VerbBlock) {
        let Some((name, line)) = block.flag else {
            return;
        };
        let action = match block.verb {
            Verb::Set => Pending::Set,
            Verb::SetTimed => Pending::Timed(block.lasts),
            Verb::Has => Pending::Test(block.role),
            Verb::Remove => Pending::Remove,
        };
        self.block.pending.push(PendingSite {
            level: block.level,
            name,
            line,
            action,
            option: block.option,
        });
    }

    /// What a block says of its labels: its title and name, and its options' names.
    fn describe(&mut self, key: &str, value: &str, frames: &[Option<&str>]) {
        let slot =
            match (key, &frames[1..]) {
                ("title", []) | ("text", [Some("title")]) => &mut self.block.title,
                ("name", []) => &mut self.block.name,
                ("name", [Some("option")]) | ("text", [Some("option"), Some("name")]) => match self
                    .option
                    .and_then(|(_, at)| self.block.options.get_mut(at))
                {
                    Some(slot) => slot,
                    None => return,
                },
                _ => return,
            };
        if slot.is_none() {
            *slot = Some(value.to_owned());
        }
    }

    fn push(&mut self, level: FlagLevel, name: &str, line: u32, action: Pending) {
        if name.is_empty() {
            return;
        }
        self.block.pending.push(PendingSite {
            level,
            name: name.to_owned(),
            line,
            action,
            option: self.current_option(),
        });
    }

    /// Every site with its `@variables` read, from the file's own first.
    fn finish(self, globals: &Variables) -> FileScan {
        let variable = |name: &str| {
            self.vars
                .get(name)
                .copied()
                .or_else(|| globals.get(name))
                .map(str::to_owned)
        };
        let sites = self
            .sites
            .into_iter()
            .map(|(object, site, option)| {
                let (name, written) = match site.name.strip_prefix('@') {
                    Some(var) if !var.starts_with('[') => match variable(var) {
                        Some(value) => (value, Some(site.name)),
                        None => (site.name, None),
                    },
                    _ => (site.name, None),
                };
                let action = match site.action {
                    Pending::Set => FlagAction::Set {
                        lasts: Lasts::Permanent,
                    },
                    Pending::Timed(written) => FlagAction::Set {
                        lasts: written
                            .and_then(|(text, unit)| days(&text, unit, &variable))
                            .map_or(Lasts::Varies, |days| Lasts::Days { days }),
                    },
                    Pending::Test(role) => FlagAction::Test { role },
                    Pending::Remove => FlagAction::Remove,
                };
                RawSite {
                    object,
                    level: site.level,
                    name,
                    variable: written,
                    line: site.line,
                    action,
                    option,
                }
            })
            .collect();
        FileScan {
            objects: self.objects,
            sites,
        }
    }
}

/// `text` units of `unit` days each, as a whole number of days: a number or an `@variable`
/// naming one.
fn days(text: &str, unit: u32, variable: &dyn Fn(&str) -> Option<String>) -> Option<u32> {
    let number: f64 = match text.strip_prefix('@') {
        Some(name) => variable(name)?.parse().ok()?,
        None => text.parse().ok()?,
    };
    let days = (number * f64::from(unit)).round();
    (days.is_finite() && days >= 0.0 && days <= f64::from(u32::MAX)).then_some(days as u32)
}
