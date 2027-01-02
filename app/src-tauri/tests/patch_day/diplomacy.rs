//! The edits of wars, truces and subjects, each on the first empires of a save that can take it.

use serde_json::json;
use sgf_core::views::heaven::WarInHeaven;
use sgf_gamedata::views::{DiplomacyView, FederationView, Powers};

use super::run::{Miss, Run, Target, Tried, op};

fn diplomacy_of(run: &Run, country: u32) -> Result<Option<DiplomacyView>, Miss> {
    run.call("get_diplomacy", json!({ "id": country }))
}

pub fn end_truce(run: &mut Run) -> Tried {
    let mut picks = Vec::new();
    for country in run.empires() {
        let met = diplomacy_of(run, country)?.map_or_else(Vec::new, |view| view.empires);
        for other in met.iter().filter(|each| each.truce.is_some()) {
            let other = other.country;
            let edit = json!({ "type": "RemoveTruce", "country": country, "other": other });
            let targets = vec![Target::Country(country), Target::Country(other)];
            picks.push((targets, op(edit)));
        }
    }
    run.first("no two empires in a truce", picks)
}

/// The countries of each side of a war, its leader first.
type Sides = [Vec<u32>; 2];

/// The save's wars by id.
fn wars(run: &Run) -> Result<Vec<(u32, Sides)>, Miss> {
    let powers: Powers = run.call("get_powers", json!({}))?;
    Ok((powers.wars.into_iter())
        .map(|war| (war.id, [war.attackers, war.defenders]))
        .collect())
}

fn countries(sides: &Sides) -> Vec<Target> {
    sides
        .iter()
        .flatten()
        .copied()
        .map(Target::Country)
        .collect()
}

pub fn end_war(run: &mut Run) -> Tried {
    let picks = (wars(run)?.into_iter())
        .map(|(war, sides)| {
            let edit = json!({ "type": "DeleteWar", "war": war, "truce": true });
            (countries(&sides), op(edit))
        })
        .collect();
    run.first("no war", picks)
}

pub fn leave_war(run: &mut Run) -> Tried {
    let mut picks = Vec::new();
    for (war, sides) in wars(run)? {
        for country in sides.iter().flat_map(|side| side.iter().skip(1)) {
            let edit = json!({
                "type": "RemoveFromWar", "war": war, "country": country, "truce": true,
            });
            picks.push((countries(&sides), op(edit)));
        }
    }
    run.first("no war with an empire called into it", picks)
}

/// The save's federations as their pages show them.
fn federations(run: &Run) -> Result<Vec<FederationView>, Miss> {
    let powers: Powers = run.call("get_powers", json!({}))?;
    (powers.federations.iter())
        .map(|row| run.call("get_federation", json!({ "id": row.id })))
        .collect()
}

/// `edit` on each federation with each country `of` picks for it.
fn in_federation(
    run: &mut Run,
    edit: &str,
    none: &str,
    of: impl Fn(&FederationView) -> Vec<u32>,
) -> Tried {
    let mut picks = Vec::new();
    for view in federations(run)? {
        for country in of(&view) {
            let edit = json!({ "type": edit, "federation": view.id, "country": country });
            picks.push((vec![Target::Country(country)], op(edit)));
        }
    }
    run.first(none, picks)
}

pub fn join_federation(run: &mut Run) -> Tried {
    let empires = run.empires();
    let none = "no federation an empire can join";
    in_federation(run, "AddToFederation", none, |view| {
        (view.associates.iter().chain(&empires)).copied().collect()
    })
}

pub fn leave_federation(run: &mut Run) -> Tried {
    // A fallen empire can't leave.
    let empires = run.empires();
    let none = "no federation of more than two members with an empire that can leave";
    in_federation(run, "RemoveFromFederation", none, |view| {
        (view.members.iter().skip(1).copied())
            .filter(|member| empires.contains(member))
            .collect()
    })
}

pub fn set_president(run: &mut Run) -> Tried {
    in_federation(run, "SetFederationPresident", "no federation", |view| {
        view.members.iter().skip(1).copied().collect()
    })
}

pub fn start_war_in_heaven(run: &mut Run) -> Tried {
    let save: WarInHeaven = run.call("get_war_in_heaven", json!({}))?;
    let mut picks = Vec::new();
    for first in save.firsts() {
        for rival in save.rivals(first.country) {
            let (first, rival) = (first.country, rival.country);
            let edit = json!({ "type": "AddWarInHeaven", "first": first, "rival": rival });
            picks.push((
                vec![Target::Country(first), Target::Country(rival)],
                op(edit),
            ));
        }
    }
    run.first("no two fallen empires to fight one", picks)
}

/// A subject given to an empire it has met, and one freed where no other can have it.
pub fn set_overlord(run: &mut Run) -> Tried {
    let mut picks = Vec::new();
    for subject in run.empires() {
        let Some(view) = diplomacy_of(run, subject)? else {
            continue;
        };
        let Some(old) = view.overlord.map(|bond| bond.country) else {
            continue;
        };
        let to = (view.empires.iter())
            .filter(|each| each.country != old && !each.subject)
            .map(|each| Some(each.country));
        for overlord in to.chain([None]) {
            let edit = json!({ "type": "SetOverlord", "subject": subject, "overlord": overlord });
            let targets = ([subject, old].into_iter().chain(overlord))
                .map(Target::Country)
                .collect();
            picks.push((targets, op(edit)));
        }
    }
    run.first("no empire with an overlord", picks)
}
