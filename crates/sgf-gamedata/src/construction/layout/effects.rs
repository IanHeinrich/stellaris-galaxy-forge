//! One effect block of the run, statement by statement.

use sgf_core::cst::Node;

use super::judge::Judge;
use super::run::{At, Scope, State};
use crate::condition::Condition;
use crate::install::walk::{self, Flow, Script};
use crate::scripts::scope::{
    FlagVerb, Link, Wrapper, fires_event, planet_flag, scope_links, wrapper,
};

/// Effects that change nothing an added structure writes.
const SILENT: [&str; 3] = ["set_surveyed", "set_all_comms_surveyed", "clear_blockers"];

/// Whether `key` changes nothing an added structure writes: one of [`SILENT`], or a block that
/// holds a condition or a tooltip.
pub(super) fn is_silent(key: &str) -> bool {
    SILENT.contains(&key) || matches!(wrapper(key), Some(Wrapper::Guard | Wrapper::Text))
}

/// What a block written where a number belongs shows as in the unfollowed list.
const BLOCK: &str = "{ … }";

/// The run walk where it stands in its script.
#[derive(Clone, Copy)]
pub(super) struct Walk<'w, 's> {
    pub(super) script: &'w Script<'s>,
    pub(super) at: &'w At,
}

impl<'w, 's> Walk<'w, 's> {
    pub(super) fn this(&self) -> Scope {
        *self.at.stack.last().expect("a walk stands in a scope")
    }

    /// Where the walk stands inside a block that moves to `scope`.
    pub(super) fn within(&self, scope: Scope) -> At {
        let mut at = self.at.clone();
        at.stack.push(scope);
        at
    }

    /// The walk standing at `at`, in the same script.
    pub(super) fn on<'v>(&self, at: &'v At) -> Walk<'v, 's>
    where
        'w: 'v,
    {
        Walk {
            script: self.script,
            at,
        }
    }

    pub(super) fn src(&self) -> &'s [u8] {
        self.script.src()
    }

    pub(super) fn put(&self, text: &str) -> String {
        self.script.put(text).into_owned()
    }

    pub(super) fn block(&self, st: &mut State<'_>, node: &Node) -> Flow {
        walk::block(st, self.script, self.at, node)
    }

    pub(super) fn statement(
        &self,
        st: &mut State<'_>,
        key: &str,
        value: Option<String>,
        child: &Node,
    ) -> Flow {
        match key {
            _ if is_silent(key) => Flow::Go,
            "AND" => self.block(st, child),
            _ if wrapper(key) == Some(Wrapper::Same) => self.block(st, child),
            "break" if value.as_deref() == Some("yes") => Flow::Break,
            "save_event_target_as" | "save_global_event_target_as" => {
                self.save_target(st, key, value);
                Flow::Go
            }
            "switch" if self.this() == Scope::Owner => {
                self.culture_switch(st, child);
                Flow::Go
            }
            _ if self.this() == Scope::Owner => {
                match self.scope_of(st, key) {
                    Some(scope) if scope != Scope::Owner && child.scalar_span().is_none() => {
                        self.enter(st, scope, child);
                    }
                    _ => {}
                }
                Flow::Go
            }
            _ if self.this() == Scope::Nothing => Flow::Go,
            "spawn_megastructure" => {
                self.spawn_row(st, child);
                Flow::Go
            }
            "spawn_planet" => {
                self.spawn_planet(st, child);
                Flow::Go
            }
            "every_system_planet" => {
                self.every_planet(st, child);
                Flow::Go
            }
            "every_moon" if self.this() == Scope::Host && self.removes_only(child) => {
                st.host_moons_removed = true;
                Flow::Go
            }
            "random_system_planet" if self.picks_ruin_body(st, child) => {
                let at = self.within(Scope::Host);
                self.on(&at).block(st, child);
                Flow::Go
            }
            _ => {
                self.effect(st, key, value, child);
                Flow::Go
            }
        }
    }

    /// An `if` or `else_if`, run when no earlier branch of its chain was and its `limit`
    /// holds. A limit the walk cannot judge runs neither it nor the rest of the chain.
    pub(super) fn branch(&self, st: &mut State<'_>, node: &Node, taken: &mut bool) -> Flow {
        if *taken {
            return Flow::Go;
        }
        let holds = match node.find("limit", self.src()) {
            Some(limit) => self.holds(st, limit),
            None => Some(true),
        };
        match holds {
            Some(true) => {
                *taken = true;
                self.block(st, node)
            }
            Some(false) => Flow::Go,
            None => {
                *taken = true;
                self.unjudged(st, node);
                Flow::Go
            }
        }
    }

    /// `switch = { trigger = graphical_culture … }` in the owner's scope: the branch of the
    /// owner's culture, else `default`.
    fn culture_switch(&self, st: &mut State<'_>, node: &Node) {
        let src = self.src();
        if self.field(node, "trigger").as_deref() != Some("graphical_culture") {
            return self.note(st, "a switch on the owner");
        }
        let branches = self.script.children(node);
        let pick = |name: &str| {
            branches
                .iter()
                .find(|branch| branch.node.key_str(src) == Some(name))
                .map(|branch| branch.node)
        };
        let branch = st
            .culture
            .as_deref()
            .and_then(pick)
            .or_else(|| pick("default"));
        if let Some(branch) = branch {
            self.block(st, branch);
        }
    }

    fn unjudged(&self, st: &mut State<'_>, node: &Node) {
        let src = self.src();
        let keys: Vec<&str> = node
            .find("limit", src)
            .map(|limit| {
                limit
                    .children()
                    .iter()
                    .filter_map(|c| c.key_str(src))
                    .collect()
            })
            .unwrap_or_default();
        self.note(st, &format!("a branch behind {}", keys.join(", ")));
    }

    pub(super) fn effect(&self, st: &mut State<'_>, key: &str, value: Option<String>, node: &Node) {
        let this = self.this();
        match key {
            "remove_megastructure" => match value.as_deref().and_then(|v| self.scope_of(st, v)) {
                Some(Scope::Row(row)) => st.rows[row].standing = false,
                _ => self.note(st, "remove_megastructure of no row the walk knows"),
            },
            "set_asteroid_belt" => match self.numbers(node, ["radius"]) {
                Ok([Some(0.0)]) => st.belts_cleared = true,
                Ok(_) => self.note(st, "set_asteroid_belt that adds a belt"),
                Err(written) => self.note(st, &format!("set_asteroid_belt with {written}")),
            },
            "set_star_flag" | "remove_star_flag" if this == Scope::System => {
                let Some(flag) = value else {
                    return self.note(st, &format!("{key} with no plain value"));
                };
                st.written_flags.insert(flag.clone());
                if key == "set_star_flag" {
                    if !st.system_flags.contains(&flag) {
                        st.system_flags.push(flag);
                    }
                } else {
                    st.system_flags.retain(|f| *f != flag);
                }
            }
            _ if let Some(verb @ (FlagVerb::Set | FlagVerb::Remove)) = planet_flag(key) => {
                self.planet_flag(st, key, verb, value);
            }
            "set_name" => self.name(st, node),
            "add_modifier" if matches!(this, Scope::Planet(_)) => self.modifier(st, value, node),
            "set_planet_entity" => self.model(st, node),
            "trigger_megastructure_icon" => match this {
                Scope::Planet(planet) => {
                    st.planets[planet].megastructure_icon = value.as_deref() == Some("yes");
                }
                _ => self.note(st, &format!("{key} on {}", self.scope_name())),
            },
            "set_graphical_culture" => match this {
                Scope::Row(row) => match value.as_deref().map(|v| (v, self.scope_of(st, v))) {
                    Some((_, Some(to))) => {
                        let (cultured, culture) = st.culture_of(to);
                        st.rows[row].laid.cultured = cultured;
                        st.rows[row].laid.culture = culture;
                    }
                    Some((culture, None)) if self.is_culture(st, culture, node) => {
                        st.rows[row].laid.cultured = false;
                        st.rows[row].laid.culture = Some(culture.to_owned());
                    }
                    _ => self.note(
                        st,
                        &format!("{key} = {}", value.as_deref().unwrap_or(BLOCK)),
                    ),
                },
                _ => self.note(st, &format!("{key} on {}", self.scope_name())),
            },
            "set_variable" | "change_variable" if this == Scope::System => {
                self.variable(st, key, node);
            }
            _ if fires_event(key) => self.note(st, &format!("{key} on {}", self.scope_name())),
            _ => {
                if let Some(scope) = self.scope_of(st, key) {
                    if node.scalar_span().is_none() {
                        self.enter(st, scope, node);
                    }
                    return;
                }
                let gd = st.gd;
                let called = gd
                    .scripts
                    .effect(key)
                    .and_then(|effect| Some((effect, self.script.call(effect, node)?)));
                match called {
                    Some((effect, inner)) => {
                        st.learn_flags(effect);
                        walk::block(st, &inner, self.at, &effect.node);
                    }
                    None => self.note(st, &format!("{key} on {}", self.scope_name())),
                }
            }
        }
    }

    /// Run a block that moves to `scope`, when its own `limit` holds. Of an owner's block only
    /// the event targets it saves, its branches, a `switch` on its culture and the blocks
    /// that move on to another scope are followed.
    fn enter(&self, st: &mut State<'_>, scope: Scope, node: &Node) {
        let at = self.within(scope);
        let walk = self.on(&at);
        if scope == Scope::Owner {
            walk.block(st, node);
            return;
        }
        if scope == Scope::Nothing {
            return;
        }
        if let Some(limit) = node.find("limit", self.src()) {
            match walk.holds(st, limit) {
                Some(true) => {}
                Some(false) => return,
                None => return walk.unjudged(st, node),
            }
        }
        walk.block(st, node);
    }

    /// Whether `culture`, the value of `node`, names a graphical culture: one the install
    /// defines, or any text written between quotes.
    pub(super) fn is_culture(&self, st: &State<'_>, culture: &str, node: &Node) -> bool {
        let quoted = node
            .scalar_span()
            .is_some_and(|span| self.src().get(span.start) == Some(&b'"'));
        quoted || st.gd.structures.graphical_cultures.get(culture).is_some()
    }

    /// `set_variable` or `change_variable` on the system: the value is followed while every
    /// change to it is a number and the walk set it first.
    pub(super) fn variable(&self, st: &mut State<'_>, key: &str, node: &Node) {
        let Some(which) = self.field(node, "which") else {
            return self.note(st, &format!("{key} with no which"));
        };
        let by = match self.numbers(node, ["value"]) {
            Ok([by]) => by,
            Err(_) => None,
        };
        let was = st.variables.get(&which).copied().flatten();
        let now = match key {
            "set_variable" => by,
            _ => was.zip(by).map(|(was, by)| was + by),
        };
        if now.is_none() {
            self.note(st, &format!("{key} of {which} on the system"));
        }
        st.variables.insert(which, now);
    }

    /// Whether the conditions of block `node` hold where the walk stands; `None` when the
    /// walk cannot tell.
    pub(super) fn holds(&self, st: &State<'_>, node: &Node) -> Option<bool> {
        Condition::in_walk(node, self.script).evaluate(&Judge { st, walk: *self })
    }

    /// The scope a key such as `fromfrom.planet`, `prev` or `event_target:name` leads to;
    /// `None` when it is no scope this walk knows.
    pub(super) fn scope_of(&self, st: &State<'_>, key: &str) -> Option<Scope> {
        let mut links = scope_links(key).into_iter();
        let first = links.next()?;
        let back = |n: usize| {
            self.at
                .stack
                .len()
                .checked_sub(n + 1)
                .map(|at| self.at.stack[at])
        };
        let mut scope = match &first {
            Link::Root => self.at.frame[0],
            Link::From(events @ 1..=2) => self.at.frame[*events],
            Link::This => self.this(),
            Link::Prev(scopes @ 1..=2) => back(*scopes)?,
            Link::SolarSystem => Scope::System,
            Link::Target(name) => st.targets.get(&name.to_ascii_lowercase())?.0,
            _ => return None,
        };
        // `root.from`, and `prev.from` as Gigastructural Engineering names the builder from a
        // spawned planet's `init_effect`.
        let mut framed = matches!(first, Link::Root | Link::Prev(_));
        for link in links {
            scope = match (link, scope) {
                (Link::From(events @ 1..=2), _) if framed => self.at.frame[events],
                (Link::Planet, Scope::Row(row)) if st.rows[row].laid.on_host => Scope::Host,
                (Link::Planet, Scope::Row(_)) => Scope::Nothing,
                (Link::Owner, Scope::Row(row)) if st.rows[row].laid.owned => Scope::Owner,
                (Link::Owner, Scope::Row(_)) => Scope::Nothing,
                (Link::SolarSystem, _) => Scope::System,
                _ => return None,
            };
            framed = false;
        }
        Some(scope)
    }

    pub(super) fn scope_name(&self) -> &'static str {
        match self.this() {
            Scope::System => "the system",
            Scope::Owner => "the owner",
            Scope::Row(_) => "a row",
            Scope::Host => "its body",
            Scope::Planet(_) => "a spawned planet",
            Scope::Nothing => "nothing",
        }
    }

    /// List each key of a spawn block the walk does not read.
    pub(super) fn unread(&self, st: &mut State<'_>, spawn: &str, node: &Node, read: &[&str]) {
        for child in node.children() {
            if let Some(key) = child.key_str(self.src())
                && !read.contains(&key)
            {
                self.note(st, &format!("{spawn}'s {key}"));
            }
        }
    }

    pub(super) fn field(&self, node: &Node, name: &str) -> Option<String> {
        self.script.field(node, name)
    }

    /// What `name` is written as in `node`, a block shown as [`BLOCK`]; `None` when absent.
    pub(super) fn written(&self, node: &Node, name: &str) -> Option<String> {
        node.find(name, self.src())?;
        Some(
            self.script
                .written(node, name)
                .unwrap_or_else(|| BLOCK.to_owned()),
        )
    }

    /// The numbers `names` of `node`, each `None` when absent; `Err` with what is written
    /// when one is present but is no number, such as a range, a script value, an
    /// `@variable` no file defines or a parameter left unfilled.
    pub(super) fn numbers<const N: usize>(
        &self,
        node: &Node,
        names: [&str; N],
    ) -> Result<[Option<f64>; N], String> {
        let mut out = [None; N];
        for (slot, name) in out.iter_mut().zip(names) {
            let Some(written) = self.written(node, name) else {
                continue;
            };
            match self.script.number_of(&written) {
                Some(n) => *slot = Some(n),
                None => return Err(format!("{name} = {written}")),
            }
        }
        Ok(out)
    }

    /// The scope `name` of `node` names, noting one that is written but leads nowhere the
    /// walk knows.
    pub(super) fn resolved(
        &self,
        st: &mut State<'_>,
        node: &Node,
        name: &str,
        what: &str,
    ) -> Option<Scope> {
        let written = self.written(node, name)?;
        let scope = self.scope_of(st, &written);
        if scope.is_none() {
            self.note(st, &format!("{what} with {name} = {written}"));
        }
        scope
    }

    fn save_target(&self, st: &mut State<'_>, key: &str, name: Option<String>) {
        match name {
            Some(name) => {
                let global = key == "save_global_event_target_as";
                st.targets
                    .insert(name.to_ascii_lowercase(), (self.this(), global));
            }
            None => self.note(st, &format!("{key} with no plain value")),
        }
    }

    pub(super) fn note(&self, st: &mut State<'_>, what: &str) {
        let line = format!("{}: {what}", self.at.origin);
        if let Some(planet) = self.at.spawning {
            let listed = &mut st.planets[planet].unfollowed;
            if !listed.contains(&line) {
                listed.push(line.clone());
            }
        }
        st.note(line);
    }
}
