//! The scripts that make a named leader and hire them out, followed statement by statement: what
//! each species and leader is made with, which event targets name them, and what the option that
//! hires one does besides.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;

use sgf_core::cst::Node;
use sgf_core::ops::ScriptVariable;
use sgf_core::views::leader_roster::PendingEvent;

use super::gate::Offer;
use crate::GameData;
use crate::condition::Condition;
use crate::empires::precursor_intros::{GRANTS, named_by_scope};
use crate::install::script::{Names, find_deep, whole};
use crate::install::walk::{self, Branch, Flow, Scan, Script, Statement, Visitor, once, said};
use crate::registries::leader_traits::LeaderTraitKind;
use crate::registries::species_classes::LeaderAges;
use crate::scripts::index::{FALLEN_EMPIRES_DIR, ParsedScript, SiteKind};
use crate::scripts::scope::{SAVES_TARGET, is_guard, keeps_scope};

/// The tag of the option that hires the leader a window offers, and of the one that turns them
/// away.
pub(crate) const HIRE: &str = "hire_leader";
const DISMISS: &str = "dismiss_leader";

/// The on_action of an empire whose ethics changed.
const ETHICS_CHANGED: &str = "on_country_ethos_changed";

/// The blocks of an event that run its effects.
const EFFECT_BLOCKS: [&str; 3] = ["immediate", "option", "after"];

/// The most events looked through for the one that made a leader another hires out, and of those
/// that hiring them fires.
pub(super) const MAKERS: usize = 64;

/// The most statements read to make a leader, and again to hire them and for what that fires. The base game's longest is
/// under a thousand.
pub(super) const STATEMENTS: usize = 20_000;

/// The variable every new leader starts with, which the op writes itself.
const NEW_LEADER: &str = "leader_pending_negative_traits_unmodified";

/// What says how an option looks or whether it shows, or tells of what happens elsewhere.
const TOLD: [&str; 15] = [
    "ai_chance",
    "allow",
    "custom_tooltip",
    "default_hide_option",
    "exclusive_trigger",
    "hide_option_if_not_allowed",
    "is_dialog_only",
    "limit",
    "modifier",
    "name",
    "response_text",
    "sound",
    "tag",
    "tooltip",
    "trigger",
];

/// What tells of the hire, or tidies up after it, whatever it acts on.
const OF_THE_OFFER: [&str; 2] = ["create_message", "optimize_memory"];

/// The variables of an empire that count the leaders it hired: one spaces the offers, and the
/// other is what the memory vaults multiply.
pub const COUNTERS: [&str; 2] = ["paragon_chance_negative", "paragon_memory_vault"];

/// The flags every hire leaves on an empire: one spaces the offers, and the other marks an
/// empire with a scientist of level four.
const OFFER_FLAGS: [&str; 2] = ["leader_recruited_recently", "scientist_level_4"];

/// The fields that name what an effect written as a block adds or sets, for it to be said by.
const NAMED_BY: [&str; 3] = ["trait", "flag", "which"];

/// What puts a ship or an army away.
const PUTS_AWAY: [&str; 3] = ["delete_fleet", "delete_ship", "remove_army"];

/// What starts something that goes on after the hire.
const STARTS: [&str; 3] = [
    "begin_event_chain",
    "enable_special_project",
    "start_situation",
];

/// What an event before the hire does that a save keeps, beside the variables.
const KEPT: [&str; 5] = [
    "add_deposit",
    "remove_country_flag",
    "remove_global_flag",
    "set_country_flag",
    "set_global_flag",
];

/// What names the empire's own species from the event that offers a leader.
const OWN_SPECIES: &str = "owner_main_species";

/// The scopes that name the capital when they are limited to it.
const OWNED_WORLDS: [&str; 4] = [
    "every_owned_colony",
    "every_owned_planet",
    "random_owned_colony",
    "random_owned_planet",
];

/// What opens another scope, beside the `random_`, `every_` and `ordered_` ones and any reached
/// through a dot.
const SCOPES: [&str; 16] = [
    "capital_scope",
    "controller",
    "federation",
    "fleet",
    "from",
    "fromfrom",
    "fromfromfrom",
    "fromfromfromfrom",
    "leader",
    "orbit",
    "owner",
    "planet",
    "prev",
    "ruler",
    "ship",
    "solar_system",
];

/// The portrait of a species a script makes.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) enum Portrait {
    /// One the game rolls among those of its class.
    #[default]
    Rolled,
    Fixed(String),
    /// Taken from elsewhere as the script runs.
    Elsewhere,
}

impl Portrait {
    fn read(value: Option<String>) -> Self {
        match value {
            Some(name) if named_by_scope(&name) => Self::Elsewhere,
            value => fixed(value).map_or(Self::Rolled, Self::Fixed),
        }
    }

    fn fixed(&self) -> Option<&str> {
        match self {
            Self::Fixed(name) => Some(name),
            Self::Rolled | Self::Elsewhere => None,
        }
    }
}

/// A species a script makes.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Species {
    pub class: Option<String>,
    pub portrait: Portrait,
    pub name_list: Option<String>,
    pub traits: Vec<String>,
    immortal: bool,
    /// The [`At::branch`] it is made in.
    branch: usize,
    /// The case that branch is, where a roll alone decides that it is taken.
    pub case: Option<Case>,
}

/// A case of a random list that nothing but the roll and `barred` decides on.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Case {
    /// The branch of the list.
    pub list: usize,
    /// The classes of the empire's own species that rule it out.
    pub barred: Vec<String>,
}

impl Species {
    /// Whether `other` is this same species but for its class, and for where it is made.
    pub fn differs_in_class(&self, other: &Self) -> bool {
        self.any_class() == other.any_class()
    }

    fn any_class(&self) -> Self {
        Self {
            class: None,
            ..self.unplaced()
        }
    }

    fn unplaced(&self) -> Self {
        Self {
            branch: 0,
            case: None,
            ..self.clone()
        }
    }
}

/// A leader a script makes, with what it sets on them afterwards.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Made {
    /// `None` for a name rolled or taken from elsewhere.
    pub name: Option<String>,
    pub class: Option<String>,
    pub tier: Option<String>,
    /// The species they may be of: none when it is not made for them, several when which one
    /// depends on the game.
    pub species: Vec<Species>,
    /// The global event target that names their species, where some script makes it for that
    /// target and none of those followed does: `species` then has it as made there.
    pub species_target: Option<String>,
    pub level: u32,
    pub gender: Option<String>,
    /// `None` too when which one depends on the game.
    pub ethic: Option<String>,
    pub description: Option<String>,
    pub catch_phrase: Option<String>,
    pub immortal: bool,
    pub event_leader: bool,
    pub hide_age: bool,
    /// `None` when the script leaves it to the game.
    pub ages: Option<LeaderAges>,
    pub traits: Vec<String>,
    /// The game rolls more traits beside those.
    pub rolled: bool,
    pub flags: Vec<String>,
    /// Those of `flags` the hire sets.
    hired_flags: Vec<String>,
    /// The global event target that names them.
    pub target: Option<String>,
    /// The one that names whom they are a copy of, where a script looks for it before it offers
    /// them.
    pub template_target: Option<String>,
    /// The [`At::branch`] they are made in.
    branch: usize,
    /// Something about them is rolled, or depends on a condition.
    pub unsure: bool,
    /// They are made in the empire itself, where a ship or an army was put away.
    in_turn: bool,
    /// What is set on them that nothing here reads, said as the script says it.
    left_out: Vec<String>,
    /// A variable is set on them.
    variables: bool,
}

impl Made {
    /// `None` for a level the script does not say outright.
    fn set_level(&mut self, level: Option<f64>) {
        match level {
            Some(level) => self.level = whole(level).max(1),
            None => self.unsure = true,
        }
    }

    /// Whether `other` is this same leader, whatever branches the two are made in and whatever
    /// nothing here reads.
    fn alike(&self, other: &Self) -> bool {
        self.compared_by(Species::unplaced) == other.compared_by(Species::unplaced)
    }

    /// [`Self::alike`], but for the class of their species.
    fn alike_in_any_class(&self, other: &Self) -> bool {
        self.compared_by(Species::any_class) == other.compared_by(Species::any_class)
    }

    fn compared_by(&self, species: impl Fn(&Species) -> Species) -> Self {
        Self {
            branch: 0,
            left_out: Vec::new(),
            species: self.species.iter().map(species).collect(),
            ..self.clone()
        }
    }

    /// The portrait of every species they may be of, `None` when the script fixes no one.
    pub fn portrait(&self) -> Option<&str> {
        let first = &self.species.first()?.portrait;
        let same = self.species.iter().all(|each| each.portrait == *first);
        first.fixed().filter(|_| same)
    }
}

/// An event a hire fires.
#[derive(Debug, Clone)]
struct Fired {
    id: String,
    /// The leader it is fired for.
    leader: Option<usize>,
    /// It fires some time after.
    later: bool,
}

/// What the option that hires a leader does, and the events that make and offer them do before it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Hire {
    leader: Option<usize>,
    /// The event targets it takes a leader from that nothing followed so far has made.
    wanted: Vec<String>,
    /// It gives a ship, or puts the leader aboard one.
    pub ship: bool,
    /// It fires an event, but for one that only sets flags at once, or starts a chain, a
    /// situation or a project.
    pub story: bool,
    fired: Vec<Fired>,
    /// The events it always fires for the empire some days later.
    pub waiting: Vec<PendingEvent>,
    /// It leaves something to count by that `variables` and `deposits` have no place for.
    pub state: bool,
    /// What it does to the variables of the empire, the window that offers the leader included.
    pub variables: Variables,
    /// The types of deposit it always adds to the capital.
    pub deposits: Vec<String>,
    /// The global flags to write, which keep the leader from being offered again.
    pub global_flags: Vec<String>,
    /// The global flags it sets, and whether that, or taking one back, depends on a condition.
    set: Vec<(String, bool)>,
    /// Those it always takes back after setting them.
    undone: Vec<String>,
    /// The global flags it takes back that it did not set, and whether only on a condition.
    cleared: Vec<(String, bool)>,
    /// The flags it sets on the empire, and whether only on a condition.
    pub country_flags: Vec<(String, bool)>,
    /// What else it does, said as the script says it, each once.
    pub left_out: Vec<String>,
}

/// What a script does to the variables of an empire.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Variables {
    /// Those it always sets, each to a number it says outright.
    pub set: Vec<ScriptVariable>,
    /// It changes one in some other way, which depends on the game.
    changed: bool,
}

impl Hire {
    /// This, with each global flag it sets only on a condition said instead.
    fn always(mut self) -> Self {
        for (flag, conditional) in std::mem::take(&mut self.set) {
            if conditional {
                let line = said("set_global_flag", Some(&flag));
                once(&mut self.left_out, when(line, true));
            } else {
                self.set.push((flag, false));
            }
        }
        self
    }
}

impl Variables {
    /// Note what effect `key`, one that changes a variable, does as `node`, which only some games
    /// run when it is `conditional`.
    fn read(&mut self, script: &Script<'_>, key: &str, node: &Node, conditional: bool) {
        let which = || script.field(node, "which");
        if is_one_of(
            &COUNTERS,
            which().or_else(|| script.field(node, "variable")),
        ) {
            return;
        }
        let name = which().filter(|name| key == "set_variable" && !named_by_scope(name));
        match (name, script.number(node, "value")) {
            (Some(name), Some(value)) if !conditional => {
                self.set.retain(|held| held.name != name);
                self.set.push(ScriptVariable { name, value });
            }
            _ => self.changed = true,
        }
    }
}

/// A leader a window offers for hire, or one who takes turns with a ship or an army.
#[derive(Debug, Clone)]
pub(crate) struct Offered {
    pub made: Made,
    pub hire: Hire,
    /// They take turns with a ship or an army, which is put away as they are made.
    pub takes_turns: bool,
    /// The file of the script that offers them.
    pub file: PathBuf,
}

/// Every leader the option of an event tagged [`HIRE`] takes on, in the order of their files,
/// then every one who takes turns with a ship or an army.
pub(crate) fn offered(gd: &GameData) -> Vec<Offered> {
    let mut found = Vec::new();
    let mut walks = Walks::default();
    for file in gd.scripts.hire_files() {
        let Some(parsed) = gd.scripts.parsed(file) else {
            continue;
        };
        for event in parsed.root.children() {
            let src = &parsed.src;
            let hires = tagged(event, HIRE, src);
            let Some(id) = event.find("id", src).and_then(|id| id.scalar_str(src)) else {
                continue;
            };
            let wins = (gd.scripts.event(id))
                .is_some_and(|loc| loc.file == *file && event.span().range().contains(&loc.offset));
            if !wins || hires.is_empty() {
                continue;
            }
            let (offer_flags, unsure_flags) = turned_away(gd, &parsed, event);
            for option in hires {
                let Some((mut made, mut hire)) = hired(gd, &mut walks, &parsed, id, event, option)
                else {
                    continue;
                };
                made.unsure |= unsure_flags;
                let offer = Offer {
                    gd,
                    parsed: &parsed,
                    id,
                    event,
                    option,
                };
                let mut flags = offer_flags.clone();
                for flag in offer.flags_on_the_way() {
                    if offer.closed_by(&Condition::GlobalFlag(flag.clone())) {
                        once(&mut flags, flag);
                    }
                }
                flags.retain(|flag| !hire.undone.contains(flag));
                for (flag, conditional) in std::mem::take(&mut hire.cleared) {
                    match flags.iter().position(|held| *held == flag) {
                        Some(at) => {
                            made.unsure |= conditional;
                            flags.remove(at);
                        }
                        None => {
                            let line = said("remove_global_flag", Some(&flag));
                            once(&mut hire.left_out, when(line, conditional));
                        }
                    }
                }
                for (flag, conditional) in std::mem::take(&mut hire.set) {
                    let known = flags.contains(&flag);
                    if known || !hire.story || offer.closed_by(&Condition::GlobalFlag(flag.clone()))
                    {
                        made.unsure |= conditional;
                        once(&mut flags, flag);
                    } else {
                        let line = said("set_global_flag", Some(&flag));
                        once(&mut hire.left_out, when(line, conditional));
                    }
                }
                hire.global_flags = flags;
                made.template_target =
                    (made.template_target.take()).filter(|target| offer.waits_on_target(target));
                for flag in std::mem::take(&mut made.hired_flags) {
                    let read = Condition::Is("has_leader_flag".to_owned(), flag.clone());
                    let theirs = !hire.story
                        || made.target.as_ref() == Some(&flag)
                        || offer.shares(&flag)
                        || offer.closed_by(&read);
                    if !theirs {
                        once(&mut hire.left_out, said("set_leader_flag", Some(&flag)));
                        made.flags.retain(|held| *held != flag);
                    }
                }
                found.push(Offered {
                    made,
                    hire,
                    takes_turns: false,
                    file: file.clone(),
                });
            }
        }
    }
    found.extend(taking_turns(gd));
    found
}

/// The leader flags the events of [`ETHICS_CHANGED`] look for: a leader with one of them loses
/// heart or leaves when the empire's ethics change.
pub(crate) fn flags_minding_ethics(gd: &GameData) -> HashSet<String> {
    let mut flags = HashSet::new();
    for id in gd.scripts.events_fired_by(ETHICS_CHANGED) {
        let Some(parsed) = (gd.scripts.event(id)).and_then(|loc| gd.scripts.parsed(&loc.file))
        else {
            continue;
        };
        let Some(event) = (gd.scripts.event(id)).and_then(|loc| parsed.at(loc.offset)) else {
            continue;
        };
        let script = script_of(gd, &parsed);
        walk::scan(&script, event, Some(&gd.scripts), &mut |statement| match (
            statement.key,
            statement.value,
        ) {
            ("NOT" | "NOR", _) => Scan::Skip,
            ("has_leader_flag", Some(flag)) => {
                flags.insert(flag.to_owned());
                Scan::Skip
            }
            _ => Scan::Enter,
        });
    }
    flags
}

/// What walking a whole event left, by event, for the events a hire's leader is looked for in.
type Walks = HashMap<String, World>;

/// Each `option` of `event` with `tag = <tag>`.
pub(super) fn tagged<'n>(event: &'n Node, tag: &'n str, src: &'n [u8]) -> Vec<&'n Node> {
    let has = |option: &&Node| {
        let mut tags = option.find_all("tag", src);
        tags.any(|each| each.scalar_str(src) == Some(tag))
    };
    event.find_all("option", src).filter(has).collect()
}

pub(super) fn script_of<'s>(gd: &GameData, parsed: &'s ParsedScript) -> Script<'s> {
    let names = Names::of_file(parsed.root.children(), &parsed.src, gd.variables.clone());
    Script::of_file(&parsed.src, names)
}

/// The global flags the options of `event` that turn the leader away take back, which the game
/// set as it offered them, and whether that depends on a condition.
fn turned_away(gd: &GameData, parsed: &ParsedScript, event: &Node) -> (Vec<String>, bool) {
    let script = script_of(gd, parsed);
    let mut reader = Reader::new(gd, World::default());
    reader.hire = Some(Hire::default());
    let at = At::of_event(event, &parsed.src);
    for option in tagged(event, DISMISS, &parsed.src) {
        walk::block(&mut reader, &script, &at, option);
    }
    let hire = reader.hire.unwrap_or_default();
    let conditional = hire.cleared.iter().any(|(_, conditional)| *conditional);
    let flags = hire.cleared.into_iter().map(|(flag, _)| flag).collect();
    (flags, conditional || reader.world.lost)
}

/// The leader `option` of event `id` hires, made in that event or in one it follows on.
fn hired(
    gd: &GameData,
    walks: &mut Walks,
    parsed: &ParsedScript,
    id: &str,
    event: &Node,
    option: &Node,
) -> Option<(Made, Hire)> {
    let script = script_of(gd, parsed);
    let run = |world: World| {
        let mut reader = Reader::new(gd, world);
        let at = At::of_event(event, &parsed.src);
        reader.blocks(&script, &at, event, &["immediate"]);
        reader.offered = reader.world.leaders.clone();
        // Who is hired is still read when making them ran out.
        reader.statements = 0;
        reader.hire = Some(std::mem::take(&mut reader.world.before).always());
        walk::block(&mut reader, &script, &at, option);
        reader.blocks(&script, &at, event, &["after"]);
        reader.follow_fired();
        reader
    };
    let mut reader = run(World::default());
    if reader.hired().is_none() {
        let wanted = reader.hire.take()?.wanted;
        reader = run(maker(gd, walks, parsed, id, &wanted)?);
    }
    let mut made = reader.hired()?;
    if made.species.is_empty()
        && let Some(target) = &made.species_target
    {
        made.species.extend(species_made_for(gd, target));
    }
    made.unsure |= reader.world.lost;
    let fixes_none = |traits: &[String]| {
        let kind = |key| gd.leader_traits.get(key).map(|def| def.kind);
        (traits.iter()).all(|key| kind(key) == Some(LeaderTraitKind::Subclass))
    };
    made.unsure |= made.rolled && fixes_none(&made.traits);
    let mut hire = reader.hire?;
    hire.state |= made.variables || hire.variables.changed;
    for (flag, _) in &hire.country_flags {
        once(&mut hire.left_out, country_flag_line(flag));
    }
    for line in &made.left_out {
        once(&mut hire.left_out, line.clone());
    }
    Some((made, hire))
}

/// The species a script makes and saves as global event target `target`, such as that of a fallen
/// empire.
fn species_made_for(gd: &GameData, target: &str) -> Option<Species> {
    let scripts = &gd.scripts;
    let named = scripts
        .references(target)
        .iter()
        .filter_map(|site| match site.kind {
            SiteKind::Event => Some(scripts.event(&site.owner)?.file.clone()),
            SiteKind::ScriptedEffect => Some(scripts.effect(&site.owner)?.file.clone()),
            SiteKind::Initializer | SiteKind::OnAction => None,
        });
    let files = gd.layout.files_in(FALLEN_EMPIRES_DIR).into_iter();
    files.chain(named).find_map(|file| {
        let parsed = scripts.parsed(&file)?;
        let src = &parsed.src;
        let mut makes = Vec::new();
        find_deep(&parsed.root, "create_species", src, &mut makes);
        let node = makes.into_iter().find(|node| {
            let effect = node.find("effect", src);
            let mut saves = effect
                .into_iter()
                .flat_map(|effect| effect.find_all(SAVES_TARGET[0], src));
            saves.any(|name| name.scalar_str(src) == Some(target))
        })?;
        let mut reader = Reader::new(gd, World::default());
        let at = At {
            scope: Scope::Other,
            root: Scope::Other,
            branch: 0,
        };
        reader.create_species(&script_of(gd, &parsed), &at, node);
        reader.world.species.into_iter().next()
    })
}

/// What an event that makes the leader one of `wanted` names left: the events that lead to
/// event `id`, the nearest first, then those of its file that name the target, then any other
/// that does. What the other events that lead there may do to them is noted on them.
fn maker(
    gd: &GameData,
    walks: &mut Walks,
    parsed: &ParsedScript,
    id: &str,
    wanted: &[String],
) -> Option<World> {
    let mut makes = |event: &str| {
        let world = walks
            .entry(event.to_owned())
            .or_insert_with(|| whole_event(gd, event).unwrap_or_default());
        let named = |target: &String| matches!(world.targets.get(target), Some(Thing::Leader(_)));
        wanted.iter().any(named).then(|| world.clone())
    };
    let mut found = None;
    let mut between = Vec::new();
    let mut seen = HashSet::from([id.to_owned()]);
    let mut next = VecDeque::from([id.to_owned()]);
    while let Some(event) = next.pop_front() {
        for caller in gd.scripts.callers_of(&event) {
            if seen.len() < MAKERS && seen.insert(caller.clone()) {
                if let Some(world) = makes(caller) {
                    found.get_or_insert(world);
                } else {
                    between.push(caller.clone());
                    next.push_back(caller.clone());
                }
            }
        }
    }
    let mut world = found.or_else(|| {
        let src = &parsed.src;
        let names_one = |event: &&Node| {
            let text = String::from_utf8_lossy(&src[event.span().range()]);
            wanted.iter().any(|target| text.contains(target.as_str()))
        };
        let in_file = parsed.root.children().iter();
        let in_file = in_file
            .filter(names_one)
            .filter_map(|event| event.find("id", src)?.scalar_str(src));
        let elsewhere = wanted
            .iter()
            .flat_map(|target| gd.scripts.references(target))
            .map(|site| site.owner.as_str());
        in_file.chain(elsewhere).take(MAKERS).find_map(&mut makes)
    })?;
    for event in between {
        may_change(gd, &event, &mut world);
    }
    Some(world)
}

/// What event `id` leaves, each of its options a branch of its own.
fn whole_event(gd: &GameData, id: &str) -> Option<World> {
    let mut reader = Reader::new(gd, World::default());
    reader.event(id, None, false)?;
    Some(reader.world)
}

/// Note on each leader of `world` what event `id` would do to them if it ran before the hire.
fn may_change(gd: &GameData, id: &str, world: &mut World) {
    let mut reader = Reader::new(gd, world.clone());
    if reader.event(id, None, true).is_none() {
        return;
    }
    world.lost |= reader.world.lost;
    for (made, changed) in world.leaders.iter_mut().zip(&reader.world.leaders) {
        made.unsure |= !changed.alike(made);
        for line in &changed.left_out {
            once(&mut made.left_out, line.clone());
        }
    }
}

/// The leaders the scripted effects make as they put a ship or an army away.
fn taking_turns(gd: &GameData) -> Vec<Offered> {
    let mut found = Vec::new();
    for effect in gd.scripts.effects() {
        let mut makes = Vec::new();
        find_deep(&effect.node, "create_leader", &effect.src, &mut makes);
        if makes.is_empty() {
            continue;
        }
        let mut reader = Reader::new(gd, World::default());
        let at = At {
            scope: Scope::Empire,
            root: Scope::Empire,
            branch: 0,
        };
        walk::block(&mut reader, &Script::of_def(effect), &at, &effect.node);
        let made = reader.world.leaders.into_iter();
        found.extend(made.filter(|made| made.in_turn).map(|made| Offered {
            made,
            hire: Hire::default(),
            takes_turns: true,
            file: effect.file.clone(),
        }));
    }
    found
}

/// What an event target names.
#[derive(Debug, Clone, PartialEq)]
enum Thing {
    Species(Vec<usize>),
    Leader(usize),
}

/// What the statements read so far have made.
#[derive(Debug, Clone, Default)]
struct World {
    species: Vec<Species>,
    leaders: Vec<Made>,
    targets: HashMap<String, Thing>,
    last_species: Vec<usize>,
    last_leader: Option<usize>,
    /// How many branches were walked.
    branches: usize,
    /// The branches that are a random list or a case of one, where a roll alone decides.
    cases: HashMap<usize, Case>,
    /// What was done before the hire that a save keeps.
    before: Hire,
    /// More than [`STATEMENTS`] were met, so not all of them were read.
    lost: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scope {
    /// The empire the event is for.
    Empire,
    /// The capital of that empire.
    Capital,
    Species(usize),
    Leader(usize),
    Other,
}

#[derive(Debug, Clone, Copy)]
struct At {
    scope: Scope,
    /// The event's own scope.
    root: Scope,
    /// The branch it stands in, each numbered as it is met; 0 outside any, where a statement
    /// runs whatever the game holds.
    branch: usize,
}

impl At {
    fn of_event(event: &Node, src: &[u8]) -> Self {
        let scope = match event.key_str(src) {
            Some("country_event") => Scope::Empire,
            _ => Scope::Other,
        };
        Self {
            scope,
            root: scope,
            branch: 0,
        }
    }

    fn within(self, scope: Scope) -> Self {
        Self { scope, ..self }
    }

    fn conditional(self) -> bool {
        self.branch != 0
    }

    /// Whether what stands here may not happen to something made in branch `made`.
    fn conditional_for(self, made: usize) -> bool {
        self.conditional() && self.branch != made
    }
}

struct Reader<'a> {
    gd: &'a GameData,
    world: World,
    /// What the option being walked does; `None` in the blocks that make the leader.
    hire: Option<Hire>,
    /// The leaders made as they stood before that option.
    offered: Vec<Made>,
    /// A ship or an army was put away.
    put_away: bool,
    /// The leader being made, whose own `effect` is read.
    making: Option<usize>,
    /// The scripted effects being walked, the outermost first.
    calls: Vec<String>,
    statements: usize,
}

/// A key or a name the script gives outright, `None` for one rolled or worked out as it runs.
fn fixed(value: Option<String>) -> Option<String> {
    value.filter(|text| {
        !text.is_empty()
            && text != "random"
            && !text.starts_with("random_")
            && !named_by_scope(text)
    })
}

/// `line`, saying when it only happens on a condition.
fn when(line: String, conditional: bool) -> String {
    match conditional {
        true => line + " behind a condition",
        false => line,
    }
}

/// The classes of the empire's own species that take the last chance from `case`, one of a random
/// list, with `modifier = { factor = 0 owner_main_species = { is_species_class = … } }`; `None`
/// when it has a modifier of any other kind.
fn barred(script: &Script<'_>, case: &Node) -> Option<Vec<String>> {
    let modifiers = fields(script, case).into_iter();
    let modifiers = modifiers.filter(|(key, ..)| key == "modifier");
    modifiers
        .map(|(_, _, modifier)| {
            let none = script.number(modifier, "factor") == Some(0.0);
            let mut guards = fields(script, modifier);
            guards.retain(|(key, ..)| key != "factor");
            let [(key, _, own)] = guards.as_slice() else {
                return None;
            };
            match fields(script, own).as_slice() {
                [(is, class, _)] if none && key == OWN_SPECIES && is == "is_species_class" => {
                    class.clone()
                }
                _ => None,
            }
        })
        .collect()
}

/// The line of [`Hire::left_out`] that says the hire sets `flag` on the empire.
pub(super) fn country_flag_line(flag: &str) -> String {
    said("set_country_flag", Some(flag))
}

/// Whether `line` of [`Hire::left_out`] is a flag of the empire or the galaxy.
pub(super) fn is_story_flag(line: &str) -> bool {
    line.split(' ')
        .next()
        .is_some_and(|key| key.ends_with("_country_flag") || key.ends_with("_global_flag"))
}

fn is_one_of(known: &[&str], name: Option<String>) -> bool {
    name.is_some_and(|name| known.contains(&name.as_str()))
}

/// Whether scope `key = node` is that of the empire's world which is its capital, and no other.
fn is_capital(script: &Script<'_>, key: &str, node: &Node) -> bool {
    let limits = node.find("limit", script.src());
    let limits = limits
        .map(|limit| fields(script, limit))
        .unwrap_or_default();
    OWNED_WORLDS.contains(&key)
        && matches!(limits.as_slice(), [(limit, Some(yes), _)] if limit == "is_capital" && yes == "yes")
}

/// The event target `value` names, as `event_target:name`.
fn target_name(value: &str) -> Option<&str> {
    value.strip_prefix("event_target:").filter(|name| {
        let name = name.trim_end_matches('?');
        !name.is_empty() && !name.contains('.')
    })
}

impl<'a> Reader<'a> {
    fn new(gd: &'a GameData, world: World) -> Self {
        Self {
            gd,
            world,
            hire: None,
            offered: Vec::new(),
            put_away: false,
            making: None,
            calls: Vec::new(),
            statements: 0,
        }
    }

    /// `at` in a branch of its own.
    fn sometimes(&mut self, at: &At) -> At {
        self.world.branches += 1;
        At {
            branch: self.world.branches,
            ..*at
        }
    }

    fn blocks(&mut self, script: &Script<'_>, at: &At, event: &Node, blocks: &[&str]) {
        for block in blocks {
            for effects in event.find_all(block, script.src()) {
                walk::block(self, script, at, effects);
            }
        }
    }

    /// Read the events the hire fires, and those they fire at once, as if the option did what they
    /// do: a ship or a change to the empire is noted on the hire, and a change to the leader,
    /// which an add would lack, on them.
    fn follow_fired(&mut self) {
        let Some(mut hire) = self.hire.take() else {
            return;
        };
        let mut next = VecDeque::from(std::mem::take(&mut hire.fired));
        if let Some(index) = hire.leader {
            let before = self.world.leaders[index].clone();
            let mut seen = HashSet::new();
            while let Some(fired) = next.pop_front() {
                if seen.len() >= MAKERS || !seen.insert(fired.id.clone()) {
                    continue;
                }
                self.hire = Some(Hire::default());
                self.event(&fired.id, fired.leader, true);
                let does = self.hire.take().unwrap_or_default();
                hire.ship |= does.ship;
                hire.state |= does.state
                    || does.variables != Variables::default()
                    || !does.deposits.is_empty();
                next.extend(does.fired.into_iter().filter(|fired| !fired.later));
            }
            let after = &mut self.world.leaders[index];
            // Whom a target names is the story's to say.
            after.target.clone_from(&before.target);
            let changed = !after.alike(&before);
            let variables = after.variables;
            *after = before;
            after.unsure |= changed;
            after.variables |= variables;
        }
        self.hire = Some(hire);
    }

    /// Walk event `id`, fired for `leader` when it is one of a leader, each of its options as a
    /// branch of its own, without those that hire when `before_hire`; `None` when no script
    /// defines it.
    fn event(&mut self, id: &str, leader: Option<usize>, before_hire: bool) -> Option<()> {
        let found = self.gd.scripts.event(id)?;
        let parsed = self.gd.scripts.parsed(&found.file)?;
        let event = parsed.at(found.offset)?;
        let script = script_of(self.gd, &parsed);
        let mut at = At::of_event(event, &parsed.src);
        if let (Some("leader_event"), Some(leader)) = (event.key_str(&parsed.src), leader) {
            at.root = Scope::Leader(leader);
            at.scope = at.root;
        }
        self.blocks(&script, &at, event, &["immediate"]);
        let hires = tagged(event, HIRE, &parsed.src);
        for option in event.find_all("option", &parsed.src) {
            if !(before_hire && hires.iter().any(|hire| std::ptr::eq(*hire, option))) {
                let at = self.sometimes(&at);
                walk::block(self, &script, &at, option);
            }
        }
        self.blocks(&script, &at, event, &["after"]);
        Some(())
    }

    /// Count one more statement; `false` past the most read.
    fn reads_on(&mut self) -> bool {
        self.statements += 1;
        let reads = self.statements <= STATEMENTS;
        self.world.lost |= !reads;
        reads
    }

    /// The leader hired, unsure when the same event makes another under the same name for some
    /// games.
    fn hired(&self) -> Option<Made> {
        let index = self.hire.as_ref()?.leader?;
        let mut made = self.world.leaders[index].clone();
        let Some(offered) = self.offered.get(index) else {
            return Some(made);
        };
        let same_name = || (self.offered.iter()).filter(|other| other.name == offered.name);
        if same_name().all(|other| other.alike(offered)) {
            return Some(made);
        }
        let unchanged = made.species == offered.species;
        made.species = (same_name().flat_map(|other| other.species.iter()))
            .cloned()
            .collect();
        // One made in a case of a random list for each class is a roll of the class.
        let own = |other: &Made| (other.species.iter()).all(|each| each.branch == other.branch);
        let rolled =
            same_name().all(|other| own(other) && other.alike_in_any_class(offered)) && unchanged;
        if !rolled {
            made.unsure = true;
            made.species.iter_mut().for_each(|each| each.case = None);
        }
        Some(made)
    }

    /// Whether effect `key` changes a variable of the scope it stands in.
    fn changes_variable(&self, key: &str) -> bool {
        key.contains("variable") && self.gd.scripts.effect(key).is_none()
    }

    /// The scope `key` leads to, `None` when it names none.
    fn scope_of(&self, at: &At, key: &str) -> Option<Scope> {
        let key = key.trim_end_matches('?');
        if let Some(target) = target_name(key) {
            return Some(match self.world.targets.get(target) {
                Some(Thing::Leader(leader)) => Scope::Leader(*leader),
                Some(Thing::Species(species)) => species
                    .last()
                    .map_or(Scope::Other, |last| Scope::Species(*last)),
                None => Scope::Other,
            });
        }
        let lower = key.to_ascii_lowercase();
        Some(match lower.as_str() {
            "this" => at.scope,
            "root" => at.root,
            "root.owner" => Scope::Empire,
            "owner" if at.scope != Scope::Other || at.root == Scope::Other => Scope::Empire,
            "capital_scope" if at.scope == Scope::Empire => Scope::Capital,
            "last_created_leader" => (self.world.last_leader).map_or(Scope::Other, Scope::Leader),
            "last_created_species" => {
                let last = self.world.last_species.last();
                last.map_or(Scope::Other, |last| Scope::Species(*last))
            }
            _ if SCOPES.contains(&lower.as_str())
                || lower.contains(['.', ':'])
                || ["random_", "every_", "ordered_", "last_created_"]
                    .iter()
                    .any(|start| lower.starts_with(start)) =>
            {
                Scope::Other
            }
            _ => return None,
        })
    }

    fn create_species(&mut self, script: &Script<'_>, at: &At, node: &Node) {
        let mut made = Species {
            branch: at.branch,
            case: self.world.cases.get(&at.branch).cloned(),
            ..Species::default()
        };
        let mut effect = None;
        for (key, value, child) in fields(script, node) {
            match key.as_str() {
                // A class to roll is kept as written, for a normal one to be taken instead.
                "class" => made.class = value.filter(|class| !named_by_scope(class)),
                "portrait" => made.portrait = Portrait::read(value),
                "name_list" | "namelist" => made.name_list = fixed(value),
                "immortal" => made.immortal = value.as_deref() == Some("yes"),
                "traits" => {
                    made.traits = fields(script, child)
                        .into_iter()
                        .filter(|(key, ..)| key.is_empty() || key == "trait")
                        .filter_map(|(_, value, _)| fixed(value))
                        .collect();
                }
                "effect" => effect = Some(child),
                _ => {}
            }
        }
        let index = self.world.species.len();
        self.world.species.push(made);
        if !at.conditional() {
            self.world.last_species.clear();
        }
        self.world.last_species.push(index);
        if let Some(effect) = effect {
            walk::block(self, script, &at.within(Scope::Species(index)), effect);
        }
    }

    /// The leader `create_leader` makes, by its place among those made.
    fn create_leader(&mut self, script: &Script<'_>, at: &At, node: &Node) -> usize {
        let mut made = Made {
            level: 1,
            branch: at.branch,
            in_turn: self.put_away && at.scope == Scope::Empire,
            ..Made::default()
        };
        let mut rolled = true;
        let mut hide_age = None;
        let mut effect = None;
        let mut ages = (None, None);
        for (key, value, child) in fields(script, node) {
            let number = || script.number_of(value.as_deref()?);
            let age = |made: &mut Made| {
                let age = number().map(whole);
                made.unsure |= age.is_none();
                age
            };
            let yes = value.as_deref() == Some("yes");
            match key.as_str() {
                "name" => made.name = fixed(value),
                "class" => made.class = fixed(value),
                "tier" => made.tier = fixed(value),
                "species" => {
                    let name = value.as_deref().unwrap_or_default();
                    let indices = self.species_of(at, name);
                    made.species_target = target_name(name)
                        .map(|target| target.trim_end_matches('?'))
                        .filter(|target| !self.world.targets.contains_key(*target))
                        .map(str::to_owned);
                    made.species = indices
                        .iter()
                        .map(|index| self.world.species[*index].clone())
                        .collect();
                }
                "skill" => made.set_level(number()),
                "gender" => made.gender = fixed(value),
                "background_ethic" => made.ethic = fixed(value),
                "custom_description" => made.description = fixed(value),
                "custom_catch_phrase" => made.catch_phrase = fixed(value),
                "immortal" => made.immortal = yes,
                "event_leader" => made.event_leader = yes,
                "hide_age" => hide_age = value,
                "randomize_traits" => rolled = value.as_deref() != Some("no"),
                "set_age" => {
                    let set = age(&mut made);
                    ages = (set, set);
                }
                "leader_age_min" => ages.0 = age(&mut made),
                "leader_age_max" => ages.1 = age(&mut made),
                "traits" => {
                    for (_, value, _) in fields(script, child) {
                        match fixed(value) {
                            Some(key) => once(&mut made.traits, key),
                            None => made.unsure = true,
                        }
                    }
                }
                "effect" => effect = Some(child),
                _ => {}
            }
        }
        if let (Some(min), Some(max)) = ages {
            made.ages = Some(LeaderAges { min, max });
        }
        made.rolled = rolled;
        made.immortal |= made.species.iter().any(|species| species.immortal);
        made.hide_age = match hide_age.as_deref() {
            Some("yes") => true,
            None | Some("no") => false,
            // A default may name another parameter: `$HIDEAGE|IMMORTAL$`.
            Some(name) => script.param(name) == Some("yes"),
        };
        let index = self.world.leaders.len();
        self.world.leaders.push(made);
        self.world.last_leader = Some(index);
        if let Some(effect) = effect {
            let outer = self.making.replace(index);
            walk::block(self, script, &at.within(Scope::Leader(index)), effect);
            self.making = outer;
        }
        index
    }

    /// The species `species` of a `create_leader` names, none when no script followed made it.
    /// Of several, one made in the branch the leader is made in is the one.
    fn species_of(&self, at: &At, name: &str) -> Vec<usize> {
        let world = &self.world;
        let species = match target_name(name).and_then(|target| world.targets.get(target)) {
            Some(Thing::Species(species)) => species,
            _ if name == "last_created_species" => &world.last_species,
            _ => return Vec::new(),
        };
        let here = |index: &&usize| world.species[**index].branch == at.branch;
        match species.iter().rev().find(here) {
            Some(own) => vec![*own],
            None => species.clone(),
        }
    }

    /// `clone_leader`: the leader hired is a copy of the one the event target names, whom the
    /// target of the copy no longer names.
    fn clone_leader(&mut self, script: &Script<'_>, at: &At, node: &Node) {
        let target = script.field(node, "target").unwrap_or_default();
        let Some(leader) = self.leader_named(&target) else {
            return;
        };
        let made = &mut self.world.leaders[leader];
        made.template_target = made.target.take();
        if let Some(tier) = fixed(script.field(node, "tier"))
            && made.tier.as_ref() != Some(&tier)
        {
            made.unsure |= at.conditional_for(made.branch);
            made.tier = Some(tier);
        }
        self.world.last_leader = Some(leader);
        self.hires(leader);
        if let Some(effect) = node.find("effect", script.src()) {
            walk::block(self, script, &at.within(Scope::Leader(leader)), effect);
        }
    }

    /// The leader `value` names by event target, which is noted as wanted when nothing followed
    /// made them.
    fn leader_named(&mut self, value: &str) -> Option<usize> {
        let target = target_name(value)?;
        match self.world.targets.get(target) {
            Some(Thing::Leader(leader)) => Some(*leader),
            Some(Thing::Species(_)) => None,
            None => {
                if let Some(hire) = &mut self.hire {
                    once(&mut hire.wanted, target.to_owned());
                }
                None
            }
        }
    }

    fn hires(&mut self, leader: usize) {
        if let Some(hire) = &mut self.hire {
            hire.leader.get_or_insert(leader);
        }
    }

    fn save_target(&mut self, at: &At, key: &str, name: String) {
        let thing = match at.scope {
            Scope::Leader(leader) => {
                let made = &mut self.world.leaders[leader];
                if key == SAVES_TARGET[0] && made.target.as_ref() != Some(&name) {
                    made.unsure |= at.conditional_for(made.branch);
                    made.target = Some(name.clone());
                }
                Thing::Leader(leader)
            }
            Scope::Species(species) => {
                let mut all = vec![species];
                if let (true, Some(Thing::Species(held))) =
                    (at.conditional(), self.world.targets.get(&name))
                {
                    all.splice(0..0, held.iter().copied());
                }
                Thing::Species(all)
            }
            _ => return,
        };
        self.world.targets.insert(name, thing);
    }

    /// Read what `key` does to leader `leader`; `false` when nothing here knows it.
    fn on_leader(
        &mut self,
        script: &Script<'_>,
        at: &At,
        leader: usize,
        statement: &Statement<'_>,
    ) -> bool {
        let Statement { key, value, node } = *statement;
        let hiring = self.hire.is_some();
        let making = self.making == Some(leader);
        let made = &mut self.world.leaders[leader];
        let sure = !at.conditional_for(made.branch);
        let fixed = fixed(value.map(str::to_owned));
        let number = || script.number_of(value?);
        match key {
            "add_trait" => {
                let key = match value {
                    Some(_) => fixed,
                    None => self::fixed(script.field(node, "trait")),
                };
                match key {
                    Some(key) if made.traits.contains(&key) => {}
                    Some(key) if sure => made.traits.push(key),
                    _ => made.unsure = true,
                }
            }
            "remove_trait" if sure => {
                made.traits.retain(|held| Some(held.as_str()) != value);
            }
            "set_age" if sure => {
                let age = number().map(whole);
                made.unsure |= age.is_none();
                made.ages = age.map(|age| LeaderAges { min: age, max: age });
            }
            "set_skill" if sure => made.set_level(number()),
            "add_skill" if sure => {
                made.set_level(number().map(|more| f64::from(made.level) + more));
            }
            "set_immortal" if sure => made.immortal = value == Some("yes"),
            "remove_all_traits" if sure => made.traits.clear(),
            "change_leader_portrait" if sure => {
                let portrait = Portrait::read(value.map(str::to_owned));
                for species in &mut made.species {
                    species.portrait.clone_from(&portrait);
                }
            }
            "set_gender" if sure => made.gender = fixed,
            "set_name" if sure => made.name = fixed,
            "change_leader_class" if sure => made.class = fixed,
            "change_background_ethic" if sure => made.ethic = fixed,
            "change_background_ethic" => {
                made.ethic = None;
                return false;
            }
            "remove_trait"
            | "remove_all_traits"
            | "set_age"
            | "set_skill"
            | "add_skill"
            | "set_immortal"
            | "set_gender"
            | "set_name"
            | "change_leader_class"
            | "change_leader_portrait" => made.unsure = true,
            "set_leader_flag" => match fixed {
                Some(flag) if sure => {
                    if hiring && !making && !made.flags.contains(&flag) {
                        once(&mut made.hired_flags, flag.clone());
                    }
                    once(&mut made.flags, flag);
                }
                _ => return false,
            },
            // The scripts mark a leader for a day to get a trait past a restriction.
            "set_timed_leader_flag" if script.number(node, "days").is_some_and(|d| d <= 1.0) => {}
            "remove_leader_flag" => made.flags.retain(|held| Some(held.as_str()) != value),
            "set_variable" | "change_variable" => {
                if script.field(node, "which").as_deref() != Some(NEW_LEADER) {
                    made.variables = true;
                }
            }
            // The one the window showed, whose copy was hired.
            "kill_leader" => {}
            "set_owner" => {
                if hiring {
                    self.hires(leader);
                }
            }
            "exile_leader_as" => {
                if let Some(name) = fixed {
                    self.world.targets.insert(name, Thing::Leader(leader));
                }
            }
            _ => return false,
        }
        true
    }

    /// Read what `key` does as the leader is hired, wherever it stands; `false` when nothing
    /// here knows it.
    fn on_hire(
        &mut self,
        script: &Script<'_>,
        at: &At,
        statement: &Statement<'_>,
        hire: &mut Hire,
    ) -> bool {
        let Statement { key, value, node } = *statement;
        let plain = value.filter(|flag| !named_by_scope(flag));
        match key {
            "create_fleet" | "create_ship" => {
                hire.ship = true;
            }
            "add_deposit" => match plain {
                Some(kind) if at.scope == Scope::Capital && !at.conditional() => {
                    hire.deposits.push(kind.to_owned());
                }
                _ => hire.state = true,
            },
            "change_variable" if is_one_of(&COUNTERS, script.field(node, "which")) => {}
            _ if at.scope == Scope::Empire && self.changes_variable(key) => {
                hire.variables.read(script, key, node, at.conditional());
            }
            "set_timed_country_flag" if is_one_of(&OFFER_FLAGS, script.field(node, "flag")) => {}
            "clear_global_event_target"
                if value.is_some_and(|name| {
                    matches!(self.world.targets.get(name), Some(Thing::Leader(_)))
                }) => {}
            "set_global_flag" => match plain {
                Some(flag) => {
                    if !hire.set.iter().any(|(held, _)| held == flag) {
                        hire.set.push((flag.to_owned(), at.conditional()));
                    }
                }
                None => return false,
            },
            "remove_global_flag" => match plain {
                Some(flag) => match hire.set.iter().position(|(held, _)| held == flag) {
                    Some(set) if at.conditional() => hire.set[set].1 = true,
                    Some(set) => hire.undone.push(hire.set.remove(set).0),
                    None => hire.cleared.push((flag.to_owned(), at.conditional())),
                },
                None => return false,
            },
            "set_country_flag" if at.scope == Scope::Empire => match plain {
                Some(flag) => {
                    let mut held = hire.country_flags.iter_mut();
                    match held.find(|(held, _)| held == flag) {
                        Some((_, conditional)) => *conditional &= at.conditional(),
                        None => hire.country_flags.push((flag.to_owned(), at.conditional())),
                    }
                }
                None => return false,
            },
            "remove_country_flag" => hire
                .country_flags
                .retain(|(held, _)| Some(held.as_str()) != value),
            _ if STARTS.contains(&key) => hire.story = true,
            _ if key.ends_with("_event") => {
                let id = script
                    .field(node, "id")
                    .or_else(|| value.map(str::to_owned));
                let days = script.number(node, "days");
                let later = script.field(node, "days").is_some();
                let Some(id) = id else {
                    return true;
                };
                if let Some(flags) = self.only_flags(&id).filter(|_| !later) {
                    for line in flags {
                        once(&mut hire.left_out, line);
                    }
                } else {
                    hire.story = true;
                    let leader = match at.scope {
                        Scope::Leader(leader) => Some(leader),
                        _ => None,
                    };
                    if let Some(days) = days
                        && key == "country_event"
                        && at.scope == Scope::Empire
                        && !at.conditional()
                    {
                        hire.waiting.push(PendingEvent {
                            event: id.clone(),
                            days: whole(days),
                        });
                    }
                    hire.fired.push(Fired { id, leader, later });
                }
            }
            _ if GRANTS.contains(&key) || OF_THE_OFFER.contains(&key) => {}
            _ => return false,
        }
        true
    }

    /// Note what a statement before the hire leaves in the save, or say what an add can't write.
    fn before_hire(&mut self, script: &Script<'_>, at: &At, statement: &Statement<'_>) {
        let Statement { key, value, .. } = *statement;
        let mut before = std::mem::take(&mut self.world.before);
        let elsewhere = key == "add_deposit" && (at.scope != Scope::Capital || at.conditional());
        if elsewhere || !self.on_hire(script, at, statement, &mut before) {
            once(
                &mut before.left_out,
                when(said(key, value), at.conditional()),
            );
        }
        self.world.before = before;
    }

    /// The country flags event `id` sets and removes that not every hire does, said as the
    /// script says them, when it does nothing else and is unseen; an event no script defines
    /// does nothing at all.
    fn only_flags(&self, id: &str) -> Option<Vec<String>> {
        let scripts = &self.gd.scripts;
        let mut flags = Vec::new();
        let Some(loc) = scripts.event(id) else {
            return Some(flags);
        };
        let parsed = scripts.parsed(&loc.file)?;
        let event = parsed.at(loc.offset)?;
        let hidden = event.find("hide_window", &parsed.src);
        let mut only = hidden.and_then(|n| n.scalar_str(&parsed.src)) == Some("yes");
        let script = script_of(self.gd, &parsed);
        for block in EFFECT_BLOCKS {
            for effects in event.find_all(block, &parsed.src) {
                walk::scan(&script, effects, Some(scripts), &mut |statement| {
                    let Statement { key, value, .. } = *statement;
                    match key {
                        "set_country_flag" | "remove_country_flag" => {
                            if value.is_none_or(|flag| !OFFER_FLAGS.contains(&flag)) {
                                once(&mut flags, said(key, value));
                            }
                            Scan::Skip
                        }
                        _ if is_guard(key) => Scan::Skip,
                        _ if keeps_scope(key)
                            || SCOPES.contains(&key.trim_end_matches('?'))
                            || scripts.effect(key).is_some() =>
                        {
                            Scan::Enter
                        }
                        _ => {
                            only = false;
                            Scan::Stop
                        }
                    }
                });
            }
        }
        only.then_some(flags)
    }

    fn leave_out(&mut self, script: &Script<'_>, at: &At, statement: &Statement<'_>) {
        let Statement { key, value, node } = *statement;
        let named = NAMED_BY
            .iter()
            .filter(|_| value.is_none())
            .find_map(|field| script.field(node, field));
        let line = said(key, value.or(named.as_deref()));
        let conditional = match (&self.hire, at.scope) {
            (None, Scope::Leader(leader)) => at.conditional_for(self.world.leaders[leader].branch),
            _ => at.conditional(),
        };
        let line = when(line, conditional);
        match (&mut self.hire, at.scope) {
            (Some(hire), _) => once(&mut hire.left_out, line),
            (None, Scope::Leader(leader)) => {
                once(&mut self.world.leaders[leader].left_out, line);
            }
            _ => {}
        }
    }
}

/// Each statement of `node` its parameter blocks keep: its key, empty for a bare value, and its
/// value, `None` for a block.
pub(super) fn fields<'n>(
    script: &Script<'_>,
    node: &'n Node,
) -> Vec<(String, Option<String>, &'n Node)> {
    script
        .children(node)
        .into_iter()
        .map(|kept| {
            let key = script.key(kept.node).unwrap_or_default().into_owned();
            let value = script.kept_value(&kept).map(|value| value.into_owned());
            (key, value, kept.node)
        })
        .collect()
}

impl Visitor for Reader<'_> {
    type At = At;
    type Chain = ();

    fn branch(&mut self, script: &Script<'_>, at: &At, _: Branch, node: &Node, _: &mut ()) -> Flow {
        if !self.reads_on() {
            return Flow::Break;
        }
        let at = self.sometimes(at);
        walk::block(self, script, &at, node);
        Flow::Go
    }

    fn statement(&mut self, script: &Script<'_>, at: &At, statement: Statement<'_>) -> Flow {
        if !self.reads_on() {
            return Flow::Break;
        }
        let Statement { key, value, node } = statement;
        match key {
            "hidden_effect" => {
                walk::block(self, script, at, node);
            }
            "random_list" | "locked_random_list" => {
                let within = self.world.cases.get(&at.branch).cloned();
                let at_list = self.sometimes(at);
                let own = Case {
                    list: at_list.branch,
                    barred: Vec::new(),
                };
                let alone = within.or_else(|| (!at.conditional()).then_some(own));
                self.world
                    .cases
                    .extend(alone.map(|case| (at_list.branch, case)));
                walk::block(self, script, &at_list, node);
            }
            "random" | "while" => {
                let at = self.sometimes(at);
                walk::block(self, script, &at, node);
            }
            "switch" => {
                for (key, _, case) in fields(script, node) {
                    if key != "trigger" {
                        let at = self.sometimes(at);
                        walk::block(self, script, &at, case);
                    }
                }
            }
            _ if TOLD.contains(&key) => {}
            // One case of a random list.
            _ if key.parse::<f64>().is_ok() => {
                let list = self.world.cases.get(&at.branch).cloned();
                let at = self.sometimes(at);
                if let (Some(mut case), Some(barred)) = (list, barred(script, node)) {
                    case.barred.extend(barred);
                    self.world.cases.insert(at.branch, case);
                }
                walk::block(self, script, &at, node);
            }
            "create_species" => self.create_species(script, at, node),
            "create_leader" => {
                let leader = self.create_leader(script, at, node);
                self.hires(leader);
            }
            "clone_leader" => self.clone_leader(script, at, node),
            "assign_leader" | "set_leader" => {
                if let Some(leader) = self.leader_named(value.unwrap_or_default()) {
                    self.hires(leader);
                }
                if let Some(hire) = &mut self.hire {
                    hire.ship = true;
                }
            }
            _ if SAVES_TARGET.contains(&key) => {
                if let Some(name) = value {
                    self.save_target(at, key, name.to_owned());
                }
            }
            _ => self.other(script, at, &statement),
        }
        Flow::Go
    }
}

impl Reader<'_> {
    /// A statement that makes, names or hires no leader.
    fn other(&mut self, script: &Script<'_>, at: &At, statement: &Statement<'_>) {
        let Statement { key, node, .. } = *statement;
        self.put_away |= PUTS_AWAY.contains(&key);
        if let Scope::Leader(leader) = at.scope
            && self.on_leader(script, at, leader, statement)
        {
            return;
        }
        if let Some(mut hire) = self.hire.take() {
            let known = self.on_hire(script, at, statement, &mut hire);
            self.hire = Some(hire);
            if known {
                // What a new ship's own effect does tells whom it carries.
                if let ("create_fleet", Some(effect)) = (key, node.find("effect", script.src())) {
                    walk::block(self, script, &at.within(Scope::Other), effect);
                }
                return;
            }
        }
        let counts = at.scope == Scope::Empire && self.changes_variable(key);
        if self.hire.is_none() && (counts || KEPT.contains(&key)) {
            self.before_hire(script, at, statement);
            return;
        }
        if let Some(mut scope) = self.scope_of(at, key) {
            if at.scope == Scope::Empire && is_capital(script, key, node) {
                scope = Scope::Capital;
            }
            if node.scalar_span().is_none() {
                let hands_over =
                    scope == Scope::Other && node.find("set_owner", script.src()).is_some();
                if hands_over {
                    self.leader_named(key);
                }
                walk::block(self, script, &at.within(scope), node);
            }
            return;
        }
        if !self.calls.iter().any(|call| call == key) {
            let scripts = Arc::clone(&self.gd.scripts);
            self.calls.push(key.to_owned());
            let followed = walk::follow(self, &scripts, script, at, key, node);
            self.calls.pop();
            if followed {
                return;
            }
        }
        self.leave_out(script, at, statement);
    }
}
