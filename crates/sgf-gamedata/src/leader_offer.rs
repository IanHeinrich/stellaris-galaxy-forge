//! The trait picks a leader gets for a level raised in the editor: the first is rolled here, as
//! the game rolls the offer it puts on the table, and the game rolls the rest as each is taken.

use std::collections::HashSet;

use sgf_core::entity::{EntityError, get_government, get_leaders};
use sgf_core::ops::Op;
use sgf_core::session::Session;
use sgf_core::views::government::EmpireGovernment;
use sgf_core::views::leaders::LeaderView;

use crate::GameData;
use crate::condition::{Condition, Subject, is_empire_scope};
use crate::layouts::SaveFacts;
use crate::registries::leader_traits::{LeaderTraitDef, LeaderTraitKind, TraitClasses};
use crate::registries::scripted_triggers::ScriptedTriggers;
use crate::requirements::{Empire, Fit, Holding, judge};
use crate::rng::Rng;

/// The DLC that brings veteran classes and destiny traits, as `host_has_dlc` names it.
const PARAGONS: &str = "Galactic Paragons";

/// The op that sets leader `leader` of country `country` to `level`, with the first of the trait
/// picks a raise brings rolled from `gd`, the same each time for the same leader and level.
/// Without game data, or for a leader the country does not own, it brings none.
pub fn leader_level_op(
    gd: Option<&GameData>,
    session: &Session,
    country: u32,
    leader: u32,
    level: u32,
) -> Result<Op, EntityError> {
    let offer = match gd {
        Some(gd) => get_leaders(session.doc(), session.graph(), country)?
            .into_iter()
            .find(|each| each.id == leader && each.level < level)
            .map(|leader| {
                Ok::<_, EntityError>(Candidate::of(gd, session, country, leader)?.offer())
            })
            .transpose()?
            .unwrap_or_default(),
        None => Vec::new(),
    };
    Ok(Op::SetLeaderLevel {
        leader,
        level,
        offer,
    })
}

/// A leader about to gain a level, as a trait's conditions judge one.
struct Candidate<'a> {
    gd: &'a GameData,
    leader: LeaderView,
    government: EmpireGovernment,
    dlcs: HashSet<String>,
}

impl<'a> Candidate<'a> {
    fn of(
        gd: &'a GameData,
        session: &'a Session,
        country: u32,
        leader: LeaderView,
    ) -> Result<Self, EntityError> {
        let government = get_government(session.doc(), country)?;
        // A country without an ethos still has a type.
        let bare = || EmpireGovernment {
            country_type: (session.graph().countries.iter())
                .find(|each| each.id == country)
                .map_or_else(String::new, |each| each.country_type.clone()),
            ..EmpireGovernment::default()
        };
        Ok(Self {
            gd,
            leader,
            government: government.unwrap_or_else(bare),
            dlcs: SaveFacts::read(session).dlcs,
        })
    }

    /// What the game would put on the table for the leader's next level: their class's veteran
    /// classes or some destiny traits at the levels those come at, and otherwise a higher tier of
    /// a trait they have, when there is one, before some they have no tier of. Veteran traits wait
    /// for a veteran class.
    fn offer(&self) -> Vec<String> {
        let rules = &self.gd.leader_picks;
        let next = self.leader.level + 1;
        let mut rng = Rng::new((u64::from(self.leader.id) << 32) | u64::from(next));
        let paragons = self.dlcs.contains(PARAGONS);
        if paragons && next == rules.subclass_level && !self.has(LeaderTraitKind::Subclass) {
            let all = self.open(&[LeaderTraitKind::Subclass]);
            if !all.is_empty() {
                return all.into_iter().map(|(def, _)| def.key.clone()).collect();
            }
        }
        if paragons && next == rules.destiny_level && !self.has(LeaderTraitKind::Destiny) {
            let drawn = draw(
                &mut rng,
                self.open(&[LeaderTraitKind::Destiny]),
                rules.destiny_options,
            );
            if !drawn.is_empty() {
                return drawn;
            }
        }
        // Without the DLC no leader has a veteran class, and the game offers these to all.
        let kinds: &[LeaderTraitKind] = match !paragons || self.has(LeaderTraitKind::Subclass) {
            true => &[LeaderTraitKind::Basic, LeaderTraitKind::Veteran],
            false => &[LeaderTraitKind::Basic],
        };
        let (higher, first): (Vec<_>, Vec<_>) = self
            .open(kinds)
            .into_iter()
            .partition(|(def, _)| self.upgrades(def));
        let options = match paragons {
            true => rules.options,
            false => rules.options_without_paragons,
        };
        let mut offer = draw(&mut rng, higher, 1);
        offer.extend(draw(&mut rng, first, options));
        offer
    }

    fn holds(&self, key: &str) -> bool {
        self.leader.traits.iter().any(|held| held == key)
    }

    fn empire(&self) -> Empire<'_> {
        Empire::new(&self.government, &self.gd.species_classes)
    }

    /// Whether the empire has `civic` and meets what it asks; the game leaves one inactive that
    /// it does not. `None` where the install does not define it or the save does not say.
    fn active(&self, civic: &str) -> Option<bool> {
        if !self.empire().holds(Holding::Civics, civic)? {
            return Some(false);
        }
        match judge(&self.gd.civics.get(civic)?.requirements, &self.empire()) {
            Fit::Fits => Some(true),
            Fit::Fails(_) => Some(false),
            Fit::Unknown => None,
        }
    }

    fn has(&self, kind: LeaderTraitKind) -> bool {
        let held = &self.leader.traits;
        held.iter()
            .filter_map(|key| self.gd.leader_traits.get(key))
            .any(|def| def.kind == kind)
    }

    /// Whether `def` is the next tier of a trait the leader has.
    fn upgrades(&self, def: &LeaderTraitDef) -> bool {
        def.replaces.iter().any(|lower| self.holds(lower))
    }

    /// The traits of `kinds` the game surely lets the leader pick, each with its weight.
    fn open(&self, kinds: &[LeaderTraitKind]) -> Vec<(&'a LeaderTraitDef, f64)> {
        let traits = &self.gd.leader_traits;
        let held: Vec<&LeaderTraitDef> = self
            .leader
            .traits
            .iter()
            .filter_map(|key| traits.get(key))
            .collect();
        let lower: HashSet<&str> = held.iter().flat_map(|def| traits.lower(&def.key)).collect();
        let open = |def: &&LeaderTraitDef| {
            let classed = match &def.classes {
                TraitClasses::All => true,
                TraitClasses::Only(classes) => classes.contains(&self.leader.class),
            };
            classed
                && kinds.contains(&def.kind)
                && def.pick.random
                && !self.holds(&def.key)
                && !lower.contains(def.key.as_str())
                && (def.replaces.is_empty() || self.upgrades(def))
                && !def.opposites.iter().any(|other| self.holds(other))
                && !held.iter().any(|other| other.opposites.contains(&def.key))
                && (def.pick.potential.as_ref())
                    .is_none_or(|potential| potential.evaluate(self) == Some(true))
        };
        traits
            .iter()
            .filter(open)
            .map(|def| (def, def.pick.weight.evaluate(self)))
            .filter(|(_, weight)| *weight > 0.0)
            .collect()
    }
}

/// Up to `count` of `open`, each drawn by its weight from those left.
fn draw(rng: &mut Rng, mut open: Vec<(&LeaderTraitDef, f64)>, count: usize) -> Vec<String> {
    let mut drawn = Vec::new();
    while drawn.len() < count
        && let Some(def) = rng.weighted(&open).copied()
    {
        drawn.push(def.key.clone());
        open.retain(|(each, _)| each.key != def.key);
    }
    drawn
}

/// The leader and its empire at once: a scope the leader's empire stands in is judged as the
/// leader is, since no condition reads the same key of both.
impl Subject for Candidate<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        let held = |what, key: &str| self.empire().holds(what, key);
        match leaf {
            Condition::HostDlc(dlc) => Some(self.dlcs.contains(dlc)),
            Condition::CountryType(kind) => held(Holding::CountryType, kind),
            Condition::Exists(scope) if is_empire_scope(scope) => Some(true),
            Condition::Is(key, value) => match key.as_str() {
                "has_trait" => Some(self.holds(value)),
                "has_ethic" => held(Holding::Ethics, value),
                "has_authority" => held(Holding::Authority, value),
                "has_origin" => held(Holding::Origin, value),
                "has_civic" => held(Holding::Civics, value),
                "has_valid_civic" => self.active(value),
                "is_scope_type" if value == "country" => Some(true),
                _ => None,
            },
            Condition::Call(name, want) => {
                let holds = match name.as_str() {
                    "is_ruler" => self.leader.ruler,
                    "is_heir" => self.leader.heir,
                    "is_councilor" => self.leader.council_seat.is_some(),
                    "is_pool_leader" => false,
                    "is_nomadic" => self.government.nomadic,
                    _ => return None,
                };
                Some(holds == *want)
            }
            _ => None,
        }
    }

    fn scope(&self, key: &str) -> Option<&dyn Subject> {
        is_empire_scope(key).then_some(self)
    }

    fn triggers(&self) -> Option<&ScriptedTriggers> {
        Some(&self.gd.scripted_triggers)
    }
}
