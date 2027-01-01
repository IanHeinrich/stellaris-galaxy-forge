//! How the empires of a save stand with each other.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::date::GameDate;
use crate::projections::name::NameTemplate;

/// The diplomacy of the whole save. Wars, federations and subjects are in file order.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Diplomacy {
    /// The countries that deal with others as empires do, by id: no enclave, marauder, space
    /// creature or pre-FTL civilisation.
    pub empires: Vec<EmpireStanding>,
    /// Each country with each other it has met, by country and then by the other. Two that are in
    /// neither direction here have not met.
    pub relations: Vec<Relation>,
    pub wars: Vec<War>,
    pub federations: Vec<Federation>,
    pub subjects: Vec<Subject>,
    /// The federations in file order, then the overlords outside one by id.
    pub blocs: Vec<Bloc>,
    /// How many countries, wars, truces, federations and agreements can't be read, and so are
    /// missing here.
    pub unread: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EmpireStanding {
    pub country: u32,
    pub kind: EmpireStandingKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum EmpireStandingKind {
    /// It makes pacts, and can be an overlord or a subject.
    Empire,
    Fallen,
    Awakened,
}

/// What one country holds of another.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Relation {
    pub country: u32,
    pub other: u32,
    /// How good the relations of the two are, as last month left them; `None` where the save
    /// says nothing. The game moves the one level by what each thinks of the other, and writes it
    /// in both relations, a few points apart at most.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<f64>,
    /// What `country` holds for or against `other`, in file order. The save lists only some of it:
    /// the game works out the rest, such as how alike the two are.
    pub reasons: Vec<OpinionReason>,
    pub trust: f64,
    /// The favours `country` may call in.
    pub favours: u32,
    /// In the order of [`Pact`].
    pub pacts: Vec<Pact>,
    /// Whether `country` has `other` as its rival.
    pub rival: bool,
    /// Whether `country` has closed its borders to `other`.
    pub closed_borders: bool,
    /// The truce of the two while it lasts. A relation keeps the id of one that is over, which
    /// is none.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truce: Option<Truce>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OpinionReason {
    /// Its key in `common/opinion_modifiers`.
    pub modifier: String,
    pub value: f64,
}

/// An agreement between two countries that a relation names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Pact {
    /// Members of one federation.
    Alliance,
    Defensive,
    /// A guarantee of independence, which only one of the two holds.
    Guarantee,
    NonAggression,
    Commercial,
    Research,
    Migration,
    Embassy,
}

/// How long it lasts is the game's `TRUCE_YEARS` define.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Truce {
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<GameDate>,
    /// What it follows, as the save has it: `war` or `alliance`.
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct War {
    pub id: u32,
    pub name: NameTemplate,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<GameDate>,
    pub attackers: WarSide,
    pub defenders: WarSide,
}

/// A colony of a country.
#[derive(Debug, Clone, PartialEq)]
pub struct HeldColony {
    /// Its planet.
    pub planet: u32,
    pub name: NameTemplate,
    pub owner: u32,
    /// Who holds it now: its owner, or the country that occupies it.
    pub controller: u32,
}

/// One side of a war.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WarSide {
    /// In file order.
    pub members: Vec<WarMember>,
    /// The key of its war goal; `None` for a side that has set none.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    /// From 0 to 1.
    pub exhaustion: f64,
    /// The day the other side may force it to a status quo peace, once the save has one.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forced_peace: Option<GameDate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WarMember {
    pub country: u32,
    /// Whether the war is between it and the leader of the other side.
    pub leader: bool,
    /// The member that called it in.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caller: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Federation {
    pub id: u32,
    pub name: NameTemplate,
    /// Its key in `common/federation_types`.
    pub kind: String,
    /// The president.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leader: Option<u32>,
    pub members: Vec<u32>,
    pub associates: Vec<u32>,
    pub level: u32,
    pub experience: f64,
    pub cohesion: f64,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<GameDate>,
}

/// An overlord's agreement with one of its subjects.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Subject {
    pub agreement: u32,
    pub overlord: u32,
    pub subject: u32,
    /// Its key in `common/agreement_presets`, which says what kind of subject it is.
    pub preset: String,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<GameDate>,
}

/// Countries that stand together: the members of a federation with their subjects, or outside one
/// an overlord with its subjects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Bloc {
    pub head: BlocHead,
    /// By id.
    pub countries: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case", tag = "kind", content = "id")]
pub enum BlocHead {
    Federation(u32),
    /// The country that answers to no other.
    Overlord(u32),
}
