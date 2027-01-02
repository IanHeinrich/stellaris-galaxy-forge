//! How an empire of a save stands with the others, in the game's words.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sgf_core::date::GameDate;
use sgf_core::entity::{self, EntityError};
use sgf_core::projections::name::NameTemplate;
use sgf_core::session::Session;
use sgf_core::views::diplomacy::{
    Diplomacy, EmpireStanding, EmpireStandingKind, OpinionReason, Pact, Relation, War,
};
use ts_rs::TS;

use crate::registries::defines::DiplomacyDefines;
use crate::{GameData, Localisation};

/// An empire's diplomacy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiplomacyView {
    pub kind: EmpireStandingKind,
    /// The empires it has met. Those it is bound to come first, its overlord before any; then its
    /// enemies, those it has a truce with and the rest, each from the best relations to the worst.
    pub empires: Vec<OtherEmpire>,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overlord: Option<Subjection>,
    /// In file order.
    pub subjects: Vec<Subjection>,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub federation: Option<FederationOfEmpire>,
    /// In file order.
    pub wars: Vec<EmpireWar>,
}

/// Another empire, and what is between the two.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OtherEmpire {
    pub country: u32,
    pub kind: EmpireStandingKind,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tie: Option<Tie>,
    /// How good the relations of the two are; `None` where the save doesn't say.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<f64>,
    /// The game's word for that.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relations: Option<RelationsBand>,
    /// What this empire holds for or against it.
    pub ours: OpinionView,
    /// What it holds for or against this empire.
    pub theirs: OpinionView,
    /// Those either holds with the other, in the order of [`Pact`].
    pub pacts: Vec<Pact>,
    /// Whether either has the other as its rival.
    pub rival: bool,
    /// Whether either has closed its borders to the other.
    pub closed_borders: bool,
    /// Whether the two are on the two sides of a war.
    pub at_war: bool,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truce: Option<TruceView>,
    /// Whether it has an overlord.
    pub subject: bool,
}

/// What binds two empires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Tie {
    Overlord,
    Subject,
    /// They have one overlord.
    FellowSubject,
    /// They are members of one federation.
    Federation,
}

/// The game's words for how good relations are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum RelationsBand {
    Excellent,
    Positive,
    Neutral,
    Tense,
    Terrible,
}

/// What the save lists of one empire's opinion of another.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OpinionView {
    pub trust: f64,
    /// The strongest first. Those of one name are one.
    pub reasons: Vec<OpinionPart>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OpinionPart {
    /// The game's name for it, or its key made readable.
    pub name: String,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TruceView {
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<GameDate>,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends: Option<GameDate>,
    /// Whether it follows a war, and not a broken pact.
    pub after_war: bool,
}

/// An agreement between an overlord and a subject, as one of them sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Subjection {
    /// The other of the two.
    pub country: u32,
    /// The game's name for this kind of subject.
    pub kind: String,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<GameDate>,
}

/// The federation an empire is a member of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FederationOfEmpire {
    pub id: u32,
    pub name: String,
    /// Whether the empire is its president.
    pub president: bool,
    /// How many members it has, this empire too.
    pub members: u32,
}

/// A war an empire is in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EmpireWar {
    pub id: u32,
    /// The country that leads the other side.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub against: Option<u32>,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<GameDate>,
    /// Its own side, itself too, in file order.
    pub side: Vec<u32>,
    pub enemies: Vec<u32>,
}

impl RelationsBand {
    fn of(level: f64, defines: &DiplomacyDefines) -> Self {
        match level {
            _ if level >= defines.excellent => Self::Excellent,
            _ if level >= defines.good => Self::Positive,
            _ if level <= defines.terrible => Self::Terrible,
            _ if level <= defines.poor => Self::Tense,
            _ => Self::Neutral,
        }
    }
}

impl DiplomacyView {
    /// The diplomacy of save country `id`, with vanilla's rules and readable keys for names;
    /// `None` for a country that is no empire, such as an enclave.
    pub fn without_game_data(session: &Session, id: u32) -> Result<Option<Self>, EntityError> {
        Self::read(session, id, None)
    }

    fn read(
        session: &Session,
        id: u32,
        gd: Option<&GameData>,
    ) -> Result<Option<Self>, EntityError> {
        let doc = session.doc();
        // A country the save lacks is an error, and one that is no empire is not.
        entity::get_technologies(doc, id)?;
        Ok(Reader {
            id,
            save: &entity::get_diplomacy(doc),
            gd,
            defines: gd.map_or(DiplomacyDefines::VANILLA, |gd| gd.empires.diplomacy),
        }
        .view())
    }
}

impl GameData {
    /// The diplomacy of save country `id` of `session`; `None` for a country that is no empire.
    pub fn diplomacy_view(
        &self,
        session: &Session,
        id: u32,
    ) -> Result<Option<DiplomacyView>, EntityError> {
        DiplomacyView::read(session, id, Some(self))
    }
}

pub(super) struct Reader<'a> {
    pub(super) id: u32,
    pub(super) save: &'a Diplomacy,
    pub(super) gd: Option<&'a GameData>,
    pub(super) defines: DiplomacyDefines,
}

impl Reader<'_> {
    fn view(&self) -> Option<DiplomacyView> {
        let kind = (self.save.empires.iter())
            .find(|empire| empire.country == self.id)?
            .kind;
        let wars = self.wars();
        let enemies = enemies_in(&wars);
        let mut empires: Vec<OtherEmpire> = (self.save.empires.iter())
            .filter(|empire| empire.country != self.id)
            .filter_map(|empire| self.met(empire, &enemies))
            .collect();
        empires.sort_by(|a, b| {
            let level = |empire: &OtherEmpire| empire.level.unwrap_or(f64::NEG_INFINITY);
            (place(a).cmp(&place(b)))
                .then_with(|| level(b).total_cmp(&level(a)))
                .then_with(|| a.country.cmp(&b.country))
        });
        let subjection = |country, preset: &str, since| Subjection {
            country,
            kind: self.name(preset),
            since,
        };
        Some(DiplomacyView {
            kind,
            empires,
            overlord: (self.save.subjects.iter())
                .find(|each| each.subject == self.id)
                .map(|each| subjection(each.overlord, &each.preset, each.since)),
            subjects: (self.save.subjects.iter())
                .filter(|each| each.overlord == self.id)
                .map(|each| subjection(each.subject, &each.preset, each.since))
                .collect(),
            federation: self.federation(),
            wars,
        })
    }

    fn wars(&self) -> Vec<EmpireWar> {
        (self.save.wars.iter())
            .filter_map(|war| self.war(war))
            .collect()
    }

    /// The countries on the other side of its wars.
    pub(super) fn enemies(&self) -> BTreeSet<u32> {
        enemies_in(&self.wars())
    }

    /// `empire` as this one sees it; `None` for one it hasn't met.
    pub(super) fn met(
        &self,
        empire: &EmpireStanding,
        enemies: &BTreeSet<u32>,
    ) -> Option<OtherEmpire> {
        let ours = self.relation(self.id, empire.country);
        let theirs = self.relation(empire.country, self.id);
        let at_war = enemies.contains(&empire.country);
        (ours.is_some() || theirs.is_some())
            .then(|| self.other(empire.country, empire.kind, ours, theirs, at_war))
    }

    fn relation(&self, country: u32, other: u32) -> Option<&Relation> {
        let relations = &self.save.relations;
        relations
            .binary_search_by_key(&(country, other), |each| (each.country, each.other))
            .ok()
            .map(|at| &relations[at])
    }

    fn overlord_of(&self, country: u32) -> Option<u32> {
        let mut subjects = self.save.subjects.iter();
        Some(subjects.find(|each| each.subject == country)?.overlord)
    }

    fn other(
        &self,
        country: u32,
        kind: EmpireStandingKind,
        ours: Option<&Relation>,
        theirs: Option<&Relation>,
        at_war: bool,
    ) -> OtherEmpire {
        let both = || ours.into_iter().chain(theirs);
        let level = both().find_map(|each| each.level);
        let mut pacts: Vec<Pact> = both().flat_map(|each| each.pacts.iter().copied()).collect();
        pacts.sort_by_key(|pact| *pact as u8);
        pacts.dedup();
        OtherEmpire {
            country,
            kind,
            tie: self.tie(country),
            level,
            relations: level.map(|level| RelationsBand::of(level, &self.defines)),
            ours: self.opinion(ours),
            theirs: self.opinion(theirs),
            pacts,
            rival: both().any(|each| each.rival),
            closed_borders: both().any(|each| each.closed_borders),
            at_war,
            truce: both().find_map(|each| each.truce.as_ref()).map(|truce| {
                let years = i64::from(self.defines.truce_years);
                TruceView {
                    since: truce.since,
                    ends: truce.since.and_then(|since| since.add_years(years)),
                    after_war: truce.kind == "war",
                }
            }),
            subject: self.overlord_of(country).is_some(),
        }
    }

    fn tie(&self, other: u32) -> Option<Tie> {
        let (own, its) = (self.overlord_of(self.id), self.overlord_of(other));
        if own == Some(other) {
            return Some(Tie::Overlord);
        }
        if its == Some(self.id) {
            return Some(Tie::Subject);
        }
        if own.is_some() && own == its {
            return Some(Tie::FellowSubject);
        }
        (self.save.federations.iter())
            .any(|each| each.members.contains(&self.id) && each.members.contains(&other))
            .then_some(Tie::Federation)
    }

    fn opinion(&self, relation: Option<&Relation>) -> OpinionView {
        relation.map_or_else(OpinionView::default, |relation| OpinionView {
            trust: relation.trust,
            reasons: self.reasons(&relation.reasons),
        })
    }

    /// `reasons` under the game's names, those of one name added up and those that come to
    /// nothing left out.
    fn reasons(&self, reasons: &[OpinionReason]) -> Vec<OpinionPart> {
        let mut by_name: BTreeMap<String, f64> = BTreeMap::new();
        for reason in reasons {
            *by_name.entry(self.reason(&reason.modifier)).or_default() += reason.value;
        }
        let mut parts: Vec<OpinionPart> = (by_name.into_iter())
            .filter(|(_, value)| value.abs() >= 0.5)
            .map(|(name, value)| OpinionPart { name, value })
            .collect();
        parts.sort_by(|a, b| b.value.abs().total_cmp(&a.value.abs()));
        parts
    }

    /// The name of an opinion modifier. One the game fills in from the empires themselves can't
    /// be told from the install alone, so its key is made readable.
    fn reason(&self, key: &str) -> String {
        let filled_in = |text: &str| text.contains(['[', '$']);
        let named = self.gd.and_then(|gd| {
            let whole = gd.loc.raw(key).is_some_and(|raw| !raw.contains('['));
            gd.loc.name(key).filter(|name| whole && !filled_in(name))
        });
        named.unwrap_or_else(|| {
            let bare = key.strip_prefix("triggered_").unwrap_or(key);
            Localisation::readable(bare.strip_prefix("opinion_").unwrap_or(bare))
        })
    }

    fn name(&self, key: &str) -> String {
        named(self.gd, key, "preset_")
    }

    fn template(&self, name: &NameTemplate) -> String {
        written(self.gd, name)
    }

    fn federation(&self) -> Option<FederationOfEmpire> {
        let federation = (self.save.federations.iter())
            .find(|federation| federation.members.contains(&self.id))?;
        Some(FederationOfEmpire {
            id: federation.id,
            name: self.template(&federation.name),
            president: federation.leader == Some(self.id),
            members: u32::try_from(federation.members.len()).unwrap_or(u32::MAX),
        })
    }

    /// `war` from this empire's side; `None` when it is in neither.
    fn war(&self, war: &War) -> Option<EmpireWar> {
        let has = |side: &[u32]| side.contains(&self.id);
        let countries = |members: &[sgf_core::views::diplomacy::WarMember]| -> Vec<u32> {
            members.iter().map(|member| member.country).collect()
        };
        let (attackers, defenders) = (
            countries(&war.attackers.members),
            countries(&war.defenders.members),
        );
        let (side, enemies, other) = if has(&attackers) {
            (attackers, defenders, &war.defenders)
        } else if has(&defenders) {
            (defenders, attackers, &war.attackers)
        } else {
            return None;
        };
        let against = (other.members.iter().find(|member| member.leader))
            .or(other.members.first())
            .map(|member| member.country);
        Some(EmpireWar {
            id: war.id,
            against,
            since: war.since,
            side,
            enemies,
        })
    }
}

/// The game's name for `key`, or the key made readable, without `prefix` where no game data is
/// loaded.
pub(super) fn named(gd: Option<&GameData>, key: &str, prefix: &str) -> String {
    match gd {
        Some(gd) => gd.loc.name_or_readable(key),
        None => Localisation::readable(key.strip_prefix(prefix).unwrap_or(key)),
    }
}

/// `name` as the game writes it.
pub(super) fn written(gd: Option<&GameData>, name: &NameTemplate) -> String {
    match gd {
        Some(gd) => gd.loc.resolve_template(name),
        None => name.stand_in(),
    }
}

fn enemies_in(wars: &[EmpireWar]) -> BTreeSet<u32> {
    (wars.iter())
        .flat_map(|war| war.enemies.iter().copied())
        .collect()
}

/// Where an empire comes in the list: those bound to this one, then its enemies, those with a
/// truce, and the rest.
fn place(empire: &OtherEmpire) -> u8 {
    match empire {
        OtherEmpire {
            tie: Some(Tie::Overlord),
            ..
        } => 0,
        OtherEmpire { tie: Some(_), .. } => 1,
        OtherEmpire { at_war: true, .. } => 2,
        OtherEmpire { truce: Some(_), .. } => 3,
        _ => 4,
    }
}
