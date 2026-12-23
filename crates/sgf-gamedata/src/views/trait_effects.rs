//! What a leader trait does, under the headings the game's tooltip gives it and in its order.
//!
//! The game shows a triggered modifier only while its condition holds. A condition is judged here
//! for a usual leader, one with no other trait who neither rules nor is at war, of every kind of
//! empire at once, and again of each kind alone. A block that needs a ruler or another kind of
//! empire says so, one that needs anything else is left out unless the game has a text for its
//! condition, and the view says for which classes something was left out.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::GameData;
use crate::condition::{Condition, Subject, is_empire_scope, is_leader_scope};
use crate::loc::modifiers::{Tooltip, TooltipLine, filled, formatted, modifier_amount};
use crate::registries::leader_classes::LeaderClassDef;
use crate::registries::leader_traits::{LeaderTraitDef, TraitClasses};
use crate::registries::scripted_triggers::ScriptedTriggers;
use crate::registries::trait_effects::{EffectScope, Scale, TraitEffects, TraitModifier};
use crate::views::empire_kind::EmpireKind;

/// Effects of a trait that apply in one place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TraitEffectsView {
    /// The game's words for where they apply, such as "Military Fleet Effects"; `None` for a text
    /// that names no place.
    pub heading: Option<String>,
    /// What the leader and their empire must be, when the usual ones are not.
    pub who: Vec<TraitAudience>,
    /// Whom the lines are not for, where another view under the heading has theirs.
    pub except: Vec<TraitAudience>,
    /// Whether the lines are for each level of the leader.
    pub per_level: bool,
    /// The leader classes the lines hold for, some or all of the trait's.
    pub classes: Vec<String>,
    /// The game's text with its `£icon£` and `§Y…§!` markup, a line each.
    pub lines: Vec<String>,
}

/// What a trait does for some kinds of empire alone, whose groups name no empires.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TraitEmpireEffects {
    pub empires: Vec<EmpireKind>,
    pub effects: Vec<TraitEffectsView>,
    /// The leader classes with effects that `effects` leaves out.
    pub unlisted: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TraitAudience {
    Ruler,
    /// A hive mind or a machine intelligence.
    Gestalt,
    HiveMind,
    Wilderness,
    /// A machine intelligence or an individualist machine empire.
    Machine,
    MachineIntelligence,
    /// A machine empire that is no gestalt.
    IndividualMachine,
    Nomadic,
}

/// The kinds of empire the headings tell apart. A nomadic gestalt or machine has the lines of two.
const TOLD_APART: [EmpireKind; 6] = [
    EmpireKind::Regular,
    EmpireKind::Nomadic,
    EmpireKind::IndividualMachine,
    EmpireKind::HiveMind,
    EmpireKind::Wilderness,
    EmpireKind::MachineIntelligence,
];

/// Some of the kinds of empire, a bit each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Empires(u8);

impl Empires {
    const GESTALTS: Self = Self(
        1 << EmpireKind::HiveMind as u8
            | 1 << EmpireKind::Wilderness as u8
            | 1 << EmpireKind::MachineIntelligence as u8,
    );

    fn those(holds: impl Fn(EmpireKind) -> bool) -> Self {
        let kinds = TOLD_APART.into_iter().filter(|&empire| holds(empire));
        Self(kinds.fold(0, |all, empire| all | 1 << empire as u8))
    }

    fn all() -> Self {
        Self::those(|_| true)
    }

    fn has(self, empire: EmpireKind) -> bool {
        self.meets(Self(1 << empire as u8))
    }

    fn meets(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    fn covers(self, other: Self) -> bool {
        other.0 & !self.0 == 0
    }

    fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    fn and(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// What the kinds of empire but the regular one are called, the wider before the narrower.
const CALLED: [(TraitAudience, Empires); 7] = [
    (TraitAudience::Gestalt, Empires::GESTALTS),
    (
        TraitAudience::Machine,
        Empires(
            1 << EmpireKind::MachineIntelligence as u8 | 1 << EmpireKind::IndividualMachine as u8,
        ),
    ),
    (
        TraitAudience::HiveMind,
        Empires(1 << EmpireKind::HiveMind as u8 | 1 << EmpireKind::Wilderness as u8),
    ),
    (
        TraitAudience::MachineIntelligence,
        Empires(1 << EmpireKind::MachineIntelligence as u8),
    ),
    (
        TraitAudience::Wilderness,
        Empires(1 << EmpireKind::Wilderness as u8),
    ),
    (
        TraitAudience::Nomadic,
        Empires(1 << EmpireKind::Nomadic as u8),
    ),
    (
        TraitAudience::IndividualMachine,
        Empires(1 << EmpireKind::IndividualMachine as u8),
    ),
];

/// A leader of `class` with every DLC and nothing special about them, their empire or the planet
/// they are on but what is given.
struct Leader<'a> {
    class: &'a str,
    /// Whether they are in an empire: the game's preview of a trait is of one who is not yet.
    owned: bool,
    ruler: bool,
    councillor: bool,
    empire: EmpireKind,
    triggers: &'a ScriptedTriggers,
}

/// Whether the trigger `key` asks for something a usual leader, empire or planet does not have,
/// such as `has_technology`, `has_edict` and `has_zone`.
fn asks_for_special(key: &str) -> bool {
    key.starts_with("has_") && !key.ends_with("_skill") && !matches!(key, "has_owner" | "has_ruler")
}

impl Subject for Leader<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        Some(match leaf {
            Condition::HostDlc(_) => true,
            Condition::Exists(scope) => self.owned || !is_empire_scope(scope),
            Condition::CountryType(kind) => kind == "default",
            Condition::HasModifier(_)
            | Condition::PlanetClass(_)
            | Condition::PlanetFlag(_)
            | Condition::HasDeposit(_) => false,
            Condition::Is(key, value) => match (key.as_str(), value.as_str()) {
                ("leader_class", class) => class == self.class,
                ("is_scope_type", scope) => scope == "country",
                ("gender" | "is_species_class", _) => return None,
                (key, value) => self.empire.holds(key, value).unwrap_or(false),
            },
            // A planet's owner compared with the leader's, for their own home planet.
            Condition::Unknown(key) if key == "is_same_value" => true,
            Condition::Unknown(key) if asks_for_special(key) => false,
            Condition::Call(key, want) if asks_for_special(key) => key.ends_with("_dlc") == *want,
            _ => return None,
        })
    }

    fn scope(&self, key: &str) -> Option<&dyn Subject> {
        is_leader_scope(key).then_some(self as &dyn Subject)
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        Some(self.triggers)
    }

    /// The game's own triggers, and those of its scripts that read an economy, a founder species
    /// or the galaxy, by what the kind of empire has.
    fn known_trigger(&self, name: &str) -> Option<bool> {
        Some(match name {
            "is_ruler" => self.ruler,
            "is_councilor" => self.councillor || self.ruler,
            "is_galactic_community_member" => true,
            "is_heir" | "is_immortal" | "is_at_war" | "is_leader_in_storm" => false,
            "country_uses_consumer_goods" => !self.empire.gestalt(),
            "country_uses_food" => {
                !self.empire.machine_intelligence() && !self.empire.individual_machine()
            }
            "country_uses_bio_ships" => false,
            _ => return self.empire.meets(name),
        })
    }
}

/// Any leader of `class` in an empire, usual or not, of the kind `empire` or of any.
struct Anyone<'a> {
    class: &'a str,
    empire: Option<EmpireKind>,
    councillor: bool,
    triggers: &'a ScriptedTriggers,
}

impl Subject for Anyone<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        match leaf {
            Condition::HostDlc(_) | Condition::Exists(_) => Some(true),
            Condition::Is(key, class) if key == "leader_class" => Some(class == self.class),
            Condition::Is(key, value) => self.empire?.holds(key, value),
            _ => None,
        }
    }

    fn scope(&self, key: &str) -> Option<&dyn Subject> {
        is_leader_scope(key).then_some(self as &dyn Subject)
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        Some(self.triggers)
    }

    fn known_trigger(&self, name: &str) -> Option<bool> {
        match name {
            "is_councilor" => self.councillor.then_some(true),
            _ => self.empire?.meets(name),
        }
    }
}

/// The usual leaders a block applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Audience {
    /// Rulers alone.
    ruler: bool,
    /// Every leader but rulers.
    not_ruler: bool,
    empires: Empires,
}

impl Audience {
    fn everyone() -> Self {
        Self {
            ruler: false,
            not_ruler: false,
            empires: Empires::all(),
        }
    }

    /// Whether it is for the usual leader of a regular empire.
    fn usual(self) -> bool {
        !self.ruler && self.empires.has(EmpireKind::Regular)
    }

    /// `None` for a block that takes more to tell of, or is for none of the class. With `only`,
    /// every empire is taken to be of that kind, so the block is for all of them or for none.
    fn of(
        when: Option<&Condition>,
        class: &str,
        scope: EffectScope,
        only: Option<EmpireKind>,
        triggers: &ScriptedTriggers,
    ) -> Option<Self> {
        let Some(when) = when else {
            return Some(Self::everyone());
        };
        let holds = |ruler| {
            Empires::those(|empire| {
                let leader = Leader {
                    class,
                    owned: true,
                    ruler,
                    councillor: scope == EffectScope::Council,
                    empire: only.unwrap_or(empire),
                    triggers,
                };
                when.evaluate(&leader) == Some(true)
            })
        };
        let (others, rulers) = (holds(false), holds(true));
        let regular = |empires: Empires| empires.has(EmpireKind::Regular);
        let ruler = !regular(others) && (regular(rulers) || others == Empires(0));
        let empires = if ruler { rulers } else { others };
        (empires != Empires(0)).then_some(Self {
            ruler,
            not_ruler: !ruler && !rulers.meets(others),
            empires,
        })
    }

    /// What its kinds of empire are called, and every kind the word covers; no word for the
    /// regular one.
    fn called(self) -> (Option<TraitAudience>, Empires) {
        if self.empires.has(EmpireKind::Regular) {
            return (None, Empires::all());
        }
        let both = Empires::those(|empire| {
            matches!(
                empire,
                EmpireKind::HiveMind | EmpireKind::MachineIntelligence
            )
        });
        CALLED
            .into_iter()
            .find(|(called, empires)| match called {
                TraitAudience::Gestalt => self.empires.covers(both),
                TraitAudience::Machine => self.empires.covers(*empires),
                TraitAudience::HiveMind => self.empires.has(EmpireKind::HiveMind),
                _ => self.empires.meets(*empires),
            })
            .map_or((None, Empires::all()), |(called, empires)| {
                (Some(called), empires)
            })
    }
}

/// The game's headings, read once for every trait.
pub(super) struct Headings {
    scopes: Vec<(HeadingKey, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HeadingKey {
    Scope(EffectScope),
    ScienceShip,
    CulturalEnvoy,
}

/// The headings in the order the game lists them.
const HEADINGS: [(HeadingKey, &str); 14] = [
    (HeadingKey::Scope(EffectScope::Leader), "THIS_LEADER_TXT"),
    (
        HeadingKey::Scope(EffectScope::HomePlanet),
        "BACKGROUND_PLANET_EFFECTS_TXT",
    ),
    (HeadingKey::Scope(EffectScope::Planet), "PLANET_EFFECTS_TXT"),
    (HeadingKey::Scope(EffectScope::Sector), "SECTOR_EFFECTS_TXT"),
    (HeadingKey::Scope(EffectScope::System), "SYSTEM_EFFECTS_TXT"),
    (HeadingKey::Scope(EffectScope::Fleet), "FLEET_EFFECTS_TXT"),
    (HeadingKey::ScienceShip, "SCIENCE_SHIP_EFFECTS_TXT"),
    (HeadingKey::Scope(EffectScope::Army), "ARMY_EFFECTS_TXT"),
    (HeadingKey::CulturalEnvoy, "CULTURAL_ENVOY_EFFECTS_TXT"),
    (HeadingKey::Scope(EffectScope::Galcom), "GALCOM_EFFECTS_TXT"),
    (
        HeadingKey::Scope(EffectScope::Federation),
        "FEDERATION_EFFECTS_TXT",
    ),
    (
        HeadingKey::Scope(EffectScope::Advocate),
        "ADVOCATE_EFFECTS_TXT",
    ),
    (
        HeadingKey::Scope(EffectScope::Council),
        "EMPIRE_EFFECTS_TXT",
    ),
    (
        HeadingKey::Scope(EffectScope::Empire),
        "EMPIRE_EFFECTS_W_ICON",
    ),
];

impl Headings {
    fn of(&self, scope: EffectScope, class: Option<&LeaderClassDef>) -> Option<String> {
        let key = match (scope, class) {
            (EffectScope::Assignment, Some(class)) if class.researches => HeadingKey::ScienceShip,
            (EffectScope::Assignment, Some(class)) if class.crews_envoys => {
                HeadingKey::CulturalEnvoy
            }
            (EffectScope::Assignment, _) => HeadingKey::Scope(EffectScope::Fleet),
            _ => HeadingKey::Scope(scope),
        };
        let found = self.scopes.iter().find(|(each, _)| *each == key);
        found.map(|(_, heading)| heading.clone())
    }

    /// The heading `line` is, a colon after it or not.
    fn in_text(&self, line: &TooltipLine) -> Option<&String> {
        let plain = line.plain();
        let words = plain.trim_end_matches(':').trim_end();
        let headings = self.scopes.iter().map(|(_, heading)| heading);
        headings.into_iter().find(|heading| *heading == words)
    }

    /// Where the game lists `heading`; a text without one goes last.
    fn place(&self, heading: Option<&String>) -> usize {
        (self.scopes.iter())
            .position(|(_, each)| Some(each) == heading)
            .unwrap_or(self.scopes.len())
    }
}

/// The lines under one heading, as they are read for one class.
#[derive(Debug)]
struct Group {
    heading: Option<String>,
    audience: Audience,
    per_level: bool,
    lines: Vec<String>,
}

impl Group {
    /// Adds a line of a text, which two blocks of a trait may share.
    fn add(&mut self, line: String) {
        if !self.lines.contains(&line) {
            self.lines.push(line);
        }
    }

    /// Whether `other` says the same of leaders this one is not for.
    fn same_for_others(&self, other: &Self) -> bool {
        let same_empires = self.audience.empires == other.audience.empires;
        let rulers = [self, other].map(|group| (group.audience.ruler, group.audience.not_ruler));
        let split = match rulers {
            [(false, true), (true, false)] | [(true, false), (false, true)] => same_empires,
            [one, two] => one == two && !self.audience.empires.meets(other.audience.empires),
        };
        split
            && self.heading == other.heading
            && self.per_level == other.per_level
            && self.lines.len() == other.lines.len()
            && self.lines.iter().all(|line| other.lines.contains(line))
    }

    fn merge(&mut self, other: &Self) {
        if self.audience.ruler != other.audience.ruler {
            self.audience.ruler = false;
            self.audience.not_ruler = false;
        }
        self.audience.empires = self.audience.empires.and(other.audience.empires);
    }

    fn who(&self) -> Vec<TraitAudience> {
        let ruler = self.audience.ruler.then_some(TraitAudience::Ruler);
        ruler.into_iter().chain(self.audience.called().0).collect()
    }

    /// Whom the reader would take the lines to be for, and who has lines of their own among
    /// `groups` instead.
    fn except(&self, groups: &[Self]) -> Vec<TraitAudience> {
        let beside = || (groups.iter()).filter(|group| group.heading == self.heading);
        let missing = self.audience.called().1.without(self.audience.empires);
        let told = beside()
            .filter(|group| group.audience.ruler == self.audience.ruler)
            .filter(|group| !group.audience.empires.has(EmpireKind::Regular))
            .fold(Empires(0), |all, group| all.and(group.audience.empires));
        let mut out = Vec::new();
        if self.audience.not_ruler && beside().any(|group| group.audience.ruler) {
            out.push(TraitAudience::Ruler);
        }
        let mut named = Empires(0);
        for (called, empires) in CALLED {
            let left = empires.without(named);
            if missing.covers(empires) && missing.meets(left) && told.meets(left) {
                out.push(called);
                named = named.and(empires);
            }
        }
        out
    }
}

#[derive(Default)]
struct Groups(Vec<Group>);

impl Groups {
    fn at(&mut self, heading: Option<String>, audience: Audience, per_level: bool) -> &mut Group {
        let place = self.0.iter().position(|group| {
            group.heading == heading && group.audience == audience && group.per_level == per_level
        });
        let place = place.unwrap_or_else(|| {
            self.0.push(Group {
                heading,
                audience,
                per_level,
                lines: Vec::new(),
            });
            self.0.len() - 1
        });
        &mut self.0[place]
    }

    /// Adds a text that may hold headings of its own.
    fn text(&mut self, lines: Vec<TooltipLine>, headings: &Headings) {
        // An indented text carries on from the lines above it.
        let carries_on = lines.first().is_some_and(|line| line.indent > 0);
        let mut above = self.0.iter().map(|group| &group.heading);
        let only = above
            .next()
            .filter(|first| above.all(|each| each == *first));
        let mut heading = only.filter(|_| carries_on).cloned().flatten();
        for line in lines {
            match headings.in_text(&line) {
                Some(found) => heading = Some(found.clone()),
                None => (self.at(heading.clone(), Audience::everyone(), false)).add(line.text),
            }
        }
    }

    /// The views of `class`, each audience's lines under a heading together, the usual one's
    /// first.
    fn views(self, class: &str) -> Vec<TraitEffectsView> {
        let mut groups: Vec<Group> = Vec::new();
        for group in self.0.into_iter().filter(|group| !group.lines.is_empty()) {
            match groups.iter_mut().find(|each| each.same_for_others(&group)) {
                Some(same) => same.merge(&group),
                None => groups.push(group),
            }
        }
        groups.sort_by_key(|group| !group.audience.usual());
        let mut views: Vec<TraitEffectsView> = Vec::new();
        for group in &groups {
            let (who, except) = (group.who(), group.except(&groups));
            let same = views.iter_mut().find(|view| {
                view.heading == group.heading
                    && view.who == who
                    && view.except == except
                    && view.per_level == group.per_level
            });
            match same {
                Some(view) => {
                    for line in &group.lines {
                        if !view.lines.contains(line) {
                            view.lines.push(line.clone());
                        }
                    }
                }
                None => views.push(TraitEffectsView {
                    heading: group.heading.clone(),
                    who,
                    except,
                    per_level: group.per_level,
                    classes: vec![class.to_owned()],
                    lines: group.lines.clone(),
                }),
            }
        }
        views
    }
}

/// What a trait does for one class, as it is gathered.
#[derive(Default)]
pub(super) struct Told {
    groups: Groups,
    /// Whether something it does was left out.
    pub(super) unlisted: bool,
}

impl Told {
    /// The lines of `text`, noting one that lost any.
    fn read(&mut self, text: Tooltip) -> Vec<TooltipLine> {
        self.unlisted |= !text.whole;
        text.lines
    }

    fn text(&mut self, text: Tooltip, headings: &Headings) {
        let lines = self.read(text);
        self.groups.text(lines, headings);
    }

    pub(super) fn strings(&mut self, text: Tooltip) -> Vec<String> {
        let lines = self.read(text);
        lines.into_iter().map(|line| line.text).collect()
    }
}

impl GameData {
    pub(super) fn trait_headings(&self) -> Headings {
        Headings {
            scopes: HEADINGS
                .into_iter()
                .filter_map(|(at, key)| Some((at, self.trait_text(key).lines.first()?.plain())))
                .collect(),
        }
    }

    /// What `def` does for each kind of empire that settles it, where that is something else than
    /// `every`, what `trait_effects` gives for all of them.
    pub(super) fn trait_empire_effects(
        &self,
        def: &LeaderTraitDef,
        headings: &Headings,
        every: (&[TraitEffectsView], &[String]),
    ) -> Vec<TraitEmpireEffects> {
        let mut out: Vec<TraitEmpireEffects> = Vec::new();
        for kind in EmpireKind::ALL {
            if !self.settles(def, kind) {
                continue;
            }
            let (effects, unlisted) = self.trait_effects(def, headings, Some(kind));
            if (effects.as_slice(), unlisted.as_slice()) == every {
                continue;
            }
            let same =
                (out.iter_mut()).find(|each| each.effects == effects && each.unlisted == unlisted);
            match same {
                Some(each) => each.empires.push(kind),
                None => out.push(TraitEmpireEffects {
                    empires: vec![kind],
                    effects,
                    unlisted,
                }),
            }
        }
        out
    }

    /// Whether being of `kind` rules out every effect of `def` that is listed for some empires and
    /// not for a usual one of that kind. What an empire spends or a flag it has may still bring one.
    fn settles(&self, def: &LeaderTraitDef, kind: EmpireKind) -> bool {
        let effects = &def.effects;
        let settled = |when: Option<&Condition>, scope, listed: fn(Audience) -> bool| {
            self.trait_classes(def).into_iter().all(|class| {
                let lists = |only| {
                    Audience::of(when, class, scope, only, &self.scripted_triggers)
                        .is_some_and(listed)
                };
                !lists(None)
                    || lists(Some(kind))
                    || !self.can_hold(when, (class, Some(kind)), scope)
            })
        };
        let mut blocks = (effects.modifiers.iter()).filter(|_| effects.tooltip.is_none());
        blocks.all(|block| settled(block.when.as_ref(), block.scope, |_| true))
            && (effects.descriptions.iter())
                .all(|each| settled(each.when.as_ref(), EffectScope::Leader, Audience::usual))
    }

    fn trait_classes<'a>(&'a self, def: &'a LeaderTraitDef) -> Vec<&'a str> {
        match &def.classes {
            TraitClasses::All => self.leader_classes.iter().map(|c| c.key.as_str()).collect(),
            TraitClasses::Only(classes) => classes.iter().map(String::as_str).collect(),
        }
    }

    /// What `def` does for each class that can have it, what is the same for several once, and
    /// the classes it does more for than is listed: in every kind of empire, or in `only` one.
    pub(super) fn trait_effects(
        &self,
        def: &LeaderTraitDef,
        headings: &Headings,
        only: Option<EmpireKind>,
    ) -> (Vec<TraitEffectsView>, Vec<String>) {
        let mut views: Vec<TraitEffectsView> = Vec::new();
        let mut unlisted = Vec::new();
        for class in self.trait_classes(def) {
            let told = self.class_effects(&def.effects, class, headings, only);
            if told.unlisted {
                unlisted.push(class.to_owned());
            }
            let mut own = told.groups.views(class);
            // A text that replaces the modifiers keeps its own order.
            if def.effects.tooltip.is_none() {
                own.sort_by_key(|view| headings.place(view.heading.as_ref()));
            }
            // Views are shared only where that keeps each class's in order.
            let mut next = 0;
            for view in own {
                let same = views[next..].iter().position(|each| {
                    let classes = view.classes.clone();
                    let each = TraitEffectsView {
                        classes,
                        ..each.clone()
                    };
                    each == view
                });
                match same {
                    Some(at) => {
                        next += at;
                        views[next].classes.push(class.to_owned());
                    }
                    None => views.insert(next, view),
                }
                next += 1;
            }
        }
        (views, unlisted)
    }

    fn class_effects(
        &self,
        def: &TraitEffects,
        class: &str,
        headings: &Headings,
        only: Option<EmpireKind>,
    ) -> Told {
        let mut told = Told::default();
        let shown = |when: Option<&Condition>| {
            Audience::of(
                when,
                class,
                EffectScope::Leader,
                only,
                &self.scripted_triggers,
            )
            .is_some_and(Audience::usual)
        };
        let exclusive = def.descriptions.iter().filter(|each| each.exclusive);
        if let Some(only) = exclusive.into_iter().find(|each| shown(each.when.as_ref())) {
            told.text(self.trait_text(&only.text), headings);
            return told;
        }
        match &def.tooltip {
            Some(tooltip) => told.text(self.trait_text(tooltip), headings),
            None => {
                for block in &def.modifiers {
                    self.add_block(block, &def.modifiers, (class, only), headings, &mut told);
                }
            }
        }
        self.add_abilities(def, headings, &mut told);
        for text in &def.added_tooltips {
            told.text(self.trait_text(text), headings);
        }
        for each in def.descriptions.iter().filter(|each| !each.exclusive) {
            if shown(each.when.as_ref()) {
                told.text(self.trait_text(&each.text), headings);
            } else {
                told.unlisted |=
                    self.can_hold(each.when.as_ref(), (class, only), EffectScope::Leader);
            }
        }
        told
    }

    fn add_abilities(&self, def: &TraitEffects, headings: &Headings, told: &mut Told) {
        let abilities = [
            (def.immortal, EffectScope::Leader, "TRAIT_IMMORTAL_LEADERS"),
            (def.no_retreat, EffectScope::Fleet, "NO_RETREAT_DESC"),
            (
                def.ftl_inhibitor,
                EffectScope::Army,
                "leader_trait_ftl_inhibitor",
            ),
        ];
        for (_, scope, key) in abilities.into_iter().filter(|(has, ..)| *has) {
            let lines = told.strings(self.trait_text(key));
            let heading = headings.of(scope, None);
            let group = told.groups.at(heading, Audience::everyone(), false);
            lines.into_iter().for_each(|line| group.add(line));
        }
    }

    /// Whether some leader of `class` in an empire, of the kind `empire` where given, meets `when`.
    fn can_hold(
        &self,
        when: Option<&Condition>,
        (class, empire): (&str, Option<EmpireKind>),
        scope: EffectScope,
    ) -> bool {
        let anyone = Anyone {
            class,
            empire,
            councillor: scope == EffectScope::Council,
            triggers: &self.scripted_triggers,
        };
        when.is_none_or(|when| when.evaluate(&anyone) != Some(false))
    }

    /// Whether `block` is for a leader the game previews, one in no empire yet.
    fn previews(&self, block: &TraitModifier, class: &str) -> bool {
        let leader = Leader {
            class,
            owned: false,
            ruler: false,
            councillor: block.scope == EffectScope::Council,
            empire: EmpireKind::Regular,
            triggers: &self.scripted_triggers,
        };
        (block.when.as_ref()).is_some_and(|when| when.evaluate(&leader) == Some(true))
            && !self.can_hold(block.when.as_ref(), (class, None), block.scope)
    }

    /// Adds `block`, one of the trait's `blocks`.
    fn add_block(
        &self,
        block: &TraitModifier,
        blocks: &[TraitModifier],
        (class, only): (&str, Option<EmpireKind>),
        headings: &Headings,
        told: &mut Told,
    ) {
        let when = block.when.as_ref();
        let in_words = block.condition_text.is_some()
            || block.unmet_text.is_some()
            || (block.always_shown && block.line_text.is_some());
        let can_hold = || self.can_hold(when, (class, only), block.scope);
        let audience = Audience::of(when, class, block.scope, only, &self.scripted_triggers)
            .or_else(|| (in_words && (only.is_none() || can_hold())).then(Audience::everyone));
        let Some(audience) = audience else {
            told.unlisted |= can_hold();
            return;
        };
        let mut per_level = false;
        let lines = match (
            &block.line_text,
            self.scale(&block.scale, (class, only), audience),
        ) {
            // The text of a line says what it is multiplied by.
            (Some(_), _) => self.block_lines(block, 1.0, told),
            (None, Some(by)) => self.block_lines(block, by, told),
            (None, None) if block.scale == Scale::Skill => {
                per_level = true;
                self.block_lines(block, 1.0, told)
            }
            (None, None) => {
                let preview = (blocks.iter())
                    .find(|each| each.scope == block.scope && self.previews(each, class));
                match preview {
                    Some(preview) => self.block_lines(preview, 1.0, told),
                    None => {
                        told.unlisted |= !block.lines.is_empty();
                        Vec::new()
                    }
                }
            }
        };
        let mut texts = |keys: &[String]| -> Vec<String> {
            (keys.iter())
                .flat_map(|key| told.strings(self.trait_text(key)))
                .collect()
        };
        let tooltips = texts(&block.tooltips);
        if lines.is_empty() && tooltips.is_empty() {
            return;
        }
        let above = texts(block.condition_text.as_slice());
        let below = match above.is_empty() {
            true => texts(block.unmet_text.as_slice()),
            false => Vec::new(),
        };
        let heading = headings.of(block.scope, self.leader_classes.get(class));
        let group = told.groups.at(heading, audience, per_level);
        for line in [above, lines, tooltips, below].into_iter().flatten() {
            group.add(line);
        }
    }

    /// The modifiers of `block` that have a name and a value, multiplied by `by`.
    pub(super) fn block_lines(
        &self,
        block: &TraitModifier,
        by: f64,
        told: &mut Told,
    ) -> Vec<String> {
        told.unlisted |= block.unread;
        let mut lines = Vec::new();
        for (key, value) in &block.lines {
            match self.loc.names_modifier(key) {
                true => {
                    let text = self.modifier_text_lines(block, key, value * by);
                    lines.extend(told.strings(text));
                }
                false => told.unlisted = true,
            }
        }
        lines
    }

    fn modifier_text_lines(&self, block: &TraitModifier, key: &str, value: f64) -> Tooltip {
        let Some(text) = &block.line_text else {
            let line = self.loc.modifier_line(key, value);
            let text = filled(&line, &|name, format| self.trait_number(name, format));
            let whole = !text.contains('$');
            let line = whole.then_some(TooltipLine { indent: 0, text });
            return Tooltip {
                lines: line.into_iter().collect(),
                whole,
            };
        };
        let fill = |name: &str, format: &str| match name {
            "NAME" => Some(self.loc.modifier_name(key)),
            "VALUE" => Some(modifier_amount(key, value)),
            _ => self.trait_number(name, format),
        };
        self.loc.tooltip(text, &fill)
    }

    fn scale(
        &self,
        scale: &Scale,
        (class, only): (&str, Option<EmpireKind>),
        audience: Audience,
    ) -> Option<f64> {
        match scale {
            Scale::By(by) => Some(*by),
            Scale::Value(name) => self
                .script_values
                .get(name)?
                .value
                .as_ref()?
                .settled(&Leader {
                    class,
                    owned: true,
                    ruler: audience.ruler,
                    councillor: false,
                    empire: only.unwrap_or(EmpireKind::Regular),
                    triggers: &self.scripted_triggers,
                }),
            Scale::Skill | Scale::Unknown => None,
        }
    }

    /// A text of a trait, with the script variables and organisations it names.
    pub(super) fn trait_text(&self, key: &str) -> Tooltip {
        let fill = |name: &str, format: &str| match name {
            "GALCOM_NAME" => self.loc.name("GALACTIC_COMMUNITY"),
            "FEDERATION_NAME" => self.loc.name("FEDERATION"),
            _ => self.trait_number(name, format),
        };
        self.loc.tooltip(key, &fill)
    }

    /// `$@name|format$`, a script variable as a text prints it.
    fn trait_number(&self, name: &str, format: &str) -> Option<String> {
        let value = self.variables.get(name.strip_prefix('@')?)?;
        formatted(value.parse().ok()?, format)
    }
}
