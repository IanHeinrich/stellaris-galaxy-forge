//! What the scripts say of a leader they make: their species, what they are made with, and what
//! is done to them afterwards.

use sgf_core::cst::Node;

use super::{At, Reader, Scope, Thing, fields};
use crate::empires::paragons::made::{Made, Portrait, Species, fixed};
use crate::empires::precursor_intros::named_by_scope;
use crate::install::script::whole;
use crate::install::walk::{self, Script, Statement, once};
use crate::registries::species_classes::LeaderAges;
use crate::scripts::scope::{SAVES_TARGET, event_target};

/// The variable every new leader starts with, which the op writes itself.
const NEW_LEADER: &str = "leader_pending_negative_traits_unmodified";

impl Reader<'_> {
    pub(in crate::empires::paragons) fn create_species(
        &mut self,
        script: &Script<'_>,
        at: &At,
        node: &Node,
    ) {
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
    pub(super) fn create_leader(&mut self, script: &Script<'_>, at: &At, node: &Node) -> usize {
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
                    made.species_target = event_target(name)
                        .filter(|target| !self.world.targets.contains_key(target));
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
        let species = match event_target(name).and_then(|target| world.targets.get(&target)) {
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
    pub(super) fn clone_leader(&mut self, script: &Script<'_>, at: &At, node: &Node) {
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
    pub(super) fn leader_named(&mut self, value: &str) -> Option<usize> {
        let target = event_target(value)?;
        match self.world.targets.get(&target) {
            Some(Thing::Leader(leader)) => Some(*leader),
            Some(Thing::Species(_)) => None,
            None => {
                if let Some(hire) = &mut self.hire {
                    once(&mut hire.wanted, target);
                }
                None
            }
        }
    }

    pub(super) fn hires(&mut self, leader: usize) {
        if let Some(hire) = &mut self.hire {
            hire.leader.get_or_insert(leader);
        }
    }

    pub(super) fn save_target(&mut self, at: &At, key: &str, name: String) {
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
    pub(super) fn on_leader(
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
}
