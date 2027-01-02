//! Every empire of a save at once: who stands with whom, and what each two are to each other.

use serde::{Deserialize, Serialize};
use sgf_core::entity;
use sgf_core::session::Session;
use sgf_core::views::diplomacy::{BlocHead, EmpireStanding, Pact};
use ts_rs::TS;

use super::diplomacy::{Reader, RelationsBand, Tie, TruceView, written};
use crate::GameData;
use crate::registries::defines::DiplomacyDefines;

/// The empires of a save, in blocs and two by two.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Standings {
    /// By id.
    pub empires: Vec<EmpireStanding>,
    /// The federations in file order, then the overlords outside one by id.
    pub blocs: Vec<BlocView>,
    /// Each two that have met, once: `country` is the one listed first in `empires`.
    pub pairs: Vec<PairView>,
}

/// Empires that stand together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BlocView {
    pub head: BlocHead,
    /// The federation's name; `None` for an overlord and its subjects.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// By id.
    pub countries: Vec<u32>,
    /// Those of them in the federation itself, the others being their subjects.
    pub members: Vec<u32>,
}

/// Two empires, and what is between them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PairView {
    pub country: u32,
    pub other: u32,
    /// What `other` is to `country`.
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
    /// Those either holds with the other, in the order of [`Pact`].
    pub pacts: Vec<Pact>,
    pub at_war: bool,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truce: Option<TruceView>,
}

/// How the empires of `session` stand with each other. A scenario has none.
pub fn standings(session: &Session, gd: Option<&GameData>) -> Standings {
    let save = entity::get_diplomacy(session.doc());
    let defines = gd.map_or(DiplomacyDefines::VANILLA, |gd| gd.empires.diplomacy);
    let mut pairs = Vec::new();
    for (at, &EmpireStanding { country, .. }) in save.empires.iter().enumerate() {
        let reader = Reader {
            id: country,
            save: &save,
            gd,
            defines,
        };
        let enemies = reader.enemies();
        for other in &save.empires[at + 1..] {
            let Some(met) = reader.met(other, &enemies) else {
                continue;
            };
            pairs.push(PairView {
                country,
                other: other.country,
                tie: met.tie,
                level: met.level,
                relations: met.relations,
                pacts: met.pacts,
                at_war: met.at_war,
                truce: met.truce,
            });
        }
    }
    let blocs = (save.blocs.iter())
        .map(|bloc| {
            let federation =
                (save.federations.iter()).find(|each| bloc.head == BlocHead::Federation(each.id));
            BlocView {
                head: bloc.head,
                name: federation.map(|each| written(gd, &each.name)),
                countries: bloc.countries.clone(),
                members: federation.map_or_else(Vec::new, |each| each.members.clone()),
            }
        })
        .collect();
    Standings {
        empires: save.empires.clone(),
        blocs,
        pairs,
    }
}
