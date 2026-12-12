//! What each precursor's intro leaves on an empire, read from the install and the playset
//! for [`Op::AddPrecursor`] and [`Op::RemovePrecursor`].
//!
//! A precursor's intro is the event `on_survey_planet` may fire whose trigger tests the
//! precursor's region flag. Its `immediate` block, its first option and its `after` block are
//! replayed, through the scripted effects they call: the country flags it sets on the owner,
//! the global flags it sets and the event chains it begins are written. The resources it
//! grants ([`GRANTS`]), the events it fires delayed, and what it does to the surveying ship or
//! the planet surveyed are known and left out, and so is a branch behind a `limit` the
//! intro's own trigger pairs with a country flag, which no empire the op takes holds.
//! Anything else, and anything it would write only behind another condition, is listed as
//! unknown, and the start is then refused rather than written in part.
//!
//! A chain's progress is read from the events that name it as their `event_chain`, and the
//! events those fire: each country flag they set.

use std::borrow::Cow;
use std::fmt;
use std::sync::Arc;

use sgf_core::cst::Node;
use sgf_core::ops::{Op, PrecursorMarks, PrecursorStart};

use crate::GameData;
use crate::install::script::{Names, Variables};
use crate::install::walk::{self, Branch, Flow, Scan, Script, Statement, Visitor};
use crate::scripts::ScriptIndex;

/// The on_action whose `random_events` hold the intros.
pub const SURVEY_ON_ACTION: &str = "on_survey_planet";

/// The engine's effects that grant resources, artifacts among them, which the start leaves
/// out on purpose.
pub const GRANTS: [&str; 1] = ["add_resource"];

/// The fields of a fired event that delay it.
const DELAYS: [&str; 2] = ["days", "random_days"];

/// The blocks of an event that run its effects.
const EFFECT_BLOCKS: [&str; 3] = ["immediate", "option", "after"];

/// The keys that fire an event.
const EVENT_KEYS: [&str; 5] = [
    "country_event",
    "ship_event",
    "planet_event",
    "fleet_event",
    "event",
];

/// The keys of an option that are not effects.
const OPTION_FIELDS: [&str; 11] = [
    "chance",
    "modifier",
    "name",
    "custom_tooltip",
    "tooltip",
    "trigger",
    "allow",
    "ai_chance",
    "response_text",
    "is_dialog_only",
    "default_hide_option",
];

/// Effects that place something on the planet surveyed, which no start the op takes can
/// carry yet.
const PLACES: [&str; 5] = [
    "create_archaeological_site",
    "add_anomaly",
    "add_deposit",
    "set_planet_flag",
    "set_star_flag",
];

/// One precursor's intro, replayed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IntroReplay {
    /// The event's id, `precursor.1`.
    pub event: String,
    pub start: PrecursorStart,
    /// The country flags the intro's trigger asks the owner for: what an origin that picks
    /// the precursor before the survey sets.
    pub chosen_flags: Vec<String>,
    /// The country flags the events of its chains set as the chains go on.
    pub progress_flags: Vec<String>,
    /// What the replay met and left out on purpose, said as the script says it.
    pub skipped: Vec<String>,
    /// What the replay met and does not know, said as the script says it.
    pub unknown: Vec<String>,
}

/// Why a precursor's start cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntroError {
    /// No survey event starts it.
    NoIntro { precursor: String },
    /// Several survey events start it.
    ManyIntros {
        precursor: String,
        events: Vec<String>,
    },
    /// Its intro does what the start cannot write.
    Unknown {
        precursor: String,
        event: String,
        effects: Vec<String>,
    },
}

impl fmt::Display for IntroError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoIntro { precursor } => {
                write!(f, "no survey event in the playset starts {precursor}")
            }
            Self::ManyIntros { precursor, events } => write!(
                f,
                "{} survey events start {precursor}: {}",
                events.len(),
                events.join(", ")
            ),
            Self::Unknown {
                precursor,
                event,
                effects,
            } => write!(
                f,
                "{event}, the intro of {precursor}, does what Galaxy Forge can't write: {}",
                effects.join(", ")
            ),
        }
    }
}

impl std::error::Error for IntroError {}

impl GameData {
    /// The intro of precursor `precursor`, by its region flag, replayed.
    pub fn precursor_intro(&self, precursor: &str) -> Result<IntroReplay, IntroError> {
        let event = intro_event(&self.scripts, precursor)?;
        Ok(
            replay(&self.scripts, &self.variables, &event).unwrap_or(IntroReplay {
                unknown: vec![format!("{event}, which cannot be read")],
                event,
                ..IntroReplay::default()
            }),
        )
    }

    /// What precursor `precursor`'s intro leaves on an empire, with the flags its chain's
    /// later events set; refused when the intro does anything the replay does not know.
    pub fn precursor_start(&self, precursor: &str) -> Result<PrecursorStart, IntroError> {
        let intro = self.precursor_intro(precursor)?;
        if !intro.unknown.is_empty() {
            return Err(IntroError::Unknown {
                precursor: precursor.to_owned(),
                event: intro.event,
                effects: intro.unknown,
            });
        }
        Ok(PrecursorStart {
            progress_flags: intro.progress_flags,
            ..intro.start
        })
    }

    /// What shows an empire has any precursor: what each precursor's intro that can be read
    /// sets and begins, the flags its trigger asks the owner for, and its chains' progress
    /// flags.
    pub fn precursor_marks(&self) -> PrecursorMarks {
        let mut marks = PrecursorMarks::default();
        for def in self.precursors.iter() {
            let Ok(intro) = self.precursor_intro(&def.key) else {
                continue;
            };
            let flags = intro
                .start
                .country_flags
                .into_iter()
                .chain(intro.chosen_flags)
                .chain(intro.progress_flags);
            for flag in flags {
                once(&mut marks.country_flags, flag);
            }
            for chain in intro.start.event_chains {
                once(&mut marks.event_chains, chain);
            }
        }
        marks
    }

    /// [`Op::AddPrecursor`] giving country `country` precursor `precursor`.
    pub fn add_precursor(&self, country: u32, precursor: &str) -> Result<Op, IntroError> {
        Ok(Op::AddPrecursor {
            country,
            precursor: precursor.to_owned(),
            name: self.precursor_name(precursor),
            body: None,
            start: self.precursor_start(precursor)?,
            held: self.precursor_marks(),
            restore: None,
        })
    }

    /// [`Op::RemovePrecursor`] taking precursor `precursor` from country `country`.
    pub fn remove_precursor(&self, country: u32, precursor: &str) -> Result<Op, IntroError> {
        Ok(Op::RemovePrecursor {
            country,
            precursor: precursor.to_owned(),
            name: self.precursor_name(precursor),
            body: None,
            start: self.precursor_start(precursor)?,
            held: self.precursor_marks(),
        })
    }

    /// The precursor's name as the map legend shows it.
    fn precursor_name(&self, precursor: &str) -> Option<String> {
        self.precursor_views()
            .into_iter()
            .find(|view| view.key == precursor)
            .map(|view| view.name)
    }
}

/// The one survey event whose trigger tests `precursor`'s region flag.
fn intro_event(scripts: &ScriptIndex, precursor: &str) -> Result<String, IntroError> {
    let mut events: Vec<String> = Vec::new();
    for site in scripts.references(precursor) {
        let surveyed = scripts
            .callers_of(&site.owner)
            .iter()
            .any(|caller| caller == SURVEY_ON_ACTION);
        if site.verb == "has_star_flag" && surveyed && !events.contains(&site.owner) {
            events.push(site.owner.clone());
        }
    }
    let precursor = precursor.to_owned();
    match events.len() {
        0 => Err(IntroError::NoIntro { precursor }),
        1 => Ok(events.remove(0)),
        _ => Err(IntroError::ManyIntros { precursor, events }),
    }
}

/// Event `id` replayed; `None` when its file cannot be read.
fn replay(scripts: &ScriptIndex, globals: &Arc<Variables>, id: &str) -> Option<IntroReplay> {
    let found = scripts.event(id)?;
    let parsed = scripts.parsed(&found.file)?;
    let event = parsed.at(found.offset)?;
    let src = &parsed.src;
    let names = Names::of_file(parsed.root.children(), src, globals.clone());
    let script = Script::of_file(src, names);
    let scope = match event.key_str(src) {
        Some("ship_event") => Scope::Ship,
        Some("planet_event") => Scope::Planet,
        Some("country_event") => Scope::Country,
        _ => Scope::Other("the event's scope".to_owned()),
    };
    let trigger = event.find("trigger", src);
    let mut reader = Reader {
        scripts,
        out: IntroReplay {
            event: id.to_owned(),
            ..IntroReplay::default()
        },
        never: trigger
            .map(|t| paired_limits(&script, t))
            .unwrap_or_default(),
    };
    let at = At {
        scope: scope.clone(),
        root: scope,
        conditional: false,
    };
    for block in EFFECT_BLOCKS {
        if let Some(effects) = event.find(block, src) {
            walk::block(&mut reader, &script, &at, effects);
        }
    }
    if let Some(trigger) = trigger {
        reader.out.chosen_flags = asked_flags(&script, trigger);
    }
    let mut out = reader.out;
    for chain in &out.start.event_chains {
        for flag in progress_flags(scripts, globals, chain, id) {
            if !out.start.country_flags.contains(&flag) {
                once(&mut out.progress_flags, flag);
            }
        }
    }
    Some(out)
}

/// The country flags a trigger asks for, outside its `NOT` and `NOR` blocks.
fn asked_flags(script: &Script<'_>, trigger: &Node) -> Vec<String> {
    let mut flags = Vec::new();
    walk::scan(
        script,
        trigger,
        None,
        &mut |statement| match statement.key {
            "NOT" | "NOR" => Scan::Skip,
            "has_country_flag" => {
                if let Some(flag) = statement.value {
                    once(&mut flags, flag.to_owned());
                }
                Scan::Skip
            }
            _ => Scan::Enter,
        },
    );
    flags
}

/// The `limit`s of the trigger's `if` blocks that ask the owner for a country flag beside
/// them: what holds for an owner only when it holds that flag, said without whitespace.
fn paired_limits(script: &Script<'_>, trigger: &Node) -> Vec<String> {
    let src = script.src();
    let mut limits = Vec::new();
    walk::scan(script, trigger, None, &mut |statement| {
        if statement.key == "if"
            && let Some(limit) = statement.node.find("limit", src)
            && statement.node.find("has_country_flag", src).is_some()
        {
            once(&mut limits, squeezed(limit, src));
        }
        match statement.key {
            "NOT" | "NOR" => Scan::Skip,
            _ => Scan::Enter,
        }
    });
    limits
}

/// A block's text with its whitespace taken out, so two writings of it compare equal.
fn squeezed(node: &Node, src: &[u8]) -> String {
    String::from_utf8_lossy(&src[node.value_span().range()])
        .split_whitespace()
        .collect()
}

/// Each plain country flag the events naming `chain` as their `event_chain` set, the intro
/// `intro` left out, and the events they fire, one step on.
fn progress_flags(
    scripts: &ScriptIndex,
    globals: &Arc<Variables>,
    chain: &str,
    intro: &str,
) -> Vec<String> {
    let mut flags = Vec::new();
    let mut fired = Vec::new();
    for id in scripts.events_in_chain(chain) {
        if id != intro {
            set_flags(scripts, globals, id, &mut flags, &mut fired);
        }
    }
    for id in fired.clone() {
        if id != intro {
            set_flags(scripts, globals, &id, &mut flags, &mut Vec::new());
        }
    }
    flags
}

/// Add to `flags` each plain country flag event `id`'s effects set, and to `fired` each event
/// they fire.
fn set_flags(
    scripts: &ScriptIndex,
    globals: &Arc<Variables>,
    id: &str,
    flags: &mut Vec<String>,
    fired: &mut Vec<String>,
) {
    let Some(found) = scripts.event(id) else {
        return;
    };
    let Some(parsed) = scripts.parsed(&found.file) else {
        return;
    };
    let Some(event) = parsed.at(found.offset) else {
        return;
    };
    let names = Names::of_file(parsed.root.children(), &parsed.src, globals.clone());
    let script = Script::of_file(&parsed.src, names);
    for block in EFFECT_BLOCKS {
        for effects in event.find_all(block, &parsed.src) {
            walk::scan(
                &script,
                effects,
                Some(scripts),
                &mut |statement| match statement.key {
                    "set_country_flag" => {
                        let plain = statement.value.filter(|flag| !named_by_scope(flag));
                        if let Some(flag) = plain {
                            once(flags, flag.to_owned());
                        }
                        Scan::Skip
                    }
                    "limit" | "trigger" => Scan::Skip,
                    key if EVENT_KEYS.contains(&key) => {
                        let id = statement
                            .node
                            .find("id", script.src())
                            .and_then(|id| script.value(id))
                            .or_else(|| statement.value.map(Cow::Borrowed));
                        if let Some(id) = id {
                            once(fired, id.into_owned());
                        }
                        Scan::Skip
                    }
                    _ => Scan::Enter,
                },
            );
        }
    }
}

/// Whether a flag's name is made when the script runs: `name@scope`, a `$parameter$` or a
/// `[scope]`.
fn named_by_scope(flag: &str) -> bool {
    flag.contains(['@', '$', '['])
}

fn once(list: &mut Vec<String>, item: String) {
    if !list.contains(&item) {
        list.push(item);
    }
}

/// The scope the replay stands in.
#[derive(Debug, Clone, PartialEq)]
enum Scope {
    /// The ship that surveyed.
    Ship,
    /// The planet surveyed.
    Planet,
    /// The empire the precursor is for.
    Country,
    System,
    /// Any other, by the key that reached it.
    Other(String),
}

#[derive(Debug, Clone)]
struct At {
    scope: Scope,
    /// The event's own scope.
    root: Scope,
    /// What stands here runs only when a condition the replay cannot judge holds.
    conditional: bool,
}

impl At {
    /// The scope `key`, such as `owner` or `root.owner`, leads to from here, `None` when it
    /// names no scope the replay knows.
    fn scope_of(&self, key: &str) -> Option<Scope> {
        let mut scope = self.scope.clone();
        let lower = key.to_ascii_lowercase();
        for (i, link) in lower.split('.').enumerate() {
            scope = match (link, &scope) {
                ("this", _) if i == 0 => scope,
                ("root", _) if i == 0 => self.root.clone(),
                ("from", _) if i == 0 && self.root == Scope::Ship => Scope::Planet,
                ("owner" | "controller", Scope::Ship | Scope::Planet | Scope::Country) => {
                    Scope::Country
                }
                ("solar_system", Scope::Ship | Scope::Planet) => Scope::System,
                ("from" | "fromfrom" | "prev" | "space_owner" | "capital_scope", _) => {
                    Scope::Other(key.to_owned())
                }
                _ if i > 0 => Scope::Other(key.to_owned()),
                _ => return None,
            };
        }
        Some(scope)
    }

    fn entering(&self, scope: Scope) -> Self {
        Self {
            scope,
            ..self.clone()
        }
    }
}

struct Reader<'a> {
    scripts: &'a ScriptIndex,
    out: IntroReplay,
    /// The `limit`s no owner the op takes meets, as [`paired_limits`] reads them.
    never: Vec<String>,
}

impl Reader<'_> {
    fn unknown(&mut self, at: &At, what: &str) {
        let line = match at.conditional {
            true => format!("{what} behind a condition"),
            false => what.to_owned(),
        };
        once(&mut self.out.unknown, line);
    }

    fn skip(&mut self, what: String) {
        once(&mut self.out.skipped, what);
    }

    /// Write `write` when it runs whatever happens, else list it as unknown.
    fn written(&mut self, at: &At, what: &str, write: impl FnOnce(&mut PrecursorStart)) {
        match at.conditional {
            true => self.unknown(at, what),
            false => write(&mut self.out.start),
        }
    }

    fn event(&mut self, script: &Script<'_>, at: &At, key: &str, node: &Node) {
        let id = node
            .find("id", script.src())
            .and_then(|id| script.value(id))
            .or_else(|| script.value(node))
            .map(|id| id.into_owned())
            .unwrap_or_default();
        let delayed = DELAYS
            .iter()
            .any(|delay| node.find(delay, script.src()).is_some());
        match delayed {
            true => self.skip(format!("{key} {id}, delayed")),
            false => self.unknown(at, &format!("{key} {id}")),
        }
    }
}

impl Visitor for Reader<'_> {
    type At = At;
    /// Whether each earlier branch of the chain stands behind a `limit` no owner the op
    /// takes meets.
    type Chain = Vec<bool>;

    /// A branch behind a `limit` no owner the op takes meets is left out, and an `else`
    /// after only such branches runs as its chain does.
    fn branch(
        &mut self,
        script: &Script<'_>,
        at: &At,
        branch: Branch,
        node: &Node,
        earlier: &mut Vec<bool>,
    ) -> Flow {
        let src = script.src();
        let never = node
            .find("limit", src)
            .map(|limit| squeezed(limit, src))
            .filter(|limit| self.never.contains(limit));
        if let Some(limit) = never {
            self.skip(format!(
                "{} {limit}, which no empire without a precursor meets",
                branch.key()
            ));
            earlier.push(true);
            return Flow::Go;
        }
        let always = branch == Branch::Else && !earlier.is_empty() && earlier.iter().all(|e| *e);
        let inner = At {
            conditional: at.conditional || !always,
            ..at.clone()
        };
        walk::block(self, script, &inner, node);
        earlier.push(false);
        Flow::Go
    }

    fn statement(&mut self, script: &Script<'_>, at: &At, statement: Statement<'_>) -> Flow {
        let Statement { key, value, node } = statement;
        let value = value.map(str::to_owned);
        match key {
            "limit" | "tooltip" => {}
            _ if OPTION_FIELDS.contains(&key) => {}
            "hidden_effect" => {
                walk::block(self, script, at, node);
            }
            "random_list" | "locked_random_list" | "random" => {
                let inner = At {
                    conditional: true,
                    ..at.clone()
                };
                walk::block(self, script, &inner, node);
            }
            _ if key.parse::<f64>().is_ok() => {
                walk::block(self, script, at, node);
            }
            "set_global_flag" | "set_country_flag"
                if value.as_deref().is_some_and(named_by_scope) =>
            {
                let flag = value.unwrap_or_default();
                self.unknown(at, &format!("{key} {flag}, named by its scope"));
            }
            "set_global_flag" => match value {
                Some(flag) => self.written(at, &format!("set_global_flag {flag}"), |start| {
                    once(&mut start.global_flags, flag.clone())
                }),
                None => self.unknown(at, "set_global_flag with no plain flag"),
            },
            "set_country_flag" if at.scope == Scope::Country => match value {
                Some(flag) => self.written(at, &format!("set_country_flag {flag}"), |start| {
                    once(&mut start.country_flags, flag.clone())
                }),
                None => self.unknown(at, "set_country_flag with no plain flag"),
            },
            "begin_event_chain" if at.scope == Scope::Country => {
                match script.field(node, "event_chain") {
                    Some(chain) => {
                        let chain = chain.trim_matches('"').to_owned();
                        self.written(at, &format!("begin_event_chain {chain}"), |start| {
                            once(&mut start.event_chains, chain.clone())
                        })
                    }
                    None => self.unknown(at, "begin_event_chain with no chain"),
                }
            }
            _ if GRANTS.contains(&key) => self.skip(key.to_owned()),
            _ if EVENT_KEYS.contains(&key) => self.event(script, at, key, node),
            _ if PLACES.contains(&key) => self.unknown(at, key),
            _ => {
                if let Some(scope) = at.scope_of(key) {
                    if node.scalar_span().is_none() {
                        walk::block(self, script, &at.entering(scope), node);
                    }
                    return Flow::Go;
                }
                let scripts = self.scripts;
                if walk::follow(self, scripts, script, at, key, node) {
                    return Flow::Go;
                }
                match at.scope {
                    Scope::Ship => self.skip(format!("{key} on the surveying ship")),
                    Scope::Planet => self.skip(format!("{key} on the planet surveyed")),
                    _ => self.unknown(at, key),
                }
            }
        }
        Flow::Go
    }
}
