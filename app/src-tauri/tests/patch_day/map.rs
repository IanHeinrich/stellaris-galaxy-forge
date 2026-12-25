//! The edits of the galaxy map: systems, hyperlanes, nebulae and wormholes.

use std::cmp::Reverse;

use serde_json::json;
use sgf_core::ops::{LanePair, Op};
use sgf_core::projections::galaxy::{BypassLink, Nebula, SystemNode, Turbulence};
use sgf_core::views::details::BodyRole;
use sgf_gamedata::summary::SpecialPick;
use sgf_gamedata::views::StarClassView;

use super::run::{Edit, Miss, Run, TRIES, Target, Tried, no_target, op};

/// How far apart the game's generator keeps systems, about.
const ROOM: f64 = 10.0;

fn both(a: u32, b: u32) -> Vec<Target> {
    vec![Target::System(a), Target::System(b)]
}

fn nodes(run: &Run) -> Vec<SystemNode> {
    run.systems().into_iter().map(|id| run.node(id)).collect()
}

/// The first `n` systems `want` holds for.
fn some_nodes(
    run: &Run,
    n: usize,
    what: &str,
    want: impl Fn(&SystemNode) -> bool,
) -> Result<Vec<SystemNode>, Miss> {
    let found: Vec<SystemNode> = nodes(run).into_iter().filter(want).take(n).collect();
    if found.len() < n {
        no_target(what)
    } else {
        Ok(found)
    }
}

/// Up to `n` pairs of a free system and its nearest free ones it has no hyperlane to, no system in
/// two of them.
fn apart(run: &Run, n: usize, each: usize) -> Result<Vec<(u32, Vec<u32>)>, Miss> {
    let nodes = nodes(run);
    let mut used: Vec<u32> = Vec::new();
    let mut found = Vec::new();
    for node in &nodes {
        if used.contains(&node.id) {
            continue;
        }
        let mut near: Vec<&SystemNode> = (nodes.iter())
            .filter(|other| other.id != node.id && !used.contains(&other.id))
            .filter(|other| node.lanes.iter().all(|lane| lane.to != other.id))
            .collect();
        near.sort_by(|a, b| {
            let far = |other: &SystemNode| (other.x - node.x).hypot(other.y - node.y);
            far(a).total_cmp(&far(b))
        });
        let to: Vec<u32> = near.iter().take(each).map(|other| other.id).collect();
        if to.len() == each {
            used.push(node.id);
            used.extend(&to);
            found.push((node.id, to));
        }
        if found.len() == n {
            return Ok(found);
        }
    }
    no_target("no systems without a hyperlane between them")
}

/// Hyperlanes between two free systems that both keep another, no system in two of them.
fn spare_lanes(run: &Run, n: usize) -> Result<Vec<(u32, u32, f64)>, Miss> {
    let nodes = nodes(run);
    let mut used: Vec<u32> = Vec::new();
    let mut found = Vec::new();
    for node in nodes.iter().filter(|node| node.lanes.len() > 1) {
        let lane = node.lanes.iter().find(|lane| {
            let other = nodes.iter().find(|other| other.id == lane.to);
            other.is_some_and(|other| other.lanes.len() > 1) && !used.contains(&lane.to)
        });
        if let Some(lane) = lane.filter(|_| !used.contains(&node.id)) {
            used.extend([node.id, lane.to]);
            found.push((node.id, lane.to, lane.length));
        }
        if found.len() == n {
            return Ok(found);
        }
    }
    no_target("no hyperlane between systems that keep another")
}

pub fn move_system(run: &mut Run) -> Tried {
    let picks = nodes(run)
        .iter()
        .take(TRIES)
        .map(|node| {
            let edit = Op::MoveSystem {
                system: node.id,
                x: node.x + 3.0,
                y: node.y + 2.0,
            };
            (vec![Target::System(node.id)], Edit::of(edit))
        })
        .collect();
    run.first("no system but the player's capital", picks)
}

pub fn move_systems(run: &mut Run) -> Tried {
    let found = some_nodes(run, 2, "fewer than two free systems", |_| true)?;
    let moves: Vec<_> = (found.iter())
        .map(|node| json!({ "system": node.id, "x": node.x - 3.0, "y": node.y - 2.0 }))
        .collect();
    let edit = op(json!({ "type": "MoveSystems", "moves": moves }));
    run.first("", vec![(both(found[0].id, found[1].id), edit)])
}

pub fn rotate_systems(run: &mut Run) -> Tried {
    let found = some_nodes(run, 2, "fewer than two free systems", |_| true)?;
    let (a, b) = (&found[0], &found[1]);
    let edit = Op::RotateSystems {
        systems: vec![a.id, b.id],
        pivot: ((a.x + b.x) / 2.0, (a.y + b.y) / 2.0),
        degrees: 30.0,
        nebulae: false,
    };
    run.first("", vec![(both(a.id, b.id), Edit::of(edit))])
}

pub fn swap_systems(run: &mut Run) -> Tried {
    let picks = (apart(run, 1, 1)?.iter())
        .map(|(system, with)| {
            let edit = Op::SwapSystems {
                system: *system,
                with: with[0],
            };
            (both(*system, with[0]), Edit::of(edit))
        })
        .collect();
    run.first("", picks)
}

pub fn set_heights(run: &mut Run) -> Tried {
    let found = some_nodes(run, 1, "no system but the player's capital", |_| true)?;
    let height = found[0].height.unwrap_or_default() + 20.0;
    let heights = json!([{ "system": found[0].id, "height": height }]);
    let edit = op(json!({ "type": "SetSystemHeights", "heights": heights }));
    run.first("", vec![(vec![Target::System(found[0].id)], edit)])
}

pub fn add_lane(run: &mut Run) -> Tried {
    let picks = (apart(run, TRIES, 1)?.iter())
        .map(|(a, to)| {
            let edit = Op::AddLane {
                a: *a,
                b: to[0],
                bridge: false,
            };
            (both(*a, to[0]), Edit::of(edit))
        })
        .collect();
    run.first("", picks)
}

pub fn add_lanes(run: &mut Run) -> Tried {
    let (from, to) = apart(run, 1, 2)?.remove(0);
    let targets = [from, to[0], to[1]].map(Target::System).to_vec();
    let to = to.into_iter().map(|id| (id, false)).collect();
    run.first("", vec![(targets, Edit::of(Op::AddLanes { from, to }))])
}

pub fn add_lane_pairs(run: &mut Run) -> Tried {
    let pairs = apart(run, 2, 1)?;
    let targets = (pairs.iter()).flat_map(|(a, to)| both(*a, to[0])).collect();
    let lanes = (pairs.iter())
        .map(|(a, to)| LanePair {
            a: *a,
            b: to[0],
            bridge: false,
        })
        .collect();
    run.first("", vec![(targets, Edit::of(Op::AddLanePairs { lanes }))])
}

pub fn remove_lane(run: &mut Run) -> Tried {
    let (a, b, _) = spare_lanes(run, 1)?[0];
    run.first("", vec![(both(a, b), Edit::of(Op::RemoveLane { a, b }))])
}

pub fn remove_lanes(run: &mut Run) -> Tried {
    let what = "no system with three hyperlanes or more";
    let node = some_nodes(run, 1, what, |node| node.lanes.len() > 2)?.remove(0);
    let to: Vec<u32> = node.lanes[..2].iter().map(|lane| lane.to).collect();
    let targets = [node.id, to[0], to[1]].map(Target::System).to_vec();
    let edit = Op::RemoveLanes { from: node.id, to };
    run.first("", vec![(targets, Edit::of(edit))])
}

pub fn remove_lane_pairs(run: &mut Run) -> Tried {
    let found = spare_lanes(run, 2)?;
    let targets = found.iter().flat_map(|&(a, b, _)| both(a, b)).collect();
    let lanes = found.iter().map(|&(a, b, _)| (a, b)).collect();
    run.first("", vec![(targets, Edit::of(Op::RemoveLanePairs { lanes }))])
}

pub fn isolate_system(run: &mut Run) -> Tried {
    let what = "no system with a hyperlane";
    let node = some_nodes(run, 1, what, |node| !node.lanes.is_empty())?.remove(0);
    let edit = Op::IsolateSystem { system: node.id };
    run.first("", vec![(vec![Target::System(node.id)], Edit::of(edit))])
}

pub fn isolate_systems(run: &mut Run) -> Tried {
    let what = "fewer than two systems with a hyperlane";
    let found = some_nodes(run, 2, what, |node| !node.lanes.is_empty())?;
    let edit = Op::IsolateSystems {
        systems: vec![found[0].id, found[1].id],
    };
    run.first("", vec![(both(found[0].id, found[1].id), Edit::of(edit))])
}

pub fn set_lane_length(run: &mut Run) -> Tried {
    let (a, b, length) = spare_lanes(run, 1)?[0];
    let length = length.floor() + 5.0;
    let edit = Op::SetLaneLength { a, b, length };
    run.first("", vec![(both(a, b), Edit::of(edit))])
}

pub fn set_lane_lengths(run: &mut Run) -> Tried {
    let found = spare_lanes(run, 2)?;
    let targets = found.iter().flat_map(|&(a, b, _)| both(a, b)).collect();
    let lanes: Vec<_> = (found.iter())
        .map(|(a, b, length)| json!({ "a": a, "b": b, "length": length.floor() + 5.0 }))
        .collect();
    let edit = op(json!({ "type": "SetLaneLengths", "lanes": lanes }));
    run.first("", vec![(targets, edit)])
}

/// A hyperlane between free systems whose length is not the distance, one of two given another
/// length when the save has none.
fn stale_lane(run: &mut Run) -> Result<(u32, u32), Miss> {
    let stale = |run: &Run| {
        let nodes = nodes(run);
        let free = |id: u32| nodes.iter().any(|node| node.id == id);
        nodes.iter().find_map(|node| {
            let lane = (node.lanes.iter()).find(|lane| lane.stale && free(lane.to))?;
            Some((node.id, lane.to))
        })
    };
    if stale(run).is_none() {
        run.make_two(set_lane_length)?;
    }
    match stale(run) {
        Some(lane) => Ok(lane),
        None => no_target("no hyperlane whose length is not the distance"),
    }
}

pub fn normalise_lane(run: &mut Run) -> Tried {
    let (a, b) = stale_lane(run)?;
    let edit = Op::NormaliseLaneLength { a, b };
    run.first("", vec![(both(a, b), Edit::of(edit))])
}

pub fn normalise_lanes(run: &mut Run) -> Tried {
    let (a, b) = stale_lane(run)?;
    let edit = Op::NormaliseLaneLengths {
        systems: vec![a, b],
    };
    run.first("", vec![(both(a, b), Edit::of(edit))])
}

/// A system added `ROOM` from any other; its id.
fn add_system(run: &mut Run, seed: u64) -> Result<u32, Miss> {
    random_system(run, seed)?;
    let added = run.read(|s| s.graph().order.last().copied());
    Ok(added.expect("the system just added"))
}

fn random_system(run: &mut Run, seed: u64) -> Tried {
    let picks = (run.free_spots(ROOM).into_iter())
        .map(|(x, y)| {
            let args = json!({ "seed": seed, "x": x, "y": y, "pick": { "kind": "random" } });
            (Vec::new(), Edit::Command("add_random_system", args))
        })
        .collect();
    run.first("no room for a system", picks)
}

pub fn add_random_system(run: &mut Run) -> Tried {
    random_system(run, 1)
}

/// The layout whose script plants the most, of those the galaxy has none of.
pub fn add_special_system(run: &mut Run) -> Tried {
    let mut layouts: Vec<SpecialPick> = run.call("get_special_layouts", json!({}))?;
    layouts.retain(|pick| pick.layout.in_galaxy == 0);
    layouts.sort_by_key(|pick| Reverse(pick.summary.comes_with.len()));
    let spots = run.free_spots(ROOM);
    let Some(&(x, y)) = spots.first() else {
        return no_target("no room for a system");
    };
    let picks = (layouts.into_iter())
        .map(|pick| {
            let args = json!({
                "seed": 1, "x": x, "y": y, "layout": pick.layout.key, "extras": true, "links": [],
            });
            (Vec::new(), Edit::Command("add_special_system", args))
        })
        .collect();
    run.first(
        "the install lists no special layout the galaxy lacks",
        picks,
    )
}

pub fn reroll_system(run: &mut Run) -> Tried {
    let system = add_system(run, 1)?;
    let args = json!({ "system": system, "seed": 2, "pick": { "kind": "random" } });
    run.send(Edit::Command("reroll_system", args))
}

/// The first of two added systems, so that the other takes its id.
pub fn remove_system(run: &mut Run) -> Tried {
    let system = add_system(run, 1)?;
    add_system(run, 2)?;
    run.send(Edit::of(Op::RemoveSystem { system }))
}

/// The first two of three added systems, so that the last takes the id of the first.
pub fn remove_systems(run: &mut Run) -> Tried {
    let first = add_system(run, 1)?;
    let second = add_system(run, 2)?;
    add_system(run, 3)?;
    let ids = json!({ "ids": [first, second] });
    run.send(Edit::Command("remove_added_systems", ids))
}

pub fn rename_system(run: &mut Run) -> Tried {
    let system = add_system(run, 1)?;
    let name = "Patch Day".to_owned();
    run.send(Edit::of(Op::RenameSystem { system, name }))
}

/// The system that holds the most, with or without a colony in it.
fn delete_full_system(run: &mut Run, settled: bool, what: &str) -> Tried {
    let capitals = run.capitals();
    let picks = (run.fullest(|d| {
        let colony = d.planets.iter().any(|p| p.colonised);
        (colony == settled && !capitals.contains(&d.id)).then_some(())
    })?)
    .into_iter()
    .map(|(system, ())| {
        let edit = Op::DeleteSystem { system };
        (vec![Target::System(system)], Edit::of(edit))
    })
    .collect();
    run.first(what, picks)
}

pub fn delete_system(run: &mut Run) -> Tried {
    delete_full_system(run, false, "no system without a colony")
}

pub fn delete_settled_system(run: &mut Run) -> Tried {
    delete_full_system(
        run,
        true,
        "no system with a colony but the player's capital",
    )
}

pub fn set_star_class(run: &mut Run) -> Tried {
    let classes: Vec<StarClassView> = run.call("get_star_classes", json!({}))?;
    let sites = run.sites(|d| {
        let mut stars =
            (d.planets.iter()).filter(|p| matches!(p.role, BodyRole::Primary | BodyRole::Star));
        let star = stars.next()?;
        stars.next().is_none().then_some(star.id)
    })?;
    let picks = (sites.into_iter())
        .filter_map(|(system, star)| {
            let held = run.node(system).star_class;
            let to = classes.iter().find(|class| {
                class.key != held && class.spawn_odds > 0.0 && class.planet_keys.len() == 1
            })?;
            let edit = op(json!({
                "type": "SetStarClass", "system": system, "class": to.key,
                "bodies": [{ "body": star, "class": to.planet_keys[0] }],
            }));
            Some((vec![Target::System(system)], edit))
        })
        .collect();
    run.first("no system with one star", picks)
}

/// The nebulae no edit has taken, those of the most systems first, by their places in the list.
fn nebulae(run: &Run) -> Vec<(usize, Nebula)> {
    let all = run.read(|s| s.graph().nebulae.clone());
    let mut free: Vec<_> = (all.into_iter().enumerate())
        .filter(|(index, _)| !run.taken.contains(&Target::Nebula(*index)))
        .collect();
    free.sort_by_key(|(_, nebula)| Reverse(nebula.systems.len()));
    free
}

fn edit_nebula(run: &mut Run, make: impl Fn(usize, &Nebula) -> Option<Op>) -> Tried {
    let picks = (nebulae(run).iter())
        .filter_map(|(index, nebula)| {
            Some((
                vec![Target::Nebula(*index)],
                Edit::of(make(*index, nebula)?),
            ))
        })
        .collect();
    run.first("no nebula it applies to", picks)
}

pub fn add_nebula(run: &mut Run) -> Tried {
    let added = run.read(|s| s.graph().nebulae.len());
    let picks = (nodes(run).iter())
        .filter(|node| node.nebula.is_none())
        .take(TRIES)
        .map(|node| {
            let args = json!({ "seed": 1, "x": node.x, "y": node.y, "radius": 30.0 });
            let targets = vec![Target::System(node.id), Target::Nebula(added)];
            (targets, Edit::Command("add_nebula", args))
        })
        .collect();
    run.first("no system outside a nebula", picks)
}

pub fn move_nebula(run: &mut Run) -> Tried {
    edit_nebula(run, |index, nebula| {
        Some(Op::MoveNebula {
            index,
            x: nebula.x + 10.0,
            y: nebula.y + 5.0,
        })
    })
}

pub fn set_nebula_radius(run: &mut Run) -> Tried {
    edit_nebula(run, |index, nebula| {
        Some(Op::SetNebulaRadius {
            index,
            radius: nebula.radius + 10.0,
        })
    })
}

pub fn rename_nebula(run: &mut Run) -> Tried {
    edit_nebula(run, |index, _| {
        Some(Op::RenameNebula {
            index,
            name: "Patch Day Nebula".to_owned(),
        })
    })
}

/// The last in the list, so that the others keep their places.
pub fn remove_nebula(run: &mut Run) -> Tried {
    let last = nebulae(run).iter().map(|(index, _)| *index).max();
    edit_nebula(run, |index, _| {
        (Some(index) == last).then_some(Op::RemoveNebula { index })
    })
}

pub fn set_nebula_turbulent(run: &mut Run) -> Tried {
    edit_nebula(run, |nebula, held| {
        (!held.systems.is_empty()).then_some(Op::SetNebulaTurbulent {
            nebula,
            turbulent: held.turbulence != Some(Turbulence::All),
        })
    })
}

/// A member left without its cloud, as undoing the nebula that brought it leaves one.
pub fn set_nebula_footprints(run: &mut Run) -> Tried {
    edit_nebula(run, |_, held| {
        let system = held.systems.first()?;
        let edit = json!({
            "type": "SetNebulaFootprints",
            "footprints": [{ "system": system, "cloud": null, "cloaking": false, "turbulent": false }],
        });
        serde_json::from_value(edit).ok()
    })
}

/// The ends of each natural wormhole pair no edit has taken.
fn wormhole_pairs(run: &Run) -> Vec<(u32, u32)> {
    let free = |id: &u32| !run.taken.contains(&Target::System(*id));
    run.read(|s| {
        (s.graph().bypasses.iter())
            .filter_map(|link| match link {
                BypassLink::Wormhole { a, b } => Some((*a, *b)),
                _ => None,
            })
            .filter(|(a, b)| free(a) && free(b))
            .collect()
    })
}

pub fn add_wormhole_pair(run: &mut Run) -> Tried {
    let held = wormhole_pairs(run);
    let without: Vec<u32> = (run.sites(|d| d.wormholes.is_empty().then_some(()))?.iter())
        .map(|(id, ())| *id)
        .filter(|id| held.iter().all(|(a, b)| a != id && b != id))
        .collect();
    let picks = (without.as_chunks::<2>().0.iter())
        .map(|ends| {
            let edit = json!({ "type": "AddWormholePair", "a": ends[0], "b": ends[1] });
            (both(ends[0], ends[1]), op(edit))
        })
        .collect();
    run.first("fewer than two systems without a wormhole", picks)
}

/// The save's natural wormhole pairs, or one of two added when it holds none.
fn some_wormhole_pairs(run: &mut Run) -> Result<Vec<(u32, u32)>, Miss> {
    if wormhole_pairs(run).is_empty() {
        run.make_two(add_wormhole_pair)?;
    }
    Ok(wormhole_pairs(run))
}

pub fn remove_wormhole_pair(run: &mut Run) -> Tried {
    let picks = (some_wormhole_pairs(run)?.into_iter())
        .map(|(a, b)| (both(a, b), Edit::of(Op::RemoveWormholePair { a, b })))
        .collect();
    run.first("no natural wormhole", picks)
}

pub fn move_wormhole(run: &mut Run) -> Tried {
    let ends: Vec<u32> = (some_wormhole_pairs(run)?.into_iter())
        .map(|(a, _)| a)
        .collect();
    let picks = (run.details(&ends)?.iter())
        .filter_map(|d| {
            let wormhole = d.wormholes.iter().find(|w| w.kind == "wormhole")?;
            let edit = Op::MoveWormhole {
                wormhole: wormhole.id,
                radius: wormhole.x.hypot(wormhole.y).round() + 10.0,
                angle: 45.0,
            };
            Some((vec![Target::System(d.id)], Edit::of(edit)))
        })
        .collect();
    run.first("no natural wormhole", picks)
}
