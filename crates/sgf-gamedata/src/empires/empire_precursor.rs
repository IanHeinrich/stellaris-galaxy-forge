//! Which precursors an empire of a save holds, judged by the refusal of the op that takes one
//! back and the marks each precursor's intro leaves, which precursors the install's intros can
//! give, what each places on a planet and whether the game's catch-up events serve it, which of
//! those the galaxy has already given to the one empire it can have, and the planets of a
//! region a start can go on.

use serde::{Deserialize, Serialize};
use sgf_core::ops::{
    OpError, PrecursorPlanet, PrecursorPlanetRefusal, PrecursorTaker, holds_precursor,
    precursor_taken, region_planets,
};
use sgf_core::session::Session;
use ts_rs::TS;

use crate::GameData;
use crate::empires::precursor_intros::IntroError;

/// One empire and the precursors it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EmpirePrecursor {
    pub country: u32,
    /// Each precursor it holds, in definition order, empty for none; `None` when not read,
    /// as a caller without game data answers.
    pub held: Option<Vec<HeldPrecursor>>,
}

/// A precursor an empire holds, as the op that takes one back judges it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HeldPrecursor {
    /// `precursor`, given as its intro gives it, which `RemovePrecursor` would take back.
    Given { precursor: String },
    /// `precursor`, whose chain has gone on, so `RemovePrecursor` refuses it.
    Progressed { precursor: String },
    /// `precursor`, which its origin chose or an intro the ops cannot write gave it.
    Other { precursor: String },
}

/// One precursor of the install, and why its intro cannot give an empire it, if it cannot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PrecursorOffer {
    /// The precursor's region flag, `precursor_1`.
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub refused: Option<PrecursorRefusal>,
    /// What its start places on the planet surveyed, so that giving it needs a planet;
    /// absent when it places nothing or its intro cannot give it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub places: Option<PrecursorPlaces>,
    /// Whether the game's catch-up events, which help one chain of an empire along when it
    /// falls behind, name its intro's chain. Each runs once per empire, so of several such
    /// precursors an empire holds only one gets that help.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub catch_up: bool,
}

/// What a precursor's start places on the planet its intro surveyed, as the replayed intro
/// says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PrecursorPlaces {
    /// A dig site of type `site_type`, with whatever else the start places.
    DigSite { site_type: String },
    /// An anomaly of category `category` the empire has found, with whatever else the start
    /// places.
    Anomaly { category: String },
    /// Only a deposit, flags or the planet's `prevent_anomaly`.
    Marks,
}

impl PrecursorPlaces {
    /// What `planet` places: its dig site first, then its anomaly; `None` when it places
    /// nothing.
    pub fn of(planet: &PrecursorPlanet) -> Option<Self> {
        if let Some(site) = &planet.dig_site {
            return Some(Self::DigSite {
                site_type: site.site_type.clone(),
            });
        }
        if let Some(category) = &planet.anomaly {
            return Some(Self::Anomaly {
                category: category.clone(),
            });
        }
        (!planet.is_empty()).then_some(Self::Marks)
    }
}

/// A planet of a precursor's region whose start can go on it, unless `refused` says why not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PrecursorPlanetChoice {
    pub body: u32,
    pub system: u32,
    /// Its name as the game shows it, else its class's name.
    pub name: String,
    /// Its planet class, `pc_barren`.
    pub class: String,
    /// The class's name as the install gives it, else its key made readable.
    pub class_name: String,
    /// Hyperlane jumps from the empire's capital system; absent when no lane reaches it or
    /// the empire has no capital.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub jumps: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub refused: Option<PrecursorPlanetRefusal>,
}

/// A precursor only one empire of a galaxy can have, which the galaxy has given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TakenPrecursor {
    /// The precursor's region flag, `precursor_zroni_1`.
    pub key: String,
    pub by: TakenBy,
}

/// Who has a precursor only one empire of a galaxy can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TakenBy {
    /// The empire holding its intro flag.
    Given { country: u32 },
    /// The empire whose origin chose it, which only that empire can be given.
    Reserved { country: u32 },
    /// No empire shows it.
    Unknown,
}

/// Why a precursor's intro cannot give an empire it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum PrecursorRefusal {
    /// No survey event in the playset starts it.
    NoIntro,
    /// Several survey events start it.
    ManyIntros,
    /// Its intro does what the ops cannot write yet.
    Unwritable,
}

impl From<&IntroError> for PrecursorRefusal {
    fn from(error: &IntroError) -> Self {
        match error {
            IntroError::NoIntro { .. } => Self::NoIntro,
            IntroError::ManyIntros { .. } => Self::ManyIntros,
            IntroError::Unknown { .. } => Self::Unwritable,
        }
    }
}

impl GameData {
    /// Every precursor the install defines, in definition order, with why its intro cannot
    /// give an empire it, if it cannot.
    pub fn precursor_offers(&self) -> Vec<PrecursorOffer> {
        let caught = self.catch_up_chains();
        self.precursor_views()
            .into_iter()
            .map(|view| {
                let start = self.precursor_start(&view.key);
                let catch_up = self.precursor_intro(&view.key).is_ok_and(|intro| {
                    let chains = intro.start.event_chains.iter();
                    chains.into_iter().any(|chain| caught.contains(chain))
                });
                PrecursorOffer {
                    refused: start.as_ref().err().map(PrecursorRefusal::from),
                    places: start
                        .ok()
                        .and_then(|start| PrecursorPlaces::of(&start.planet)),
                    catch_up,
                    key: view.key,
                }
            })
            .collect()
    }

    /// The planets of the systems carrying precursor `precursor`'s region flag in the galaxy of
    /// `session`, each with its jumps from country `country`'s capital system and why
    /// `AddPrecursor` would refuse it, nearest first, those no lane reaches last, then by
    /// name. Empty when the precursor's start places nothing or its intro cannot give it.
    pub fn precursor_planets(
        &self,
        session: &Session,
        country: u32,
        precursor: &str,
    ) -> Result<Vec<PrecursorPlanetChoice>, OpError> {
        let Ok(start) = self.precursor_start(precursor) else {
            return Ok(Vec::new());
        };
        let planets = region_planets(session, country, precursor, &start.planet)?;
        let mut choices: Vec<PrecursorPlanetChoice> = planets
            .into_iter()
            .map(|planet| {
                let class_name = self.loc.name_or_readable(&planet.class);
                let mut name = self.loc.resolve_template(&planet.name);
                if name.is_empty() {
                    name = capitalised(class_name.clone());
                }
                PrecursorPlanetChoice {
                    body: planet.body,
                    system: planet.system,
                    name,
                    class: planet.class,
                    class_name,
                    jumps: planet.jumps,
                    refused: planet.refused,
                }
            })
            .collect();
        choices.sort_by(|a, b| {
            let nearest = |jumps: Option<u32>| jumps.unwrap_or(u32::MAX);
            nearest(a.jumps)
                .cmp(&nearest(b.jumps))
                .then_with(|| a.name.cmp(&b.name))
        });
        Ok(choices)
    }

    /// Each precursor whose global flag, which keeps it to one empire of a galaxy, the galaxy
    /// of `session` holds, as `AddPrecursor` refuses it, in definition order.
    pub fn taken_precursors(&self, session: &Session) -> Vec<TakenPrecursor> {
        self.precursor_views()
            .into_iter()
            .filter_map(|view| {
                let start = self.precursor_start(&view.key).ok()?;
                let by = match precursor_taken(session, &start)? {
                    PrecursorTaker::Given(country) => TakenBy::Given { country },
                    PrecursorTaker::Reserved(country) => TakenBy::Reserved { country },
                    PrecursorTaker::Unknown => TakenBy::Unknown,
                };
                Some(TakenPrecursor { key: view.key, by })
            })
            .collect()
    }

    /// What save country `country` of `session` holds of the install's precursors, in
    /// definition order: each `RemovePrecursor` would take back or refuses as progressed, and
    /// each other whose intro's marks it holds.
    pub fn empire_precursor(&self, session: &Session, country: u32) -> EmpirePrecursor {
        let held = self.precursor_views().into_iter();
        EmpirePrecursor {
            country,
            held: Some(
                held.filter_map(|view| self.held_precursor(session, country, view.key))
                    .collect(),
            ),
        }
    }

    fn held_precursor(
        &self,
        session: &Session,
        country: u32,
        precursor: String,
    ) -> Option<HeldPrecursor> {
        if let Ok(remove) = self.remove_precursor(country, &precursor) {
            match session.refusal(&remove) {
                None => return Some(HeldPrecursor::Given { precursor }),
                Some(OpError::PrecursorProgressed { .. }) => {
                    return Some(HeldPrecursor::Progressed { precursor });
                }
                Some(_) => {}
            }
        }
        let marks = self.precursor_intro(&precursor).ok()?.into_start();
        let held = holds_precursor(session, country, &marks).ok()?;
        held.then_some(HeldPrecursor::Other { precursor })
    }
}

/// `text` with its first letter upper case, as a body named by its class reads.
fn capitalised(text: String) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => text,
    }
}
