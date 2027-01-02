//! `common/districts`: the planets each district stands on, by its `potential`, and what it
//! turns into when its planet's class changes, by its `convert_to`.

use serde::{Deserialize, Serialize};
use sgf_core::document::Document;
use sgf_core::entity::{ClassLoss, ColonyLoss, PlanetPage};
use sgf_core::ops::{ClassChange, ConvertedDistrict, DistrictChange, OpError, colony_loss};
use ts_rs::TS;

use crate::GameData;
use crate::condition::{Condition, Subject};
use crate::install::script::Def;
use crate::registries::planet_classes::PlanetClassDef;
use crate::registries::registry::{FromDef, Registry};
use crate::registries::scripted_triggers::ScriptedTriggers;

/// The modifier that adds to how many districts a planet has room for.
const ALL_DISTRICTS: &str = "planet_max_districts_add";

pub type Districts = Registry<DistrictDef>;

#[derive(Debug, Clone, PartialEq)]
pub struct DistrictDef {
    pub key: String,
    pub potential: Condition,
    /// The districts it turns into where its `potential` fails: the first whose own holds.
    pub convert_to: Vec<String>,
    /// How many levels one of its own makes of the district it turns into, 1 when not given.
    pub conversion_ratio: f64,
    /// Where nothing caps how many are built.
    pub uncapped: Condition,
    /// `shared_capacity_modifier`: the district whose cap it counts against, its own when `None`.
    pub shared_cap: Option<String>,
}

impl FromDef for DistrictDef {
    const DIR: &'static str = "common/districts";

    fn read(key: String, def: &Def) -> Self {
        let potential = def.node.find("potential", &def.src);
        let convert_to = def.node.find("convert_to", &def.src);
        Self {
            potential: potential
                .map_or(Condition::Always(true), |node| Condition::of_def(node, def)),
            convert_to: convert_to
                .into_iter()
                .flat_map(|node| node.children())
                .filter(|item| item.key.is_none())
                .filter_map(|item| item.scalar_str(&def.src).map(str::to_owned))
                .collect(),
            conversion_ratio: def.number("conversion_ratio").unwrap_or(1.0),
            uncapped: def
                .node
                .find("is_uncapped", &def.src)
                .map_or(Condition::Always(false), |node| {
                    Condition::of_def(node, def)
                }),
            shared_cap: def.scalar("shared_capacity_modifier").map(str::to_owned),
            key,
        }
    }
}

impl DistrictDef {
    /// Whether a colony on a planet of class `class` can have the district: `false` only where its
    /// `potential` rules the class out, since who owns the colony is not known here. A district
    /// that asks for no district set, itself or through a scripted trigger, stands for something
    /// else than the class, such as an empire's perk, and counts as one no class has.
    fn fits(&self, class: &PlanetClassDef, triggers: &ScriptedTriggers) -> bool {
        let colony = Colony { class, triggers };
        asks_for_set(&self.potential, triggers) && self.potential.evaluate(&colony) != Some(false)
    }
}

/// What a modifier that changes a planet's district cap changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DistrictCap {
    /// The modifier, as its effect is keyed.
    pub key: String,
    /// The district it caps; `None` for the planet's districts of every kind together.
    pub district: Option<String>,
    /// The districts that count against the cap.
    pub counts: Vec<String>,
    /// The planet classes with no such cap.
    pub uncapped: Vec<String>,
}

/// A colony of a class, whoever owns it.
#[derive(Clone, Copy)]
pub(crate) struct Colony<'a> {
    pub(crate) class: &'a PlanetClassDef,
    pub(crate) triggers: &'a ScriptedTriggers,
}

impl Subject for Colony<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        match leaf {
            Condition::DistrictSet(set) => Some(self.class.district_set.as_ref() == Some(set)),
            Condition::PlanetClass(key) => Some(*key == self.class.key),
            Condition::Colonizable(yes) => Some(*yes == self.class.colonizable),
            Condition::Exists(scope) if scope == "owner" => Some(true),
            _ => None,
        }
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        Some(self.triggers)
    }
}

impl GameData {
    /// The cap modifier `key` changes, when it is one.
    pub(crate) fn district_cap(&self, key: &str) -> Option<DistrictCap> {
        if key == ALL_DISTRICTS {
            return Some(DistrictCap {
                key: key.to_owned(),
                district: None,
                counts: self
                    .bodies
                    .districts
                    .iter()
                    .map(|d| d.key.clone())
                    .collect(),
                uncapped: Vec::new(),
            });
        }
        let capped = self.bodies.districts.get(key.strip_suffix("_max_add")?)?;
        let counts = self.bodies.districts.iter().filter(|district| {
            district.shared_cap.as_ref().unwrap_or(&district.key) == &capped.key
        });
        let triggers = &self.scripted_triggers;
        let uncapped =
            self.bodies.planet_classes.iter().filter(|class| {
                capped.uncapped.evaluate(&Colony { class, triggers }) == Some(true)
            });
        Some(DistrictCap {
            key: key.to_owned(),
            district: Some(capped.key.clone()),
            counts: counts.map(|district| district.key.clone()).collect(),
            uncapped: uncapped.map(|class| class.key.clone()).collect(),
        })
    }

    /// What each district of a built world of class `from` turns into when the planet becomes
    /// `to`, as the game's `convert_to` has it: each that `to` rules out takes the first of its
    /// `convert_to` that `to` can have, or goes when there is none. Empty unless both are built
    /// worlds.
    pub fn district_changes(&self, from: &str, to: &str) -> Vec<DistrictChange> {
        let (Some(from), Some(to)) = (
            self.bodies.planet_classes.get(from),
            self.bodies.planet_classes.get(to),
        ) else {
            return Vec::new();
        };
        let built = |class: &PlanetClassDef| matches!(class.change(), ClassChange::Structure(_));
        if !built(from) || !built(to) {
            return Vec::new();
        }
        let fits = |district: &DistrictDef, class| district.fits(class, &self.scripted_triggers);
        self.bodies
            .districts
            .iter()
            .filter(|district| fits(district, from) && !fits(district, to))
            .map(|district| DistrictChange {
                from: district.key.clone(),
                to: district
                    .convert_to
                    .iter()
                    .find(|next| {
                        self.bodies
                            .districts
                            .get(next)
                            .is_some_and(|next| fits(next, to))
                    })
                    .map(|next| ConvertedDistrict {
                        kind: next.clone(),
                        ratio: district.conversion_ratio,
                    }),
            })
            .collect()
    }

    /// What the colony of the planet `page` shows loses in each class
    /// [`structure_shapes`](Self::structure_shapes) offers it, without those it loses nothing in.
    pub fn class_losses(
        &self,
        doc: &Document,
        page: &PlanetPage,
    ) -> Result<Vec<ClassLoss>, OpError> {
        let Some(class) = self.bodies.planet_classes.get(&page.class) else {
            return Ok(Vec::new());
        };
        let mut losses = Vec::new();
        for to in self.structure_shapes(class) {
            let lost = colony_loss(doc, page.id, &self.district_changes(&class.key, &to))?;
            if lost != ColonyLoss::default() {
                losses.push(ClassLoss { class: to, lost });
            }
        }
        Ok(losses)
    }
}

/// Whether `condition` asks for a district set, itself or through a scripted trigger.
fn asks_for_set(condition: &Condition, triggers: &ScriptedTriggers) -> bool {
    let mut asks = false;
    condition.leaves(triggers, &mut |leaf| {
        asks |= matches!(leaf, Condition::DistrictSet(_));
    });
    asks
}
