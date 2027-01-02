//! A species as its own page and an empire's page show it.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::projections::name::NameTemplate;
use crate::views::leaders::LeaderFace;

/// One row of `species_db`. Its class, portrait and traits are the save's own keys.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpeciesView {
    pub id: u32,
    pub name: NameTemplate,
    pub class: Option<String>,
    /// A portrait or a group of them, as a leader's `portrait` is; empty when the row has none.
    pub portrait: String,
    /// `male`, `female`, `indeterminable`, or `not_set` for a species with both genders.
    pub gender: Option<String>,
    /// In file order, a trait listed twice included twice.
    pub traits: Vec<String>,
    /// Its pops in the whole galaxy, those on planets nobody owns included.
    pub pops: u32,
    /// The empires with pops of it, most first.
    pub empires: Vec<SpeciesEmpire>,
    /// The species this one was made from, first of its family, which the save may hold no row
    /// for; `None` for a species made from no other.
    pub base: Option<u32>,
    /// The other species of its family, most pops first, those without pops included.
    pub relatives: Vec<SpeciesRelative>,
}

/// What the leaders of a species of the save look like.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpeciesLook {
    pub id: u32,
    pub class: Option<String>,
    /// As [`SpeciesView::portrait`].
    pub portrait: String,
    /// As [`SpeciesView::gender`].
    pub gender: Option<String>,
}

/// The pops of a species in one empire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpeciesEmpire {
    pub country: u32,
    pub pops: u32,
}

/// Another species of the same family.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpeciesRelative {
    pub id: u32,
    pub name: NameTemplate,
    /// Its pops in the whole galaxy.
    pub pops: u32,
    /// The traits it has and the species its family comes from doesn't, as
    /// [`EmpireSpecies::gained`].
    pub gained: Vec<String>,
    /// The traits the species its family comes from has and it doesn't, as `gained`.
    pub lost: Vec<String>,
}

/// The species a family comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpeciesBase {
    pub id: u32,
    /// Empty when the save holds no row for it.
    pub name: NameTemplate,
}

/// One species among an empire's pops.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EmpireSpecies {
    pub id: u32,
    pub name: NameTemplate,
    /// Its pops in the empire, 0 for a founder species with none left there.
    pub pops: u32,
    /// Whether it is the empire's founder species.
    pub founder: bool,
    /// The species it was made from, first of its family, whether or not the empire has pops of
    /// it; `None` for a species made from no other.
    pub base: Option<SpeciesBase>,
    /// In file order, a trait listed twice included twice.
    pub traits: Vec<String>,
    /// The traits it has and the species it was made from doesn't, in file order; empty for one
    /// made from no other, and where the save holds no row for that one.
    pub gained: Vec<String>,
    /// The traits the species it was made from has and it doesn't, as `gained`.
    pub lost: Vec<String>,
    /// What to draw it with; `None` until the install resolves it.
    pub face: Option<LeaderFace>,
    /// What the install resolves `face` from.
    #[serde(skip)]
    #[ts(skip)]
    pub look: SpeciesLook,
}
