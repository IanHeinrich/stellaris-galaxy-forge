//! What the game's scripts do to a pre-FTL civilisation, read from the install and the playset
//! for [`Op::SetPreFtlAge`] and [`Op::DeletePreFtl`].
//!
//! [`SET_AGE`] is replayed on the country with the age passed as it is called with one: the
//! flags it takes and sets, the government and the flag it gives, and the deposits it adds at
//! the capital. [`NUKE`] is replayed on the homeworld: the class it changes to, the deposits it
//! adds and the flags it sets. An `if` is judged by the country's government and the planet's class
//! and a `switch` by the country's flags, so an age a mod adds to the scripts is read as the
//! base game's are. The buildings both draw or clear are left alone, and so is what
//! [`SKIPPED`] lists. Whatever else the scripts do is said beside the op rather than written.

use sgf_core::cst::{self, Node};
use sgf_core::entity::{get_government, get_planet_page};
use sgf_core::ops::{
    EmpireFlag, Op, PreFtlAgeStart, PreFtlGovernment, PreFtlRemains, TECH_PROGRESS_SITUATION,
    TombWorld,
};
use sgf_core::projections::galaxy::CountryNode;
use sgf_core::session::Session;
use sgf_core::views::government::EmpireGovernment;

use crate::GameData;
use crate::condition::{Condition, Subject};
use crate::empires::requirements::{Empire, Holding};
use crate::install::script::Names;
use crate::install::walk::{self, Branch, Flow, Script, Statement, Visitor, said};
use crate::registries::governments::Assigned;
use crate::registries::planet_classes::PlanetClassDef;
use crate::registries::scripted_triggers::ScriptedTriggers;
use crate::scripts::scope::{CHANCE_FIELDS, FlagVerb, Wrapper, planet_flag, wrapper};

/// The scripted effect that sets a pre-FTL country's age.
const SET_AGE: &str = "set_pre_ftl_age_effect";
/// Its parameter, the age.
const AGE: &str = "PRE_FTL_AGE";
/// The scripted effect of a pre-FTL civilisation that destroys itself.
const NUKE: &str = "nuke_pre_ftls_effect";

/// What the replays leave out on purpose: the buildings, which stay as they are; the colony,
/// which the op itself takes; and the roll of a planet's features.
const SKIPPED: [&str; 5] = [
    "add_building",
    "remove_all_buildings",
    "remove_building",
    "destroy_colony",
    "reroll_planet",
];

/// An edit of a pre-FTL civilisation, and what the game's scripts would do that it leaves out.
#[derive(Debug, Clone, PartialEq)]
pub struct PreFtlEdit {
    pub op: Op,
    /// Said as the scripts say it, each once.
    pub left_out: Vec<String>,
}

impl GameData {
    /// [`Op::SetPreFtlAge`] moving country `country` to `age`, with what the playset's scripts
    /// bring with that age. An age they do not know brings what they do for every age.
    pub fn set_pre_ftl_age(&self, s: &Session, country: u32, age: &str) -> PreFtlEdit {
        let mut replay = Replay::new(self, s, country);
        replay.age = Some(age.to_owned());
        let call = format!("{SET_AGE} = {{ {AGE} = {age} }}");
        replay.run(SET_AGE, &call, Scope::Country);
        let mut left_out = std::mem::take(&mut replay.left_out);
        if replay.start.government.is_none() && replay.start.flag.is_none() {
            left_out.push(format!("{SET_AGE} gives no government or flag for {age}"));
        }
        if let Some(mut government) = replay.start.government.take() {
            let civics = government.civics.join(" and ");
            match replay.assigned(&government, s.graph().player_country) {
                Assigned::Type(def) => government.kind = Some(def.key.clone()),
                Assigned::Unsure(def) => left_out.push(format!(
                    "a new government type: {} may fit {civics}",
                    def.key
                )),
                Assigned::None => {
                    left_out.push(format!("a new government type: {civics} fit none"));
                }
            }
            replay.start.government = Some(government);
        }
        if !s
            .save("errors.doing.change_pre_ftl")
            .and_then(|save| save.progresses(country))
            .unwrap_or(false)
        {
            left_out.push(format!(
                "start_situation {TECH_PROGRESS_SITUATION}: the country has none, so it stays at {age}"
            ));
        }
        let mut start = replay.start;
        start.flags.retain(|flag| flag != age);
        if replay.homeworld.is_none() && !start.deposits.is_empty() {
            let kinds = std::mem::take(&mut start.deposits);
            left_out.extend(kinds.iter().map(|kind| format!("add_deposit {kind}")));
        }
        PreFtlEdit {
            op: Op::SetPreFtlAge {
                country,
                age: age.to_owned(),
                name: self.loc.get(age),
                start,
            },
            left_out,
        }
    }

    /// [`Op::DeletePreFtl`] taking country `country`, leaving its homeworld as it is or, with
    /// `tomb_world`, as a civilisation that destroys itself leaves one.
    pub fn delete_pre_ftl(&self, s: &Session, country: u32, tomb_world: bool) -> PreFtlEdit {
        if !tomb_world {
            return PreFtlEdit {
                op: Op::DeletePreFtl {
                    country,
                    leave: PreFtlRemains::Planet,
                },
                left_out: Vec::new(),
            };
        }
        let mut replay = Replay::new(self, s, country);
        replay.run(NUKE, &format!("{NUKE} = yes"), Scope::Homeworld);
        PreFtlEdit {
            op: Op::DeletePreFtl {
                country,
                leave: PreFtlRemains::TombWorld(replay.world),
            },
            left_out: replay.left_out,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scope {
    Country,
    Homeworld,
}

#[derive(Debug, Clone, Copy)]
struct At {
    scope: Scope,
    /// What stands here runs only when a condition the replay cannot judge holds.
    conditional: bool,
}

/// What the earlier branches of an `if` chain leave for the next.
#[derive(Default)]
struct Chain {
    /// One of them ran, whatever the unjudged ones before it did.
    taken: bool,
    /// One of them may have run.
    unsure: bool,
}

struct Replay<'a> {
    gd: &'a GameData,
    country: Option<&'a CountryNode>,
    government: Option<EmpireGovernment>,
    homeworld: Option<u32>,
    /// What the install says of the homeworld's class.
    class: Option<&'a PlanetClassDef>,
    age: Option<String>,
    start: PreFtlAgeStart,
    world: TombWorld,
    left_out: Vec<String>,
}

impl<'a> Replay<'a> {
    fn new(gd: &'a GameData, s: &'a Session, country: u32) -> Self {
        let homeworld = s
            .save("errors.doing.change_pre_ftl")
            .and_then(|save| save.capital_planet(country))
            .ok()
            .flatten();
        let page = homeworld.and_then(|planet| get_planet_page(s.doc(), planet).ok());
        Self {
            gd,
            country: s.graph().countries.iter().find(|c| c.id == country),
            government: get_government(s.doc(), country).ok().flatten(),
            homeworld,
            class: page.and_then(|page| gd.planet_classes.get(&page.class)),
            age: None,
            start: PreFtlAgeStart::default(),
            world: TombWorld::default(),
            left_out: Vec::new(),
        }
    }

    /// Replay scripted effect `effect` as the text `call` calls it on `scope`.
    fn run(&mut self, effect: &str, call: &str, scope: Scope) {
        let gd = self.gd;
        let src = call.as_bytes();
        let at = At {
            scope,
            conditional: false,
        };
        let followed = cst::parse(src, 0).is_ok_and(|root| {
            let names = Names::of_file(root.children(), src, gd.variables.clone());
            let script = Script::of_file(src, names);
            root.children()
                .first()
                .is_some_and(|node| walk::follow(self, &gd.scripts, &script, &at, effect, node))
        });
        if !followed {
            self.leave_out(&at, &format!("{effect}, which the playset does not define"));
        }
    }

    fn leave_out(&mut self, at: &At, what: &str) {
        let line = match at.conditional {
            true => format!("{what} behind a condition"),
            false => what.to_owned(),
        };
        if !self.left_out.contains(&line) {
            self.left_out.push(line);
        }
    }

    /// Whether the country holds `flag` where the replay stands.
    fn holds(&self, flag: &str) -> bool {
        let of_age = self.country.and_then(|c| c.preftl_age.as_deref()) == Some(flag);
        let held = self
            .country
            .is_some_and(|c| c.flags.iter().any(|held| held.name == flag));
        let cleared = of_age || self.start.cleared_flags.iter().any(|f| f == flag);
        self.start.flags.iter().any(|f| f == flag) || (held && !cleared)
    }

    /// The type the country has once governed as `new` says; it is an AI's unless it is `player`.
    fn assigned(&self, new: &PreFtlGovernment, player: Option<u32>) -> Assigned<'a> {
        let (Some(country), Some(held)) = (self.country, self.government.clone()) else {
            return Assigned::None;
        };
        self.gd.governments.assigned(&Ruled {
            replay: self,
            government: EmpireGovernment {
                authority: new.authority.clone().or(held.authority),
                civics: new.civics.clone(),
                ..held
            },
            ai: player != Some(country.id),
        })
    }

    /// Walk the case of a `switch` the country's flags or the age pick, or its `default`.
    fn switch(&mut self, script: &Script<'_>, at: &At, node: &Node) {
        let trigger = script.field(node, "trigger").unwrap_or_default();
        let cases = || {
            node.children().iter().filter_map(|case| {
                let key = script.key(case)?;
                (key != "trigger").then_some((key, case))
            })
        };
        let picks = |key: &str| match trigger.as_str() {
            "has_country_flag" => Some(self.holds(key)),
            "has_pre_ftl_age" => Some(self.age.as_deref() == Some(key)),
            _ => None,
        };
        if picks("").is_none() {
            let inner = At {
                conditional: true,
                ..*at
            };
            for (_, case) in cases() {
                walk::block(self, script, &inner, case);
            }
            return;
        }
        let picked = cases()
            .find(|(key, _)| key != "default" && picks(key) == Some(true))
            .or_else(|| cases().find(|(key, _)| key == "default"));
        if let Some((_, case)) = picked {
            walk::block(self, script, at, case);
        }
    }

    /// Read what `key` writes on the country; what of it the op cannot write, else `None`.
    fn on_country(
        &mut self,
        script: &Script<'_>,
        key: &str,
        value: Option<&str>,
        node: &Node,
    ) -> Option<String> {
        let start = &mut self.start;
        match (key, value) {
            ("remove_country_flag", Some(flag)) => {
                start.flags.retain(|set| set != flag);
                push(&mut start.cleared_flags, flag);
            }
            ("set_country_flag", Some(flag)) if !flag.contains(['@', '$', '[']) => {
                push(&mut start.flags, flag);
            }
            ("set_pre_ftl_age", Some(age)) if self.age.as_deref() == Some(age) => {}
            ("start_situation", _)
                if script.field(node, "type").as_deref() == Some(TECH_PROGRESS_SITUATION) => {}
            ("change_government", None) => {
                let src = script.src();
                let civics = node.find("civics", src).map_or_else(Vec::new, |civics| {
                    civics
                        .find_all("civic", src)
                        .filter_map(|civic| Some(script.value(civic)?.into_owned()))
                        .collect()
                });
                let authority = script
                    .field(node, "authority")
                    .filter(|authority| authority != "random");
                if civics.is_empty() {
                    return Some(format!("{key} with no civics"));
                }
                start.government = Some(PreFtlGovernment {
                    kind: None,
                    authority,
                    civics,
                });
            }
            ("change_country_flag", None) => match empire_flag(script, node) {
                Some(flag) => start.flag = Some(flag),
                None => return Some(format!("{key} with no whole flag")),
            },
            _ => return Some(said(key, value)),
        }
        None
    }

    /// Read what `key` writes on the homeworld; what of it the op cannot write, else `None`.
    fn on_homeworld(&mut self, key: &str, value: Option<&str>) -> Option<String> {
        let nuked = self.age.is_none();
        let deposits = match nuked {
            true => &mut self.world.deposits,
            false => &mut self.start.deposits,
        };
        match (key, value) {
            ("add_deposit", Some(kind)) => deposits.push(kind.to_owned()),
            (_, Some(flag))
                if nuked
                    && planet_flag(key) == Some(FlagVerb::Set)
                    && !flag.contains(['@', '$', '[']) =>
            {
                push(&mut self.world.flags, flag);
            }
            ("change_pc", Some(class)) if nuked => match self.gd.planet_class_rule(class) {
                Some(rule) => self.world.class = Some(rule),
                None => return Some(said(key, value)),
            },
            _ => return Some(said(key, value)),
        }
        None
    }
}

/// The flag a `change_country_flag` gives, when it gives its emblem, background and first two
/// colours.
fn empire_flag(script: &Script<'_>, node: &Node) -> Option<EmpireFlag> {
    let src = script.src();
    let icon = node.find("icon", src)?;
    let colours = node.find("colors", src)?;
    let mut colours = colours
        .children()
        .iter()
        .filter_map(|colour| script.value(colour));
    Some(EmpireFlag {
        icon_category: script.field(icon, "category")?,
        icon_file: script.field(icon, "file")?,
        background: script.field(node.find("background", src)?, "file")?,
        primary: colours.next()?.into_owned(),
        secondary: colours.next()?.into_owned(),
    })
}

fn push(list: &mut Vec<String>, item: &str) {
    if !list.iter().any(|held| held == item) {
        list.push(item.to_owned());
    }
}

/// The country or its homeworld, as a `limit` judges it.
struct Judged<'a, 'r> {
    replay: &'r Replay<'a>,
    scope: Scope,
}

impl Subject for Judged<'_, '_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        let replay = self.replay;
        match (self.scope, leaf) {
            (Scope::Country, Condition::Is(key, flag)) if key == "has_country_flag" => {
                Some(replay.holds(flag))
            }
            (Scope::Country, Condition::Is(key, value)) => {
                let gd = replay.gd;
                Empire::new(replay.government.as_ref()?, &gd.species_classes)
                    .meets(&gd.civics, key, value)
            }
            (Scope::Country, Condition::CountryType(kind)) => {
                Some(&replay.country?.country_type == kind)
            }
            (Scope::Homeworld, Condition::Call(name, want)) if name == "is_artificial" => {
                Some(replay.class?.artificial == *want)
            }
            (Scope::Homeworld, Condition::PlanetClass(key)) => Some(&replay.class?.key == key),
            _ => None,
        }
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        Some(&self.replay.gd.scripted_triggers)
    }
}

/// A country with the government an age gives it, as a type of government judges one.
struct Ruled<'a, 'r> {
    replay: &'r Replay<'a>,
    government: EmpireGovernment,
    ai: bool,
}

impl Subject for Ruled<'_, '_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        let gd = self.replay.gd;
        let empire = Empire::new(&self.government, &gd.species_classes);
        match leaf {
            Condition::Is(key, flag) if key == "has_country_flag" => Some(self.replay.holds(flag)),
            Condition::Is(key, value) => empire.meets(&gd.civics, key, value),
            Condition::CountryType(kind) => empire.holds(Holding::CountryType, kind),
            Condition::Call(name, want) if name == "is_ai" => Some(self.ai == *want),
            _ => None,
        }
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        Some(&self.replay.gd.scripted_triggers)
    }
}

impl Visitor for Replay<'_> {
    type At = At;
    type Chain = Chain;

    fn branch(
        &mut self,
        script: &Script<'_>,
        at: &At,
        _: Branch,
        node: &Node,
        chain: &mut Chain,
    ) -> Flow {
        if chain.taken {
            return Flow::Go;
        }
        let holds = match node.find("limit", script.src()) {
            Some(limit) => Condition::in_walk(limit, script).evaluate(&Judged {
                replay: self,
                scope: at.scope,
            }),
            None => Some(true),
        };
        if holds != Some(false) {
            let inner = At {
                conditional: at.conditional || chain.unsure || holds.is_none(),
                ..*at
            };
            walk::block(self, script, &inner, node);
        }
        chain.taken = holds == Some(true);
        chain.unsure |= holds.is_none();
        Flow::Go
    }

    fn statement(&mut self, script: &Script<'_>, at: &At, statement: Statement<'_>) -> Flow {
        let Statement { key, value, node } = statement;
        let gd = self.gd;
        match wrapper(key) {
            Some(Wrapper::Guard | Wrapper::Text) => return Flow::Go,
            Some(Wrapper::Same) => {
                walk::block(self, script, at, node);
                return Flow::Go;
            }
            Some(Wrapper::Chance) => {
                let inner = At {
                    conditional: true,
                    ..*at
                };
                walk::block(self, script, &inner, node);
                return Flow::Go;
            }
            Some(Wrapper::Branch) | None => {}
        }
        match key {
            _ if SKIPPED.contains(&key) || CHANCE_FIELDS.contains(&key) => {}
            "switch" => self.switch(script, at, node),
            "capital_scope" if at.scope == Scope::Country => {
                let inner = At {
                    scope: Scope::Homeworld,
                    ..*at
                };
                walk::block(self, script, &inner, node);
            }
            _ if walk::follow(self, &gd.scripts, script, at, key, node) => {}
            _ if at.conditional => self.leave_out(at, &said(key, value)),
            _ => {
                let unwritten = match at.scope {
                    Scope::Country => self.on_country(script, key, value, node),
                    Scope::Homeworld => self.on_homeworld(key, value),
                };
                if let Some(unwritten) = unwritten {
                    self.leave_out(at, &unwritten);
                }
            }
        }
        Flow::Go
    }
}
