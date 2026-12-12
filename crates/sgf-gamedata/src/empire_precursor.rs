//! Which precursor an empire of a save holds, judged by the refusals of the ops that give one
//! and take it back, which precursors the install's intros can give, and which of those the
//! galaxy has already given to the one empire it can have.

use serde::{Deserialize, Serialize};
use sgf_core::ops::{OpError, PrecursorTaker, precursor_taken};
use sgf_core::session::Session;
use ts_rs::TS;

use crate::GameData;
use crate::precursor_intros::IntroError;

/// One empire and the precursor it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EmpirePrecursor {
    pub country: u32,
    pub held: HeldPrecursor,
}

/// The precursor an empire holds, as the ops that give and take one judge it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HeldPrecursor {
    /// None: `AddPrecursor` would give it any precursor it can write.
    None,
    /// `precursor`, given as its intro gives it, which `RemovePrecursor` would take back.
    Given { precursor: String },
    /// `precursor`, whose chain has gone on, so `RemovePrecursor` refuses it.
    Progressed { precursor: String },
    /// A precursor its origin chose or an intro the ops cannot write gave it: `precursor`
    /// where the install names which.
    Other {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        precursor: Option<String>,
    },
    /// Not read: what a caller without game data answers.
    Unread,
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
        self.precursor_views()
            .into_iter()
            .map(|view| PrecursorOffer {
                refused: self
                    .precursor_start(&view.key)
                    .err()
                    .as_ref()
                    .map(PrecursorRefusal::from),
                key: view.key,
            })
            .collect()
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

    /// What save country `country` of `session` holds: a precursor `RemovePrecursor` would
    /// take back or refuses as progressed, else the precursor whose mark `AddPrecursor`
    /// refuses it for, else none.
    pub fn empire_precursor(&self, session: &Session, country: u32) -> EmpirePrecursor {
        EmpirePrecursor {
            country,
            held: self.held_precursor(session, country),
        }
    }

    fn held_precursor(&self, session: &Session, country: u32) -> HeldPrecursor {
        let offers = self.precursor_offers();
        let writable = offers.iter().filter(|offer| offer.refused.is_none());
        for offer in writable.clone() {
            let Ok(remove) = self.remove_precursor(country, &offer.key) else {
                continue;
            };
            let precursor = offer.key.clone();
            match session.refusal(&remove) {
                None => return HeldPrecursor::Given { precursor },
                Some(OpError::PrecursorProgressed { .. }) => {
                    return HeldPrecursor::Progressed { precursor };
                }
                Some(_) => {}
            }
        }
        for offer in writable {
            let Ok(add) = self.add_precursor(country, &offer.key) else {
                continue;
            };
            match session.refusal(&add) {
                Some(OpError::HasPrecursor { mark, .. }) => {
                    return HeldPrecursor::Other {
                        precursor: self.precursor_marked_by(mark.name()),
                    };
                }
                // A precursor with no region here says nothing of the empire; the next may.
                Some(OpError::NoPrecursorRegion(_)) => {}
                _ => return HeldPrecursor::None,
            }
        }
        HeldPrecursor::None
    }

    /// The precursor whose intro, origin choice or chain sets or begins `mark`.
    fn precursor_marked_by(&self, mark: &str) -> Option<String> {
        self.precursor_views()
            .into_iter()
            .map(|view| view.key)
            .find(|key| {
                self.precursor_intro(key).is_ok_and(|intro| {
                    [
                        &intro.start.country_flags,
                        &intro.chosen_flags,
                        &intro.progress_flags,
                        &intro.start.event_chains,
                        &intro.start.progress_chains,
                    ]
                    .iter()
                    .any(|names| names.iter().any(|name| name == mark))
                })
            })
    }
}
