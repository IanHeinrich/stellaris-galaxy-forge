//! What each precursor's intro leaves on an empire, read from the install and the playset
//! for [`Op::AddPrecursor`] and [`Op::RemovePrecursor`].
//!
//! A precursor's intro is the event `on_survey_planet` may fire whose trigger tests the
//! precursor's region flag. Its `immediate` block, its first option and its `after` block are
//! replayed, through the scripted effects they call: the country flags it sets on the owner,
//! the global flags it sets and the event chains it begins are written, and so is what it
//! places on the planet surveyed: a dig site, a deposit, an anomaly found by the owner, the
//! planet's `prevent_anomaly`, and flags on the planet, its system and the owner, a flag named
//! by one of those scopes ending in its id. The resources it grants ([`GRANTS`]), the events
//! it fires delayed, and anything else it does to the surveying ship or the planet surveyed
//! are known and left out, and so is a branch behind a `limit` the intro's own trigger pairs
//! with a country flag, which no empire the op takes holds. An anomaly's `on_spawn` is not
//! followed: the game does not run it for an anomaly an event adds. Anything else, and
//! anything it would write only behind another condition, is listed as unknown, and the start
//! is then refused rather than written in part.
//!
//! A chain's progress is read from the events that name it as their `event_chain`: each
//! country flag they set. The events the planet's dig site fires as
//! its stages finish, and those its anomaly fires on success, add the chains they begin and
//! the country flags they set.

use std::fmt;
use std::sync::Arc;

use sgf_core::cst::Node;
use sgf_core::message::{Message, MessageList};
use sgf_core::ops::{Op, PrecursorFlag, PrecursorScope, PrecursorSite, PrecursorStart};

use crate::GameData;
use crate::install::script::{Names, Variables};
use crate::install::walk::{self, Branch, Flow, Scan, Script, Statement, Visitor};
use crate::scripts::ScriptIndex;
use crate::scripts::scope::{
    CHANCE_FIELDS, FlagVerb, PLANET_HOLDERS, Wrapper, fires_event, flag_word, is_guard,
    planet_flag, wrapper,
};

/// The on_action whose `random_events` hold the intros.
pub const SURVEY_ON_ACTION: &str = "on_survey_planet";

/// The engine's effects that grant resources, artifacts and research among them, which the
/// start leaves out on purpose.
pub const GRANTS: [&str; 2] = ["add_resource", "add_monthly_resource_mult"];

/// The fields of a fired event that delay it.
const DELAYS: [&str; 2] = ["days", "random_days"];

/// The base game's events that help a precursor's chain along when it falls behind, each
/// once per empire.
pub const CATCH_UP_EVENTS: [&str; 2] = ["precursor.301", "precursor.320"];

/// The condition the catch-up events test a chain with.
const HAS_EVENT_CHAIN: &str = "has_event_chain";

/// The blocks of an event that run its effects.
const EFFECT_BLOCKS: [&str; 3] = ["immediate", "option", "after"];

/// The keys of an option that are not effects, beside its trigger, its tooltips and
/// [`CHANCE_FIELDS`].
const OPTION_FIELDS: [&str; 6] = [
    "name",
    "allow",
    "ai_chance",
    "response_text",
    "is_dialog_only",
    "default_hide_option",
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

impl IntroReplay {
    /// The start with the flags the intro's trigger asks for and its chains' progress flags.
    pub fn into_start(self) -> PrecursorStart {
        PrecursorStart {
            progress_flags: self.progress_flags,
            chosen_flags: self.chosen_flags,
            ..self.start
        }
    }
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

impl IntroError {
    /// Why the intro cannot be replayed, as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::NoIntro { precursor } => {
                Message::new("errors.intro.none").arg("precursor", precursor)
            }
            Self::ManyIntros { precursor, events } => Message::new("errors.intro.many")
                .count(events.len())
                .arg("precursor", precursor)
                .arg("events", MessageList::comma(events)),
            Self::Unknown {
                precursor,
                event,
                effects,
            } => Message::new("errors.intro.unknown")
                .arg("event", event)
                .arg("precursor", precursor)
                .arg("effects", MessageList::comma(effects)),
        }
    }
}

impl fmt::Display for IntroError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message().fmt(f)
    }
}

impl std::error::Error for IntroError {}

impl GameData {
    /// The intro of precursor `precursor`, by its region flag, replayed.
    pub fn precursor_intro(&self, precursor: &str) -> Result<IntroReplay, IntroError> {
        let event = intro_event(&self.scripts, precursor)?;
        Ok(replay(self, &event).unwrap_or(IntroReplay {
            unknown: vec![format!("{event}, which cannot be read")],
            event,
            ..IntroReplay::default()
        }))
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
        Ok(intro.into_start())
    }

    /// The event chains [`CATCH_UP_EVENTS`] name with `has_event_chain`, as a condition or as
    /// the cases of a `switch` on it; empty when the playset has neither event.
    pub fn catch_up_chains(&self) -> Vec<String> {
        let mut chains = Vec::new();
        for id in CATCH_UP_EVENTS {
            let Some(found) = self.scripts.event(id) else {
                continue;
            };
            let Some(parsed) = self.scripts.parsed(&found.file) else {
                continue;
            };
            if let Some(event) = parsed.at(found.offset) {
                named_chains(event, &parsed.src, &mut chains);
            }
        }
        chains
    }

    /// [`Op::AddPrecursor`] giving country `country` precursor `precursor`.
    pub fn add_precursor(&self, country: u32, precursor: &str) -> Result<Op, IntroError> {
        self.add_precursor_on(country, precursor, None)
    }

    /// [`Op::AddPrecursor`] giving country `country` precursor `precursor`, what its intro
    /// places on a planet going on planet `body`.
    pub fn add_precursor_on(
        &self,
        country: u32,
        precursor: &str,
        body: Option<u32>,
    ) -> Result<Op, IntroError> {
        Ok(Op::AddPrecursor {
            country,
            precursor: precursor.to_owned(),
            name: self.precursor_name(precursor),
            body,
            start: self.precursor_start(precursor)?,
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
            marked: None,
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

/// Add to `chains` each chain `node` and the statements inside it name with `has_event_chain`,
/// as a condition or as a case of a `switch` whose trigger it is.
fn named_chains(node: &Node, src: &[u8], chains: &mut Vec<String>) {
    let switch = node
        .find("trigger", src)
        .and_then(|trigger| trigger.scalar_str(src))
        == Some(HAS_EVENT_CHAIN);
    for child in node.children() {
        match child.key_str(src) {
            Some(HAS_EVENT_CHAIN) => {
                if let Some(chain) = child.scalar_str(src) {
                    once(chains, chain.trim_matches('"').to_owned());
                }
            }
            Some(case) if switch && case != "trigger" && case != "default" => {
                once(chains, case.to_owned());
            }
            _ => {}
        }
        named_chains(child, src, chains);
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
fn replay(gd: &GameData, id: &str) -> Option<IntroReplay> {
    let (scripts, globals) = (&gd.scripts, &gd.variables);
    let found = scripts.event(id)?;
    let parsed = scripts.parsed(&found.file)?;
    let event = parsed.at(found.offset)?;
    let src = &parsed.src;
    let names = Names::of_file(parsed.root.children(), src, globals.clone());
    let script = Script::of_file(src, names);
    let scope = match event.key_str(src) {
        Some("ship_event") => Scope::Ship,
        Some("planet_event" | "carrier_event") => Scope::Planet,
        Some("country_event") => Scope::Country,
        _ => Scope::Other("the event's scope".to_owned()),
    };
    let trigger = event.find("trigger", src);
    let mut reader = Reader {
        gd,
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
        prev: None,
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
    let mut flags = Vec::new();
    for event in followed(gd, &out.start) {
        let mut chains = Vec::new();
        set_flags(scripts, globals, &event, &mut flags, &mut chains);
        for chain in chains {
            if !out.start.event_chains.contains(&chain) {
                once(&mut out.start.progress_chains, chain);
            }
        }
    }
    let chains = out
        .start
        .event_chains
        .iter()
        .chain(&out.start.progress_chains);
    for chain in chains {
        flags.extend(progress_flags(scripts, globals, chain, id));
    }
    for flag in flags {
        if !out.start.country_flags.contains(&flag) {
            once(&mut out.progress_flags, flag);
        }
    }
    Some(out)
}

/// The events the start's dig site fires as its stages finish and those its anomaly fires
/// on success.
fn followed(gd: &GameData, start: &PrecursorStart) -> Vec<String> {
    let site = start.planet.dig_site.as_ref();
    let stages = site
        .and_then(|site| gd.dig_site_types.get(&site.site_type))
        .map(|def| def.stage_events.clone());
    let success = start
        .planet
        .anomaly
        .as_ref()
        .and_then(|category| gd.anomaly_categories.get(category))
        .map(|def| def.on_success.clone());
    stages.into_iter().chain(success).flatten().collect()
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
/// `intro` left out. The events they fire are not followed: those are shared by other
/// chains and set flags that mark no precursor.
fn progress_flags(
    scripts: &ScriptIndex,
    globals: &Arc<Variables>,
    chain: &str,
    intro: &str,
) -> Vec<String> {
    let mut flags = Vec::new();
    for id in scripts.events_in_chain(chain) {
        if id != intro {
            set_flags(scripts, globals, id, &mut flags, &mut Vec::new());
        }
    }
    flags
}

/// Add to `flags` each plain country flag event `id`'s effects set, and to `chains` each
/// event chain they begin, leaving out the events they fire.
fn set_flags(
    scripts: &ScriptIndex,
    globals: &Arc<Variables>,
    id: &str,
    flags: &mut Vec<String>,
    chains: &mut Vec<String>,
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
                    "begin_event_chain" => {
                        if let Some(chain) = script.field(statement.node, "event_chain") {
                            once(chains, chain.trim_matches('"').to_owned());
                        }
                        Scan::Skip
                    }
                    key if is_guard(key) || fires_event(key) => Scan::Skip,
                    _ => Scan::Enter,
                },
            );
        }
    }
}

/// Whether a flag's name is made when the script runs: `name@scope`, a `$parameter$` or a
/// `[scope]`.
pub(crate) fn named_by_scope(flag: &str) -> bool {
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

impl Scope {
    /// The scope as a refusal names it.
    fn said(&self) -> &str {
        match self {
            Self::Ship => "the surveying ship",
            Self::Planet => "the planet surveyed",
            Self::Country => "the empire",
            Self::System => "the planet's system",
            Self::Other(key) => key,
        }
    }
}

#[derive(Debug, Clone)]
struct At {
    scope: Scope,
    /// The event's own scope.
    root: Scope,
    /// The scope the block was entered from, `None` at the event's own.
    prev: Option<Box<Scope>>,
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
                ("prev", _) if i == 0 => match &self.prev {
                    Some(prev) => (**prev).clone(),
                    None => Scope::Other(key.to_owned()),
                },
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
            prev: Some(Box::new(self.scope.clone())),
            scope,
            ..self.clone()
        }
    }

    /// What the start calls the scope `key` leads to, when it is the owner, the planet
    /// surveyed or its system.
    fn named(&self, key: &str) -> Option<PrecursorScope> {
        match self.scope_of(key)? {
            Scope::Country => Some(PrecursorScope::Country),
            Scope::Planet => Some(PrecursorScope::Planet),
            Scope::System => Some(PrecursorScope::System),
            Scope::Ship | Scope::Other(_) => None,
        }
    }
}

struct Reader<'a> {
    gd: &'a GameData,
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

    /// A flag set on the owner, the planet surveyed or its system by `key`, its name ending
    /// in the id of the scope that follows its `@`.
    fn flag(&mut self, at: &At, key: &str, value: Option<String>) {
        let holder = match (flag_word(key), &at.scope) {
            (Some((_, "country")), Scope::Country) => PrecursorScope::Country,
            (Some((_, held)), Scope::Planet) if PLANET_HOLDERS.contains(&held) => {
                PrecursorScope::Planet
            }
            (Some((_, "star")), Scope::System) => PrecursorScope::System,
            _ => return self.unknown(at, &format!("{key} on {}", at.scope.said())),
        };
        let Some(flag) = value else {
            return self.unknown(at, &format!("{key} with no plain flag"));
        };
        let (name, suffix) = match flag.split_once('@') {
            Some((stem, scope)) if !stem.contains(['$', '[']) => match at.named(scope) {
                Some(scope) => (stem.to_owned(), Some(scope)),
                None => return self.unknown(at, &format!("{key} {flag}, named by its scope")),
            },
            None if !named_by_scope(&flag) => (flag.clone(), None),
            _ => return self.unknown(at, &format!("{key} {flag}, named by its scope")),
        };
        let placed = PrecursorFlag {
            holder,
            name,
            suffix,
        };
        self.written(at, &format!("{key} {flag}"), |start| {
            if !start.planet.flags.contains(&placed) {
                start.planet.flags.push(placed);
            }
        });
    }

    /// A dig site, a deposit, an anomaly or `prevent_anomaly` the intro places on the planet
    /// surveyed, each once.
    fn place(
        &mut self,
        script: &Script<'_>,
        at: &At,
        key: &str,
        value: Option<String>,
        node: &Node,
    ) {
        if at.scope != Scope::Planet {
            return self.unknown(at, &format!("{key} on {}", at.scope.said()));
        }
        let unknown = match key {
            "create_archaeological_site" => self.dig_site(at, key, value, script, node),
            "add_deposit" => match value {
                _ if self.out.start.planet.deposit.is_some() => Some(format!("a second {key}")),
                Some(kind) => {
                    let what = format!("{key} {kind}");
                    self.written(at, &what, |start| start.planet.deposit = Some(kind));
                    None
                }
                None => Some(format!("{key} with no plain deposit")),
            },
            "add_anomaly" => {
                let category = script.field(node, "category");
                let found = script
                    .field(node, "target")
                    .and_then(|target| at.named(&target));
                match (category, found) {
                    _ if self.out.start.planet.anomaly.is_some() => Some(format!("a second {key}")),
                    (Some(category), Some(PrecursorScope::Country)) => {
                        let what = format!("{key} {category}");
                        self.written(at, &what, |start| start.planet.anomaly = Some(category));
                        None
                    }
                    (Some(category), _) => Some(format!("{key} {category} for no empire")),
                    (None, _) => Some(format!("{key} with no category")),
                }
            }
            _ => match value.as_deref() {
                Some("yes") => {
                    self.written(at, key, |start| start.planet.prevent_anomaly = true);
                    None
                }
                _ => Some(key.to_owned()),
            },
        };
        if let Some(unknown) = unknown {
            self.unknown(at, &unknown);
        }
    }

    /// The dig site `create_archaeological_site` creates, by its type, starting at its first
    /// stage's difficulty; what the replay cannot write of it.
    fn dig_site(
        &mut self,
        at: &At,
        key: &str,
        value: Option<String>,
        script: &Script<'_>,
        node: &Node,
    ) -> Option<String> {
        if self.out.start.planet.dig_site.is_some() {
            return Some(format!("a second {key}"));
        }
        let Some(site_type) = value.or_else(|| script.field(node, "type")) else {
            return Some(format!("{key} with no site type"));
        };
        let Some(difficulty) = self.gd.dig_site_start(&site_type) else {
            return Some(format!(
                "{key} {site_type}, a site type with no stage to start at"
            ));
        };
        let what = format!("{key} {site_type}");
        let site = PrecursorSite {
            site_type,
            difficulty,
        };
        self.written(at, &what, |start| start.planet.dig_site = Some(site));
        None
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
        match at.scope {
            _ if delayed => self.skip(format!("{key} {id}, delayed")),
            Scope::Ship | Scope::Planet => self.skip(format!("{key} {id} on {}", at.scope.said())),
            _ => self.unknown(at, &format!("{key} {id}")),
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
        match wrapper(key) {
            Some(Wrapper::Guard | Wrapper::Text) => return Flow::Go,
            Some(Wrapper::Same) => {
                walk::block(self, script, at, node);
                return Flow::Go;
            }
            Some(Wrapper::Chance) => {
                let inner = At {
                    conditional: true,
                    ..at.clone()
                };
                walk::block(self, script, &inner, node);
                return Flow::Go;
            }
            Some(Wrapper::Branch) | None => {}
        }
        match key {
            _ if OPTION_FIELDS.contains(&key) || CHANCE_FIELDS.contains(&key) => {}
            "set_global_flag" if value.as_deref().is_some_and(named_by_scope) => {
                let flag = value.unwrap_or_default();
                self.unknown(at, &format!("{key} {flag}, named by its scope"));
            }
            "set_country_flag" if value.as_deref().is_some_and(named_by_scope) => {
                self.flag(at, key, value);
            }
            _ if key == "set_star_flag" || planet_flag(key) == Some(FlagVerb::Set) => {
                self.flag(at, key, value);
            }
            "create_archaeological_site" | "add_deposit" | "add_anomaly" | "prevent_anomaly" => {
                self.place(script, at, key, value, node);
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
            _ if fires_event(key) => self.event(script, at, key, node),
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
