//! Which technologies the game can offer an empire, and what stands in the way of the others.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use sgf_core::ops::ResearchArea;
use sgf_core::session::Session;
use sgf_core::views::government::EmpireGovernment;
use sgf_core::views::technologies::{EmpirePast, EmpireTechnologies};
use ts_rs::TS;

use crate::GameData;
use crate::condition::{COUNCIL_TRAIT, Comparison, Condition, OWNED_PLANETS, Subject};
use crate::empires::requirements::{Empire, Holding};
use crate::empires::technology_chances::Circumstances;
use crate::generate::layouts::SaveFacts;
use crate::registries::scripted_triggers::ScriptedTriggers;
use crate::registries::technologies::{Repeats, Technologies, TechnologyDef, TechnologySwap};

/// How deep a reason is looked for through the scripted triggers a condition calls.
const MAX_DEPTH: usize = 8;

/// An empire as the conditions of the technologies judge it.
pub struct Researcher<'a> {
    gd: &'a GameData,
    government: Option<&'a EmpireGovernment>,
    past: &'a EmpirePast,
    save: &'a SaveFacts,
    galaxy_flags: HashSet<&'a str>,
    ai: bool,
    held: HashMap<&'a str, u32>,
    now: Circumstances,
}

/// A kind of species that founds empires, which the game's scripts ask for by a trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Founders {
    IndividualMachines,
    Lithoids,
    Infernals,
}

impl Founders {
    fn asked_by(trigger: &str) -> Option<Self> {
        Some(match trigger {
            "is_individual_machine" => Self::IndividualMachines,
            "is_lithoid_empire" => Self::Lithoids,
            "is_infernal_empire" => Self::Infernals,
            _ => return None,
        })
    }
}

/// Why a technology's `potential` leaves an empire out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Barred {
    /// It lacks every one of these, each by key.
    Lacks(Vec<String>),
    /// It has this, by key.
    Has(String),
    Dlc(String),
    WithoutDlc(String),
    /// It is nomadic, or for `true` is not.
    Nomadic(bool),
    /// Its ships are of this category, or for `true` are not.
    Ships(String, bool),
    /// These did not found it, or for `false` did.
    FoundedBy(Founders, bool),
    /// It owns too many planets, or too few.
    Planets,
    /// It is another kind of country.
    OtherCountry,
    /// Something that happens as the game is played has not, or for `false` has.
    Event(bool),
    /// Anything else, by the key the files write.
    Other(String),
}

impl<'a> Researcher<'a> {
    /// Save country `id` of `session`, with what else is read of it.
    pub fn new(
        gd: &'a GameData,
        session: &'a Session,
        id: u32,
        government: Option<&'a EmpireGovernment>,
        past: &'a EmpirePast,
        technologies: &'a EmpireTechnologies,
        save: &'a SaveFacts,
    ) -> Self {
        let graph = session.graph();
        Self {
            gd,
            government,
            past,
            save,
            galaxy_flags: (graph.global_flags.iter())
                .map(|flag| flag.name.as_str())
                .collect(),
            ai: !graph.player_countries.contains(&id),
            now: Circumstances::read(session, id),
            held: (technologies.technologies.iter())
                .map(|held| (held.technology.as_str(), held.level))
                .collect(),
        }
    }

    pub fn level(&self, technology: &str) -> u32 {
        self.held.get(technology).copied().unwrap_or(0)
    }

    pub fn holds(&self, technology: &str) -> bool {
        self.level(technology) > 0
    }

    /// What `def` is to the empire instead of itself.
    pub fn swap<'d>(&self, def: &'d TechnologyDef) -> Option<&'d TechnologySwap> {
        (def.swaps.iter()).find(|swap| swap.when.evaluate(self) == Some(true))
    }

    /// Whether the empire starts with `def`, as far as the save says.
    pub fn starts_with(&self, def: &TechnologyDef) -> bool {
        (def.start.as_ref()).is_some_and(|start| start.evaluate(self) != Some(false))
    }

    fn empire(&self) -> Option<Empire<'_>> {
        Some(Empire::new(
            self.government?,
            &self.gd.empires.species_classes,
        ))
    }

    fn ships(&self, category: &str) -> Option<bool> {
        let culture = self.government?.graphical_culture.as_deref()?;
        let kinds = &self
            .gd
            .structures
            .graphical_cultures
            .get(culture)?
            .ship_kinds;
        Some(kinds.iter().any(|kind| kind == category))
    }

    /// Why `condition` does not hold for the empire; empty where nothing it says is known to fail.
    pub fn barred(&self, condition: &Condition) -> Vec<Barred> {
        let mut found = Vec::new();
        self.explain(condition, true, 0, &mut found);
        found
    }

    /// Hand to `out` why `condition` is not `want`, which is known.
    fn explain(&self, condition: &Condition, want: bool, depth: usize, out: &mut Vec<Barred>) {
        let wrong = |item: &&Condition| item.evaluate(self) == Some(!want);
        match condition {
            _ if condition.evaluate(self) != Some(!want) || depth > MAX_DEPTH => {}
            Condition::Not(inner) => self.explain(inner, !want, depth, out),
            // Every one of these that fails keeps it out.
            Condition::All(items) if want => {
                for item in items.iter().filter(wrong) {
                    self.explain(item, want, depth, out);
                }
            }
            Condition::Any(items) if !want => {
                for item in items.iter().filter(wrong) {
                    self.explain(item, want, depth, out);
                }
            }
            // Any one of these would do.
            Condition::All(items) | Condition::Any(items) => {
                let ways = items.iter().map(|item| {
                    let mut way = Vec::new();
                    self.explain(item, want, depth, &mut way);
                    way
                });
                for reason in either(ways.filter(|way| !way.is_empty()).collect()) {
                    push(out, reason);
                }
            }
            Condition::If { limit, then, other } => match limit.evaluate(self) {
                Some(true) => self.explain(then, want, depth, out),
                Some(false) => self.explain(other, want, depth, out),
                None => {}
            },
            Condition::Call(name, asked) => {
                let want = want == *asked;
                match self.gd.scripted_triggers.get(name) {
                    Some(called) if self.known_trigger(name).is_none() => {
                        self.explain(&called.condition, want, depth + 1, out);
                    }
                    _ if name == "is_nomadic" => push(out, Barred::Nomadic(want)),
                    _ => push(
                        out,
                        Founders::asked_by(name).map_or_else(
                            || Barred::Other(name.clone()),
                            |founders| Barred::FoundedBy(founders, want),
                        ),
                    ),
                }
            }
            // A scope that is there says nothing of why.
            Condition::Exists(_) => {}
            leaf => push(out, reason(leaf, want)),
        }
    }
}

fn push(out: &mut Vec<Barred>, reason: Barred) {
    if !out.contains(&reason) {
        out.push(reason);
    }
}

/// The reasons of several ways in, any of which would do: what they lack as one list where that
/// is all each lacks, else the way that asks least.
fn either(ways: Vec<Vec<Barred>>) -> Vec<Barred> {
    let lacked: Option<Vec<String>> = (ways.iter())
        .map(|way| match way.as_slice() {
            [Barred::Lacks(keys)] => Some(keys.clone()),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()
        .map(|keys| keys.into_iter().flatten().collect());
    match lacked {
        Some(keys) if !keys.is_empty() => vec![Barred::Lacks(keys)],
        _ => ways.into_iter().min_by_key(Vec::len).unwrap_or_default(),
    }
}

fn reason(leaf: &Condition, want: bool) -> Barred {
    let held = |key: &String| match want {
        true => Barred::Lacks(vec![key.clone()]),
        false => Barred::Has(key.clone()),
    };
    match leaf {
        Condition::HostDlc(dlc) if want => Barred::Dlc(dlc.clone()),
        Condition::HostDlc(dlc) => Barred::WithoutDlc(dlc.clone()),
        Condition::CountryType(_) => Barred::OtherCountry,
        Condition::GlobalFlag(_) => Barred::Event(want),
        Condition::Count(key, ..) if key == OWNED_PLANETS => Barred::Planets,
        // Years that have to pass are yet to, and the time for others is over.
        Condition::Count(_, cmp, _) => {
            let later = matches!(cmp, Comparison::Greater | Comparison::GreaterOrEqual);
            Barred::Event(later == want)
        }
        Condition::Is(key, value) => match key.as_str() {
            "has_country_flag" => Barred::Event(want),
            "uses_ship_category" => Barred::Ships(value.clone(), want),
            _ => held(value),
        },
        other => Barred::Other(other.key().to_owned()),
    }
}

impl Subject for Researcher<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        let lists = |held: &[String], key: &String| Some(held.contains(key));
        match leaf {
            Condition::HostDlc(dlc) => Some(self.save.has_dlc(dlc)),
            Condition::GlobalFlag(flag) => Some(self.galaxy_flags.contains(flag.as_str())),
            Condition::CountryType(kind) => self.empire()?.holds(Holding::CountryType, kind),
            // Every scope a technology is judged in is the empire's own.
            Condition::Exists(scope) if scope == "this" => Some(true),
            Condition::Is(key, value) => match key.as_str() {
                "has_technology" => Some(self.holds(value)),
                "has_country_flag" => lists(&self.past.flags, value),
                "has_tradition" | "has_active_tradition" => lists(&self.past.traditions, value),
                "has_ascension_perk" => lists(&self.past.ascension_perks, value),
                "uses_ship_category" => self.ships(value),
                COUNCIL_TRAIT => Some(self.now.council_traits.as_ref()?.contains(value)),
                _ => self.empire()?.meets(&self.gd.empires.civics, key, value),
            },
            Condition::Count(key, cmp, than) => Some(cmp.holds(self.now.count(key)?, *than)),
            Condition::Call(name, want) => match name.as_str() {
                "is_nomadic" => Some(self.government?.nomadic == *want),
                "is_ai" => Some(self.ai == *want),
                _ => None,
            },
            _ => None,
        }
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        Some(&self.gd.scripted_triggers)
    }

    /// Those of the game's scripts that read the species the empire was founded by.
    fn known_trigger(&self, name: &str) -> Option<bool> {
        match Founders::asked_by(name)? {
            Founders::Lithoids => self.empire()?.holds(Holding::SpeciesArchetype, "LITHOID"),
            Founders::Infernals => self.empire()?.holds(Holding::Traits, "trait_infernal"),
            Founders::IndividualMachines => {
                let empire = self.empire()?;
                let gestalt = empire.holds(Holding::Ethics, "ethic_gestalt_consciousness")?;
                Some(!gestalt && empire.holds(Holding::SpeciesArchetype, "MACHINE")?)
            }
        }
    }
}

/// How the technologies of an install hang together, each by its place in the registry.
pub struct Web<'a> {
    defs: &'a Technologies,
    places: HashMap<&'a str, usize>,
    /// The technologies each is asked for by.
    asked_by: Vec<Vec<usize>>,
}

impl<'a> Web<'a> {
    pub fn new(defs: &'a Technologies) -> Self {
        let places: HashMap<&str, usize> = (defs.iter().enumerate())
            .map(|(at, def)| (def.key.as_str(), at))
            .collect();
        let mut asked_by = vec![Vec::new(); defs.len()];
        for (at, def) in defs.iter().enumerate() {
            for key in def.requires.iter().flatten() {
                if let Some(&asked) = places.get(key.as_str())
                    && !asked_by[asked].contains(&at)
                {
                    asked_by[asked].push(at);
                }
            }
        }
        Self {
            defs,
            places,
            asked_by,
        }
    }

    /// For each technology, those the empire has to research before it, first to last. Of a group
    /// any one of which will do, the one that takes the fewest the empire is `barred` from, then
    /// the fewest.
    pub fn needs(
        &self,
        held: &dyn Fn(&str) -> bool,
        barred: &dyn Fn(usize) -> bool,
    ) -> Vec<Vec<usize>> {
        let mut known = vec![None; self.defs.len()];
        for at in 0..self.defs.len() {
            self.need(at, held, barred, &mut known, &mut HashSet::new());
        }
        known.into_iter().map(Option::unwrap_or_default).collect()
    }

    fn need(
        &self,
        at: usize,
        held: &dyn Fn(&str) -> bool,
        barred: &dyn Fn(usize) -> bool,
        known: &mut Vec<Option<Vec<usize>>>,
        busy: &mut HashSet<usize>,
    ) -> Vec<usize> {
        if let Some(done) = &known[at] {
            return done.clone();
        }
        // Technologies that ask for each other would never end.
        if !busy.insert(at) {
            return Vec::new();
        }
        let mut out: Vec<usize> = Vec::new();
        let def = self.def(at);
        for group in &def.requires {
            let places = || {
                group
                    .iter()
                    .filter_map(|key| self.places.get(key.as_str()).copied())
            };
            if group.iter().any(|key| held(key)) || places().any(|place| out.contains(&place)) {
                continue;
            }
            let mut best: Option<((usize, usize), Vec<usize>)> = None;
            for place in places().filter(|place| *place != at) {
                let mut way = self.need(place, held, barred, known, busy);
                way.push(place);
                way.retain(|step| !out.contains(step));
                let price = (way.iter().filter(|step| barred(**step)).count(), way.len());
                if best.as_ref().is_none_or(|(least, _)| price < *least) {
                    best = Some((price, way));
                }
            }
            out.extend(best.map(|(_, way)| way).unwrap_or_default());
        }
        out.retain(|step| *step != at);
        busy.remove(&at);
        // One worked out while another waits on it may have left a loop out.
        if busy.is_empty() {
            known[at] = Some(out.clone());
        }
        out
    }

    fn def(&self, at: usize) -> &TechnologyDef {
        (self.defs.at(at)).expect("a place is one of the registry's")
    }

    /// The technologies `held` that would be left without what they need if the one at `at` went,
    /// the nearest first. One the empire `starts` with stays.
    pub fn dependents(
        &self,
        at: usize,
        held: &dyn Fn(&str) -> bool,
        starts: &dyn Fn(usize) -> bool,
    ) -> Vec<usize> {
        let mut gone = vec![at];
        let mut next = 0;
        while next < gone.len() {
            for &asking in &self.asked_by[gone[next]] {
                let def = self.def(asking);
                if gone.contains(&asking) || starts(asking) || !held(&def.key) {
                    continue;
                }
                let stays = |key: &String| {
                    held(key) && (self.places.get(key.as_str())).is_none_or(|p| !gone.contains(p))
                };
                let was_met = |group: &Vec<String>| group.iter().any(|key| held(key));
                if (def.requires.iter()).any(|group| was_met(group) && !group.iter().any(stays)) {
                    gone.push(asking);
                }
            }
            next += 1;
        }
        gone.remove(0);
        gone
    }

    /// Whether the install defines one of each group `def` asks for.
    pub fn complete(&self, def: &TechnologyDef, held: &dyn Fn(&str) -> bool) -> bool {
        (def.requires.iter()).all(|group| {
            (group.iter()).any(|key| held(key) || self.places.contains_key(key.as_str()))
        })
    }
}

/// How many technologies of `area` and `tier` the empire has, those it can repeat left out.
/// `areas` is the area each is in to the empire.
pub fn researched(
    defs: &Technologies,
    areas: &[ResearchArea],
    (area, tier): (ResearchArea, u32),
    held: &dyn Fn(&str) -> bool,
) -> u32 {
    let counts = |(def, of): &(&TechnologyDef, &ResearchArea)| {
        **of == area && def.tier == tier && def.repeats.is_none() && held(&def.key)
    };
    defs.iter().zip(areas).filter(counts).count() as u32
}

/// Whether the empire has researched `def` as often as the game lets it.
pub fn finished(def: &TechnologyDef, level: u32) -> bool {
    match def.repeats {
        None => level > 0,
        Some(Repeats::Forever) => false,
        Some(Repeats::UpTo(most)) => level >= most,
    }
}
