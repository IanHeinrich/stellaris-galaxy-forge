//! The lines of a trait's effects as they are gathered, under the game's headings.

use super::audience::{Audience, CALLED, Empires};
use super::{TraitAudience, TraitEffectsView};
use crate::loc::modifiers::{Tooltip, TooltipLine};
use crate::registries::leader_classes::LeaderClassDef;
use crate::registries::trait_effects::EffectScope;
use crate::views::empire_kind::EmpireKind;

/// The game's headings, read once for every trait.
pub(in crate::views) struct Headings {
    pub(super) scopes: Vec<(HeadingKey, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum HeadingKey {
    Scope(EffectScope),
    ScienceShip,
    CulturalEnvoy,
}

/// The headings in the order the game lists them.
pub(super) const HEADINGS: [(HeadingKey, &str); 14] = [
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
    pub(super) fn of(&self, scope: EffectScope, class: Option<&LeaderClassDef>) -> Option<String> {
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
    pub(super) fn place(&self, heading: Option<&String>) -> usize {
        (self.scopes.iter())
            .position(|(_, each)| Some(each) == heading)
            .unwrap_or(self.scopes.len())
    }
}

/// The lines under one heading, as they are read for one class.
#[derive(Debug)]
pub(super) struct Group {
    pub(super) heading: Option<String>,
    pub(super) audience: Audience,
    pub(super) per_level: bool,
    pub(super) lines: Vec<String>,
}

impl Group {
    /// Adds a line of a text, which two blocks of a trait may share.
    pub(super) fn add(&mut self, line: String) {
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

    pub(super) fn who(&self) -> Vec<TraitAudience> {
        let ruler = self.audience.ruler.then_some(TraitAudience::Ruler);
        ruler.into_iter().chain(self.audience.called().0).collect()
    }

    /// Whom the reader would take the lines to be for, and who has lines of their own among
    /// `groups` instead.
    pub(super) fn except(&self, groups: &[Self]) -> Vec<TraitAudience> {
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
pub(super) struct Groups(pub(super) Vec<Group>);

impl Groups {
    pub(super) fn at(
        &mut self,
        heading: Option<String>,
        audience: Audience,
        per_level: bool,
    ) -> &mut Group {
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
    pub(super) fn text(&mut self, lines: Vec<TooltipLine>, headings: &Headings) {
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
    pub(super) fn views(self, class: &str) -> Vec<TraitEffectsView> {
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
pub(in crate::views) struct Told {
    pub(super) groups: Groups,
    /// Whether something it does was left out.
    pub(in crate::views) unlisted: bool,
}

impl Told {
    /// The lines of `text`, noting one that lost any.
    pub(super) fn read(&mut self, text: Tooltip) -> Vec<TooltipLine> {
        self.unlisted |= !text.whole;
        text.lines
    }

    pub(super) fn text(&mut self, text: Tooltip, headings: &Headings) {
        let lines = self.read(text);
        self.groups.text(lines, headings);
    }

    pub(in crate::views) fn strings(&mut self, text: Tooltip) -> Vec<String> {
        let lines = self.read(text);
        lines.into_iter().map(|line| line.text).collect()
    }
}
