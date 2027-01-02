//! The wars and federations of a save, each on a page of its own, and the list of them all.

use serde::{Deserialize, Serialize};
use sgf_core::date::GameDate;
use sgf_core::entity;
use sgf_core::session::Session;
use sgf_core::views::diplomacy::{
    Diplomacy, EmpireStandingKind, Federation, HeldColony, War, WarSide,
};
use ts_rs::TS;

use super::diplomacy::{named, written};
use crate::{GameData, Localisation};

/// What there is to open of a save's diplomacy.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Powers {
    /// The longest first.
    pub wars: Vec<WarRow>,
    /// The one with the most members first.
    pub federations: Vec<FederationRow>,
    /// The fallen empires by id, awake or not.
    pub fallen: Vec<FallenRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WarRow {
    pub id: u32,
    pub name: String,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<GameDate>,
    /// The countries of each side, its leader first.
    pub attackers: Vec<u32>,
    pub defenders: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FederationRow {
    pub id: u32,
    pub name: String,
    pub members: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FallenRow {
    pub country: u32,
    pub awake: bool,
}

/// A war, and how far each side is from winning it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WarView {
    pub id: u32,
    pub name: String,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<GameDate>,
    pub attackers: WarSideView,
    pub defenders: WarSideView,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WarSideView {
    /// Who the war is between on this side; the others were called in.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leader: Option<u32>,
    /// Every country of it, the leader first.
    pub members: Vec<u32>,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<WarGoalView>,
    /// From 0 to 1.
    pub exhaustion: f64,
    /// How many colonies it owns.
    pub colonies: u32,
    /// How many of them the other side occupies.
    pub occupied: u32,
    /// Those the other side doesn't occupy, in file order.
    pub held: Vec<ColonyRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ColonyRow {
    pub planet: u32,
    pub name: String,
    pub owner: u32,
}

/// What a side fights for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WarGoalView {
    pub name: String,
    /// What the game data says of it; `None` without game data, or for a goal it lacks.
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<WarGoalRules>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WarGoalRules {
    /// Whether systems change hands as they are taken.
    pub total_war: bool,
    /// Whether the game lets the war end in no kind of peace.
    pub no_peace: bool,
    /// Whether the game has more to do when the war ends than to stop the fighting.
    pub runs_at_end: bool,
    /// Whether the app can end the war, or take an empire out of it.
    pub can_end: bool,
}

/// A federation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FederationView {
    pub id: u32,
    pub name: String,
    /// The game's name for what kind of federation it is.
    pub kind: String,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<GameDate>,
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub president: Option<u32>,
    /// The president first.
    pub members: Vec<u32>,
    pub associates: Vec<u32>,
    pub level: u32,
    pub experience: f64,
    pub cohesion: f64,
}

/// The wars, federations and fallen empires of `session`. A scenario has none.
pub fn powers(session: &Session, gd: Option<&GameData>) -> Powers {
    let save = entity::get_diplomacy(session.doc());
    let mut wars: Vec<WarRow> = (save.wars.iter())
        .map(|war| WarRow {
            id: war.id,
            name: written(gd, &war.name),
            since: war.since,
            attackers: members(&war.attackers),
            defenders: members(&war.defenders),
        })
        .collect();
    wars.sort_by_key(|war| (war.since.is_none(), war.since));
    let mut federations: Vec<FederationRow> = (save.federations.iter())
        .map(|federation| FederationRow {
            id: federation.id,
            name: written(gd, &federation.name),
            members: count(federation.members.len()),
        })
        .collect();
    federations.sort_by_key(|federation| std::cmp::Reverse(federation.members));
    let fallen = (save.empires.iter())
        .filter(|empire| empire.kind != EmpireStandingKind::Empire)
        .map(|empire| FallenRow {
            country: empire.country,
            awake: empire.kind == EmpireStandingKind::Awakened,
        })
        .collect();
    Powers {
        wars,
        federations,
        fallen,
    }
}

/// War `id` of `session`; `None` for one it lacks.
pub fn war_view(session: &Session, id: u32, gd: Option<&GameData>) -> Option<WarView> {
    let Diplomacy { wars, .. } = entity::get_diplomacy(session.doc());
    let war: War = wars.into_iter().find(|war| war.id == id)?;
    let sides = [&war.attackers, &war.defenders].map(members);
    let colonies = entity::get_colonies_of(session.doc(), &sides.concat());
    let [attacking, defending] = &sides;
    Some(WarView {
        id,
        name: written(gd, &war.name),
        since: war.since,
        attackers: side(&war.attackers, attacking, defending, &colonies, gd),
        defenders: side(&war.defenders, defending, attacking, &colonies, gd),
    })
}

/// Federation `id` of `session`; `None` for one it lacks.
pub fn federation_view(
    session: &Session,
    id: u32,
    gd: Option<&GameData>,
) -> Option<FederationView> {
    let Diplomacy { federations, .. } = entity::get_diplomacy(session.doc());
    let found: Federation = federations.into_iter().find(|each| each.id == id)?;
    Some(FederationView {
        id,
        name: written(gd, &found.name),
        kind: named(gd, &found.kind, ""),
        since: found.since,
        president: found.leader,
        members: first(found.members, found.leader),
        associates: found.associates,
        level: found.level,
        experience: found.experience,
        cohesion: found.cohesion,
    })
}

fn side(
    side: &WarSide,
    own: &[u32],
    enemies: &[u32],
    colonies: &[HeldColony],
    gd: Option<&GameData>,
) -> WarSideView {
    let (occupied, held): (Vec<&HeldColony>, Vec<&HeldColony>) = (colonies.iter())
        .filter(|colony| own.contains(&colony.owner))
        .partition(|colony| enemies.contains(&colony.controller));
    WarSideView {
        leader: leader(side),
        members: own.to_vec(),
        goal: side.goal.as_deref().map(|key| goal(key, gd)),
        exhaustion: side.exhaustion,
        colonies: count(occupied.len() + held.len()),
        occupied: count(occupied.len()),
        held: (held.into_iter())
            .map(|colony| ColonyRow {
                planet: colony.planet,
                name: written(gd, &colony.name),
                owner: colony.owner,
            })
            .collect(),
    }
}

fn goal(key: &str, gd: Option<&GameData>) -> WarGoalView {
    let rules = gd.and_then(|gd| gd.empires.war_goals.get(key));
    WarGoalView {
        name: (gd.and_then(|gd| gd.loc.get(&format!("war_goal_{key}"))))
            .unwrap_or_else(|| Localisation::readable(key.strip_prefix("wg_").unwrap_or(key))),
        rules: rules.map(|goal| WarGoalRules {
            total_war: goal.total_war,
            no_peace: goal.without_peace(),
            runs_at_end: goal.runs_at_end,
            can_end: goal.can_end,
        }),
    }
}

fn leader(side: &WarSide) -> Option<u32> {
    (side.members.iter().find(|member| member.leader)).map(|member| member.country)
}

fn members(side: &WarSide) -> Vec<u32> {
    let all = side.members.iter().map(|member| member.country).collect();
    first(all, leader(side))
}

/// `countries` with `head` first and the others as they were.
fn first(mut countries: Vec<u32>, head: Option<u32>) -> Vec<u32> {
    countries.sort_by_key(|&country| Some(country) != head);
    countries
}

fn count(many: usize) -> u32 {
    u32::try_from(many).unwrap_or(u32::MAX)
}
