//! `common/zones` and `common/buildings`: which deposits of its own planet a zone or building
//! goes without, so that the game takes it away with the last of them.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::Diagnostic;
use crate::condition::{Condition, MAX_DEPTH, PLANET_SCOPE, Subject};
use crate::install::inline_script::ScriptFiles;
use crate::install::layers::Layout;
use crate::install::script::{Def, ParsedDir, Variables, list_items};
use crate::registries::districts::Colony;
use crate::registries::planet_classes::{PlanetClassDef, PlanetClasses};
use crate::registries::registry::{self, FromDef, Registry};
use crate::registries::scripted_triggers::ScriptedTriggers;

pub(crate) const ZONES_DIR: &str = "common/zones";
pub(crate) const BUILDINGS_DIR: &str = "common/buildings";

/// What an `included_buildings` list writes for every building.
const ALL: &str = "all";

/// A zone or building and the deposits one of which it needs, on the planet classes that ask it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColonyNeed {
    pub key: String,
    pub deposits: BTreeSet<String>,
    pub classes: BTreeSet<String>,
}

/// The needs of every zone, then of every building.
#[derive(Debug, Clone, Default)]
pub struct ColonyNeeds(Vec<ColonyNeed>);

/// When a zone or building stands: its `potential` holds and its `destroy_trigger` doesn't.
#[derive(Debug, Clone)]
struct Standing(Condition);

impl Standing {
    fn read(def: &Def) -> Self {
        let blocks = |key| {
            def.node
                .find_all(key, &def.src)
                .map(|node| Condition::of_def(node, def))
        };
        let gone = blocks("destroy_trigger").map(|gone| Condition::Not(Box::new(gone)));
        Self(Condition::All(blocks("potential").chain(gone).collect()))
    }

    /// The deposits one of which keeps it standing on a planet of `class`: `None` where it can't
    /// stand whatever the planet holds, and empty where it needs none.
    fn needs(
        &self,
        asked: &BTreeSet<String>,
        class: &PlanetClassDef,
        triggers: &ScriptedTriggers,
    ) -> Option<BTreeSet<String>> {
        let colony = Colony { class, triggers };
        let holding = |deposit| Holding { colony, deposit };
        let goes = |deposit| judged(&self.0, &holding(deposit), 0) == Some(false);
        if !goes(None) {
            return Some(BTreeSet::new());
        }
        let keep: BTreeSet<String> = asked
            .iter()
            .filter(|deposit| !goes(Some(deposit.as_str())))
            .cloned()
            .collect();
        let never = keep.is_empty() && self.0.evaluate(&holding(None)) == Some(false);
        (!never).then_some(keep)
    }

    /// Every deposit it asks about, itself or through a scripted trigger.
    fn asked(&self, triggers: &ScriptedTriggers) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        deposits_in(&self.0, triggers, &mut out);
        out
    }
}

fn deposits_in(condition: &Condition, triggers: &ScriptedTriggers, out: &mut BTreeSet<String>) {
    condition.leaves(triggers, &mut |leaf| match leaf {
        Condition::HasDeposit(deposit) => {
            out.insert(deposit.clone());
        }
        Condition::Scoped(key, inner) if key == PLANET_SCOPE => deposits_in(inner, triggers, out),
        _ => {}
    });
}

/// What `condition` says of a planet by its class and deposits alone. An alternative it can't
/// judge, such as a modifier or a kind of pop, counts as one the planet doesn't have, where
/// [`Condition::evaluate`] would leave the whole unknown.
fn judged(condition: &Condition, planet: &Holding<'_>, depth: usize) -> Option<bool> {
    let judge = |condition: &Condition| judged(condition, planet, depth);
    match condition {
        Condition::Not(inner) => judge(inner).map(|holds| !holds),
        Condition::All(items) => {
            let known: Vec<Option<bool>> = items.iter().map(judge).collect();
            if known.contains(&Some(false)) {
                return Some(false);
            }
            (!known.contains(&None)).then_some(true)
        }
        Condition::Any(items) => {
            let known: Vec<bool> = items.iter().filter_map(judge).collect();
            (items.is_empty() || !known.is_empty()).then(|| known.contains(&true))
        }
        Condition::If { limit, then, other } => judge(if judge(limit) == Some(true) {
            then
        } else {
            other
        }),
        Condition::Call(name, want) if depth < MAX_DEPTH => {
            let called = &planet.colony.triggers.get(name)?.condition;
            judged(called, planet, depth + 1).map(|holds| holds == *want)
        }
        Condition::Scoped(key, inner) if key == PLANET_SCOPE => judge(inner),
        leaf => planet.leaf(leaf),
    }
}

/// A colony whose planet holds one deposit or none.
struct Holding<'a> {
    colony: Colony<'a>,
    deposit: Option<&'a str>,
}

impl Subject for Holding<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        match leaf {
            Condition::HasDeposit(deposit) => Some(self.deposit == Some(deposit)),
            _ => self.colony.leaf(leaf),
        }
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        self.colony.triggers()
    }
}

#[derive(Debug, Clone)]
struct Zone {
    standing: Standing,
    sets: Vec<String>,
    buildings: Vec<String>,
    excluded: Vec<String>,
}

impl FromDef for Zone {
    const DIR: &'static str = ZONES_DIR;

    fn read(_key: String, def: &Def) -> Self {
        let list = |key| list_items(&def.node, key, &def.src);
        Self {
            standing: Standing::read(def),
            sets: list("included_building_sets"),
            buildings: list("included_buildings"),
            excluded: list("excluded_building_sets"),
        }
    }
}

impl Zone {
    fn takes(&self, key: &str, building: &Building) -> bool {
        let sets = &building.sets;
        self.buildings.iter().any(|included| included == key)
            || sets.iter().any(|set| self.sets.contains(set))
            || (self.buildings.iter().any(|included| included == ALL)
                && !sets.iter().any(|set| self.excluded.contains(set)))
    }
}

#[derive(Debug, Clone)]
struct Building {
    standing: Standing,
    sets: Vec<String>,
}

impl FromDef for Building {
    const DIR: &'static str = BUILDINGS_DIR;

    fn read(_key: String, def: &Def) -> Self {
        Self {
            standing: Standing::read(def),
            sets: list_items(&def.node, "building_sets", &def.src),
        }
    }
}

/// Every definition of `T::DIR`, with the inline scripts the files call read in: the game
/// writes most zones' `potential` in one.
fn read<T: FromDef>(
    layout: &Layout,
    globals: &Arc<Variables>,
    scripts: &ScriptFiles<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Registry<T> {
    let mut dir = ParsedDir::load(layout, T::DIR, diagnostics);
    dir.expand(scripts);
    registry::from_defs(&dir.into_defs(globals, diagnostics))
}

/// What one zone or building needs, by planet class. A class it can't stand on is left out.
type ByClass<'c> = BTreeMap<&'c str, BTreeSet<String>>;

impl ColonyNeeds {
    pub(crate) fn load(
        layout: &Layout,
        globals: &Arc<Variables>,
        classes: &PlanetClasses,
        triggers: &ScriptedTriggers,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Self {
        let scripts = ScriptFiles::new(layout);
        let zones: Registry<Zone> = read(layout, globals, &scripts, diagnostics);
        let buildings: Registry<Building> = read(layout, globals, &scripts, diagnostics);
        let classes: Vec<&PlanetClassDef> =
            classes.iter().filter(|class| class.colonizable).collect();
        let by_class = |standing: &Standing| -> ByClass<'_> {
            let asked = standing.asked(triggers);
            let needs = classes.iter().filter_map(|class| {
                Some((class.key.as_str(), standing.needs(&asked, class, triggers)?))
            });
            needs.collect()
        };
        let zone_needs: Vec<(&Zone, ByClass<'_>)> = zones
            .iter()
            .map(|zone| (zone, by_class(&zone.standing)))
            .collect();
        let mut out = Vec::new();
        for ((key, _), (_, needs)) in zones.entries().zip(&zone_needs) {
            collect(key, needs.clone(), &mut out);
        }
        for (key, building) in buildings.entries() {
            let mut own = by_class(&building.standing);
            let taking: Vec<&ByClass<'_>> = zone_needs
                .iter()
                .filter(|(zone, _)| zone.takes(key, building))
                .map(|(_, needs)| needs)
                .collect();
            for (class, needs) in own.iter_mut().filter(|(_, needs)| needs.is_empty()) {
                let mut zones = taking.iter().filter_map(|zone| zone.get(class));
                if let Some(first) = zones.next()
                    && zones.all(|other| other == first)
                {
                    needs.clone_from(first);
                }
            }
            collect(key, own, &mut out);
        }
        Self(out)
    }

    pub fn iter(&self) -> impl Iterator<Item = &ColonyNeed> {
        self.0.iter()
    }

    /// The needs `deposit` answers.
    pub fn of_deposit<'a>(&'a self, deposit: &'a str) -> impl Iterator<Item = &'a ColonyNeed> {
        self.iter()
            .filter(move |need| need.deposits.contains(deposit))
    }
}

/// Add what `key` needs to `out`, the classes that ask for the same deposits together.
fn collect(key: &str, needs: ByClass<'_>, out: &mut Vec<ColonyNeed>) {
    let mut classes: BTreeMap<BTreeSet<String>, BTreeSet<String>> = BTreeMap::new();
    for (class, deposits) in needs {
        if !deposits.is_empty() {
            classes
                .entry(deposits)
                .or_default()
                .insert(class.to_owned());
        }
    }
    out.extend(classes.into_iter().map(|(deposits, classes)| ColonyNeed {
        key: key.to_owned(),
        deposits,
        classes,
    }));
}
