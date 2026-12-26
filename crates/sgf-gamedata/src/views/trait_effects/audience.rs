//! Whom a trait's effect reaches: its condition judged for the usual leader of every kind of
//! empire.

use super::TraitAudience;
use crate::condition::{Condition, Subject, is_empire_scope, is_leader_scope};
use crate::registries::scripted_triggers::ScriptedTriggers;
use crate::registries::trait_effects::EffectScope;
use crate::views::empire_kind::EmpireKind;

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
pub(super) struct Empires(pub(super) u8);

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

    pub(super) fn all() -> Self {
        Self::those(|_| true)
    }

    pub(super) fn has(self, empire: EmpireKind) -> bool {
        self.meets(Self(1 << empire as u8))
    }

    pub(super) fn meets(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    pub(super) fn covers(self, other: Self) -> bool {
        other.0 & !self.0 == 0
    }

    pub(super) fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    pub(super) fn and(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// What the kinds of empire but the regular one are called, the wider before the narrower.
pub(super) const CALLED: [(TraitAudience, Empires); 7] = [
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
pub(super) struct Leader<'a> {
    pub(super) class: &'a str,
    /// Whether they are in an empire: the game's preview of a trait is of one who is not yet.
    pub(super) owned: bool,
    pub(super) ruler: bool,
    pub(super) councillor: bool,
    pub(super) empire: EmpireKind,
    pub(super) triggers: &'a ScriptedTriggers,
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
pub(super) struct Anyone<'a> {
    pub(super) class: &'a str,
    pub(super) empire: Option<EmpireKind>,
    pub(super) councillor: bool,
    pub(super) triggers: &'a ScriptedTriggers,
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
pub(super) struct Audience {
    /// Rulers alone.
    pub(super) ruler: bool,
    /// Every leader but rulers.
    pub(super) not_ruler: bool,
    pub(super) empires: Empires,
}

impl Audience {
    pub(super) fn everyone() -> Self {
        Self {
            ruler: false,
            not_ruler: false,
            empires: Empires::all(),
        }
    }

    /// Whether it is for the usual leader of a regular empire.
    pub(super) fn usual(self) -> bool {
        !self.ruler && self.empires.has(EmpireKind::Regular)
    }

    /// `None` for a block that takes more to tell of, or is for none of the class. With `only`,
    /// every empire is taken to be of that kind, so the block is for all of them or for none.
    pub(super) fn of(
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
    pub(super) fn called(self) -> (Option<TraitAudience>, Empires) {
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
