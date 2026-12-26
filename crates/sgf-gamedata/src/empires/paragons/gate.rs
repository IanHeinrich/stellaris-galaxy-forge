//! Whether a flag that hiring a leader sets keeps them from being offered or hired again, rather
//! than says what goes on afterwards.

use std::collections::{HashSet, VecDeque};

use sgf_core::cst::Node;

use super::read::{HIRE, MAKERS, STATEMENTS, fields, script_of, tagged};
use crate::GameData;
use crate::condition::Condition;
use crate::install::script::find_deep;
use crate::install::walk::{Script, once};
use crate::registries::anomalies::AnomalyCategoryDef;
use crate::registries::registry::FromDef;
use crate::scripts::index::ParsedScript;

/// The blocks that say when what stands beside them happens.
const GUARDS: [&str; 5] = [
    "allow",
    "exclusive_trigger",
    "limit",
    "potential",
    "trigger",
];

/// The option that hires a leader, and the event it stands in.
pub(super) struct Offer<'a> {
    pub gd: &'a GameData,
    pub parsed: &'a ParsedScript,
    pub id: &'a str,
    pub event: &'a Node,
    pub option: &'a Node,
}

impl Offer<'_> {
    /// Whether `flag` is looked for not to be set by the hiring event, by the option, or on the
    /// way to that event in one that leads to it.
    pub(super) fn closed_by(&self, flag: &Condition) -> bool {
        let mut search = Search::new(self.gd, Some(flag));
        let script = script_of(self.gd, self.parsed);
        [self.event, self.option]
            .iter()
            .any(|node| search.guarded(&script, node))
            || self.leads_past(&mut search)
    }

    /// The global flags the events that lead to the hiring event set as they lead on.
    pub(super) fn flags_on_the_way(&self) -> Vec<String> {
        let mut search = Search::new(self.gd, None);
        self.leads_past(&mut search);
        search.passed
    }

    /// Whether global event target `target` is looked for not to exist before the leader is
    /// offered, by an anomaly or as [`Self::closed_by`] says.
    pub(super) fn waits_on_target(&self, target: &str) -> bool {
        let gd = self.gd;
        let exists = Condition::Exists(format!("event_target:{target}"));
        let files = gd.layout.files_in(AnomalyCategoryDef::DIR);
        let mut parsed = files.iter().filter_map(|file| gd.scripts.parsed(file));
        parsed.any(|parsed| {
            let script = script_of(gd, &parsed);
            let mut chances = Vec::new();
            find_deep(&parsed.root, "spawn_chance", &parsed.src, &mut chances);
            let mut modifiers =
                (chances.iter()).flat_map(|chance| chance.find_all("modifier", &parsed.src));
            modifiers.any(|modifier| {
                let none = script.number(modifier, "factor") == Some(0.0);
                let when = Condition::in_walk(modifier, &script);
                when.looks_for(&exists, none, &gd.scripted_triggers)
            })
        }) || self.closed_by(&exists)
    }

    /// Whether one of the events that lead to the hiring event looks for the flag of `search` not
    /// to be set on the way there.
    fn leads_past(&self, search: &mut Search<'_>) -> bool {
        let gd = self.gd;
        let mut seen = HashSet::from([self.id.to_owned()]);
        let mut next = VecDeque::from([self.id.to_owned()]);
        while let Some(fired) = next.pop_front() {
            let callers = gd.scripts.callers_of(&fired).iter().cloned();
            for caller in callers.chain(self.naming(&fired)) {
                if seen.len() >= MAKERS || !seen.insert(caller.clone()) {
                    continue;
                }
                let Some(loc) = gd.scripts.event(&caller) else {
                    continue;
                };
                let Some(parsed) = gd.scripts.parsed(&loc.file) else {
                    continue;
                };
                let Some(event) = parsed.at(loc.offset) else {
                    continue;
                };
                match search.leads(&script_of(gd, &parsed), event, &fired) {
                    Some(true) => return true,
                    Some(false) => next.push_back(caller),
                    None => {}
                }
            }
        }
        false
    }

    /// The events of the hiring event's file whose text names `fired`: one may fire it through a
    /// scripted effect that takes its id.
    fn naming(&self, fired: &str) -> Vec<String> {
        let src = &self.parsed.src;
        (self.parsed.root.children().iter())
            .filter(|event| String::from_utf8_lossy(&src[event.span().range()]).contains(fired))
            .filter_map(|event| Some(event.find("id", src)?.scalar_str(src)?.to_owned()))
            .collect()
    }

    /// Whether an event that hires someone else sets leader flag `flag` too, so it marks a kind
    /// of leader and says nothing of this one's story.
    pub(super) fn shares(&self, flag: &str) -> bool {
        let scripts = &self.gd.scripts;
        let files = scripts.hire_files().iter();
        files.filter_map(|file| scripts.parsed(file)).any(|parsed| {
            let src = &parsed.src;
            parsed.root.children().iter().any(|event| {
                let id = event.find("id", src).and_then(|id| id.scalar_str(src));
                if id == Some(self.id) || tagged(event, HIRE, src).is_empty() {
                    return false;
                }
                let mut sets = Vec::new();
                find_deep(event, "set_leader_flag", src, &mut sets);
                sets.iter().any(|set| set.scalar_str(src) == Some(flag))
            })
        })
    }
}

struct Search<'a> {
    gd: &'a GameData,
    /// `None` to follow the way without looking for one.
    flag: Option<&'a Condition>,
    /// The global flags set on the way.
    passed: Vec<String>,
    /// The scripted effects being read, the outermost first.
    calls: Vec<String>,
    statements: usize,
}

impl<'a> Search<'a> {
    fn new(gd: &'a GameData, flag: Option<&'a Condition>) -> Self {
        Self {
            gd,
            flag,
            passed: Vec::new(),
            calls: Vec::new(),
            statements: 0,
        }
    }

    /// Whether a guard on the way through `node` to where it names event `id` looks for the flag
    /// not to be set; `None` when it does not name it.
    fn leads(&mut self, script: &Script<'_>, node: &Node, id: &str) -> Option<bool> {
        let mut found = None;
        for (key, value, child) in fields(script, node) {
            self.statements += 1;
            if self.statements > STATEMENTS {
                return None;
            }
            if GUARDS.contains(&key.as_str()) {
                continue;
            }
            let within = match self.called(script, &key, child, id) {
                None if value.as_deref() == Some(id) => Some(false),
                None if value.is_none() => self.leads(script, child, id),
                called => called,
            };
            if let Some(closed) = within {
                found = Some(closed || found == Some(true));
            }
        }
        let closed = found?;
        for (key, value, _) in fields(script, node) {
            if let ("set_global_flag", Some(flag)) = (key.as_str(), value) {
                once(&mut self.passed, flag);
            }
        }
        Some(closed || self.guarded(script, node))
    }

    /// [`Self::leads`] through the scripted effect `key` names.
    fn called(&mut self, script: &Script<'_>, key: &str, call: &Node, id: &str) -> Option<bool> {
        if self.calls.iter().any(|open| open == key) {
            return None;
        }
        let effect = self.gd.scripts.effect(key)?;
        let inside = script.call(effect, call)?;
        self.calls.push(key.to_owned());
        let found = self.leads(&inside, &effect.node, id);
        self.calls.pop();
        found
    }

    /// Whether a condition directly in `node` stops it once the flag is set.
    fn guarded(&self, script: &Script<'_>, node: &Node) -> bool {
        let Some(flag) = self.flag else {
            return false;
        };
        fields(script, node).iter().any(|(key, _, guard)| {
            // A weight of 0 is no chance at all, so its conditions are those that must not hold.
            let holding = key == "modifier" && script.number(guard, "factor") == Some(0.0);
            (holding || GUARDS.contains(&key.as_str()))
                && Condition::in_walk(guard, script).looks_for(
                    flag,
                    holding,
                    &self.gd.scripted_triggers,
                )
        })
    }
}
