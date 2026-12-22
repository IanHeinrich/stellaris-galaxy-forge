//! What a leader trait does, under the headings the game's tooltip gives it.
//!
//! The game shows a triggered modifier only while its condition holds. A condition is judged here
//! for a usual leader, one with no other trait who neither rules nor leads in a war, of a usual
//! empire. A block that needs a ruler or another kind of empire is labelled with what it needs,
//! and one that needs anything else is left out unless the game has a text for its condition.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::GameData;
use crate::condition::{Condition, Subject, is_empire_scope};
use crate::loc::modifiers::{TooltipLine, filled, formatted, modifier_amount};
use crate::registries::leader_classes::LeaderClassDef;
use crate::registries::leader_traits::{LeaderTraitDef, TraitClasses};
use crate::registries::scripted_triggers::ScriptedTriggers;
use crate::registries::trait_effects::{EffectScope, Scale, TraitEffects, TraitModifier};

/// Effects of a trait that apply in one place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TraitEffectsView {
    /// The game's words for where they apply, such as "Military Fleet Effects"; `None` for a text
    /// that names no place.
    pub heading: Option<String>,
    /// What the leader or their empire must be, when the usual ones are not.
    pub when: Option<TraitCondition>,
    /// The leader classes the lines hold for, some or all of the trait's.
    pub classes: Vec<String>,
    /// The game's text with its `£icon£` and `§Y…§!` markup, a line each.
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TraitCondition {
    Ruler,
    /// A hive mind or a machine intelligence.
    Gestalt,
    HiveMind,
    Wilderness,
    MachineIntelligence,
    /// A machine empire that is no gestalt.
    IndividualMachine,
    Nomadic,
    /// The lines are for each level of the leader.
    SkillLevel,
}

/// The kinds of empire a condition tells apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Empire {
    Regular,
    Nomadic,
    IndividualMachine,
    Hive,
    Wilderness,
    Machine,
}

impl Empire {
    fn gestalt(self) -> bool {
        matches!(self, Self::Hive | Self::Wilderness | Self::Machine)
    }
}

/// The empires that are not [`Empire::Regular`], the wider before the narrower.
const OTHER_EMPIRES: [(Empire, TraitCondition); 5] = [
    (Empire::Hive, TraitCondition::HiveMind),
    (Empire::Machine, TraitCondition::MachineIntelligence),
    (Empire::Wilderness, TraitCondition::Wilderness),
    (Empire::Nomadic, TraitCondition::Nomadic),
    (Empire::IndividualMachine, TraitCondition::IndividualMachine),
];

/// A leader of `class` with every DLC and nothing special about them but what is given.
struct Leader<'a> {
    class: &'a str,
    ruler: bool,
    councillor: bool,
    empire: Empire,
    triggers: &'a ScriptedTriggers,
}

impl Subject for Leader<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        Some(match leaf {
            Condition::HostDlc(_) | Condition::Exists(_) => true,
            Condition::CountryType(kind) => kind == "default",
            Condition::HasModifier(_) | Condition::PlanetClass(_) => false,
            Condition::Is(key, value) => match (key.as_str(), value.as_str()) {
                ("leader_class", class) => class == self.class,
                ("is_scope_type", scope) => scope == "country",
                ("has_authority", "auth_hive_mind") => {
                    matches!(self.empire, Empire::Hive | Empire::Wilderness)
                }
                ("has_authority", "auth_machine_intelligence") => self.empire == Empire::Machine,
                ("has_ethic", "ethic_gestalt_consciousness") => self.empire.gestalt(),
                ("has_origin", "origin_wilderness") => self.empire == Empire::Wilderness,
                ("gender" | "is_species_class", _) => return None,
                _ => false,
            },
            // A planet's owner compared with the leader's, for their own home planet.
            Condition::Unknown(key) if key == "is_same_value" => true,
            _ => return None,
        })
    }

    fn scope(&self, key: &str) -> Option<&dyn Subject> {
        is_empire_scope(key).then_some(self as &dyn Subject)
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
            "is_gestalt" => self.empire.gestalt(),
            "is_nomadic" => self.empire == Empire::Nomadic,
            "is_galactic_community_member" => true,
            "is_heir" | "is_immortal" | "is_at_war" | "is_leader_in_storm" => false,
            "is_individual_machine" => self.empire == Empire::IndividualMachine,
            "country_uses_consumer_goods" => !self.empire.gestalt(),
            "country_uses_food" => {
                !matches!(self.empire, Empire::Machine | Empire::IndividualMachine)
            }
            "country_uses_bio_ships" => false,
            _ => return None,
        })
    }
}

/// Whether a block applies to a leader.
enum Applies {
    /// To the usual one.
    Usually,
    When(TraitCondition),
    /// Only to one it takes more to tell of, or to none of the class.
    Unsettled,
}

fn applies(
    when: Option<&Condition>,
    class: &str,
    scope: EffectScope,
    triggers: &ScriptedTriggers,
) -> Applies {
    let Some(when) = when else {
        return Applies::Usually;
    };
    let holds = |ruler, empire| {
        when.evaluate(&Leader {
            class,
            ruler,
            councillor: scope == EffectScope::Council,
            empire,
            triggers,
        }) == Some(true)
    };
    if holds(false, Empire::Regular) {
        return Applies::Usually;
    }
    if holds(true, Empire::Regular) {
        return Applies::When(TraitCondition::Ruler);
    }
    if holds(false, Empire::Hive) && holds(false, Empire::Machine) {
        return Applies::When(TraitCondition::Gestalt);
    }
    OTHER_EMPIRES
        .into_iter()
        .find(|(empire, _)| holds(false, *empire))
        .map_or(Applies::Unsettled, |(_, label)| Applies::When(label))
}

/// The game's headings, read once for every trait.
pub(super) struct Headings {
    /// Every heading a text can hold.
    all: Vec<String>,
    scopes: Vec<(HeadingKey, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HeadingKey {
    Scope(EffectScope),
    ScienceShip,
    CulturalEnvoy,
}

const HEADINGS: [(HeadingKey, &str); 14] = [
    (HeadingKey::Scope(EffectScope::Leader), "THIS_LEADER_TXT"),
    (
        HeadingKey::Scope(EffectScope::Council),
        "EMPIRE_EFFECTS_TXT",
    ),
    (HeadingKey::Scope(EffectScope::Planet), "PLANET_EFFECTS_TXT"),
    (HeadingKey::Scope(EffectScope::System), "SYSTEM_EFFECTS_TXT"),
    (HeadingKey::Scope(EffectScope::Sector), "SECTOR_EFFECTS_TXT"),
    (HeadingKey::Scope(EffectScope::Fleet), "FLEET_EFFECTS_TXT"),
    (HeadingKey::Scope(EffectScope::Army), "ARMY_EFFECTS_TXT"),
    (HeadingKey::Scope(EffectScope::Galcom), "GALCOM_EFFECTS_TXT"),
    (
        HeadingKey::Scope(EffectScope::Federation),
        "FEDERATION_EFFECTS_TXT",
    ),
    (
        HeadingKey::Scope(EffectScope::HomePlanet),
        "BACKGROUND_PLANET_EFFECTS_TXT",
    ),
    (
        HeadingKey::Scope(EffectScope::Advocate),
        "ADVOCATE_EFFECTS_TXT",
    ),
    (
        HeadingKey::Scope(EffectScope::Empire),
        "EMPIRE_EFFECTS_W_ICON",
    ),
    (HeadingKey::ScienceShip, "SCIENCE_SHIP_EFFECTS_TXT"),
    (HeadingKey::CulturalEnvoy, "CULTURAL_ENVOY_EFFECTS_TXT"),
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
        self.all.iter().find(|heading| *heading == words)
    }
}

/// The lines under one heading, as they are read for one class.
#[derive(Debug, PartialEq, Eq)]
struct Group {
    heading: Option<String>,
    when: Option<TraitCondition>,
    lines: Vec<String>,
}

#[derive(Default)]
struct Groups(Vec<Group>);

impl Groups {
    /// The group of `heading` and `when`, beside the others of the heading.
    fn at(&mut self, heading: Option<String>, when: Option<TraitCondition>) -> &mut Group {
        let same = |group: &Group| group.heading == heading;
        let place = match self.0.iter().position(|g| same(g) && g.when == when) {
            Some(place) => place,
            None => {
                let last = self.0.iter().rposition(same);
                let place = last.map_or(self.0.len(), |last| last + 1);
                let lines = Vec::new();
                self.0.insert(
                    place,
                    Group {
                        heading,
                        when,
                        lines,
                    },
                );
                place
            }
        };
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
                None => self.at(heading.clone(), None).add(line.text),
            }
        }
    }

    /// The groups that say anything the usual leader's do not.
    fn told(self) -> Vec<Group> {
        let repeats = |group: &Group| {
            group.when.is_some()
                && self.0.iter().any(|usual| {
                    usual.when.is_none()
                        && usual.heading == group.heading
                        && group.lines.iter().all(|line| usual.lines.contains(line))
                })
        };
        let kept: Vec<bool> = self
            .0
            .iter()
            .map(|g| !g.lines.is_empty() && !repeats(g))
            .collect();
        (self.0.into_iter().zip(kept))
            .filter_map(|(group, kept)| kept.then_some(group))
            .collect()
    }
}

impl Group {
    /// Adds a line of a text, which two blocks of a trait may share.
    fn add(&mut self, line: String) {
        if !self.lines.contains(&line) {
            self.lines.push(line);
        }
    }
}

impl GameData {
    pub(super) fn trait_headings(&self) -> Headings {
        let scopes: Vec<(HeadingKey, String)> = HEADINGS
            .into_iter()
            .filter_map(|(at, key)| Some((at, self.trait_text(key).first()?.plain())))
            .collect();
        Headings {
            all: scopes.iter().map(|(_, heading)| heading.clone()).collect(),
            scopes,
        }
    }

    /// What `def` does for each class that can have it, what is the same for several once.
    pub(super) fn trait_effects(
        &self,
        def: &LeaderTraitDef,
        headings: &Headings,
    ) -> Vec<TraitEffectsView> {
        let all = self.leader_classes.iter().map(|class| class.key.as_str());
        let classes: Vec<&str> = match &def.classes {
            TraitClasses::All => all.collect(),
            TraitClasses::Only(classes) => classes.iter().map(String::as_str).collect(),
        };
        let mut views: Vec<TraitEffectsView> = Vec::new();
        for class in classes {
            for group in self.class_effects(&def.effects, class, headings) {
                let same = views.iter_mut().find(|view| {
                    view.heading == group.heading
                        && view.when == group.when
                        && view.lines == group.lines
                });
                match same {
                    Some(view) => view.classes.push(class.to_owned()),
                    None => views.push(TraitEffectsView {
                        heading: group.heading,
                        when: group.when,
                        classes: vec![class.to_owned()],
                        lines: group.lines,
                    }),
                }
            }
        }
        views
    }

    fn class_effects(&self, def: &TraitEffects, class: &str, headings: &Headings) -> Vec<Group> {
        let shown = |when: Option<&Condition>| {
            matches!(
                applies(when, class, EffectScope::Leader, &self.scripted_triggers),
                Applies::Usually
            )
        };
        let mut groups = Groups::default();
        let descriptions = || def.descriptions.iter().filter(|d| shown(d.when.as_ref()));
        if let Some(only) = descriptions().find(|d| d.exclusive) {
            groups.text(self.trait_text(&only.text), headings);
            return groups.told();
        }
        match &def.tooltip {
            Some(tooltip) => groups.text(self.trait_text(tooltip), headings),
            None => {
                for block in &def.modifiers {
                    self.add_block(block, class, headings, &mut groups);
                }
            }
        }
        self.add_abilities(def, headings, &mut groups);
        for text in &def.added_tooltips {
            groups.text(self.trait_text(text), headings);
        }
        for description in descriptions() {
            groups.text(self.trait_text(&description.text), headings);
        }
        groups.told()
    }

    fn add_abilities(&self, def: &TraitEffects, headings: &Headings, groups: &mut Groups) {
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
            let group = groups.at(headings.of(scope, None), None);
            for line in self.trait_text(key) {
                group.add(line.text);
            }
        }
    }

    fn add_block(
        &self,
        block: &TraitModifier,
        class: &str,
        headings: &Headings,
        groups: &mut Groups,
    ) {
        let when = block.when.as_ref();
        let told = block.condition_text.is_some()
            || block.unmet_text.is_some()
            || (block.always_shown && block.line_text.is_some());
        let label = match applies(when, class, block.scope, &self.scripted_triggers) {
            Applies::Usually => None,
            Applies::When(label) => Some(label),
            Applies::Unsettled if told => None,
            Applies::Unsettled => return,
        };
        let (lines, label) = self.block_lines(block, class, label);
        let texts = |keys: &[String]| -> Vec<String> {
            (keys.iter())
                .flat_map(|key| self.trait_text(key))
                .map(|line| line.text)
                .collect()
        };
        let texts_of = |key: &Option<String>| texts(key.as_slice());
        let tooltips = texts(&block.tooltips);
        if lines.is_empty() && tooltips.is_empty() {
            return;
        }
        let class = self.leader_classes.get(class);
        let group = groups.at(headings.of(block.scope, class), label);
        let above = texts_of(&block.condition_text);
        let below = match above.is_empty() {
            true => texts_of(&block.unmet_text),
            false => Vec::new(),
        };
        for line in [above, lines, tooltips, below].into_iter().flatten() {
            group.add(line);
        }
    }

    /// The modifiers of `block`, and `label` or what else they are for: none when what they are
    /// multiplied by is not known.
    fn block_lines(
        &self,
        block: &TraitModifier,
        class: &str,
        label: Option<TraitCondition>,
    ) -> (Vec<String>, Option<TraitCondition>) {
        // The text of a line says what it is multiplied by.
        let (by, label) = match (&block.line_text, self.scale(&block.scale, class)) {
            (Some(_), _) => (1.0, label),
            (None, Some(by)) => (by, label),
            (None, None) if block.scale == Scale::Skill && label.is_none() => {
                (1.0, Some(TraitCondition::SkillLevel))
            }
            (None, None) => return (Vec::new(), label),
        };
        let lines = (block.lines.iter())
            .filter(|(key, _)| self.loc.names_modifier(key))
            .flat_map(|(key, value)| self.modifier_text_lines(block, key, value * by))
            .collect();
        (lines, label)
    }

    fn modifier_text_lines(&self, block: &TraitModifier, key: &str, value: f64) -> Vec<String> {
        let Some(text) = &block.line_text else {
            let line = self.loc.modifier_line(key, value);
            let line = filled(&line, &|name, format| self.trait_number(name, format));
            return (!line.contains('$')).then_some(line).into_iter().collect();
        };
        let fill = |name: &str, format: &str| match name {
            "NAME" => Some(self.loc.modifier_name(key)),
            "VALUE" => Some(modifier_amount(key, value)),
            _ => self.trait_number(name, format),
        };
        let lines = self.loc.tooltip(text, &fill);
        lines.into_iter().map(|line| line.text).collect()
    }

    fn scale(&self, scale: &Scale, class: &str) -> Option<f64> {
        match scale {
            Scale::By(by) => Some(*by),
            Scale::Value(name) => self
                .script_values
                .get(name)?
                .value
                .as_ref()?
                .settled(&Leader {
                    class,
                    ruler: false,
                    councillor: false,
                    empire: Empire::Regular,
                    triggers: &self.scripted_triggers,
                }),
            Scale::Skill | Scale::Unknown => None,
        }
    }

    /// A text of a trait, with the script variables and organisations it names.
    fn trait_text(&self, key: &str) -> Vec<TooltipLine> {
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
