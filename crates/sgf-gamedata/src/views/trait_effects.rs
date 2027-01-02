//! What a leader trait does, under the headings the game's tooltip gives it and in its order.
//!
//! The game shows a triggered modifier only while its condition holds. A condition is judged here
//! for a usual leader, one with no other trait who neither rules nor is at war, of every kind of
//! empire at once, and again of each kind alone. A block that needs a ruler or another kind of
//! empire says so, one that needs anything else is left out unless the game has a text for its
//! condition, and the view says for which classes something was left out.

mod audience;
mod groups;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::GameData;
use crate::condition::Condition;
use crate::loc::good::coloured_amount;
use crate::loc::modifiers::{Tooltip, TooltipLine, filled, formatted};
use crate::registries::leader_traits::{LeaderTraitDef, TraitClasses};
use crate::registries::trait_effects::{EffectScope, Scale, TraitEffects, TraitModifier};
use crate::views::empire_kind::EmpireKind;
use audience::{Anyone, Audience, Leader};
use groups::HEADINGS;

pub(super) use groups::{Headings, Told};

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
            TraitClasses::All => self
                .leaders
                .leader_classes
                .iter()
                .map(|c| c.key.as_str())
                .collect(),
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
        let heading = headings.of(block.scope, self.leaders.leader_classes.get(class));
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
            let amount = coloured_amount(key, value);
            let line = format!("{amount} {}", self.loc.modifier_name(key));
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
            "VALUE" => Some(coloured_amount(key, value)),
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
