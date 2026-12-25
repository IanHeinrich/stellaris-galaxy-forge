//! `common/districts`: the planets each district stands on, by its `potential`, and what it
//! turns into when its planet's class changes, by its `convert_to`.

use sgf_core::document::Document;
use sgf_core::entity::{ClassLoss, ColonyLoss, PlanetPage};
use sgf_core::ops::{ClassChange, ConvertedDistrict, DistrictChange, OpError, colony_loss};

use crate::GameData;
use crate::condition::{Condition, MAX_DEPTH, Subject};
use crate::install::script::Def;
use crate::registries::planet_classes::PlanetClassDef;
use crate::registries::registry::{FromDef, Registry};
use crate::registries::scripted_triggers::ScriptedTriggers;

pub type Districts = Registry<DistrictDef>;

#[derive(Debug, Clone, PartialEq)]
pub struct DistrictDef {
    pub key: String,
    pub potential: Condition,
    /// The districts it turns into where its `potential` fails: the first whose own holds.
    pub convert_to: Vec<String>,
    /// How many levels one of its own makes of the district it turns into, 1 when not given.
    pub conversion_ratio: f64,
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
        asks_for_set(&self.potential, triggers, MAX_DEPTH)
            && self.potential.evaluate(&colony) != Some(false)
    }
}

/// A colony of a class, whoever owns it.
struct Colony<'a> {
    class: &'a PlanetClassDef,
    triggers: &'a ScriptedTriggers,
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
    /// What each district of a built world of class `from` turns into when the planet becomes
    /// `to`, as the game's `convert_to` has it: each that `to` rules out takes the first of its
    /// `convert_to` that `to` can have, or goes when there is none. Empty unless both are built
    /// worlds.
    pub fn district_changes(&self, from: &str, to: &str) -> Vec<DistrictChange> {
        let (Some(from), Some(to)) = (self.planet_classes.get(from), self.planet_classes.get(to))
        else {
            return Vec::new();
        };
        let built = |class: &PlanetClassDef| matches!(class.change(), ClassChange::Structure(_));
        if !built(from) || !built(to) {
            return Vec::new();
        }
        let fits = |district: &DistrictDef, class| district.fits(class, &self.scripted_triggers);
        self.districts
            .iter()
            .filter(|district| fits(district, from) && !fits(district, to))
            .map(|district| DistrictChange {
                from: district.key.clone(),
                to: district
                    .convert_to
                    .iter()
                    .find(|next| self.districts.get(next).is_some_and(|next| fits(next, to)))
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
        let Some(class) = self.planet_classes.get(&page.class) else {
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

/// Whether `condition` asks for a district set, through scripted triggers at most `depth` deep.
fn asks_for_set(condition: &Condition, triggers: &ScriptedTriggers, depth: usize) -> bool {
    let asks = |inner: &Condition| asks_for_set(inner, triggers, depth);
    match condition {
        Condition::DistrictSet(_) => true,
        Condition::Not(inner) => asks(inner),
        Condition::All(items) | Condition::Any(items) => items.iter().any(asks),
        Condition::Call(name, _) if depth > 0 => triggers
            .get(name)
            .is_some_and(|called| asks_for_set(&called.condition, triggers, depth - 1)),
        _ => false,
    }
}
