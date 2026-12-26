//! What hiring a leader does besides, to the empire and the galaxy.

use std::collections::{HashSet, VecDeque};

use sgf_core::views::leader_roster::PendingEvent;

use super::{At, Reader, SCOPES, Scope, Thing};
use crate::empires::paragons::find::MAKERS;
use crate::empires::paragons::made::{COUNTERS, Fired, Hire, Made, Variables, is_one_of};
use crate::empires::precursor_intros::{GRANTS, named_by_scope};
use crate::install::script::whole;
use crate::install::walk::{self, Scan, Script, Statement, once};
use crate::scripts::event::EFFECT_BLOCKS;
use crate::scripts::said::SaidEffect;
use crate::scripts::scope::{is_guard, keeps_scope};

/// What tells of the hire, or tidies up after it, whatever it acts on.
const OF_THE_OFFER: [&str; 2] = ["create_message", "optimize_memory"];

/// The flags every hire leaves on an empire: one spaces the offers, and the other marks an
/// empire with a scientist of level four.
const OFFER_FLAGS: [&str; 2] = ["leader_recruited_recently", "scientist_level_4"];

/// The fields that name what an effect written as a block adds or sets, for it to be said by.
const NAMED_BY: [&str; 3] = ["trait", "flag", "which"];

/// What starts something that goes on after the hire.
const STARTS: [&str; 3] = [
    "begin_event_chain",
    "enable_special_project",
    "start_situation",
];

impl Reader<'_> {
    /// Read the events the hire fires, and those they fire at once, as if the option did what they
    /// do: a ship or a change to the empire is noted on the hire, and a change to the leader,
    /// which an add would lack, on them.
    pub(in crate::empires::paragons) fn follow_fired(&mut self) {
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

    /// The leader hired, unsure when the same event makes another under the same name for some
    /// games.
    pub(in crate::empires::paragons) fn hired(&self) -> Option<Made> {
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

    /// Read what `key` does as the leader is hired, wherever it stands; `false` when nothing
    /// here knows it.
    pub(super) fn on_hire(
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
    pub(super) fn before_hire(&mut self, script: &Script<'_>, at: &At, statement: &Statement<'_>) {
        let Statement { key, value, .. } = *statement;
        let mut before = std::mem::take(&mut self.world.before);
        let elsewhere = key == "add_deposit" && (at.scope != Scope::Capital || at.conditional());
        if elsewhere || !self.on_hire(script, at, statement, &mut before) {
            let left = SaidEffect::new(key, value, at.conditional());
            once(&mut before.left_out, left);
        }
        self.world.before = before;
    }

    /// The country flags event `id` sets and removes that not every hire does, said as the
    /// script says them, when it does nothing else and is unseen; an event no script defines
    /// does nothing at all.
    fn only_flags(&self, id: &str) -> Option<Vec<SaidEffect>> {
        let scripts = &self.gd.scripts;
        let mut flags = Vec::new();
        if scripts.event(id).is_none() {
            return Some(flags);
        }
        let event = scripts.event_script(id)?;
        let hidden = event.node().find("hide_window", event.src());
        let mut only = hidden.and_then(|n| n.scalar_str(event.src())) == Some("yes");
        let script = event.script(&self.gd.variables);
        for effects in event.blocks(&EFFECT_BLOCKS) {
            walk::scan(&script, effects, Some(scripts), &mut |statement| {
                let Statement { key, value, .. } = *statement;
                match key {
                    "set_country_flag" | "remove_country_flag" => {
                        if value.is_none_or(|flag| !OFFER_FLAGS.contains(&flag)) {
                            once(&mut flags, SaidEffect::new(key, value, false));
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
        only.then_some(flags)
    }

    pub(super) fn leave_out(&mut self, script: &Script<'_>, at: &At, statement: &Statement<'_>) {
        let Statement { key, value, node } = *statement;
        let named = NAMED_BY
            .iter()
            .filter(|_| value.is_none())
            .find_map(|field| script.field(node, field));
        let conditional = match (&self.hire, at.scope) {
            (None, Scope::Leader(leader)) => at.conditional_for(self.world.leaders[leader].branch),
            _ => at.conditional(),
        };
        let left = SaidEffect::new(key, value.or(named.as_deref()), conditional);
        match (&mut self.hire, at.scope) {
            (Some(hire), _) => once(&mut hire.left_out, left),
            (None, Scope::Leader(leader)) => {
                once(&mut self.world.leaders[leader].left_out, left);
            }
            _ => {}
        }
    }
}
