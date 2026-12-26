//! The edits of what a system view shows: planets, belts, orbits and what lies on a planet.

use serde::Deserialize;
use serde_json::json;
use sgf_core::entity::PlanetPage;
use sgf_core::ops::{BELT_SCATTER, ClassChange, Op};
use sgf_core::views::PlanetMoveTargets;
use sgf_core::views::details::{BodyRole, PlanetSummary, SystemDetails};
use sgf_core::views::leaders::LeaderView;
use sgf_gamedata::choices::anomaly::AnomalyChoice;
use sgf_gamedata::choices::deposit::DepositChoice;
use sgf_gamedata::choices::dig_site::DigSiteChoice;
use sgf_gamedata::choices::modifier::ModifierChoice;
use sgf_gamedata::choices::planet_landscapes::PlanetLandscapeChoice;
use sgf_gamedata::choices::planet_models::PlanetModelChoice;
use sgf_gamedata::generate::picks::BodyClassPick;
use sgf_gamedata::views::BeltKindView;

use super::run::{Added, Edit, Miss, Run, TRIES, Target, Tried, no_target, op};

#[derive(Deserialize)]
struct BeltKinds {
    belt_kinds: Vec<BeltKindView>,
}

/// Sends the first edit `make` gives for a body `want` holds for that the editor takes.
fn edit_body(
    run: &mut Run,
    what: &str,
    want: impl Fn(&Run, &PlanetSummary) -> bool,
    make: impl Fn(&Run, &PlanetSummary) -> Result<Option<Edit>, Miss>,
) -> Tried {
    let mut picks = Vec::new();
    for (system, body) in run.bodies(|p| want(run, p))? {
        if let Some(edit) = make(run, &body)? {
            picks.push((vec![Target::System(system)], edit));
        }
    }
    run.first(what, picks)
}

/// Sends the first edit `make` gives for a system that the editor takes.
fn edit_system(
    run: &mut Run,
    what: &str,
    make: impl Fn(&Run, &SystemDetails) -> Option<Op>,
) -> Tried {
    let picks = (run.sites(|d| make(run, d))?.into_iter())
        .map(|(system, op)| (vec![Target::System(system)], Edit::of(op)))
        .collect();
    run.first(what, picks)
}

fn page(run: &Run, body: u32) -> Result<PlanetPage, Miss> {
    run.call("get_planet_page", json!({ "id": body }))
}

/// The orbit past the outermost body about the centre.
fn free_orbit(details: &SystemDetails) -> f64 {
    let about_centre = details.planets.iter().filter(|p| p.parent.is_none());
    let furthest = about_centre.filter_map(|p| p.orbit).fold(20.0, f64::max);
    furthest.round() + 20.0
}

fn add_planet(run: &Run, details: &SystemDetails, angle: f64) -> Result<Edit, Miss> {
    let classes: Vec<BodyClassPick> = run.call("get_body_classes", json!({ "moon": false }))?;
    let held = |class: &&BodyClassPick| details.planets.iter().any(|p| p.class == class.key);
    let Some(class) = classes.iter().find(held).or(classes.first()) else {
        return no_target("the install lists no planet class to add");
    };
    let args = json!({
        "system": details.id, "parent": null, "class": class.key, "size": class.min_size,
        "radius": free_orbit(details), "angle": angle, "seed": 1,
    });
    Ok(Edit::Command("add_body", args))
}

/// The nearest system with a planet of its own.
fn system_with_planets(run: &Run) -> Result<SystemDetails, Miss> {
    let found = run.sites(|d| {
        let planets = d.planets.iter().any(|p| run.plain_planet(p));
        planets.then(|| d.clone())
    })?;
    match found.into_iter().next() {
        Some((_, details)) => Ok(details),
        None => no_target("no system with a planet"),
    }
}

pub fn add_body(run: &mut Run) -> Tried {
    let system = system_with_planets(run)?;
    let edit = add_planet(run, &system, 40.0)?;
    run.first("", vec![(vec![Target::System(system.id)], edit)])
}

/// The first of two planets added.
pub fn delete_added_body(run: &mut Run) -> Tried {
    let system = system_with_planets(run)?;
    let Edit::Command(command, args) = add_planet(run, &system, 40.0)? else {
        unreachable!("a planet is added by a command");
    };
    let first: Added = run.call(command, args)?;
    let system = run.details(&[system.id])?.remove(0);
    let second = add_planet(run, &system, 200.0)?;
    run.send(second)?;
    let edit = Op::DeleteBody {
        body: first.planets[0],
    };
    run.first("", vec![(vec![Target::System(system.id)], Edit::of(edit))])
}

/// The body that holds the most of those `want` holds for.
fn delete_full_body(
    run: &mut Run,
    what: &str,
    want: impl Fn(&Run, &PlanetSummary) -> bool,
) -> Tried {
    let picks = (run.fullest_bodies(|p| want(run, p))?.into_iter())
        .map(|(system, p)| {
            let edit = Op::DeleteBody { body: p.id };
            (vec![Target::System(system)], Edit::of(edit))
        })
        .collect();
    run.first(what, picks)
}

pub fn delete_body(run: &mut Run) -> Tried {
    delete_full_body(run, "no planet without a colony", |run, p| {
        run.plain_planet(p)
    })
}

pub fn delete_colonised_body(run: &mut Run) -> Tried {
    let what = "no colony on a planet but the player's capital";
    delete_full_body(run, what, |run, p| run.settled(p) && !p.capital)
}

/// To a class people can live on, the change a player makes most.
pub fn set_body_class(run: &mut Run) -> Tried {
    edit_body(
        run,
        "no planet without a colony",
        |run, p| run.plain_planet(p),
        |run, p| {
            let Some(from) = run.class(&p.class) else {
                return Ok(None);
            };
            let to = (run.classes()).find(|class| {
                class.habitable
                    && class.key != p.class
                    && class.change == ClassChange::Any
                    && class.ringworld != Some(true)
            });
            Ok(to.map(|to| {
                op(json!({
                    "type": "SetBodyClass", "body": p.id,
                    "from": { "class": from.key, "change": from.change, "models": from.models },
                    "to": { "class": to.key, "change": to.change, "models": to.models },
                }))
            }))
        },
    )
}

pub fn set_body_size(run: &mut Run) -> Tried {
    edit_body(
        run,
        "no planet without a colony",
        |run, p| run.plain(p) && p.size.is_some(),
        |_, p| {
            let size = p.size.unwrap_or_default() + 4;
            Ok(Some(Edit::of(Op::SetBodySize { body: p.id, size })))
        },
    )
}

pub fn set_body_ring(run: &mut Run) -> Tried {
    edit_body(
        run,
        "no planet without a colony",
        |run, p| run.plain_planet(p),
        |_, p| {
            let ring = p.ring != Some(true);
            Ok(Some(Edit::of(Op::SetBodyRing { body: p.id, ring })))
        },
    )
}

pub fn set_body_model(run: &mut Run) -> Tried {
    let models: Vec<PlanetModelChoice> = run.call("get_planet_models", json!({}))?;
    edit_body(
        run,
        "no planet of a class the install has a model of its own for",
        |run, p| run.plain(p) && models.iter().any(|model| model.classes.contains(&p.class)),
        |_, p| {
            let model = models.iter().find(|model| {
                model.classes.contains(&p.class) && p.entity_name.as_ref() != Some(&model.entity)
            });
            Ok(model.map(|model| {
                Edit::of(Op::SetBodyModel {
                    body: p.id,
                    entity: Some(model.entity.clone()),
                })
            }))
        },
    )
}

pub fn set_body_landscape(run: &mut Run) -> Tried {
    let landscapes: Vec<PlanetLandscapeChoice> = run.call("get_planet_landscapes", json!({}))?;
    edit_body(
        run,
        "no planet of a class the install has a landscape for",
        |run, p| run.plain(p) && landscapes.iter().any(|l| l.classes.contains(&p.class)),
        |run, p| {
            let held = page(run, p.id)?.landscape;
            // One of another class, so that the change shows.
            let other = landscapes
                .iter()
                .find(|l| !l.classes.contains(&p.class) && held.as_ref() != Some(&l.landscape));
            Ok(other.map(|l| {
                Edit::of(Op::SetBodyLandscape {
                    body: p.id,
                    landscape: Some(l.landscape.clone()),
                })
            }))
        },
    )
}

pub fn rename_body(run: &mut Run) -> Tried {
    edit_body(
        run,
        "no planet without a colony",
        |run, p| run.plain(p),
        |_, p| {
            let name = json!({ "Literal": "Patch Day Prime" });
            let edit = json!({ "type": "RenameBody", "body": p.id, "name": name });
            Ok(Some(op(edit)))
        },
    )
}

pub fn add_modifier(run: &mut Run) -> Tried {
    let choices: Vec<ModifierChoice> = run.call("get_modifier_choices", json!({}))?;
    edit_body(
        run,
        "no planet lacks a modifier the install lists",
        |run, p| run.plain(p),
        |run, p| {
            let held = page(run, p.id)?;
            let pick = choices.iter().find(|choice| {
                !(held.timed_modifiers.iter()).any(|m| m.modifier == choice.modifier)
                    && !(choice.feature.iter()).any(|f| held.planet_modifiers.contains(f))
            });
            Ok(pick.map(|pick| {
                let mut edit = json!({
                    "type": "AddBodyModifier", "body": p.id,
                    "modifier": pick.modifier, "days": [-1],
                });
                add_marks(&mut edit, pick.feature.as_deref(), &pick.flags);
                op(edit)
            }))
        },
    )
}

/// The feature and planet flags that go with a modifier, left out when there are none.
fn add_marks(edit: &mut serde_json::Value, feature: Option<&str>, flags: &[String]) {
    if let Some(feature) = feature {
        edit["feature"] = json!(feature);
    }
    if !flags.is_empty() {
        let flags: Vec<_> = flags.iter().map(|flag| json!({ "flag": flag })).collect();
        edit["flags"] = json!(flags);
    }
}

pub fn remove_modifier(run: &mut Run) -> Tried {
    let choices: Vec<ModifierChoice> = run.call("get_modifier_choices", json!({}))?;
    let has_one = |p: &PlanetSummary| {
        p.permanent_modifiers
            .as_ref()
            .is_some_and(|m| !m.is_empty())
    };
    if run.bodies(|p| run.plain(p) && has_one(p))?.is_empty() {
        run.make_two(add_modifier)?;
    }
    edit_body(
        run,
        "no planet with a modifier",
        |run, p| run.plain(p) && has_one(p),
        |run, p| {
            let page = page(run, p.id)?;
            let timed = page.timed_modifiers.iter().map(|m| &m.modifier);
            let held: Vec<&String> = page.planet_modifiers.iter().chain(timed).collect();
            let holds = |choice: &ModifierChoice| {
                held.contains(&&choice.modifier)
                    || (choice.feature.iter()).any(|feature| held.contains(&feature))
            };
            // Features come first, as the timed modifier of one is no row of its own.
            let row = (choices.iter().filter(|c| c.feature.is_some()))
                .chain(choices.iter().filter(|c| c.feature.is_none()))
                .find(|choice| match &choice.feature {
                    Some(feature) => page.planet_modifiers.contains(feature),
                    None => (page.timed_modifiers.iter()).any(|m| m.modifier == choice.modifier),
                });
            let Some(row) = row else { return Ok(None) };
            // As the app does, a flag another modifier here sets too stays.
            let flags: Vec<String> = (row.flags.iter())
                .filter(|flag| {
                    !(choices.iter()).any(|other| {
                        !std::ptr::eq(other, row) && holds(other) && other.flags.contains(flag)
                    })
                })
                .cloned()
                .collect();
            let mut edit =
                json!({ "type": "RemoveBodyModifier", "body": p.id, "modifier": row.modifier });
            add_marks(&mut edit, row.feature.as_deref(), &flags);
            Ok(Some(op(edit)))
        },
    )
}

pub fn move_body(run: &mut Run) -> Tried {
    edit_system(run, "no planet with an orbit", |run, d| {
        let body = (d.planets.iter()).find(|p| run.plain_planet(p) && p.orbit.is_some())?;
        Some(Op::MoveBody {
            system: d.id,
            body: body.id,
            radius: body.orbit?.round() + 6.0,
            angle: 130.0,
        })
    })
}

/// A planet without moons put in orbit of another.
pub fn set_body_parent(run: &mut Run) -> Tried {
    edit_system(run, "no two planets in a system", |run, d| {
        let moons = |host: u32| d.planets.iter().filter(move |p| p.parent == Some(host));
        let body =
            (d.planets.iter()).find(|p| run.plain_planet(p) && moons(p.id).next().is_none())?;
        let host = (d.planets.iter()).find(|p| run.plain_planet(p) && p.id != body.id)?;
        let past = moons(host.id).filter_map(|m| m.orbit).fold(8.0, f64::max);
        serde_json::from_value(json!({
            "type": "SetBodyParent", "system": d.id, "body": body.id,
            "parent": { "Body": host.id }, "radius": past.round() + 5.0, "angle": 60.0,
        }))
        .ok()
    })
}

/// The planet that holds the most of those `want` holds for, to the nearest system that takes it.
fn move_full_body(run: &mut Run, what: &str, want: impl Fn(&Run, &PlanetSummary) -> bool) -> Tried {
    let near = run.systems();
    let mut picks = Vec::new();
    let found = run.fullest_bodies(|p| want(run, p))?;
    for (system, body) in found.into_iter().take(TRIES) {
        let targets: PlanetMoveTargets =
            run.call("planet_move_targets", json!({ "planets": [body.id] }))?;
        let to = (near.iter())
            .find(|id| **id != system && targets.systems.iter().any(|t| t.system == **id));
        if let Some(&to) = to {
            let args = json!({ "planets": [body.id], "to": to, "at": null });
            let edit = Edit::of(run.call("planet_move_op", args)?);
            picks.push((vec![Target::System(system), Target::System(to)], edit));
        }
    }
    run.first(what, picks)
}

pub fn move_body_to_system(run: &mut Run) -> Tried {
    let what = "no planet without a colony that another system can take";
    move_full_body(run, what, Run::plain_planet)
}

pub fn move_colony_to_system(run: &mut Run) -> Tried {
    let what = "no colony but a capital that another system can take";
    move_full_body(run, what, |run, p| run.settled(p) && !p.capital)
}

fn belt_kinds(run: &Run) -> Result<Vec<String>, Miss> {
    let summary: Option<BeltKinds> = run.call("game_data_summary", json!({}))?;
    let kinds = summary.map(|s| s.belt_kinds).unwrap_or_default();
    if kinds.is_empty() {
        return no_target("the install lists no asteroid belt");
    }
    Ok(kinds.into_iter().map(|kind| kind.key).collect())
}

pub fn add_belt(run: &mut Run) -> Tried {
    let kind = belt_kinds(run)?.remove(0);
    edit_system(run, "no system without a belt", |_, d| {
        d.belts.is_empty().then(|| Op::AddBelt {
            system: d.id,
            kind: kind.clone(),
            radius: free_orbit(d),
        })
    })
}

pub fn remove_belt(run: &mut Run) -> Tried {
    edit_system(run, "no belt", |_, d| {
        (!d.belts.is_empty()).then_some(Op::RemoveBelt {
            system: d.id,
            index: 0,
        })
    })
}

/// A belt without asteroids, because the app moves those with it by ops of their own.
pub fn set_belt_radius(run: &mut Run) -> Tried {
    edit_system(run, "no belt without asteroids", |run, d| {
        let empty = |radius: f64| {
            !(d.planets.iter()).any(|p| {
                let near = p
                    .orbit
                    .is_some_and(|orbit| (orbit - radius).abs() <= BELT_SCATTER);
                near && p.parent.is_none() && run.is_asteroid(p)
            })
        };
        let index = d.belts.iter().position(|belt| empty(belt.inner_radius))?;
        Some(Op::SetBeltRadius {
            system: d.id,
            index,
            radius: d.belts[index].inner_radius + 12.0,
        })
    })
}

pub fn set_belt_kind(run: &mut Run) -> Tried {
    let kinds = belt_kinds(run)?;
    edit_system(run, "no belt", |_, d| {
        let held = &d.belts.first()?.kind;
        Some(Op::SetBeltKind {
            system: d.id,
            index: 0,
            kind: kinds.iter().find(|kind| *kind != held)?.clone(),
        })
    })
}

pub fn set_inner_radius(run: &mut Run) -> Tried {
    edit_system(run, "no system with an inner radius", |_, d| {
        Some(Op::SetInnerRadius {
            system: d.id,
            radius: d.inner_radius? + 25.0,
        })
    })
}

pub fn add_orbital_line(run: &mut Run) -> Tried {
    edit_system(run, "no planet without a line of its own", |run, d| {
        let body = (d.planets.iter())
            .find(|p| run.plain_planet(p) && p.kept_line.is_none() && p.orbit.is_some())?;
        serde_json::from_value(json!({
            "type": "AddOrbitalLine", "system": d.id, "orbit": body.orbit, "around": null,
        }))
        .ok()
    })
}

pub fn remove_orbital_line(run: &mut Run) -> Tried {
    let line = |_: &Run, d: &SystemDetails| {
        Some(Op::RemoveOrbitalLine {
            system: d.id,
            line: d.orbit_lines.first()?.id,
        })
    };
    if run.sites(|d| line(run, d))?.is_empty() {
        run.make_two(add_orbital_line)?;
    }
    edit_system(run, "no orbit line", line)
}

fn deposits(p: &PlanetSummary) -> Vec<String> {
    p.deposit_keys.iter().map(|held| held.key.clone()).collect()
}

pub fn add_deposit(run: &mut Run) -> Tried {
    edit_body(
        run,
        "no planet the install lists a deposit for",
        |run, p| run.plain(p),
        |run, p| {
            let args = json!({
                "class": p.class, "size": p.size, "moon": p.moon, "deposits": deposits(p),
            });
            let choices: Vec<DepositChoice> = run.call("get_deposit_choices", args)?;
            // A planet that holds a deposit has none a roll would add, so any that yields will do.
            let pick = (choices.iter().find(|c| c.usual && c.amount.is_some()))
                .or_else(|| choices.iter().find(|c| !c.event_only && c.amount.is_some()));
            Ok(pick.map(|pick| {
                Edit::of(Op::AddDeposit {
                    body: p.id,
                    kind: pick.key.clone(),
                })
            }))
        },
    )
}

pub fn remove_deposit(run: &mut Run) -> Tried {
    edit_body(
        run,
        "no planet with a deposit",
        |run, p| run.plain(p) && !p.deposit_keys.is_empty(),
        |run, p| {
            let held = page(run, p.id)?.deposits;
            Ok(held.first().map(|deposit| {
                Edit::of(Op::RemoveDeposit {
                    deposit: deposit.id,
                })
            }))
        },
    )
}

pub fn add_anomaly(run: &mut Run) -> Tried {
    edit_body(
        run,
        "no planet without an anomaly",
        |run, p| run.plain(p) && p.anomaly.is_none(),
        |run, p| {
            let args = json!({ "class": p.class, "size": p.size, "moon": p.moon });
            let choices: Vec<AnomalyChoice> = run.call("get_anomaly_choices", args)?;
            let pick = choices.iter().find(|c| c.usual).or(choices.first());
            Ok(pick.map(|pick| {
                op(json!({ "type": "AddAnomaly", "body": p.id, "category": pick.key }))
            }))
        },
    )
}

pub fn remove_anomaly(run: &mut Run) -> Tried {
    if run.bodies(|p| p.anomaly.is_some())?.is_empty() {
        run.make_two(add_anomaly)?;
    }
    edit_body(
        run,
        "no anomaly",
        |_, p| p.anomaly.is_some(),
        |_, p| Ok(Some(Edit::of(Op::RemoveAnomaly { body: p.id }))),
    )
}

pub fn add_dig_site(run: &mut Run) -> Tried {
    let choices: Vec<DigSiteChoice> = run.call("get_dig_site_choices", json!({}))?;
    let Some(pick) = choices.iter().find(|choice| choice.offered) else {
        return no_target("the install lists no dig site");
    };
    edit_system(run, "no planet without a dig site", |run, d| {
        let body = (d.planets.iter())
            .find(|p| run.plain(p) && d.sites.iter().all(|site| site.planet != p.id))?;
        Some(Op::AddDigSite {
            body: body.id,
            site_type: pick.key.clone(),
            difficulty: pick.difficulty,
            days: None,
        })
    })
}

pub fn remove_dig_site(run: &mut Run) -> Tried {
    let site = |_: &Run, d: &SystemDetails| {
        Some(Op::RemoveDigSite {
            site: d.sites.first()?.id,
        })
    };
    if run.sites(|d| site(run, d))?.is_empty() {
        run.make_two(add_dig_site)?;
    }
    edit_system(run, "no dig site", site)
}

/// A colony that is no capital where there is one, since most empires have but the one planet
/// early in a game.
pub fn remove_colony(run: &mut Run) -> Tried {
    remove_full_colony(run, "no colony but the player's capital", |_| true)
}

/// Its governor is to be left without a post.
pub fn remove_governed_colony(run: &mut Run) -> Tried {
    let mut governed = Vec::new();
    for country in run.empires() {
        let leaders: Vec<LeaderView> = run.call("get_leaders", json!({ "id": country }))?;
        let posts = leaders.into_iter().filter_map(|leader| leader.posting);
        governed.extend(
            posts
                .filter(|post| post.kind == "planet")
                .filter_map(|p| p.id),
        );
    }
    let what = "no colony with a governor but the player's capital";
    remove_full_colony(run, what, |p| governed.contains(&p.id))
}

fn remove_full_colony(run: &mut Run, what: &str, want: impl Fn(&PlanetSummary) -> bool) -> Tried {
    let mut found =
        run.fullest_bodies(|p| p.colonised && p.role != BodyRole::Primary && want(p))?;
    found.sort_by_key(|(_, p)| p.capital);
    let picks = (found.into_iter())
        .map(|(system, p)| {
            let edit = Op::RemoveColony { body: p.id };
            (vec![Target::System(system)], Edit::of(edit))
        })
        .collect();
    run.first(what, picks)
}
