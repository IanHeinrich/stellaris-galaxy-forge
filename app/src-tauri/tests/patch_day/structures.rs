//! The edits of what is built and flown: megastructures, habitats, ring worlds, fleets and owners.

use serde_json::json;
use sgf_core::ops::{MegastructurePlace, Op};
use sgf_core::views::details::{BodyRole, FleetSummary, SystemDetails};
use sgf_gamedata::generate::{HostMoonsFit, MegastructureFit};
use sgf_gamedata::megastructure_views::MegastructureView;
use sgf_gamedata::registries::megastructure_offers::Offer;

use super::run::{Added, Edit, Miss, Run, Structure, TRIES, Target, Tried, no_target, op};

/// The adds of the first megastructure the add dialog offers round each star.
fn star_structures(run: &Run) -> Result<Vec<(Vec<Target>, Edit)>, Miss> {
    let types = megastructure_types(run)?;
    let offered = |key: &String| {
        (types.iter()).any(|kind| &kind.def.key == key && kind.def.offer == Offer::Offered)
    };
    let stars = run.sites(|d| {
        let star = d.planets.iter().find(|p| p.role == BodyRole::Primary)?;
        d.megastructures.is_empty().then_some(star.id)
    })?;
    let mut picks = Vec::new();
    // Reading what fits takes half a second a star in a late game.
    for (system, star) in stars.into_iter().take(3) {
        let args = json!({ "system": system, "spot": { "kind": "body", "body": star } });
        let fits: Vec<MegastructureFit> = run.call("get_megastructure_fits", args)?;
        let fits = (fits.into_iter())
            .filter(|fit| fit.refusal.is_none() && fit.host_moons == HostMoonsFit::Kept)
            .filter(|fit| offered(&fit.kind));
        for fit in fits.take(1) {
            let args = json!({
                "system": system, "kind": fit.kind, "place": fit.place,
                "keepPlanet": false, "moons": "keep",
            });
            picks.push((
                vec![Target::System(system)],
                Edit::Command("add_megastructure", args),
            ));
        }
    }
    Ok(picks)
}

pub fn add_megastructure(run: &mut Run) -> Tried {
    let picks = star_structures(run)?;
    run.first("no star the install lists a megastructure for", picks)
}

/// A megastructure added round a star, and the system it stands in.
fn added_structure(run: &mut Run) -> Result<(u32, u32), Miss> {
    let mut miss = Miss::NoTarget("no star the install lists a megastructure for".to_owned());
    for (targets, edit) in star_structures(run)? {
        run.pass_over(&miss);
        let (Edit::Command(command, args), [Target::System(system)]) = (edit, &targets[..]) else {
            unreachable!("a megastructure is added to one system by a command");
        };
        match run.call::<Added>(command, args) {
            Ok(added) => {
                run.taken.extend(targets.iter().cloned());
                return Ok((*system, added.megastructures[0]));
            }
            Err(crash @ Miss::Panicked(_)) => return Err(crash),
            Err(refused) => miss = refused,
        }
    }
    Err(miss)
}

/// The first of two megastructures added, so that its slot is not the last.
pub fn remove_megastructure(run: &mut Run) -> Tried {
    let (_, megastructure) = added_structure(run)?;
    added_structure(run)?;
    run.send(op(json!({
        "type": "RemoveMegastructure", "megastructure": megastructure,
    })))
}

/// The megastructures of the save, or one of two added when it holds none.
fn some_structures(run: &mut Run) -> Result<Vec<Structure>, Miss> {
    if run.structures()?.is_empty() {
        run.make_two(add_megastructure)?;
    }
    run.structures()
}

/// Only one the save holds, since the command takes one added since out as `RemoveMegastructure`.
pub fn delete_megastructure(run: &mut Run) -> Tried {
    let picks = (run.structures()?.into_iter())
        .map(|row| {
            let args = json!({ "megastructure": row.id });
            (
                vec![Target::System(row.system)],
                Edit::Command("delete_megastructure", args),
            )
        })
        .collect();
    run.first("no megastructure", picks)
}

pub fn move_megastructure(run: &mut Run) -> Tried {
    let picks = (some_structures(run)?.into_iter())
        .map(|row| {
            let (x, y) = (row.at.0 + 12.0, row.at.1 + 6.0);
            let at = match row.planet {
                Some(body) => MegastructurePlace::Beside { body, x, y },
                None => MegastructurePlace::Free { x, y },
            };
            let edit = json!({ "type": "MoveMegastructure", "megastructure": row.id, "at": at });
            (vec![Target::System(row.system)], op(edit))
        })
        .collect();
    run.first("no megastructure", picks)
}

pub fn set_megastructure_type(run: &mut Run) -> Tried {
    let mut picks = Vec::new();
    for row in some_structures(run)? {
        let held = run.read(|s| {
            let save = s.save("errors.doing.read_body_megastructures").ok()?;
            save.megastructure_kind(row.id)
        });
        let args = json!({ "megastructure": row.id });
        let choices: Vec<String> = run.call("get_megastructure_type_choices", args)?;
        let other = (choices.into_iter()).find(|kind| Some(kind) != held.as_ref());
        if let Some(kind) = other {
            let edit = json!({
                "type": "SetMegastructureType", "megastructure": row.id, "kind": kind,
            });
            picks.push((vec![Target::System(row.system)], op(edit)));
        }
    }
    run.first("no megastructure with another stage", picks)
}

fn megastructure_types(run: &Run) -> Result<Vec<MegastructureView>, Miss> {
    run.call("get_megastructure_types", json!({}))
}

pub fn add_habitat(run: &mut Run) -> Tried {
    let types = megastructure_types(run)?;
    let Some(habitat) = types.iter().find(|kind| kind.habitat) else {
        return no_target("the install has no habitat");
    };
    let picks = (run.bodies(|p| run.plain_planet(p))?.into_iter())
        .map(|(system, body)| {
            let args = json!({ "system": system, "body": body.id, "kind": habitat.def.key });
            (
                vec![Target::System(system)],
                Edit::Command("add_habitat", args),
            )
        })
        .collect();
    run.first("no planet without a colony", picks)
}

/// The adds of a finished ring world, each round a star of its own without a colony.
fn ring_worlds(run: &Run) -> Result<Vec<(Vec<Target>, Edit)>, Miss> {
    let types = megastructure_types(run)?;
    let ring = (types.iter())
        .find(|kind| kind.ring_world_radius.is_some() && kind.ring_world_refused.is_none());
    let Some(ring) = ring else {
        return no_target("the install has no ring world the editor adds");
    };
    let alone = run.sites(|d| {
        let stars = (d.planets.iter())
            .filter(|p| matches!(p.role, BodyRole::Primary | BodyRole::Star))
            .count();
        let empty = d.megastructures.is_empty() && !d.planets.iter().any(|p| p.colonised);
        (stars == 1 && empty).then_some(())
    })?;
    Ok((alone.into_iter())
        .map(|(system, ())| {
            let args = json!({
                "system": system, "kind": ring.def.key,
                "stages": ["finished", "finished", "finished", "finished"], "clear": true,
            });
            (
                vec![Target::System(system)],
                Edit::Command("add_ring_world", args),
            )
        })
        .collect())
}

pub fn add_ring_world(run: &mut Run) -> Tried {
    let picks = ring_worlds(run)?;
    run.first("no single star without a colony", picks)
}

pub fn delete_ring_world(run: &mut Run) -> Tried {
    let segment = |run: &Run, d: &SystemDetails| {
        let built = |key: &str| run.class(key).is_some_and(|c| c.ringworld == Some(true));
        let inhabited = d.planets.iter().any(|p| p.colonised);
        (!inhabited && d.planets.iter().any(|p| built(&p.class))).then_some(())
    };
    if run.sites(|d| segment(run, d))?.is_empty() {
        run.make_two(add_ring_world)?;
    }
    let picks = (run.sites(|d| segment(run, d))?.into_iter())
        .map(|(system, ())| {
            let args = json!({ "system": system });
            (
                vec![Target::System(system)],
                Edit::Command("delete_ring_world", args),
            )
        })
        .collect();
    run.first("no ring world", picks)
}

/// The nearest system of another empire that is not its capital, given to the player, else the
/// nearest that nobody owns.
pub fn set_system_owner(run: &mut Run) -> Tried {
    let player = run.player()?;
    let (capitals, empires) = run.read(|s| {
        let countries = &s.graph().countries;
        let capitals: Vec<u32> = countries.iter().filter_map(|c| c.capital_system).collect();
        let empires: Vec<u32> = (countries.iter())
            .filter(|c| c.country_type == "default" && c.id != player)
            .map(|c| c.id)
            .collect();
        (capitals, empires)
    });
    let nodes: Vec<_> = (run.systems().into_iter())
        .filter(|id| !capitals.contains(id))
        .map(|id| run.node(id))
        .collect();
    let of_empires = (nodes.iter())
        .filter(|node| node.owner.is_some_and(|owner| empires.contains(&owner)))
        .take(TRIES);
    let of_nobody = (nodes.iter())
        .filter(|node| node.owner.is_none())
        .take(TRIES);
    let picks = (of_empires.chain(of_nobody))
        .map(|node| {
            let edit = Op::SetSystemOwner {
                system: node.id,
                country: Some(player),
            };
            (vec![Target::System(node.id)], Edit::of(edit))
        })
        .collect();
    run.first("no system the player does not own", picks)
}

/// The free fleets that move by themselves, guardians left out, the player's first and those in
/// the player's capital system among them.
fn fleets(run: &Run) -> Result<Vec<(u32, FleetSummary)>, Miss> {
    let player = run.player()?;
    let systems: Vec<u32> = (run.capital_system().into_iter())
        .chain(run.systems())
        .collect();
    let of = |own: bool| {
        let sites = run.sites_among(&systems, |d| {
            let fleets: Vec<FleetSummary> = (d.fleets_present.iter())
                .filter(|fleet| !fleet.station && !fleet.boss && fleet.at.is_some())
                .filter(|fleet| (fleet.owner == Some(player)) == own)
                .filter(|fleet| !run.taken.contains(&Target::Fleet(fleet.id)))
                .cloned()
                .collect();
            (!fleets.is_empty()).then_some(fleets)
        })?;
        Ok((sites.into_iter())
            .flat_map(|(system, fleets)| fleets.into_iter().map(move |fleet| (system, fleet)))
            .collect::<Vec<_>>())
    };
    let mut found = of(true)?;
    if found.is_empty() {
        found = of(false)?;
    }
    found.sort_by_key(|(_, fleet)| !fleet.military);
    found.truncate(TRIES);
    Ok(found)
}

pub fn move_fleet(run: &mut Run) -> Tried {
    let picks = (fleets(run)?.into_iter())
        .filter_map(|(system, fleet)| {
            let to = run.node(system).lanes.first()?.to;
            let edit =
                json!({ "type": "MoveFleet", "fleet": fleet.id, "system": to, "at": [60.0, 0.0] });
            Some((vec![Target::Fleet(fleet.id)], op(edit)))
        })
        .collect();
    run.first("no fleet that moves", picks)
}

pub fn delete_fleet(run: &mut Run) -> Tried {
    let picks = (fleets(run)?.into_iter())
        .map(|(_, fleet)| {
            let edit = Op::DeleteFleet { fleet: fleet.id };
            (vec![Target::Fleet(fleet.id)], Edit::of(edit))
        })
        .collect();
    run.first("no fleet that moves", picks)
}
